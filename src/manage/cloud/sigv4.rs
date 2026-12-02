//! AWS Signature Version 4, as S3 and the services speaking its API take
//! it: requests signed in their `Authorization` header, and links signed
//! in their query (presigned), so the secret key itself is never sent.
use chrono::{DateTime, Utc};
use hmac::{KeyInit, Mac};
use sha2::{Digest, Sha256};

/// Everything but RFC 3986's unreserved characters is percent-encoded, as
/// SigV4's canonical form wants (and is sent so, to match it).
pub(crate) const UNRESERVED: &percent_encoding::AsciiSet = &percent_encoding::NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

/// The hash S3 is told stands for a body not hashed (presigned links).
pub(crate) const UNSIGNED_PAYLOAD: &str = "UNSIGNED-PAYLOAD";

pub(crate) fn encode(s: &str) -> String {
    percent_encoding::utf8_percent_encode(s, UNRESERVED).to_string()
}

pub(crate) fn sha256_hex(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    bytes
        .iter()
        .fold(String::with_capacity(bytes.len() * 2), |mut s, b| {
            let _ = write!(s, "{b:02x}");
            s
        })
}

fn hmac(key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut mac = <hmac::Hmac<Sha256> as KeyInit>::new_from_slice(key).expect("any key length");
    mac.update(data);
    mac.finalize().into_bytes().to_vec()
}

/// Who signs, and for which region and service.
pub(crate) struct Signer<'a> {
    pub access_key: &'a str,
    pub secret_key: &'a str,
    pub region: &'a str,
    pub service: &'a str,
}

/// A request to sign: its method, its path and query exactly as they are
/// sent (already in canonical, percent-encoded form), and the headers to
/// sign (names lowercase), `host` among them.
pub(crate) struct Request<'a> {
    pub method: &'a str,
    pub path: &'a str,
    /// `(name, value)`, both already encoded.
    pub query: &'a [(String, String)],
    pub headers: &'a [(String, String)],
    pub payload_hash: &'a str,
}

/// A query in canonical order (by name, then value), as sent.
pub(crate) fn query_string(query: &[(String, String)]) -> String {
    let mut sorted: Vec<&(String, String)> = query.iter().collect();
    sorted.sort();
    sorted
        .iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("&")
}

