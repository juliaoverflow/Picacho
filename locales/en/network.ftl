# Settings → Network: the proxy connections go through (src/sync/proxy,
# src/display/network.rs).

## Connecting through a proxy

sync-proxy-connection-failed = the connection failed: { $error }
sync-proxy-auth-required = the proxy asks for a user name and password
sync-proxy-auth-rejected = the proxy didn't accept the user name and password
sync-proxy-refused = the proxy refused: { $reason }
sync-proxy-garbled = the proxy's answer wasn't one Picacho understands
sync-proxy-unsendable = the server's name or the credentials can't be sent to the proxy
sync-proxy-closed-early = the proxy closed the connection
sync-proxy-timed-out = timed out
sync-proxy-proxy-unresolved = the proxy's name couldn't be resolved
sync-proxy-unresolved = { $host } couldn't be resolved
sync-proxy-inside = { $host } leads to this computer or its network, which this connection may not reach
sync-proxy-could-not-connect = Couldn't connect to { $host }:{ $port }: { $error }
sync-proxy-proxied-inside = { $host } wasn't asked for through the proxy, which might reach this computer or its network (see Settings → Reading)
sync-proxy-through-failed = Couldn't connect to { $host }:{ $port } through the proxy { $proxy }: { $error }
sync-proxy-unsupported = The proxy { $proxy } is reached over TLS, which mail connections can't use

## SOCKS replies (RFC 1928)

sync-proxy-socks-general-failure = general failure
sync-proxy-socks-not-allowed = not allowed by its rules
sync-proxy-socks-network-unreachable = network unreachable
sync-proxy-socks-host-unreachable = server unreachable
sync-proxy-socks-connection-refused = connection refused by the server
sync-proxy-socks-ttl-expired = the connection expired on the way
sync-proxy-socks-command-not-supported = it doesn't support connecting
sync-proxy-socks-address-not-supported = it doesn't support that kind of address
sync-proxy-socks-code = reply { $code }

## Proxy auto-configuration (PAC) files

sync-proxy-pac-bad-url = The PAC file's address must start with http://, https:// or file://.
sync-proxy-pac-too-large = The PAC file is larger than 1 MB.
sync-proxy-pac-unreadable = The PAC file isn't valid JavaScript: { $error }
sync-proxy-pac-no-function = The PAC file has no FindProxyForURL function.
sync-proxy-pac-too-slow = The PAC file took too long to answer.
sync-proxy-pac-timed-out = The PAC file didn't answer in time.
sync-proxy-pac-busy = The PAC file is busy answering other requests.
sync-proxy-pac-wedged = The PAC file has stopped answering.
sync-proxy-pac-stopped = The PAC file's worker has stopped.
sync-proxy-pac-failed = The PAC file couldn't be used: { $error }

## Settings' checks

sync-proxy-problem-host = Enter the proxy's server name or address.
sync-proxy-problem-port = Enter the proxy's port (1–65535).
sync-proxy-problem-user = The user name is too long, or has characters the proxy can't take (an HTTP proxy's can't have a colon).
sync-proxy-problem-password = The password is too long (at most 255 bytes), or has line breaks.
sync-proxy-problem-tor-host = Enter the address Tor listens on, such as 127.0.0.1.
sync-proxy-problem-tor-port = Enter Tor's SOCKS port: 9050, or 9150 for Tor Browser.
sync-proxy-problem-pac-url = Enter the PAC file's address, starting with http://, https:// or file://.
sync-proxy-problem-bypass = The list of servers to reach directly is too long, or has line breaks or other control characters.

## Settings' test

