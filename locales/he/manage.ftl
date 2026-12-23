# Picacho בעברית: תרגום של locales/en/manage.ftl

manage-applock-a-passcode-needs-at-least-characters = קוד גישה דורש לפחות { $min_passcode } תווים.
manage-applock-a-passcode-cant-begin-or-end = קוד גישה אינו יכול להתחיל או להסתיים ברווח.

manage-archive-the-export-was-stopped = הייצוא נעצר.
manage-archive-mail-cant-be-imported-into-this = אי אפשר לייבא דואר לתיבת הדואר הזו. בחרו את הדואר הנכנס, הארכיון או אחת מהתיקיות שלכם.
manage-archive-the-import-was-stopped = הייבוא נעצר.
manage-archive-these-messages-are-already-in-this = ההודעות האלה כבר בחשבון הזה.
manage-archive-message-belongs-to-another-account = ההודעה שייכת לחשבון אחר
manage-archive-mail-cant-be-moved-into-this = אי אפשר להעביר דואר לתיבת הדואר הזו.

manage-archive-exported =
    יוצאו { $count ->
        [one] הודעה אחת
       *[other] { $count } הודעות
    }
manage-archive-imported =
    יובאו { $count ->
        [one] הודעה אחת
       *[other] { $count } הודעות
    }
manage-archive-moved-to =
    { $count ->
        [one] הודעה אחת הועברה
       *[other] { $count } הודעות הועברו
    } אל { $name }

manage-archive-and = { $notice }; { $more }
manage-archive-skipped =
    { $count ->
        [one] הודעה אחת לא הצליחה
       *[other] { $count } הודעות לא הצליחו
    }
manage-archive-marked-deleted =
    { $count ->
        [one] אחת שסומנה כנמחקה בקובץ נשמרה
       *[other] { $count } שסומנו כנמחקות בקובץ נשמרו
    }

manage-avatar-this-image-could-not-be-read = לא ניתן היה לקרוא את התמונה הזו.

manage-backend-the-server-didnt-allow-this-account = השרת לא איפשר לחשבון הזה { $what }: { $why }
manage-backend-couldnt = לא ניתן { $what }
manage-backend-sign-in-to-proton-with-its = היכנסו ל-Proton עם השלבים שלו.
manage-backend-choose-the-same-email-address-to = בחרו את אותה כתובת דואר אלקטרוני כדי לחבר מחדש את תיבת הדואר הזו.
manage-backend-enter-your-password-or-app-password = הזינו את הסיסמה או סיסמת האפליקציה שלכם.
manage-backend-this-sign-in-can-no-longer = אי אפשר עוד לנסות שוב את הכניסה הזו. היכנסו מחדש.
manage-backend-the-server-didnt-say-which-address = השרת לא אמר איזו כתובת נכנסה. הזינו את כתובת הדואר האלקטרוני שלכם ונסו שוב.
manage-backend-is-already-added = { $email } כבר נוסף.
manage-backend-sign-in-cancelled = הכניסה בוטלה.
manage-backend-microsoft-signed-you-in-but-outlooks = Microsoft הכניס אתכם, אבל שרת הדואר של Outlook סירב ל-{ $email }. Outlook.com מכבה IMAP בחשבונות חדשים: ב-outlook.live.com, פתחו Settings → Mail → Forwarding and IMAP, הפעילו IMAP, שמרו, ואז בחרו ניסיון חוזר. אם אתם נכנסים ל-Microsoft עם כתובת שונה מכתובת ה-Outlook שלכם, הפכו את כתובת ה-Outlook לכינוי הראשי. חשבונות עבודה ולימודים ש-IMAP כבוי בהם אפשר להוסיף באמצעות “שימוש ב-Microsoft Graph” במקום זאת.
manage-backend-the-account-this-one-was-shared = החשבון שהחשבון הזה שותף איתו כבר אינו קיים. הסירו את זה.
manage-backend-the-account-was-removed = החשבון הוסר.
manage-backend-already-sends-as = { $email } כבר שולח בתור { $address }.
manage-backend-enter-the-password-for-its-outgoing = הזינו את הסיסמה של השרת היוצא שלו.
manage-backend-couldnt-sign-in-to = לא ניתן להיכנס אל { $host }
manage-backend-remove-first-with-this-accounts-sign =
    הסירו קודם את { $accounts }: { $count ->
        [one] הוא שותף
       *[other] הם שותפו
    } עם הכניסה של החשבון הזה.
manage-backend-this-account-has-no-saved-password = לחשבון הזה אין סיסמה שמורה. היכנסו שוב עם הסיסמה כדי להפסיק להשתמש ב-Kerberos.
manage-backend-client-certificates-are-for-imap-pop3 = תעודות לקוח מיועדות לחשבונות IMAP, POP3, JMAP ו-Exchange.
manage-backend-this-account-signs-in-as-sign = החשבון הזה נכנס בתור { $owner }: היכנסו שוב שם.
manage-backend-this-accounts-mail-is-not-encrypted = הדואר של החשבון הזה אינו מוצפן.
manage-backend-this-message-is-encrypted-remove-this = ההודעה הזו מוצפנת. הסירו את חשבון Pinal הזה והוסיפו אותו שוב כדי ש-Picacho יקבל את מפתחות ההצפנה שלכם.
manage-backend-the-server-omitted-requested-headers-cached = השרת השמיט חלק מהכותרות; הדואר כאן נשמר. רעננו כדי לנסות שוב.
manage-backend-the-server-reset-this-mailboxs-message = השרת איפס את זהויות ההודעות של תיבת הדואר הזו. רעננו את תיבת הדואר הזו.
manage-backend-duplicate-imap-header-response = תשובת כותרות IMAP כפולה
manage-backend-this-message-isnt-from-this-pop3 = ההודעה הזו אינה מחשבון ה-POP3 הזה.
manage-backend-this-message-is-no-longer-on = ההודעה הזו כבר אינה בשרת ה-POP3.
manage-backend-a-download-failed = הורדה נכשלה.
manage-backend-the-original-message-is-not-available = ההודעה המקורית אינה זמינה במצב לא מקוון.
manage-backend-message-no-longer-exists-on-the = ההודעה כבר אינה קיימת בשרת
manage-backend-message-exceeds-the-download-limit = ההודעה חורגת ממגבלת ההורדה.
manage-backend-this-accounts-folders-arent-kept-on = התיקיות של החשבון הזה אינן נשמרות בשרת.
manage-backend-message-belongs-to-another-account = ההודעה שייכת לחשבון אחר
manage-backend-gmail-deletes-mail-for-good-only = Gmail מוחק דואר לצמיתות רק מהאשפה והספאם. העבירו אותו קודם לאשפה.
manage-backend-only-trash-and-spam-can-be = אפשר לרוקן רק את האשפה והספאם.
manage-backend-the-pop3-server-didnt-confirm-deleting = שרת ה-POP3 לא אישר את מחיקת הדואר שהורד; הוא נבדק שוב בפעם הבאה.
manage-backend-the-folder-is-no-longer-on = התיקייה “{ $folder }” כבר אינה בשרת.
manage-backend-this-server-doesnt-allow-new-labels = השרת הזה אינו מאפשר תוויות חדשות ב-“{ $folder }”.
manage-backend-could-not-download-messages-from-their = לא ניתן היה להוריד הודעות מתיבת הדואר שלהן. רעננו קודם את תיבת הדואר הזו.
manage-backend-this-sender-offers-no-way-to = השולח הזה אינו מציע דרך לבטל מנוי.
manage-backend-sends-only-as-its-aliases-settings = { $email } שולח רק בתור הכינויים שלו (הגדרות ← העברה). בחרו כינוי ב"מאת".
manage-backend-autocrypt-reset-not-an-address = “{ $email }” אינה כתובת דואר אלקטרוני.
manage-backend-the-message-has-no-sender = להודעה אין שולח.
manage-backend-the-server-didnt-say-where-it = השרת לא אמר היכן תייק את ההודעה.
manage-backend-the-server-didnt-keep-the-uploaded = השרת לא שמר את הטיוטה שהועלתה.
manage-backend-a-draft-on-the-server-is = טיוטה בשרת מוצפנת לתעודה שאין למכשיר הזה.
manage-backend-a-draft-on-the-server-couldnt = לא ניתן היה לפענח טיוטה בשרת.
manage-backend-a-draft-on-the-server-is-2 = טיוטה בשרת מוצפנת למפתח שאין למכשיר הזה.
manage-backend-open-this-message-first = פתחו קודם את ההודעה הזו
manage-backend-attachment-not-found = הקובץ המצורף לא נמצא
manage-attachments-couldnt-read = לא ניתן היה לקרוא את הטקסט של הקובץ המצורף הזה
manage-backend-the-folder-no-longer-exists-on = התיקייה “{ $name }” כבר אינה קיימת בשרת.
manage-backend-the-account-it-was-shared-with = החשבון שהוא שותף איתו
manage-backend-make-folders = ליצור תיקיות
manage-backend-create = ליצור את “{ $label }”
manage-backend-rename-the-folder = לשנות את שם התיקייה
manage-backend-rename = לשנות את שם “{ $label }”
manage-backend-delete-the-folder = למחוק את התיקייה
manage-backend-delete = למחוק את “{ $label }”
manage-backend-delete-messages = למחוק הודעות
manage-backend-put-messages = להניח הודעות
manage-backend-move-messages-out = להוציא הודעות
manage-backend-change-labels = לשנות תוויות
manage-backend-change-messages = לשנות הודעות
manage-backend-remove-messages = להסיר הודעות
manage-backend-mark-messages-read = לסמן הודעות כנקראו
manage-backend-star-messages = לסמן הודעות בכוכב
manage-backend-a-copy-wasnt-saved-in-sent = עותק לא נשמר ב"נשלח": { $error }
manage-backend-a-copy-couldnt-be-saved-in = עדיין לא ניתן היה לשמור עותק ב"נשלח" ({ $error }); Picacho ינסה שוב בבדיקת הדואר הבאה.
manage-backend-its-larger-than-the-server-keeps = היא גדולה ממה שהשרת שומר ({ $kb } KB)
manage-backend-it-was-encrypted-to-keys-found =
    { $count ->
        [one] היא הוצפנה למפתח שנמצא אוטומטית עבור { $addresses }. השוו את טביעת האצבע שלו עם הבעלים שלו בהגדרות ← הצפנה.
       *[other] היא הוצפנה למפתחות שנמצאו אוטומטית עבור { $addresses }. השוו כל טביעת אצבע עם הבעלים שלה בהגדרות ← הצפנה.
    }
manage-backend-it-may-bounce-at =
    { $count ->
        [one] היא עלולה להיות מוחזרת ב-{ $domains }: נדרשה הצפנה לכל אורך הדרך, והדומיין הזה אינו מפרסם מדיניות MTA-STS או רשומות DANE שבאמצעותן שרתים יכולים לדרוש זאת.
       *[other] היא עלולה להיות מוחזרת ב-{ $domains }: נדרשה הצפנה לכל אורך הדרך, והדומיינים האלה אינם מפרסמים מדיניות MTA-STS או רשומות DANE שבאמצעותן שרתים יכולים לדרוש זאת.
    }
manage-backend-cant-request-delivery-receipts = { $host } אינו יכול לבקש אישורי מסירה, ולכן לא התבקשו.

manage-background-its-account-was-removed = החשבון שלה הוסר.

manage-calendar-files-is-read-only = { $name } הוא לקריאה בלבד.
manage-calendar-files-too-large = { $path } גדול מדי להיות יומן.
manage-calendar-files-no-events = לא נמצאו אירועים בקובץ הזה.

manage-calendar-the-calendar-servers-password-is-missing = הסיסמה של שרת היומן חסרה. הגדירו אותו מחדש.
manage-calendar-no-calendar-server-is-set-up = לא הוגדר שרת יומן.
manage-calendar-this-jmap-server-doesnt-say-which = שרת ה-JMAP הזה אינו אומר באיזו מהכתובות שלכם הוא שולח הזמנות, ולכן Picacho ממשיך לשלוח אותן בדואר.
manage-calendar-this-calendar-server-doesnt-send-invitations = שרת היומן הזה אינו שולח הזמנות בעצמו (הוא אינו מציע calendar-auto-schedule), ולכן Picacho ממשיך לשלוח אותן בדואר.
manage-calendar-only-jmap-accounts-keep-calendars-this = רק חשבונות JMAP שומרים יומנים בדרך הזו.
manage-calendar-the-account-your-calendars-come-from = החשבון שהיומנים שלכם מגיעים ממנו הוסר. הגדירו יומן מחדש.
manage-calendar-not-a-jmap-calendar = זה אינו יומן JMAP.
manage-calendar-give-the-calendar-a-name = תנו שם ליומן.
manage-calendar-set-up-a-calendar-server-in = הגדירו קודם שרת יומן בהגדרות ← יומן.
manage-calendar-this-task-is-no-longer-on = המשימה הזו כבר אינה ברשימה שלכם. קראו אותה שוב.
manage-calendar-give-the-task-a-name = תנו שם למשימה.
manage-calendar-none-of-your-calendars-can-take = אף אחד מהיומנים שלכם אינו יכול לקבל משימות חדשות.
manage-calendar-this-jmap-server-doesnt-keep-tasks = שרת ה-JMAP הזה אינו שומר משימות.

manage-calendar-tasks = משימות
manage-calendar-add-someone-to-see-when-theyre = הוסיפו מישהו כדי לראות מתי הוא פנוי.
manage-calendar-attach-files-to-events-on-a = צרפו קבצים לאירועים ביומן CalDAV.
manage-calendar-this-event-is-no-longer-in = האירוע הזה כבר אינו ביומן שלכם. קראו אותו שוב.

