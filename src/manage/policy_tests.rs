//! An organization's policy: documents read leniently (each key alone,
//! without regard to case, as JSON, plists and the registry give them),
//! sources merged, files checked, and what each setting allows.
use super::*;
use openssl::asn1::Asn1Time;
use openssl::bn::{BigNum, MsbOption};
use openssl::ec::{EcGroup, EcKey};
use openssl::hash::MessageDigest;
use openssl::nid::Nid;
use openssl::pkey::PKey;
use openssl::x509::extension::{BasicConstraints, KeyUsage};
use openssl::x509::{X509, X509NameBuilder};
use serde_json::json;

/// A self-signed authority, valid from yesterday for `days`, as PEM.
fn authority(cn: &str, days: i64) -> String {
    let group = EcGroup::from_curve_name(Nid::X9_62_PRIME256V1).unwrap();
    let key = PKey::from_ec_key(EcKey::generate(&group).unwrap()).unwrap();
    let mut name = X509NameBuilder::new().unwrap();
    name.append_entry_by_text("CN", cn).unwrap();
    let name = name.build();
    let mut b = X509::builder().unwrap();
    b.set_version(2).unwrap();
    let mut serial = BigNum::new().unwrap();
    serial.rand(64, MsbOption::MAYBE_ZERO, false).unwrap();
    b.set_serial_number(&serial.to_asn1_integer().unwrap())
        .unwrap();
    b.set_subject_name(&name).unwrap();
    b.set_issuer_name(&name).unwrap();
    b.set_pubkey(&key).unwrap();
    let now = chrono::Utc::now().timestamp();
    b.set_not_before(&Asn1Time::from_unix(now - 86_400).unwrap())
        .unwrap();
    b.set_not_after(&Asn1Time::from_unix(now + days * 86_400).unwrap())
        .unwrap();
    b.append_extension(BasicConstraints::new().critical().ca().build().unwrap())
        .unwrap();
    b.append_extension(KeyUsage::new().critical().key_cert_sign().build().unwrap())
        .unwrap();
    b.sign(&key, MessageDigest::sha256()).unwrap();
    String::from_utf8(b.build().to_pem().unwrap()).unwrap()
}

fn no_files(path: &Path) -> Result<Vec<u8>, Problem> {
    Err(Problem::Unreadable {
        source: path.display().to_string(),
        error: "no files in this test".into(),
    })
}

#[test]
fn an_empty_document_sets_nothing() {
    let policy = parse(json!({}), &no_files);
    assert!(!policy.sets_anything());
    assert!(policy.problems.is_empty());
    assert!(policy.cloud_allowed(CloudKind::Dropbox));
    assert_eq!(policy.lock_after(3600), 3600);
    assert!(policy.sso_for("ana@corp.example").is_none());
}

