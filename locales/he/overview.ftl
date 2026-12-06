# Picacho בעברית: תרגום של locales/en/overview.ftl

overview-good-morning = בוקר טוב
overview-good-afternoon = צהריים טובים
overview-good-evening = ערב טוב

overview-brief-unread =
    { $count ->
        [one] הודעה אחת שלא נקראה
        [two] שתי הודעות שלא נקראו
       *[other] { $count } הודעות שלא נקראו
    }

overview-brief-needs =
    { $count ->
        [one] דבר אחד שדורש אתכם
        [two] שני דברים שדורשים אתכם
       *[other] { $count } דברים שדורשים אתכם
    }
overview-brief-inbox =
    { $count ->
        [one] { $unread } ממתינה בדואר הנכנס שלכם.
       *[other] { $unread } ממתינות בדואר הנכנס שלכם.
    }
overview-brief-inbox-and-needs =
    { $count ->
        [one] { $unread } ממתינה בדואר הנכנס שלכם, והתקציר האחרון מצא { $needs }.
       *[other] { $unread } ממתינות בדואר הנכנס שלכם, והתקציר האחרון מצא { $needs }.
    }
overview-brief-read-but-needs = אין חדש אצלכם, אם כי התקציר האחרון מצא { $needs }.

overview-brief-all-read = { $inbox } שלכם נקי: הכול נקרא.
overview-brief-inbox-word = הדואר הנכנס
overview-brief-all-quiet = אין חדש אצלכם. דבר אינו ממתין לכם היום.

overview-brief-replies =
    { $count ->
        [one] אחת
        [two] שתיים
       *[other] { $count }
    }

overview-brief-overdue =
    { $count ->
        [one] { $all ->
            [one] והיא באיחור
           *[other] ואחת מהן באיחור
        }
       *[other] ו-{ $count } מהן באיחור
    }
overview-brief-waiting = תשובות שאתם ממתינים להן: { $replies }.
overview-brief-waiting-overdue = תשובות שאתם ממתינים להן: { $replies }, { $overdue }.

overview-brief-next-event = הבא בתור הוא { $event }.
overview-brief-event = { $title } { $when }

overview-brief-packages =
    { $count ->
        [one] חבילה
        [two] שתי חבילות
       *[other] { $count } חבילות
    }
overview-brief-on-the-way =
    { $count ->
        [one] { $packages } בדרך אליכם.
       *[other] { $packages } בדרך אליכם.
    }

overview-brief-on-the-way-due =
    { $count ->
        [one] { $packages } בדרך אליכם, צפויה { $when }.
       *[other] { $packages } בדרך אליכם, הראשונה צפויה { $when }.
    }

overview-brief-snoozed-link =
    { $count ->
        [one] הודעה אחת בנודניק
        [two] שתי הודעות בנודניק
       *[other] { $count } הודעות בנודניק
    }
overview-brief-snoozed =
    { $count ->
        [one] { $snoozed } חוזרת { $when }.
       *[other] { $snoozed } חוזרות השבוע, הראשונה { $when }.
    }

overview-brief-spent =
    { $count ->
        [one] הוצאתם { $amount } החודש, על קבלה אחת.
       *[other] הוצאתם { $amount } החודש, ב-{ $count } קבלות.
    }

overview-brief-trip-starts = { $trip } מתחילה { $when }.

overview-brief-trip-under-way = { $trip } כבר התחילה.

overview-brief-trip-to = הנסיעה שלכם ל{ $place }

overview-brief-next-trip = הנסיעה הבאה שלכם

overview-brief-when-at = בשעה { $time }
overview-brief-when-today = היום
overview-brief-when-tomorrow = מחר
overview-brief-when-tomorrow-at = מחר בשעה { $time }
overview-brief-when-on = ב-{ $date }
overview-brief-when-on-at = ב-{ $date } בשעה { $time }

overview-coming-up = בקרוב
overview-nothing-scheduled = אין דבר ביומן שלכם בשבועיים הקרובים.
overview-all-day = כל היום
overview-tomorrow = מחר
overview-back-soon = חזרה מנודניק
overview-open-calendar = פתיחת היומן

overview-waiting-for-replies = ממתינים לתשובות
overview-waiting-meta =
    { $count ->
        [one] הודעה אחת
       *[other] { $count } הודעות
    }
overview-waiting-meta-overdue =
    { $count ->
        [one] הודעה אחת
       *[other] { $count } הודעות
    } · { $overdue } באיחור

overview-to-sent = אל { $to } · נשלחה { $sent }
overview-overdue-tag = באיחור

overview-remind = תזכורת { $when }
overview-more =
    { $count ->
        [one] עוד אחת
       *[other] עוד { $count }
    }
overview-open-waiting = פתיחת "ממתינים לתשובה"

overview-inbox-activity = פעילות הדואר הנכנס
overview-last-two-weeks = 14 הימים האחרונים
overview-this-week =
    { $count ->
        [one] הודעה ב-7 הימים האחרונים
       *[other] הודעות ב-7 הימים האחרונים
    }

overview-vs-last-week = { $percent }% לעומת שבוע שעבר

overview-day-count =
    { $day }: { $count ->
        [one] הודעה אחת
       *[other] { $count } הודעות
    }
overview-top-senders = מי כתב הכי הרבה
overview-no-mail-lately = אין דואר חדש בשבועיים האחרונים.
