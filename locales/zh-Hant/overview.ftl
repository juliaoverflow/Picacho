# Picacho in Traditional Chinese: a community translation of locales/en/overview.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

overview-good-morning = 早安
overview-good-afternoon = 午安
overview-good-evening = 晚安
overview-brief-unread = { $count ->
    [one] 一封未讀郵件
   *[other] { $count } 封未讀郵件
}
overview-brief-needs = { $count ->
    [one] 一件需要你處理的事
   *[other] { $count } 件需要你處理的事
}
overview-brief-inbox = 收件匣中有 { $unread } 等待處理。
overview-brief-inbox-and-needs = 收件匣中有 { $unread } 等待處理，而且最新的摘要找到 { $needs }。
overview-brief-read-but-needs = 你已處理完所有郵件，不過最新的摘要找到 { $needs }。
overview-brief-all-read = { $inbox }中的郵件都已讀。
overview-brief-inbox-word = 收件匣
overview-brief-all-quiet = 你已處理完所有郵件，今天沒有需要你處理的事。
overview-brief-replies = { $count ->
    [one] 一封回覆
   *[other] { $count } 封回覆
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
overview-brief-next-event = 接下來是 { $event }。
overview-brief-event = { $when }{ $title }
overview-brief-packages = { $count ->
    [one] 一個包裹
   *[other] { $count } 個包裹
}
overview-brief-on-the-way = { $packages }正在運送途中。
overview-brief-on-the-way-due = { $count ->
    [one] { $packages }正在運送途中，預計 { $when }送達。
   *[other] { $packages }正在運送途中，第一個預計 { $when }送達。
}
overview-brief-snoozed-link = { $count ->
    [one] 一封延後的郵件
   *[other] { $count } 封延後的郵件
}
overview-brief-snoozed = { $count ->
    [one] { $snoozed } { $when }會回來。
   *[other] { $snoozed }本週會回來，第一封在 { $when }。
}
overview-brief-spent = { $count ->
    [one] 你本月花費了 { $amount }，共一張收據。
   *[other] 你本月花費了 { $amount }，共 { $count } 張收據。
}

overview-brief-trip-starts = { $trip }將於{ $when }開始。

overview-brief-trip-under-way = { $trip }已經開始。

overview-brief-trip-to = 你前往{ $place }的行程

overview-brief-next-trip = 你的下一個行程
overview-brief-when-at = { $time }
overview-brief-when-today = 今天
overview-brief-when-tomorrow = 明天
overview-brief-when-tomorrow-at = 明天 { $time }
overview-brief-when-on = { $date }
overview-brief-when-on-at = { $date } { $time }
overview-coming-up = 即將到來
overview-nothing-scheduled = 未來兩週你的行事曆上沒有行程。
overview-all-day = 全天
overview-tomorrow = 明天
overview-back-soon = 延後結束，郵件回來了
overview-open-calendar = 開啟行事曆
overview-waiting-for-replies = 等待回覆
overview-waiting-meta = { $count } 封郵件
overview-waiting-meta-overdue = { $count } 封郵件 · { $overdue } 封已逾期
overview-to-sent = 寄給 { $to } · { $sent }寄出
overview-overdue-tag = 已逾期
overview-remind = { $when }提醒
overview-more = 還有 { $count } 封
overview-open-waiting = 開啟「等待回覆」
overview-inbox-activity = 收件匣動態
overview-last-two-weeks = 最近 14 天
overview-this-week = 最近 7 天的郵件
overview-vs-last-week = 與上週相比 { $percent }%
overview-day-count = { $day }：{ $count } 封郵件
overview-top-senders = 誰寄得最多
overview-no-mail-lately = 最近兩週沒有新郵件。
