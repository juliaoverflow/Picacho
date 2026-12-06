# Picacho の日本語訳（locales/en から翻訳。各メッセージのコメントは
# そちらを参照してください）。

## 名前と場所の確認

local-folders-enter-a-name = フォルダー名を入力してください。

local-folders-name-too-long = フォルダー名は最大 { $max } バイトです。

local-folders-name-characters = フォルダー名には / \ : * ? " < > | や制御文字を含められません。

local-folders-name-dots = フォルダー名の先頭や末尾にドットは使えません。

local-folders-name-reserved = 「{ $name }」はこのコンピューターが予約している名前です。別の名前を選んでください。

local-folders-too-deep = フォルダーは最大 { $max } 階層までしか入れ子にできません。

local-folders-folder-exists = ここにはすでに「{ $name }」というフォルダーがあります。

local-folders-folder-missing = ローカルフォルダー { $path } はもう存在しません。

local-folders-cant-move-into-itself = フォルダーをそれ自身やその中のフォルダーに移動することはできません。

local-folders-already-there = これらのメッセージはすでにこのフォルダーにあります。

local-folders-cant-remove-from-mailbox = このメールボックスからメールをアーカイブすることはできますが、サーバーから削除することはできません。メッセージがほかのフォルダーにも保存されているためです。

local-folders-message-missing = このメッセージはもうローカルフォルダーにありません。

local-folders-message-too-large = このメッセージは大きすぎて開けません。

local-folders-couldnt-write = { $path } に書き込めませんでした。

local-folders-couldnt-delete = { $path } を削除できませんでした。

## フォルダーの保存場所

local-folders-location-unavailable = ローカルフォルダーの保存場所 { $path } を利用できません。ディスクを接続するか、別の場所を選んでください。

local-folders-location-not-absolute = フォルダーをフルパスで選んでください。

local-folders-location-not-a-folder = フォルダーではありません。

local-folders-location-overlaps = ローカルフォルダーをそこに保存することはできません。Picacho のデータ以外の、ディスク全体ではないフォルダーを選んでください。

local-folders-location-not-empty = 空のフォルダー、または Maildir フォルダーだけを含むフォルダーを選んでください。ローカルフォルダーは中のすべてのフォルダーをメールとして扱います。

## ページ

local-folders-title = ローカルフォルダー

local-folders-more = その他

local-folders-search = 差出人、宛先、件名を検索

local-folders-folder-name = フォルダー名

local-folders-new-folder = 新しいローカルフォルダー…

local-folders-new-folder-inside = 中に新しいフォルダー…

local-folders-move-folder = フォルダーの移動先…

local-folders-to-the-top = 最上位へ

local-folders-show-in-files = ファイルマネージャーで表示

local-folders-change-location = 保存場所を変更…

local-folders-default-location = Picacho のデータフォルダーに保存

local-folders-choose = 選択

local-folders-location-set = ローカルフォルダーは { $path } に保存されるようになりました。

local-folders-none = ローカルフォルダーはまだありません。作成すると、どのアカウントとも別に、このコンピューターにメールを保存できます。

local-folders-intro = フォルダーを選んでください。ここに保存したメールはどのアカウントにも属しません。メールボックスのメニューからここにアーカイブするか、メッセージのメニューからここにコピーします。

local-folders-all-folders = すべてのフォルダー

local-folders-folder-actions = フォルダーの操作

local-folders-message-actions = メッセージの操作

local-folders-close-preview = プレビューを閉じる

local-folders-count = { $shown } 件のメッセージ

local-folders-picked = { $shown } 件を選択中

local-folders-none-match = 検索に一致するメッセージはありません。

local-folders-folder-empty = このフォルダーは空です。

local-folders-unknown-sender = 不明な差出人

local-folders-from = 差出人

local-folders-to = 宛先

local-folders-cc = Cc

local-folders-date = 日付

local-folders-move = 移動先…

local-folders-restore = アカウントに移動…

local-folders-stop = 停止

local-folders-stopped = 残りを処理する前に停止しました

local-folders-busy = 完了するまでお待ちください: { $job }

local-folders-save-file = ファイルとして保存…

local-folders-saved-file = { $path } を保存しました

## メニュー

local-folders-copy-to-local = ローカルフォルダーにコピー…

local-folders-move-to-local = ローカルフォルダーに移動…

local-folders-move-to-folder = フォルダーに移動…

local-folders-copy-to-folder = フォルダーにコピー…

local-folders-copy-to-account = アカウントにコピー…

local-folders-move-to-account = アカウントに移動…

local-folders-archive-mailbox = ローカルフォルダーにアーカイブ…

local-folders-new-named = 新しいフォルダー { $folder }

## ダイアログ

local-folders-new-folder-title = 新しいローカルフォルダー

local-folders-rename-title = ローカルフォルダーの名前を変更

local-folders-create = 作成

local-folders-new-at-top = ローカルフォルダーの最上位に作成するフォルダーです。

local-folders-new-inside = { $folder } の中に作成するフォルダーです。

local-folders-new-for-messages = この { $shown } 件のメッセージ用に、ローカルフォルダーの最上位に作成するフォルダーです。

local-folders-rename-caption = { $folder } の新しい名前です。

local-folders-delete-folder-body = { $folder }、その中の { $shown } 件のメッセージ、および中のフォルダーが、このコンピューターから完全に削除されます。

local-folders-delete-body = この { $shown } 件のメッセージは、このコンピューターから完全に削除されます。コピーしていない限り、ほかには保存されていません。

local-folders-move-title = ローカルフォルダーに移動

