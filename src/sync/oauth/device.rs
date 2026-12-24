//! Signing in on another device (OAuth 2.0 Device Authorization Grant,
//! RFC 8628), where this one has no browser to open or the person would
//! rather use their phone's: Picacho asks for a code (§3.1, §3.2), shows
//! it with the address to enter it at (§3.3), and asks for the tokens at
//! the interval the server gives until the person has allowed it there,
//! declined, or the code expired (§3.4, §3.5).
//!
//! Microsoft's accounts (Outlook and Microsoft 365), and JMAP servers and
//! organizations' identity providers whose metadata names a
//! `device_authorization_endpoint`, registering Picacho for the device
//! grant where they register apps (RFC 7591). Google's device sign-in
//! doesn't allow mail scopes, so Gmail isn't offered it.
use super::*;

pub const GRANT_TYPE: &str = "urn:ietf:params:oauth:grant-type:device_code";
const MICROSOFT: &str = "https://login.microsoftonline.com/common/oauth2/v2.0/devicecode";
/// §3.2: the interval when the server names none.
const DEFAULT_INTERVAL: Duration = Duration::from_secs(5);
/// The longest interval and wait taken, whatever the server says.
const MAX_INTERVAL: Duration = Duration::from_secs(60);
const MAX_WAIT: Duration = Duration::from_secs(30 * 60);
/// §5.2's `slow_down` adds this to the interval.
const SLOW_DOWN: Duration = Duration::from_secs(5);
const MAX_USER_CODE: usize = 64;
const MAX_DEVICE_CODE: usize = 4096;
const MAX_URI: usize = 2048;

/// What the person is shown: the code to enter, and where.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Prompt {
    pub user_code: String,
    pub verification_uri: String,
    /// The address with the code in it (§3.3.1), for a link or QR code.
    pub verification_uri_complete: Option<String>,
    /// When the code expires (Unix seconds).
    pub expires_at: i64,
}

struct Pending {
    device_code: zeroize::Zeroizing<String>,
    prompt: Prompt,
    interval: Duration,
    deadline: Instant,
}

fn web_address(text: &str) -> Option<String> {
    let url = url::Url::parse(text).ok()?;
    (text.len() <= MAX_URI
        && (url.scheme() == "https" || cfg!(test))
        && url.host_str().is_some()
        && url.username().is_empty())
    .then(|| text.to_owned())
}

/// Asks `endpoint` for a code (§3.1), authenticated as a token request is.
/// What a server wants of the sign-in (RFC 9470) goes with it: that's only
/// defined for the browser's request, but §3.1 has servers ignore what they
/// don't know.
fn start(
    endpoint: &str,
    client: &TokenClient<'_>,
    scope: &str,
    resource: &str,
    step_up: Option<&step_up::Requirements>,
) -> Result<Pending> {
    let mut fields = Vec::new();
    if !scope.is_empty() {
        fields.push(("scope", scope));
    }
    if !resource.is_empty() {
        fields.push(("resource", resource));
    }
    fields.extend(step_up.into_iter().flat_map(|wanted| wanted.params()));
    let answer = ask_token(endpoint, &fields, client)?;
    if !answer.status.is_success() {
        return Err(refusal(&answer));
    }
    let v = &answer.value;
    let text = |k: &str| v[k].as_str().unwrap_or_default().trim().to_owned();
    let device_code = text("device_code");
    let user_code = text("user_code");
    let unreadable = || anyhow::anyhow!(t!("sync-oauth-device-unreadable"));
    if device_code.is_empty()
        || device_code.len() > MAX_DEVICE_CODE
        || user_code.is_empty()
        || user_code.chars().count() > MAX_USER_CODE
        || user_code.chars().any(char::is_control)
    {
        return Err(unreadable());
    }
    // Microsoft's older endpoints say `verification_url`.
    let verification_uri = web_address(&text("verification_uri"))
        .or_else(|| web_address(&text("verification_url")))
        .ok_or_else(unreadable)?;
    let wait = Duration::from_secs(v["expires_in"].as_u64().unwrap_or(900)).min(MAX_WAIT);
    let interval = v["interval"]
        .as_u64()
        .map_or(DEFAULT_INTERVAL, Duration::from_secs)
        .clamp(Duration::from_secs(1), MAX_INTERVAL);
    Ok(Pending {
        device_code: zeroize::Zeroizing::new(device_code),
        prompt: Prompt {
            user_code,
            verification_uri,
            verification_uri_complete: web_address(&text("verification_uri_complete")),
            expires_at: chrono::Utc::now().timestamp() + wait.as_secs() as i64,
        },
        interval,
        deadline: Instant::now() + wait,
    })
}

