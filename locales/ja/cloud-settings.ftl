# Picacho の日本語訳（locales/en から翻訳。各メッセージのコメントは
# そちらを参照してください）。

cloud-settings-explained = 送信サーバーには大きすぎる添付ファイルはここにアップロードされ、代わりにリンクとして送信されます。アップロード先は Nextcloud、WebDAV フォルダー、メールアカウントの Google ドライブ・OneDrive・Proton Drive・Tuta Drive、Dropbox、S3 互換バケット、iCloud Drive です。暗号化されたメッセージがこの方法で共有されることはありません。

cloud-settings-kind = ストレージ

cloud-settings-server-address = サーバーのアドレス

cloud-settings-folder-address = フォルダーのアドレス

cloud-settings-user-name = ユーザー名

cloud-settings-app-password = アプリパスワード

cloud-settings-password-kept = キーチェーンに保管されています。変更するには新しいパスワードを入力してください

cloud-settings-folder = フォルダー

cloud-settings-folder-caption = ファイルの保存先です。メッセージごとに個別のフォルダーに入ります

cloud-settings-public-address = 公開アドレス

cloud-settings-public-address-caption = フォルダー内のファイルを閲覧できる Web アドレス（WebDAV のアドレスと異なる場合）

cloud-settings-links-expire = リンクの有効期限

cloud-settings-never = なし

cloud-settings-days = { $days } 日

cloud-settings-in-use = 大きなファイルは { $host } から共有されます。

cloud-settings-not-set-up = 未設定: 大きな添付ファイルはメールで送信されます。

cloud-settings-check = 確認

cloud-settings-checking = 確認中…

cloud-settings-connected = 接続しました。

cloud-settings-remove = 削除

cloud-settings-save = 保存

cloud-settings-saved = クラウドストレージを保存しました

cloud-settings-needs-address-and-user = ストレージのアドレスとユーザー名を入力してください。

cloud-settings-account = アカウント

cloud-settings-account-caption = アカウント自身のストレージに、アカウントと同じ方法でサインインします。Picacho がアクセスできるのは、自身が置いたファイルだけです。

cloud-settings-no-google-account = Google ドライブを使うには、Google でサインインした Gmail アカウントを追加してください。

cloud-settings-no-graph-account = OneDrive を使うには、Microsoft Graph を使用する Outlook アカウントを追加してください。

cloud-settings-choose-an-account = ストレージを使用するアカウントを選択してください。

cloud-settings-connect = 接続

cloud-settings-connecting = ブラウザーでのサインインを待っています…

cloud-settings-in-use-elsewhere = { $host } は Apple デバイスで設定されています。ここでは大きな添付ファイルはメールで送信されます。

cloud-settings-needs-password = パスワードまたはシークレットキーを入力してください。保管されているのは Dropbox のものです。

cloud-settings-needs-endpoint-and-key = ストレージのエンドポイントとアクセスキー ID を入力してください。

cloud-settings-endpoint = エンドポイント

cloud-settings-endpoint-caption = s3.eu-west-1.amazonaws.com、<account>.r2.cloudflarestorage.com、s3.us-west-004.backblazeb2.com など

cloud-settings-bucket = バケット

cloud-settings-region = リージョン

cloud-settings-region-placeholder = エンドポイントから判断

cloud-settings-region-caption = AWS と Cloudflare R2 では空欄のままにします。それ以外はサービスでの名前を入力します（ない場合は us-east-1）

cloud-settings-access-key = アクセスキー ID

cloud-settings-secret-key = シークレットアクセスキー

cloud-settings-s3-public-address-caption = バケットのファイルが公開されている場所（公開バケットまたは CDN）です。無期限のリンクに使います。署名付きリンクの場合は空欄にします

cloud-settings-s3-links-expire-caption = 署名付きリンクの有効期間は最大 7 日です。公開アドレスがある場合は無期限になります。