#[test]
fn every_setting_is_read_without_regard_to_case() {
    let root = authority("Corp Root", 365);
    let policy = parse(
        json!({
            "requiredatabaseencryption": true,
            "APPLOCK": { "required": true, "MaxTimeoutMinutes": 5 },
            "DisableExternalAI": true,
            "AllowedCloudStorage": ["Nextcloud", "web-dav", "S3"],
            "Proxy": {
                "Mode": "manual", "Kind": "socks5", "Host": "Proxy.Corp.Example",
                "Port": 1080, "Bypass": ["*.corp.example", "10.0.0.0/8"],
                "Mail": false, "Locked": true
            },
            "Certificates": { "Authorities": [root], "SMIMEAuthorities": [] },
            "SingleSignOn": {
                "Domains": "Corp.Example, mail.corp.example",
                "Issuer": "https://login.corp.example/realms/mail/",
                "ClientId": "picacho", "Scope": "openid email"
            }
        }),
        &no_files,
    );
    assert!(policy.problems.is_empty(), "{:?}", policy.problems);
    assert!(policy.require_database_encryption);
    assert!(policy.app_lock_required);
    assert_eq!(policy.app_lock_max_after, Some(300));
    assert_eq!(policy.lock_after(3600), 300, "longer choices are cut");
    assert_eq!(policy.lock_after(60), 60, "shorter ones kept");
    assert!(policy.disable_external_ai);
    assert!(policy.cloud_allowed(CloudKind::Nextcloud));
    assert!(policy.cloud_allowed(CloudKind::WebDav));
    assert!(policy.cloud_allowed(CloudKind::S3));
    assert!(!policy.cloud_allowed(CloudKind::Dropbox));
    assert!(!policy.cloud_allowed(CloudKind::GoogleDrive));
    assert!(
        policy.cloud_allowed(CloudKind::None),
        "none is always allowed"
    );
    let proxy = policy.proxy.as_ref().unwrap();
    assert!(proxy.locked);
    assert_eq!(proxy.settings.mode, crate::sync::proxy::Mode::Manual);
    assert_eq!(proxy.settings.kind, crate::sync::proxy::Kind::Socks5);
    assert_eq!(proxy.settings.host, "proxy.corp.example");
    assert_eq!(proxy.settings.port, 1080);
    assert_eq!(proxy.settings.bypass, "*.corp.example, 10.0.0.0/8");
    assert!(!proxy.settings.mail);
    assert!(!proxy.settings.has_password);
    assert_eq!(policy.authorities.len(), 1);
    assert!(policy.authorities[0].connections && !policy.authorities[0].smime);
    let sso = policy.sso_for("Ana@CORP.example").unwrap();
    assert_eq!(sso.issuer, "https://login.corp.example/realms/mail");
    assert_eq!(sso.client_id, "picacho");
    assert_eq!(sso.scope, "openid email");
    assert!(policy.sso_for("ana@mail.corp.example").is_some());
    assert!(
        policy.sso_for("ana@other.example").is_none(),
        "only its domains"
    );
    assert!(
        policy.sso_for("ana@sub.corp.example").is_none(),
        "subdomains are named"
    );
    assert_eq!(policy.summary().len(), 8);
}

#[test]
fn a_bad_value_leaves_out_its_key_alone() {
    let policy = parse(
        json!({
            "RequireDatabaseEncryption": "maybe",
            "AppLock": { "Required": true, "MaxTimeoutMinutes": 100000 },
            "DisableExternalAI": 1,
            "AllowedCloudStorage": ["dropbox", "floppy"],
            "Proxy": { "Mode": "manual", "Host": "", "Port": 8080 },
            "SingleSignOn": { "Domains": ["corp.example"], "Issuer": "http://login.corp.example" },
            "Colour": "blue",
            "PayloadUUID": "6F2C1B0E-8F7A-4D2B-9C1E-3A5B7D9F1E20",
            "AppLockTypo": { "x": 1 }
        }),
        &no_files,
    );
    assert!(!policy.require_database_encryption);
    assert!(policy.app_lock_required, "its other key still applies");
    assert_eq!(policy.app_lock_max_after, None);
    assert!(policy.disable_external_ai, "a registry DWORD of 1 is on");
    assert_eq!(policy.allowed_cloud_storage, None, "an unknown storage");
    assert!(policy.proxy.is_none(), "a manual proxy needs its server");
    assert!(policy.sso.is_none(), "single sign-on needs https");
    let problems: Vec<Problem> = policy.problems.clone();
    for key in [
        "RequireDatabaseEncryption",
        "AppLock.MaxTimeoutMinutes",
        "AllowedCloudStorage",
        "Proxy.Host",
        "SingleSignOn.Issuer",
    ] {
        assert!(
            problems.contains(&Problem::Invalid { key: key.into() }),
            "{key}: {problems:?}"
        );
    }
    assert!(
        !problems.contains(&Problem::Unknown {
            key: "PayloadUUID".into()
        }),
        "a configuration profile's own keys aren't the policy's"
    );
    for key in ["Colour", "AppLockTypo"] {
        assert!(
            problems.contains(&Problem::Unknown { key: key.into() }),
            "{key}: {problems:?}"
        );
    }
    // Each says what it is.
    assert!(problems.iter().all(|p| !p.message().is_empty()));
}

