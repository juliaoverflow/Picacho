# Picacho בעברית: תרגום של locales/en/organize.ftl

organize-mark-read = סימון כנקרא
organize-star = כוכב
organize-archive = ארכיון
organize-spam = ספאם
organize-trash = אשפה
organize-move-to-folder = העברה לתיקייה
organize-label = תווית
organize-text-to-look-for-as-newsletter = טקסט לחיפוש, כמו newsletter@shop.example
organize-folder-or-label-name = שם תיקייה או תווית
organize-copy-to-folder = העתקה לתיקייה
organize-forward = העברה

organize-redirect = הפניה
organize-reply-with-template = תשובה עם תבנית
organize-delete-permanently = מחיקה לצמיתות
organize-play-sound = ניגון צליל
organize-run-command = הרצת פקודה
organize-addresses-to-send-to = כתובות, כמו ana@example.com, team@example.com
organize-command-to-run = פקודה, כמו notify-send "New invoice"
organize-command-not-allowed-here = הפקודה שלו אינה רצה במחשב הזה עד שתתירו אותה
organize-allow-command = התרת הפקודה
organize-when-mail-arrives = כשדואר מגיע
organize-after-sending = לאחר שליחה
organize-no-templates-yet = כתבו קודם תבנית בהגדרות ← כתיבה, ואז בחרו אותה כאן.
organize-forward-caption = נשלח מהחשבון כהעברה, עם הטקסט והקבצים המצורפים שלו. דואר מוצפן נשאר מוצפן, או שאינו מועבר.
organize-redirect-caption = נשלח הלאה ללא שינוי, כאילו נמסר אליהם. כשהחשבון שולח דרך ה-API של הספק שלו (Gmail, Outlook, Exchange, Proton, JMAP), הוא מועבר במקום זאת כקובץ מצורף.
organize-reply-caption = כל שולח מקבל אותה פעם בשבוע לכל היותר. רשימות תפוצה, דואר אוטומטי וכתובות no-reply לעולם אינם מקבלים.
organize-delete-caption = נמחק לצמיתות, לא מועבר לאשפה. Gmail מוחק רק מהאשפה, ולכן שם הוא עובר לאשפה.
organize-command-caption = רץ בלי מעטפת. מקור ההודעה בקלט שלו, ו-PICACHO_FROM, PICACHO_TO, PICACHO_SUBJECT, PICACHO_MESSAGE_ID, PICACHO_DATE, PICACHO_ACCOUNT ו-PICACHO_DIRECTION בסביבה שלו. הוא נעצר אחרי דקה.
organize-copy-caption = עותק נכנס לתיקייה; ההודעה נשארת במקומה.
organize-address-or-domain-to-block = כתובת או ‎@domain לחסימה
organize-already-in-all-mail = כבר ב"כל הדואר"
organize-started-in-drafts =
    { $n ->
        [one] טיוטה אחת נפתחה בטיוטות
       *[other] { $n } טיוטות נפתחו בטיוטות
    }
organize-moving-to =
    { $n ->
        [one] מעביר הודעה אחת אל { $name }…
       *[other] מעביר { $n } הודעות אל { $name }…
    }
