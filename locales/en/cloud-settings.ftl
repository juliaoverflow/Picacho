# src/display/cloud_settings.rs: Settings → Composing → Large attachments.

cloud-settings-explained = Attachments too large for your outgoing server are uploaded here and sent as links instead: to Nextcloud, a WebDAV folder, a mail account’s Google Drive, OneDrive, Proton Drive or Tuta Drive, Dropbox, an S3-compatible bucket, or iCloud Drive. Encrypted messages are never shared this way.

cloud-settings-kind = Storage

cloud-settings-server-address = Server address

cloud-settings-folder-address = Folder address

cloud-settings-user-name = User name

cloud-settings-app-password = App password

cloud-settings-password-kept = Kept in the keychain; type a new one to change it

cloud-settings-folder = Folder

cloud-settings-folder-caption = Where files go, each message’s in a folder of its own

cloud-settings-public-address = Public address

cloud-settings-public-address-caption = The web address the folder’s files are seen at, if not their WebDAV address

cloud-settings-links-expire = Links stop working after

cloud-settings-never = Never

cloud-settings-days = { $days } days

cloud-settings-in-use = Large files are shared from { $host }.

cloud-settings-not-set-up = Not set up: large attachments are sent by mail.

cloud-settings-check = Check

cloud-settings-checking = Checking…

cloud-settings-connected = Connected.

cloud-settings-remove = Remove

cloud-settings-save = Save

cloud-settings-saved = Cloud storage saved

cloud-settings-needs-address-and-user = Enter the storage’s address and your user name.

cloud-settings-account = Account

cloud-settings-account-caption = Its own storage, signed in to as the account is. Picacho is given access only to the files it puts there.

cloud-settings-no-google-account = Add a Gmail account signed in with Google to use its Drive.

cloud-settings-no-graph-account = Add an Outlook account using Microsoft Graph to use its OneDrive.

cloud-settings-choose-an-account = Choose the account whose storage to use.

cloud-settings-connect = Connect

cloud-settings-connecting = Waiting for the sign-in in your browser…

cloud-settings-in-use-elsewhere = { $host } is set up on an Apple device: large attachments are sent by mail here.

cloud-settings-needs-password = Enter the password or secret key: the one kept was Dropbox’s.

cloud-settings-needs-endpoint-and-key = Enter the storage’s endpoint and your access key ID.

cloud-settings-endpoint = Endpoint

cloud-settings-endpoint-caption = Such as s3.eu-west-1.amazonaws.com, <account>.r2.cloudflarestorage.com or s3.us-west-004.backblazeb2.com

cloud-settings-bucket = Bucket

cloud-settings-region = Region

cloud-settings-region-placeholder = Told from the endpoint

cloud-settings-region-caption = Leave empty for AWS’s and Cloudflare R2’s; else as the service names it (us-east-1 when it has none)

cloud-settings-access-key = Access key ID

cloud-settings-secret-key = Secret access key

cloud-settings-s3-public-address-caption = Where the bucket’s files are seen publicly (a public bucket or a CDN), for links that don’t end; empty for signed links

cloud-settings-s3-links-expire-caption = Signed links work for at most 7 days; with a public address they don’t end.

cloud-settings-dropbox-caption = Files go in Picacho’s folder in your Dropbox, each with a link anyone who has it can view.

cloud-settings-dropbox-connected = Connected as { $account }. Connect again to use another account.

cloud-settings-dropbox-not-connected = Not connected: Connect opens Dropbox in your browser.

cloud-settings-dropbox-not-registered = This build of Picacho has no Dropbox app key (Settings → Developer → Config).

cloud-settings-dropbox-links-expire-caption = Links that end need a paid Dropbox plan; otherwise they don’t end.

cloud-settings-icloud-explained = Files are put in Picacho’s folder in iCloud Drive, and iCloud makes a link anyone can download a copy from once it has uploaded them. iCloud decides how long links work.

cloud-settings-no-proton-account = Add a Proton account (signed in to Proton directly, not through Bridge) to use its Proton Drive.

cloud-settings-proton-account-caption = Its own Proton Drive, over the account’s sign-in. Files are encrypted on this device before they’re uploaded; links carry their password after the #.

cloud-settings-no-tuta-account = Add a Tuta account to use its Tuta Drive.

cloud-settings-tuta-account-caption = Its own Tuta Drive, over the account’s sign-in. Files are encrypted on this device before they’re uploaded; links carry their key after the #.

cloud-settings-link-password-on = Links need a password

cloud-settings-link-password-on-caption = Tell recipients the password another way. Off: anyone with a link can open its file.

cloud-settings-link-password = Link password

cloud-settings-needs-link-password = Type a password for the links.

cloud-settings-links = Links sent

cloud-settings-links-caption = Copy, change or end the links to files you sent from Tuta Drive.

cloud-settings-links-show = Show

cloud-settings-links-refresh = Refresh

cloud-settings-links-loading = Loading…

cloud-settings-links-none = No links sent yet.

# $count: how many older links aren't listed
cloud-settings-links-more = { $count ->
        [one] { $count } older link isn’t shown.
       *[other] { $count } older links aren’t shown.
    }

# $date: when the file was sent
cloud-settings-link-sent = Sent { $date }

# $date: when the link stops working
cloud-settings-link-ends = Ends { $date }

cloud-settings-link-no-end = Doesn’t end

cloud-settings-link-protected = Needs the password

cloud-settings-link-copy = Copy link

cloud-settings-link-copied = Link copied

# Before a menu: Never, 7 days, 30 days, 90 days (from now)
cloud-settings-link-new-end = Stops working after

cloud-settings-link-add-password = Add password

cloud-settings-link-remove-password = Remove password

cloud-settings-link-password-title = Change the link?

# $name: the file's name
cloud-settings-link-password-body = { $name } gets a new link and the old one stops working. Picacho copies the new link for you to send.

cloud-settings-link-new-copied = New link copied. The old one no longer works.

cloud-settings-link-changed = Link changed

cloud-settings-link-stop = Stop sharing

# $name: the file's name
cloud-settings-link-stop-title = Stop sharing { $name }?

cloud-settings-link-stop-body = The link stops working. The file stays in Tuta Drive.

cloud-settings-link-stopped = Link ended

cloud-settings-not-allowed = { $host } is set up, but your organization doesn’t allow it: large attachments are sent by mail.

cloud-settings-turned-off-by-organization = Your organization doesn’t allow sharing large attachments from cloud storage.

cloud-settings-limited-by-organization = Your organization allows only the storages listed here.
