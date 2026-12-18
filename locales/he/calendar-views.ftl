# Picacho בעברית: תרגום של locales/en/calendar-views.ftl

calendar-views-last = אחרון
calendar-views-mon = שני
calendar-views-tue = שלישי
calendar-views-wed = רביעי
calendar-views-thu = חמישי
calendar-views-fri = שישי
calendar-views-sat = שבת
calendar-views-sun = ראשון
calendar-views-day = יום
calendar-views-weekday = יום חול
calendar-views-weekend-day = יום סוף שבוע
calendar-views-15-or-1-for-last-day = 15 (או ‎-1 ליום האחרון)
calendar-views-say-how-many-times-it-repeats = ציינו כמה פעמים זה חוזר
calendar-views-type-the-last-date-as-2027 = הקלידו את התאריך האחרון בצורה 2027-06-30
calendar-views-type-day-numbers-from-1-to = הקלידו מספרי ימים מ-1 עד 31 (או ‎-1 ליום האחרון)
calendar-views-custom-repeat = חזרה מותאמת אישית…
calendar-views-daily = יומי
calendar-views-weekly = שבועי
calendar-views-monthly = חודשי
calendar-views-yearly = שנתי
calendar-views-on-day-of-month = ביום בחודש
calendar-views-on-the-nth-weekday = ביום ה-N בשבוע
calendar-views-never = אף פעם
calendar-views-after-a-number-of-times = אחרי מספר פעמים
calendar-views-on-a-date = בתאריך
calendar-views-repeats = חוזר
calendar-views-every = כל
calendar-views-on = ב
calendar-views-in = ב
calendar-views-day-s = ימים
calendar-views-ends = מסתיים
calendar-views-use-this-repeat = שימוש בחזרה הזו
calendar-views-cancel = ביטול
calendar-views-agenda = סדר יום
calendar-views-week = שבוע
calendar-views-month = חודש
calendar-views-multi-week = 4 שבועות
calendar-views-year = שנה
calendar-views-by-calendar = לפי לוח שנה
calendar-views-today = היום
calendar-views-more = עוד { $more }
calendar-views-all-day = כל היום
calendar-views-calendar = יומן
calendar-views-contacts = אנשי קשר
calendar-views-tasks = משימות
calendar-views-back-to-mail = @חזרה לדואר

calendar-views-jan = ינו׳
calendar-views-feb = פבר׳
calendar-views-mar = מרץ
calendar-views-apr = אפר׳
calendar-views-may = מאי
calendar-views-jun = יוני
calendar-views-jul = יולי
calendar-views-aug = אוג׳
calendar-views-sep = ספט׳
calendar-views-oct = אוק׳
calendar-views-nov = נוב׳
calendar-views-dec = דצמ׳
calendar-views-first = הראשון
calendar-views-second = השני
calendar-views-third = השלישי
calendar-views-fourth = הרביעי
calendar-views-day-with-events =
    { $count ->
        [one] { $day }, אירוע אחד
        [two] { $day }, שני אירועים
       *[other] { $day }, { $count } אירועים
    }

## סרגל הכלים וסדר היום של היומן.
calendar-views-previous = הקודם
calendar-views-next = הבא
calendar-views-tomorrow = מחר
calendar-views-calendar-settings = הגדרות יומן
calendar-views-done = סיום
calendar-views-connect-a-calendar = חיבור יומן
calendar-views-calendars-shown = יומנים מוצגים
calendar-views-print = הדפסה
## אירועים שנגררו לזמן או ליום אחר.
calendar-views-event-moved = האירוע הועבר
calendar-views-event-moved-and-told =
    { $n ->
        [one] האירוע הועבר, ואורח אחד קיבל הודעה
       *[other] האירוע הועבר, ו-{ $n } אורחים קיבלו הודעה
    }

calendar-views-focus-on = מיקוד: { $title }
calendar-views-focus-from-email = זמן מיקוד להודעה מאת { $from }, { $when }.
calendar-views-focus-for-task = זמן מיקוד למשימה “{ $task }”.
calendar-views-focus-too-far = אפשר לשריין זמן מיקוד רק בחמש השנים הקרובות.
calendar-views-focus-added = { $count ->
        [one] זמן מיקוד שוריין, { $when }
       *[other] שוריינו { $count } פרקי זמן מיקוד, החל מ-{ $when }
    }
calendar-views-focus-gone = ההודעה או המשימה הזו כבר לא כאן.
calendar-views-no-free-time = אין זמן פנוי בשעות העבודה שלך בשבועיים הקרובים.
calendar-views-no-calendar-for-focus = כדי לשריין זמן, חברו לוח שנה שאפשר להוסיף אליו אירועים.
calendar-views-task-gone = המשימה הזו הושלמה או שכבר אינה קיימת.
calendar-views-open-task = פתיחת המשימה
calendar-views-block-time = שריון זמן לזה
calendar-views-block-time-for = שריון זמן עבור { $title }
calendar-views-blocked = שוריין: { $when }
calendar-views-plan = תכנון
calendar-views-plan-tip = הודעות ומשימות לשריון זמן
calendar-views-to-schedule = לתזמון
calendar-views-plan-mail = מסומנות ולא נקראו
calendar-views-plan-hint = גררו הודעה או משימה ללוח השנה כדי לשריין לה זמן מיקוד.
calendar-views-plan-hint-touch = הקישו על לוח השנה שליד הודעה או משימה כדי לשריין לה זמן מיקוד.
calendar-views-plan-empty = אין מה לתזמן: סמנו הודעה או הוסיפו משימה.
calendar-views-refresh-planner = רענון
calendar-views-hide-planner = הסתרת המתכנן
calendar-views-time-zones = אזורי זמן
calendar-views-second-zone = אזור זמן שני
calendar-views-second-zone-hint = עיר או אזור, כמו Tokyo או Europe/Berlin
calendar-views-second-zone-unknown = אזור הזמן הזה לא מוכר. הקלידו עיר כמו Tokyo או אזור כמו Asia/Tokyo.
calendar-views-second-zone-shown = השעות של { $zone } מוצגות לצד השעות שלך.
calendar-views-show-zone = הצגה
calendar-views-remove-zone = הסרה
calendar-views-zone-changes = הפרש השעות משתנה ב-{ $day }; השעות שלצד מוצגות לפי { $shown }.

calendar-views-travel = { $minutes } דק׳ נסיעה

calendar-views-calendar-system = יומן

calendar-views-calendar-name = { $calendar ->
    [gregorian] גרגוריאני
    [chinese] סיני
    [dangi] קוריאני
    [hebrew] עברי
    [islamic-civil] אסלאמי
    [islamic-umalqura] אסלאמי (אום אל-קורא)
    [persian] פרסי
    [ethiopic] אתיופי
    [coptic] קופטי
    [indian] הודי
    [julian] יוליאני
   *[other] { $calendar }
}

calendar-views-month-numbers-hint = 5, או 5L לחודש מעובר

calendar-views-type-month-numbers = הקלידו מספרי חודשים, כמו 5 או 5L

calendar-views-when-the-date-doesnt-exist = כשהתאריך לא קיים

calendar-views-skip-it = לדלג

calendar-views-day-before = היום שלפני

calendar-views-day-after = היום שאחרי
