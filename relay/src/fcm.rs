//! Delivering through Firebase Cloud Messaging (HTTP v1): to Picacho on
//! Android, and to the FCM connection Picacho keeps itself on desktops
//! without another push service. The relay signs in to Google with the
//! Firebase project's service account (a JWT signed with its RSA key,
//! exchanged for an access token that lasts an hour), and sends each push
//! as a data message whose `picacho` field is `deliver::payload`'s JSON.
//! The message is still encrypted to the device's keys where it carries
//! one (RFC 8291): neither the relay nor Google reads it.
use crate::deliver::{Delivery, Outcome, payload};
use crate::seal::Target;
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD as B64;
use bytes::Bytes;
use http_body_util::{BodyExt, Full, Limited};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// FCM's data messages take 4096 bytes in all: room for the field's name
/// and FCM's own.
const MOST_PAYLOAD: usize = 3800;
/// How long a request may take.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);
/// The most of an answer read.
const MAX_ANSWER: usize = 16 * 1024;
/// Access tokens are replaced this long before they expire.
const TOKEN_MARGIN: Duration = Duration::from_secs(5 * 60);
const SCOPE: &str = "https://www.googleapis.com/auth/firebase.messaging";

/// The Firebase project's service account (Google's JSON key file).
pub struct ServiceAccount {
    pub project_id: String,
    pub client_email: String,
    pub token_uri: String,
    key: aws_lc_rs::signature::RsaKeyPair,
}

impl ServiceAccount {
    /// From the key file's JSON; `project` overrides its project.
    pub fn from_json(json: &str, project: Option<&str>) -> Result<Self, String> {
        #[derive(serde::Deserialize)]
        struct File {
            #[serde(default)]
            project_id: String,
            client_email: String,
            private_key: String,
            #[serde(default)]
            token_uri: String,
        }
        let file: File = serde_json::from_str(json)
            .map_err(|e| format!("the FCM service account file isn't Google's JSON key: {e}"))?;
        use rustls::pki_types::PrivateKeyDer;
        use rustls::pki_types::pem::PemObject;
        let der = PrivateKeyDer::from_pem_slice(file.private_key.as_bytes())
            .map_err(|e| format!("the service account's private key: {e}"))?;
        let PrivateKeyDer::Pkcs8(der) = der else {
            return Err("the service account's private key isn't PKCS #8".into());
        };
        let key = aws_lc_rs::signature::RsaKeyPair::from_pkcs8(der.secret_pkcs8_der())
            .map_err(|e| format!("the service account's private key isn't RSA: {e}"))?;
        let project_id = project.map(str::to_owned).unwrap_or(file.project_id);
        if project_id.is_empty()
            || !project_id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        {
            return Err("the FCM project id is missing or malformed".into());
        }
        let token_uri = if file.token_uri.is_empty() {
            "https://oauth2.googleapis.com/token".to_owned()
        } else {
            file.token_uri
        };
        if !token_uri.starts_with("https://") {
            return Err("the service account's token_uri must be https".into());
        }
        Ok(Self {
            project_id,
            client_email: file.client_email,
            token_uri,
            key,
        })
    }

    /// The signed assertion exchanged for an access token (RFC 7523).
    fn assertion(&self, now: u64) -> Result<String, String> {
        let header = B64.encode(r#"{"alg":"RS256","typ":"JWT"}"#);
        let claims = B64.encode(
            serde_json::json!({
                "iss": self.client_email, "scope": SCOPE, "aud": self.token_uri,
                "iat": now, "exp": now + 3600,
            })
            .to_string(),
        );
        let signed = format!("{header}.{claims}");
        let mut signature = vec![0u8; self.key.public_modulus_len()];
        self.key
            .sign(
                &aws_lc_rs::signature::RSA_PKCS1_SHA256,
                &aws_lc_rs::rand::SystemRandom::new(),
                signed.as_bytes(),
                &mut signature,
            )
            .map_err(|_| "couldn't sign the FCM sign-in".to_owned())?;
        Ok(format!("{signed}.{}", B64.encode(signature)))
    }
}

/// What FCM's answer means for the sender.
pub fn outcome(status: u16, answer: &[u8]) -> Outcome {
    let v: serde_json::Value = serde_json::from_slice(answer).unwrap_or_default();
    let codes: Vec<&str> = v["error"]["details"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|d| d["errorCode"].as_str())
        .collect();
    let message = v["error"]["message"].as_str().unwrap_or_default();
    match status {
        200 => Outcome::Delivered(
            v["name"]
                .as_str()
                .and_then(|n| n.rsplit('/').next())
                .unwrap_or_default()
                .to_owned(),
        ),
        _ if codes.contains(&"UNREGISTERED") || codes.contains(&"SENDER_ID_MISMATCH") => {
            Outcome::Gone
        }
        404 => Outcome::Gone,
        // A token FCM doesn't recognise as one.
        400 if message.contains("registration token") => Outcome::Gone,
        429 => Outcome::Throttled(Duration::from_secs(60)),
        _ => Outcome::Unavailable(format!(
            "FCM refused it ({status} {})",
            codes.first().copied().unwrap_or(message)
        )),
    }
}

type Client = hyper_util::client::legacy::Client<
    hyper_rustls::HttpsConnector<hyper_util::client::legacy::connect::HttpConnector>,
    Full<Bytes>,
>;

/// Sends through FCM.
pub struct Fcm {
    account: ServiceAccount,
    client: Client,
    /// The access token, and when it's to be replaced.
    token: tokio::sync::Mutex<Option<(String, Instant)>>,
    /// FCM's address, replaceable for tests.
    api: String,
}

impl Fcm {
    pub fn new(account: ServiceAccount, roots: rustls::RootCertStore) -> Result<Self, String> {
        Ok(Self {
            account,
            client: crate::deliver::https_client(roots)?,
            token: tokio::sync::Mutex::new(None),
            api: "https://fcm.googleapis.com".into(),
        })
    }

