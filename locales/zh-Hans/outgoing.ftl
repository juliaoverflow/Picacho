# Picacho in Simplified Chinese: a community translation of locales/en/outgoing.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

outgoing-wrote = { $name } 于 { $date } 写道：

outgoing-forwarded-message = ---------- 转发的邮件 ----------

outgoing-forward-header =
    发件人：{ $name } <{ $address }>
    日期：{ $date }
    主题：{ $subject }
    收件人：{ $to }

outgoing-forward-cc = 抄送：{ $cc }

outgoing-rule-attached = 原始邮件已作为附件附上。

outgoing-invitation = 邀请：{ $event }

outgoing-cancelled = 已取消：{ $event }

outgoing-was-cancelled = { $event } 已取消。

outgoing-invites-you = { $name } 邀请你参加 { $event }。

outgoing-the-event-as-it-is-now = 活动的当前内容。

outgoing-proposes = { $name } 为 { $event } 提议了另一个时间：

outgoing-read = 已读：{ $subject }

outgoing-your-message-was-displayed = 你的邮件“{ $subject }”已被显示。

outgoing-your-message-to-was-displayed-on = 你发给 { $address } 的邮件已于 { $date } 被显示。

outgoing-receipt-subject = 主题：{ $subject }

outgoing-this-only-says-the-message-was = 这只表示邮件已被显示，并不保证它已被阅读或理解。

outgoing-cloud-shared-as-links = 以链接方式共享的文件：

outgoing-redirect-attached = 重定向的邮件已作为附件附上。

outgoing-available-times = 以下时间我都可以（{ $zone }）：

outgoing-task-answer = { $status ->
        [accepted] { $who } 已接受工作“{ $task }”。
        [declined] { $who } 已拒绝工作“{ $task }”。
        [tentative] { $who } 可能会接手工作“{ $task }”。
        [failed] { $who } 未能完成工作“{ $task }”。
       *[other] { $who } 已回复工作“{ $task }”。
    }

outgoing-task-untitled = 无标题工作

outgoing-free-busy-subject = { $who } 的空闲和忙碌时间

outgoing-free-busy-answer = 按你的请求，{ $who } 忙碌的时间。

outgoing-poll-votes = 投票：{ $poll }

outgoing-voted-in-poll = { $name } 在投票“{ $poll }”中投了票。

outgoing-poll-decided = 投票“{ $poll }”已确定：{ $when }。
