# Picacho in Traditional Chinese: a community translation of locales/en/calendar-views.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

calendar-views-last = 最後
calendar-views-mon = 週一
calendar-views-tue = 週二
calendar-views-wed = 週三
calendar-views-thu = 週四
calendar-views-fri = 週五
calendar-views-sat = 週六
calendar-views-sun = 週日
calendar-views-day = 日
calendar-views-weekday = 平日
calendar-views-weekend-day = 週末
calendar-views-15-or-1-for-last-day = 15（或 -1 代表最後一天）
calendar-views-say-how-many-times-it-repeats = 請指定重複的次數
calendar-views-type-the-last-date-as-2027 = 請以 2027-06-30 的格式輸入最後日期
calendar-views-type-day-numbers-from-1-to = 請輸入 1 到 31 的日期數字（或 -1 代表最後一天）
calendar-views-custom-repeat = 自訂重複…
calendar-views-daily = 每天
calendar-views-weekly = 每週
calendar-views-monthly = 每月
calendar-views-yearly = 每年
calendar-views-on-day-of-month = 每月的某一天
calendar-views-on-the-nth-weekday = 每月的第 N 個星期幾
calendar-views-never = 永不
calendar-views-after-a-number-of-times = 重複指定次數後
calendar-views-on-a-date = 於指定日期
calendar-views-repeats = 重複
calendar-views-every = 每隔
calendar-views-on = 於
calendar-views-in = 於
calendar-views-day-s = 天
calendar-views-ends = 結束
calendar-views-use-this-repeat = 使用此重複規則
calendar-views-cancel = 取消
calendar-views-agenda = 議程
calendar-views-week = 週
calendar-views-month = 月
calendar-views-multi-week = 4 週
calendar-views-year = 年
calendar-views-by-calendar = 按行事曆
calendar-views-today = 今天
calendar-views-more = 還有 { $more } 個
calendar-views-all-day = 全天
calendar-views-calendar = 行事曆
calendar-views-contacts = 聯絡人
calendar-views-tasks = 工作
calendar-views-back-to-mail = @返回郵件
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
calendar-views-first = 第 1 個
calendar-views-second = 第 2 個
calendar-views-third = 第 3 個
calendar-views-fourth = 第 4 個
calendar-views-day-with-events = { $count ->
        [one] { $day }，1 個活動
       *[other] { $day }，{ $count } 個活動
    }
calendar-views-previous = 上一個
calendar-views-next = 下一個
calendar-views-tomorrow = 明天
calendar-views-calendar-settings = 行事曆設定
calendar-views-done = 完成
calendar-views-connect-a-calendar = 連接行事曆
calendar-views-calendars-shown = 顯示的行事曆
calendar-views-print = 列印
calendar-views-event-moved = 活動已移動
calendar-views-event-moved-and-told = { $n ->
        [one] 活動已移動，並已通知 1 位來賓
       *[other] 活動已移動，並已通知 { $n } 位來賓
    }

calendar-views-focus-on = 專注：{ $title }
calendar-views-focus-from-email = 為來自 { $from } 的郵件（{ $when }）預留的專注時間。
calendar-views-focus-for-task = 為任務「{ $task }」預留的專注時間。
calendar-views-focus-too-far = 只能在從現在起五年內預留專注時間。
calendar-views-focus-added = 已預留 { $count } 段專注時間，從 { $when } 開始
calendar-views-focus-gone = 該郵件或任務已不存在。
calendar-views-no-free-time = 未來兩週的工作時間內沒有空閒時間。
calendar-views-no-calendar-for-focus = 請連接一個可以新增活動的日曆來預留時間。
calendar-views-task-gone = 該任務已完成或不存在。
calendar-views-open-task = 開啟任務
calendar-views-block-time = 為此預留時間
calendar-views-block-time-for = 為「{ $title }」預留時間
calendar-views-blocked = 已預留：{ $when }
calendar-views-plan = 計畫
calendar-views-plan-tip = 需要預留時間的郵件和任務
calendar-views-to-schedule = 待安排
calendar-views-plan-mail = 已標記和未讀
calendar-views-plan-hint = 將郵件或任務拖到日曆上即可預留專注時間。
calendar-views-plan-hint-touch = 輕點郵件或任務旁邊的日曆圖示即可預留專注時間。
calendar-views-plan-empty = 沒有待安排的內容：標記一封郵件或新增一個任務。
calendar-views-refresh-planner = 重新整理
calendar-views-hide-planner = 隱藏計畫面板
calendar-views-time-zones = 時區
calendar-views-second-zone = 第二時區
calendar-views-second-zone-hint = 城市或時區，如 Tokyo 或 Europe/Berlin
calendar-views-second-zone-unknown = 無法識別該時區。請輸入城市（如 Tokyo）或時區（如 Asia/Tokyo）。
calendar-views-second-zone-shown = 正在你的時間旁顯示 { $zone }。
calendar-views-show-zone = 顯示
calendar-views-remove-zone = 移除
calendar-views-zone-changes = 時差將在 { $day } 改變；旁邊顯示的是 { $shown } 的時間。

calendar-views-travel = 路程 { $minutes } 分鐘

calendar-views-calendar-system = 曆法

calendar-views-calendar-name = { $calendar ->
    [gregorian] 公曆
    [chinese] 農曆
    [dangi] 韓國曆
    [hebrew] 希伯來曆
    [islamic-civil] 伊斯蘭曆
    [islamic-umalqura] 伊斯蘭曆（烏姆庫拉）
    [persian] 波斯曆
    [ethiopic] 衣索比亞曆
    [coptic] 科普特曆
    [indian] 印度曆
    [julian] 儒略曆
   *[other] { $calendar }
}

calendar-views-month-numbers-hint = 5，閏月用 5L

calendar-views-type-month-numbers = 請輸入月份編號，例如 5 或 5L

calendar-views-when-the-date-doesnt-exist = 當日期不存在時

calendar-views-skip-it = 略過

calendar-views-day-before = 前一天

calendar-views-day-after = 後一天
