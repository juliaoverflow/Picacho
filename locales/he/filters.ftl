# Picacho בעברית: תרגום של locales/en/filters.ftl

filters-text-to-look-for = טקסט לחיפוש
filters-header-name = שם הכותרת
filters-address-reason-or-label = כתובת, סיבה או תווית
filters-out-of-office = מחוץ למשרד
filters-im-away-until-monday-and-will = אני לא זמין/ה עד יום שני ואשיב כשאחזור.
filters-2026-12-20-optional = 2026-12-20 (לא חובה)
filters-2026-12-31-optional = 2026-12-31 (לא חובה)
filters-type-what-the-filter-looks-for = הקלידו מה המסנן מחפש.
filters-choose-what-the-filter-does = בחרו מה המסנן עושה.
filters-name-the-header-the-filter-looks = ציינו את הכותרת שהמסנן בודק.
filters-enter-the-address-mail-is-sent = הזינו את הכתובת שאליה הדואר מועבר.
filters-write-why-mail-is-refused = כתבו מדוע הדואר נדחה.
filters-name-the-label = ציינו את שם התווית.
filters-filters-saved-on-the-server = מסננים ששמורים בשרת
filters-from-the-server = מהשרת: { $t }
filters-server-administrator = מנהל השרת: { $t }
filters-this-server-also-offers-this-mailbox = השרת הזה מציע את תיבת הדואר הזו גם דרך JMAP ({ $host }), שמסתנכרן מהר יותר ומקבל שינויים בדחיפה.
filters-made-while-offline-will-reach-the =
    { $count ->
        [one] שינוי אחד
       *[other] { $shown } שינויים
    } שנעשו במצב לא מקוון יגיעו לשרת עם החיבור הבא.
filters-asking-the-server = שואל את השרת…
filters-asking-the-server-for-its-filters = שואל את השרת על המסננים שלו…
filters-this-server-doesnt-offer-filters-managesieve = השרת הזה אינו מציע מסננים (ManageSieve).
filters-try-again = ניסיון חוזר
filters-archive = ארכיון
filters-spam = ספאם
filters-trash = אשפה
filters-keep-in-the-inbox = להשאיר בדואר הנכנס
filters-move-to = העברה אל { $folder }
filters-mark-as-read = סימון כנקרא
filters-send-a-copy-to = שליחת עותק אל { $to }
filters-send-on-to = העברה הלאה אל { $to }
filters-label = תווית “{ $l }”
filters-header = כותרת { $header }
filters-has-picacho-can-show =
    ל-“{ $other }” יש { $n ->
        [one] מסנן אחד
       *[other] { $n } מסננים
    } ש-Picacho יכול להציג{ $left_out ->
        [0] {""}
       *[other] , ועוד { $left_out } שהוא לא יכול
    }.
filters-edit-them-here = עריכה כאן
filters-keep-running = המשך הרצת “{ $other }”
filters-another-apps-filters-are-on-picachos = מסנני אפליקציה אחרת פועלים. המסננים של Picacho יכולים להריץ אותם תחילה, כך ששניהם חלים.
filters-another-apps-filters-are-on-this = מסנני אפליקציה אחרת (“{ $other }”) פועלים. השרת הזה יכול להריץ רק קבוצה אחת, ולכן שמירת המסננים של Picacho מכבה אותם.
filters-no-filters-yet-mail-arriving-on = עדיין אין מסננים. דואר שמגיע לשרת ממוין על ידם, גם כש-Picacho סגור.
filters-then-stop = ואז לעצור
filters-then-continue = ואז להמשיך
filters-remove-filter = @הסרת המסנן
filters-filters = מסננים
filters-delete = מחיקה
filters-star = כוכב
filters-mark-read = סימון כנקרא
filters-label-2 = תווית
filters-send-on = העברה הלאה
filters-refuse = דחייה
filters-move-to-folder = העברה לתיקייה
filters-new-filter-when = מסנן חדש: כאשר
filters-make-a-folder-in-the-sidebar = צרו קודם תיקייה בסרגל הצד; מסננים מעבירים דואר לתיקיות של החשבון עצמו.
filters-add-filter = הוספת מסנן
filters-vacation-reply = תשובת חופשה
filters-the-server-answers-mail-to-this = השרת משיב לדואר שנשלח לחשבון הזה בזמן שאתם לא זמינים, פעם אחת לכל שולח.
filters-the-server-answers-mail-to-this-2 = השרת משיב לדואר שנשלח לכתובות החשבון הזה בזמן שאתם לא זמינים, פעם אחת לכל שולח בימים שנבחרו למטה.
filters-subject = נושא
filters-message = הודעה
filters-answer-each-sender-once-every = תשובה לכל שולח פעם אחת בכל
filters-day = יום
filters-3-days = 3 ימים
filters-week = שבוע
filters-2-weeks = שבועיים
filters-only-between = רק בין
filters-leave-empty-to-answer-from-now = השאירו ריק כדי להשיב מעכשיו עד שתכבו זאת.
filters-picachos-filters-are-on-for-this = המסננים של Picacho פועלים עבור החשבון הזה.
filters-save-to-turn-these-filters-on = שמרו כדי להפעיל את המסננים האלה.
filters-saving = שומר…
filters-save-filters = שמירת המסננים

