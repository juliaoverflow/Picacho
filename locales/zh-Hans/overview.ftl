# Picacho in Simplified Chinese: a community translation of locales/en/overview.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

overview-good-morning = 早安
overview-good-afternoon = 午安
overview-good-evening = 晚安
overview-brief-unread = { $count ->
    [one] 一封未读邮件
   *[other] { $count } 封未读邮件
}
overview-brief-needs = { $count ->
    [one] 一件需要你处理的事
   *[other] { $count } 件需要你处理的事
}
overview-brief-inbox = 收件箱中有 { $unread } 等待处理。
overview-brief-inbox-and-needs = 收件箱中有 { $unread } 等待处理，而且最新的摘要找到 { $needs }。
overview-brief-read-but-needs = 你已处理完所有邮件，不过最新的摘要找到 { $needs }。
overview-brief-all-read = { $inbox }中的邮件都已读。
overview-brief-inbox-word = 收件箱
overview-brief-all-quiet = 你已处理完所有邮件，今天没有需要你处理的事。
overview-brief-replies = { $count ->
    [one] 一封回复
   *[other] { $count } 封回复
}
overview-brief-overdue = { $count ->
    [one] { $all ->
        [one] 已逾期
       *[other] 有一封已逾期
    }
   *[other] 有 { $count } 封已逾期
}
overview-brief-waiting = 你正在等待 { $replies }。
overview-brief-waiting-overdue = 你正在等待 { $replies }，其中{ $overdue }。
overview-brief-next-event = 接下来是 { $event }。
overview-brief-event = { $when }{ $title }
overview-brief-packages = { $count ->
    [one] 一个包裹
   *[other] { $count } 个包裹
}
overview-brief-on-the-way = { $packages }正在运送途中。
overview-brief-on-the-way-due = { $count ->
    [one] { $packages }正在运送途中，预计 { $when }送达。
   *[other] { $packages }正在运送途中，第一个预计 { $when }送达。
}
overview-brief-snoozed-link = { $count ->
    [one] 一封延后的邮件
   *[other] { $count } 封延后的邮件
}
overview-brief-snoozed = { $count ->
    [one] { $snoozed } { $when }会回来。
   *[other] { $snoozed }本周会回来，第一封在 { $when }。
}
overview-brief-spent = { $count ->
    [one] 你本月花费了 { $amount }，共一张收据。
   *[other] 你本月花费了 { $amount }，共 { $count } 张收据。
}

overview-brief-trip-starts = { $trip }将于{ $when }开始。

overview-brief-trip-under-way = { $trip }已经开始。

overview-brief-trip-to = 你前往{ $place }的行程

overview-brief-next-trip = 你的下一个行程
overview-brief-when-at = { $time }
overview-brief-when-today = 今天
overview-brief-when-tomorrow = 明天
overview-brief-when-tomorrow-at = 明天 { $time }
overview-brief-when-on = { $date }
overview-brief-when-on-at = { $date } { $time }
overview-coming-up = 即将到来
overview-nothing-scheduled = 未来两周你的日历上没有进程。
overview-all-day = 全天
overview-tomorrow = 明天
overview-back-soon = 延后结束，邮件回来了
overview-open-calendar = 打开日历
overview-waiting-for-replies = 等待回复
overview-waiting-meta = { $count } 封邮件
overview-waiting-meta-overdue = { $count } 封邮件 · { $overdue } 封已逾期
overview-to-sent = 发送给 { $to } · { $sent }发送
overview-overdue-tag = 已逾期
overview-remind = { $when }提醒
overview-more = 还有 { $count } 封
overview-open-waiting = 打开“等待回复”
overview-inbox-activity = 收件箱动态
overview-last-two-weeks = 最近 14 天
overview-this-week = 最近 7 天的邮件
overview-vs-last-week = 与上周相比 { $percent }%
overview-day-count = { $day }：{ $count } 封邮件
overview-top-senders = 谁寄得最多
overview-no-mail-lately = 最近两周没有新邮件。
