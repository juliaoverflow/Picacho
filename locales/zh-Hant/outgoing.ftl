# Picacho in Traditional Chinese: a community translation of locales/en/outgoing.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

outgoing-wrote = { $name } 於 { $date } 寫道：

outgoing-forwarded-message = ---------- 轉寄的郵件 ----------

outgoing-forward-header =
    寄件者：{ $name } <{ $address }>
    日期：{ $date }
    主旨：{ $subject }
    收件者：{ $to }

outgoing-forward-cc = 副本：{ $cc }

outgoing-rule-attached = 原始郵件已作為附件附上。

outgoing-invitation = 邀請：{ $event }

outgoing-cancelled = 已取消：{ $event }

outgoing-was-cancelled = { $event } 已取消。

outgoing-invites-you = { $name } 邀請你參加 { $event }。

outgoing-the-event-as-it-is-now = 活動目前的內容。

outgoing-proposes = { $name } 為 { $event } 提議了另一個時間：

outgoing-read = 已讀：{ $subject }

outgoing-your-message-was-displayed = 你的郵件「{ $subject }」已被顯示。

outgoing-your-message-to-was-displayed-on = 你寄給 { $address } 的郵件已於 { $date } 被顯示。

outgoing-receipt-subject = 主旨：{ $subject }

outgoing-this-only-says-the-message-was = 這只表示郵件已被顯示，並不保證它已被閱讀或理解。

outgoing-cloud-shared-as-links = 以連結方式分享的檔案：

outgoing-redirect-attached = 重新導向的郵件已作為附件附上。

outgoing-available-times = 以下時間我都可以（{ $zone }）：

outgoing-task-answer = { $status ->
        [accepted] { $who } 已接受工作「{ $task }」。
        [declined] { $who } 已拒絕工作「{ $task }」。
        [tentative] { $who } 可能會接手工作「{ $task }」。
        [failed] { $who } 未能完成工作「{ $task }」。
       *[other] { $who } 已回覆工作「{ $task }」。
    }

outgoing-task-untitled = 未命名工作

outgoing-free-busy-subject = { $who } 的空閒和忙碌時間

outgoing-free-busy-answer = 依你的請求，{ $who } 忙碌的時間。

outgoing-poll-votes = 投票：{ $poll }

outgoing-voted-in-poll = { $name } 在投票「{ $poll }」中投了票。

outgoing-poll-decided = 投票「{ $poll }」已確定：{ $when }。