filters-act-star = סימון בכוכב
filters-act-delete = מחיקה

filters-act-refuse = דחייה
filters-kept-as-they-are =
    { $n ->
        [one] במסנן אחד שנוצר במקום אחר יש יותר ממה שמסנני Picacho יכולים לבטא; הוא נשמר כמות שהוא.
       *[other] ב-{ $n } מסננים שנוצרו במקום אחר יש יותר ממה שמסנני Picacho יכולים לבטא; הם נשמרים כמות שהם.
    }
filters-test =
    { $field } { $negate ->
        [yes] { $matching ->
            [contains] אינו מכיל
            [is] אינו שווה ל
            [matches] אינו תואם ל
           *[pattern] אינו תואם לתבנית
        }
       *[no] { $matching ->
            [contains] מכיל
            [is] הוא
            [matches] תואם ל
           *[pattern] תואם לתבנית
        }
    } “{ $text }”
filters-test-larger =
    { $negate ->
        [yes] אינו גדול מ-{ $kb } KB
       *[no] גדול מ-{ $kb } KB
    }
filters-test-smaller =
    { $negate ->
        [yes] אינו קטן מ-{ $kb } KB
       *[no] קטן מ-{ $kb } KB
    }
filters-test-attachment =
    { $negate ->
        [yes] אין בו קבצים מצורפים
       *[no] יש בו קבצים מצורפים
    }
filters-rule = { $tests }: { $what }
filters-and = וגם
filters-or = או
filters-then = ואז
filters-add-test = הוספת בדיקה
filters-add-action = הוספת פעולה
filters-all-tests = כל הבדיקות מתקיימות
filters-any-test = אחת הבדיקות מתקיימת
filters-remove-part = הסרת “{ $part }”
filters-one-folder-per-filter = מסנן יכול להעביר דואר רק לתיקייה אחת
filters-two-folders = העברת דואר לשתי תיקיות
filters-two-redirects = העברת דואר הלאה לשתי כתובות
filters-these-tests-together = הבדיקות האלה יחד
filters-any-of-these-tests = כל אחת מהבדיקות האלה
filters-write-filters-as = כתיבת מסננים כ
filters-write-filters-as-caption = כללים נוצרים כאן. סקריפט הוא Sieve שנכתב ביד, למה שכללים לא יכולים לבטא: משתנים, התראות, ציוני ספאם והרחבות אחרות של השרת.
filters-mode-rules = כללים
filters-mode-script = סקריפט
filters-script = סקריפט
filters-script-caption = Sieve (RFC 5228). Picacho בודק את התחביר שלו ואת ההרחבות שהוא דורש; השרת בודק את השאר כשהוא נבדק או נשמר.
filters-script-placeholder = require "fileinto";
filters-server-extensions = הרחבות Sieve של השרת הזה: { $list }
filters-server-didnt-list-extensions = השרת הזה לא אמר אילו הרחבות Sieve יש לו.
filters-script-replaces-other = “{ $other }” פועל. שמירת הסקריפט הזה מכבה אותו, אלא אם הסקריפט כולל אותו.
filters-start-from = התחלה מ-“{ $other }”
filters-check-script = בדיקת הסקריפט
filters-checking-script = בודק…
filters-script-checked = השרת לא מצא שגיאות בסקריפט.
filters-script-checked-with-warnings = השרת לא מצא שגיאות בסקריפט, עם אזהרות: { $warnings }
filters-script-checked-here = Picacho לא מצא שגיאות בסקריפט. השרת הזה אינו יכול לבדוק סקריפטים בעצמו; השמירה תראה מה הוא עושה איתו.
filters-script-saved-with-warnings = השרת שמר את הסקריפט, עם אזהרות: { $warnings }
filters-script-cant-be-read-as-rules = אי אפשר לקרוא את הסקריפט ככללים. המעבר לכללים מתחיל בלי אף אחד.
filters-script-parts-would-be-lost =
    { $n ->
        [one] חלק אחד מהסקריפט אינו יכול להיות מוצג ככלל ויאבד.
       *[other] { $n } חלקים מהסקריפט אינם יכולים להיות מוצגים ככללים ויאבדו.
    }
