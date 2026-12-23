//! The redacted diagnostic bundle (Settings → Developer → Sync Diagnostics → Export
//! Redacted Diagnostic Bundle): a ZIP file to attach to a bug report.
//!
//! - `README.txt`: what it holds, and what was taken out.
//! - `summary.txt`: the same as the JSON, for reading.
//! - `diagnostics.json`: the build and platform; each account (named
//!   `account-1`…, its provider and how it signs in, never with what), its
//!   servers with their capabilities and the RFCs they come from, their
//!   last TLS handshakes, its recent syncs with their durations and errors,
//!   connections lately refused for their certificates, and the checks run
//!   this session (TLS, DANE, MTA-STS, TLS-RPT); the certificate
//!   exceptions' servers.
//! - `logs/<name>.txt`: Picacho's own lines (and panics) from the end of
//!   each log, nothing a library logged.
//!
//! Everything free-form (errors, greetings, log lines, certificates'
//! names) goes through `Redactor`; credentials, tokens and keys are never
//! read to begin with, and there is no mail in it at all. Each part is
//! bounded, so the file stays small whatever the logs hold.
use super::checks::{Accepted, Checks, DaneVerdict, Dnssec, StsMode};
use super::redact::Redactor;
use super::{AccountReport, Role};
use crate::manage::model::Account;
use crate::sync::health::{Certificate, Handshake, Server};
use anyhow::Result;
use serde_json::{Value, json};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

/// How much of a log's end is read, and the most of its lines kept.
const LOG_TAIL_BYTES: u64 = 512 * 1024;
const LOG_LINES: usize = 400;
/// The longest log line kept.
const LOG_LINE: usize = 500;

/// What goes into a bundle.
pub struct Inputs<'a> {
    /// The build, platform and settings' sources (no values).
    pub app: String,
    pub accounts: &'a [Account],
    /// One per account, in the same order.
    pub reports: &'a [AccountReport],
    /// The checks run this session, any accounts'.
    pub checks: &'a [Checks],
    /// Logs to excerpt: (name, path).
    pub logs: Vec<(String, PathBuf)>,
    /// The certificate exceptions' servers (host, port).
    pub exceptions: Vec<(String, u16)>,
}

/// The bundle's file name, by when it is made.
pub fn file_name(now: chrono::DateTime<chrono::Local>) -> String {
    format!("picacho-diagnostics-{}.zip", now.format("%Y%m%d-%H%M%S"))
}

fn time(at: i64) -> String {
    chrono::DateTime::from_timestamp(at, 0)
        .map(|t| t.format("%Y-%m-%dT%H:%M:%SZ").to_string())
        .unwrap_or_default()
}

fn sign_in(a: &Account) -> &'static str {
    if !a.client_certificate.is_empty() {
        "client certificate"
    } else if a.kerberos {
        "Kerberos"
    } else if a.oauth {
        "OAuth"
    } else if a.zero_access.as_ref().is_some_and(|z| z.app_password) {
        "app password"
    } else {
        "password"
    }
}

fn role(role: &Role, r: &Redactor) -> String {
    match role {
        Role::Incoming => "incoming".into(),
        Role::Outgoing => "outgoing".into(),
        Role::Api => "api".into(),
        Role::IdentityOutgoing { email } => format!("outgoing for {}", r.text(email)),
        Role::Other => "other".into(),
    }
}

fn certificate(c: &Certificate, r: &Redactor) -> Value {
    json!({
        "subject": r.text(&c.subject),
        "issuer": r.text(&c.issuer),
        "not_before": time(c.not_before),
        "not_after": time(c.not_after),
        "sha256": c.sha256,
        "names": c.names.iter().map(|n| r.text(n)).collect::<Vec<_>>(),
        "self_issued": c.self_issued,
    })
}

fn handshake(h: &Handshake, r: &Redactor) -> Value {
    json!({
        "at": time(h.at),
        "upgrade": format!("{:?}", h.upgrade),
        "version": h.version,
        "cipher": h.cipher,
        "certificate": h.certificate.as_ref().map(|c| certificate(c, r)),
        "accepted_by_exception": h.exception,
        "client_certificate_presented": h.client_certificate,
        "pinned": h.pinned,
        "handshake_ms": h.millis,
        "error": h.error.as_deref().map(|e| r.text(e)),
    })
}