manage-calendar-reminders-unreadable = לא ניתן היה לקרוא את התזכורות שהמכשירים האחרים שלכם שיתפו.
manage-calendar-attachments-are-kept-on-caldav-calendars = קבצים מצורפים נשמרים ביומני CalDAV.
manage-calendar-give-the-event-a-title = תנו כותרת לאירוע.
manage-calendar-the-event-ends-before-it-starts = האירוע מסתיים לפני שהוא מתחיל.
manage-calendar-none-of-your-calendars-can-take-2 = אף אחד מהיומנים שלכם אינו יכול לקבל אירועים חדשים.
manage-calendar-this-message-has-no-invitation = בהודעה הזו אין הזמנה.
manage-calendar-this-event-was-cancelled = האירוע הזה בוטל.
manage-calendar-this-invitation-doesnt-say-who-to = ההזמנה הזו אינה אומרת למי להשיב.
manage-calendar-this-message-has-no-answer-to = בהודעה הזו אין תשובה להזמנה.
manage-calendar-this-message-isnt-an-answer-to = ההודעה הזו אינה תשובה להזמנה.
manage-calendar-the-answer-doesnt-say-who-its = התשובה אינה אומרת ממי היא.
manage-calendar-this-answer-is-for-but-came = התשובה הזו מיועדת ל-{ $email }, אבל הגיעה מ-{ $from }; היא לא הוחלה.
manage-calendar-the-event-this-answers-isnt-in = האירוע שהתשובה הזו מתייחסת אליו אינו ביומן שלכם.
manage-calendar-isnt-a-guest-of-this-event = { $email } אינו אורח באירוע הזה.
manage-calendar-this-message-proposes-no-time = ההודעה הזו אינה מציעה זמן.
manage-calendar-this-proposal-is-for-but-came = ההצעה הזו מיועדת ל-{ $guest }, אבל הגיעה מ-{ $from }.
manage-calendar-this-proposal-isnt-from-a-guest = ההצעה הזו, מ-{ $from }, אינה מאורח באירוע; היא לא הוחלה.
manage-calendar-the-event-this-proposal-is-for = האירוע שההצעה הזו מיועדת לו אינו ביומן שלכם.
manage-calendar-the-proposal-doesnt-say-who-its = ההצעה אינה אומרת ממי היא.
manage-calendar-this-update-is-from-not-the = העדכון הזה הוא מ-{ $from }, לא מהמארגן של האירוע { $email }; הוא לא הוחל.
manage-calendar-sender-isnt-vouched-for = הדומיין של { $from } אינו ערב להודעה הזו (DMARC: { $result }), ולכן היא יכולה להיות מכל אחד. היומן שלכם לא שונה.
manage-calendar-this-event-is-already-in-your-calendar = האירוע הזה כבר ביומן שלכם.
manage-calendar-this-update-would-replace-your-own = העדכון הזה מיועד לאירוע שלכם, לא לאירוע שהוזמנתם אליו; הוא לא הוחל.
manage-calendar-this-update-is-older-than-the = העדכון הזה ישן מהאירוע שביומן שלכם; הוא לא הוחל.
manage-calendar-this-message-asks-for-no-event = ההודעה הזו אינה מבקשת אירוע.
manage-calendar-the-event-they-ask-about-isnt = האירוע שהם שואלים עליו אינו ביומן שלכם.
manage-calendar-isnt-a-guest-of-this-event-2 = { $from } אינו אורח באירוע הזה.
manage-calendar-this-message-adds-nothing = ההודעה הזו אינה מוסיפה דבר.
manage-calendar-the-event-this-adds-to-isnt = האירוע שההודעה הזו מוסיפה לו אינו ביומן שלכם; בקשו אותו מהמארגן.
manage-calendar-this-addition-isnt-from-the-events = התוספת הזו אינה מהמארגן של האירוע; היא לא הוחלה.
manage-calendar-this-cancellation-isnt-from-the-events = הביטול הזה אינו מהמארגן של האירוע; הוא לא הוחל.
manage-calendar-this-event-is-no-longer-in-2 = האירוע הזה כבר אינו ביומן שלכם.
manage-calendar-edits-that-calendar-is-no-longer-here = היומן הזה כבר אינו כאן. קראו שוב את היומנים שלכם.
manage-calendar-edits-that-calendar-cant-take-events = היומן הזה אינו יכול לקבל אירועים.
manage-calendar-edits-this-is-the-only-calendar = זה היומן היחיד שהאירוע נמצא בו. מחקו את האירוע במקום זאת.
manage-calendar-only-the-organizer-sends-the-invitations = רק המארגן שולח את ההזמנות.
manage-calendar-only-the-organizer-can-send-this = רק המארגן יכול לשלוח את ההזמנות של האירוע הזה.
manage-calendar-this-event-has-no-guests-to = באירוע הזה אין אורחים להזמין.
manage-calendar-isnt-a-valid-address = “{ $to }” אינה כתובת תקינה.
manage-calendar-the-answer-was-sent-but-the = התשובה נשלחה, אבל היומן לא שונה: { $error }

manage-calendar-guest-answered =
    { $answer ->
        [accepted] { $who } אישר/ה את { $event }.
        [declined] { $who } דחה/תה את { $event }.
        [tentative] { $who } אולי יגיע/תגיע אל { $event }.
       *[other] { $who } השיב/ה על { $event }.
    }
manage-calendar-invited-you = { $who } הזמין/ה אתכם אל { $event }.
manage-calendar-someone-invited-you = מישהו הזמין אתכם אל { $event }.
manage-calendar-was-cancelled = { $event } בוטל.

manage-composing-later-today = מאוחר יותר היום
manage-composing-tomorrow-morning = מחר בבוקר
manage-composing-tomorrow-afternoon = מחר אחר הצהריים
manage-composing-monday-morning = יום שני בבוקר
manage-composing-this-evening = הערב
manage-composing-tomorrow = מחר
manage-composing-this-weekend = בסוף השבוע
manage-composing-next-week = בשבוע הבא
manage-composing-today-at = היום בשעה { $time }
manage-composing-tomorrow-at = מחר בשעה { $time }
manage-composing-at = { $day } בשעה { $time }
manage-composing-later = מאוחר יותר

manage-custom-headers-name-missing = לכותרת מותאמת אישית נדרש שם לפני הנקודתיים שלה.
manage-custom-headers-name-invalid = “{ $name }” אינו שם כותרת: השתמשו באותיות, בספרות ובמקפים, ללא רווחים.
manage-custom-headers-name-not-x = “{ $name }” אינה כותרת מותאמת אישית: כותרות מותאמות אישית מתחילות ב-“X-”.
manage-custom-headers-name-reserved = “{ $name }” היא כותרת ש-Picacho קובע בעצמו.
manage-custom-headers-name-twice = “{ $name }” מופיעה יותר מפעם אחת.
manage-custom-headers-value-control = הערך של “{ $name }” אינו יכול להכיל שבירות שורה או טאבים.
manage-custom-headers-value-too-long = הערך של “{ $name }” ארוך מ-{ $limit } תווים.
manage-custom-headers-too-many = להודעה יכולות להיות לכל היותר { $limit } כותרות מותאמות אישית.
manage-custom-headers-line-without-colon = “{ $line }” דורשת נקודתיים בין שם הכותרת לערך שלה.

manage-connection-this-connection-cant-send-messages-that = החיבור הזה אינו יכול לשלוח הודעות בדרך הזו.
manage-connection-the-server-cant-authorize-urls-no = השרת אינו יכול לאשר כתובות URL (אין URLAUTH).
manage-connection-this-build-cant-read-the-servers = הגרסה הזו אינה יכולה לקרוא את אישורי ה-URL של השרת.
manage-connection-the-server-didnt-authorize-the-url = השרת לא אישר את ה-URL.
manage-connection-the-server-has-no-folder-and = בשרת אין תיקיית { $label } והוא לא יצר אחת.
manage-connection-this-account-doesnt-have-permission-to = לחשבון הזה אין הרשאה { $what } ב-“{ $label }” (השרת נותן לו “{ $rights }”, בלי “{ $missing }”). פנו לבעלים או למנהל של תיבת הדואר.
manage-connection-can-only-be-read-on-the = “{ $folder }” ניתנת לקריאה בלבד בשרת, ולכן Picacho אינו יכול { $what } שם. ייתכן שאפליקציית דואר אחרת או הגדרות השרת מחזיקות בה.
manage-connection-other-messages-in-this-folder-are = הודעות אחרות בתיקייה הזו כבר מסומנות למחיקה, והשרת הזה אינו יכול להסיר רק חלק (אין UIDPLUS). הסירו או בטלו את הסימון שלהן קודם באפליקציית דואר אחרת.
manage-connection-cached-message-identity-is-invalid-refresh = זהות ההודעה השמורה אינה תקינה. רעננו את תיבת הדואר הזו.
manage-connection-the-server-reset-this-mailboxs-message = השרת איפס את זהויות ההודעות של תיבת הדואר הזו. רעננו לפני פתיחה או שינוי של ההודעה הזו.
manage-connection-the-mailbox-is-full-the-servers = תיבת הדואר מלאה: מכסת האחסון של השרת נוצלה. מחקו או העבירו דואר לארכיון כדי לפנות מקום.
manage-connection-remove-messages = להסיר הודעות
manage-connection-message-from-your-mail-server = הודעה משרת הדואר שלכם

manage-contacts-the-contacts-servers-password-is-missing = הסיסמה של שרת אנשי הקשר חסרה. הגדירו אותו מחדש.
manage-contacts-only-jmap-accounts-keep-contacts-this = רק חשבונות JMAP שומרים אנשי קשר בדרך הזו.
manage-contacts-the-account-your-contacts-come-from = החשבון שאנשי הקשר שלכם מגיעים ממנו הוסר. הגדירו אנשי קשר מחדש.
manage-contacts-give-the-address-book-a-name = תנו שם לפנקס הכתובות.
manage-contacts-set-up-a-contacts-server-in = הגדירו קודם שרת אנשי קשר בהגדרות ← אנשי קשר.
manage-contacts-no-contacts-server-is-set-up = לא הוגדר שרת אנשי קשר.
manage-contacts-this-servers-contacts-are-all-read = כל אנשי הקשר של השרת הזה כבר נקראו.
manage-contacts-google-directory-workspace-only = רק לחשבון Google Workspace יש ספרייה לחיפוש; כל אנשי הקשר של חשבון Google אישי כבר נקראו.
manage-contacts-not-a-jmap-address-book = זה אינו פנקס כתובות JMAP.
manage-contacts-give-the-contact-a-name-or = תנו לאיש הקשר שם או כתובת דואר אלקטרוני.
manage-contacts-isnt-a-valid-email-address = “{ $email }” אינה כתובת דואר אלקטרוני תקינה.
manage-contacts-is-too-large-to-be-an = { $path } גדול מדי להיות פנקס כתובות.
manage-contacts-no-contacts-were-found-in-that = לא נמצאו אנשי קשר בקובץ הזה.
manage-contacts-merge-choose-two-or-more = בחרו שני אנשי קשר או יותר למיזוג.

manage-crl-files-that-isnt-a-certificate-revocation-list = זו אינה רשימת שלילת תעודות (‎.crl או ‎.pem).
manage-crl-files-theres-no-such-revocation-list = אין רשימת שלילה כזו.
manage-crl-files-its-issuers-certificate-isnt-here = { $who }: התעודה של המנפיק שלה אינה כאן
manage-crl-files-revoked-s-certificate-has-been-revoked = נשללה: התעודה של { $who } נשללה.
manage-crl-files-revocation-couldnt-be-checked = לא ניתן היה לבדוק שלילה ({ $reasons }).
manage-crl-files-not-revoked-checked-with-the-certificates = לא נשללה: נבדקה מול המנפיק של התעודה.

manage-crl-files-no-revocation-published = השלילה לא נבדקת עבור { $who }: לפי התעודה, המנפיק שלה לא מפרסם אותה.

manage-crypto-these-key-settings-are-not-allowed = הגדרות המפתח האלה אינן מותרות.
manage-crypto-the-password-slot-has-no-key = למשבצת הסיסמה אין הגדרות מפתח.
manage-crypto-bad-salt = מלח (salt) לא תקין.
manage-crypto-check-the-recovery-key-it-has = בדקו את מפתח השחזור. יש בו 56 אותיות ומספרים.
manage-crypto-a-mail-key-could-not-be = לא ניתן היה לקרוא מפתח דואר.
manage-crypto-a-mail-keys-public-half-could = לא ניתן היה לקרוא את החצי הציבורי של מפתח דואר.
manage-crypto-a-mail-key-does-not-match = מפתח דואר אינו תואם למפתח הציבורי שלו.
manage-crypto-this-message-is-too-large-to = ההודעה הזו גדולה מדי לפתיחה.
manage-crypto-this-mail-is-encrypted-enter-your = הדואר הזה מוצפן. הזינו את סיסמת Pinal שלכם כדי לקרוא אותו במכשיר הזה.
manage-crypto-that-does-not-unlock-your-mail = זה אינו פותח את הדואר שלכם. אם שיניתם לאחרונה את סיסמת Pinal, השתמשו בסיסמה הקודמת או במפתח השחזור שלכם.

manage-dav-accounts-the-mail-account-your-calendars-or = חשבון הדואר שהיומנים או אנשי הקשר שלכם משתמשים בו הוסר. בחרו אחר בהגדרות.
manage-dav-accounts-this-accounts-provider-doesnt-offer-calendars = הספק של החשבון הזה אינו מציע יומנים לאפליקציות אחרות.
manage-dav-accounts-this-accounts-provider-doesnt-offer-contacts = הספק של החשבון הזה אינו מציע אנשי קשר לאפליקציות אחרות.
manage-dav-accounts-this-accounts-address-has-no-domain = לכתובת החשבון הזה אין דומיין שאפשר למצוא לפיו שרת.

