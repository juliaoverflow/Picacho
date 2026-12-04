# Picacho בעברית: תרגום של locales/en/datetime.ftl

datetime-type-a-time-tmrw-at-6 = הקלידו זמן: tmrw at 6, next fri 9am, in 2 hrs…
datetime-the-first-time-of-a-repeating = { $when } · הפעם הראשונה בזמן חוזר ({ $repeat })
datetime-not-a-time-picacho-can-read = זה לא זמן ש-Picacho מסוגל לקרוא. נסו “tomorrow at 6”.
datetime-choose-a-time-in-the-future = בחרו זמן בעתיד.
datetime-that-time-doesnt-exist-here-the = הזמן הזה לא קיים כאן (השעון משתנה). בחרו זמן אחר.
datetime-mo = ב׳
datetime-tu = ג׳
datetime-we = ד׳
datetime-th = ה׳
datetime-fr = ו׳
datetime-sa = ש׳
datetime-su = א׳
datetime-cancel = ביטול

datetime-repeat =
    { $unit ->
        [minute] { $interval ->
            [1] כל דקה
           *[other] כל { $interval } דקות
        }
        [hour] { $interval ->
            [1] כל שעה
           *[other] כל { $interval } שעות
        }
        [day] { $interval ->
            [1] כל יום
           *[other] כל { $interval } ימים
        }
        [week] { $interval ->
            [1] כל שבוע
           *[other] כל { $interval } שבועות
        }
        [month] { $interval ->
            [1] כל חודש
           *[other] כל { $interval } חודשים
        }
       *[year] { $interval ->
            [1] כל שנה
           *[other] כל { $interval } שנים
        }
    }

datetime-repeat-on-days = { $repeat }, בימים { $days }
