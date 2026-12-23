# Text from the Android and iOS glue (src/android, src/ios), mostly
# errors, and from the app's start (src/main.rs).

android-keys-security-keys-cant-be-used-on = Security keys can't be used on this phone.

android-keys-sign-in-cancelled = Sign-in cancelled.

android-keys-picacho-wasnt-allowed-to-use-the = Picacho wasn't allowed to use the security key. Plug it in again, and allow Picacho to use it.

android-keys-passkeys-cant-be-used-on-this = Passkeys can't be used on this phone.

android-keys-using-a-passkey-was-cancelled = Using a passkey was cancelled.

android-keys-open-picacho-to-use-a-passkey = Open Picacho to use a passkey.

android-keys-no-passkey-for-this-proton-account = No passkey for this Proton account was found. Use another way, or the code from your authenticator app.

android-keys-passkeys-need-android-14-or-later = Passkeys need Android 14 or later here. Use a security key, or the code from your authenticator app.

android-keys-your-password-manager-didnt-let-picacho = Your password manager didn't let Picacho use your Proton passkey: it only lets browsers it knows ask for another site's passkeys. Use a security key, or the code from your authenticator app.

android-keys-the-passkey-didnt-work = The passkey didn't work.

android-keys-the-passkey-didnt-work-2 = The passkey didn't work ({ $detail }).

android-keys-the-passkeys-answer-couldnt-be-read = The passkey's answer couldn't be read.

android-keys-the-passkeys-answer-was-incomplete = The passkey's answer was incomplete.

android-saving-isnt-available-yet = Saving isn't available yet

android-couldnt-save-the-file = Couldn't save the file

android-saved-file-couldnt-be-checked = The saved file couldn't be read back to check it.

android-could-not-open-the-browser = Couldn't open the browser

android-proton-wants-to-check-that-its = Proton wants to check that it's you, but its check couldn't be shown.

android-sign-in-cancelled = Sign-in cancelled.

# The title of Android's fingerprint or face prompt
android-unlock-picacho = Unlock Picacho

# The button in Android's fingerprint or face prompt that asks for the app's passcode instead
android-use-passcode = Use Passcode

android-the-fingerprint-or-face-prompt-couldnt = The fingerprint or face prompt couldn't be shown.

android-this-phones-android-is-too-old = This phone's Android is too old for fingerprint or face unlock.

ios-keys-this-device-cant-read-security-keys = This device can't read security keys: it has no NFC. Use a passkey on another device, or the code from your authenticator app.

# On iOS's NFC sheet, when something that isn't a security key is held to the iPhone
ios-keys-that-isnt-a-security-key = That isn't a security key. Hold your security key near the top of your iPhone.

# On iOS's NFC sheet, when the security key moved away before it could be read
ios-keys-hold-your-security-key-still = Hold your security key still, near the top of your iPhone.

ios-keys-sign-in-cancelled = Sign-in cancelled.

ios-keys-no-security-key-was-found-hold = No security key was found. Hold it flat against the top of your iPhone, and try again.

ios-keys-using-the-security-key-was-cancelled = Using the security key was cancelled.

ios-proton-wants-to-check-that-its = Proton wants to check that it's you, but its check couldn't be shown.

# The title of the screen where Proton checks that it's you (a CAPTCHA)
ios-verify-that-its-you = Verify that it's you

ios-sign-in-cancelled = Sign-in cancelled.

main-cannot-find-the-application-data-directory = Can't find the app's data folder

main-picacho-is-already-running-but-isnt = Picacho is already running but isn't responding. Quit it, then open Picacho again.
main-no-such-profile = There is no profile called “{ $name }”. The profiles are: { $profiles }.