organize-unpin = ביטול הצמדה
organize-pin-to-top = הצמדה לראש
organize-unmute-conversation = ביטול השתקת השיחה
organize-mute-conversation = השתקת השיחה
organize-watch-conversation = מעקב אחר השיחה
organize-stop-watching-conversation = הפסקת מעקב אחר השיחה
organize-watched-conversation = שיחה במעקב
organize-print = הדפסה…
organize-unblock = ביטול חסימת { $from }
organize-block = חסימת { $from }
organize-group-by-conversation = קיבוץ לפי שיחה
organize-comfortable-rows = שורות רגילות
organize-compact-rows = שורות דחוסות
organize-reader-beside-list = הקורא לצד הרשימה
organize-reader-below-list = הקורא מתחת לרשימה
organize-conversation-unmuted = השתקת השיחה בוטלה
organize-conversation-muted-new-messages-in-it = השיחה הושתקה: הודעות חדשות בה מסומנות כנקראו ואינן מוכרזות
organize-conversation-watched-new-messages-in-it = עוקבים אחר השיחה: הודעות חדשות בה מודגשות ותמיד מוכרזות
organize-stopped-watching-conversation = המעקב אחר השיחה הופסק
organize-blocked-their-mail-goes-to-trash = { $from } נחסם/ה: הדואר שלו/שלה עובר לאשפה
organize-unblocked = החסימה של { $from } בוטלה
organize-type-an-address-or-and-a = הקלידו כתובת, או ‎@ ודומיין
organize-saved-its-in-the-sidebar-under = נשמר: הוא בסרגל הצד תחת חיפושים שמורים
organize-type-the-folder-or-labels-name = הקלידו את שם התיקייה או התווית
organize-a-rule-couldnt-be-applied = לא ניתן היה להחיל כלל: { $e }
organize-add-a-rule-or-block-a = הוסיפו קודם כלל או חסמו שולח
organize-no-mail-in-your-inboxes-matches = אין דואר בתיבות הדואר הנכנס שלכם שמתאים לכללים
organize-rules-applied-to-1-message = הכללים הוחלו על הודעה אחת
organize-rules-applied-to-messages =
    { $count ->
        [one] הכללים הוחלו על הודעה אחת
       *[other] הכללים הוחלו על { $shown } הודעות
    }
organize-rules-couldnt-be-applied-everywhere = לא ניתן היה להחיל את הכללים בכל מקום: { $e }
organize-searching-message-text = מחפש בטקסט ההודעות…
organize-asking-the-server-about-mail-not = שואל את השרת על דואר שעדיין לא הורד…
organize-save-search = שמירת החיפוש
organize-search-all-mail-on-this-computer = חיפוש בכל הדואר במכשיר הזה
organize-search-in-folder = חיפוש ב-{ $folder }
organize-back-to-where-you-were = @חזרה למקום שבו הייתם
organize-results-on-this-computer = תוצאות במכשיר הזה
organize-no-messages-found-in-every-accounts = לא נמצאו הודעות בדואר של כל החשבונות
organize-1-message-from-every-accounts-mail = הודעה אחת, מהדואר של כל החשבונות
organize-messages-from-every-accounts-mail =
    { $count ->
        [one] הודעה אחת, מהדואר של כל החשבונות
       *[other] { $shown } הודעות, מהדואר של כל החשבונות
    }
organize-saved-searches = חיפושים שמורים
organize-open = פתיחה
organize-remove-saved-search = הסרת החיפוש השמור
organize-comfortable = רגיל
organize-compact = דחוס
organize-beside-the-list = לצד הרשימה
organize-below-the-list = מתחת לרשימה
organize-layout = פריסה
organize-rows = שורות
organize-reader = קורא
organize-group-by-conversation-2 = קיבוץ לפי שיחה
organize-saved-searches-2 = חיפושים שמורים
organize-search-then-choose-save-search-beside = חפשו, ואז בחרו "שמירת החיפוש" לצד שדה החיפוש.
organize-blocked-senders = שולחים חסומים
organize-unblock-2 = ביטול חסימה
organize-block-2 = חסימה
organize-rules = כללים
organize-remove-rule = @הסרת הכלל
organize-when = כאשר
organize-applying = מחיל…
organize-apply-rules-now = החלת הכללים עכשיו
organize-add-rule = הוספת כלל
organize-dont-notify = לא להתריע
organize-header-name = כותרת, כמו X-Mailer
organize-then-stop = כללים מאוחרים יותר אינם חלים על מה שהוא תואם
organize-being-changed-below = משתנה למטה
organize-move-up = @הזזה למעלה
organize-edit-rule = עריכה
organize-remove-part = הסרת “{ $part }”
organize-attachment-condition = דואר עם קבצים מצורפים (הפעילו "לא תואם" עבור דואר בלעדיהם)
organize-new-rule = כלל חדש
organize-change-rule = שינוי כלל
organize-all-conditions = כל התנאים
organize-any-condition = תנאי כלשהו
organize-doesnt-match = לא תואם
organize-add-condition = הוספת תנאי
organize-then = ואז
organize-add-action = הוספת פעולה
organize-stop-other-rules = עצירה לאחר הכלל הזה
organize-stop-other-rules-caption = כללים מאוחרים יותר אינם חלים על דואר שהכלל הזה תואם
organize-cancel = ביטול
organize-save-rule = שמירת הכלל
organize-favorites = מועדפים
organize-favorites-label = תיקיות מועדפות
organize-add-to-favorites = הוספה למועדפים
organize-remove-from-favorites = הסרה מהמועדפים
organize-too-many-favorites = אפשר לשמור עד { $n } תיקיות מועדפות.
organize-sidebar-move-up = הזזה למעלה
organize-sidebar-move-down = הזזה למטה
organize-new-virtual-folder = תיקייה וירטואלית חדשה…
organize-new-virtual-folder-with-this = תיקייה וירטואלית חדשה עם התיקייה הזו…
organize-new-virtual-folder-title = תיקייה וירטואלית חדשה
organize-edit-virtual-folder = עריכת תיקייה וירטואלית
organize-edit-saved-search = עריכה…
organize-virtual-folder-name = שם (לא חובה)
organize-virtual-folder-name-label = שם
organize-virtual-folder-query = השאירו ריק עבור כל מה שבתיקיות
organize-virtual-folder-query-label = חיפוש
organize-virtual-folder-query-caption = מה להציג מהתיקיות שנבחרו, כפי שמקלידים בשדה החיפוש: is:unread, from:ana, has:attachment…
organize-virtual-folder-folders = תיקיות
organize-virtual-folder-folders-caption = בחרו את התיקיות לחיפוש בהן. הן יכולות להיות של חשבונות שונים.
organize-virtual-folder-folders-chosen =
    { $n ->
        [one] נבחרה תיקייה אחת
       *[other] נבחרו { $n } תיקיות
    }
