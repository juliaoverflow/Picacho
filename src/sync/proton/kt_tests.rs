use super::*;

#[test]
fn the_logs_data_is_whole() {
    let taken = data_taken();
    assert!(taken > 0, "the CT log list says when it was taken");
    let cfg = config(taken);
    assert_eq!(cfg.mode, KtMode::Enforced);
    assert_eq!(cfg.vrf_public_key.len(), 32, "an Ed25519 VRF key");
    assert_eq!(cfg.base_domain, "keytransparency.ch");
    // Let's Encrypt's roots (0) and ZeroSSL's (1), each a certificate.
    for issuer in [0, 1] {
        let roots = &cfg.root_certificates[&issuer];
        assert!(!roots.is_empty());
        for der in roots {
            assert!(x509_parser::parse_x509_certificate(der).is_ok());
        }
    }
    assert!(cfg.ct_logs.len() > 10);
    for log in &cfg.ct_logs {
        assert_eq!(log.log_id.len(), 32, "{}", log.operator);
        assert!(!log.public_key.is_empty() && !log.operator.is_empty());
    }
    let operators: std::collections::HashSet<_> =
        cfg.ct_logs.iter().map(|l| l.operator.as_str()).collect();
    assert!(operators.len() >= 2, "SCTs come from distinct operators");
    assert!(
        cfg.is_exempt_domain("gmail.com") == cfg.exempt_domains.iter().any(|d| d == "gmail.com")
    );
    assert!(cfg.is_exempt_domain("HOTMAIL.COM"));
}

#[test]
fn checks_stop_once_the_data_is_old() {
    let taken = data_taken();
    assert!(data_current(taken + DATA_VALID_FOR));
    assert!(!data_current(taken + DATA_VALID_FOR + 1));
    assert!(!data_current(taken - 2 * 86_400), "a clock set far back");
    assert_eq!(config(taken + DATA_VALID_FOR + 1).mode, KtMode::Disabled);
}

#[test]
fn hex_and_pem_are_read_strictly() {
    assert_eq!(unhex("00ff10"), Some(vec![0, 255, 16]));
    assert_eq!(unhex("0"), None);
    assert_eq!(unhex("zz"), None);
    assert_eq!(
        pem_der("-----BEGIN X-----\nAAEC\n-----END X-----"),
        Some(vec![0, 1, 2])
    );
}
