# Picacho בעברית: תרגום של locales/en/notify.ftl

notify-new-messages =
    { $count ->
        [1] הודעה חדשה
       *[other] { $count } הודעות חדשות
    }
notify-a-snoozed-message-is-back-in = הודעה בנודניק חזרה לדואר הנכנס
notify-snoozed-messages-are-back-in-the = { $count } הודעות בנודניק חזרו לדואר הנכנס
notify-back-from-snooze = חזרה מנודניק
notify-scheduled-message-sent = ההודעה המתוזמנת נשלחה
notify-no-reply-yet = עדיין אין תשובה
notify-a-message-without-a-reply = להודעה שאתם מחכים לה אין תשובה
notify-messages-without-a-reply = ל-{ $count } הודעות שאתם מחכים להן אין תשובה
notify-to = { $subject } — אל { $to }
notify-a-scheduled-message-wasnt-sent = הודעה מתוזמנת לא נשלחה
notify-its-in-drafts = היא בטיוטות.
notify-its-in-drafts-2 = { $subject }: { $error } היא בטיוטות.
notify-no-subject = (ללא נושא)
notify-upcoming-event = אירוע קרוב
notify-calendar = יומן
notify-open = פתיחה
notify-actions = פעולות

notify-mark-as-read = סימון כנקרא
notify-archive = ארכיון
notify-delete = מחיקה
notify-reply = תשובה
notify-join-meeting = הצטרפות לפגישה

notify-mark-all-as-read = סימון הכול כנקרא
notify-archive-all = העברת הכול לארכיון
notify-delete-all = מחיקת הכול
notify-the-account-is-gone = החשבון כבר לא קיים

notify-digest-title = התקציר שלכם · { $day }

notify-digest-ready =
    { $count ->
        [one] התקציר שלכם על שיחה או הודעה אחת מוכן.
       *[other] התקציר שלכם על { $count } שיחות והודעות מוכן.
    }
notify-digest-ready-needs =
    { $needs ->
        [one] התקציר שלכם על { $count } שיחות והודעות מוכן; אחת דורשת אתכם.
       *[other] התקציר שלכם על { $count } שיחות והודעות מוכן; { $needs } דורשות אתכם.
    }
notify-outbox-message-sent = הודעה מהדואר היוצא נשלחה
notify-an-outbox-message-wasnt-sent = לא ניתן היה לשלוח הודעה מהדואר היוצא
notify-its-in-the-outbox = היא ממתינה בדואר היוצא.
notify-its-in-the-outbox-2 = { $subject }: { $error } היא ממתינה בדואר היוצא.

notify-picacho-is-locked-with-a-security-key = Picacho נעול במפתח אבטחה

notify-open-picacho-and-unlock-it = הדואר לא ייבדק עד שתפתחו את Picacho ותפתחו את הנעילה במפתח האבטחה.

notify-keep-in-touch = לשמור על קשר
notify-keep-in-touch-one = הגיע הזמן לכתוב אל { $name }
notify-keep-in-touch-many = { $count } אנשים שכדאי לחזור אליהם
notify-keep-in-touch-someone = הגיע הזמן לכתוב למישהו שכדאי לשמור איתו על קשר
notify-contacts = אנשי קשר

notify-dismiss = ביטול

notify-snooze-minutes = נודניק ל-10 דקות