manage-detach-this-message-has-no-attachments = להודעה הזו אין קבצים מצורפים.
manage-detach-inside-a-language-version = אי אפשר להסיר קבצים שנמצאים בתוך אחת משפות ההודעה.
manage-detach-message-changed = ההודעה השתנתה. פתחו אותה שוב ובחרו את הקבצים מחדש.
manage-detach-saved-copy-differs = העותק שנשמר אינו תואם לקובץ המצורף.
manage-saving-file-appeared = “{ $path }” לא היה שם כשבחרתם אותו, ועכשיו הוא שם. בחרו שם אחר.
manage-saving-file-changed = “{ $path }” השתנה מאז שבחרתם להחליף אותו. בחרו שם אחר.
manage-detach-the-copy-wasnt-kept-whole = העותק בלי הקבצים המצורפים לא נשמר בשלמותו, ולכן דבר לא הוסר.
manage-detach-the-copy-is-left-beside = נוסף עותק בלי הקבצים המצורפים, אבל הוא לא שלם. המקור נשאר; מחקו את העותק בעצמכם.
manage-detach-copy-differs = העותק שבשרת אינו מה שנשלח.
manage-detach-copy-not-found = העותק בלי הקבצים המצורפים לא נמצא בשרת, ולכן המקור נשאר.
manage-detach-service-wouldnt-keep-it-whole = { $service } לא ישמור את ההודעה הזו בשלמותה בלי הקבצים המצורפים, ולכן אי אפשר להסיר אותם.
manage-detach-move-it-out-of-trash = הוציאו את ההודעה הזו מהאשפה כדי להסיר את הקבצים המצורפים שלה.
manage-detach-drafts-attachments-are-changed-in-the = הקבצים המצורפים של טיוטה משתנים בכלי הכתיבה. פתחו את הטיוטה כדי להסיר אותם.
manage-detach-this-message-is-too-large-to = ההודעה הזו גדולה מדי (מעל 200 MB) כדי ש-Picacho יכתוב אותה מחדש בלי הקבצים המצורפים שלה.
manage-detach-attachments-cant-be-removed-from-encrypted = אי אפשר להסיר קבצים מצורפים מהודעה מוצפנת: הם אטומים בתוך ההצפנה שלה, והוצאתם משמעה להשאיר את ההודעה מפוענחת.
manage-detach-choose-a-folder-for-several-attachments = בחרו תיקייה שאליה לנתק כמה קבצים מצורפים.
manage-detach-the-folder-isnt-there = התיקייה שנבחרה כבר אינה שם. בחרו אחרת.
manage-detach-couldnt-save-nothing-was-removed = לא ניתן היה לשמור את “{ $name }”, ולכן דבר לא הוסר מההודעה.
manage-detach-remove-attachments = להסיר קבצים מצורפים
manage-detach-the-server-kept-the-original-message = השרת שמר את ההודעה המקורית במקום את העותק ללא הקבצים המצורפים, ולכן דבר לא הוסר.
manage-detach-the-copy-without-attachments-was-added = העותק ללא הקבצים המצורפים נוסף, אבל לא ניתן היה להסיר את המקור: שניהם בשרת כעת. מחקו את המקור בעצמכם.
manage-detach-this-message-isnt-from-this-account = ההודעה הזו אינה מהחשבון הזה. בדקו את החשבון ונסו שוב.

manage-extras-the-sender-didnt-ask-for-a = השולח לא ביקש אישור קריאה.
manage-extras-the-read-receipts-address-isnt-valid = כתובת אישור הקריאה “{ $to }” אינה תקינה.
manage-extras-message-belongs-to-another-account = ההודעה שייכת לחשבון אחר
manage-extras-this-account-has-no-domain = לכתובת החשבון הזה אין דומיין.
manage-extras-this-message-is-too-large-to = ההודעה הזו גדולה מדי להעברה שלמה. העבירו אותה בתוך הטקסט, עם הקבצים המצורפים שלה.
manage-extras-this-message-couldnt-be-decrypted-to = לא ניתן היה לפענח את ההודעה הזו, ולכן אי אפשר לערוך אותה כהודעה חדשה.
manage-extras-this-mail-service-doesnt-offer-server = שירות הדואר הזה אינו מציע מסנני שרת (ManageSieve).
manage-extras-this-server-runs-no-sieve-scripts = המסננים של החשבון הזה אינם סקריפטי Sieve, ולכן אי אפשר לכתוב אותם ביד.
manage-extras-only-imap-mailboxes-have-access-lists = רק לתיבות דואר IMAP יש כאן רשימות גישה.
manage-extras-this-server-doesnt-share-mailboxes-no = השרת הזה אינו משתף תיבות דואר (אין ACL).

manage-mailbox-acl-name-someone = הקלידו את שם האדם או הקבוצה לשיתוף.

manage-mailbox-acl-name-too-long = השם הזה ארוך מדי (לכל היותר { $most } תווים).
manage-mailbox-acl-name-has-control-characters = בשם הזה יש תווים שאי אפשר לשלוח לשרת.
manage-mailbox-acl-not-a-server-folder = תיבת הדואר הזו אינה תיקייה בשרת, ולכן אי אפשר לשתף אותה.

manage-forwarding-proton-aliases-use-the-accounts-sign-in = הכינויים של Proton (כינויי hide-my-email, ששמורים ב-Proton Pass) משתמשים בכניסה של חשבון Proton עצמו: בלי מפתח API.
manage-forwarding-proton-address = כתובת Proton
manage-forwarding-premium-address = כתובת פרימיום
manage-forwarding-external-address = כתובת חיצונית
manage-forwarding-proton-aliases-need-a-proton-account = { $email } אינו מחובר ל-Proton ישירות, ולכן אי אפשר להציג כאן את כינויי ה-Proton שלו.
manage-forwarding-reading-the-aliass-activity-failed = קריאת הפעילות של הכינוי נכשלה
manage-forwarding-is-turned-off-at-turn-it = { $email } כבוי ב-{ $label }. הפעילו אותו בהגדרות ההעברה, או בחרו כתובת אחרת ב"מאת".
manage-forwarding-is-not-an-email-address = { $alias } אינה כתובת דואר אלקטרוני
manage-forwarding-is-not-an-email-address-2 = { $recipient } אינה כתובת דואר אלקטרוני
manage-forwarding-mailboxes = תיבות דואר
manage-forwarding-recipients = נמענים
manage-forwarding-make-an-api-key-in-simplelogin = צרו מפתח API ב-SimpleLogin תחת API Keys.
manage-forwarding-make-an-api-access-token-in = צרו אסימון גישה ל-API ב-addy.io תחת Settings, API.
manage-forwarding-copy-the-api-key-from-the = העתיקו את מפתח ה-API מתחתית ההגדרות של Firefox Relay.
manage-forwarding-your-domain = הדומיין שלכם
manage-forwarding-your-subdomain = תת-הדומיין שלכם
manage-forwarding-premium = פרימיום
manage-forwarding-free = חינמי
manage-forwarding-random-words = מילים אקראיות
manage-forwarding-random-characters = תווים אקראיים
manage-forwarding-no-longer-exists-at = { $email } כבר אינו קיים ב-{ $service }.
manage-forwarding-is-no-longer-an-alias-picacho = { $email } כבר אינו כינוי ש-Picacho יכול לשלוח בתור.

manage-jmap-this-account-has-no-folder = לחשבון הזה אין תיקיית { $label }.
manage-jmap-the-folder-no-longer-exists-on = התיקייה “{ $name }” כבר אינה קיימת בשרת.
manage-jmap-mail-cant-be-moved-to = אי אפשר להעביר דואר אל { $label }.
manage-jmap-only-jmap-accounts-are-shared-this = רק חשבונות JMAP משותפים בדרך הזו.
manage-jmap-only-a-jmap-accounts-own-sign = רק לכניסה של חשבון JMAP עצמו יש חשבונות משותפים איתו.
manage-jmap-this-shared-account-is-already-added = החשבון המשותף הזה כבר נוסף.
manage-jmap-this-message-isnt-from-this-jmap = ההודעה הזו אינה מחשבון ה-JMAP הזה.
manage-jmap-add-at-least-one-recipient = הוסיפו לפחות נמען אחד.
manage-jmap-the-server-has-no-sending-identity = לשרת אין זהות שליחה עבור { $from }. הוסיפו אותה בהגדרות שירות הדואר שלכם.
manage-jmap-the-message-has-no-sender = להודעה אין שולח.
manage-jmap-the-message-went-to-its-other = ההודעה נשלחה לנמענים האחרים שלה, אבל לא אל { $address }.
manage-jmap-only-jmap-servers-hold-messages-this = רק שרתי JMAP מחזיקים הודעות בדרך הזו.
manage-jmap-only-jmap-servers-keep-threads = רק שרתי JMAP שומרים שרשורים.
manage-jmap-only-jmap-servers-report-this = רק שרתי JMAP מדווחים על כך.
manage-jmap-only-jmap-servers-keep-identities = רק שרתי JMAP שומרים זהויות.
manage-jmap-this-message-has-no-conversation-on = להודעה הזו אין שיחה בשרת.
manage-jmap-only-jmap-accounts-copy-between-themselves = רק חשבונות JMAP מעתיקים ביניהם בשרת.
manage-jmap-these-accounts-dont-share-a-sign = החשבונות האלה אינם חולקים כניסה, ולכן השרת אינו יכול להעתיק ביניהם.
manage-jmap-the-account-to-copy-from-isnt = החשבון שמעתיקים ממנו אינו ידוע.
manage-jmap-attachment-not-found = הקובץ המצורף לא נמצא
manage-jmap-enter-a-folder-name-without = הזינו שם תיקייה בלי “/”.
manage-jmap-only-jmap-folders-are-moved-this = רק תיקיות JMAP ו-Tuta מועברות בדרך הזו.
manage-jmap-a-folder-cant-go-inside-itself = תיקייה אינה יכולה להיכנס לתוך עצמה.
manage-jmap-you-may-not-make-folders-inside = אסור לכם ליצור תיקיות בתוך “{ $folder }”.
manage-jmap-only-jmap-folders-are-subscribed-to = רק לתיקיות IMAP ו-JMAP נרשמים בדרך הזו.
manage-jmap-only-jmap-folders-are-listed-this = רק תיקיות IMAP ו-JMAP מוצגות ברשימה בדרך הזו.
manage-jmap-this-jmap-server-has-no-server = לשרת ה-JMAP הזה אין מסנני שרת, רק תשובת היעדרות.
manage-jmap-this-jmap-server-doesnt-offer-server = שרת ה-JMAP הזה אינו מציע מסנני שרת (JMAP for Sieve Scripts).

manage-large-invalid-download-folder = תיקיית הורדה לא תקינה
manage-large-this-message-is-larger-than-picacho = ההודעה הזו גדולה ממה ש-Picacho מוריד בשלמותו.
manage-large-message-no-longer-exists-on-the = ההודעה כבר אינה קיימת בשרת
manage-large-this-attachment-is-larger-than-picacho = הקובץ המצורף הזה גדול ממה ש-Picacho מוריד (1 GB).
manage-large-invalid-imap-section = מקטע IMAP לא תקין
manage-large-the-message-no-longer-exists-on = ההודעה כבר אינה קיימת בשרת
manage-large-this-attachment-is-too-large = הקובץ המצורף הזה גדול מדי.
manage-large-the-attachments-encoding-is-damaged = הקידוד של הקובץ המצורף פגום

manage-local-ai-the-downloaded-model-isnt-the-published = המודל שהורד אינו זה שפורסם, ולכן הוא לא הותקן.
manage-local-ai-the-isnt-published-yet-and-isnt = ה-{ $model } עדיין לא פורסם, ו-{ $path } אינו שם כדי להתקין ממנו (אמנו אותו באמצעות models/{ $id }/train.py)
manage-local-ai-isnt-installed = { $label } אינו מותקן.
manage-local-ai-the-model-has-no-threshold = למודל אין סף
manage-local-ai-couldnt-delete = לא ניתן למחוק את { $path }
manage-local-ai-couldnt-delete-2 = לא ניתן למחוק את { $dir }
manage-local-ai-the-model-wont-load = ה-{ $model } אינו נטען: הקובץ אינו מודל ש-Picacho מריץ. מחקו אותו והורידו אותו שוב.

manage-local-ai-replies-the-reply-model-has-outputs-but = למודל התשובות יש { $classes } פלטים, אבל צפויות { $count } תשובות
manage-local-ai-categories-the-model-has-outputs-but = למודל קטגוריות הדואר הנכנס יש { $classes } פלטים, אבל צפויות { $count } קטגוריות

manage-local-ai-runtime-couldnt-read = לא ניתן לקרוא את { $path }
manage-local-ai-runtime-not-a-picacho-model = זה אינו מודל של Picacho
manage-local-ai-runtime-the-models-dimensions-are-out-of = ממדי המודל מחוץ לטווח
manage-local-ai-runtime-the-model-file-is-incomplete = קובץ המודל אינו שלם
manage-local-ai-runtime-the-model-has-invalid-weights = למודל יש משקלות לא תקינים
manage-local-ai-runtime-not-a-picacho-tagger-model = זה אינו מודל תיוג של Picacho

