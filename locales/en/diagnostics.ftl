# Settings → Developer → Sync Diagnostics: each account's servers, what they say they
# can do, how connections to them were secured, recent syncs, security
# checks and the redacted diagnostic bundle (src/display/account_diagnostics.rs,
# src/manage/diagnostics).

# The page's name in Settings, and its heading on phones.
diagnostics-title = Sync Diagnostics
diagnostics-intro = How Picacho's connections to each account's servers went: what the servers say they can do (and the RFCs that define it), how connections were secured, and how recent syncs went.
diagnostics-no-accounts = Add an account to see its diagnostics.
diagnostics-loading = Loading…
diagnostics-refresh = Refresh
diagnostics-copy-summary = Copy Summary
diagnostics-summary-copied = Summary copied, without passwords, tokens or your addresses

## Overview

diagnostics-overview = Overview
diagnostics-provider = Provider
diagnostics-sign-in = Sign-in
diagnostics-sign-in-password = Password
diagnostics-sign-in-oauth = Browser sign-in (OAuth)
diagnostics-sign-in-kerberos = Kerberos
diagnostics-sign-in-certificate = Client certificate
diagnostics-sign-in-app-password = App password
diagnostics-last-success = Last successful sync
diagnostics-never = Never
diagnostics-last-error = Last error
diagnostics-none = None
# How many syncs and sends are recorded (a number follows).
diagnostics-runs = Recent syncs and sends
diagnostics-failures = Failed
# How many of the latest failed one after the other (a number follows).
diagnostics-failing-now = Failed in a row
diagnostics-median = Typical sync time
diagnostics-slowest = Slowest sync

## Servers

diagnostics-servers = Servers
diagnostics-role-incoming = Incoming mail
diagnostics-role-outgoing = Outgoing mail
diagnostics-role-api = Mail API
diagnostics-role-identity = Outgoing mail for { $address }
# A server the account's connections reached beyond those in its settings
# (its filters' server, its calendars and contacts).
diagnostics-role-other = Also reached
# How a connection is secured: from its first byte, or upgraded.
diagnostics-security-tls = TLS
diagnostics-security-starttls = STARTTLS
diagnostics-last-connection = Last connection
diagnostics-not-connected-yet = No connection seen yet. It's recorded the next time Picacho connects.
diagnostics-handshake-failed = The TLS handshake failed: { $error }
diagnostics-verified = Certificate verified
diagnostics-by-exception = Accepted by a certificate exception
diagnostics-client-certificate = Your client certificate was presented
# $when: a date and time.
diagnostics-seen = Seen { $when }
diagnostics-certificate = Certificate
diagnostics-issued-by = Issued by { $issuer }
diagnostics-valid-until = Valid until { $date }
diagnostics-expired = Expired on { $date }
diagnostics-capabilities = Capabilities
diagnostics-not-heard-yet = Not heard yet. They're recorded the next time Picacho signs in.
diagnostics-sasl = Sign-in methods offered
diagnostics-detail-greeting = Greeting
diagnostics-detail-before-sign-in = Before sign-in only
diagnostics-detail-software = Server software
diagnostics-detail-push = Push

## Recent syncs

diagnostics-recent-syncs = Recent syncs
diagnostics-no-runs = No syncs recorded yet.
diagnostics-run-sync = Sync
diagnostics-run-send = Send
diagnostics-run-ok = Done
diagnostics-run-retried = tried twice

## Security checks

diagnostics-checks = Security checks
diagnostics-checks-caption = Connects to each server to look at its TLS and certificate, and asks DNS for its DANE records and for your email domain's MX, MTA-STS and TLS-RPT records. Nothing is sent but what that takes: no password and no mail.
diagnostics-run-checks = Run Checks
diagnostics-checking = Checking…
diagnostics-checked-at = Checked { $when }
diagnostics-refused = Refused: { $error }
diagnostics-problems = Problems
diagnostics-chain = Certificates the server showed
diagnostics-dnssec-secure = Signed with DNSSEC
diagnostics-dnssec-insecure = Not signed with DNSSEC
diagnostics-dnssec-bogus = DNSSEC validation failed
diagnostics-dane-none = No TLSA records
diagnostics-dane-unsigned = TLSA records, but they aren't signed with DNSSEC, so they don't count
diagnostics-dane-bogus = The TLSA records fail DNSSEC validation
# $record: the matching record as DNS writes it ("3 1 1 ab12…").
diagnostics-dane-matched = Matches the server's certificate ({ $record })
diagnostics-dane-mismatch = No TLSA record matches the server's certificate
diagnostics-dane-unusable = None of the TLSA records is of a kind DANE defines
diagnostics-dane-not-compared = The server's certificate couldn't be seen to compare with
diagnostics-domain = Email domain { $domain }
diagnostics-domain-caption = How other servers deliver mail to you.
diagnostics-mx = Mail servers (MX)
diagnostics-mx-none = No MX records
diagnostics-mta-sts-none = No MTA-STS policy published
diagnostics-mta-sts-no-policy = The MTA-STS record is published, but its policy couldn't be found
diagnostics-mta-sts-enforce = Enforced
diagnostics-mta-sts-testing = Testing only
diagnostics-mta-sts-off = Turned off
diagnostics-mta-sts-covers-all = The policy names every MX host
diagnostics-mta-sts-uncovered = The policy doesn't name these MX hosts: { $hosts }
diagnostics-tls-rpt-none = Asks for no TLS reports
diagnostics-mx-dane-usable = Protected by DANE
diagnostics-mx-dane-none = No usable DANE records
diagnostics-rejections = Certificates refused lately

