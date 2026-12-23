# src/display/esign.rs: signatures on a file attached to a message (a PDF,
# XML, a container of signed files, a .p7m), under the attachment.
# "Qualified" and "seal" are the terms of the eIDAS regulation (EU 910/2014)
# in your language.

# $who is the name in the signer's certificate.
esign-signed-by = Signed by { $who }

# As above, where nothing confirms who that is.
esign-in-the-name-of = Signed in the name of { $who }, not confirmed
esign-with-revoked = Signed by { $who } with a revoked certificate
esign-altered = Changed after signing, or its signature is damaged
esign-unchecked = Has a signature that couldn't be checked

# $organization is the signer's, from their certificate.
esign-organization = Organization: { $organization }

# What was checked, a line each.
esign-intact = What was signed hasn't changed.
esign-not-matching = The signature doesn't match the file.

# $files is one or more files' names, with commas: those in a container of
# signed files, or attached beside the signature.
esign-not-matching-files = The signature doesn't match { $files }.
esign-why-damaged = The signature is damaged, or isn't made as its standard says.
esign-why-unsupported = Picacho can't read this kind of signature.

# SHA-1 and MD5 are algorithms' names.
esign-why-weak = It uses an old algorithm (SHA-1 or MD5) that can be forged.
esign-why-no-certificate = The signer's certificate isn't in the file.
esign-why-files-missing = The signature is for files that aren't here.
esign-covers-whole = It covers the whole file.
esign-covers-before = Something was added to the file after this signature, which doesn't cover it.
esign-covers-part = It covers only part of the file.
esign-covers-files = It covers { $files }.
esign-covers-not = It doesn't cover { $files }.

# What came after a signature in a PDF, a line each.
esign-later-signatures = It was signed again after this signature.
esign-later-validation = A timestamp or data for checking it was added after this signature.
esign-later-properties = Its title, author or other properties were changed after this signature.
esign-later-filled = Form fields were filled in after this signature.
esign-later-comments = Comments were added or changed after this signature.
esign-later-pages = Its pages were changed after this signature.
esign-later-other = The file was changed after this signature, and Picacho can't tell how.
esign-later-forbidden = The signer had said not to allow such changes.

# $issuer is the name of the authority that issued the certificate.
esign-vouched-device = Certificate from { $issuer }, an authority this device trusts.

# $country is a country's name (regions.ftl).
esign-vouched-list = Certificate from { $provider }, on the EU trusted list ({ $country }).
esign-vouched-nobody = Certificate from { $issuer }. No authority trusted here confirms it.
esign-fault-ended = The certificate ended on { $date }, and nothing proves the signature is older.
esign-fault-not-yet = The certificate isn't valid yet.
esign-fault-purpose = The certificate isn't for signing documents.
esign-fault-weak-key = The certificate's key, or its issuer's, is too short to be safe.
esign-revocation-good = The certificate hasn't been revoked.
esign-revocation-good-then = The certificate hadn't been revoked when this was signed.
esign-revocation-later = The certificate was revoked on { $date }, after this was signed.
esign-revocation-revoked = The certificate has been revoked.
esign-revocation-not-asked = Not checked: whether the certificate was revoked.
esign-revocation-unknown = Unknown: whether the certificate was revoked.
esign-revocation-not-published = The certificate says its issuer doesn't publish revocation.

# $who is the timestamping service; $date a date and time.
esign-time-proven = A timestamp from { $who } proves it was signed by { $date }.
esign-time-unconfirmed = A timestamp from { $who } says { $date }, not confirmed.
esign-time-claimed = The signer's computer gave the time as { $date }.
esign-time-none = It doesn't say when it was signed.
esign-time-bad = A timestamp in it couldn't be checked.
esign-qualified-signature = Qualified electronic signature (eIDAS).
esign-qualified-seal = Qualified electronic seal (eIDAS).
esign-qualified-certificate = The certificate is qualified (eIDAS), but the signature isn't: its key isn't in a qualified device.

# For signatures from before July 2016, when the EU's directive 1999/93/EC
# applied.
esign-qualified-former = Made with a certificate that was qualified, and a secure device, under the EU's rules before eIDAS (1999/93/EC).
esign-qualified-former-certificate = Made with a certificate that was qualified under the EU's rules before eIDAS (1999/93/EC).
esign-qualified-no = Not a qualified signature (eIDAS).
esign-qualified-not-asked = Not checked: whether it is a qualified signature (eIDAS).

# $why is one of the esign-doubt messages.
esign-qualified-unknown = Unknown: whether it is a qualified signature (eIDAS). { $why }
esign-doubt-no-list = The EU trusted list couldn't be had.
esign-doubt-list = The EU trusted list doesn't settle it.
esign-doubt-country = Its issuer isn't from a country with an EU trusted list.
esign-doubt-revocation = It isn't known that the certificate is still good.
esign-doubt-certificate = The certificate has a problem.

# Buttons.
esign-show = Signature Details
esign-hide = Hide Details

# Opens the file a .p7m attachment holds.
esign-open-content = Open Signed File
esign-check = Check Online
esign-check-again = Check Again

# Beside Check Online.
esign-check-hint = Asks the certificate's issuer, and downloads the EU's trusted lists.
esign-checking = Checking…
esign-check-failed = Couldn't check online.
