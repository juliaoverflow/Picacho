# Picacho の日本語訳（locales/en から翻訳。各メッセージのコメントは
# そちらを参照してください）。

outgoing-wrote = { $date }、{ $name } さんは書きました:

outgoing-forwarded-message = ---------- 転送メッセージ ----------

outgoing-forward-header =
    差出人: { $name } <{ $address }>
    日付: { $date }
    件名: { $subject }
    宛先: { $to }

outgoing-forward-cc = Cc: { $cc }

outgoing-rule-attached = 元のメッセージを添付しています。

outgoing-invitation = 招待: { $event }

outgoing-cancelled = キャンセル: { $event }

outgoing-was-cancelled = { $event } はキャンセルされました。

outgoing-invites-you = { $name } さんから { $event } への招待です。

outgoing-the-event-as-it-is-now = 現在の予定の内容です。

outgoing-proposes = { $name } さんが { $event } の別の日時を提案しています:

outgoing-read = 開封済み: { $subject }

outgoing-your-message-was-displayed = メッセージ「{ $subject }」が表示されました。

outgoing-your-message-to-was-displayed-on = { $address } 宛てのメッセージは { $date } に表示されました。

outgoing-receipt-subject = 件名: { $subject }

outgoing-this-only-says-the-message-was = これはメッセージが表示されたことを示すだけで、読まれたことや理解されたことを保証するものではありません。

outgoing-cloud-shared-as-links = リンクとして共有されたファイル:

outgoing-redirect-attached = リダイレクトされたメッセージを添付しています。

outgoing-available-times = 以下の時間でしたら都合がつきます（{ $zone }）：

outgoing-task-answer = { $status ->
        [accepted] { $who } がタスク「{ $task }」を承諾しました。
        [declined] { $who } がタスク「{ $task }」を辞退しました。
        [tentative] { $who } がタスク「{ $task }」を引き受ける可能性があります。
        [failed] { $who } はタスク「{ $task }」を完了できませんでした。
       *[other] { $who } がタスク「{ $task }」に返信しました。
    }

outgoing-task-untitled = 無題のタスク

outgoing-free-busy-subject = { $who } の空き時間と予定あり時間

outgoing-free-busy-answer = ご依頼のとおり、{ $who } の予定ありの時間です。

outgoing-poll-votes = 投票: { $poll }

outgoing-voted-in-poll = { $name } が投票「{ $poll }」に投票しました。

outgoing-poll-decided = 投票「{ $poll }」の日程が決まりました: { $when }。