sync-proxy-test-through = Connected to { $server } through { $proxy }.
sync-proxy-test-direct = Connected to { $server } directly (these settings don't use a proxy for it).
sync-proxy-test-reached = Reached the proxy at { $proxy }. Add an account to test a whole connection through it.
sync-proxy-test-unreachable = Couldn't reach the proxy at { $proxy }: { $error }
sync-proxy-test-pac-loaded = The PAC file loaded. Add an account to test a whole connection through it.
sync-proxy-test-nothing = These settings don't use a proxy of their own.

## Settings → Network

network-proxy = Proxy
network-explained = Picacho's connections, to web services and (unless you turn it off) to mail servers, can go through a proxy. Servers on this computer, such as Proton Mail Bridge, are always reached directly.
network-mode-system = System
network-mode-direct = No proxy
network-mode-manual = Manual
network-mode-tor = Tor
network-mode-pac = Automatic (PAC)
network-system-web = Web requests use the system's proxy: { $proxy }.
network-system-web-none = The system has no proxy set for web requests.
network-system-mail = Mail servers use the proxy in ALL_PROXY: { $proxy }.
network-system-mail-none = Mail servers are reached directly: ALL_PROXY, the setting for every protocol, isn't set (HTTP_PROXY and HTTPS_PROXY are for web requests only).
network-direct-explained = Every server is reached directly, whatever the system's proxy settings say.
network-kind = Type
network-host = Server
network-host-placeholder = proxy.example.com
network-port = Port
network-user = User name
network-password = Password
network-optional = Optional
network-password-kept = A password is saved; leave this empty to keep it.
network-password-forgotten = The saved password will be forgotten when you save.
network-forget-password = Forget password
network-keep-password = Keep password
network-remote-dns = Look up names through the proxy
network-remote-dns-caption = The proxy finds each server's address, so this computer's DNS doesn't learn which servers Picacho connects to.
network-bypass = Connect directly to
network-bypass-caption = Servers that don't go through the proxy, separated by commas: names (a name also covers its subdomains), addresses or ranges such as 10.0.0.0/8, and <local> for names without a dot.
network-bypass-placeholder = intranet.example.com, 10.0.0.0/8, <local>
network-mail-too = Use for mail servers
network-mail-too-caption = IMAP, POP3, SMTP and ManageSieve connect through the proxy too, not only web requests. An HTTP proxy must allow CONNECT to the mail ports.
network-tor-explained = Tor must be running on this computer. Every connection goes through it, each server on a circuit of its own, and nothing goes around it: if Tor isn't running, nothing connects.
network-tor-host = Tor's address
network-tor-port = SOCKS port
network-tor-port-caption = 9050 for the Tor service, 9150 for Tor Browser.
network-tor-privacy = With Tor, Picacho doesn't look up names itself, so it doesn't check senders' DKIM, SPF and DMARC records or servers' DANE records.
network-pac-url = PAC file address
network-pac-url-caption = The proxy auto-configuration file your network uses (often wpad.dat), at an http://, https:// or file:// address. It's always fetched directly.
network-pac-credentials = For proxies the PAC file names that ask who's connecting:
network-pac-last-error = The PAC file last failed: { $error }. Picacho connects directly until it works.
network-test = Test
network-testing = Testing…
network-save = Save
network-saving = Saving…
network-saved = Network settings saved.

sync-proxy-kerberos-not-through-tor = Kerberos sign-in can't go through Tor: the system's Kerberos contacts your realm's servers itself, which would go around Tor. Choose another setting in Settings → Network, or sign in another way.
network-kerberos-tor = Accounts that sign in with Kerberos don't connect through Tor: the system's Kerberos would contact your realm's servers around it.
network-kerberos-direct = Kerberos sign-in asks your realm's servers as the system's Kerberos is set up (krb5.conf, or the Windows domain), not through this proxy; the mail servers themselves still are.
sync-proxy-pac-stopped-running = The PAC file was stopped: it ran too long or used too much memory.
sync-proxy-pac-no-process = Couldn't start a process to run the PAC file: { $error }

## An account's own network settings

network-applies-to = Settings for
network-applies-to-profile = All accounts (the profile)
network-account-own = { $account } (its own settings)
network-account-explained = { $account } can connect its own way instead of the profile's: through Tor or a proxy of its own, or straight to its servers, while the other accounts keep the profile's settings.
network-accounts-own = Accounts with settings of their own: { $accounts }.
network-mode-profile = Profile's
network-account-follows = { $account } follows the profile's settings ({ $mode }).
network-account-everything = Every connection of this account's goes this way: its mail servers and its web requests.
network-proton-push-tor = Proton Mail push notifications don't come through Tor: they arrive over Firebase's own connection, which would go around it. Picacho checks for new mail instead.
sync-proxy-proton-push-not-through-tor = Proton Mail push notifications can't go through Tor: they arrive over Firebase's own connection, which would go around Tor. Picacho checks for new mail instead.
sync-proxy-webview-cannot-follow = Proton wants to check that it's you, but its check can't be shown through these network settings here: its window can't use a proxy that asks for a password, or any proxy on this system. Choose another setting in Settings → Network to sign in, then choose this one again.

network-set-by-organization = Your organization sets how Picacho connects, so these settings can’t be changed here.

network-organization-default = Your organization suggests these settings; saving your own replaces them.

network-doh-explained = Look up server names through an encrypted service, so your network can't see which servers Picacho connects to.

network-doh-service = Service

network-doh-off = Off (system DNS)

network-doh-custom = Custom

network-doh-address = Address

network-doh-address-caption = The service's https address, such as https://dns.example/dns-query.

network-doh-tor = With Tor on, Tor looks names up instead.

network-encrypted-dns = Encrypted DNS

network-dns-protocol = Protocol

network-dns-over-https = DNS over HTTPS

network-dns-over-tls = DNS over TLS

network-dot-address-caption = The service's name, with its port if it isn't 853, such as dns.example or dns.example:853.

network-dns-over-quic = DNS over QUIC

# A choice under Service: the DNS resolver the network gives this device
network-doh-network = My network's resolver

network-doh-network-caption = Encrypted where your network's resolver offers it, otherwise looked up as with Off.

network-dns-now-checking = Checking what your network offers…

# $protocol: network-dns-over-https, -tls or -quic; $resolver: its IP address
network-dns-now-encrypted = Encrypted now, with { $protocol }, by your network's resolver ({ $resolver }).

network-dns-now-not-offered = Not encrypted now: your network's resolver offers no encrypted connection Picacho can use.

network-dns-now-unverified = Not encrypted now: your network's resolver offers it, but Picacho couldn't confirm the server is its own.

network-dns-now-local = Not encrypted by Picacho now: a resolver on this computer answers, and Picacho can't tell whether it encrypts.
