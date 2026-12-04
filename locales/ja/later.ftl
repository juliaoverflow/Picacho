# Picacho の日本語訳（locales/en から翻訳。各メッセージのコメントは
# そちらを参照してください）。

later-snoozing-needs-mail-kept-on-the = スヌーズするには、メールがサーバー（IMAP）に保存されている必要があります。

later-snooze-until = スヌーズの期限

later-snoozed-messages-until = { $count ->
        [1] { $when }までスヌーズしました
       *[other] { $count } 件のメッセージを { $when }までスヌーズしました
    }

later-couldnt-snooze = スヌーズできませんでした: { $e }

later-back-from-snooze = スヌーズから戻りました: { $subject }

later-snoozed-messages-are-back-in-the = スヌーズした { $count } 件のメッセージが受信トレイに戻りました

later-couldnt-bring-back-snoozed-mail = スヌーズしたメールを戻せませんでした: { $e }

later-unsnooze = スヌーズを解除

later-snooze-until-another-time = @別の日時までスヌーズ

later-snoozed-until-it-comes-back-to = { $when }までスヌーズ中です。その後、未読として受信トレイに戻ります。

later-searching-on-the-server = サーバー上の { $mailbox_label } を検索中…

later-try-again = 再試行

later-the-newest-of-matches-on-the = サーバー上の一致 { $total } 件のうち最新の { $newest } 件

later-no-matches-on-the-server = サーバー上に一致するものはありません

later-matches-on-the-server = サーバー上の一致 { $shown } 件

later-show-local-matches = ローカルの一致を表示

later-only-mail-on-this-computer-is = このデバイス上のメールのみを検索します。

later-search-gmail = Gmail を検索 · ↩

later-search-the-server = サーバーを検索 · ↩

later-show-all-mail = すべてのメールを表示

later-searches-on-the-server-look-in-an-accounts-folders = サーバーに保存された検索は、1 つのアカウントのフォルダー内を探します。先にそのフォルダーのいずれか、またはアカウントの「すべてのメール」を開いてください。

later-running-a-search-kept-on-the-server = サーバー上の { $mailbox_label } で「{ $name }」を実行中…

later-a-search-kept-on-the-server-found-nothing = サーバー上の「{ $name }」はここで何も見つけませんでした

later-the-newest-a-search-kept-on-the-server-found = サーバー上の「{ $name }」が見つけた { $total } 件のメッセージのうち最新の { $newest } 件

later-what-a-search-kept-on-the-server-found = サーバー上の「{ $name }」が見つけた { $shown } 件のメッセージ

later-dont-send = 送信しない

later-send-receipt = 開封確認を送信

later-asks-to-be-told-when-youve = { $sender } さんが、このメッセージを読んだら知らせるよう求めています。

later-asks-that-be-told-when-youve = { $sender } さんが、このメッセージを読んだら { $receipt_to } に知らせるよう求めています。

later-read-receipt-sent = 開封確認を送信しました

later-the-read-receipt-wasnt-sent = 開封確認を送信できませんでした: { $e }

later-the-originals-attachments-couldnt-be-added = 元のメッセージの添付ファイルを追加できませんでした: { $e }
