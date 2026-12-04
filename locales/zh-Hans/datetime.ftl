# Picacho in Simplified Chinese: a community translation of locales/en/datetime.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

datetime-type-a-time-tmrw-at-6 = 输入时间：tmrw at 6、next fri 9am、in 2 hrs…
datetime-the-first-time-of-a-repeating = { $when } · 重复时间的第一次（{ $repeat }）
datetime-not-a-time-picacho-can-read = Picacho 无法读取这个时间。请试试“tomorrow at 6”。
datetime-choose-a-time-in-the-future = 请选择未来的时间。
datetime-that-time-doesnt-exist-here-the = 此地没有这个时间（时钟会调整）。请另选一个。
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
            [1] 每分钟
           *[other] 每 { $interval } 分钟
        }
        [hour] { $interval ->
            [1] 每小时
           *[other] 每 { $interval } 小时
        }
        [day] { $interval ->
            [1] 每天
           *[other] 每 { $interval } 天
        }
        [week] { $interval ->
            [1] 每周
           *[other] 每 { $interval } 周
        }
        [month] { $interval ->
            [1] 每个月
           *[other] 每 { $interval } 个月
        }
       *[year] { $interval ->
            [1] 每年
           *[other] 每 { $interval } 年
        }
    }
datetime-repeat-on-days = { $repeat }，于 { $days }
