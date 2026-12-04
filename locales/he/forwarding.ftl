# Picacho בעברית: תרגום של locales/en/forwarding.ftl

forwarding-description = תיאור
forwarding-display-name = שם תצוגה
forwarding-the-name-recipients-see-like-jane = השם שהנמענים רואים, כמו ישראל ישראלי
forwarding-unknown-contact = איש קשר לא ידוע
forwarding-last-written = נכתב לאחרונה { $date }
forwarding-received = התקבלו
forwarding-sent = נשלחו
forwarding-d-total = { $what } { $recent } ({ $contact_recent_days }d) · { $total }{ $partial ->
        [yes] +
       *[no] {""}
    } בסך הכול
forwarding-cancel = ביטול
forwarding-forwarding = העברה
forwarding-add-service = הוספת שירות
forwarding-add-a-service = הוספת שירות
forwarding-api-key = מפתח API
forwarding-proton-account = חשבון Proton
forwarding-proton-pass-extra-password = סיסמה נוספת של Proton Pass
forwarding-proton-password = סיסמת Proton
forwarding-sign-in-to-proton-pass-to-manage = Proton סיים את מפגש Proton Pass. היכנסו שוב ל-Proton Pass כדי לנהל את הכינויים האלה.
forwarding-proton-ended-the-pass-session-sign-in = Proton שומר את הכינויים האלה ב-Proton Pass, שנכנסים אליו בנפרד. היכנסו עם סיסמת Proton של החשבון.
forwarding-sign-in = כניסה…
forwarding-sign-in-to-proton-pass-again = כניסה ל-Proton Pass…
forwarding-signed-in-to-proton-pass = נכנסתם ל-Proton Pass
forwarding-proton-pass-signs-in-on-its-own = Proton Pass, שבו Proton שומר את הכינויים האלה, נכנסים אליו בנפרד: Proton אינו נותן לכניסה לדואר גישה אליו. רק מפגש Pass נשמר, במחזיק המפתחות של המערכת; הסיסמה אינה נשמרת.
forwarding-only-if-you-protect-proton-pass = רק אם אתם מגנים על Proton Pass בסיסמה נוספת. היא נשמרת במחזיק המפתחות של המערכת, כמו מפתחות API.
forwarding-no-proton-account = אין כאן חשבון Proton שנכנסו אליו ישירות, או שהכינויים של כל אחד מהם כבר ברשימה. הוסיפו קודם חשבון Proton (לא דרך Proton Mail Bridge).
forwarding-open = פתיחה
forwarding-server = שרת
forwarding-only-for-a-self-hosted-server = רק לשרת באחסון עצמי. ריק משתמש ב-{ $default_server }.
forwarding-connecting = מתחבר…
forwarding-loading-proton-addresses = טוען את כתובות Proton והכינויים שלכם…
forwarding-connect = חיבור
forwarding-alias =
    { $count ->
        [one] כינוי אחד
        [two] שני כינויים
       *[other] { $count } כינויים
    }
forwarding-to = אל { $email }
forwarding-to-any-mailbox = אל כל תיבת דואר
forwarding-more = עוד
forwarding-remove-its-aliases-keep-working-picacho = להסיר את { $label }? הכינויים שלו ממשיכים לעבוד; Picacho מפסיק לנהל אותם.
forwarding-remove = הסרה
forwarding-a-removed-mailbox = תיבת דואר שהוסרה
forwarding-any-mailbox = כל תיבת דואר
forwarding-where-the-aliases-mail-arrives-any = המקום שבו מגיע הדואר של הכינויים. "כל תיבת דואר" מחפשת בכל חשבון.
forwarding-send-as-an-alias-by-choosing = שלחו בתור כינוי באמצעות בחירתו ב"מאת". ההודעה יוצאת מ-{ $mailbox }, שחייבת להיות תיבת דואר מאומתת ב-{ $label }.
forwarding-only-relays-replies-to-mail-it = { $label } מעביר רק תשובות לדואר שהעביר; אי אפשר לשלוח הודעות חדשות בתור כינוי.
forwarding-forwards-to = מועבר אל
forwarding-new-alias = כינוי חדש
forwarding-no-mailbox-here-receives-its-aliases = אף תיבת דואר כאן עדיין אינה מקבלת את הכינויים שלו; בחרו אחת ב"מועבר אל".
forwarding-cant-write-as-new-mail-and = { $aliases } אינם יכולים לכתוב בתור עצמם: דואר חדש ותשובות יוצאים בתור כינוי, והכינוי שנעשה בו שימוש מוצג בכל מקום שבו הופיעה הכתובת שלו, בדואר שהתקבל ושנשלח.
forwarding-send-only-as-aliases = שליחה רק בתור כינויים
forwarding-no-aliases-yet = עדיין אין כינויים.
forwarding-no-alias-matches = אין כינוי שמתאים.
forwarding-of-aliases =
    { $count ->
        [one] { $first }–{ $end } מתוך כינוי אחד
       *[other] { $first }–{ $end } מתוך { $count } כינויים
    }
