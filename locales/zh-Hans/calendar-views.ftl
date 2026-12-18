# Picacho in Simplified Chinese: a community translation of locales/en/calendar-views.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

calendar-views-last = 最后
calendar-views-mon = 周一
calendar-views-tue = 周二
calendar-views-wed = 周三
calendar-views-thu = 周四
calendar-views-fri = 周五
calendar-views-sat = 周六
calendar-views-sun = 周日
calendar-views-day = 日
calendar-views-weekday = 平日
calendar-views-weekend-day = 周末
calendar-views-15-or-1-for-last-day = 15（或 -1 代表最后一天）
calendar-views-say-how-many-times-it-repeats = 请指定重复的次数
calendar-views-type-the-last-date-as-2027 = 请以 2027-06-30 的格式输入最后日期
calendar-views-type-day-numbers-from-1-to = 请输入 1 到 31 的日期数字（或 -1 代表最后一天）
calendar-views-custom-repeat = 自订重复…
calendar-views-daily = 每天
calendar-views-weekly = 每周
calendar-views-monthly = 每月
calendar-views-yearly = 每年
calendar-views-on-day-of-month = 每月的某一天
calendar-views-on-the-nth-weekday = 每月的第 N 个星期几
calendar-views-never = 永不
calendar-views-after-a-number-of-times = 重复指定次数后
calendar-views-on-a-date = 于指定日期
calendar-views-repeats = 重复
calendar-views-every = 每隔
calendar-views-on = 于
calendar-views-in = 于
calendar-views-day-s = 天
calendar-views-ends = 结束
calendar-views-use-this-repeat = 使用此重复规则
calendar-views-cancel = 取消
calendar-views-agenda = 议程
calendar-views-week = 周
calendar-views-month = 月
calendar-views-multi-week = 4 周
calendar-views-year = 年
calendar-views-by-calendar = 按日历
calendar-views-today = 今天
calendar-views-more = 还有 { $more } 个
calendar-views-all-day = 全天
calendar-views-calendar = 日历
calendar-views-contacts = 联系人
calendar-views-tasks = 工作
calendar-views-back-to-mail = @返回邮件
calendar-views-jan = 1 月
calendar-views-feb = 2 月
calendar-views-mar = 3 月
calendar-views-apr = 4 月
calendar-views-may = 5 月
calendar-views-jun = 6 月
calendar-views-jul = 7 月
calendar-views-aug = 8 月
calendar-views-sep = 9 月
calendar-views-oct = 10 月
calendar-views-nov = 11 月
calendar-views-dec = 12 月
calendar-views-first = 第 1 个
calendar-views-second = 第 2 个
calendar-views-third = 第 3 个
calendar-views-fourth = 第 4 个
calendar-views-day-with-events = { $count ->
        [one] { $day }，1 个活动
       *[other] { $day }，{ $count } 个活动
    }
calendar-views-previous = 上一个
calendar-views-next = 下一个
calendar-views-tomorrow = 明天
calendar-views-calendar-settings = 日历设置
calendar-views-done = 完成
calendar-views-connect-a-calendar = 连接日历
calendar-views-calendars-shown = 显示的日历
calendar-views-print = 打印
calendar-views-event-moved = 活动已移动
calendar-views-event-moved-and-told = { $n ->
        [one] 活动已移动，并已通知 1 位来宾
       *[other] 活动已移动，并已通知 { $n } 位来宾
    }

calendar-views-focus-on = 专注：{ $title }
calendar-views-focus-from-email = 为来自 { $from } 的邮件（{ $when }）预留的专注时间。
calendar-views-focus-for-task = 为任务“{ $task }”预留的专注时间。
calendar-views-focus-too-far = 只能在从现在起五年内预留专注时间。
calendar-views-focus-added = 已预留 { $count } 段专注时间，从 { $when } 开始
calendar-views-focus-gone = 该邮件或任务已不存在。
calendar-views-no-free-time = 未来两周的工作时间内没有空闲时间。
calendar-views-no-calendar-for-focus = 请连接一个可以添加日程的日历来预留时间。
calendar-views-task-gone = 该任务已完成或不存在。
calendar-views-open-task = 打开任务
calendar-views-block-time = 为此预留时间
calendar-views-block-time-for = 为“{ $title }”预留时间
calendar-views-blocked = 已预留：{ $when }
calendar-views-plan = 计划
calendar-views-plan-tip = 需要预留时间的邮件和任务
calendar-views-to-schedule = 待安排
calendar-views-plan-mail = 已标记和未读
calendar-views-plan-hint = 将邮件或任务拖到日历上即可预留专注时间。
calendar-views-plan-hint-touch = 轻点邮件或任务旁边的日历图标即可预留专注时间。
calendar-views-plan-empty = 没有待安排的内容：标记一封邮件或添加一个任务。
calendar-views-refresh-planner = 刷新
calendar-views-hide-planner = 隐藏计划面板
calendar-views-time-zones = 时区
calendar-views-second-zone = 第二时区
calendar-views-second-zone-hint = 城市或时区，如 Tokyo 或 Europe/Berlin
calendar-views-second-zone-unknown = 无法识别该时区。请输入城市（如 Tokyo）或时区（如 Asia/Tokyo）。
calendar-views-second-zone-shown = 正在你的时间旁显示 { $zone }。
calendar-views-show-zone = 显示
calendar-views-remove-zone = 移除
calendar-views-zone-changes = 时差将在 { $day } 改变；旁边显示的是 { $shown } 的时间。

calendar-views-travel = 路程 { $minutes } 分钟

calendar-views-calendar-system = 历法

calendar-views-calendar-name = { $calendar ->
    [gregorian] 公历
    [chinese] 农历
    [dangi] 韩国历
    [hebrew] 希伯来历
    [islamic-civil] 伊斯兰历
    [islamic-umalqura] 伊斯兰历（乌姆库拉）
    [persian] 波斯历
    [ethiopic] 埃塞俄比亚历
    [coptic] 科普特历
    [indian] 印度历
    [julian] 儒略历
   *[other] { $calendar }
}

calendar-views-month-numbers-hint = 5，闰月用 5L

calendar-views-type-month-numbers = 请输入月份编号，例如 5 或 5L

calendar-views-when-the-date-doesnt-exist = 当日期不存在时

calendar-views-skip-it = 跳过

calendar-views-day-before = 前一天

calendar-views-day-after = 后一天