manage-model-enter-a-valid-email-address = הזינו כתובת דואר אלקטרוני תקינה.
manage-model-enter-a-name-without-line-breaks = הזינו שם בלי שבירות שורה.
manage-model-enter-a-valid-reply-to-address = הזינו כתובת Reply-To תקינה.
manage-model-enter-valid-automatic-cc-addresses = הזינו עד 20 כתובות עותק אוטומטי תקינות, מופרדות בפסיקים.
manage-model-enter-valid-automatic-bcc-addresses = הזינו עד 20 כתובות עותק מוסתר אוטומטי תקינות, מופרדות בפסיקים.
manage-model-enter-a-valid-outgoing-server-hostname = הזינו שם מארח תקין של השרת היוצא.
manage-model-ports-must-be-between-1-and = יציאות חייבות להיות בין 1 ל-65535.
manage-model-enter-a-sign-in-name-without = הזינו שם כניסה בלי שבירות שורה.
manage-model-enter-valid-incoming-and-smtp-server = הזינו שמות מארח תקינים של השרת הנכנס ושל שרת ה-SMTP.
manage-model-browser-sign-in-isnt-set-up = כניסה דרך הדפדפן אינה מוגדרת עבור { $label } בגרסה הזו.
manage-model-oauth-is-available-for-pinal-mail = OAuth זמין עבור Pinal Mail, Gmail, Outlook, שרתי JMAP, ושרתי IMAP, POP3 ו-Exchange עם כניסה של ארגון.
manage-model-single-sign-on-needs-browser-sign = כניסה יחידה דורשת כניסה דרך הדפדפן.
manage-model-the-gmail-api-and-microsoft-graph = ה-Gmail API ו-Microsoft Graph מיועדים לחשבונות Gmail ו-Outlook עם כניסה דרך הדפדפן.
manage-model-single-sign-on-is-for-imap = כניסה יחידה מיועדת לחשבונות IMAP, POP3 ו-Exchange Server.
manage-model-enter-the-exchange-server-to-sign-in = הזינו את שרת Exchange כדי להיכנס עם הארגון שלכם: הכניסה מיועדת לאותו שרת.
manage-model-choose-kerberos-or-single-sign-on = בחרו Kerberos או כניסה יחידה, לא את שניהם.
manage-model-enter-the-sign-in-services-address = הזינו את כתובת שירות הכניסה (כתובת ה-issuer שלו).
manage-model-the-sign-in-services-address-must = כתובת שירות הכניסה חייבת להתחיל ב-https://‎.
manage-model-the-sign-in-scopes-cant-contain = היקפי הכניסה אינם יכולים להכיל שבירות שורה.
manage-model-starttls-is-only-used-for-imap = STARTTLS משמש רק ל-IMAP ול-POP3.
manage-model-the-sign-in-name-cant-contain = שם הכניסה אינו יכול להכיל שבירות שורה.
manage-model-kerberos-sign-in-is-for-imap = כניסה באמצעות Kerberos מיועדת לחשבונות IMAP ו-POP3.
manage-model-kerberos-sign-in-isnt-available-on = כניסה באמצעות Kerberos אינה זמינה בטלפונים ובטאבלטים.
manage-model-basic-sign-in-is-for-exchange = כניסת Basic מיועדת לחשבונות Exchange שנכנסים עם סיסמה.
manage-model-other = אחר
manage-model-api-token = אסימון API
manage-model-app-password = סיסמת אפליקציה
manage-model-app-password-2 = סיסמת אפליקציה
manage-model-app-specific-password = סיסמה ייעודית לאפליקציה
manage-model-bridge-password = סיסמת Bridge
manage-model-proton-password = סיסמת Proton
manage-model-password = סיסמה
manage-model-this-copy-of-picacho-was-built = העותק הזה של Picacho נבנה בלי כניסה באמצעות Google, ולכן סיסמת אפליקציה היא הדרך היחידה לחבר את Gmail.
manage-model-this-copy-of-picacho-was-built-2 = העותק הזה של Picacho נבנה בלי כניסה באמצעות Microsoft, ולכן סיסמת אפליקציה היא הדרך היחידה לחבר את Outlook.
manage-model-turn-on-2-step-verification-in = הפעילו אימות דו-שלבי בחשבון Google שלכם, ואז צרו סיסמת אפליקציה והדביקו אותה כאן. רווחים מתעלמים.
manage-model-icloud-needs-an-app-specific-password = iCloud דורש סיסמה ייעודית לאפליקציה, שנוצרת בחשבון Apple שלכם.
manage-model-picacho-talks-to-fastmail-over-jmap = Picacho מדבר עם Fastmail דרך JMAP. צרו אסימון API עם גישה לדואר (ולשליחה ולמסננים, כדי להשתמש בהם כאן), ואז הדביקו אותו כאן.
manage-model-turn-on-imap-in-zoho-mail = הפעילו IMAP בהגדרות Zoho Mail, ואז צרו סיסמת אפליקציה.
manage-model-open-proton-mail-bridge-choose-your = פתחו את Proton Mail Bridge, בחרו את החשבון שלכם והעתיקו את סיסמת תיבת הדואר שלו. Bridge חייב לפעול, והתעודה שלו מהימנה.
manage-model-picacho-signs-in-to-proton-directly = Picacho נכנס ל-Proton ישירות; Proton Mail Bridge אינו נדרש. הדואר מפוענח במכשיר הזה עם המפתחות שלכם, שלעולם אינם עוזבים אותו.
manage-model-turn-on-two-step-verification-in = הפעילו אימות דו-שלבי בחשבון Microsoft שלכם, ואז צרו סיסמת אפליקציה והדביקו אותה כאן. חשבונות עבודה ולימודים יכולים להשתמש בכזו רק אם המנהל שלהם מתיר זאת.
manage-model-inbox = דואר נכנס
manage-model-starred = מסומנות בכוכב
manage-model-sent = נשלח
manage-model-drafts = טיוטות
manage-model-archive = ארכיון
manage-model-spam = ספאם
manage-model-trash = אשפה
manage-model-folder = תיקייה
manage-model-all-mail = כל הדואר

manage-openpgp-the-openpgp-keyring-couldnt-be-read = לא ניתן היה לקרוא את מחזיק מפתחות OpenPGP.
manage-openpgp-paste-or-choose-an-armored-openpgp = הדביקו או בחרו מפתח OpenPGP משוריין.
manage-openpgp-that-secret-key-couldnt-be-read = לא ניתן היה לקרוא את המפתח הסודי הזה.
manage-openpgp-that-keys-signatures-dont-check-out = החתימות של המפתח הזה אינן מתאמתות.
manage-openpgp-that-public-key-couldnt-be-read = לא ניתן היה לקרוא את המפתח הציבורי הזה.
manage-openpgp-no-openpgp-keys-were-found-keys = לא נמצאו מפתחות OpenPGP. מפתחות מתחילים ב-----BEGIN PGP PUBLIC KEY BLOCK----- או ב-----BEGIN PGP PRIVATE KEY BLOCK-----.
manage-openpgp-no-usable-key-for-was-found = לא נמצא מפתח שמיש עבור { $email }.
manage-openpgp-paste-the-whole-fingerprint = הדביקו את טביעת האצבע כולה ({ $count } תווים); אפשר לזייף מזהה מפתח קצר.
manage-openpgp-that-fingerprint-doesnt-match-this-key = טביעת האצבע הזו אינה תואמת למפתח הזה. אל תשתמשו במפתח עד שתדעו מדוע: ייתכן שהוא לא שלהם.
manage-openpgp-this-key-has-a-passphrase-enter = למפתח הזה יש ביטוי סיסמה. הזינו אותו כדי לייבא את המפתח.
manage-openpgp-the-passphrase-is-wrong = ביטוי הסיסמה שגוי.
manage-openpgp-the-key-couldnt-be-unlocked = לא ניתן היה לפתוח את נעילת המפתח.
manage-openpgp-a-subkey-couldnt-be-unlocked = לא ניתן היה לפתוח את נעילת תת-מפתח.
manage-openpgp-theres-no-openpgp-key-of-yours = אין מפתח OpenPGP שלכם עבור { $from }. ייבאו אחד בהגדרות ← הצפנה, או כבו את החתימה.
manage-openpgp-v5-keys-dont-sign = רק GnuPG יכול לבדוק חתימה של מפתח גרסה 5 שלכם. כבו את החתימה, או השתמשו במפתח אחר.
manage-openpgp-v5-keys-arent-changed = ‏Picacho לא יכול לשנות מפתחות גרסה 5. השתמשו ב-GnuPG.
manage-openpgp-v5-keys-arent-published = מפתחות גרסה 5 לא מתפרסמים: מעט יישומים מלבד GnuPG קוראים אותם.
manage-openpgp-key-version-unsupported = ‏Picacho לא יכול לקרוא מפתחות גרסה { $version }.
manage-openpgp-key-algorithm-unsupported = ‏Picacho לא יכול להשתמש במפתח הזה: אין תמיכה ב-{ $algorithm }.
manage-openpgp-your-key-doesnt-sign = מפתח ה-OpenPGP שלכם { $key } לא מיועד לחתימה. צרו או ייבאו אחר בהגדרות ← הצפנה, או כבו את החתימה.
manage-openpgp-theres-no-openpgp-key-for-import = אין מפתח OpenPGP עבור { $addresses }. ייבאו את שלהם בהגדרות ← הצפנה, או כבו את ההצפנה.
manage-openpgp-cant-be-encrypted = אי אפשר להצפין את זה: { $reasons }.
manage-openpgp-your-key-cant-be-encrypted-to = אי אפשר להצפין למפתח ה-OpenPGP שלכם עבור { $email }, ולכן לא תוכלו לקרוא את העותק בנשלחו. חדשו אותו או צרו אחר בהגדרות ← הצפנה, או כבו את ההצפנה.
manage-openpgp-inline-pgp-sends-plain-text-only = PGP בתוך הטקסט שולח טקסט פשוט בלבד. כבו את העיצוב, או עברו ל-PGP/MIME.
manage-openpgp-enter-the-address-the-key-is = הזינו את הכתובת שהמפתח מיועד לה.
manage-openpgp-the-key-couldnt-be-made = לא ניתן היה ליצור את המפתח.
manage-openpgp-this-isnt-an-autocrypt-setup-message = זו אינה הודעת הגדרה של Autocrypt.
manage-openpgp-enter-the-setup-codes-36-digits = הזינו את 36 ספרות קוד ההגדרה.
manage-openpgp-the-setup-message-cant-be-read = אי אפשר לקרוא את הודעת ההגדרה.
manage-openpgp-that-setup-code-doesnt-open-it = קוד ההגדרה הזה אינו פותח אותה.
manage-openpgp-warning-the-sender-inside-the-message = אזהרה: השולח שבתוך ההודעה ({ $protected }) אינו השולח המוצג ({ $outer }), ואין חתימה שמוכיחה זאת
manage-openpgp-not-signed = לא חתום
manage-openpgp-files-not-signed = אזהרה: החתימה אינה מכסה את הקבצים האלה, שכל אחד יכול היה להוסיף: { $files }
manage-openpgp-files-not-encrypted = אזהרה: הקבצים האלה לא הוצפנו עם ההודעה, וכל אחד יכול היה להוסיף אותם: { $files }
manage-openpgp-an-unnamed-file = קובץ ללא שם
manage-openpgp-signed-by = חתום על ידי { $who }
manage-openpgp-signed-by-who-isnt-the-sender = חתום על ידי { $who }, שאינו השולח המוצג
manage-openpgp-signed-by-unconfirmed-key = חתום על ידי { $who }, עם מפתח שהגיע רק בדואר שלו ולא נבדק
manage-openpgp-signed-by-a-key-you-havent = חתום, על ידי מפתח שלא ייבאתם
manage-openpgp-the-signature-doesnt-match-the-message = החתימה אינה תואמת: ייתכן שההודעה שונתה

manage-openpgp-keys-the-revocation-couldnt-be-made = לא ניתן היה ליצור את השלילה.
manage-openpgp-keys-a-self-signature-on-the-key = אי אפשר לקרוא חתימה עצמית על המפתח.
manage-openpgp-keys-choose-a-time-between-a-second = בחרו זמן בין שנייה ל-136 שנים לאחר יצירת המפתח.
manage-openpgp-keys-the-key-couldnt-be-re-signed = לא ניתן היה לחתום מחדש על המפתח.
manage-openpgp-keys-this-key-has-no-self-signature = למפתח הזה אין חתימה עצמית שאפשר לקבוע עליה תפוגה.
manage-openpgp-keys-that-isnt-one-of-your-keys = זה אינו אחד מהמפתחות שלכם.

manage-organize-from = מאת
manage-organize-to-or-cc = אל או עותק
manage-organize-subject = נושא
manage-organize-anywhere = בכל מקום
manage-organize-mark-as-read = סימון כנקרא
manage-organize-star = כוכב
manage-organize-archive = ארכיון
manage-organize-move-to-spam = העברה לספאם
manage-organize-move-to-trash = העברה לאשפה
manage-organize-move-to = העברה אל “{ $folder }”
manage-organize-label = תווית “{ $label }”

manage-parcels-order = הזמנה { $order }
manage-parcels-ordered = הוזמנה
manage-parcels-shipped = נשלחה
manage-parcels-in-transit = בדרך
manage-parcels-out-for-delivery = יצאה לחלוקה
manage-parcels-ready-for-pickup = מוכנה לאיסוף
manage-parcels-delivered = נמסרה
manage-parcels-delayed-or-a-problem = מתעכבת או בעיה
manage-parcels-returned = הוחזרה
manage-parcels-cancelled = בוטלה

manage-parcels-summary-probably-delivered = כנראה נמסרה

manage-proton-the-proton-account-its-aliases-come = חשבון Proton שהכינויים האלה מגיעים ממנו כבר אינו ב-Picacho.
manage-proton-choose-one-of-the-accounts-folders = בחרו אחת מהתיקיות של החשבון.
manage-proton-the-folder-no-longer-exists-at = התיקייה “{ $name }” כבר אינה קיימת ב-Proton.
manage-proton-enter-your-proton-password = הזינו את סיסמת Proton שלכם.
manage-proton-sign-in-cancelled = הכניסה בוטלה.
manage-proton-this-sign-in-has-ended-start = הכניסה הזו הסתיימה. התחילו שוב עם הסיסמה שלכם.
manage-proton-that-proton-account-doesnt-have-sign = בחשבון Proton הזה אין את { $email }. היכנסו לחשבון ששייך לו.
manage-proton-is-already-added = { $email } כבר נוסף.
manage-proton-this-message-isnt-from-proton = ההודעה הזו אינה מ-Proton.
manage-proton-message-exceeds-the-download-limit = ההודעה חורגת ממגבלת ההורדה.
manage-proton-proton-doesnt-move-mail-to = Proton אינו מעביר דואר אל { $label }.
manage-proton-a-draft-at-proton-is-too = טיוטה ב-Proton גדולה מדי לפתיחה כאן.
manage-proton-add-at-least-one-recipient = הוסיפו לפחות נמען אחד.

manage-remote-search-pop3-servers-cant-search-only-mail = שרתי POP3 אינם יכולים לחפש; החיפוש מתבצע רק בדואר שבמכשיר הזה.
manage-remote-search-drafts-are-searched-on-this-computer = החיפוש בטיוטות מתבצע במכשיר הזה.
manage-remote-search-type-something-to-search-for = הקלידו משהו לחיפוש.

manage-smime-the-s-mime-certificates-couldnt-be = לא ניתן היה לקרוא את תעודות ה-S/MIME.
manage-smime-that-isnt-a-pkcs-12-file = זה אינו קובץ PKCS#12 (‎.p12 או ‎.pfx).
manage-smime-the-password-is-wrong-or-the = הסיסמה שגויה, או שהקובץ פגום.
manage-smime-the-file-has-no-certificate = בקובץ אין תעודה.
manage-smime-the-file-has-no-private-key = בקובץ אין מפתח פרטי.
manage-smime-the-files-key-doesnt-belong-to = המפתח שבקובץ אינו שייך לתעודה שלו.
manage-smime-the-certificate-names-no-email-address = התעודה אינה מציינת כתובת דואר אלקטרוני.
manage-smime-that-isnt-a-certificate-pem-crt = זו אינה תעודה (‎.pem, ‎.crt או ‎.cer).
manage-smime-theres-no-s-mime-certificate-of = אין תעודת S/MIME שלכם עבור { $from }. ייבאו אחת בהגדרות ← הצפנה, או כבו את החתימה.
manage-smime-theres-no-s-mime-certificate-for = אין תעודת S/MIME עבור { $addresses }. הם צריכים לשלוח לכם קודם דואר חתום, או שאפשר לייבא את שלהם בהגדרות ← הצפנה.
manage-smime-the-message-couldnt-be-encrypted-with = לא ניתן היה להצפין את ההודעה באמצעות S/MIME.
manage-smime-a-revocation-lists-path-cant-be = לא ניתן לקרוא את הנתיב של רשימת שלילה: { $file }
manage-smime-isnt-a-revocation-list-pem = { $file } אינו רשימת שלילה (PEM).
manage-smime-the-signers-certificate-names-no-address = התעודה של החותם אינה מציינת כתובת.
manage-smime-not-signed = לא חתום
manage-smime-signed-by-s-mime = חתום על ידי { $who } (S/MIME)
manage-smime-signed-by-s-mime-with-a = חתום על ידי { $who } (S/MIME), עם תעודה שאף רשות מהימנה אינה ערבה לה