local-folders-move-body = この { $shown } 件のメッセージは、このコンピューターの { $folder } に保存された後、サーバーから削除されます（Gmail ではゴミ箱に移動します）。

local-folders-move-confirm = 移動

local-folders-archive-title = ローカルフォルダーにアーカイブ

local-folders-archive-intro = { $account } の { $mailbox } を、どのアカウントにも属さないローカルフォルダーに、各メッセージを配信されたままの形でこのコンピューターに保存します。

local-folders-into = 保存先

local-folders-which = メッセージ

local-folders-all-mail = すべて

local-folders-older-than = { $days ->
        [30] 1 か月より前
        [90] 3 か月より前
        [365] 1 年より前
        [730] 2 年より前
       *[other] { $days } 日より前
    }

local-folders-remove-from-server = サーバーから削除

local-folders-remove-caption = 各メッセージはここに保存された後、サーバーから削除されます（Gmail ではゴミ箱に移動します）。すでにフォルダーにあるメッセージは保存済みとみなされます。

local-folders-archive-whole = 最初にサーバー上のメールボックス全体を一覧表示するため、このコンピューターにまだダウンロードしていないメールもアーカイブされます。

local-folders-archive = アーカイブ

local-folders-archive-and-remove = アーカイブして削除

## 進行状況と結果

local-folders-copying = { $shown } 件のメッセージを { $place } にコピー中…

local-folders-moving = { $shown } 件のメッセージを { $place } に移動中…

local-folders-archiving = { $place } にアーカイブ中…

local-folders-archiving-removing = { $place } にアーカイブし、サーバーから削除中…

local-folders-importing = { $place } にインポート中…

local-folders-restoring = { $shown } 件のメッセージを { $place } に移動中…

local-folders-copied-to = { $shown } 件のメッセージを { $place } にコピーしました

local-folders-moved-to = { $shown } 件のメッセージを { $place } に移動しました

local-folders-restored-to = { $shown } 件のメッセージを { $place } に追加しました

local-folders-imported-into = { $shown } 件のメッセージを { $place } にインポートしました

local-folders-exported = { $shown } 件のメッセージをエクスポートしました

local-folders-already-kept = { $shown } 件はすでにありました

local-folders-deleted = { $shown } 件のメッセージを削除しました

local-folders-deleted-folder = { $folder } と { $shown } 件のメッセージを削除しました

## 暗号化

local-folders-key-missing = ローカルフォルダーの鍵がこのコンピューターのキーチェーンにないため、暗号化されたメッセージを開けません。

local-folders-key-not-saved = ローカルフォルダーの鍵をキーチェーンに保存できなかったため、何も暗号化されませんでした。

local-folders-other-key = このメッセージは、このコンピューターにない鍵を使って、別のコンピューターまたはプロファイルで暗号化されました。

local-folders-converting = ローカルフォルダーをデータベースの暗号化設定に合わせています…

local-folders-converted = ローカルフォルダーはデータベースの暗号化設定に従うようになりました。

## ゴミ箱

local-folders-trash-stays = ローカルフォルダーのゴミ箱は、名前の変更、移動、削除ができません。代わりに空にしてください。

local-folders-empty-trash-body = ローカルフォルダーのゴミ箱にあるものはすべて、このコンピューターから完全に削除されます。

local-folders-emptied = ゴミ箱を空にしました: { $shown } 件のメッセージを削除しました

local-folders-to-trash-menu = ゴミ箱に移動

local-folders-to-trash = { $shown } 件のメッセージをゴミ箱に移動しました

local-folders-folder-to-trash-menu = フォルダーをゴミ箱に移動

local-folders-delete-folder-for-good = フォルダーを完全に削除…

local-folders-folder-to-trash = { $folder } とその中の { $shown } 件のメッセージをゴミ箱に移動しました

## サーバーからのアーカイブ

local-folders-unlisted = サーバー上の { $shown } 件のメッセージは一覧表示できなかったため、そのまま残しました

local-folders-offline = サーバーに接続できなかったため、このコンピューター上のメールのみをアーカイブしました

## プレビュー

local-folders-show-html = 書式を表示

local-folders-plain-text = プレーンテキスト

local-folders-load-remote = リモートコンテンツを読み込む

local-folders-save-attachment = { $name } を保存

local-folders-synced = 別のアプリで同期（mbsync、offlineimap）

local-folders-synced-on = ローカルフォルダーのファイルは、同期するアプリが扱えるようそのままの形式で保たれ、そのアプリによる変更はすぐここに反映されます。

local-folders-synced-off = Picacho のデータが暗号化されている間、ローカルフォルダーのファイルも再び暗号化されます。

local-folders-synced-needs-location = 別のアプリで同期できるのは、あなたが選んだ場所だけです。

local-folders-layout-nested = フォルダーの中にフォルダー（mbsync の「Verbatim」）

local-folders-layout-maildir-plus = Maildir++: 受信トレイが最上位、.フォルダー.サブフォルダー

local-folders-layout-flat = フラット: フォルダー.サブフォルダー（offlineimap）

local-folders-name-dots-flat = この場所ではフォルダー名にドットを使えません。この場所ではドットでフォルダーを区切ります。

local-folders-inbox-is-the-root = Maildir++ の場所では、受信トレイがその場所そのものです。受信トレイの中にフォルダーはなく、ほかのフォルダーに INBOX という名前は付けられません。

local-folders-synced-zero-access = このメッセージ自体の暗号化は、別のアプリが同期するフォルダーには保てません。そのアプリのサーバーに読める状態で届いてしまいます。
