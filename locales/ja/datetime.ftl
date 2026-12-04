# Picacho の日本語訳（locales/en から翻訳。各メッセージのコメントは
# そちらを参照してください）。

datetime-type-a-time-tmrw-at-6 = 日時を入力: 明日 6 時、来週金曜の午前 9 時、2 時間後…

datetime-the-first-time-of-a-repeating = { $when } · 繰り返し（{ $repeat }）の初回

datetime-not-a-time-picacho-can-read = Picacho が読み取れる日時ではありません。「明日の 6 時」のように入力してみてください。

datetime-choose-a-time-in-the-future = 未来の日時を選んでください。

datetime-that-time-doesnt-exist-here-the = その時刻はこの地域には存在しません（時刻が切り替わるため）。別の時刻を選んでください。

datetime-mo = 月

datetime-tu = 火

datetime-we = 水

datetime-th = 木

datetime-fr = 金

datetime-sa = 土

datetime-su = 日

datetime-cancel = キャンセル

datetime-repeat = { $unit ->
        [minute] { $interval ->
            [1] 1 分ごと
           *[other] { $interval } 分ごと
        }
        [hour] { $interval ->
            [1] 1 時間ごと
           *[other] { $interval } 時間ごと
        }
        [day] { $interval ->
            [1] 毎日
           *[other] { $interval } 日ごと
        }
        [week] { $interval ->
            [1] 毎週
           *[other] { $interval } 週間ごと
        }
        [month] { $interval ->
            [1] 毎月
           *[other] { $interval } か月ごと
        }
       *[year] { $interval ->
            [1] 毎年
           *[other] { $interval } 年ごと
        }
    }

datetime-repeat-on-days = { $repeat }（{ $days }）