manage-smime-signed-by-s-mime-weak-key = חתום על ידי { $who } (S/MIME), עם מפתח קצר מכדי לסמוך עליו

manage-smime-signed-by-s-mime-on-behalf = חתום על ידי { $who } (S/MIME), ששלח אותה בשם השולח המוצג

manage-smime-signed-by-s-mime-on-behalf-untrusted = חתום על ידי { $who } (S/MIME), ששלח אותה בשם השולח המוצג, עם תעודה שאף רשות מהימנה אינה ערבה לה
manage-smime-signed-by-s-mime-who-isnt = חתום על ידי { $who } (S/MIME), שאינו השולח המוצג
manage-smime-signed-by-s-mime-whose-certificate = חתום על ידי { $who } (S/MIME), שהתעודה שלו נשללה
manage-smime-signed-with-s-mime-by-a = חתום ב-S/MIME, על ידי תעודה שההודעה אינה כוללת: לא ניתן היה לבדוק
manage-smime-the-s-mime-signature-doesnt-match = חתימת ה-S/MIME אינה תואמת: ייתכן שההודעה שונתה
manage-smime-an-unknown-signer = חותם לא ידוע

manage-smime-revocation-isnt-a-valid-address = { $url } אינה כתובת תקינה.
manage-smime-revocation-revocation-is-fetched-over-http-only = שלילה נמשכת רק דרך HTTP, לא { $scheme }.
manage-smime-revocation-names-no-server = { $url } אינה מציינת שרת.
manage-smime-revocation-is-on-a-local-network = { $url } נמצאת ברשת מקומית.
manage-smime-revocation-the-revocation-servers-answer-is-too = התשובה של שרת השלילה גדולה מדי.
manage-smime-revocation-answered = { $url } השיב { $status }.
manage-smime-revocation-couldnt-fetch = לא ניתן למשוך את { $url }.
manage-smime-revocation-couldnt-ask = לא ניתן לשאול את { $url }.
manage-smime-revocation-the-revocation-servers-answer-isnt-a = התשובה של שרת השלילה אינה רשימת שלילה.
manage-smime-revocation-its-certificate-names-no-revocation-list = התעודה שלו אינה מציינת רשימת שלילה.
manage-smime-revocation-its-revocation-list-hasnt-been-fetched = רשימת השלילה שלו עדיין לא נמשכה.
manage-smime-revocation-no-revocation-list-could-be-fetched = לא ניתן היה למשוך אף רשימת שלילה.
manage-smime-revocation-gave-a-list-its-issuer-didnt = { $url } נתן רשימה שהמנפיק שלה לא חתם עליה, או רשימה מיושנת.

manage-smime-revocation-list-doesnt-apply = { $url } נתן רשימה שאינה מכסה את התעודה הזו: { $why }
manage-smime-revocation-list-unreadable = לא ניתן היה לקרוא אותה
manage-smime-revocation-list-indirect = היא מונפקת מטעם רשות אחרת
manage-smime-revocation-list-delta = היא מפרטת רק שינויים מאז רשימה אחרת
manage-smime-revocation-list-unsupported = יש בה מגבלה ש-Picacho אינו מבין
manage-smime-revocation-list-for-other-certificates = היא מיועדת לתעודות אחרות
manage-smime-revocation-list-only-some-reasons = { $url } נתן רשימה של תעודות שנשללו מסיבות מסוימות בלבד, שאינה מציינת את זו.
manage-smime-revocation-list-after-it-ended = { $url } נתן רשימה מאחרי תום התעודה, שאולי אינה כוללת אותה.
manage-smime-revocation-the-request-couldnt-be-made = לא ניתן היה לבצע את הבקשה
manage-smime-revocation-the-answer-isnt-an-ocsp-response = התשובה אינה תשובת OCSP
manage-smime-revocation-the-responder-couldnt-answer = המשיב לא הצליח לענות
manage-smime-revocation-the-answer-is-incomplete = התשובה אינה שלמה
manage-smime-revocation-the-answer-isnt-signed-by-the = התשובה אינה חתומה על ידי המנפיק של התעודה
manage-smime-revocation-the-answer-isnt-about-this-certificate = התשובה אינה על התעודה הזו
manage-smime-revocation-the-answer-is-out-of-date = התשובה מיושנת
manage-smime-revocation-answer-after-it-ended = התעודה הסתיימה, והתשובה אינה מגיעה עד אז
manage-smime-revocation-the-responder-doesnt-know-this-certificate = המשיב אינו מכיר את התעודה הזו

manage-follow-up-in-a-day = בעוד יום
manage-follow-up-in-days = בעוד { $count } ימים
manage-follow-up-in-a-week = בעוד שבוע
manage-follow-up-in-two-weeks = בעוד שבועיים
manage-follow-up-tomorrow = מחר
manage-follow-up-no-message-id = להודעה הזו אין Message-ID, ולכן אי אפשר לזהות תשובות אליה.
manage-follow-up-another-account = ההודעה שייכת לחשבון אחר
manage-follow-up-choose-a-time-in-the-future = בחרו זמן בעתיד.
manage-follow-up-already-replied = { $sender } כבר השיב/ה.
manage-follow-up-not-noted = לא נקבעה עבורה תזכורת: { $error }

manage-snooze-snoozing-needs-mail-kept-on-the = נודניק דורש דואר ששמור בשרת.
manage-snooze-choose-a-time-in-the-future = בחרו זמן בעתיד.
manage-snooze-choose-messages-to-snooze = בחרו הודעות להעברה לנודניק.
manage-snooze-message-belongs-to-another-account = ההודעה שייכת לחשבון אחר
manage-snooze-this-message-has-no-message-id = להודעה הזו אין Message-ID, ולכן אי אפשר היה למצוא אותה שוב כדי להעיר אותה.
manage-snooze-proton-didnt-keep-the-new-folder = Proton לא שמר את התיקייה החדשה.
manage-snooze-the-server-didnt-keep-the-new = השרת לא שמר את התיקייה החדשה.
manage-snooze-create-the-folder = ליצור את התיקייה “{ $label }”
manage-snooze-move-snoozed-mail-back = להחזיר דואר בנודניק

manage-status-waiting-for-your-browser = ממתין לדפדפן שלכם…
manage-status-signed-in-finishing-up = נכנסתם. מסיים…
manage-status-connecting-to-your-mailbox = מתחבר לתיבת הדואר שלכם…
manage-status-finish-protons-check-in-the-window = סיימו את הבדיקה של Proton בחלון שנפתח…
manage-status-cannot-access-saved-credentials = לא ניתן לקרוא את פרטי הכניסה השמורים
manage-status-sign-in-needs-attention = הכניסה דורשת תשומת לב
manage-status-proton-didnt-register-this-device-for = Proton לא רשם את המכשיר הזה להתראות דחיפה
manage-status-checking-mail = בודק דואר
manage-status-downloading-messages = מוריד הודעות
manage-status-opening-a-message = פותח הודעה
manage-status-updating-messages = מעדכן הודעות
manage-status-sending-mail = שולח דואר
manage-status-push-notifications = התראות דחיפה
manage-status-this-mailbox-gets-no-new-mail = תיבת הדואר הזו אינה מקבלת התראות על דואר חדש עד ש-Proton מקבל את המכשיר הזה: כשהתראות הדחיפה פועלות, בדיקות דואר חדש אינן מכריזות עליו. בחרו ניסיון חוזר, או כבו את התראות הדחיפה כדי שבדיקות יכריזו שוב על דואר חדש.
manage-status-your-draft-has-been-kept-check = הטיוטה שלכם נשמרה. בדקו את הכניסה, הנמענים והשרת היוצא, ואז שלחו שוב.
manage-status-the-server-is-limiting-how-much = השרת מגביל כמה החשבון הזה יכול להוריד, כמו ש-Gmail עושה לאחר שימוש כבד. בדיקות והורדות מושהות וממשיכות מעצמן; הדואר כאן ופתיחת הודעות עדיין עובדים.
manage-status-allow-picacho-to-access-your-system = אפשרו ל-Picacho להשתמש במחזיק המפתחות של המערכת, ואז בחרו ניסיון חוזר. אם פרטי הכניסה השמורים חסרים, היכנסו מחדש. הבדיקות מושהות עבור תיבת הדואר הזו.
manage-status-the-server-could-not-accept-your = השרת דחה את הכניסה שלכם. היכנסו מחדש או עדכנו את סיסמת האפליקציה. הבדיקות מושהות עבור תיבת הדואר הזו.
manage-status-check-your-connection-and-server-settings = בדקו את החיבור והגדרות השרת, ואז נסו שוב. הדואר כאן נשאר זמין לקריאה, והבדיקות ממשיכות לפי לוח הזמנים של תיבת הדואר הזו.
manage-status-todays-background-download-allowance = מכסת ההורדה ברקע של היום עבור החשבון הזה נוצלה; היא תחודש ב-{ $local }
manage-status-the-server-is-limiting-this-account = השרת מגביל את החשבון הזה; הסנכרון ברקע יתחדש ב-{ $local }

manage-store-couldnt-copy-the-local-database = לא ניתן היה להעתיק את מסד הנתונים המקומי
manage-store-couldnt-replace-the-local-database = לא ניתן היה להחליף את מסד הנתונים המקומי
manage-store-couldnt-open-the-local-database-again = לא ניתן היה לפתוח שוב את מסד הנתונים המקומי
manage-sealed-files-couldnt-encrypt-a-file = לא ניתן היה להצפין קובץ של טיוטה.
manage-sealed-files-an-encrypted-file-is-damaged = קובץ מוצפן של טיוטה פגום ואי אפשר לקרוא אותו.
manage-sealed-files-this-file-is-encrypted-with-a-key = הקובץ של הטיוטה הזו מוצפן במפתח של מסד הנתונים המקומי, שכבר אינו כאן.

manage-sealed-files-some-files-couldnt-follow =
    { $count ->
        [one] קובץ טיוטה אחד לא ניתן היה
       *[other] { $count } קובצי טיוטה לא ניתן היה
    } להמיר כדי שיעקבו אחר ההצפנה של מסד הנתונים המקומי. Picacho שומר את המפתח שהם צריכים וינסה שוב.
manage-sealed-files-couldnt-keep-track = לא ניתן היה לעקוב אחר המרת קובצי הטיוטות
manage-store-the-server-did-not-supply-a = השרת לא סיפק UIDVALIDITY תקין
manage-store-invalid-mailbox-snapshot = תמונת מצב של תיבת דואר לא תקינה
manage-store-couldnt-compact-the-mail-cache = לא ניתן היה לדחוס את מטמון הדואר
manage-store-invalid-mailbox-update = עדכון תיבת דואר לא תקין
manage-store-couldnt-save-this-setting = לא ניתן לשמור את ההגדרה הזו: { $why }
manage-store-couldnt-save-this-setting-the-cache = לא ניתן לשמור את ההגדרה הזו: המטמון נשאר עסוק
manage-store-a-saved-message-source-is-damaged = מקור הודעה שמור פגום
manage-store-a-saved-message-source-is-damaged-2 = מקור הודעה שמור פגום: הוא מתנפח מעבר ל-{ $limit } בייטים
manage-store-cannot-access-the-system-keychain = אין גישה למחזיק המפתחות של המערכת
manage-store-cannot-access-the-system-keychain-2 = אין גישה למחזיק המפתחות של המערכת: { $error }
manage-store-the-keychain-entry-is-missing-locked = רשומת מחזיק המפתחות חסרה, נעולה, או שהגישה נדחתה
manage-store-saved-credentials-could-not-be-read = לא ניתן היה לקרוא את פרטי הכניסה השמורים
manage-store-a-part-of-a-keychain-entry = חלק מרשומת מחזיק מפתחות חסר
manage-store-the-keychain-entry-is-locked-or = רשומת מחזיק המפתחות נעולה, או שהגישה נדחתה
manage-store-could-not-securely-save-to-the = לא ניתן היה לשמור במחזיק המפתחות של המערכת
manage-store-could-not-remove-a-keychain-entry = לא ניתן היה להסיר רשומה ממחזיק המפתחות
manage-store-could-not-securely-save-credentials-to = לא ניתן היה לשמור את פרטי הכניסה במחזיק המפתחות של המערכת

manage-subscriptions-the-senders-request-to-unsubscribe-couldnt = לא ניתן היה לאמת את בקשת השולח לביטול מנוי.
manage-subscriptions-the-senders-unsubscribe-address-isnt-valid = כתובת ביטול המנוי של השולח אינה תקינה.
manage-subscriptions-the-senders-unsubscribe-address-is-on = כתובת ביטול המנוי של השולח נמצאת ברשת מקומית.
manage-subscriptions-the-senders-redirect-had-no-address = להפניה של השולח לא הייתה כתובת.
manage-subscriptions-the-sender-redirected-the-request-to = השולח הפנה את הבקשה לכתובת שאינה HTTPS.
manage-subscriptions-the-sender-redirected-the-request-to-2 = השולח הפנה את הבקשה לכתובת ברשת מקומית.
manage-subscriptions-the-sender-refused-the-request = השולח סירב לבקשה ({ $status }).
manage-subscriptions-the-sender-redirected-the-request-too = השולח הפנה את הבקשה יותר מדי פעמים.

manage-summarize-turn-on-first = הפעילו קודם סיכומים.
manage-summarize-stopped = הסיכום נעצר.
manage-summarize-unavailable = דבר במכשיר הזה אינו מסכם דואר בשפה שלכם.
manage-summarize-download-first = הורידו קודם את מודל הסיכום (הגדרות ← בינה מלאכותית מקומית ← סיכומים).
manage-summarize-empty = { $service } לא כתב דבר עבור הדואר הזה.

manage-summarize-system-failed = { $service } לא הצליח לסכם את הדואר הזה.
manage-summarize-system-refused = { $service } סירב לסכם את הדואר הזה.
manage-summarize-too-long = הדואר הזה ארוך מדי עבור { $service }.
manage-summarize-system-language = { $service } אינו כותב בשפה שלכם.
manage-summarize-system-unavailable = { $service } עדיין לא מוכן. נסו שוב מאוחר יותר.
manage-summarize-system-busy = { $service } עסוק. נסו שוב בעוד רגע.