organize-virtual-folder-save = שמירת התיקייה הווירטואלית
organize-virtual-folder-choose-folders = בחרו לפחות תיקייה אחת שהתיקייה הווירטואלית תחפש בה.
organize-virtual-folder-too-many-folders = תיקייה וירטואלית יכולה לחפש בעד { $n } תיקיות.
organize-virtual-folder-folders-gone = התיקיות שהתיקייה הווירטואלית הזו חיפשה בהן כבר אינן כאן.
organize-too-many-saved-searches = יש יותר מדי חיפושים שמורים. הסירו אחד כדי לשמור נוסף.
organize-virtual-folder-and-more = { $names } ועוד { $n }
organize-virtual-folder-tip = { $query }, ב-{ $folders }
organize-virtual-folder-tip-all = כל מה שב-{ $folders }
organize-virtual-folder-in = ב-{ $folders }
organize-virtual-folder-everything = הכול
organize-saved-search-everywhere = בדואר של כל החשבונות
organize-saved-search-found-nothing = לא נמצאו הודעות
organize-saved-search-found =
    { $count ->
        [one] הודעה אחת
       *[other] { $shown } הודעות
    }
organize-favorites-2 = תיקיות מועדפות
organize-favorites-empty = בחרו "הוספה למועדפים" בתפריט של תיקייה כדי לשמור אותה בראש סרגל הצד.
organize-favorite-not-here = לא מוצג: החשבון או התיקייה שלו אינם כאן, או שאינם בסביבת העבודה הזו
organize-favorite-move-down = @הזזה למטה

organize-includes-mail-similar-in-meaning = כולל דואר דומה במשמעות

## Rules that send mail to an extension, and Settings → Rules & Layout's
## Extensions: programs handed a message as typed JSON (extension.json)

organize-run-extension = שליחה להרחבה

organize-no-extensions-yet = עדיין לא הותקנו הרחבות במחשב הזה: ראו "הרחבות" למטה.

organize-extension-caption = ההרחבה מקבלת את השולח, הנמענים, הנושא והתאריך של ההודעה, ואת מה ש-extension.json שלה מתיר לה לקרוא. התשובה שלה יכולה רק לסמן, לסמן בכוכב, לתייג או להוסיף הערה, כפי ש-extension.json שלה מתיר.

organize-extension-not-installed-here = ההרחבה שלו אינה מותקנת במחשב הזה

