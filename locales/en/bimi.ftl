# Brand logos (BIMI): src/sync/bimi.rs, src/manage/bimi.rs, and where the
# reader and Settings show them.

bimi-couldnt-fetch-the-certificate = Couldn't fetch the mark certificate

bimi-the-certificate-address-isnt-valid = The mark certificate's address isn't valid

bimi-the-certificate-isnt-served-over-https = The mark certificate isn't served over HTTPS

bimi-the-certificate-is-too-large = The mark certificate is too large

bimi-the-certificate-cant-be-read = The mark certificate can't be read

bimi-the-certificate-isnt-vouched-for = No mark verifying authority vouches for the certificate ({ $error })

bimi-the-certificate-isnt-for-bimi = The certificate isn't a mark certificate

bimi-the-certificate-is-for-another-domain = The mark certificate is for another domain

bimi-the-certificate-carries-no-logo = The mark certificate carries no logo

bimi-the-certificate-was-revoked = The mark certificate was revoked

bimi-the-certificate-isnt-valid = The mark certificate isn't valid

bimi-the-logo-is-too-large = The logo is too large

bimi-the-logo-cant-be-drawn = The logo can't be drawn

bimi-the-logo-isnt-svg-tiny-ps = The logo reaches outside itself, which brand logos may not

bimi-verified-mark = Verified logo of { $holder } ({ $domain }), a registered trademark

bimi-common-mark = Verified logo of { $holder } ({ $domain }), a mark in use

bimi-no-logo-dmarc = No logo: the domain doesn't enforce DMARC, or this message didn't pass it

bimi-no-logo-published = No logo published

bimi-no-logo-self-asserted = No logo shown: the domain's logo has no mark certificate

bimi-no-logo-invalid = No logo shown: { $why }

bimi-senders = Senders

bimi-check-senders-when-messages-open = Check senders when messages open

bimi-check-senders-caption = Checks DKIM, SPF and DMARC and shows verified brand logos (BIMI) without asking first. The lookups reach each sender's DNS, which can tell it when you opened its mail.

# Settings → Privacy → Senders: where the pictures beside senders come from
# (src/manage/sender_pictures.rs).
sender-pictures-contacts = Show contacts' photos

sender-pictures-contacts-caption = From your address books, for people who have one.

sender-pictures-directory = Show pictures from your organization

sender-pictures-directory-caption = For colleagues, from Microsoft 365, Exchange, Google Workspace or an LDAP directory, and people your Google account wrote to.

# $account is an email address.
sender-pictures-needs-permission = { $account } needs your permission first.

# Button: opens the browser to give the permission.
sender-pictures-allow = Allow

sender-pictures-not-this-account = Only Microsoft 365 and Google accounts ask for this.

sender-pictures-gravatar = Look up pictures on Gravatar

sender-pictures-gravatar-caption = Sends Gravatar a hash of each sender's address, so it can learn who writes to you.

sender-pictures-icons = Show website icons

sender-pictures-icons-caption = Shown in a square, since they aren't verified.

sender-pictures-icons-through = Fetch icons through

sender-pictures-through-duckduckgo = DuckDuckGo

sender-pictures-through-service = Your own service

sender-pictures-through-website = Each website

sender-pictures-through-duckduckgo-caption = Websites don't see your address. DuckDuckGo sees which domains write to you.

sender-pictures-through-service-caption = Its https address, with {"{domain}"} where the domain goes.

sender-pictures-through-website-caption = Each website can tell when its mail reached you.

sender-pictures-service-save = Use

# $service is the icon service's address.
sender-pictures-service-in-use = Using { $service }

sender-pictures-service-invalid = Enter an https address with {"{domain}"} in it.

sender-pictures-libravatar = Look up pictures on Libravatar

sender-pictures-libravatar-caption = Sends Libravatar, or the sender's domain where it runs its own, a hash of each sender's address.

sender-pictures-refresh = Refresh Sender's Picture

sender-pictures-hide = Hide Sender's Picture

sender-pictures-show = Show Sender's Picture

sender-pictures-kept = Sender pictures

sender-pictures-kept-caption = Kept on this device. Clearing looks every sender up again.

sender-pictures-clear = Clear

sender-pictures-cleared = Sender pictures cleared.

sender-pictures-verified-logo = Verified logo

sender-pictures-website-icon = Website icon