fn server(s: &Server, r: &Redactor) -> Value {
    json!({
        "heard": time(s.at),
        "capabilities": s.capabilities.iter().map(|c| json!({
            "name": r.text(c),
            "rfc": crate::sync::health::rfc(s.protocol, c),
        })).collect::<Vec<_>>(),
        "sasl": s.sasl,
        "details": s.details.iter().map(|(k, v)| json!({"name": k, "value": r.text(v)})).collect::<Vec<_>>(),
    })
}

fn dnssec(d: Dnssec) -> &'static str {
    match d {
        Dnssec::Secure => "secure",
        Dnssec::Insecure => "insecure",
        Dnssec::Bogus => "bogus",
    }
}

/// The resolver's reasons, their text as any server's.
fn dns_json(reasons: &[crate::sync::dns::ede::Reason], r: &Redactor) -> Value {
    reasons
        .iter()
        .map(|d| json!({ "code": d.code, "text": r.text(&d.text) }))
        .collect()
}

fn checks_json(c: &Checks, r: &Redactor) -> Value {
    let endpoints: Vec<Value> = c
        .endpoints
        .iter()
        .map(|e| {
            json!({
                "server": format!("{}:{}", e.endpoint.host, e.endpoint.port),
                "protocol": e.endpoint.protocol.label(),
                "dns_errors": dns_json(&e.dns, r),
                "tls": match &e.tls {
                    Ok(t) => json!({
                        "version": t.version,
                        "cipher": t.cipher,
                        "chain": t.chain.iter().map(|c| certificate(c, r)).collect::<Vec<_>>(),
                        "problems": t.problems.iter().map(|p| r.text(p)).collect::<Vec<_>>(),
                        "accepted": match &t.accepted {
                            Accepted::Verified => "verified".to_owned(),
                            Accepted::Exception => "exception".to_owned(),
                            Accepted::Refused(why) => format!("refused: {}", r.text(why)),
                        },
                    }),
                    Err(e) => json!({ "error": r.text(e) }),
                },
                "dane": match &e.dane {
                    Ok(d) => json!({
                        "name": d.name,
                        "dnssec": dnssec(d.dnssec),
                        "records": d.records,
                        "verdict": match &d.verdict {
                            DaneVerdict::NoRecords => "no records".to_owned(),
                            DaneVerdict::Unsigned => "records, unsigned".to_owned(),
                            DaneVerdict::Bogus => "bogus".to_owned(),
                            DaneVerdict::Matched(record) => format!("matched {record}"),
                            DaneVerdict::Mismatch => "mismatch".to_owned(),
                            DaneVerdict::Unusable => "unusable records".to_owned(),
                            DaneVerdict::NotCompared => "not compared".to_owned(),
                        },
                    }),
                    Err(e) => json!({ "error": r.text(e) }),
                },
            })
        })
        .collect();
    let domain = c.domain.as_ref().map(|d| {
        json!({
            "domain": d.domain,
            "dns_errors": dns_json(&d.dns, r),
            "mx": match &d.mx {
                Ok((hosts, sec)) => json!({
                    "hosts": hosts.iter().map(|(p, h)| format!("{p} {h}")).collect::<Vec<_>>(),
                    "dnssec": dnssec(*sec),
                }),
                Err(e) => json!({ "error": r.text(e) }),
            },
            "mta_sts": match &d.mta_sts {
                Ok(None) => json!(null),
                Ok(Some(sts)) => json!({
                    "id": sts.id,
                    "policy": match &sts.policy {
                        Ok(p) => json!({
                            "mode": match p.mode {
                                StsMode::Enforce => "enforce",
                                StsMode::Testing => "testing",
                                StsMode::None => "none",
                            },
                            "mx": p.mx,
                            "max_age": p.max_age,
                            "mx_not_covered": p.uncovered,
                        }),
                        Err(e) => json!({ "error": r.text(e) }),
                    },
                }),
                Err(e) => json!({ "error": r.text(e) }),
            },
            "tls_rpt": match &d.tls_rpt {
                Ok(found) => json!(found.as_ref().map(|list| list.iter().map(|u| r.text(u)).collect::<Vec<_>>())),
                Err(e) => json!({ "error": r.text(e) }),
            },
            "mx_dane": d.mx_dane.iter().map(|m| match m {
                Ok(m) => json!({
                    "host": m.host,
                    "dnssec": dnssec(m.dnssec),
                    "records": m.records,
                    "usable": m.usable,
                }),
                Err((host, e)) => json!({ "host": host, "error": r.text(e) }),
            }).collect::<Vec<_>>(),
            "spf": match &d.spf {
                Ok(None) => json!(null),
                Ok(Some(spf)) => json!({
                    "record": r.text(&spf.record),
                    "all": spf.all.map(String::from),
                    "lookups": spf.lookups,
                    "problems": spf.problems.iter().map(|p| r.text(&format!("{p:?}"))).collect::<Vec<_>>(),
                }),
                Err(e) => json!({ "error": r.text(e) }),
            },
            "dkim": match &d.dkim {
                Ok(keys) => json!({
                    "selectors_tried": d.selectors_tried,
                    "keys": keys.iter().map(|k| json!({
                        "selector": k.selector,
                        "kind": k.kind,
                        "bits": k.bits,
                        "revoked": k.revoked,
                        "testing": k.testing,
                        "broken": k.broken,
                    })).collect::<Vec<_>>(),
                }),
                Err(e) => json!({ "error": r.text(e) }),
            },
            "dmarc": match &d.dmarc {
                Ok(None) => json!(null),
                Ok(Some(m)) => json!({
                    "at": m.at,
                    "policy": m.policy,
                    "subdomain_policy": m.subdomain_policy,
                    "pct": m.percent,
                    "rua": m.rua.iter().map(|u| r.text(u)).collect::<Vec<_>>(),
                    "rua_not_authorized": m.unauthorized.len(),
                    "strict_dkim": m.strict_dkim,
                    "strict_spf": m.strict_spf,
                }),
                Err(e) => json!({ "error": r.text(e) }),
            },
            "bimi": match &d.bimi {
                Ok(None) => json!(null),
                Ok(Some(b)) => json!({
                    "at": b.at,
                    "location_valid": b.location_valid,
                    "mark": match &b.mark {
                        None => json!(null),
                        Some(Ok((kind, _, until))) => json!({ "kind": format!("{kind:?}"), "until": time(*until) }),
                        Some(Err(e)) => json!({ "error": r.text(e) }),
                    },
                }),
                Err(e) => json!({ "error": r.text(e) }),
            },
            // Whether a key is served, never whose or which.
            "wkd": match &d.wkd {
                Ok(w) => json!({
                    "method": w.method.map(|m| format!("{m:?}")),
                    "key_served": w.key.is_some(),
                    "key_usable": matches!(w.key, Some(Some(_))),
                }),
                Err(e) => json!({ "error": r.text(e) }),
            },
            "blocklists": match &d.blocklists {
                Ok(b) => json!({
                    "checked": b.subjects.len(),
                    "usable": b.usable,
                    "unusable": b.unusable,
                    "listed": b.listings.iter().map(|l| json!({
                        "list": l.list,
                        "subject": r.text(&l.subject.label()),
                        "codes": l.codes.iter().map(ToString::to_string).collect::<Vec<_>>(),
                    })).collect::<Vec<_>>(),
                }),
                Err(e) => json!({ "error": r.text(e) }),
            },
        })
    });
    json!({
        "at": time(c.at),
        "servers": endpoints,
        "domain": domain,
    })
}

