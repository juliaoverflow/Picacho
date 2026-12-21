# Proxies (Settings → Network)

Proxies (Settings → Network): `sync/proxy/` decides each connection's way (`Active::ways`: the system's, none, by hand, Tor, or a PAC file) from the `network_proxy` preference (in the database, loaded with the store and before each background check;
its password in the keychain). Web clients come from `proxy::http_client()`, whose `Proxy::custom` asks per request, so changes reach clients already built;
plain TCP (IMAP, POP3, SMTP, ManageSieve through `imap::tcp`, MTQP, WebSocket, discovery probes) opens with `proxy::connect`, which makes the tunnel itself (`proxy/tunnel.rs`: HTTP CONNECT, SOCKS5, SOCKS4a).
Direct connections, and those to a proxy, race the server's IPv6 and IPv4 addresses (`proxy/eyeballs.rs`, RFC 8305) on `shared_runtime`: `dns::lookup_each` brings the addresses, `eyeballs/order.rs` sorts them (RFC 6724), `eyeballs/nat64.rs` reaches IPv4 ones on IPv6-only networks.
PAC files are fetched by one worker thread per file (`proxy/pac.rs`), which keeps the answers (stale ones refreshed in the background);
the JavaScript runs in Boa in a process of its own on computers (`pac::child`: Picacho with `--pac-worker`, stdin/stdout JSON lines, stopped when late;
`LimitedAllocator`, the binary's global allocator (mimalloc, counting once a limit is set), ends it past 256 MB), on the worker's thread on phones.
With Tor, `proxy::local_dns_allowed` turns off Picacho's own DNS (`auth::checker`) and `proxy::ensure_routable` stops what Picacho can't route (Proton's push receiver, the system's Kerberos in `sync/gss.rs`).
Accounts may have settings of their own (`network_proxy_accounts`, by account id;
`proxy::save_account`, each password its own keychain entry): `proxy::State` holds the profile's `Active` and each account's, and every connection follows a `proxy::Route`, an account's or none.
Routes travel explicitly where connections are made for an account (`imap_login`, `pop_login`, SMTP and ManageSieve `Endpoint::route`, `trust::Tls::with_route` from `Backend::account_tls`, `proxy::connect_for`, `http_client_for`), and otherwise as the thread's (`proxy::scope(&a.id)`, set by the `with_*` session helpers, `credentials`, the watchers and the entry points that work for one account;
`Route::ambient`), which web clients capture when built (their `Proxy::custom` resolves the account's settings per request;
`kept_client` keeps one client per route). Work of no account (`Route::default`) follows the profile, except to servers only accounts with settings of their own use (`State::claims`: the most private where they differ).
Proton's clients take the route through the patched `ClientOptions::proxy` (`proton::api_client`);
its human verification window gets the proxy when the webview can take it (`proxy::webview_proxy`).
New network code: use these, never `TcpStream::connect` or `reqwest::blocking::Client::builder()` directly, and set the account's scope where work for one account starts.
The UI is `display/network.rs`.
