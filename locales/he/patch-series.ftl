patch-series-title = שליחת תיקונים

patch-series-palette = שליחת תיקונים…

patch-series-palette-keywords = git send-email format-patch תיקון טלאי סדרה מכתב פתיחה

patch-series-explained = כל תיקון נשלח בהודעה נפרדת, ממוספר ובשרשור תחת הראשון, כמו ש-git send-email שולח אותם.

patch-series-choose-files = בחירת קובצי תיקונים…

patch-series-choose-repository = בחירת מאגר…

patch-series-choose-repository-first = יש לבחור מאגר קודם.

patch-series-range = קומיטים

patch-series-range-placeholder = origin/main.. או ‎-3

patch-series-load = טעינה

patch-series-reading = קורא תיקונים…

patch-series-from = מאת { $address }

patch-series-to = אל

patch-series-to-placeholder = כתובות, מופרדות בפסיקים

patch-series-cc = עותק

patch-series-cc-placeholder = כתובות, מופרדות בפסיקים

patch-series-answer = בתשובה ל-„{ $subject }”

patch-series-answer-caption = מכניס את הסדרה לשרשור של הודעה זו, למשל מכתב הפתיחה של הגרסה הקודמת.

patch-series-prefix = קידומת

patch-series-version = גרסה

patch-series-cover = מכתב פתיחה

patch-series-cover-caption = נשלח ראשון ומציג את הסדרה.

patch-series-cover-subject = נושא מכתב הפתיחה

patch-series-cover-placeholder = מה הסדרה עושה, ולמה

patch-series-count =
    { $count ->
        [one] תיקון אחד
        [two] { $count } תיקונים
       *[other] { $count } תיקונים
    }

patch-series-send =
    { $count ->
        [one] שליחה
       *[other] שליחת { $count } הודעות
    }

patch-series-sending = שולח…

patch-series-sent =
    { $count ->
        [one] התיקון נשלח.
       *[other] { $count } הודעות נשלחו.
    }

patch-series-stopped =
    { $sent ->
        [0] לא נשלח דבר: { $error }
       *[other] נעצר אחרי { $sent } מתוך { $count }: { $error }
    }

patch-series-no-account = יש להוסיף חשבון שממנו יישלחו התיקונים.

patch-series-nothing-to-send = יש לבחור קודם את התיקונים לשליחה.

patch-series-add-recipient = יש להוסיף לפחות כתובת אחת בשדה אל.

patch-series-version-invalid = הגרסה צריכה להיות מספר מ-1 ומעלה.

patch-series-cover-needs-subject = יש לתת נושא למכתב הפתיחה.

patch-series-not-a-patch = אלה אינם תיקונים מ-git format-patch.

patch-series-file-not-a-patch = { $name } אינו תיקון מ-git format-patch.

patch-series-not-utf8 = התיקונים אינם טקסט UTF-8.

patch-series-file-not-utf8 = { $name } אינו טקסט UTF-8.

patch-series-cant-read = לא ניתן לקרוא את { $name }.

patch-series-too-large = התיקונים גדולים מדי לשליחה.

patch-series-too-many = בסדרה יכולים להיות עד { $most } תיקונים.

patch-series-range-invalid = יש להקליד קומיטים כפי ש-Git מקבל אותם, למשל origin/main.. או ‎-3.

patch-series-range-empty = אין קומיטים בטווח הזה.

patch-series-not-a-repository = לא ניתן לפתוח את התיקייה הזו.

patch-series-no-git = Git אינו מותקן, או ש-Picacho לא מוצא אותו.

patch-series-git-failed = לא ניתן היה להריץ את Git.

patch-series-git-too-long = Git לקח זמן רב מדי ונעצר.

patch-series-git-said = Git לא הצליח לכתוב את התיקונים: { $error }

patch-series-sending-soon =
    { $count ->
        [one] שולח את התיקון…
       *[other] שולח { $count } הודעות…
    }

patch-series-canceled = התיקונים לא נשלחו.

patch-series-send-rest =
    { $count ->
        [one] שליחת האחרון
       *[other] שליחת { $count } הנותרים
    }

patch-series-partly-sent = נשלחו { $sent } מתוך { $count }. שליחה ממשיכה עם השאר כפי שנוצרו, באותו שרשור.

patch-series-sign = חתימה על כל תיקון

patch-series-sign-caption = חתום במפתח ה-OpenPGP או בתעודת ה-S/MIME שלך, בקובץ מצורף ש-git am מדלג עליו.