#[test]
fn a_document_that_isnt_an_object_sets_nothing() {
    for document in [json!([]), json!("policy"), json!(null)] {
        let policy = parse(document, &no_files);
        assert!(!policy.sets_anything());
        assert_eq!(policy.problems.len(), 1);
    }
    assert!(json_document("x", b"[1, 2]").is_err());
    assert!(json_document("x", b"{ not json").is_err());
    assert!(json_document("x", br#"{"DisableExternalAI": true}"#).is_ok());
}

#[test]
fn problems_are_bounded() {
    let mut document = Map::new();
    for i in 0..500 {
        document.insert(format!("Unknown{i}"), json!(i));
    }
    let policy = parse(Value::Object(document), &no_files);
    assert_eq!(policy.problems.len(), MAX_PROBLEMS);
}

#[test]
fn lists_are_bounded() {
    let domains: Vec<String> = (0..=MAX_LIST).map(|i| format!("d{i}.example")).collect();
    let policy = parse(
        json!({ "SingleSignOn": { "Domains": domains, "Issuer": "https://idp.example" } }),
        &no_files,
    );
    assert!(policy.sso.is_none());
}

#[test]
fn cloud_storage_can_be_turned_off_altogether() {
    let policy = parse(json!({ "DisableCloudStorage": true }), &no_files);
    for kind in [
        CloudKind::Nextcloud,
        CloudKind::WebDav,
        CloudKind::GoogleDrive,
        CloudKind::OneDrive,
        CloudKind::Dropbox,
        CloudKind::S3,
        CloudKind::ICloudDrive,
        CloudKind::ProtonDrive,
        CloudKind::TutaDrive,
    ] {
        assert!(!policy.cloud_allowed(kind), "{kind:?}");
    }
    assert!(policy.limits_cloud_storage());
    // An empty list allows none too.
    let none = parse(json!({ "AllowedCloudStorage": [] }), &no_files);
    assert!(!none.cloud_allowed(CloudKind::Nextcloud));
}

#[test]
fn tuta_drive_is_named_in_the_policy() {
    let policy = parse(json!({ "AllowedCloudStorage": ["tuta-drive"] }), &no_files);
    assert!(policy.problems.is_empty(), "{:?}", policy.problems);
    assert!(policy.cloud_allowed(CloudKind::TutaDrive));
    assert!(!policy.cloud_allowed(CloudKind::ProtonDrive));
}

#[test]
fn certificates_are_read_from_files_the_policy_names() {
    let root = authority("Corp Root", 365);
    let smime = authority("Corp S/MIME", 365);
    let expired = authority("Old Root", -1);
    let read = |path: &Path| -> Result<Vec<u8>, Problem> {
        match path.to_str() {
            Some("/etc/pki/corp.pem") => Ok(root.clone().into_bytes()),
            _ => Err(Problem::Unreadable {
                source: path.display().to_string(),
                error: "missing".into(),
            }),
        }
    };
    let policy = parse(
        json!({ "Certificates": {
            "Authorities": { "1": "/etc/pki/corp.pem", "2": "relative.pem", "3": "/etc/pki/missing.pem" },
            "SMIMEAuthorities": [smime, expired]
        } }),
        &read,
    );
    assert_eq!(policy.authorities.len(), 2, "{:?}", policy.problems);
    assert!(policy.authorities.iter().any(|a| a.connections && !a.smime));
    assert!(policy.authorities.iter().any(|a| a.smime && !a.connections));
    // A relative path, a missing file and an expired authority.
    assert_eq!(policy.problems.len(), 3, "{:?}", policy.problems);
    assert!(
        policy
            .problems
            .iter()
            .any(|p| matches!(p, Problem::Certificate { entry, .. } if entry == "relative.pem"))
    );
    assert!(policy.problems.iter().any(
        |p| matches!(p, Problem::Unreadable { source, .. } if source == "/etc/pki/missing.pem")
    ));
}

#[test]
fn sources_merge_with_the_first_winning() {
    let merged = merge(vec![
        json!({ "AppLock": { "Required": true } }),
        json!({ "applock": { "Required": false, "MaxTimeoutMinutes": 1 }, "DisableExternalAI": true }),
        json!("not an object"),
    ]);
    let policy = parse(merged, &no_files);
    assert!(policy.app_lock_required, "the first source's group whole");
    assert_eq!(policy.app_lock_max_after, None);
    assert!(policy.disable_external_ai, "keys only later sources set");
}

/// Group Policy's registry values: DWORDs for switches and numbers,
/// strings, subkeys for groups, ADMX lists as values named 1, 2, 3….
#[test]
fn the_registry_reads_as_a_document() {
    let key = RegKey {
        values: vec![
            (String::new(), RegValue::Text("default".into())),
            ("RequireDatabaseEncryption".into(), RegValue::Number(1)),
            ("DisableExternalAI".into(), RegValue::Number(0)),
        ],
        keys: vec![
            (
                "AppLock".into(),
                RegKey {
                    values: vec![
                        ("Required".into(), RegValue::Number(1)),
                        ("MaxTimeoutMinutes".into(), RegValue::Number(15)),
                    ],
                    keys: vec![],
                },
            ),
            (
                "AllowedCloudStorage".into(),
                RegKey {
                    values: vec![
                        ("2".into(), RegValue::Text("webdav".into())),
                        ("1".into(), RegValue::Text("nextcloud".into())),
                    ],
                    keys: vec![],
                },
            ),
            (
                "SingleSignOn".into(),
                RegKey {
                    values: vec![
                        (
                            "Issuer".into(),
                            RegValue::Text("https://idp.corp.example".into()),
                        ),
                        (
                            "Domains".into(),
                            RegValue::Texts(vec!["corp.example".into(), "".into()]),
                        ),
                    ],
                    keys: vec![],
                },
            ),
            (
                "Proxy".into(),
                RegKey {
                    values: vec![
                        ("Mode".into(), RegValue::Text("pac".into())),
                        (
                            "PacUrl".into(),
                            RegValue::Text("https://wpad.corp.example/proxy.pac".into()),
                        ),
                        ("Locked".into(), RegValue::Number(1)),
                        // The form's fields left empty.
                        ("Host".into(), RegValue::Text(String::new())),
                        ("Port".into(), RegValue::Number(0)),
                    ],
                    keys: vec![],
                },
            ),
        ],
    };
    let mut key = key;
    // A policy turned off leaves its key empty: nothing set.
    key.keys.push(("Certificates".into(), RegKey::default()));
    let document = registry_json(&key);
    assert!(document.get("Certificates").is_none());
    assert_eq!(
        document["AllowedCloudStorage"],
        json!(["nextcloud", "webdav"]),
        "a list, in its numbers' order"
    );
    let policy = parse(document, &no_files);
    assert!(policy.problems.is_empty(), "{:?}", policy.problems);
    assert!(policy.require_database_encryption);
    assert!(!policy.disable_external_ai);
    assert!(policy.app_lock_required);
    assert_eq!(policy.app_lock_max_after, Some(900));
    assert_eq!(
        policy.allowed_cloud_storage,
        Some(vec![CloudKind::Nextcloud, CloudKind::WebDav])
    );
    assert_eq!(policy.sso.unwrap().domains, vec!["corp.example"]);
    let proxy = policy.proxy.unwrap();
    assert!(proxy.locked);
    assert_eq!(proxy.settings.mode, crate::sync::proxy::Mode::Pac);
}

/// Policy files must be the administrators': owned by root and writable by
/// no one else. Files this test makes are the test's user's, so they are
/// refused unless that user is the one asked for.
#[cfg(unix)]
#[test]
fn files_others_can_change_are_refused() {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    let dir = crate::sys::temp_dir().join(format!("picacho-policy-{}", uuid::Uuid::new_v4()));
    crate::sys::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("policy.json");
    crate::sys::fs::write(&path, br#"{"DisableExternalAI": true}"#).unwrap();
    crate::sys::fs::set_permissions(&path, crate::sys::fs::Permissions::from_mode(0o644)).unwrap();
    let me = crate::sys::fs::metadata(&path).unwrap().uid();
    if me != 0 {
        assert!(matches!(
            read_checked(&path, MAX_POLICY_BYTES, &[0]),
            Err(Problem::Insecure { .. })
        ));
    }
    assert!(read_checked(&path, MAX_POLICY_BYTES, &[me]).is_ok());
    // Writable by the group or others: refused whoever owns it.
    for mode in [0o664, 0o646] {
        crate::sys::fs::set_permissions(&path, crate::sys::fs::Permissions::from_mode(mode))
            .unwrap();
        assert!(matches!(
            read_checked(&path, MAX_POLICY_BYTES, &[me]),
            Err(Problem::Insecure { .. })
        ));
    }
    crate::sys::fs::set_permissions(&path, crate::sys::fs::Permissions::from_mode(0o644)).unwrap();
    // Too large: refused, not cut.
    assert!(matches!(
        read_checked(&path, 4, &[me]),
        Err(Problem::Unreadable { .. })
    ));
    // A directory isn't a policy.
    assert!(read_checked(&dir, MAX_POLICY_BYTES, &[me]).is_err());
    // Flatpak's view of the host's root-owned files.
    assert_eq!(
        owners(Path::new("/run/host/etc/picacho/policy.json")),
        &[0, 65534]
    );
    assert_eq!(owners(Path::new("/etc/picacho/policy.json")), &[0]);
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

#[test]
fn tests_set_their_own_policy() {
    assert!(!current().sets_anything(), "the computer's is never read");
    {
        let _policy = testing::set(Policy {
            disable_external_ai: true,
            ..Policy::default()
        });
        assert!(current().disable_external_ai);
    }
    assert!(!current().disable_external_ai);
}

/// Turning encryption off is refused under a policy requiring it, whoever
/// asks.
#[test]
fn the_store_stays_encrypted_under_the_policy() {
    let dir = crate::sys::temp_dir().join(format!("picacho-policy-{}", uuid::Uuid::new_v4()));
    let store = crate::manage::store::Store::open(&dir).unwrap();
    store.set_encrypted(true).unwrap();
    {
        let _policy = testing::set(Policy {
            require_database_encryption: true,
            ..Policy::default()
        });
        assert!(store.set_encrypted(false).is_err());
        assert!(store.encrypted());
    }
    store.set_encrypted(false).unwrap();
    drop(store);
    let _ = crate::sys::fs::remove_dir_all(dir);
}

#[test]
fn certificates_are_bounded() {
    let root = authority("Corp Root", 365);
    let many: Vec<String> = (0..crate::sync::trust::MAX_AUTHORITIES + 5)
        .map(|_| root.clone())
        .collect();
    let policy = parse(
        json!({ "Certificates": { "Authorities": many } }),
        &no_files,
    );
    assert_eq!(policy.authorities.len(), 1, "the same authority once");
    assert!(policy.problems.contains(&Problem::Invalid {
        key: "Certificates.Authorities".into()
    }));
}

#[test]
fn programs_are_bounded_by_the_policy() {
    use crate::manage::automation::Scope;
    let policy = parse(
        json!({
            "disableCLIautomation": true,
            "DisableMCP": "yes",
            "allowedautomationscopes": ["Read_Metadata", "read-body", "read_body"],
        }),
        &no_files,
    );
    assert!(policy.problems.is_empty(), "{:?}", policy.problems);
    assert!(policy.sets_anything());
    assert!(policy.disable_cli_automation && policy.disable_mcp);
    assert_eq!(
        policy.allowed_automation_scopes,
        Some(vec![Scope::ReadMetadata, Scope::ReadBody])
    );
    // `off` is always allowed; others only as named.
    assert!(policy.automation_scope_allowed(Scope::Off));
    assert!(policy.automation_scope_allowed(Scope::ReadBody));
    assert!(!policy.automation_scope_allowed(Scope::TriageAndDrafts));
    // A tier chosen beyond them comes down to the highest below it.
    assert_eq!(policy.automation_scope(Scope::PimWrite), Scope::ReadBody);
    assert_eq!(
        policy.automation_scope(Scope::ReadMetadata),
        Scope::ReadMetadata
    );
    assert_eq!(policy.automation_scope(Scope::Off), Scope::Off);
    assert_eq!(policy.summary().len(), 3);

    // Tiers aren't cumulative in the list: one with a gap allows what it
    // names, and below the tier chosen.
    let gap = parse(
        json!({ "AllowedAutomationScopes": "read_metadata, pim_write" }),
        &no_files,
    );
    assert_eq!(
        gap.automation_scope(Scope::TriageAndDrafts),
        Scope::ReadMetadata
    );
    assert_eq!(gap.automation_scope(Scope::PimWrite), Scope::PimWrite);

    // None set: every tier, and every client.
    let none = parse(json!({}), &no_files);
    assert!(!none.disable_cli_automation && !none.disable_mcp);
    assert_eq!(none.automation_scope(Scope::PimWrite), Scope::PimWrite);

    // An empty list allows `off` alone.
    let empty = parse(json!({ "AllowedAutomationScopes": [] }), &no_files);
    assert_eq!(empty.automation_scope(Scope::PimWrite), Scope::Off);
}

#[test]
fn the_dav_server_can_be_forbidden() {
    let policy = parse(json!({ "disableDavServer": true }), &no_files);
    assert!(policy.problems.is_empty(), "{:?}", policy.problems);
    assert!(policy.disable_dav_server && policy.sets_anything());
    assert_eq!(policy.summary().len(), 1);
    // A value that can't be read forbids it, and says so.
    let unclear = parse(json!({ "DisableDavServer": "maybe" }), &no_files);
    assert!(unclear.disable_dav_server);
    assert!(!unclear.problems.is_empty());
    assert!(!parse(json!({}), &no_files).disable_dav_server);
}

#[test]
fn the_phones_own_apps_can_be_kept_from_picachos_collections() {
    let policy = parse(json!({ "disableSystemBridges": true }), &no_files);
    assert!(policy.problems.is_empty(), "{:?}", policy.problems);
    assert!(policy.disable_system_bridges && policy.sets_anything());
    assert!(!policy.disable_dav_server);
    assert_eq!(policy.summary().len(), 1);
    let unclear = parse(json!({ "DisableSystemBridges": 7 }), &no_files);
    assert!(unclear.disable_system_bridges && !unclear.problems.is_empty());
    // Android's managed configuration holds switches as booleans, read as
    // any source's are.
    let android = parse(
        json!({ "DisableSystemBridges": false, "DisableDavServer": true }),
        &no_files,
    );
    assert!(!android.disable_system_bridges && android.disable_dav_server);
}

#[test]
fn a_mistaken_list_of_tiers_or_switch_allows_none() {
    use crate::manage::automation::Scope;
    let policy = parse(
        json!({
            "AllowedAutomationScopes": ["read_metadata", "everything"],
            "DisableMcp": "maybe",
        }),
        &no_files,
    );
    assert_eq!(policy.allowed_automation_scopes, Some(Vec::new()));
    assert_eq!(policy.automation_scope(Scope::PimWrite), Scope::Off);
    // A switch turning programs off that can't be read turns them off.
    assert!(policy.disable_mcp);
    assert!(!policy.disable_cli_automation);
    // And says so, rather than that it isn't used.
    let said = policy.problems[0].message();
    assert!(said.contains("DisableMcp"), "{said}");
    assert_ne!(
        said,
        Problem::Invalid {
            key: "DisableMcp".into()
        }
        .message()
    );
    assert_eq!(
        policy.problems,
        vec![
            Problem::Restricting {
                key: "DisableMcp".into()
            },
            Problem::Restricting {
                key: "AllowedAutomationScopes".into()
            },
        ]
    );
}

#[test]
fn the_registry_sets_programs_policy() {
    use crate::manage::automation::Scope;
    let key = RegKey {
        values: vec![
            ("DisableCliAutomation".into(), RegValue::Number(0)),
            ("DisableMcp".into(), RegValue::Number(1)),
        ],
        keys: vec![(
            "AllowedAutomationScopes".into(),
            RegKey {
                values: vec![
                    ("1".into(), RegValue::Text("read_metadata".into())),
                    ("2".into(), RegValue::Text("triage_and_drafts".into())),
                ],
                keys: vec![],
            },
        )],
    };
    let policy = parse(registry_json(&key), &no_files);
    assert!(policy.problems.is_empty(), "{:?}", policy.problems);
    assert!(!policy.disable_cli_automation && policy.disable_mcp);
    assert_eq!(
        policy.allowed_automation_scopes,
        Some(vec![Scope::ReadMetadata, Scope::TriageAndDrafts])
    );
}

#[test]
fn each_client_is_capped_by_the_policy() {
    use crate::manage::automation::{Client, Scope};
    let none = Policy::default();
    for client in [Client::Cli, Client::Mcp] {
        assert_eq!(none.client_off(client), None);
        assert_eq!(none.automation_cap(client), Scope::PimWrite);
    }
    let policy = Policy {
        disable_mcp: true,
        allowed_automation_scopes: Some(vec![Scope::ReadMetadata, Scope::ReadBody]),
        ..Policy::default()
    };
    assert_eq!(policy.client_off(Client::Mcp), Some("DisableMcp"));
    assert_eq!(policy.automation_cap(Client::Mcp), Scope::Off);
    assert_eq!(policy.client_off(Client::Cli), None);
    assert_eq!(policy.automation_cap(Client::Cli), Scope::ReadBody);
    let no_cli = Policy {
        disable_cli_automation: true,
        ..Policy::default()
    };
    assert_eq!(no_cli.client_off(Client::Cli), Some("DisableCliAutomation"));
    assert_eq!(no_cli.automation_cap(Client::Cli), Scope::Off);
    assert_eq!(no_cli.automation_cap(Client::Mcp), Scope::PimWrite);
}

/// A program that isn't Picacho's own can't pass for one client to get
/// around the other's switch: it's held to both.
#[test]
fn another_program_is_held_to_both_switches() {
    use crate::manage::automation::{Client, Scope};
    assert_eq!(Policy::default().client_off(Client::Other), None);
    assert_eq!(
        Policy::default().automation_cap(Client::Other),
        Scope::PimWrite
    );
    for (policy, key) in [
        (
            Policy {
                disable_mcp: true,
                ..Policy::default()
            },
            "DisableMcp",
        ),
        (
            Policy {
                disable_cli_automation: true,
                ..Policy::default()
            },
            "DisableCliAutomation",
        ),
    ] {
        assert_eq!(policy.client_off(Client::Other), Some(key));
        assert_eq!(policy.automation_cap(Client::Other), Scope::Off);
    }
}

#[test]
fn model_servers_reach_only_as_far_as_allowed() {
    use crate::sync::model_server::Reach;
    let read = |doc: Value| parse(doc, &no_files);
    assert_eq!(read(json!({})).model_server_reach(), Reach::Network);
    for (value, reach) in [
        ("off", Reach::Off),
        ("Loopback", Reach::Loopback),
        ("this_computer", Reach::Loopback),
        ("network", Reach::Network),
        ("Private Network", Reach::Network),
    ] {
        let policy = read(json!({ "modelservers": value }));
        assert_eq!(policy.model_servers, Some(reach), "{value}");
        assert!(policy.problems.is_empty());
        assert!(policy.sets_anything());
    }
    // An organization keeping mail off other computers keeps it off
    // model servers there too, whatever else it says.
    let policy = read(json!({ "DisableExternalAI": true, "ModelServers": "network" }));
    assert_eq!(policy.model_server_reach(), Reach::Loopback);
    let policy = read(json!({ "DisableExternalAI": true }));
    assert_eq!(policy.model_server_reach(), Reach::Loopback);
    let policy = read(json!({ "DisableExternalAI": true, "ModelServers": "off" }));
    assert_eq!(policy.model_server_reach(), Reach::Off);
    // One that can't be read allows nothing, and says so.
    let policy = read(json!({ "ModelServers": "everywhere" }));
    assert_eq!(policy.model_server_reach(), Reach::Off);
    assert_eq!(
        policy.problems,
        vec![Problem::ModelServersOff {
            key: "ModelServers".into()
        }]
    );
    assert!(policy.problems[0].message().contains("ModelServers"));
    let lines = read(json!({ "ModelServers": "loopback" })).summary();
    assert_eq!(lines.len(), 1);
}

/// RFC 7444 §3: the sensitivities offered, each written as the header is,
/// in a list, or a line each where a source has only text.
#[test]
fn security_labels_are_offered_in_order() {
    let titles = |v: Value| -> (Vec<String>, usize) {
        let p = parse(json!({ "SecurityLabels": v }), &no_files);
        (
            p.security_labels.iter().map(|l| l.title()).collect(),
            p.problems.len(),
        )
    };
    let secret =
        "marking=\"SECRET\"; fgcolor=white; bgcolor=red; type=\":ess\"; label=\"MQYGASkCAQQ=\"";
    let both = (vec!["PUBLIC".to_owned(), "SECRET".to_owned()], 0);
    assert_eq!(titles(json!(["marking=PUBLIC", secret, secret])), both);
    assert_eq!(titles(json!(format!("marking=PUBLIC\n{secret}\n"))), both);
    // Group Policy's list.
    assert_eq!(titles(json!({ "2": secret, "1": "marking=PUBLIC" })), both);
    // What can't be read is named; the rest still offered.
    assert_eq!(
        titles(json!(["marking=PUBLIC", "SECRET", 7])),
        (vec!["PUBLIC".to_owned()], 1)
    );
    let many: Vec<String> = (0..100).map(|i| format!("marking=L{i}")).collect();
    let (labels, problems) = titles(json!(many));
    assert_eq!(labels.len(), crate::manage::security_label::MAX_CONFIGURED);
    assert_eq!(problems, 1);
    let p = parse(json!({ "securitylabels": [secret] }), &no_files);
    assert!(p.sets_anything());
    assert_eq!(
        p.summary(),
        ["Security labels offered when writing: SECRET."]
    );
}
