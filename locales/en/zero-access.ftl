# Pinal Mail's zero-access storage (src/sync/za, src/manage/zero_access.rs).

## Sealed data

zero-access-cant-be-opened = This can't be opened with the keys on this device: it was changed, or sealed to other keys.
zero-access-not-an-encrypted-file = This isn't a Pinal encrypted file.
zero-access-unknown-key-version = This was sealed to Pinal Mail key version { $version }, which this device wasn't given. Sign in to Pinal Mail again to get it.
zero-access-not-a-sealed-message = This isn't a sealed Pinal Mail message.
zero-access-not-a-sealed-object = This isn't a sealed Pinal calendar item or contact.
zero-access-index-too-large = A sealed message's index is larger than any message's could be.

## Key grants

zero-access-grant-signature-invalid = Pinal Accounts' key grant isn't signed by your account's identity key.
zero-access-grant-malformed = Pinal Accounts' key grant is malformed ({ $field }).
zero-access-grant-unsupported = Pinal Accounts sent a key grant this version of Picacho doesn't read. Update Picacho.
zero-access-grant-for-another-sign-in = Pinal Accounts sent a key grant made for another sign-in.
zero-access-grant-for-another-account = Pinal Accounts sent a key grant for another account.
zero-access-identity-key-changed = Your Pinal account's identity key isn't the one this device knows, so its keys weren't accepted. If you reset your account's keys at Pinal Accounts, remove this account from Picacho and add it again.
zero-access-grant-unknown-mode = Pinal Accounts says Mail is in a mode Picacho doesn't know ({ $mode }). Update Picacho.
zero-access-grant-key-mismatch = A key in Pinal Accounts' key grant isn't the key your account publishes.
zero-access-couldnt-reach-pinal-accounts = Couldn't reach Pinal Accounts for your mail keys. Check your connection and sign in again.
zero-access-grant-refused = Pinal Accounts didn't give this sign-in your mail keys. Sign in again.
zero-access-pinal-accounts-answered = Pinal Accounts answered { $status } when asked for your mail keys.

## Pinal Mail's API

zero-access-not-zero-access = This Pinal Mail account isn't zero-access any more. Sign in again to read it over IMAP.
zero-access-start-over = Pinal Mail no longer knows where this list left off; it's read again from the start.
zero-access-changed-elsewhere = It was changed elsewhere meanwhile. It's read again; make your change again if it's still needed.
zero-access-not-sealed-yet = Pinal Mail is still sealing what it kept before zero-access was turned on. Try again soon.
zero-access-unexpected-answer = Pinal Mail sent an answer Picacho didn't expect.
zero-access-answer-too-large = Pinal Mail's answer was larger than any could be.
zero-access-couldnt-reach-pinal-mail = Couldn't reach Pinal Mail. Check your connection.
zero-access-sign-in-again-for-access = This sign-in doesn't allow that. Sign in to Pinal Mail again, allowing calendars and contacts.
zero-access-add-a-recipient = Add at least one recipient.

## Signing in

# Shown while the browser is open; Pinal's consent screen shows the same code.
zero-access-confirmation-code = Pinal will show the code { $code }. Allow only if it's the same code.
zero-access-calendar-access-refused = Pinal didn't give this sign-in access to your calendars and contacts.
zero-access-no-keys = This device doesn't have your Pinal Mail keys. Sign in to Pinal Mail again to get them.
zero-access-keys-rotated = Your Pinal Mail keys were changed. Sign in to Pinal Mail again to get the new ones.

## Mail

zero-access-no-such-mailbox = Pinal Mail has no mailbox { $name }.
zero-access-not-from-this-account = This message isn't from this Pinal Mail account.
zero-access-not-listed-yet = This message hasn't been listed from Pinal Mail yet. Check for mail, then try again.
zero-access-message-too-large = This message is larger than Picacho opens.
zero-access-label-not-allowed = Pinal Mail can't keep the label "{ $label }": use letters, digits and punctuation without spaces or quotes.
zero-access-folder-name-not-allowed = Folder names can't be empty or contain "/".
# The subject shown for a message whose sealed index can't be opened.
zero-access-unopenable-subject = (This message can't be opened with the keys on this device)

## Calendars and contacts

zero-access-only-zero-access-accounts = Only zero-access Pinal Mail accounts keep sealed calendars and contacts.
zero-access-not-a-pinal-collection = This isn't one of Pinal Mail's sealed calendars or address books.
zero-access-object-too-large = This item is too large for Pinal Mail.
zero-access-object-without-uid = This item has no identifier (UID).
zero-access-app-passwords-need-open-mode = Pinal Mail didn't take the app password. App passwords work only in Open mode, which is turned on in Pinal's Privacy tab.
zero-access-not-an-app-password = That isn't a Pinal app password. Make one in Pinal's Privacy tab: it looks like abcd2345-efgh6789-…

## Settings

zero-access-title = Zero-access mail
zero-access-off = Zero-access storage is off
zero-access-off-about = Turn it on for Pinal Mail in your Pinal account, then sign in again here.
zero-access-mode-private = Private mode: Pinal's servers can't read your mail, calendars or contacts; only Pinal's own apps, with your keys, can.
zero-access-mode-open = Open mode: standard mail apps can also sign in, with app passwords, while Pinal's servers keep your keys in memory for them.
zero-access-read-sealed = Picacho reads it sealed and opens it on this device; searches run here.
zero-access-read-with-app-password = Picacho reads it over IMAP with an app password, as other mail apps do.
zero-access-privacy-tab = Privacy settings
zero-access-app-password = Use an app password instead
zero-access-app-password-about = In Open mode, reads this mailbox over IMAP and SMTP, as other mail apps do, instead of opening it here. Make the app password in Pinal's Privacy tab.
zero-access-use-app-password = Use app password
zero-access-open-here-instead = Open mail on this device instead
zero-access-open-here-instead-about = Sign in to Pinal again to read this mailbox sealed, with your keys on this device, as in Private mode.