## The bundle

diagnostics-export-title = Diagnostic bundle
diagnostics-export-caption = A ZIP file to attach to a bug report: what this page shows for every account, the checks you ran, and Picacho's own log messages. Passwords, tokens, your addresses and names, your folders' names and all mail are left out.
diagnostics-export = Export Redacted Diagnostic Bundle
diagnostics-exported = Diagnostic bundle saved
diagnostics-clear-title = Clear recorded diagnostics
diagnostics-clear-caption = Forgets every account's recorded syncs and what was heard of their servers. Syncs from now on are recorded again.
diagnostics-clear-body = Every account's recorded syncs, errors and what was heard of its servers are forgotten. Your mail and settings aren't changed.
diagnostics-clear = Clear
diagnostics-cleared = Recorded diagnostics cleared

## Domain health: what each check found (SPF, DKIM, DMARC, BIMI, WKD…)

diagnostics-health-mx-null = Takes no mail (null MX)
diagnostics-health-spf-none = No SPF record: receivers can't tell which servers may send as this domain
# $n: DNS lookups the SPF record takes
diagnostics-health-spf-lookups-ok = DNS lookups: { $n } of the 10 receivers follow
diagnostics-health-spf-lookups = DNS lookups: { $n }; receivers follow 10 and fail the rest
diagnostics-health-spf-neutral-all = Ends in “?all”: mail from other servers is neutral, not failed
diagnostics-health-spf-several = More than one SPF record: receivers fail them all
diagnostics-health-spf-ptr = Uses “ptr”, which receivers are asked not to rely on
diagnostics-health-spf-no-all = No “-all” or “~all” at the end: mail from other servers is neutral
diagnostics-health-spf-pass-all = “+all” lets any server pass
diagnostics-health-spf-missing-include = { $domain } is included, but publishes no SPF record
diagnostics-health-spf-unknown = Receivers can't read “{ $term }”
# $n: how many selectors were tried
diagnostics-health-dkim-none = No DKIM key found (selectors tried: { $n }, from your mail, its DMARC reports and common ones)
diagnostics-health-dkim-broken = { $selector }: the key can't be read
diagnostics-health-dkim-revoked = { $selector }: revoked (empty key)
diagnostics-health-dkim-testing = { $selector }: testing (t=y), so its signatures count as unsigned
diagnostics-health-dkim-short = { $selector }: RSA with { $bits } bits is weak; use 2048
# $selector: where the key is published; $kind: RSA or ED25519; $bits: its size
diagnostics-health-dkim-key = { $selector }: { $kind }, { $bits } bits
# Where a domain asks for reports of failed DKIM signatures (RFC 6651). $percent: the share it wants reported
diagnostics-health-dkim-reports = Reports of failed signatures go to { $to } ({ $percent }% of failed signatures)
diagnostics-health-dkim-reports-no-address = The _report._domainkey record names no address (ra=), so no reports are sent
diagnostics-health-dkim-reports-unusable = The _report._domainkey record can't be read, or there are several, so no reports are sent
diagnostics-health-dmarc-none = No DMARC policy: receivers decide alone what to do with mail that fails
diagnostics-health-dmarc-invalid = The DMARC record names no valid policy (p=)
# $policy: none, quarantine or reject (as DMARC writes them); $percent: of failing mail; $at: the domain it is published at
diagnostics-health-dmarc-policy = Policy “{ $policy }” for { $percent }% of failing mail, published at { $at }
diagnostics-health-dmarc-policy-at = Policy “{ $policy }”, published at { $at }
diagnostics-health-dmarc-testing = In test mode (t=y): receivers apply a policy one step milder
diagnostics-health-dmarc-pct = pct={ $percent } is no longer part of DMARC: use t=y to test a policy
diagnostics-health-dmarc-monitor = “p=none” only monitors: raise it to quarantine or reject once the reports look right
diagnostics-health-dmarc-no-reports = Asks for no aggregate reports (rua)
diagnostics-health-dmarc-reports = Aggregate reports go to { $to }
diagnostics-health-dmarc-unauthorized = { $to } hasn't agreed to take this domain's reports, so receivers send it none
diagnostics-health-tls-rpt = Reports go to { $to }
diagnostics-health-bimi-none = No BIMI record
diagnostics-health-bimi-not-eligible = Logos show only with a DMARC policy of quarantine or reject for 100% of mail
diagnostics-health-bimi-location = The logo's address must be an HTTPS link to an SVG file
diagnostics-health-bimi-no-certificate = No mark certificate (a=): Gmail and Apple Mail show no logo without one
# $holder: the organization; $until: a date
diagnostics-health-bimi-verified = Verified Mark Certificate for { $holder }, valid until { $until }
diagnostics-health-bimi-common = Common Mark Certificate for { $holder }, valid until { $until }
diagnostics-health-bimi-certificate-failed = The mark certificate doesn't check out: { $error }
diagnostics-health-wkd-advanced = advanced method
diagnostics-health-wkd-direct = direct method
# $fingerprint: the OpenPGP key's; $email: your address; $method: one of diagnostics-health-wkd-advanced, -direct
diagnostics-health-wkd-key = Serves the key { $fingerprint } for { $email } ({ $method })
diagnostics-health-wkd-no-key = A Web Key Directory is set up ({ $method }), but serves no usable key for { $email }
diagnostics-health-wkd-none = No Web Key Directory: correspondents can't find your OpenPGP key from your domain
# $subject: a server with its address, or a domain; $list: a blocklist's name
diagnostics-health-dnsbl-listed = { $subject } is on { $list }: receivers that use it refuse or junk its mail
# $lists: blocklist names, comma-separated
diagnostics-health-dnsbl-clear = Not on { $lists }
# $subjects: servers with their addresses, and the domain, comma-separated
diagnostics-health-dnsbl-checked = Checked { $subjects }
diagnostics-health-dnsbl-unusable = { $lists } didn't answer correctly through your DNS server, so weren't checked
diagnostics-health-dnsbl-nothing = No public addresses to check

