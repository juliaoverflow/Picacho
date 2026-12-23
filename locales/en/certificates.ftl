# Settings → Network → Certificates: certificate authorities and server
# exceptions trusted beyond the system's (src/sync/trust,
# src/display/certificates.rs).

## Reading certificates

trust-not-a-certificate = This isn't a certificate Picacho can read.
trust-no-certificates-in-file = No certificates were found in this file (PEM, DER or PKCS#7).
trust-too-many-in-file = A file can hold at most { $n } certificates.
trust-file-too-large = { $file } is too large to be a certificate file.
trust-not-an-authority = “{ $name }” isn't a certificate authority. To accept one server's own certificate, examine the server below and trust its certificate.
trust-authority-expired = “{ $name }” has expired, so it can't vouch for anything.
trust-too-many-authorities = Picacho trusts at most { $n } authorities of its own.
trust-too-many-exceptions = Picacho keeps at most { $n } server exceptions.
trust-invalid-host = Enter the server's name or IP address.
trust-invalid-port = Enter a port between 1 and 65535.

## Connecting

trust-hint-settings = to trust it, see Settings → Network → Certificates
trust-exception-mismatch = { $host }:{ $port } showed a different certificate from the one you trusted for it (SHA-256 { $found }). If the server's certificate was replaced, examine it again in Settings → Network → Certificates.
trust-exception-unverifiable-with-client-certificate = Your client certificate goes only to a server verified first, and { $host }'s certificate, trusted by an exception, can't be verified on its own (it is expired, or not self-signed); not connected. Ask for a certificate that verifies, or add the authority that issued it in Settings → Network → Certificates.
trust-no-certificate = The server showed no certificate.
# Shown when a web connection fails; $host is the server's name.
trust-encrypted-hello-refused = { $host } refused the connection that hides its name (Encrypted Client Hello).
trust-dane-mismatch = { $host }:{ $port } showed a certificate its DANE records don't name; not connected.
trust-dane-records-bogus = The DANE records for { $host }:{ $port } failed DNSSEC checks; not connected.
trust-certificate-changed = { $host } showed a different certificate on a second connection; try again
trust-unknown-destination = Picacho couldn't tell which server this connection is to
trust-handshake-failed = The secure connection couldn't be set up: { $error }
trust-starttls-refused = The server didn't start encryption: { $said }
trust-starttls-garbled = The server's answer before encryption wasn't one Picacho understands.
trust-data-before-tls = The server sent unexpected data before encryption started.

## How a server is reached

trust-upgrade = Encryption
trust-upgrade-none = TLS
trust-upgrade-imap = IMAP STARTTLS
trust-upgrade-pop = POP3 STLS
trust-upgrade-smtp = SMTP STARTTLS
trust-upgrade-sieve = Sieve STARTTLS
trust-upgrade-ldap = LDAP StartTLS

## What's wrong with a certificate

trust-problem-expired = The certificate has expired.
trust-problem-not-yet-valid = The certificate isn't valid yet.
trust-problem-self-signed = The certificate vouches for itself (self-signed); no trusted authority vouches for it.
trust-problem-unknown-issuer = The certificate was issued by an authority that isn't trusted, or the server didn't send the authorities in between.
trust-problem-name-mismatch = The certificate is for other names than this server's.
trust-problem-other = The certificate doesn't verify: { $error }

## Settings

trust-authorities = Certificate authorities
trust-authorities-explained = Authorities Picacho trusts in addition to the system's, such as your company's own root. Each can be trusted for connections to servers, for S/MIME signatures, or both. The system's trust store isn't changed.
trust-no-authorities = None: Picacho trusts the authorities the system trusts.
trust-add-authority = Add authority…
trust-authority-caption = Issued by { $issuer } · until { $until } · { $fingerprint }…
trust-for-connections = Connections
trust-for-smime = S/MIME
trust-show-details = Details
trust-hide-details = Hide details
trust-remove = Remove
trust-remove-authority-title = Stop trusting this authority?
trust-remove-authority-body = Servers and S/MIME signers vouched for only by “{ $name }” won't be trusted any more.
trust-authorities-added =
    { $n ->
        [0] These authorities were already trusted.
        [one] Trusted one authority.
       *[other] Trusted { $n } authorities.
    }
trust-authority-added = Trusted “{ $name }” as an authority.
trust-authority-removed = The authority is no longer trusted.
trust-saved = Saved.
trust-saving = Saving…

trust-exceptions = Server exceptions
trust-exceptions-explained = Servers whose certificate Picacho accepts although it doesn't verify, such as a self-signed one. Each exception is for one server and port and that exact certificate: if the server shows another one, Picacho refuses to connect.
trust-no-exceptions = None.
trust-exception-caption = { $name } · until { $until } · SHA-256 { $fingerprint }
trust-remove-exception-title = Remove this exception?
trust-remove-exception-body = Picacho will verify { $host }:{ $port }'s certificate as usual again.
trust-exception-added = Picacho accepts this certificate for { $host }:{ $port }.
trust-exception-removed = The exception was removed.

trust-examine-title = Examine a server's certificate
trust-recent-explained = Recently refused for their certificates:
trust-examine-explained = See which certificate a server shows and why it isn't trusted, before trusting it. Nothing is sent to the server but what starting encryption takes.
trust-host = Server
trust-host-placeholder = mail.example.com
trust-port = Port
trust-examine = Examine
trust-examining = Connecting…
trust-dismiss = Dismiss
trust-close = Close
trust-accepted-verified = Picacho trusts this certificate: it verifies.
trust-accepted-exception = Picacho accepts this certificate: you made an exception for it.
trust-refused = Picacho doesn't trust this certificate: { $error }
trust-chain = Issued through: { $names }
trust-this-certificate = Trust this certificate for this server
trust-its-authority = Trust its authority, “{ $name }”
trust-before-trusting = Only trust a certificate whose SHA-256 fingerprint the server's administrator confirmed to you. Otherwise someone on the network may be impersonating the server to read your mail and password.
trust-subject = Issued to
trust-issuer = Issued by
trust-names = Names
trust-valid = Valid
trust-valid-range = { $from } to { $until }
trust-serial = Serial number
trust-and-more = , and { $n } more

trust-managed-connections = Trusted by your organization for connections

trust-managed-smime = Trusted by your organization for S/MIME

trust-managed-both = Trusted by your organization for connections and S/MIME