/// An account's part of the bundle; with no account (`None`), the
/// calendar and contacts sources that use none (`diagnostics::PIM`).
fn account_json(
    n: usize,
    a: Option<&Account>,
    report: Option<&AccountReport>,
    checks: Option<&Checks>,
    r: &Redactor,
) -> Value {
    let servers: Vec<Value> = report
        .map(|report| {
            report
                .endpoints
                .iter()
                .map(|e| {
                    json!({
                        "role": role(&e.endpoint.role, r),
                        "protocol": e.endpoint.protocol.label(),
                        "rfc": e.endpoint.protocol.rfc(),
                        "host": e.endpoint.host,
                        "port": e.endpoint.port,
                        "security": format!("{:?}", e.endpoint.upgrade),
                        "last_handshake": e.handshake.as_ref().map(|h| handshake(h, r)),
                        "said": e.server.as_ref().map(|s| server(s, r)),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    let runs: Vec<Value> = report
        .map(|report| {
            report
                .runs
                .iter()
                .map(|run| {
                    json!({
                        "kind": run.kind,
                        "protocol": run.protocol,
                        "scope": r.scope(&run.scope),
                        "started": time(run.started),
                        "ms": run.millis,
                        "ok": run.ok,
                        "error": run.error.as_deref().map(|e| r.text(e)),
                        "retried": run.retried,
                        "count": run.count,
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    let stats = report.map(|report| {
        let s = &report.stats;
        json!({
            "runs": s.runs,
            "failures": s.failures,
            "failing_for": s.failing_for,
            "last_success": s.last_success.map(time),
            "last_failure": s.last_failure.as_ref().map(|(at, e)| json!({"at": time(*at), "error": r.text(e)})),
            "median_ms": s.median_millis,
            "slowest_ms": s.slowest_millis,
        })
    });
    let rejections: Vec<Value> = report
        .map(|report| {
            report
                .rejections
                .iter()
                .map(|x| {
                    json!({
                        "server": format!("{}:{}", x.host, x.port),
                        "at": time(x.at),
                        "error": r.text(&x.error),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    let mut out = json!({
        "servers": servers,
        "runs": runs,
        "stats": stats,
        "certificate_rejections": rejections,
        "checks": checks.map(|c| checks_json(c, r)),
    });
    if let (Some(a), Some(map)) = (a, out.as_object_mut()) {
        map.insert("account".into(), json!(format!("account-{n}")));
        map.insert("provider".into(), json!(a.provider.label()));
        map.insert("service".into(), json!(format!("{:?}", a.service)));
        map.insert("sign_in".into(), json!(sign_in(a)));
        map.insert(
            "email_domain".into(),
            json!(
                a.email
                    .rsplit_once('@')
                    .map(|(_, d)| d.to_ascii_lowercase())
            ),
        );
    }
    out
}

/// The bundle's JSON document.
pub fn document(inputs: &Inputs<'_>, r: &Redactor, created: i64) -> Value {
    let accounts: Vec<Value> = inputs
        .accounts
        .iter()
        .enumerate()
        .map(|(i, a)| {
            let report = inputs.reports.iter().find(|x| x.account == a.id);
            let checks = inputs.checks.iter().find(|c| c.account == a.id);
            account_json(i + 1, Some(a), report, checks, r)
        })
        .collect();
    let pim = super::PIM;
    let calendars_and_contacts = inputs
        .reports
        .iter()
        .find(|x| x.account == pim)
        .map(|report| {
            let checks = inputs.checks.iter().find(|c| c.account == pim);
            account_json(0, None, Some(report), checks, r)
        });
    json!({
        "format": 1,
        "created": time(created),
        "app": inputs.app.lines().map(|l| r.text(l)).collect::<Vec<_>>(),
        "accounts": accounts,
        "calendars_and_contacts": calendars_and_contacts,
        "certificate_exceptions": inputs.exceptions.iter().map(|(h, p)| format!("{h}:{p}")).collect::<Vec<_>>(),
    })
}

/// The JSON document as plain text, for reading.
pub fn summary(doc: &Value) -> String {
    fn walk(value: &Value, indent: usize, out: &mut String) {
        let pad = "  ".repeat(indent);
        match value {
            Value::Object(map) => {
                for (key, v) in map {
                    match v {
                        Value::Null => {}
                        Value::Object(_) => {
                            out.push_str(&format!("{pad}{key}:\n"));
                            walk(v, indent + 1, out);
                        }
                        Value::Array(items) if items.is_empty() => {}
                        Value::Array(items)
                            if items.iter().all(|i| !i.is_object() && !i.is_array()) =>
                        {
                            let line: Vec<String> = items.iter().map(scalar).collect();
                            out.push_str(&format!("{pad}{key}: {}\n", line.join(", ")));
                        }
                        Value::Array(items) => {
                            out.push_str(&format!("{pad}{key}:\n"));
                            for item in items {
                                out.push_str(&format!("{pad}  -\n"));
                                walk(item, indent + 2, out);
                            }
                        }
                        _ => out.push_str(&format!("{pad}{key}: {}\n", scalar(v))),
                    }
                }
            }
            Value::Array(items) => {
                for item in items {
                    walk(item, indent, out);
                }
            }
            v => out.push_str(&format!("{pad}{}\n", scalar(v))),
        }
    }
    fn scalar(v: &Value) -> String {
        match v {
            Value::String(s) => s.clone(),
            other => other.to_string(),
        }
    }
    let mut out = String::new();
    walk(doc, 0, &mut out);
    out
}

/// Picacho's own lines from the end of a log (and panics), scrubbed.
pub fn log_excerpt(path: &Path, r: &Redactor) -> Option<String> {
    let mut file = crate::sys::fs::File::open(path).ok()?;
    let len = file.metadata().ok()?.len();
    let start = len.saturating_sub(LOG_TAIL_BYTES);
    file.seek(SeekFrom::Start(start)).ok()?;
    let mut bytes = Vec::with_capacity(usize::try_from(len - start).unwrap_or(0));
    file.take(LOG_TAIL_BYTES).read_to_end(&mut bytes).ok()?;
    let text = String::from_utf8_lossy(&bytes);
    let mut lines: Vec<&str> = text.lines().collect();
    // The first line read may have begun before what was read.
    if start > 0 && !lines.is_empty() {
        lines.remove(0);
    }
    let own: Vec<&str> = lines
        .into_iter()
        .filter(|l| l.contains("Picacho") || l.contains("panicked at"))
        .collect();
    let from = own.len().saturating_sub(LOG_LINES);
    Some(
        own[from..]
            .iter()
            .map(|l| {
                let line: String = l.chars().take(LOG_LINE).collect();
                r.text(&line)
            })
            .collect::<Vec<_>>()
            .join("\n"),
    )
}

const README: &str = "Picacho diagnostic bundle
=========================

This file was made by Settings > Developer > Sync Diagnostics > Export
Redacted Diagnostic Bundle, to help diagnose problems with mail servers. It
holds:

- diagnostics.json and summary.txt: the app's build and platform; for each
  account (named account-1, account-2...), its provider and how it signs in
  (never with what), its servers and what they say they can do (with the
  RFCs that define it), how Picacho's connections to them were secured
  (TLS version, cipher suite, certificate), its recent syncs (how long each
  took, and their errors), and the results of the security checks (TLS,
  DANE, MTA-STS, TLS-RPT) run before exporting; the same for the calendars
  and contacts that use no mail account (their names as <source-1>...).
- logs/: Picacho's own messages from the end of its logs.

Taken out before writing:

- passwords, sign-in tokens, keys and cookies, and anything that looks like
  one (Authorization headers, password=..., long runs of base64 or hex);
- your addresses, user names and names (as <account-1>, <user-1>,
  <name-1>), other people's addresses but their domains (<address-2>@...),
  IP addresses but your servers', and your folders' names (<folder-1>);
- all mail: no message, subject or attachment is included.

Server names, certificates and capabilities are kept: they are what anyone
connecting to those servers sees, and what diagnosing needs.
";

/// Writes the bundle to `path` (a ZIP file), readable by this user alone
/// where the system has permissions. A bundle that can't be written whole
/// is removed rather than left half written.
pub fn write(path: &Path, inputs: &Inputs<'_>) -> Result<()> {
    let written = write_zip(path, inputs);
    if written.is_err() {
        let _ = crate::sys::fs::remove_file(path);
    }
    written
}

fn write_zip(path: &Path, inputs: &Inputs<'_>) -> Result<()> {
    let r = Redactor::new(inputs.accounts);
    let created = chrono::Utc::now().timestamp();
    let doc = document(inputs, &r, created);
    let mut open = crate::sys::fs::OpenOptions::new();
    open.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        open.mode(0o600);
    }
    let file = open.open(path)?;
    let mut zip = zip::ZipWriter::new(std::io::BufWriter::new(file));
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .unix_permissions(0o600);
    zip.start_file("README.txt", options)?;
    zip.write_all(README.as_bytes())?;
    zip.start_file("summary.txt", options)?;
    zip.write_all(summary(&doc).as_bytes())?;
    zip.start_file("diagnostics.json", options)?;
    zip.write_all(serde_json::to_string_pretty(&doc)?.as_bytes())?;
    for (name, log) in &inputs.logs {
        if let Some(excerpt) = log_excerpt(log, &r) {
            // A plain file name of its own, whatever the log was called.
            let safe: String = name
                .chars()
                .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
                .take(64)
                .collect();
            zip.start_file(format!("logs/{safe}.txt"), options)?;
            zip.write_all(excerpt.as_bytes())?;
        }
    }
    zip.finish()?.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manage::diagnostics::{RunStats, endpoints, report_from};
    use crate::manage::model::Provider;
    use crate::manage::store::SyncRun;
    use crate::sync::health::Protocol;
    use crate::sync::trust::Upgrade;

    fn account() -> Account {
        let mut a = Account::new(Provider::Imap);
        a.id = "a1".into();
        a.email = "ana.lima@example.com".into();
        a.name = "Ana Lima".into();
        a.client_secret = "client-secret-value-123".into();
        a.incoming_host = "imap.example.com".into();
        a.incoming_port = 993;
        a.smtp_host = "smtp.example.com".into();
        a.smtp_port = 465;
        a
    }

    #[test]
    fn the_bundle_holds_diagnostics_without_secrets_people_or_mail() {
        let a = account();
        let dir = crate::sys::temp_dir().join(format!("picacho-bundle-{}", uuid::Uuid::new_v4()));
        crate::sys::fs::create_dir_all(&dir).unwrap();
        let log = dir.join("picacho.log");
        crate::sys::fs::write(
            &log,
            "noise from a library about ana.lima@example.com\n\
             Picacho: couldn't sync: a1 LOGIN ana.lima@example.com hunter22\n\
             Picacho: token=abcdef0123456789 refused for Ana Lima\n",
        )
        .unwrap();
        let mut server = Server::new(
            Protocol::Imap,
            "imap.example.com",
            993,
            ["IMAP4rev1", "CONDSTORE", "IDLE"],
            ["PLAIN"],
        );
        server.account = "a1".into();
        server = server.detail("greeting", "Dovecot ready for ana.lima@example.com.");
        let handshake = Handshake {
            host: "imap.example.com".into(),
            port: 993,
            upgrade: Upgrade::None,
            version: Some("TLS 1.3".into()),
            cipher: Some("TLS_AES_256_GCM_SHA384".into()),
            certificate: None,
            exception: false,
            client_certificate: false,
            pinned: false,
            millis: Some(42),
            error: None,
            at: 1_700_000_000,
        };
        let runs = vec![SyncRun {
            account: "a1".into(),
            kind: "sync".into(),
            protocol: "IMAP".into(),
            scope: "remote:Medical results".into(),
            started: 1_700_000_000,
            millis: 900,
            ok: false,
            error: Some(
                "Authentication failed for ana.lima@example.com: Bearer ya29.abcdefghijkl".into(),
            ),
            retried: true,
            count: None,
        }];
        let report = report_from(&a, &[handshake], &[server], runs, &[]);
        assert_eq!(report.endpoints.len(), endpoints(&a).len());
        // A name server's own words are scrubbed as any server's are.
        let mut domain = super::super::checks::sample_domain_check();
        domain.dns = vec![crate::sync::dns::ede::Reason {
            code: 15,
            text: "blocked for ana.lima@example.com".into(),
        }];
        let checks = Checks {
            account: "a1".into(),
            at: 1_700_000_000,
            endpoints: Vec::new(),
            domain: Some(domain),
        };
        let inputs = Inputs {
            app: "Picacho 0.2.0 (stable)".into(),
            accounts: std::slice::from_ref(&a),
            reports: std::slice::from_ref(&report),
            checks: std::slice::from_ref(&checks),
            logs: vec![("picacho".into(), log.clone())],
            exceptions: vec![("nas.local".into(), 993)],
        };
        let path = dir.join(file_name(chrono::Local::now()));
        write(&path, &inputs).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            let mode = crate::sys::fs::metadata(&path)
                .unwrap()
                .permissions()
                .mode();
            assert_eq!(mode & 0o077, 0, "{mode:o}");
        }
        let mut archive = zip::ZipArchive::new(crate::sys::fs::File::open(&path).unwrap()).unwrap();
        let mut everything = String::new();
        let mut names = Vec::new();
        for i in 0..archive.len() {
            let mut entry = archive.by_index(i).unwrap();
            names.push(entry.name().unwrap().to_string());
            entry.read_to_string(&mut everything).unwrap();
        }
        assert_eq!(
            names,
            [
                "README.txt",
                "summary.txt",
                "diagnostics.json",
                "logs/picacho.txt"
            ]
        );
        for secret in [
            "ana.lima",
            "Ana Lima",
            "hunter22",
            "abcdef0123456789",
            "ya29",
            "client-secret-value",
            "Medical results",
            "noise from a library",
        ] {
            assert!(!everything.contains(secret), "{secret} in the bundle");
        }
        for kept in [
            "imap.example.com",
            "CONDSTORE",
            "7162",
            "TLS 1.3",
            "TLS_AES_256_GCM_SHA384",
            "Dovecot ready for <account-1>@example.com.",
            "<folder-1>",
            "nas.local:993",
            "account-1",
            "blocked for <account-1>@example.com",
        ] {
            assert!(everything.contains(kept), "{kept} not in the bundle");
        }
        let doc: Value = {
            let mut entry = archive.by_name("diagnostics.json").unwrap();
            let mut text = String::new();
            entry.read_to_string(&mut text).unwrap();
            serde_json::from_str(&text).unwrap()
        };
        assert_eq!(doc["accounts"][0]["sign_in"], "password");
        assert_eq!(doc["accounts"][0]["runs"][0]["retried"], true);
        assert_eq!(doc["accounts"][0]["stats"]["failing_for"], 1);
        let _ = RunStats::default();
        let _ = crate::sys::fs::remove_dir_all(dir);
    }

    /// The calendar and contacts sources that use no mail account have a
    /// section of their own, their names as placeholders.
    #[test]
    fn calendars_and_contacts_have_their_own_section() {
        let pim = crate::manage::diagnostics::AccountReport {
            account: crate::manage::diagnostics::PIM.into(),
            endpoints: Vec::new(),
            runs: vec![SyncRun {
                account: crate::manage::diagnostics::PIM.into(),
                kind: "calendar".into(),
                protocol: "CalDAV".into(),
                scope: "source:Ana's book club".into(),
                started: 1_700_000_000,
                millis: 300,
                ok: true,
                error: None,
                retried: false,
                count: Some(12),
            }],
            stats: RunStats::default(),
            rejections: Vec::new(),
        };
        let inputs = Inputs {
            app: String::new(),
            accounts: &[],
            reports: std::slice::from_ref(&pim),
            checks: &[],
            logs: Vec::new(),
            exceptions: Vec::new(),
        };
        let doc = document(&inputs, &Redactor::new(&[]), 0);
        let section = &doc["calendars_and_contacts"];
        assert_eq!(section["runs"][0]["kind"], "calendar");
        assert_eq!(section["runs"][0]["scope"], "source:<source-1>");
        assert!(section.get("provider").is_none());
        assert!(!doc.to_string().contains("book club"));
        assert!(
            document(
                &Inputs {
                    reports: &[],
                    ..inputs
                },
                &Redactor::new(&[]),
                0
            )["calendars_and_contacts"]
                .is_null()
        );
    }

    #[test]
    fn summaries_read_as_indented_text() {
        let doc =
            json!({"a": 1, "b": {"c": "d", "e": [1, 2]}, "f": [{"g": null, "h": "i"}], "j": null});
        assert_eq!(
            summary(&doc),
            "a: 1\nb:\n  c: d\n  e: 1, 2\nf:\n  -\n    h: i\n"
        );
    }

    #[test]
    fn log_excerpts_are_bounded() {
        let a = account();
        let r = Redactor::new(std::slice::from_ref(&a));
        let dir = crate::sys::temp_dir().join(format!("picacho-log-{}", uuid::Uuid::new_v4()));
        crate::sys::fs::create_dir_all(&dir).unwrap();
        let log = dir.join("big.log");
        let line = format!("Picacho: {}\n", "x".repeat(2000));
        crate::sys::fs::write(&log, line.repeat(1000)).unwrap();
        let excerpt = log_excerpt(&log, &r).unwrap();
        assert!(excerpt.lines().count() <= LOG_LINES);
        assert!(excerpt.lines().all(|l| l.chars().count() <= LOG_LINE + 1));
        assert_eq!(log_excerpt(&dir.join("missing.log"), &r), None);
        let _ = crate::sys::fs::remove_dir_all(dir);
    }
}
