# Picacho in Traditional Chinese: a community translation of locales/en/datetime.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

datetime-type-a-time-tmrw-at-6 = 輸入時間：tmrw at 6、next fri 9am、in 2 hrs…
datetime-the-first-time-of-a-repeating = { $when } · 重複時間的第一次（{ $repeat }）
datetime-not-a-time-picacho-can-read = Picacho 無法讀取這個時間。請試試「tomorrow at 6」。
datetime-choose-a-time-in-the-future = 請選擇未來的時間。
datetime-that-time-doesnt-exist-here-the = 此地沒有這個時間（時鐘會調整）。請另選一個。
datetime-mo = 一
datetime-tu = 二
datetime-we = 三
datetime-th = 四
datetime-fr = 五
datetime-sa = 六
datetime-su = 日
datetime-cancel = 取消
datetime-repeat = { $unit ->
        [minute] { $interval ->
            [1] 每分鐘
           *[other] 每 { $interval } 分鐘
        }
        [hour] { $interval ->
            [1] 每小時
           *[other] 每 { $interval } 小時
        }
        [day] { $interval ->
            [1] 每天
           *[other] 每 { $interval } 天
        }
        [week] { $interval ->
            [1] 每週
           *[other] 每 { $interval } 週
        }
        [month] { $interval ->
            [1] 每個月
           *[other] 每 { $interval } 個月
        }
       *[year] { $interval ->
            [1] 每年
           *[other] 每 { $interval } 年
        }
    }
datetime-repeat-on-days = { $repeat }，於 { $days }