manage-undo-only-moves-of-this-accounts-mail = אפשר לבטל רק העברות של דואר החשבון הזה.
manage-undo-move-messages-back = להחזיר הודעות

manage-vault-couldnt-move-the-unreadable-database-aside = לא ניתן היה להעביר הצידה את מסד הנתונים שאינו קריא
manage-vault-couldnt-read-the-local-database = לא ניתן היה לקרוא את מסד הנתונים המקומי
manage-vault-couldnt-read-which-keychain-entry-has = לא ניתן היה לקרוא איזו רשומת מחזיק מפתחות מכילה את מפתח מסד הנתונים
manage-vault-picachos-local-database-is-encrypted-and = מסד הנתונים המקומי של Picacho מוצפן, ומחזיק המפתחות של המערכת לא נתן את המפתח שלו. בטלו את הנעילה של מחזיק המפתחות, או אפשרו ל-Picacho להשתמש בו, ונסו שוב.
manage-vault-couldnt-save-the-database-key-in = לא ניתן היה לשמור את מפתח מסד הנתונים במחזיק המפתחות של המערכת
manage-vault-the-system-keychain-didnt-keep-the = מחזיק המפתחות של המערכת לא שמר את מפתח מסד הנתונים, ולכן מסד הנתונים לא הוצפן.
manage-vault-picachos-local-database-is-encrypted-but = מסד הנתונים המקומי של Picacho מוצפן, אבל המפתח שלו אינו במחזיק המפתחות של המערכת. אם מחזיק המפתחות אופס, או שהתיקייה הזו הגיעה ממחשב או חשבון אחר, אי אפשר לקרוא את מסד הנתונים.
manage-vault-picachos-local-database-couldnt-be-decrypted = לא ניתן היה לפענח את מסד הנתונים המקומי של Picacho עם המפתח שבמחזיק המפתחות של המערכת.

manage-watch-protons-events-failed = האירועים של Proton נכשלו
manage-watch-jmaps-events-failed = האירועים של JMAP נכשלו
manage-watch-idle-failed = IDLE נכשל

manage-widgets-details-hidden = פרטים מוסתרים
manage-widgets-account-number = חשבון { $number }
manage-widgets-workspace-number = סביבת עבודה { $number }
manage-widgets-event = אירוע
manage-widgets-package = חבילה
manage-widgets-refund = החזר
manage-widgets-purchase = רכישה

manage-widgets-trip = נסיעה

manage-widgets-no-title = (ללא כותרת)
manage-widgets-picacho-open-to-sign-in = Picacho — פתחו כדי להיכנס
manage-widgets-picacho-all-caught-up = Picacho — אין חדש
manage-widgets-picacho-unread-messages =
    Picacho — { $count ->
        [one] הודעה אחת שלא נקראה
       *[other] { $count } הודעות שלא נקראו
    }
manage-widgets-unknown = (לא ידוע)
manage-widgets-no-subject = (ללא נושא)
manage-widgets-upcoming = בקרוב:
manage-widgets-workspace = סביבת עבודה: { $name }

manage-gmail-this-message-isnt-from-this-gmail = ההודעה הזו אינה מהחשבון הזה.
manage-gmail-gmail-doesnt-move-mail-to = אי אפשר להעביר כאן דואר אל { $label }.
manage-gmail-a-draft-at-gmail-is-too-large = טיוטה בשרת גדולה מדי לפתיחה כאן.
manage-connection-this-isnt-available-for-accounts = זה אינו זמין עבור חשבונות { $service } שמשתמשים ב-API של { $service } עצמו במקום IMAP.
manage-api-filters-cant-do-this = המסננים של { $service } אינם יכולים לעשות זאת: { $what }.
manage-calendar-exchange-always-sends-invitations = Exchange תמיד שולח בעצמו הזמנות לאירועים עם אורחים.
manage-calendar-not-an-exchange-calendar = זה אינו יומן Exchange.
manage-calendar-only-accounts-that-use-microsoft = רק חשבונות Outlook שמשתמשים ב-Microsoft Graph שומרים כאן יומני Exchange.
manage-contacts-only-accounts-that-use-microsoft = רק חשבונות Outlook שמשתמשים ב-Microsoft Graph שומרים כאן אנשי קשר של Exchange.
manage-contacts-exchange-contacts-have-one-address-book = אנשי הקשר של Exchange נשמרים כאן בפנקס כתובות אחד.
manage-contacts-contacts = אנשי קשר
manage-contacts-on-this-computer = במחשב הזה
manage-backend-it-went-as-inline-pgp = היא נשלחה כ-PGP בתוך הטקסט, כשכל קובץ מוגן בנפרד: Microsoft 365 אינו יכול לקבל במלואו דואר חתום או מוצפן בגודל כזה.
manage-model-the-exchange-address-must-start-with = כתובת Exchange (EWS) חייבת להתחיל ב-https://‎.
manage-calendar-only-exchange-accounts = רק חשבונות Exchange שומרים כאן יומנים ואנשי קשר בדרך הזו.
manage-calendar-not-a-google-calendar = זה אינו אחד מיומני Google שלכם.
manage-calendar-not-a-proton-calendar = זה אינו אחד מיומני Proton שלכם.
manage-calendar-only-google-accounts = רק חשבונות Google שנכנסו באמצעות Google שומרים כאן יומנים ואנשי קשר בדרך הזו.
manage-calendar-only-proton-accounts = רק חשבונות Proton שנכנסו בלי Bridge שומרים כאן יומנים ואנשי קשר בדרך הזו.
manage-calendar-proton-calendar-doesnt-send-invitations = השרתים של Proton אינם שולחים הזמנות: Picacho שולח אותן בדואר מכתובת היומן, כפי שהאפליקציות של Proton עצמה עושות.
manage-calendar-proton-keeps-the-series-answer = ביומן Proton שלכם אין את החזרה הזו; למארגן יש את התשובה ששלחתם.
manage-calendar-subscribed-calendars-are-read-only = יומן מנוי הוא לקריאה בלבד: האירועים שלו שייכים למפרסם שלו.
manage-calendar-this-calendar-cant-say-when-people = היומן הזה אינו יכול לומר מתי אנשים עסוקים.
manage-calendar-this-calendar-is-no-longer-on = היומן הזה כבר אינו שם; קראו שוב את היומנים שלכם.
manage-pim-sources-couldnt-read = לא ניתן היה לקרוא את { $source }
manage-organize-text = טקסט
manage-organize-header = כותרת
manage-organize-mailing-list = רשימת תפוצה
manage-organize-size-kb = גודל (KB)
manage-organize-attachments = קבצים מצורפים
manage-organize-category = קטגוריה
manage-organize-op-contains = מכיל
manage-organize-op-is = הוא
manage-organize-op-starts-with = מתחיל ב
manage-organize-op-ends-with = מסתיים ב
manage-organize-op-matches-pattern = תואם לתבנית
manage-organize-op-over = גדול מ
manage-organize-op-under = קטן מ
manage-organize-condition = { $field } { $op } “{ $value }”
manage-organize-condition-not = לא { $field } { $op } “{ $value }”
manage-organize-has-attachments = יש קבצים מצורפים
manage-organize-has-no-attachments = אין קבצים מצורפים
manage-organize-and = וגם
manage-organize-or = או
manage-organize-rule = כאשר { $conditions } ← { $actions }
manage-organize-dont-notify = לא להתריע
manage-organize-each-condition-needs-a-value = הקלידו מה התנאי מחפש
manage-organize-name-the-header = ציינו את הכותרת שהתנאי בודק, כמו X-Mailer
manage-organize-enter-a-size-in-kilobytes = הזינו גודל בקילובייטים, כמו 500
manage-organize-choose-a-category = בחרו קטגוריה
manage-organize-the-pattern-isnt-valid = התבנית אינה ביטוי רגולרי תקין
manage-organize-name-the-folder-or-label = הקלידו את שם התיקייה או התווית
manage-organize-add-a-condition = הוסיפו תנאי לכלל
manage-organize-add-an-action = הוסיפו פעולה לכלל
manage-organize-a-rule-moves-mail-once = כלל יכול להעביר דואר למקום אחד בלבד

manage-organize-forward-to = העברה אל { $to }

manage-organize-redirect-to = הפניה אל { $to }

manage-organize-auto-reply = תשובה עם “{ $template }”
manage-organize-copy-to = העתקה אל “{ $folder }”
manage-organize-delete-forever = מחיקה לצמיתות

manage-organize-play-sound = ניגון “{ $sound }”

manage-organize-run-command = הרצת “{ $command }”
manage-organize-choose-a-template = בחרו את התבנית לתשובה
manage-organize-commands-arent-run-here = כללים אינם יכולים להריץ פקודות במכשיר הזה
manage-organize-the-command-isnt-valid = הפקודה אינה שלמה: בדקו את המירכאות שלה
manage-organize-type-valid-addresses = הקלידו את הכתובות לשליחה, מופרדות בפסיקים
manage-organize-too-many-addresses = כלל שולח ל-10 כתובות לכל היותר
manage-organize-not-after-sending = לאחר שליחה, כלל אינו יכול להשיב, להשתמש בספאם או ב"לא להתריע", או להתייחס לקטגוריות

manage-organize-rule-sent = לאחר שליחה, כאשר { $conditions } ← { $actions }
manage-composing-image-size-actual = גודל מקורי
manage-composing-image-size-large = גדול (2048 px)
manage-composing-image-size-medium = בינוני (1280 px)
manage-composing-image-size-small = קטן (640 px)
manage-merge-too-many-rows = בגיליון האלקטרוני יש יותר מ-{ $max } שורות.
manage-merge-the-file-is-empty = הקובץ ריק.
manage-merge-no-rows-below-the-headings = בקובץ אין שורות מתחת לכותרות שלו.
manage-merge-too-large = הקובץ גדול מדי למיזוג דואר.
manage-outgoing-cloud-couldnt-share = לא ניתן היה לשתף את { $name } כקישור
manage-outgoing-cloud-full = אחסון הענן מלא.
manage-outgoing-cloud-no-link = אחסון הענן לא נתן קישור לקובץ.
manage-outgoing-cloud-not-set-up = אחסון ענן אינו מוגדר.
manage-outgoing-cloud-server-answered = אחסון הענן השיב עם שגיאה { $status }.
manage-outgoing-cloud-sign-in-failed = אחסון הענן לא קיבל את שם המשתמש והסיסמה.
manage-outgoing-cloud-the-address-isnt-valid = הכתובת של אחסון הענן אינה תקינה.
manage-backend-shared-as-links =
    { $count ->
        [one] { $names } שותף כקישור.
       *[other] { $names } שותפו כקישורים.
    }
manage-outgoing-cloud-server-said = אחסון הענן אמר: { $message }
manage-outgoing-cloud-sign-in-again = האחסון לא קיבל את הכניסה של החשבון: חברו אותו שוב בהגדרות ← כתיבה ← קבצים מצורפים גדולים.
manage-outgoing-cloud-account-gone = החשבון שהאחסון שלו מקבל את הקבצים המצורפים הגדולים הוסר. בחרו אחר בהגדרות ← כתיבה.
manage-outgoing-cloud-not-this-account = החשבון הזה אינו יכול לשתף קבצים בדרך הזו.
manage-merge-interrupted = Picacho נעצר בזמן שנשלח; ייתכן שלא נשלח
manage-system-search-isnt-allowed = אי אפשר להעביר דואר לחיפוש של המערכת כל עוד הוא מוסתר מחוץ ל-Picacho או שמסד הנתונים המקומי מוצפן.
manage-system-search-stopped = הוספת דואר לחיפוש של המערכת נעצרה באופן בלתי צפוי. היא תנוסה שוב בקרוב.
manage-system-search-no-subject = (ללא נושא)
manage-system-search-no-folder = אין תיקייה לקבצים של Windows Search.
manage-system-search-windows-search-off = Windows Search אינו פועל במחשב הזה, ולכן עדיין אי אפשר למצוא את ההודעות האלה דרכו. הפעילו את שירות Windows Search, או הוסיפו את “{ $path }” באפשרויות האינדוקס.
manage-system-search-windows-search-denied = Windows Search לא אפשר ל-Picacho להוסיף את התיקייה שלו. הוסיפו את “{ $path }” באפשרויות האינדוקס.
manage-system-search-windows-search-failed = Windows Search לא הצליח להוסיף את התיקייה של Picacho ({ $e }). הוסיפו את “{ $path }” באפשרויות האינדוקס.
manage-system-search-couldnt-make-folder = לא ניתן היה ליצור את התיקייה “{ $path }”
manage-system-search-couldnt-remove-folder = לא ניתן היה להסיר את התיקייה “{ $path }”
manage-system-search-spotlight-unavailable = Spotlight אינו זמין ל-Picacho כאן. פתחו את Picacho מחבילת האפליקציה שלו.
manage-system-search-spotlight-said = Spotlight אמר: { $e }
manage-system-search-spotlight-didnt-answer = Spotlight לא השיב.
manage-system-search-android-said = החיפוש של Android אמר: { $e }
manage-system-search-android-didnt-answer = החיפוש של Android לא השיב.
manage-system-search-android-full =
    { $count ->
        [one] לחיפוש של Android לא היה מקום להודעה אחת. הדואר החדש ביותר נשמר.
       *[other] לחיפוש של Android לא היה מקום ל-{ $count } הודעות. הדואר החדש ביותר נשמר.
    }