    async fn post(&self, request: hyper::Request<Full<Bytes>>) -> Result<(u16, Bytes), String> {
        let response = tokio::time::timeout(REQUEST_TIMEOUT, self.client.request(request))
            .await
            .map_err(|_| "Google didn't answer in time".to_owned())?
            .map_err(|e| format!("couldn't reach Google: {e}"))?;
        let status = response.status().as_u16();
        let body = tokio::time::timeout(
            REQUEST_TIMEOUT,
            Limited::new(response.into_body(), MAX_ANSWER).collect(),
        )
        .await
        .ok()
        .and_then(Result::ok)
        .map(|b| b.to_bytes())
        .unwrap_or_default();
        Ok((status, body))
    }

    /// The access token: the one kept, or a new one (`fresh`, or once it's
    /// about to expire). One sign-in at a time.
    async fn access_token(&self, fresh: bool) -> Result<String, String> {
        let mut kept = self.token.lock().await;
        if !fresh
            && let Some((token, until)) = &*kept
            && Instant::now() < *until
        {
            return Ok(token.clone());
        }
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        let form = format!(
            "grant_type=urn%3Aietf%3Aparams%3Aoauth%3Agrant-type%3Ajwt-bearer&assertion={}",
            self.account.assertion(now)?
        );
        let request = hyper::Request::post(&self.account.token_uri)
            .header("user-agent", crate::USER_AGENT)
            .header("content-type", "application/x-www-form-urlencoded")
            .body(Full::new(Bytes::from(form)))
            .map_err(|e| e.to_string())?;
        let (status, body) = self.post(request).await?;
        let v: serde_json::Value = serde_json::from_slice(&body).unwrap_or_default();
        let (Some(token), 200) = (v["access_token"].as_str(), status) else {
            return Err(format!(
                "Google refused the FCM service account's sign-in ({status} {})",
                v["error"].as_str().unwrap_or_default()
            ));
        };
        let lifetime = Duration::from_secs(v["expires_in"].as_u64().unwrap_or(3600));
        *kept = Some((
            token.to_owned(),
            Instant::now() + lifetime.saturating_sub(TOKEN_MARGIN),
        ));
        Ok(token.to_owned())
    }

    /// The message FCM is sent for `d`.
    pub fn message(d: &Delivery, token: &str) -> serde_json::Value {
        let picacho =
            String::from_utf8(payload(&d.instance, &d.body, MOST_PAYLOAD)).expect("JSON is UTF-8");
        let mut android = serde_json::json!({
            "priority": if d.urgent { "HIGH" } else { "NORMAL" },
            "ttl": format!("{}s", d.ttl),
        });
        if let Some(collapse) = &d.collapse {
            android["collapse_key"] = collapse.clone().into();
        }
        serde_json::json!({ "message": {
            "token": token,
            "data": { "picacho": picacho },
            "android": android,
        }})
    }