organize-extension-not-allowed-here = ההרחבה שלו אינה רצה במחשב הזה עד שתתירו אותה
organize-run-plugin = שליחה לתוסף
organize-no-plugin-rules = אף תוסף מותר עדיין לא מציע משהו לכללים: ראו הגדרות ← תוספים.
organize-plugin-caption = התוסף מקבל את השולח, הנמענים, הנושא והתאריך של ההודעה, ואת מה שהגדרות ← תוספים מאפשרות לו לקרוא. התשובה שלו יכולה רק לסמן, לסמן בכוכב, להוסיף תווית או הערה, כפי שאפשרתם.
organize-plugin-not-installed-here = התוסף שלו לא מותקן במכשיר הזה
organize-plugin-not-allowed-here = התוסף שלו לא מותר במכשיר הזה: ראו הגדרות ← תוספים

organize-extensions-title = הרחבות

# $path: the folder extensions are installed in
organize-extensions-none = עדיין אין הרחבות. הרחבה היא תיקייה ב-{ $path } ובה extension.json שמציין את התוכנית שלה ומה היא רשאית לקרוא ולעשות: אפליקציית הערות, מערכת מעקב תקלות או CRM יכולים אז לקבל הודעות מכללים ומהתפריט של הודעה, כ-JSON מוגדר.

# $path: the folder extensions are installed in
organize-extensions-intro = הרחבות הן תיקיות ב-{ $path }. כל אחת רצה רק אחרי שהתרתם אותה כאן, ושואלת שוב אם extension.json שלה משנה מה היא מריצה או מה מותר לה.

organize-extensions-confined = במחשב הזה הרחבה כותבת רק בתיקייה שלה ובאלה ש-extension.json שלה מציין, ומשתמשת ברשת רק אם ב-extension.json שלה כתוב "network": true.

organize-extensions-confined-files = במחשב הזה הרחבה כותבת רק בתיקייה שלה ובאלה ש-extension.json שלה מציין; המערכת הזו אינה יכולה למנוע ממנה גישה לרשת.

organize-extensions-not-confined = המערכת הזו אינה יכולה להגביל הרחבה לתיקיות שלה או למנוע ממנה גישה לרשת: היא רצה עם ההרשאות שלכם, כמו כל תוכנית שאתם מתקינים.

organize-extensions-uses-network = משתמשת ברשת.

# $places: folders, as a list
organize-extensions-writes-to = כותבת אל { $places }.

organize-extensions-show-folder = הצגת התיקייה

organize-extensions-not-allowed = לא מותרת במחשב הזה: כללים ותפריטים אינם מריצים אותה.

organize-extensions-reads-envelope = השולח, הנמענים, הנושא והתאריך

organize-extensions-reads-text = הטקסט של ההודעה

organize-extensions-reads-source = ההודעה כולה

organize-extensions-writes-mark = לסמן כנקרא או כלא נקרא

organize-extensions-writes-star = לסמן בכוכב

organize-extensions-writes-label = להוסיף תוויות

organize-extensions-writes-note = להוסיף להערה

# $reads: what it gets, as a list; $writes: what it may do, as a list
organize-extensions-permissions = מקבלת: { $reads }. רשאית { $writes }.

organize-extensions-permissions-read-only = מקבלת: { $reads }. אינה משנה דבר.

# $name: the extension's name
organize-extensions-send-to = שליחה אל { $name }

organize-extensions-sending = שולח אל { $name }…

# $log: what the extension said it did
organize-extensions-answered = { $name }: { $log }

# $count: how many messages
organize-extensions-sent = { $count ->
    [one] ההודעה נשלחה אל { $name }.
    [two] שתי הודעות נשלחו אל { $name }.
   *[other] { $count } הודעות נשלחו אל { $name }.
}

organize-extensions-refused = { $count ->
    [one] היא ביקשה דבר אחד שאינו מותר לה, והוא הושמט.
    [two] היא ביקשה שני דברים שאינם מותרים לה, והם הושמטו.
   *[other] היא ביקשה { $count } דברים שאינם מותרים לה, והם הושמטו.
}

# A conversation's row in the message list, shown as a tree of its replies
organize-open-conversation = פתיחת השיחה

organize-close-conversation = סגירת השיחה