manage-system-search-from-on = { $from } · { $date }
manage-system-search-no-session-bus = החיפוש של שולחן העבודה אינו יכול להגיע ל-Picacho: { $e }
manage-connection-this-folder-is-kept-on = התיקייה הזו נשמרת בשרת אחר ({ $host }).
manage-jmap-push-no-such-account = אין חשבון JMAP כזה עבור דחיפה.
manage-unified-push-description = דואר חדש ב-Picacho
manage-extras-this-server-keeps-no-folder-notes = השרת הזה אינו שומר הערות על תיקיות.
manage-extras-this-server-doesnt-run-filters-for = השרת הזה אינו מריץ מסננים עבור תיקיות.
manage-extras-this-server-cant-keep-searches = השרת הזה אינו יכול לשמור חיפושים.
manage-extras-this-server-cant-send-decoded-parts = השרת הזה אינו יכול לשלוח חלקים מפוענחים לפי כתובת.
manage-extras-relayed-mail-goes-to-an-imap = דואר שמועבר ברילאי נכנס לדואר הנכנס של חשבון IMAP.
manage-calendar-only-caldav-servers-keep-working-hours = רק שרתי יומן CalDAV שומרים כאן שעות עבודה.
manage-calendar-this-calendar-isnt-shared-from-here = היומן הזה אינו משותף מכאן: רק יומני CalDAV, JMAP, Google, Microsoft 365 ו-Exchange שלכם משותפים.
manage-calendar-not-someone-to-share-with = זה אינו מישהו לשתף איתו.
manage-contacts-these-address-books-arent-shared-from-here = פנקסי הכתובות האלה אינם משותפים מכאן: רק של CardDAV, JMAP, Exchange ו-Google Workspace משותפים.
manage-contacts-microsoft-365-doesnt-share-address-books = Microsoft 365 אינו מאפשר לאפליקציות לשתף פנקסי כתובות; שתפו אותם ב-Outlook.
manage-pim-sharing-thats-too-long-to-search-for = זה ארוך מדי לחיפוש.

manage-pim-sharing-google-delegates-contacts-whole = Google משתף אנשי קשר רק לקריאה וכתיבה: נציג קורא ומשנה את כולם.
manage-pim-sharing-not-an-exchange-address-book = זה אינו אחד מפנקסי הכתובות של תיבת הדואר.
manage-contacts-a-directory-is-read-only = ספרייה היא לקריאה בלבד: אי אפשר ליצור, לשנות שם או למחוק כאן את פנקסי הכתובות שלה.
manage-contacts-directory = ספרייה
manage-contacts-no-directory-is-set-up = לא הוגדרה ספרייה עבור אנשי הקשר האלה.
manage-redirect-type-valid-addresses = הקלידו את הכתובות שאליהן להפנות, מופרדות בפסיקים
manage-redirect-isnt-a-valid-address = “{ $address }” אינה כתובת תקינה
manage-redirect-too-many-addresses = אפשר להפנות הודעה ל-{ $count } כתובות לכל היותר
manage-redirect-not-a-message = לא ניתן היה לקרוא את מקור ההודעה הזו, ולכן אי אפשר להפנות אותה
manage-redirect-cant-redirect-a-draft = אי אפשר להפנות טיוטה: פתחו אותה ושלחו אותה במקום זאת
manage-offline-the-folder-got-new-mail = דואר הגיע ל-{ $folder } אחרי שנמחקה במצב לא מקוון, ולכן היא לא נמחקה
manage-offline-too-many-changes-are-waiting = יותר מדי שינויים שנעשו במצב לא מקוון ממתינים לחיבור: התחברו כדי לשלוח אותם קודם
manage-offline-making-the-folder = יוצר את התיקייה { $folder }
manage-offline-renaming-the-folder = משנה את שם התיקייה { $folder } ל-{ $name }
manage-offline-moving-the-folder = מעביר את התיקייה { $folder }
manage-offline-subscribing-to-the-folder =
    { $subscribed ->
        [yes] נרשם לתיקייה { $folder }
       *[other] מבטל את ההרשמה לתיקייה { $folder }
    }
manage-offline-deleting-the-folder = מוחק את התיקייה { $folder }
manage-offline-deleting-messages =
    { $count ->
        [one] מוחק הודעה לצמיתות
       *[other] מוחק { $count } הודעות לצמיתות
    }
manage-offline-saving-the-filters = שומר את המסננים
manage-offline-saving =
    { $kind ->
        [task] שומר את המשימה { $title }
        [event] שומר את האירוע { $title }
       *[other] שומר את איש הקשר { $title }
    }
manage-offline-deleting =
    { $kind ->
        [task] מוחק את המשימה { $title }
        [event] מוחק את האירוע { $title }
       *[other] מוחק את איש הקשר { $title }
    }
manage-offline-couldnt = { $what } (שבוצע במצב לא מקוון) לא הצליח: { $error }
manage-offline-a-change-made-offline-wasnt-made = שינוי שנעשה במצב לא מקוון לא בוצע
manage-offline-this-change-isnt-for-this-account = אי אפשר לבצע כאן את השינוי הזה
manage-offline-the-server-is-another-now = הוא נעשה עבור שרת אחר מזה שמוגדר עכשיו
manage-cloud-file-changed = הקובץ השתנה בזמן שהועלה.
manage-cloud-clock-wrong = האחסון סירב לבקשה מכיוון שהשעון של המכשיר הזה שגוי.
manage-cloud-too-many-requests = האחסון מקבל יותר מדי בקשות; נסו שוב בעוד כמה דקות.
manage-cloud-s3-needs-bucket = הזינו את שם הדלי.
manage-cloud-s3-bucket-isnt-valid = שם הדלי אינו תקין.
manage-cloud-s3-region-isnt-valid = האזור אינו תקין: הוא אותיות, ספרות ומקפים, כמו eu-west-1.
manage-cloud-s3-key-refused = האחסון לא קיבל את מזהה מפתח הגישה ואת מפתח הגישה הסודי.
manage-cloud-s3-access-denied = מפתח הגישה אינו מורשה להניח קבצים בדלי הזה.
manage-cloud-s3-no-bucket = אין שם דלי בשם { $bucket }.
manage-cloud-s3-wrong-region = הדלי נמצא באזור אחר: קבעו את האזור שלו בהגדרות ← כתיבה.
manage-cloud-s3-wrong-region-named = הדלי נמצא באזור { $region }: קבעו אותו בהגדרות ← כתיבה.
manage-cloud-s3-no-upload = האחסון לא קיבל את העלאת הקובץ הגדול.
manage-cloud-dropbox-no-token = Dropbox לא נתן ל-Picacho גישה.
manage-cloud-dropbox-connect-again = Dropbox כבר אינו נותן ל-Picacho גישה: חברו אותו שוב בהגדרות ← כתיבה ← קבצים מצורפים גדולים.
manage-cloud-icloud-only-on-apple = אפשר להשתמש ב-iCloud Drive רק ב-Mac, ב-iPhone או ב-iPad.
manage-cloud-icloud-not-available-ios = iCloud Drive אינו זמין: היכנסו ל-iCloud והפעילו את iCloud Drive בהגדרות.
manage-cloud-icloud-not-entitled = הגרסה הזו של Picacho אינה חתומה עם מכל ה-iCloud שלה, ולכן אינה יכולה להשתמש ב-iCloud Drive.
manage-cloud-icloud-not-available = iCloud Drive אינו זמין: היכנסו ל-iCloud והפעילו את iCloud Drive בהגדרות המערכת.
manage-cloud-icloud-upload-failed = iCloud לא הצליח להעלות את הקובץ: { $reason }
manage-cloud-icloud-upload-slow = iCloud לוקח זמן רב מדי להעלות את הקובץ.
manage-cloud-icloud-no-link = iCloud לא יצר קישור לקובץ: { $reason }
manage-cloud-proton-drive-upload-failed = Proton Drive לא קיבל את הקובץ

# src/manage/vault_keys.rs: the database key wrapped by security keys.

manage-vault-keys-the-local-database-is-locked-with = מסד הנתונים המקומי של Picacho נעול במפתח אבטחה. חברו מפתח שהוגדר בשבילו וגעו בו.

manage-vault-keys-the-keychain-kept-its-copy = מחזיק המפתחות של המערכת שמר את העותק שלו של מפתח מסד הנתונים, ולכן הוא עדיין לא מוגן במפתח האבטחה בלבד. נסו שוב.

manage-vault-keys-the-file-is-damaged = הקובץ עם מפתח מסד הנתונים שמוגן במפתחות האבטחה שלכם (mail.sqlite3.securitykeys) פגום.

manage-vault-keys-at-most = אפשר להגדיר לכל היותר { $most } מפתחות אבטחה.

manage-vault-keys-already-set-up = מפתח האבטחה הזה כבר מוגדר.

manage-vault-keys-couldnt-wrap = לא ניתן היה להצפין את מפתח מסד הנתונים במפתח האבטחה.

manage-vault-keys-didnt-unwrap = מפתח האבטחה הזה לא נתן את הסוד שנתן כשהוגדר (האם אופס, או שנוסף או הוסר לו PIN?). השתמשו במפתח אחר שהוגדר בשביל Picacho.

manage-vault-keys-couldnt-read = לא ניתן היה לקרוא אילו מפתחות אבטחה שומרים את מפתח מסד הנתונים.

manage-vault-keys-couldnt-save = לא ניתן היה לשמור את מפתח מסד הנתונים המוגן במפתח האבטחה.

manage-vault-keys-couldnt-remove = לא ניתן היה להסיר את מפתח מסד הנתונים המוגן במפתחות האבטחה שלכם.

manage-vault-keys-encrypt-first = הצפינו קודם את מסד הנתונים המקומי.

manage-vault-keys-changed-meanwhile = מפתחות האבטחה השתנו בזמן שהמפתח הזה הוגדר. נסו שוב.

# src/manage/automation/scopes.rs

manage-automation-too-many-settings = יותר מדי תיקיות מוסתרות מתוכניות מכדי לשמור. הסתירו מתוכניות תיקייה שהן נמצאות בה במקום זאת.

# src/manage/compose_assist/mod.rs

manage-compose-assist-turn-on-first = הפעילו קודם את העזרה בכתיבה.

manage-compose-assist-unavailable = שום דבר במכשיר הזה אינו עוזר לכתוב בשפה הזו.

manage-compose-assist-download-first = הורידו קודם את מודל הכתיבה (הגדרות ← בינה מלאכותית מקומית ← עזרה בכתיבה).

manage-compose-assist-nothing-written = כתבו קודם משהו, או בחרו את הטקסט לעבוד עליו.

manage-compose-assist-no-message = אין הודעה להציע לה תשובות.

manage-compose-assist-too-long = זה ארוך מכדי לעבוד על הכול בבת אחת. בחרו חלק ממנו ונסו שוב.

manage-compose-assist-empty = { $service } לא כתב דבר שאפשר להשתמש בו.

manage-compose-assist-system-failed = { $service } לא הצליח לעזור עם הטקסט הזה.

manage-compose-assist-system-refused = { $service } סירב לעזור עם הטקסט הזה.

manage-compose-assist-system-too-long = הטקסט הזה ארוך מדי עבור { $service }. בחרו חלק ממנו ונסו שוב.

# $extension: the extension's id
manage-organize-run-extension = שליחה להרחבה “{ $extension }”

manage-organize-choose-an-extension = בחרו את ההרחבה שאליה לשלוח

manage-outgoing-cloud-not-allowed = הארגון שלכם אינו מתיר את האחסון בענן הזה.

manage-delegation-send-as-denied = ל-{ $account } אין הרשאה לשלוח בתור { $mailbox }. בקשו ממנהל התיבה הרשאת "שליחה בתור" (Send As) לתיבה הזו, או בחרו עבורה "שליחה מטעם" (Send on Behalf) בהגדרות אם זה מה שניתן.

manage-delegation-on-behalf-denied = ל-{ $account } אין הרשאה לשלוח מטעם { $mailbox }. בקשו ממנהל התיבה הרשאת "שליחה מטעם" (Send on Behalf) לתיבה הזו, או בחרו עבורה "שליחה בתור" (Send As) בהגדרות אם זה מה שניתן.

manage-delegation-send-as-caption = תיבה משותפת · נשלח בתור התיבה דרך { $email }

manage-delegation-on-behalf-caption = בהאצלה · { $name } מטעם התיבה

manage-delegation-on-behalf-line = { $name } מטעם { $mailbox }

manage-headless-drafts-couldnt-attach = לא ניתן היה לצרף את „{ $name }” לטיוטה.

manage-compose-assist-strayed = { $service } כתב משהו שונה ממה שנתבקש. נסו שוב.

manage-delegation-copy-not-allowed = העותק של ההודעה הזו נמצא בפריטים שנשלחו שלכם: מיקרוסופט עדיין לא אפשרה ל-Picacho לשמור עותקים בפריטים שנשלחו של { $mailbox }. שמרו את הכתובת הזו שוב בהגדרות כדי לאפשר זאת.

manage-delegation-copy-unreachable = העותק של ההודעה הזו נמצא בפריטים שנשלחו שלכם: החשבון שלכם אינו יכול לפתוח את הפריטים שנשלחו של { $mailbox }. מנהל המערכת שלו יכול לתת לכם גישה לתיבה הזו.
manage-activesync-not-offered = Exchange ActiveSync לא יכול לעשות את זה.
manage-activesync-cant-hold = Exchange ActiveSync לא יכול להשהות הודעה לשליחה מאוחרת.

manage-delegation-copy-access-declined = מיקרוסופט לא נתנה ל-Picacho גישה לשליחה מתיבות משותפות, ולכן אי אפשר לשמור את העותקים שלהן בפריטים שנשלחו שלהן.

manage-delegation-no-shared-list = רק חשבונות Exchange יכולים להציג רשימה של התיבות המשותפות שמותר לכם לפתוח.

manage-subaddress-refused = שרת הדואר היוצא סירב לשלוח מכתובת הפלוס { $address }.

manage-calendar-proton-first-list = משימות
manage-calendar-proton-tasks-waiting = שינויים במשימות שבוצעו כאן עדיין לא הגיעו ל-Proton Drive. נסו שוב כשאפשר יהיה להתחבר אליו.
manage-calendar-proton-tasks-turned-off = הפעילו קודם את המשימות לחשבון Proton הזה בהגדרות ← יומן.
manage-calendar-proton-task-too-large = המשימה גדולה מכדי להישמר ב-Proton Drive.