/// Asks `token` for the tokens every interval until the person answers
/// on the other device (§3.4, §3.5).
fn wait(
    pending: &Pending,
    token: &str,
    resource: &str,
    client: &TokenClient<'_>,
    cancel: &AtomicBool,
) -> Result<(Secret, serde_json::Value)> {
    let mut interval = pending.interval;
    loop {
        let next = Instant::now() + interval;
        while Instant::now() < next {
            ensure!(
                !cancel.load(Ordering::Relaxed),
                t!("sync-oauth-sign-in-cancelled")
            );
            crate::sys::thread::sleep(Duration::from_millis(100));
        }
        ensure!(
            Instant::now() < pending.deadline,
            t!("sync-oauth-device-expired")
        );
        let mut fields = vec![
            ("grant_type", GRANT_TYPE),
            ("device_code", pending.device_code.as_str()),
        ];
        if !resource.is_empty() {
            fields.push(("resource", resource));
        }
        let answer = match ask_token(token, &fields, client) {
            Ok(answer) => answer,
            // §3.5: a request that didn't reach the server is tried again.
            Err(e) if e.downcast_ref::<reqwest::Error>().is_some() => continue,
            Err(e) => return Err(e),
        };
        if answer.status.is_success() {
            return issued(answer, client);
        }
        match answer.value["error"].as_str() {
            Some("authorization_pending") => {}
            Some("slow_down") => interval = (interval + SLOW_DOWN).min(MAX_INTERVAL),
            Some("access_denied") => bail!(t!("sync-oauth-sign-in-was-cancelled")),
            Some("expired_token") => bail!(t!("sync-oauth-device-expired")),
            _ => return Err(refusal(&answer)),
        }
    }
}

/// What registers Picacho for the device grant (RFC 7591 §2): a public
/// client with no redirect, as none happens.
fn client_metadata() -> serde_json::Value {
    serde_json::json!({
        "client_name": "Picacho",
        "application_type": "native",
        "grant_types": [GRANT_TYPE, "refresh_token"],
        "token_endpoint_auth_method": "none",
    })
}

/// The client id the device grant signs in with at a server that
/// registers apps: kept from an earlier sign-in, else registered now.
/// Apart from the browser's (`registered`), which has a redirect.
fn registered(endpoint: &str) -> Result<String> {
    let kept_as = format!("{endpoint}#device");
    if let Some(kept) = Registration::load(&kept_as) {
        return Ok(kept.client_id);
    }
    let v = http()?
        .post(endpoint)
        .json(&client_metadata())
        .send()
        .with_context(|| t!("sync-oauth-couldnt-reach-the-server-to-register"))?
        .error_for_status()
        .with_context(|| t!("sync-oauth-the-server-didnt-register-picacho-for"))?
        .and_then_bounded_json()?;
    let registration = Registration::from_response(&v, "")?;
    registration.save(&kept_as);
    Ok(registration.client_id)
}

/// Where `account` signs in on another device, if it can: its device
/// and token endpoints, the client, and what's asked for.
struct Route {
    device: String,
    token: String,
    client_id: String,
    client_auth: ClientAuth,
    keys: mtls::KeyMethods,
    scope: String,
    /// The resource the tokens are for (RFC 8707); empty where none is named.
    resource: String,
    issuer: Option<String>,
    dpop: Option<dpop::DpopKey>,
}

