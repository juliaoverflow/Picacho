# Picacho in Simplified Chinese: a community translation of locales/en/notify.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

notify-new-messages = { $count ->
        [1] 新邮件
       *[other] { $count } 封新邮件
    }
notify-a-snoozed-message-is-back-in = 一封延后的邮件已回到收件箱
notify-snoozed-messages-are-back-in-the = { $count } 封延后的邮件已回到收件箱
notify-back-from-snooze = 延后结束
notify-scheduled-message-sent = 调度邮件已发送
notify-no-reply-yet = 尚未收到回复
notify-a-message-without-a-reply = 你正在等待的一封邮件尚未收到回复
notify-messages-without-a-reply = 你正在等待的 { $count } 封邮件尚未收到回复
notify-to = { $subject } — 收件人：{ $to }
notify-a-scheduled-message-wasnt-sent = 有一封调度邮件未发送
notify-its-in-drafts = 它在草稿中。
notify-its-in-drafts-2 = { $subject }：{ $error } 它在草稿中。
notify-no-subject = （无主旨）
notify-upcoming-event = 即将到来的活动
notify-calendar = 日历
notify-open = 打开
notify-actions = 操作
notify-mark-as-read = 标示为已读
notify-archive = 归档
notify-delete = 删除
notify-reply = 回复
notify-join-meeting = 加入会议
notify-mark-all-as-read = 全部标示为已读
notify-archive-all = 全部归档
notify-delete-all = 全部删除
notify-the-account-is-gone = 账号已不存在
notify-digest-title = 你的摘要 · { $day }
notify-digest-ready = 你的 { $count } 个对话或邮件的摘要已准备好。
notify-digest-ready-needs = 你的 { $count } 个对话和邮件的摘要已准备好；有 { $needs } 个需要你处理。
notify-outbox-message-sent = 发件箱中的邮件已发送
notify-an-outbox-message-wasnt-sent = 发件箱中有一封邮件无法发送
notify-its-in-the-outbox = 它正在发件箱中等待。
notify-its-in-the-outbox-2 = { $subject }：{ $error } 它正在发件箱中等待。

notify-picacho-is-locked-with-a-security-key = Picacho 已用安全密钥锁定

notify-open-picacho-and-unlock-it = 在你打开 Picacho 并用安全密钥解锁之前，不会检查邮件。

notify-keep-in-touch = 保持联系
notify-keep-in-touch-one = 该给 { $name } 写信了
notify-keep-in-touch-many = 有 { $count } 位需要重新联系
notify-keep-in-touch-someone = 该给保持联系的人写信了
notify-contacts = 通讯录

notify-dismiss = 忽略

notify-snooze-minutes = 推迟 10 分钟