manage-dav-server-policy = הארגון שלכם לא מתיר לאפליקציות להתחבר ל-Picacho.
manage-dav-server-security-keys = לא זמין כל עוד מסד הנתונים נפתח רק עם מפתח אבטחה.
manage-dav-server-port = בחרו פורט בין 1024 ל-65535.
manage-dav-server-no-such-collection = היומן או פנקס הכתובות הזה לא מוגש.
manage-dav-server-app-name = תנו שם לאפליקציה (שורה אחת, עד 64 תווים).
manage-dav-server-off = הפעילו קודם חיבור של אפליקציות.
manage-dav-server-too-many-apps = Picacho נותן סיסמאות ל-32 אפליקציות לכל היותר. בטלו אחת קודם.
manage-dav-server-wrong-kind = האוסף הזה לא מקבל פריט כזה.
manage-dav-server-read-only = האפליקציה הזו יכולה רק לקרוא.
manage-dav-server-uid-elsewhere = כבר יש פריט עם ה-UID הזה בשם אחר.
manage-dav-server-locked = Picacho נעול. בטלו את הנעילה כדי שאפליקציות יתחברו.
manage-dav-server-port-taken = אפליקציות לא יכולות להתחבר: לא ניתן היה להשתמש בפורט ({ $error }). בחרו פורט אחר למטה.
manage-dav-server-no-such-app = האפליקציה הזו בוטלה.
manage-dav-server-not-made = היומן או פנקס הכתובות החדש לא נמצא אחרי שנוצר.
manage-android-bridge-off = הפעילו קודם הצגה באפליקציות של הטלפון הזה.
manage-android-bridge-wrong-app = האפליקציה הזו לא יכולה להציג את האוסף הזה.
manage-android-bridge-on-this-phone = בטלפון הזה
manage-android-bridge-policy = הארגון שלך לא מאפשר זאת.
manage-ios-bridge-off = הפעילו קודם הצגה באפליקציות של ה-iPhone הזה.
manage-ios-bridge-unavailable = iOS לא מאפשר זאת כרגע.
manage-pim-move-wrong-kind = יש לבחור אוסף מאותו סוג.
manage-pim-move-read-only = האוסף הזה לקריאה בלבד.

manage-model-tuta-password = סיסמת Tuta
manage-model-picacho-signs-in-to-tuta = Picacho מתחבר ישירות ל-Tuta. הדואר מפוענח במכשיר הזה.
manage-backend-sign-in-to-tuta-with-its = יש להתחבר ל-Tuta בשלבים שלה.
manage-tuta-the-folder-no-longer-exists-at = התיקייה „{ $name }” כבר לא קיימת ב-Tuta.
manage-tuta-enter-your-tuta-password = יש להזין את סיסמת Tuta.
manage-tuta-that-tuta-account-doesnt-have = בחשבון Tuta הזה אין את { $email }. יש להתחבר לחשבון שהכתובת שייכת אליו.
manage-tuta-this-message-isnt-from-tuta = ההודעה הזו אינה מ-Tuta.

manage-reply-file-unreadable = לא ניתן היה לקרוא את { $name }.
manage-tuta-tuta-doesnt-move-mail-to = Tuta לא מעבירה דואר אל { $label }.
manage-tuta-a-draft-at-tuta-is-too = טיוטה ב-Tuta גדולה מדי לפתיחה כאן.

manage-calendar-tuta-doesnt-send-invitations = השרתים של Tuta לא שולחים הזמנות: Picacho שולח אותן מכתובת ה-Tuta שלך.
manage-calendar-not-a-tuta-calendar = זה אינו לוח שנה של Tuta.
manage-contacts-only-tuta-accounts = רק חשבונות Tuta שומרים כאן לוחות שנה ואנשי קשר בדרך הזו.

manage-calendar-tuta-shares-to-read-or-change = ‏Tuta משתפת לוחות שנה לקריאה או לשינוי, לא רק פנוי/תפוס.
manage-mail-move-stopped = נעצר.
manage-mail-move-already-running = ההעברה הזו כבר פועלת.
manage-mail-move-account-gone = אחד מהחשבונות של ההעברה הזו הוסר.
manage-mail-move-source-unsupported = אי אפשר להעביר דואר מחשבון מהסוג הזה.
manage-mail-move-destination-keeps-nothing = החשבון הזה שומר דואר במכשיר הזה, לא בשרת.
manage-mail-move-originals-stay = { $service } עלול להשמיט חלקים מהודעה, ולכן אי אפשר להסיר את המקור. העתיקו את הדואר במקום זאת.
manage-mail-move-no-folders = צריך לבחור לפחות תיקייה אחת.
manage-mail-move-under-way = העברה מהחשבון הזה לא הסתיימה. קודם צריך להמשיך אותה או לשכוח אותה.
manage-mail-move-nothing-kept = אין העברה להמשיך.
manage-mail-move-filters-unsupported = לאחד מהחשבונות האלה אין מסנני שרת.
manage-mail-move-filters-by-hand = המסננים של החשבון החדש נכתבו ידנית. יש להוסיף את הכללים האלה שם בעצמך.
manage-mail-move-filters-other-app = החשבון החדש מריץ מסננים של אפליקציה אחרת. יש לקחת עליהם שליטה בהגדרות המסננים שלו קודם.
manage-mail-move-filters-failed = מסננים: { $error }

manage-backend-subscribe = לשנות את המנוי ל-„{ $label }”

manage-calendar-only-a-jmap-calendar-server = רק שרת יומן JMAP שומר כתובות להזמנות.

manage-calendar-edits-this-is-the-only-place-its-in = זה המקום היחיד שבו הוא נמצא. מחקו אותו במקום זאת.

manage-calendar-edits-that-address-book-is-no-longer-here = פנקס הכתובות הזה כבר לא כאן. קראו שוב את אנשי הקשר שלכם.

manage-calendar-edits-that-calendar-cant-take-tasks = היומן הזה לא יכול לקבל משימות.

manage-calendar-edits-this-contact-is-no-longer-here = איש הקשר הזה כבר לא כאן.

manage-calendar-edits-this-note-is-no-longer-here = ההערה הזו כבר לא כאן.

manage-calendar-edits-this-server-cant-show-one-contact = השרת הזה לא יכול להציג איש קשר אחד בכמה פנקסי כתובות.

manage-calendar-edits-this-cant-be-copied-here = אי אפשר להעתיק את זה עד שהוא נשמר בשרת שלו.

manage-imip-no-task = אין משימה בהודעה הזו.

manage-imip-task-cancelled = המשימה הזו בוטלה.

manage-imip-task-not-in-list = המשימה הזו לא ברשימת המשימות שלכם.
manage-imip-task-not-yours = אינכם המארגנים של המשימה הזו.

manage-imip-answer-sent-task-not-changed = התשובה נשלחה, אבל רשימת המשימות לא השתנתה: { $error }

manage-imip-no-note = אין הערה בהודעה הזו.

manage-imip-note-cancelled = ההערה הזו נמשכה.

manage-imip-note-not-kept = ההערה הזו לא בהערות שלכם.

manage-imip-no-free-busy = ההודעה הזו לא מבקשת זמני פנוי ועסוק.

manage-imip-free-busy-not-from-asker = הבקשה הזו מ-{ $from }, לא מ-{ $email }, ולכן לא נשלחו זמנים.

manage-calendar-tuta-was-updated = { $event } עודכן על ידי המארגן.

manage-detach-tuta-copy-not-filed-yet = Tuta עדיין מוסיפה את העותק בלי קבצים מצורפים, ולכן המקור נשמר. מחקו אותו כשהעותק יופיע.

manage-mailbox-acl-jmap-shares-with-people = השרת הזה משתף תיקיות עם אנשים בספרייה שלו, לא עם כולם ולא על ידי שלילת הרשאות.

manage-mailbox-acl-no-one-by-that-name = אף אחד בספריית השרת לא נקרא „{ $name }”.

manage-mailbox-acl-more-than-one-by-that-name = יותר מאדם אחד נקרא „{ $name }”. הקלידו את הכתובת שלו.

manage-model-the-act-as-name-cant-contain = השם שבו פועלים ארוך מדי או מכיל תווי בקרה.

manage-contacts-tuta-list-unnamed = רשימה ללא שם

manage-contacts-tuta-shares-lists = Tuta משתפת רשימות אנשי קשר, לא את אנשי הקשר שלכם. שתפו במקום זאת רשימת אנשי קשר.

manage-backend-links-need-password = הקישורים דורשים את סיסמת הקישורים של Tuta Drive שלכם. שלחו אותה לנמענים בדרך אחרת.

manage-extras-this-server-cant-convert = השרת הזה לא יכול להמיר קבצים מצורפים.

manage-extras-not-an-imap-link = זה לא קישור לחלק בשרת IMAP.

manage-extras-this-server-cant-revoke-links = השרת הזה לא יכול לבטל קישורים לדואר שלכם.

manage-extras-this-server-doesnt-let-limits-be-set = השרת הזה לא מאפשר לקבוע מגבלות אחסון.

manage-extras-relayed-mail-waits = { $count ->
        [one] הודעה מועברת אחת נשמרת כאן עד שתיבת הדואר הנכנס תקלוט אותה
        [two] שתי הודעות מועברות נשמרות כאן עד שתיבת הדואר הנכנס תקלוט אותן
       *[other] { $count } הודעות מועברות נשמרות כאן עד שתיבת הדואר הנכנס תקלוט אותן
    }

manage-cloud-tuta-link-password-missing = קישורי Tuta Drive דורשים סיסמה, אבל אין סיסמה שמורה. הגדירו אותה שוב בהגדרות ← כתיבה ← קבצים מצורפים גדולים.

manage-cloud-tuta-links-not-tuta-drive = קבצים מצורפים גדולים לא משותפים מ-Tuta Drive.

manage-calendar-drive-tasks-only = משימות ב-Drive מיועדות ליומנים של חשבון Proton או Tuta.

manage-calendar-tuta-tasks-waiting = שינויי המשימות שנעשו כאן עדיין לא הגיעו ל-Tuta Drive. נסו שוב כשאפשר יהיה להגיע אליו.

manage-calendar-tuta-tasks-turned-off = הפעילו קודם את המשימות עבור חשבון Tuta הזה בהגדרות ← יומן.

manage-calendar-tuta-task-too-large = המשימה גדולה מדי מכדי להישמר ב-Tuta Drive.

manage-dav-server-full = Picacho לא שומרת עוד מאלה עבור אפליקציות. הסירו כמה קודם.

manage-dav-server-no-color = לפנקסי כתובות אין צבע.

manage-dav-server-no-calendars = האפליקציה הזו לא רואה אף יומן.

manage-dav-server-no-such-item = הפריט הזה כבר לא קיים.

manage-dav-server-cant-bind = אי אפשר לשים את הפריט הזה גם באוסף הזה.

manage-dav-server-sharing-off = האפליקציה הזו לא רשאית לשתף אוספים. הפעילו שיתוף בין אפליקציות בהגדרות ← אפליקציות מחוברות.

manage-tuta-filters-not = בדיקה שלא מתאימה

manage-tuta-filters-long-value = ערך של יותר מ-1,000 תווים

manage-tuta-filters-header = כותרת ללא שם

manage-calendar-tuta-birthdays = ימי הולדת

manage-calendar-birthdays-read-only = ימי ההולדת באים מאנשי הקשר שלכם. שנו אותם שם.

manage-calendar-proton-shares-to-read-or-change = Proton משתפת יומנים לצפייה או לשינוי, לא לפנוי/תפוס בלבד.

manage-calendar-proton-invited = { $email } (הוזמן/ה)

manage-calendar-tuta-invited = { $email } (הוזמן/ה)

manage-calendar-tuta-invitation-gone = ההזמנה הזו כבר לא ב-Tuta.

manage-calendar-proton-declined = { $email } (דחה/תה)

manage-calendar-no-public-links = רק ליומני ה-Proton שלכם יש קישורים ציבוריים.

manage-jmap-only-imap-accounts-move-to-jmap = רק חשבונות IMAP עוברים ל-JMAP.

manage-jmap-kerberos-accounts-stay-on-imap = חשבון שנכנסים אליו עם Kerberos נשאר ב-IMAP.

manage-jmap-changes-made-offline-wait-for-the-imap-server = שינויים שנעשו במצב לא מקוון עדיין ממתינים לשרת IMAP. נסו שוב אחרי שיישלחו.

manage-jmap-the-imap-server-names-no-jmap-server = שרת ה-IMAP לא מציין שרת JMAP עבור תיבת הדואר הזו.

manage-jmap-the-jmap-server-is-elsewhere = שרת ה-JMAP שהוא מציין, { $host }, אינו בדומיין של שרת ה-IMAP, ולכן הסיסמה שלכם לא תישלח אליו. הוסיפו אותו כחשבון JMAP אם אתם סומכים עליו.

manage-proton-extras-proton-only = זה עובד רק עם חשבונות Proton שנכנסו אליהם בלי Bridge.

manage-proton-extras-no-premium = בתוכנית ה-Proton שלכם אין דומיין קצר לכתובות.

manage-proton-extras-not-eo = זה לא קישור להודעת Proton מוגנת בסיסמה.

manage-proton-extras-label-name = הקלידו שם תווית בלי „/”.

manage-proton-extras-proton-place = זו אחת התיקיות של Proton עצמה. אי אפשר לשנות את שמה או למחוק אותה.

manage-tuta-not-tuta = זה עובד רק עם חשבונות Tuta.

manage-tuta-domain-lookup-failed = Tuta לא הצליחה לחפש את { $domain }. נסו שוב מאוחר יותר.

manage-tuta-domain-not-found = Tuta לא מצאה את הדומיין { $domain }.

manage-tuta-domain-taken = { $domain } כבר בשימוש בחשבון Tuta אחר.

manage-tuta-domain-verify = הוסיפו את רשומת ה-TXT הזו ל-{ $domain }, ואז הוסיפו שוב: { $record }

manage-proton-kt-audit-failed-title = Key Transparency מצאה בעיה במפתחות שלכם

manage-calendar-delegates-are-a-caldav-servers = נציגים מוגדרים בשרת CalDAV.

manage-calendar-too-many-delegators = הציגו קודם יומנים של פחות אנשים.

manage-calendar-delegated-calendar-isnt-yours = היומן הזה שייך למי שמינה אתכם לנציג שלו. רק הוא/היא יכול/ה לשנות אותו.

manage-calendar-only-caldav-calendars-are-ordered = אפשר להזיז רק יומני CalDAV.

manage-calendar-this-calendar-isnt-there-anymore = היומן הזה כבר לא קיים.

manage-calendar-dav-shared-with-you = { $who } שיתף/שיתפה איתכם את „{ $name }”. אשרו זאת בהגדרות ← יומן.

manage-calendar-this-calendar-keeps-no-default-reminders = השרת של היומן הזה לא שומר תזכורות ברירת מחדל.

manage-memos-the-server-didnt-keep-the-note = השרת לא שמר את ההערה.

manage-expiry-end-of-today = סוף היום

manage-expiry-end-of-tomorrow = סוף מחר

manage-expiry-end-of-the-week = סוף השבוע

manage-expiry-in-a-week = בעוד שבוע

manage-expiry-in-a-month = בעוד חודש
manage-reactions-not-an-emoji = תגובה חייבת להיות אמוג'י אחד