    pub async fn send(&self, d: &Delivery) -> Outcome {
        let Target::Fcm { token } = &d.target else {
            return Outcome::Gone;
        };
        let body = Self::message(d, token).to_string();
        let url = format!(
            "{}/v1/projects/{}/messages:send",
            self.api, self.account.project_id
        );
        let mut fresh = false;
        loop {
            let access = match self.access_token(fresh).await {
                Ok(t) => t,
                Err(e) => return Outcome::Unavailable(e),
            };
            let Ok(request) = hyper::Request::post(&url)
                .header("user-agent", crate::USER_AGENT)
                .header("authorization", format!("Bearer {access}"))
                .header("content-type", "application/json")
                .body(Full::new(Bytes::from(body.clone())))
            else {
                return Outcome::Gone;
            };
            match self.post(request).await {
                // Signed out early: once more with a new token.
                Ok((401, _)) if !fresh => fresh = true,
                Ok((status, answer)) => return outcome(status, &answer),
                Err(e) => return Outcome::Unavailable(e),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers_are_read() {
        assert_eq!(
            outcome(200, br#"{"name":"projects/p/messages/0:123"}"#),
            Outcome::Delivered("0:123".into())
        );
        let unregistered = br#"{"error":{"code":404,"message":"Requested entity was not found.","details":[{"errorCode":"UNREGISTERED"}]}}"#;
        assert_eq!(outcome(404, unregistered), Outcome::Gone);
        let bad_token = br#"{"error":{"code":400,"message":"The registration token is not a valid FCM registration token","details":[{"errorCode":"INVALID_ARGUMENT"}]}}"#;
        assert_eq!(outcome(400, bad_token), Outcome::Gone);
        assert_eq!(
            outcome(
                403,
                br#"{"error":{"details":[{"errorCode":"SENDER_ID_MISMATCH"}]}}"#
            ),
            Outcome::Gone
        );
        assert!(matches!(outcome(429, b""), Outcome::Throttled(_)));
        assert!(matches!(
            outcome(400, br#"{"error":{"message":"Invalid JSON payload"}}"#),
            Outcome::Unavailable(_)
        ));
        assert!(matches!(outcome(503, b""), Outcome::Unavailable(_)));
    }

    #[test]
    fn messages_are_data_only() {
        let d = Delivery {
            target: Target::Fcm {
                token: "token-1234567890ab".into(),
            },
            topic: None,
            instance: "acct".into(),
            body: vec![],
            urgent: true,
            ttl: 3600,
            collapse: Some("ab12.graph".into()),
        };
        let m = Fcm::message(&d, "token-1234567890ab");
        assert_eq!(m["message"]["token"], "token-1234567890ab");
        assert!(m["message"].get("notification").is_none());
        let picacho: serde_json::Value =
            serde_json::from_str(m["message"]["data"]["picacho"].as_str().unwrap()).unwrap();
        assert_eq!(picacho["i"], "acct");
        assert_eq!(m["message"]["android"]["priority"], "HIGH");
        assert_eq!(m["message"]["android"]["ttl"], "3600s");
        assert_eq!(m["message"]["android"]["collapse_key"], "ab12.graph");
    }

    #[test]
    fn sign_ins_are_signed_with_the_service_accounts_key() {
        // A key made for this test alone (src/testdata).
        let pem = include_str!("testdata/fcm-test-key.pem");
        let json = serde_json::json!({
            "type": "service_account", "project_id": "picacho-test",
            "client_email": "relay@picacho-test.iam.gserviceaccount.com",
            "private_key": pem,
            "token_uri": "https://oauth2.googleapis.com/token",
        });
        let account = ServiceAccount::from_json(&json.to_string(), None).unwrap();
        assert_eq!(account.project_id, "picacho-test");
        let other = ServiceAccount::from_json(&json.to_string(), Some("elsewhere")).unwrap();
        assert_eq!(other.project_id, "elsewhere");
        let assertion = account.assertion(1_800_000_000).unwrap();
        let (signed, signature) = assertion.rsplit_once('.').unwrap();
        let public = aws_lc_rs::signature::UnparsedPublicKey::new(
            &aws_lc_rs::signature::RSA_PKCS1_2048_8192_SHA256,
            aws_lc_rs::signature::KeyPair::public_key(&account.key)
                .as_ref()
                .to_vec(),
        );
        public
            .verify(signed.as_bytes(), &B64.decode(signature).unwrap())
            .unwrap();
        let claims: serde_json::Value =
            serde_json::from_slice(&B64.decode(signed.split('.').nth(1).unwrap()).unwrap())
                .unwrap();
        assert_eq!(claims["iss"], "relay@picacho-test.iam.gserviceaccount.com");
        assert_eq!(claims["scope"], SCOPE);
        assert_eq!(claims["aud"], "https://oauth2.googleapis.com/token");
        assert_eq!(claims["exp"], 1_800_003_600u64);
    }

    #[test]
    fn service_accounts_are_checked() {
        assert!(ServiceAccount::from_json("{}", None).is_err());
        assert!(
            ServiceAccount::from_json(
                r#"{"client_email":"a@b","private_key":"not a key","project_id":"p"}"#,
                None
            )
            .is_err()
        );
    }
}
