use super::*;

#[test]
fn pins_parse_and_stay_apart() {
    let direct = pinning::parse_pins(&pins()).unwrap();
    let relays = pinning::parse_pins(&alt_pins()).unwrap();
    assert_eq!(direct.len(), API_TLS_PINS.len());
    assert_eq!(relays.len(), ALT_TLS_PINS.len());
    assert!(
        direct.iter().all(|p| !relays.contains(p)),
        "a relay's key never stands for Proton's API host"
    );
    assert!(pinned_tls(&pins()).is_ok());
}

#[test]
fn relays_are_told_by_their_domain() {
    assert!(is_relay(
        "https://dNVQWS3BNMFYGSLTFPBQW24DMMUXG64TH.protonpro.xyz/"
    ));
    assert!(!is_relay(super::super::API_BASE_URL));
    assert!(!is_relay("https://protonpro.xyz.example.org/"));
    assert!(!is_relay("not a url"));
    let cfg = mobile_config();
    assert_eq!(cfg.api_host_url(), super::super::API_BASE_URL);
    let name = transport::indirect_name(&cfg.api_host(), ALT_ROUTING_DOMAIN);
    assert!(is_relay(&format!("https://{name}/")));
}

#[test]
fn rerouting_is_the_accounts_choice_and_never_around_a_proxy() {
    let route = proxy::Route::account("routing-test-account");
    allow("routing-test-account", false);
    assert!(!may_reroute(&route));
    allow("routing-test-account", true);
    // With no proxy set up, the account's requests go straight to Proton.
    assert_eq!(
        may_reroute(&route),
        !proxy::tor_for(&route) && {
            let api = url::Url::parse(super::super::API_BASE_URL).unwrap();
            !proxy::intercepts_for(&route, &api) && proxy::local_dns_allowed_for(&route)
        }
    );
}

#[test]
fn mismatches_are_reported_once_an_hour_a_host() {
    assert!(due_report("pins-test.proton.me"));
    assert!(!due_report("pins-test.proton.me"));
    assert!(due_report("pins-test-2.proton.me"));
}

#[test]
fn a_mismatch_is_named_in_the_error_for_a_while() {
    *LAST_MISMATCH.lock().unwrap() = Some((Instant::now(), "mail-api.proton.me".into()));
    let said = mismatch_said("handshake failed").unwrap();
    assert!(said.contains("mail-api.proton.me") && said.contains("handshake failed"));
    *LAST_MISMATCH.lock().unwrap() = Some((
        Instant::now() - PIN_FAILURE_RECENT - Duration::from_secs(1),
        "mail-api.proton.me".into(),
    ));
    assert!(mismatch_said("x").is_none());
    *LAST_MISMATCH.lock().unwrap() = None;
}

#[test]
fn checks_are_not_shown_in_tests_nor_right_after_one_was_closed() {
    let challenge = HumanVerificationChallenge {
        token: "t".into(),
        methods: vec!["captcha".into()],
        ..Default::default()
    };
    assert_eq!(solve(&challenge, &proxy::Route::default()), None);
    *DECLINED.lock().unwrap() = Some(Instant::now());
    assert!(!may_show());
    *DECLINED.lock().unwrap() = Some(Instant::now() - DECLINED_FOR - Duration::from_secs(1));
    assert!(may_show());
    *DECLINED.lock().unwrap() = None;
}

#[test]
fn relay_addresses_come_from_the_clients_own_route_first() {
    let cfg = mobile_config();
    let route = transport::indirect_route(&cfg, &["192.0.2.7".parse().unwrap()]);
    note_rerouted(&route);
    let (name, addrs) = super::super::block_on(relay_for(&cfg.api_host())).unwrap();
    assert_eq!(
        name,
        transport::indirect_name(&cfg.api_host(), ALT_ROUTING_DOMAIN)
    );
    assert_eq!(addrs, vec!["192.0.2.7:443".parse().unwrap()]);
    RELAYS.lock().unwrap().clear();
    REROUTED.lock().unwrap().clear();
}