fn route(account: &Account, more: &[&str]) -> Result<Route> {
    let from_metadata = |metadata: Metadata, own: String, scope: String| -> Result<Route> {
        let device = metadata
            .device_authorization
            .clone()
            .with_context(|| t!("sync-oauth-device-not-offered"))?;
        // The id a browser sign-in registered is for its redirect only.
        let browsers = metadata
            .registration
            .as_deref()
            .and_then(Registration::load)
            .map(|k| k.client_id);
        let client_id = if !own.is_empty() && browsers.as_ref() != Some(&own) {
            own
        } else if let Some(endpoint) = &metadata.registration {
            registered(endpoint)?
        } else {
            bail!(t!("sync-oauth-device-not-offered"));
        };
        Ok(Route {
            device,
            client_id,
            client_auth: metadata.client_auth,
            keys: metadata.keys.clone(),
            scope,
            resource: String::new(),
            dpop: dpop_for(account, &metadata)?,
            token: metadata.token,
            issuer: metadata.issuer,
        })
    };
    if let Some(sso) = &account.sso {
        let metadata = sso_metadata(&sso.issuer)?;
        let scope = sso_scopes(&metadata.scopes, &account.sso_scope());
        return from_metadata(metadata, account.client_id.clone(), scope);
    }
    match account.provider {
        Provider::Outlook => {
            ensure!(
                !account.client_id.is_empty(),
                t!("sync-oauth-device-not-offered")
            );
            let (_, token, base) = endpoints(account);
            Ok(Route {
                device: MICROSOFT.to_owned(),
                token: token.to_owned(),
                client_id: account.client_id.clone(),
                client_auth: ClientAuth::Post,
                keys: Default::default(),
                scope: std::iter::once(base)
                    .chain(more.iter().copied())
                    .collect::<Vec<_>>()
                    .join(" "),
                resource: String::new(),
                issuer: None,
                dpop: None,
            })
        }
        Provider::Jmap => {
            let found = jmap_sign_in::find(account)?;
            let own = match jmap_client(account).id {
                id if !id.is_empty() => id,
                _ => account.client_id.clone(),
            };
            let route = from_metadata(found.metadata, own, found.scope)?;
            Ok(Route {
                resource: found.resource,
                ..route
            })
        }
        _ => bail!(t!("sync-oauth-device-not-offered")),
    }
}

/// Whether `account` may be offered a sign-in on another device, as far
/// as is known without asking its server: Microsoft's, a JMAP server's or
/// an organization's sign-in (whose metadata says for certain).
pub fn offered(account: &Account) -> bool {
    account.oauth
        && !assertion::uses_service_account(account)
        && (account.sso.is_some()
            || account.provider == Provider::Jmap
            || (account.provider == Provider::Outlook && !account.client_id.is_empty()))
}

/// Signs `account` in on another device, asking for `more` scopes besides
/// the mail ones (Microsoft's). `shown` gets the code to show, and `None`
/// once it's no longer wanted.
pub fn authorize(
    account: &Account,
    more: &[&str],
    cancel: Arc<AtomicBool>,
    shown: &dyn Fn(Option<Prompt>),
) -> Result<Grant> {
    let route = route(account, more)?;
    let client = TokenClient {
        id: &route.client_id,
        secret: &account.client_secret,
        auth: route.client_auth,
        issuer: route.issuer.as_deref().unwrap_or_default(),
        keys: &route.keys,
        dpop: route.dpop.as_ref(),
    };
    // A proof belongs to token requests only (RFC 9449 §5).
    let asking = TokenClient {
        dpop: None,
        ..client
    };
    let step_up = step_up::wanted(&step_up::Holder::account(account));
    let pending = start(
        &route.device,
        &asking,
        &route.scope,
        &route.resource,
        step_up.as_ref(),
    )?;
    shown(Some(pending.prompt.clone()));
    let tokens = wait(&pending, &route.token, &route.resource, &client, &cancel);
    shown(None);
    let tokens = tokens?;
    Ok(Grant {
        code: String::new(),
        redirect: String::new(),
        verifier: String::new(),
        dpop_key: route
            .dpop
            .as_ref()
            .map(|k| k.to_text())
            .transpose()?
            .unwrap_or_default(),
        client_id: route.client_id,
        token: route.token,
        issuer: route.issuer,
        client_auth: route.client_auth,
        keys: route.keys,
        scope: route.scope,
        resource: route.resource,
        tokens: Some(Box::new(tokens)),
        asserted: false,
        step_up,
    })
}

#[cfg(test)]
#[path = "device_tests.rs"]
mod tests;