forwarding-first = « ראשון
forwarding-previous = ‹ הקודם
forwarding-page-of = עמוד { $page } מתוך { $pages } · { $label }
forwarding-next = הבא ›
forwarding-last = אחרון »
forwarding-a-prefix = { $to_lowercase } כקידומת
forwarding-a-random-prefix = קידומת אקראית
forwarding-creates = יוצר { $prefix }{ $suffix }
forwarding-creates-with = יוצר { $random } עם { $suffix }
forwarding-creates-with-this-domain-only-takes = יוצר { $random } עם { $suffix }. הדומיין הזה מקבל רק כינויים אקראיים.
forwarding-loading-domains = טוען דומיינים…
forwarding-default-domain = דומיין ברירת מחדל
forwarding-wont-make-more-aliases-on-this = { $label } לא ייצור עוד כינויים במסלול הזה.
forwarding-couldnt-list-domains-new-aliases-use = לא ניתן להציג את הדומיינים: { $e }. כינויים חדשים משתמשים בדומיין ברירת המחדל.
forwarding-try-again = ניסיון חוזר
forwarding-new-alias-2 = כינוי חדש
forwarding-forwards-to-2 = מועבר אל { $email }
forwarding-random-prefix = קידומת אקראית
forwarding-creating = יוצר…
forwarding-create = יצירה
forwarding-forward-mail-sent-to-this-alias = העברת דואר שנשלח אל הכינוי הזה
forwarding-off = כבוי
forwarding-own-account = חשבון משלו
forwarding-save = שמירה
forwarding-delete-mail-sent-to-it-will = למחוק את { $email }? דואר שיישלח אליו יידחה.
forwarding-delete = מחיקה
forwarding-reverse-aliases = כינויים הפוכים
forwarding-refresh = רענון
forwarding-writing-to-one-of-these-from = כתיבה לאחד מאלה מתיבת הדואר שלכם שולחת בתור הכינוי. הם מוסתרים כאן חלקית; העתיקו אחד כדי להשתמש בו.
forwarding-loading = טוען…
forwarding-adding = מוסיף…
forwarding-add = הוספה
forwarding-delete-the-contact-its-reverse-alias = למחוק את איש הקשר { $title }? הכינוי ההפוך שלו יפסיק לעבוד.
forwarding-none-yet-simplelogin-makes-one-for = עדיין אין. { $label } יוצר אחד לכל אדם שכותב אל הכינוי הזה, או שאתם כותבים לו ממנו; הוסיפו אחד למעלה כדי לכתוב למישהו חדש.
forwarding-no-contact-matches = אין איש קשר שמתאים.
forwarding-of-contacts =
    { $total_shown ->
        [one] { $first }–{ $end } מתוך איש קשר אחד
       *[other] { $first }–{ $end } מתוך { $total_shown } אנשי קשר
    }
forwarding-blocked = חסום
forwarding-copy-reverse-alias = העתקת הכינוי ההפוך
forwarding-copy-reverse-alias-2 = העתקת הכינוי ההפוך
forwarding-unblock-contact = ביטול חסימת איש הקשר
forwarding-block-contact = חסימת איש הקשר
forwarding-delete-contact = מחיקת איש הקשר…
forwarding-contact-deleted = איש הקשר נמחק
forwarding-enter-the-address-you-want-to = הזינו את הכתובת שאליה אתם רוצים לכתוב.
forwarding-reverse-alias-for-ready-copied = הכינוי ההפוך עבור { $contact } מוכן · הועתק
forwarding-default-recipient = נמען ברירת מחדל
forwarding-an-alias-needs-at-least-one = לכינוי נדרשת לפחות תיבת דואר אחת.
forwarding-refresh-aliases = רענון כינויים
forwarding-remove-service = הסרת השירות…
forwarding-copy-address = העתקת הכתובת
forwarding-add-description = הוספת תיאור…
forwarding-edit-description = עריכת תיאור…
forwarding-set-display-name = קביעת שם תצוגה…
forwarding-edit-display-name = עריכת שם תצוגה…
forwarding-unpin = ביטול הצמדה
forwarding-pin = הצמדה
forwarding-encrypt-with-pgp = הצפנה עם PGP
forwarding-hide-reverse-aliases = הסתרת כינויים הפוכים
forwarding-show-reverse-aliases = הצגת כינויים הפוכים
forwarding-show-in-its-mailbox = הצגה בתיבת הדואר שלו
forwarding-show-as-its-own-account = הצגה כחשבון נפרד
forwarding-delete-alias = מחיקת הכינוי…
forwarding-delete-address = מחיקת הכתובת…
forwarding-the-mailbox-you-write-from = תיבת הדואר שאתם כותבים ממנה