# The command line (picacho unread, search, sync, lock, compose). Options
# and commands are typed as they are: leave them in English.
cli-see-help = Run “picacho help” to see the commands and what they take.
cli-unknown-option = There is no option “{ $option }” here.
cli-needs-value = “{ $option }” needs a value after it.
cli-not-a-number = “{ $value }” isn't a number “{ $option }” takes.
cli-search-needs-words = Say what to search for.
cli-unexpected = “{ $command }” doesn't take “{ $argument }”.
cli-body-unreadable = The message's text couldn't be read: { $error }
cli-body-too-long = The message's text is longer than Picacho takes.
cli-not-a-file = “{ $path }” isn't a file that can be attached.
cli-no-answer = Picacho didn't answer in time.
cli-other-version = The Picacho that's running doesn't understand this request. Quit it, then open Picacho again.
cli-bad-request = Picacho couldn't read the request: { $detail }
cli-busy = Picacho is busy with other requests. Try again in a moment.
cli-unavailable = Picacho can't do this now.
cli-locked = Picacho is locked. Unlock it, then try again.
cli-scope = Settings → Privacy → Programs on This Computer doesn’t let programs do this. It needs “{ $scope }”.
cli-scope-folder = Settings → Privacy → Programs on This Computer keeps this folder from programs.
cli-policy = Your organization’s policy ({ $key }) doesn’t let programs do this.
cli-paused = Agent access is paused in Settings → Privacy. Turn off Pause Agent Access to let programs ask Picacho about mail.
cli-lock-off = The app lock is off. Turn it on in Settings → Privacy.
cli-no-such-account = There is no account “{ $account }”.
cli-no-such-message = There is no message “{ $id }” that programs can read here.
cli-no-such-attachment = The message has no attachment { $part }. Run “picacho attachment list” to see its attachments.
cli-not-downloaded = This isn't on this computer. Open the message in Picacho to download it, then try again.
cli-kept-in-memory = This message is encrypted or in a zero-access mailbox, so Picacho never gives what it holds to programs.
cli-too-large = “{ $name }” is larger than Picacho allows here.
cli-file-exists = “{ $path }” is there already. Use --overwrite to replace it.
cli-path-refused = Picacho doesn't let programs use “{ $path }” ({ $reason }): links, hidden files and folders, the system's folders and apps' own data are kept from them.
cli-needs-attention = It needs your attention in Picacho before it can be checked.
cli-throttled = Its server asked Picacho to wait before checking again.
cli-not-checked = It wasn't checked before Picacho stopped.
cli-see-command-help = Run “picacho help { $command }” to see what it takes.
cli-unknown-format = There is no format “{ $format }”. Use json, jsonl, markdown or plain.
cli-unknown-command = There is no command “{ $command }”.
cli-input-source = “{ $value }” doesn't say where the input is. Use - for standard input or @FILE for a file.
cli-stdin-twice = Only one of --input-json and --body-file can read standard input.
cli-bad-idempotency-key = An idempotency key is 1 to { $max } letters, digits, dots, colons, hyphens and underscores.
cli-input-invalid = The input isn't a request Picacho takes here: { $error }
cli-stdin-is-terminal = Standard input is a terminal and --non-interactive was given. Pipe the input in, or name a file.
cli-input-unreadable = The input couldn't be read: { $error }
cli-input-too-long = The input is longer than Picacho takes.
cli-not-all-checked = Not every account could be checked.
cli-key-reused = This idempotency key was already used for a different request.
cli-in-progress = The request first sent with this idempotency key is still being answered. Try again in a moment.
cli-declined = You didn't allow this change, so nothing was done.
cli-confirmation-required = This change needs your confirmation, and the program asking couldn't ask you for it, so nothing was done. You can make it in Picacho.
cli-cancelled = The request was cancelled before it was done.
cli-draft-in-use = { $reason ->
    [open] You have this draft open in Picacho, so programs can't change or delete it until you close it.
    [scheduled] This draft is scheduled to send, so programs can't change or delete it.
   *[other] This draft is being sent, so programs can't change or delete it.
}

# The command line's console program (picacho-cli; on Windows the
# installer's bin\picacho.exe), which starts Picacho and waits for it.
# Shown after “picacho: ” when Picacho can't be started. Only plain text
# and variables here: this program has no plural or other selectors.
cli-shim-no-location = Can't tell where this program is: { $error }
cli-shim-not-found = Picacho isn't beside { $dir } or a folder up. Install Picacho again.
cli-shim-cannot-start = Couldn't start Picacho ({ $program }): { $error }
cli-shim-lost = Lost track of Picacho ({ $program }): { $error }
cli-shim-started-by-itself = This program was started by another copy of itself. Is a copy of it where Picacho's own program should be? Install Picacho again.
