# Picacho の日本語訳（locales/en から翻訳。各メッセージのコメントは
# そちらを参照してください）。

## サマリーの概要（src/display/overview.rs）

overview-good-morning = おはようございます
overview-good-afternoon = こんにちは
overview-good-evening = こんばんは

overview-brief-unread = { $count } 件の未読メッセージ
overview-brief-needs = 対応が必要な { $count } 件
overview-brief-inbox = 受信トレイで{ $unread }が待っています。
overview-brief-inbox-and-needs = 受信トレイで{ $unread }が待っています。最新のダイジェストでは{ $needs }が見つかりました。
overview-brief-read-but-needs = すべて確認済みですが、最新のダイジェストでは{ $needs }が見つかりました。
overview-brief-all-read = { $inbox }のメールはすべて既読です。
overview-brief-inbox-word = 受信トレイ
overview-brief-all-quiet = すべて確認済みです。今日対応を待っているものはありません。

overview-brief-replies = { $count } 件の返信
overview-brief-overdue = { $count } 件は期限切れです
overview-brief-waiting = { $replies }を待っています。
overview-brief-waiting-overdue = { $replies }を待っています。{ $overdue }。

overview-brief-next-event = 次の予定は{ $event }です。
overview-brief-event = { $title }（{ $when }）

overview-brief-packages = { $count } 個の荷物
overview-brief-on-the-way = { $packages }が配送中です。
overview-brief-on-the-way-due = { $packages }が配送中です。最も早い到着予定は{ $when }です。

overview-brief-snoozed-link = スヌーズした { $count } 件のメッセージ
overview-brief-snoozed = { $snoozed }が戻ってきます。最初は{ $when }です。

overview-brief-spent = 今月は { $count } 件の領収書で { $amount } を使いました。

overview-brief-trip-starts = { $trip }は{ $when }に始まります。

overview-brief-trip-under-way = { $trip }が始まっています。

overview-brief-trip-to = { $place } への旅行

overview-brief-next-trip = 次の旅行

overview-brief-when-at = { $time }
overview-brief-when-today = 今日
overview-brief-when-tomorrow = 明日
overview-brief-when-tomorrow-at = 明日 { $time }
overview-brief-when-on = { $date }
overview-brief-when-on-at = { $date } { $time }

overview-coming-up = 今後の予定
overview-nothing-scheduled = 今後 2 週間、カレンダーに予定はありません。
overview-all-day = 終日
overview-tomorrow = 明日
overview-back-soon = スヌーズから戻る
overview-open-calendar = カレンダーを開く

overview-waiting-for-replies = 返信待ち
overview-waiting-meta = { $count } 件のメッセージ
overview-waiting-meta-overdue = { $count } 件のメッセージ · { $overdue } 件が期限切れ
overview-to-sent = 宛先: { $to } · 送信: { $sent }
overview-overdue-tag = 期限切れ
overview-remind = 通知: { $when }
overview-more = 他 { $count } 件
overview-open-waiting = 返信待ちを開く

overview-inbox-activity = 受信トレイのアクティビティ
overview-last-two-weeks = 過去 14 日間
overview-this-week = 過去 7 日間のメッセージ
overview-vs-last-week = 先週比 { $percent }%
overview-day-count = { $day }: { $count } 件のメッセージ
overview-top-senders = 最も多く送ってきた人
overview-no-mail-lately = 過去 2 週間、新着メールはありません。