cloud-settings-dropbox-caption = ファイルは Dropbox 内の Picacho のフォルダーに入り、それぞれにリンクを知っている人なら誰でも閲覧できるリンクが付きます。

cloud-settings-dropbox-connected = { $account } として接続しています。別のアカウントを使うには、もう一度接続してください。

cloud-settings-dropbox-not-connected = 未接続: 「接続」を押すとブラウザーで Dropbox が開きます。

cloud-settings-dropbox-not-registered = この Picacho のビルドには Dropbox のアプリキーがありません（設定 → 開発者 → 構成）。

cloud-settings-dropbox-links-expire-caption = 有効期限付きのリンクには Dropbox の有料プランが必要です。それ以外の場合は無期限になります。

cloud-settings-icloud-explained = ファイルは iCloud Drive 内の Picacho のフォルダーに置かれ、アップロードが終わると iCloud が誰でもコピーをダウンロードできるリンクを作成します。リンクの有効期間は iCloud が決めます。

cloud-settings-no-proton-account = Proton Drive を使うには、Proton アカウント（Bridge 経由ではなく Proton に直接サインインしたもの）を追加してください。

cloud-settings-proton-account-caption = アカウントのサインインを使って、そのアカウントの Proton Drive を使用します。ファイルはアップロード前にこのデバイスで暗号化され、リンクの # の後にパスワードが含まれます。

cloud-settings-not-allowed = { $host } は設定されていますが、組織が許可していません。大きな添付ファイルはメールで送信されます。

cloud-settings-turned-off-by-organization = 組織は、クラウドストレージからの大きな添付ファイルの共有を許可していません。

cloud-settings-limited-by-organization = 組織が許可しているのは、ここに表示されているストレージのみです。

cloud-settings-no-tuta-account = Tuta Drive を使うには、Tuta アカウントを追加してください。

cloud-settings-tuta-account-caption = アカウントのサインインで使う、専用の Tuta Drive です。ファイルはアップロード前にこのデバイスで暗号化され、リンクには # の後ろに鍵が含まれます。

cloud-settings-link-password-on = リンクにパスワードが必要

cloud-settings-link-password-on-caption = パスワードは別の方法で受信者に伝えてください。オフにすると、リンクを知っている人なら誰でもファイルを開けます。

cloud-settings-link-password = リンクのパスワード

cloud-settings-needs-link-password = リンクのパスワードを入力してください。

cloud-settings-links = 送信したリンク

cloud-settings-links-caption = Tuta Drive から送信したファイルへのリンクをコピー、変更、終了できます。

cloud-settings-links-show = 表示

cloud-settings-links-refresh = 更新

cloud-settings-links-loading = 読み込み中…

cloud-settings-links-none = 送信したリンクはまだありません。

cloud-settings-links-more = 古いリンク { $count } 件は表示されていません。

cloud-settings-link-sent = { $date } に送信

cloud-settings-link-ends = { $date } に終了

cloud-settings-link-no-end = 終了しない

cloud-settings-link-protected = パスワードが必要

cloud-settings-link-copy = リンクをコピー

cloud-settings-link-copied = リンクをコピーしました

cloud-settings-link-new-end = 無効になるまで

cloud-settings-link-add-password = パスワードを追加

cloud-settings-link-remove-password = パスワードを削除

cloud-settings-link-password-title = リンクを変更しますか？

cloud-settings-link-password-body = { $name } に新しいリンクが作られ、古いリンクは使えなくなります。送信できるよう、Picacho が新しいリンクをコピーします。

cloud-settings-link-new-copied = 新しいリンクをコピーしました。古いリンクは使えなくなりました。

cloud-settings-link-changed = リンクを変更しました

cloud-settings-link-stop = 共有を停止

cloud-settings-link-stop-title = { $name } の共有を停止しますか？

cloud-settings-link-stop-body = リンクは使えなくなります。ファイルは Tuta Drive に残ります。

cloud-settings-link-stopped = リンクを終了しました
