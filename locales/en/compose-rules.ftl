# Recipient rules: src/manage/compose_rules.rs (what they decide, and why
# a message they require encrypting can't go), src/display/composer/rules.rs
# (what the composer says about them) and src/display/recipient_rules.rs
# (Settings → Composing → Recipient rules).

## What rules apply to, and the kinds of encryption

compose-rules-method-any = OpenPGP or S/MIME

compose-rules-applies-internal = Inside the organization

compose-rules-applies-external = Outside the organization

compose-rules-applies-everyone = Everyone

# A list cut short: "ana@example.com, bo@example.com and 3 more".
compose-rules-and-more = { $names } and { $more } more

## Why a message a rule requires encrypting can't be encrypted, each in a
## few words, put in the messages below as { $reasons }

compose-rules-no-own-openpgp-key = you have no OpenPGP key of your own (Settings → Encryption)

compose-rules-key-missing = { $address } has no OpenPGP key here

compose-rules-key-expired-on = { $address }’s OpenPGP key expired on { $date }

compose-rules-key-expired = { $address }’s OpenPGP key expired

compose-rules-key-revoked = { $address }’s OpenPGP key was revoked

compose-rules-key-unsupported = { $address }’s OpenPGP key uses encryption Picacho doesn’t support

compose-rules-key-not-for-encryption = mail can’t be encrypted to { $address }’s OpenPGP key

compose-rules-certificate-missing = { $address } has no S/MIME certificate here

compose-rules-certificate-expired-on = { $address }’s S/MIME certificate expired on { $date }

compose-rules-certificate-expired = { $address }’s S/MIME certificate expired

compose-rules-certificate-revoked = { $address }’s S/MIME certificate was revoked

compose-rules-key-expires-before-sending = { $address }’s OpenPGP key expires on { $date }, before this message is sent: it won’t go unless the key is renewed first.

compose-rules-certificate-expires-before-sending = { $address }’s S/MIME certificate expires on { $date }, before this message is sent: it won’t go unless the certificate is renewed first.

## Sending refused

compose-rules-blocked = Not sent: the rule “{ $rule }” requires encryption for { $who }, but { $reasons }. Nothing was sent unencrypted.

compose-rules-blocked-conflict = The rule “{ $openpgp_rule }” requires OpenPGP for { $openpgp_address } and the rule “{ $smime_rule }” requires S/MIME for { $smime_address }: one message can’t be both. Send them separate messages.

## The composer

composer-rules-encryption-required = Encryption stays on: the rule “{ $rule }” requires it for { $who }.

composer-rules-kind-required = The rule “{ $rule }” requires { $kind } encryption.

composer-rules-plain-doubt = The rule “{ $rule }” asks for plain text for these recipients, but the message is formatted.

composer-rules-looking-up-keys = Looking up the recipients’ OpenPGP keys…

composer-rules-cant-encrypt = The rule “{ $rule }” requires encryption for { $who }, but { $reasons }. It can’t be sent until then.

composer-rules-encrypted = Encrypted with { $kind }, as the rule “{ $rule }” requires for { $who }.

composer-rules-encrypted-preferred = Encrypted, as the rule “{ $rule }” prefers.

composer-rules-prefers-encryption = The rule “{ $rule }” prefers encryption, but not every recipient has a key or certificate here.

composer-rules-formatted = Formatted (rule “{ $rule }”)

composer-rules-plain = Plain text (rule “{ $rule }”)

composer-rules-signature = Signature from the rule “{ $rule }”

composer-rules-no-signature = No signature (rule “{ $rule }”)

## Settings → Composing → Recipient rules

recipient-rules-title = Recipient rules

recipient-rules-explained = Choose the format, signature or encryption for particular people, domains or senders. For each recipient the first rule that says something decides; a message to several follows them all: plain text if any rule asks for it, encrypted if any requires it.

recipient-rules-add = Add Rule

recipient-rules-new-rule = New rule

recipient-rules-edit-rule = Edit rule

recipient-rules-name-placeholder = Name (optional), as Kernel lists

recipient-rules-patterns-placeholder = Addresses and domains, as lists.kernel.org, legal@example.com

recipient-rules-patterns-caption = A domain covers its subdomains too. Separate them with commas or spaces.

recipient-rules-organization-caption = Inside means at the organization’s domains (Sending, above), or at your address’s domain when none are set.

recipient-rules-everyone-caption = With one sender chosen below, this gives that mailbox its own defaults.

recipient-rules-applies-to = Applies to

recipient-rules-applies-listed = These addresses and domains

recipient-rules-from = From

recipient-rules-every-sender = Every mailbox

recipient-rules-removed-account = A removed account

recipient-rules-as-usual = As usual

recipient-rules-format-plain = Plain text

recipient-rules-format-formatted = Formatted

recipient-rules-signature-none = No signature

recipient-rules-signature-own = This signature

recipient-rules-signature-placeholder = The signature, in Markdown or HTML

recipient-rules-encryption = Encryption

recipient-rules-encryption-prefer = When possible

recipient-rules-encryption-require = Always

recipient-rules-encryption-prefer-caption = Encrypted whenever every recipient’s key or certificate is here; otherwise sent as usual.

recipient-rules-encryption-require-caption = Never sent unencrypted: while a recipient’s key is missing, expired or revoked, the message can’t be sent.

recipient-rules-method = Kind

recipient-rules-cancel = Cancel

recipient-rules-save = Save Rule

recipient-rules-saved = Saved the rule “{ $name }”

recipient-rules-edit = @Edit rule

recipient-rules-remove = @Remove rule

recipient-rules-move-up = @Move up

recipient-rules-move-down = @Move down

recipient-rules-turned-on = Rule turned on

recipient-rules-too-many = There can be at most { $most } rules

recipient-rules-not-addresses = These aren’t addresses or domains: { $words }

recipient-rules-needs-recipients = Add at least one address or domain

recipient-rules-needs-signature = Write the signature this rule gives

recipient-rules-does-nothing = Choose a format, signature or encryption for this rule

recipient-rules-effect-prefers = Encrypted with { $kind } when possible

recipient-rules-effect-requires = Always encrypted with { $kind }

recipient-rules-effect-from = From { $sender }

compose-rules-revocation-unchecked = { $address }’s S/MIME certificate couldn’t be checked against its issuer’s revocation list ({ $why })

composer-rules-revocation-checked-when-sent = { $address }’s S/MIME certificate is checked against its issuer’s revocation list as the message is sent: it won’t go if that can’t be done.

composer-rules-revocation-unknown = No revocation list here covers { $address }’s S/MIME certificate yet ({ $why }): its issuer’s list is fetched as the message is sent.

recipient-rules-check-revocation = Only when revocation can be checked

recipient-rules-check-revocation-caption = With S/MIME: sent only once each recipient’s certificate is known not to be revoked, by its issuer’s current revocation list.

recipient-rules-effect-revocation = Revocation checked