## The switch (Settings → Developer → Sync Diagnostics): nothing is
## recorded until it is turned on.

# Developer's subtab.
diagnostics-tab = Sync Diagnostics
diagnostics-record = Record Sync Diagnostics
diagnostics-record-caption-off = Off: nothing about your servers, connections or syncs is recorded. Turn it on to see what your servers can do, how connections were secured and how syncs went from now on, and to export a bundle for a bug report.
diagnostics-record-caption-on = On: Picacho records how its connections and syncs go, on this computer only (never synced). Turning it off forgets everything recorded.
# The calendar and contacts sources that use no mail account (CalDAV,
# CardDAV, subscribed calendars, directories), shown as one entry.
diagnostics-pim = Calendars & Contacts
# Proton's API: its certificate matched the pins the app carries too.
diagnostics-pinned = Certificate verified and pinned
# Kinds of syncs, beside Sync and Send.
diagnostics-run-drafts = Drafts
diagnostics-run-calendar = Calendar
diagnostics-run-contacts = Contacts
# Why a DNS server says a lookup failed (IANA's "Extended DNS Error Codes").
# $code: the code's number.
diagnostics-dns-reason =
    { $code ->
        [0] Another error
        [1] Unsupported DNSSEC key type
        [2] Unsupported DNSSEC digest type
        [3] Outdated answer
        [4] Answer replaced by a policy
        [5] DNSSEC couldn't be checked
        [6] DNSSEC validation failed
        [7] DNSSEC signature expired
        [8] DNSSEC signature not valid yet
        [9] DNSSEC key missing
        [10] DNSSEC signatures missing
        [11] DNSSEC key not meant for zones
        [12] DNSSEC proof missing
        [13] Remembered error
        [14] Server not ready
        [15] Blocked by the server's operator
        [16] Blocked by outside order
        [17] Blocked by a filter you asked for
        [18] Not allowed to ask this server
        [19] Outdated answer that the name doesn't exist
        [20] Server not responsible for the domain
        [21] Question not supported
        [22] The domain's name servers can't be reached
        [23] Network error
        [24] The domain's data can't be used
        [25] DNSSEC signature expires before it starts
        [26] Asked too early
        [27] Unsupported NSEC3 iteration count
        [28] The policy asked for can't be followed
        [29] Answer made by the server
        [30] Invalid record type
        [31] Too many questions
        [32] Quota used up
        [33] DNSSEC turned off for the domain
        [34] The domain needs a newer kind of DNS
        [35] Blocked by another DNS server
       *[other] Unknown reason
    }
diagnostics-dns-says = The DNS server says: { $reason } (code { $code })
# $reason: diagnostics-dns-reason. $text: the server's own words.
diagnostics-dns-says-more = The DNS server says: { $reason } (code { $code }), “{ $text }”

diagnostics-health-caa-none = No CAA “issuemail” record: any authority may issue S/MIME certificates for its addresses

# $issuers: certificate authorities, by domain; $at: the domain whose record it is
diagnostics-health-caa-issuers = Only { $issuers } may issue S/MIME certificates for its addresses, as { $at } says

diagnostics-health-caa-nobody = No authority may issue S/MIME certificates for its addresses, as { $at } says