filters-keep-the-script = שמירת הסקריפט
filters-switch-anyway = מעבר בכל זאת
filters-not-made-from-what-was-done-offline = לא בוצע ממה שנעשה במצב לא מקוון:
filters-dismiss = סגירה
filters-filters-will-be-saved-on-the-server = המסננים יישמרו בשרת עם החיבור הבא

filters-switch-to-jmap = מעבר ל-JMAP

filters-server-reply = מענה היעדרות שהוגדר בשרת

filters-server-reply-on = פעיל.

filters-server-reply-between = פעיל מ-{ $from } עד { $until }.

filters-server-reply-until = פעיל עד { $until }.

filters-server-reply-subject = נושא: { $subject }

filters-server-reply-edit-here = עריכה כאן

filters-server-reply-turn-off = כיבוי

filters-vacation-formatted = גרסה מעוצבת

filters-vacation-formatted-caption = נשלחת במקום הטקסט באפליקציות דואר שמציגות עיצוב. אם תשנו רק את הטקסט, היא תיווצר ממנו מחדש; רוקנו אותה כדי לשלוח רק את הטקסט.

filters-vacation-html-placeholder = <p>אני לא כאן עד יום שני.</p>

filters-add-to-calendar = הוספה ללוח השנה

filters-act-calendar = הוספת הזמנות ללוח השנה

filters-act-calendar-with = הוספת הזמנות ללוח השנה ({ $options })

filters-act-calendar-updates-only = רק אירועים שכבר קיימים

filters-act-calendar-public-events = גם אירועים בלי הזמנה

filters-act-calendar-delete-cancelled = אירועים שבוטלו מוסרים

filters-calendar-updates-only = לעדכן רק אירועים שכבר קיימים

filters-calendar-public-events = גם אירועים בלי הזמנה

filters-calendar-delete-cancelled = הסרת אירועים שבוטלו

filters-calendar-caption = רק לשולחים שסומכים עליהם: השרת משנה את לוח השנה שלך בלי לשאול.

filters-test-address-book = { $negate ->
        [yes] { $field } לא נמצא בפנקס הכתובות
       *[no] { $field } נמצא בפנקס הכתובות
    }

filters-test-list = { $negate ->
        [yes] { $field } לא נמצא ברשימה “{ $list }”
       *[no] { $field } נמצא ברשימה “{ $list }”
    }

filters-address-book-caption = פנקס הכתובות ששרת הדואר שומר לחשבון הזה. הוא עשוי להיות שונה מאנשי הקשר של Picacho.

filters-notify = התראה

filters-act-notify = התראה אל { $to }

filters-act-notify-with = התראה אל { $to } עם “{ $text }”

filters-notify-subject = נושא (לא חובה)

filters-notify-caption = השרת שולח לכתובת הזו הודעת דואר קצרה על כל הודעה. בלי נושא משלה, היא נושאת את נושא ההודעה.

filters-no-failure-notices = בלי הודעות כשל

filters-no-failure-notices-caption = אם אי אפשר למסור דואר לכתובת הזו, איש לא יקבל על כך הודעה.

filters-act-without-failure-notices = { $action }, בלי הודעות כשל

# A filter's action, on a button
filters-snooze = נודניק

filters-snooze-time = שעה, למשל 08:00

filters-snooze-caption = הדואר ממתין בנודניק עד לשעה הזו באחד הימים שנבחרו, או בכל יום אם לא נבחרו ימים. אם נבחרה גם תיקייה, הוא חוזר אליה.

# Lowercase: part of a sentence describing a filter. $time: a time of day, "08:00"
filters-act-snooze = נודניק עד { $time }

# $days: short weekday names, "Mon, Tue"
filters-act-snooze-days = נודניק עד { $time } ({ $days })