impl Signer<'_> {
    fn scope(&self, now: DateTime<Utc>) -> String {
        format!(
            "{}/{}/{}/aws4_request",
            now.format("%Y%m%d"),
            self.region,
            self.service
        )
    }

    fn signing_key(&self, now: DateTime<Utc>) -> Vec<u8> {
        let date = hmac(
            format!("AWS4{}", self.secret_key).as_bytes(),
            now.format("%Y%m%d").to_string().as_bytes(),
        );
        let region = hmac(&date, self.region.as_bytes());
        let service = hmac(&region, self.service.as_bytes());
        hmac(&service, b"aws4_request")
    }

    /// The signature of `r` at `now`, and the signed headers' names.
    fn signature(&self, r: &Request, now: DateTime<Utc>) -> (String, String) {
        let mut headers: Vec<(String, String)> = r
            .headers
            .iter()
            .map(|(k, v)| {
                // Values trimmed, inner runs of spaces made one.
                let value = v.split_whitespace().collect::<Vec<_>>().join(" ");
                (k.to_ascii_lowercase(), value)
            })
            .collect();
        headers.sort();
        let canonical_headers: String = headers.iter().map(|(k, v)| format!("{k}:{v}\n")).collect();
        let signed = headers
            .iter()
            .map(|(k, _)| k.as_str())
            .collect::<Vec<_>>()
            .join(";");
        let canonical = format!(
            "{}\n{}\n{}\n{}\n{}\n{}",
            r.method,
            if r.path.is_empty() { "/" } else { r.path },
            query_string(r.query),
            canonical_headers,
            signed,
            r.payload_hash
        );
        let to_sign = format!(
            "AWS4-HMAC-SHA256\n{}\n{}\n{}",
            now.format("%Y%m%dT%H%M%SZ"),
            self.scope(now),
            sha256_hex(canonical.as_bytes())
        );
        let signature = hex(&hmac(&self.signing_key(now), to_sign.as_bytes()));
        (signature, signed)
    }

    /// The `Authorization` header for `r`, which must carry `x-amz-date`
    /// (`now`) and, for S3, `x-amz-content-sha256` among its headers.
    pub fn authorization(&self, r: &Request, now: DateTime<Utc>) -> String {
        let (signature, signed) = self.signature(r, now);
        format!(
            "AWS4-HMAC-SHA256 Credential={}/{},SignedHeaders={signed},Signature={signature}",
            self.access_key,
            self.scope(now)
        )
    }

    /// The query of a link to GET `path` on `host` that works for
    /// `expires` seconds from `now`, signed in itself.
    pub fn presign(&self, host: &str, path: &str, expires: u64, now: DateTime<Utc>) -> String {
        let query = vec![
            ("X-Amz-Algorithm".to_owned(), "AWS4-HMAC-SHA256".to_owned()),
            (
                "X-Amz-Credential".to_owned(),
                encode(&format!("{}/{}", self.access_key, self.scope(now))),
            ),
            (
                "X-Amz-Date".to_owned(),
                now.format("%Y%m%dT%H%M%SZ").to_string(),
            ),
            ("X-Amz-Expires".to_owned(), expires.to_string()),
            ("X-Amz-SignedHeaders".to_owned(), "host".to_owned()),
        ];
        let headers = [("host".to_owned(), host.to_owned())];
        let (signature, _) = self.signature(
            &Request {
                method: "GET",
                path,
                query: &query,
                headers: &headers,
                payload_hash: UNSIGNED_PAYLOAD,
            },
            now,
        );
        // The signature last, as AWS writes its links.
        format!("{}&X-Amz-Signature={signature}", query_string(&query))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// AWS's own examples ("Signature Calculations for the Authorization
    /// Header" and "Authenticating Requests: Using Query Parameters").
    fn signer() -> Signer<'static> {
        Signer {
            access_key: "AKIAIOSFODNN7EXAMPLE",
            secret_key: "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY",
            region: "us-east-1",
            service: "s3",
        }
    }

    fn may_24_2013() -> DateTime<Utc> {
        DateTime::parse_from_rfc3339("2013-05-24T00:00:00Z")
            .unwrap()
            .with_timezone(&Utc)
    }

    #[test]
    fn signs_as_aws_does_a_get() {
        let empty = sha256_hex(b"");
        assert_eq!(
            empty,
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        let headers = [
            (
                "host".to_owned(),
                "examplebucket.s3.amazonaws.com".to_owned(),
            ),
            ("range".to_owned(), "bytes=0-9".to_owned()),
            ("x-amz-content-sha256".to_owned(), empty.clone()),
            ("x-amz-date".to_owned(), "20130524T000000Z".to_owned()),
        ];
        let auth = signer().authorization(
            &Request {
                method: "GET",
                path: "/test.txt",
                query: &[],
                headers: &headers,
                payload_hash: &empty,
            },
            may_24_2013(),
        );
        assert_eq!(
            auth,
            "AWS4-HMAC-SHA256 Credential=AKIAIOSFODNN7EXAMPLE/20130524/us-east-1/s3/aws4_request,SignedHeaders=host;range;x-amz-content-sha256;x-amz-date,Signature=f0e8bdb87c964420e857bd35b5d6ed310bd44f0170aba48dd91039c6036bdb41"
        );
    }

    #[test]
    fn signs_as_aws_does_a_put() {
        let body = b"Welcome to Amazon S3.";
        let hash = sha256_hex(body);
        assert_eq!(
            hash,
            "44ce7dd67c959e0d3524ffac1771dfbba87d2b6b4b4e99e42034a8b803f8b072"
        );
        let headers = [
            (
                "date".to_owned(),
                "Fri, 24 May 2013 00:00:00 GMT".to_owned(),
            ),
            (
                "host".to_owned(),
                "examplebucket.s3.amazonaws.com".to_owned(),
            ),
            ("x-amz-content-sha256".to_owned(), hash.clone()),
            ("x-amz-date".to_owned(), "20130524T000000Z".to_owned()),
            (
                "x-amz-storage-class".to_owned(),
                "REDUCED_REDUNDANCY".to_owned(),
            ),
        ];
        let auth = signer().authorization(
            &Request {
                method: "PUT",
                path: &format!("/{}", encode("test$file.text")),
                query: &[],
                headers: &headers,
                payload_hash: &hash,
            },
            may_24_2013(),
        );
        assert!(
            auth.ends_with(
                "Signature=98ad721746da40c64f1a55b78f14c238d841ea1380cd77a1b5971af0ece108bd"
            ),
            "{auth}"
        );
    }

    #[test]
    fn signs_as_aws_does_a_query() {
        // GET ?lifecycle: a name without a value is signed as `lifecycle=`.
        let empty = sha256_hex(b"");
        let headers = [
            (
                "host".to_owned(),
                "examplebucket.s3.amazonaws.com".to_owned(),
            ),
            ("x-amz-content-sha256".to_owned(), empty.clone()),
            ("x-amz-date".to_owned(), "20130524T000000Z".to_owned()),
        ];
        let auth = signer().authorization(
            &Request {
                method: "GET",
                path: "/",
                query: &[("lifecycle".to_owned(), String::new())],
                headers: &headers,
                payload_hash: &empty,
            },
            may_24_2013(),
        );
        assert!(
            auth.ends_with(
                "Signature=fea454ca298b7da1c68078a5d1bdbfbbe0d65c699e0f91ac7a200a0136783543"
            ),
            "{auth}"
        );
    }

    #[test]
    fn presigns_as_aws_does() {
        let query = signer().presign(
            "examplebucket.s3.amazonaws.com",
            "/test.txt",
            86400,
            may_24_2013(),
        );
        assert_eq!(
            query,
            "X-Amz-Algorithm=AWS4-HMAC-SHA256&X-Amz-Credential=AKIAIOSFODNN7EXAMPLE%2F20130524%2Fus-east-1%2Fs3%2Faws4_request&X-Amz-Date=20130524T000000Z&X-Amz-Expires=86400&X-Amz-SignedHeaders=host&X-Amz-Signature=aeeed9bbccd4d02ee5c0109b86d86835f995330da4c265957d157751f604d404"
        );
    }

    #[test]
    fn names_are_encoded_as_sigv4_wants() {
        assert_eq!(encode("a b+c/é~_.-"), "a%20b%2Bc%2F%C3%A9~_.-");
        assert_eq!(
            query_string(&[
                ("uploadId".into(), "x".into()),
                ("partNumber".into(), "2".into())
            ]),
            "partNumber=2&uploadId=x"
        );
    }
}
