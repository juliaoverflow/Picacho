# Copied secrets (Local AI's sign-in codes, `MailApp::copy_code`)

Copied secrets (Local AI's sign-in codes, `MailApp::copy_code`): `display/secret_clipboard.rs` (`copy`, tests in `secret_clipboard_tests.rs`) refuses anything not `acceptable` (empty, over 64 bytes, or with control characters) and puts the rest on the system's clipboard marked sensitive: macOS through NSPasteboard (`prepareForNewContentsWithOptions:` with `CurrentHostOnly`, so not on Universal Clipboard, and nspasteboard.org's `org.nspasteboard.ConcealedType` and `TransientType`, set before the text);
iOS through `UIPasteboard setItems:options:` with `UIPasteboardOptionLocalOnly` and `UIPasteboardOptionExpirationDate` (`secret_clipboard_ios.rs`, type-checked alone by `scripts/check-ios-secret-clipboard.sh`);
Windows through arboard with `ExcludeClipboardContentFromMonitorProcessing`, `CanIncludeInClipboardHistory` and `CanUploadToCloudClipboard`;
Linux and the BSDs through arboard (Wayland's data-control protocol, else X11) with `x-kde-passwordManagerHint: secret`, written off the window's thread by a clipboard owner kept in a static until the code expires (on X11 it serves the text only while it lives);
Android through `android::copy_sensitive_to_system` (`EXTRA_IS_SENSITIVE`). Where the marked copy fails, the text goes to GPUI's clipboard unmarked.
Everywhere but Android (which clears its clipboard itself) the code is cleared after `LIFETIME` (two minutes) if nothing was copied since: by the pasteboard's change count (macOS), the clipboard's sequence number compared with the clipboard open (Windows), the clipboard's text compared with the held code (Linux, off the window's thread) or by GPUI's clipboard (the unmarked fallback, and tests);
iOS's expiration date does it there. A per-app `Copies` global numbers the copies, so an earlier copy's expiry never clears a later one.
The code is kept in `Zeroizing` strings on Picacho's side.
