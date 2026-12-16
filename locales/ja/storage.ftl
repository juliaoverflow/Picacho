# Picacho の日本語訳（locales/en から翻訳。各メッセージのコメントは
# そちらを参照してください）。

storage-title = ストレージ

storage-caption = メールがサーバーとこのデバイスで使っている容量と、最初に整理すべきもの。「削除」はメッセージから添付ファイルを取り除き（サーバー上でも）、それぞれの場所に短いメモを残します。「取り出す」は先にファイルとして保存します。

storage-refresh = 更新

storage-measuring = 計測中…

storage-measured = { $when } に計測

storage-couldnt-measure = ストレージを計測できませんでした: { $e }

storage-mailboxes = メールボックス

storage-account-here = このデバイスに { $shown } 件、{ $size }

storage-account-attachments = 添付ファイル付きメッセージに { $size }

storage-deleted-storage = そのうち { $size } は、サーバーにまだ残っている削除済みのメールです。

storage-server-folders = サーバー上: { $folders }

storage-show-for = リストを表示する対象

storage-all-accounts = すべてのアカウント

storage-on-this-device = このデバイス

storage-device-total = Picacho はこのデバイスで { $size } を使用しています

storage-database = メールデータベース

storage-database-caption = リスト、本文、設定。うちダウンロード済みメッセージが { $size }。

storage-database-free = そのうち { $size } は返却できる空き領域です。

storage-database-free-on-quit = そのうち { $size } は空き領域で、Picacho の終了時に返却されます。

storage-give-back = 空き領域を返却

storage-giving-back = 返却中…

storage-space-given-back = メールデータベースが { $size } 小さくなりました。

storage-nothing-to-give-back = 返却できる空き領域はまだありませんでした。Picacho の終了時に返却されます。

storage-maildir = Maildir ストレージ

storage-maildir-caption = 「バックアップと同期」の Maildir ストレージが保存する、ファイルとしてのダウンロード済みメッセージ。

storage-local-folders-caption = どのアカウントにも属さず、このデバイスに保存しているメール。

storage-models-caption = サインインコード、日付、カテゴリ、要約のためのモデル。

storage-translation-models = 翻訳モデル

storage-translation-models-caption = このデバイスでメールを翻訳するための Envoy Translate の言語。

storage-opened = 開いた添付ファイル

storage-opened-caption = 添付ファイルを他のアプリで開くために作ったコピー。必要になればまた作られます。

storage-clear = 消去

storage-clearing = 消去中…

storage-opened-cleared = 開いた添付ファイルのコピー { $size } を消去しました。

storage-partials = 未完了のダウンロード

storage-partials-caption = ダウンロード中の大きなメッセージの一部。止まってから 1 週間で削除されます。

storage-manage = 管理

storage-open = 開く

storage-at-least = 少なくとも { $size }

storage-top-senders = 容量の大きい差出人

storage-senders-caption = サーバーの計測で、誰のメールがいちばん容量を使っているか。

storage-unknown-sender = 差出人なし

storage-messages = { $shown } 件のメッセージ

storage-show-mail = メールを表示

storage-largest-messages = 大きいメッセージ

storage-largest-attachments = 大きい添付ファイル

storage-strip-caption = 「削除」と「取り出す」は先に確認します。メッセージは添付ファイルなしで書き直され、マークと日付を保ったまま元の場所に戻されてから、元のメッセージが削除されます。

storage-largest-local = ローカルフォルダ内の大きいもの

storage-nothing-here = まだ何もありません。

storage-strip = 削除

storage-detach = 取り出す…

storage-local-detach-body = { $names } は次に選ぶ場所に保存されてから、このメッセージのファイルから削除されます。それぞれの保存先はメッセージ内のメモに記されます。元に戻すことはできません。メッセージが署名されている場合は、署名も削除されます。

storage-local-delete-body = { $names } はこのメッセージのファイルから完全に削除され、それぞれの場所に短いメモが残ります。元に戻すことはできないので、残したいものは先に保存してください。メッセージが署名されている場合は、署名も削除されます。

storage-local-changed = 添付ファイルの削除中にメッセージのファイルが変更されたため、何も削除されませんでした。もう一度お試しください。

storage-deleted-messages = { $count ->
       *[other] サーバー上の { $shown } 件のメッセージが削除済みとしてマークされています。
    }
