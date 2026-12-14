# Picacho בעברית: תרגום של locales/en/migration.ftl

manage-backup-exported =
    גובו { $accounts ->
        [one] חשבון אחד
        [two] שני חשבונות
       *[other] { $accounts } חשבונות
    } ו-{ $settings ->
        [one] הגדרה אחת
       *[other] { $settings } הגדרות
    }.
manage-backup-imported =
    שוחזרו { $accounts ->
        [one] חשבון אחד
        [two] שני חשבונות
       *[other] { $accounts } חשבונות
    } ו-{ $settings ->
        [one] הגדרה אחת
       *[other] { $settings } הגדרות
    }.
manage-backup-with-credentials =
    { $count ->
        [one] סיסמה או מפתח אחד נכללו בהם.
       *[other] { $count } סיסמאות ומפתחות נכללו בהם.
    }
manage-backup-accounts-kept =
    { $count ->
        [one] חשבון אחד כבר היה כאן ונשאר כפי שהיה.
       *[other] { $count } חשבונות כבר היו כאן ונשארו כפי שהיו.
    }
manage-backup-damaged = הגיבוי הזה פגום, או שאינו שלם.
manage-backup-unsealed-credentials = הגיבוי הזה מכיל סיסמאות ומפתחות בלי ביטוי סיסמה שמגן עליהם, דבר ש-Picacho לעולם אינו כותב; הוא לא נקרא.
manage-backup-credentials-need-passphrase = גיבוי שיש בו סיסמאות דורש ביטוי סיסמה.
manage-backup-passphrase-too-short = ביטוי הסיסמה דורש לפחות { $min } תווים.
manage-backup-couldnt-seal = לא ניתן היה להצפין את הגיבוי.
manage-backup-too-large = הקובץ הזה גדול מדי להיות גיבוי של Picacho.
manage-backup-not-one = זה אינו גיבוי של Picacho.
manage-backup-newer-version = הגיבוי הזה נוצר על ידי Picacho חדש יותר ({ $version }). עדכנו את Picacho כדי לשחזר אותו.
manage-backup-needs-passphrase = הגיבוי הזה מוצפן. הקלידו את ביטוי הסיסמה שלו.
manage-backup-wrong-passphrase = ביטוי הסיסמה הזה אינו פותח את הגיבוי הזה.
manage-importers-files = קובצי דואר
manage-importers-ost-unsupported = אי אפשר לקרוא את הקבצים הלא מקוונים של Outlook (‎.ost). ייצאו את הדואר לקובץ PST מ-Outlook (קובץ › פתיחה וייצוא › ייבוא/ייצוא), ואז ייבאו אותו.
manage-importers-nothing-found = לא נמצאו דואר, חשבונות, פנקסי כתובות או יומנים ב-{ $path }.
manage-importers-no-folder = לא ניתן היה ליצור בשרת את התיקייה לדואר המיובא.
manage-importers-imported-mail =
    יובאו { $count ->
        [one] הודעה אחת
       *[other] { $count } הודעות
    } מ-{ $mailboxes ->
        [one] תיבת דואר אחת
       *[other] { $mailboxes } תיבות דואר
    }.
manage-importers-skipped =
    { $count ->
        [one] הודעה אחת הושמטה.
       *[other] { $count } הודעות הושמטו.
    }
manage-importers-failed = חלק לא ניתן היה לייבא: { $error }
manage-importers-in-local-folders = הן בתיקיות המקומיות, ב-“{ $folder }”.
manage-importers-already =
    { $count ->
        [one] הודעה אחת כבר הייתה שם ולא יובאה שוב.
       *[other] { $count } הודעות כבר היו שם ולא יובאו שוב.
    }
manage-importers-marked-deleted =
    { $count ->
        [one] הודעה אחת שסומנה כנמחקה באפליקציה האחרת נשמרה.
       *[other] { $count } הודעות שסומנו כנמחקות באפליקציה האחרת נשמרו.
    }
manage-importers-personal-address-book = פנקס כתובות אישי
manage-importers-collected-addresses = כתובות שנאספו
manage-importers-apple-full-disk-access = לא ניתן היה לקרוא את התיקייה של Apple Mail. כדי לייבא ממנה, אפשרו ל-Picacho גישה מלאה לדיסק בהגדרות המערכת › פרטיות ואבטחה, ואז חפשו שוב.
manage-importers-on-my-mac = ב-Mac שלי
manage-importers-apple-account = חשבון { $n }
manage-importers-apple-contacts = אנשי קשר
manage-importers-pst-unreadable = לא ניתן היה לקרוא את הקובץ הזה כקובץ נתונים של Outlook (PST): { $error }
manage-importers-pst-folder-gone = התיקייה הזו כבר אינה בקובץ הנתונים של Outlook.
manage-importers-archive-unreadable = לא ניתן היה לקרוא את הארכיון הזה: { $error }
manage-importers-archive-encrypted = הארכיון הזה מוצפן בסיסמה, ש-Picacho אינו יכול לפתוח. פרקו אותו קודם עם הסיסמה, ואז בחרו את התיקייה שנוצרה.
manage-importers-archive-entry-gone = הקובץ הזה כבר אינו בארכיון.
manage-importers-archive-entry-too-large = קובץ בארכיון גדול מדי לייבוא.
manage-importers-olm-unreadable = לא ניתן היה לקרוא את הקובץ הזה כארכיון של Outlook ל-Mac (‎.olm): { $error }
manage-importers-olm-on-my-computer = במחשב שלי
manage-importers-evolution-on-this-computer = במחשב הזה
manage-importers-evolution-personal = אישי
manage-importers-evolution-old-address-book = פנקסי הכתובות של Evolution הם מגרסה ישנה מ-3.8, שאי אפשר לקרוא את הקבצים שלה. ייצאו אותם כקובצי vCard מ-Evolution (קובץ › שמירת פנקס הכתובות כ-vCard), ואז ייבאו אותם באנשי הקשר.
manage-importers-kmail-local-folders = תיקיות מקומיות
manage-importers-kmail-akonadi = KMail שומר את הדואר של חשבונות IMAP במסד הנתונים של Akonadi, שאינו נקרא: הוא חוזר מהשרת לאחר שהחשבון מוגדר כאן.
manage-importers-takeout-gmail = Gmail
manage-importers-takeout-tasks = משימות
manage-importers-takeout-unreadable = לא ניתן היה לקרוא את תיבת הדואר הזו של Google Takeout: { $error }
manage-importers-thunderbird-calendar = יומן
manage-importers-thunderbird-calendar-old = יומן ה-Thunderbird הזה הוא מגרסה ישנה מ-Thunderbird 3, שאי אפשר לקרוא את היומנים שלה. פתחו אותו קודם ב-Thunderbird חדש יותר, או ייצאו אותו כקובץ ‎.ics וייבאו אותו ביומן.
manage-importers-thunderbird-keys-unreadable = לא ניתן היה לקרוא את מפתחות ה-OpenPGP של Thunderbird.
manage-importers-thunderbird-primary-password = המפתחות של Thunderbird מוגנים בסיסמה הראשית שלו. הקלידו אותה, ואז ייבאו שוב את המפתחות.
manage-importers-imported-calendars =
    יובאו { $events ->
        [one] אירוע אחד
       *[other] { $events } אירועים
    } ו-{ $tasks ->
        [one] משימה אחת
       *[other] { $tasks } משימות
    }.
manage-importers-calendar-already =
    { $count ->
        [one] אחד כבר היה ביומן ונשאר כפי שהיה.
       *[other] { $count } כבר היו ביומן ונשארו כפי שהיו.
    }
manage-importers-calendar-left-out =
    { $count ->
        [one] פריט אחד לא ניתן היה לקרוא והוא הושמט.
       *[other] { $count } פריטים לא ניתן היה לקרוא והם הושמטו.
    }
manage-importers-calendar-failed =
    { $count ->
        [one] היומן לא קיבל פריט אחד.
       *[other] היומן לא קיבל { $count } פריטים.
    }
manage-importers-imported-rules =
    { $count ->
        [one] כלל אחד נוסף.
       *[other] { $count } כללים נוספו.
    }
manage-importers-rules-already =
    { $count ->
        [one] אחד כבר היה שם.
       *[other] { $count } כבר היו שם.
    }
manage-importers-rules-waiting =
    { $count ->
        [one] אחד מיועד לחשבון שעדיין לא הוגדר: הגדירו אותו, ואז ייבאו שוב את המסננים.
       *[other] { $count } מיועדים לחשבונות שעדיין לא הוגדרו: הגדירו אותם, ואז ייבאו שוב את המסננים.
    }
manage-importers-rules-left-out =
    { $count ->
        [one] מסנן אחד בודק או עושה מה שכללים לא יכולים, והושמט.
       *[other] { $count } מסננים בודקים או עושים מה שכללים לא יכולים, והושמטו.
    }
manage-settings-sync-no-account = החשבון הזה כבר אינו ב-Picacho.
manage-settings-sync-account-cant = אי אפשר לשמור הגדרות בשרת של { $email }: בחרו חשבון שאינו POP3.
manage-settings-sync-choose-account-first = בחרו קודם את החשבון שדרכו מסנכרנים הגדרות.
manage-settings-sync-needs-passphrase = הגדרות מסונכרנות מוצפנות. הזינו את ביטוי הסיסמה לסנכרון שקבעתם במחשב האחר כדי לסנכרן אותן כאן.
manage-settings-sync-wrong-passphrase = הגדרות מסונכרנות מוצפנות בביטוי סיסמה אחר: ייתכן שהוא שונה במחשב אחר. הזינו אותו כאן כדי להמשיך לסנכרן.
manage-settings-sync-damaged = לא ניתן היה לפענח את ההגדרות המסונכרנות בשרת: הן שונו שם. דבר לא נלקח או נכתב מעליו.
manage-settings-sync-passphrase-too-short = ביטוי הסיסמה לסנכרון דורש לפחות { $min } תווים.
manage-settings-sync-passphrase-too-long = ביטוי הסיסמה לסנכרון ארוך מדי.
manage-settings-sync-couldnt-seal = לא ניתן היה להצפין את ההגדרות המסונכרנות.
manage-shared-list-too-long = מה ש-Picacho שומר בשרת ארוך מדי לקריאה.
manage-shared-list-unreadable = לא ניתן היה לקרוא את מה ש-Picacho שומר בשרת; ייתכן שהוא מגרסה חדשה יותר של Picacho.
manage-shared-remove-old-notes = הסרת הערות שאינו זקוק להן עוד
manage-maildir-bad-reference = הודעה שמורה מפנה לקובץ מחוץ לתיקיית ה-Maildir של Picacho.
manage-maildir-file-missing = קובץ ההודעה { $path } חסר.
manage-maildir-couldnt-write = לא ניתן היה לכתוב קובץ הודעה ב-{ $path }.
manage-maildir-not-while-encrypted = אחסון Maildir שומר הודעות כקבצים קריאים, ולכן אינו זמין כל עוד מסד הנתונים מוצפן.
migration-profiles = פרופילים
migration-profiles-caption = כל פרופיל שומר את החשבונות, ההגדרות והדואר שלו במחשב הזה, ונפתח כ-Picacho נפרד. אפשר גם להפעיל את Picacho עם שם של פרופיל: picacho --profile Work.
migration-profile-name = שם הפרופיל
migration-profile-made = הפרופיל “{ $name }” נוצר.
migration-profile-opening = פותח את “{ $name }”…
migration-profile-is-this-one = זה הפרופיל הפתוח עכשיו. פתחו פרופיל אחר כדי להסיר את זה.
migration-this-profile = { $name } (זה)
migration-open = פתיחה
migration-save-name = שמירת השם
migration-add-existing = הוספת תיקייה…
migration-cancel = ביטול
migration-ask-caption = מציג את מנהל הפרופילים לפני שה-Picacho נפתח. הפעלת Picacho עם ‎-P מציגה אותו פעם אחת.
migration-backup = גיבוי
migration-backup-caption = גיבוי מכיל את ההגדרות, הכללים, החתימות, אנשי הקשר והיומנים ששמורים כאן, ואת החשבונות שלכם, כך שמחשב או פרופיל אחר יכולים להתחיל מהמקום שבו זה עומד. הדואר אינו כלול: הוא חוזר מהשרתים שלכם.
migration-passphrase = ביטוי סיסמה
migration-passphrase-caption = מצפין את הגיבוי. נדרש לשחזורו, לכן שמרו אותו במקום בטוח.
migration-include-credentials = הכללת סיסמאות ומפתחות
migration-include-credentials-caption = הסיסמאות והכניסות של החשבונות שלכם, מפתחות OpenPGP ו-S/MIME, וסיסמאות היומן ופנקס הכתובות, כך שלא יהיה צורך להיכנס שוב. דורש ביטוי סיסמה.
migration-export = גיבוי…
migration-restore = שחזור…
migration-restore-from = שחזור { $name }
migration-restore-caption = חשבונות שכבר כאן נשארים כפי שהם; הגדרות הגיבוי מחליפות את אלה.
migration-restore-settings = הגדרות, כללים ורשימות
migration-restore-accounts = חשבונות
migration-restore-credentials = סיסמאות ומפתחות
migration-restore-now = שחזור
migration-working = עובד…
migration-other-apps = ייבוא מאפליקציה אחרת
migration-other-apps-caption = מביא חשבונות, דואר ששמור במחשב הזה, פנקסי כתובות, יומנים ומשימות מ-Thunderbird, Apple Mail, Outlook (קובצי PST), Outlook ל-Mac (ארכיוני ‎.olm), Evolution ו-KMail, דואר, אנשי קשר, יומנים ומשימות מהורדת Google Takeout, ואת המסננים של Thunderbird, Evolution ו-KMail ואת מפתחות ה-OpenPGP של Thunderbird. דבר באפליקציה האחרת אינו משתנה.
migration-scan = חיפוש אפליקציות דואר
migration-looking = מחפש…
migration-choose = בחירת תיקייה או קובץ…
migration-nothing-found = לא נמצאו פרופילים של Thunderbird, Apple Mail, Outlook, Evolution או KMail. בחרו במקום זאת תיקיית פרופיל, קובץ PST או ‎.olm, הורדת Google Takeout או קובצי דואר לייבוא.
migration-set-up = הגדרה…
migration-account-added = נוסף
migration-mailboxes = תיבות דואר ששמורות במחשב הזה
migration-mailboxes-caption = כל אחת נכנסת לתיקייה באותו שם בשרת (דואר נכנס, דואר שנשלח, אשפה וכדומה לתיקיות שלהן), והשאר בתוך “Imported”.
migration-mailboxes-local-caption = כל אחת נכנסת לתיקייה באותו שם בתוך “Imported” בתיקיות המקומיות, ונשמרת באותו עץ כמו באפליקציה האחרת.
migration-messages =
    { $count ->
        [one] הודעה אחת
        [two] שתי הודעות
       *[other] { $count } הודעות
    }
migration-size = { $size } MB
migration-toggle-all = בחירת הכול או כלום
migration-into = אל
migration-into-caption = המקום שבו נשמר הדואר המיובא: השרת של חשבון, או התיקיות המקומיות במחשב הזה, שאינן שייכות לאף חשבון.
migration-into-local-folders = תיקיות מקומיות
migration-import-mail = ייבוא דואר
migration-importing = מייבא תיבת דואר { $at } מתוך { $total }…
migration-stop = עצירה
migration-choose-account = בחרו חשבון או תיקיות מקומיות שאליהם לייבא את הדואר.
migration-choose-mailboxes = בחרו לפחות תיבת דואר אחת לייבוא.
migration-contacts =
    { $count ->
        [one] איש קשר אחד
       *[other] { $count } אנשי קשר
    }
migration-import-contacts = ייבוא אנשי קשר
migration-contacts-imported =
    { $count ->
        [one] איש קשר אחד יובא.
       *[other] { $count } אנשי קשר יובאו.
    }
migration-calendars =
    { $events ->
        [one] אירוע אחד
       *[other] { $events } אירועים
    } ו-{ $tasks ->
        [one] משימה אחת
       *[other] { $tasks } משימות
    }
migration-where-new-ones-go = לאן נכנסים החדשים
migration-events-into = אירועים אל
migration-events-into-caption = היומן שאליו נכנסים האירועים. אירוע שכבר שם מוחלף, כך שייבוא חוזר אינו מוסיף דבר פעמיים; איש אינו מקבל הזמנות.
migration-tasks-into = משימות אל
migration-tasks-into-caption = רשימת המשימות שאליה נכנסות המשימות; אלה שהושלמו נכנסות ל"הושלמו".
migration-import-calendars = ייבוא יומנים
migration-importing-calendar = מייבא יומן { $at } מתוך { $total }…
migration-rules =
    { $count ->
        [one] מסנן אחד ככלל
       *[other] { $count } מסננים ככללים
    }
migration-import-rules = ייבוא מסננים
migration-keys =
    מפתחות OpenPGP: { $own ->
        [one] אחד משלכם
       *[other] { $own } משלכם
    } ו-{ $others ->
        [one] אחד של אנשים אחרים
       *[other] { $others } של אנשים אחרים
    }
migration-keys-caption = המפתחות שלכם והמפתחות של אנשים שאתם כותבים להם. מפתחות ש-Thunderbird קיבל מהימנים; האחרים נשמרים כלא מאומתים.
migration-keys-caption-protected = המפתחות שלכם נפתחים בביטוי הסיסמה ש-Thunderbird שומר עבורם. אם Thunderbird מבקש סיסמה ראשית, או שלמפתח יש ביטוי סיסמה משלו, הקלידו אותו כאן.
migration-key-password = סיסמה ראשית או ביטוי סיסמה
migration-import-keys = ייבוא מפתחות
migration-keys-imported =
    יובאו { $own ->
        [one] אחד מהמפתחות שלכם
       *[other] { $own } מהמפתחות שלכם
    } ו-{ $others ->
        [one] מפתח אחד של אנשים אחרים
       *[other] { $others } מפתחות של אנשים אחרים
    }.
migration-keys-undecided =
    { $count ->
        [one] אחד עדיין לא התקבל ב-Thunderbird ונשמר כלא מאומת.
       *[other] { $count } עדיין לא התקבלו ב-Thunderbird ונשמרים כלא מאומתים.
    }
migration-keys-rejected =
    { $count ->
        [one] מפתח אחד שנדחה ב-Thunderbird הושמט.
       *[other] { $count } מפתחות שנדחו ב-Thunderbird הושמטו.
    }
migration-keys-need-primary-password =
    { $count ->
        [one] אחד מהמפתחות שלכם דורש את הסיסמה הראשית של Thunderbird: הקלידו אותה, ואז ייבאו שוב.
       *[other] { $count } מהמפתחות שלכם דורשים את הסיסמה הראשית של Thunderbird: הקלידו אותה, ואז ייבאו שוב.
    }
migration-keys-locked =
    { $count ->
        [one] לאחד מהמפתחות שלכם יש ביטוי סיסמה משלו: הקלידו אותו, ואז ייבאו שוב.
       *[other] ל-{ $count } מהמפתחות שלכם יש ביטויי סיסמה משלהם: הקלידו אותם אחד אחד, וייבאו שוב אחרי כל אחד.
    }
migration-keys-unreadable =
    { $count ->
        [one] מפתח אחד לא ניתן היה לקרוא.
       *[other] { $count } מפתחות לא ניתן היה לקרוא.
    }
migration-settings-sync = סנכרון הגדרות
migration-sync-caption = שומר על אותן הגדרות Picacho בכל אחד מהמחשבים שלכם, דרך אחד החשבונות שלכם: הן נשמרות באופן פרטי בשרת שלו, שם רק ה-Picacho שלכם קורא אותן.
migration-sync-through = סנכרון הגדרות דרך
migration-sync-through-caption = בחרו את אותו חשבון בכל מחשב.
migration-sync-off-choice = כבוי
migration-sync-appearance = מראה
migration-sync-appearance-caption = בהיר או כהה, ערכת הנושא וצבע ההדגשה, תנועה וניגודיות, סרגלי כלים וגודל טקסט.
migration-sync-reading = קריאה ופרטיות
migration-sync-reading-caption = שפה, מיון, ניקוי קישורים ואזהרות, לוגואים של שולחים, אתרים מהימנים, ברירות מחדל של קריאה ואפשרויות הדפסה.
migration-sync-organizing = כללים ובקרת דואר נכנס
migration-sync-organizing-caption = כללים, שולחים חסומים, חיפושים שמורים, VIP, מסנן השולחים, קטגוריות הדואר הנכנס ושמירה על קשר.
migration-sync-last = סונכרן לאחרונה { $when }
migration-sync-not-yet = עדיין לא סונכרן
migration-sync-now = סנכרון עכשיו
migration-sync-on = סנכרון ההגדרות פועל.
migration-sync-off = סנכרון ההגדרות כבוי.
migration-synced = ההגדרות סונכרנו.
migration-sync-encryption = הצפנה
migration-sync-encryption-off-caption = קבעו ביטוי סיסמה כדי להצפין במחשב הזה את ההגדרות המסונכרנות לפני שהן מגיעות לשרת. אז אפשר לסנכרן גם סביבות עבודה, כללי ניקוי תיקיות, מה שהבינה המלאכותית המקומית למדה ואת מסנן הזבל. השתמשו באותו ביטוי סיסמה בכל מחשב: אי אפשר לשחזר אותו.
migration-sync-encryption-on-caption = ההגדרות המסונכרנות מוצפנות בביטוי הסיסמה שלכם במחשב הזה: השרת שומר רק מה שהוא לא יכול לקרוא. השתמשו באותו ביטוי סיסמה בכל מחשב.
migration-sync-passphrase = ביטוי סיסמה לסנכרון
migration-sync-encrypt = הצפנה
migration-sync-change-passphrase = שינוי ביטוי הסיסמה
migration-sync-turn-off-encryption = כיבוי ההצפנה
migration-sync-encrypted = סנכרון ההגדרות מוצפן.
migration-sync-passphrase-changed = ביטוי הסיסמה לסנכרון שונה. הזינו את החדש במחשבים האחרים שלכם.
migration-sync-unencrypted = סנכרון ההגדרות כבר אינו מוצפן במחשב הזה.
migration-sync-workspaces = סביבות עבודה
migration-sync-workspaces-caption = סביבות עבודה, החשבונות שלהן (לפי כתובת), יומנים, התראות ולוחות זמנים.
migration-sync-cleanup = כללי ניקוי
migration-sync-cleanup-caption = כללי ניקוי תיקיות, ריקון האשפה והספאם בסגירה, וארכוב לפי תאריך.
migration-sync-local-ai = למידה של בינה מלאכותית מקומית
migration-sync-local-ai-caption = איך מיינתם דואר לקטגוריות של הדואר הנכנס, והתשובות המוצעות שבחרתם או דחיתם.
migration-sync-junk = מסנן זבל
migration-sync-junk-caption = ההגדרות של מסנן הזבל, והדואר שסימנתם כזבל או כתקין: כל מחשב לומד מהעותק שלו.
migration-sync-notebooks = מחברות
migration-sync-notebooks-caption = המחברות שבמחשב הזה וההערות שלהן, החדשות תחילה, כמה שנכנס (2 MB דחוס). למחברות בשרתי CalDAV יש את השרת שלהן.
migration-sync-notebooks-left-out =
    { $count ->
        [one] המחברות שבמחשב הזה וההערות שלהן. הערה ישנה אחת אינה נכנסת (2 MB דחוס) ונשארת במחשב הזה.
       *[other] המחברות שבמחשב הזה וההערות שלהן. { $count } הערות ישנות אינן נכנסות (2 MB דחוס) ונשארות במחשב הזה.
    }
migration-storage = אחסון
migration-maildir = שמירת דואר שהורד כקובצי Maildir
migration-maildir-caption = כל הודעה נשמרת כקובץ בתיקיית Maildir, ש-mutt, notmuch וכלי גיבוי קוראים, ולא בתוך מסד הנתונים של Picacho. החיפוש והרשימות של Picacho פועלים אותו דבר.
migration-maildir-on = דואר שהורד נשמר כעת כקובצי Maildir.
migration-maildir-off = דואר שהורד נשמר כעת במסד הנתונים.
migration-maildir-moving-out =
    מעביר { $count ->
        [one] הודעה אחת
       *[other] { $count } הודעות
    } לקובצי Maildir…
migration-maildir-moving-in =
    מעביר { $count ->
        [one] הודעה אחת
       *[other] { $count } הודעות
    } בחזרה למסד הנתונים…
migration-maildir-kept =
    { $count ->
        [one] הודעה אחת נשמרת כקובץ Maildir.
       *[other] { $count } הודעות נשמרות כקובצי Maildir.
    }
migration-maildir-in-database = דואר שהורד נשמר במסד הנתונים של Picacho.
migration-show-folder = הצגת התיקייה
migration-restore-or-import = שחזור גיבוי או ייבוא מאפליקציה אחרת
manage-archive-folder-name = ארכיון Picacho
manage-archive-calendar = יומן
manage-archive-untitled-note = הערה ללא כותרת
manage-archive-readme = הארכיון הזה נוצר על ידי Picacho. הדואר נמצא ב-“Mail”, תיקייה לכל חשבון, וכל תיקיית דואר היא קובץ mbox (תתי-התיקיות שלה בתיקייה באותו שם לצדה), שאפשר לייבא ב-Thunderbird, Apple Mail, mutt ו-Picacho. “Local Folders” מכילה את הדואר ששמור באותו מחשב, באותו אופן. יומנים ומשימות הם קובצי iCalendar (‎.ics), אנשי קשר הם קובצי vCard (‎.vcf), והערות הן קובצי יומן iCalendar וקובצי Markdown. “settings.picacho-backup” משחזר את ההגדרות והחשבונות בהגדרות ← גיבוי וסנכרון. “manifest.json” אומר מה נמצא איפה.
manage-archive-made =
    הועברו לארכיון { $messages ->
        [one] הודעה אחת
       *[other] { $messages } הודעות
    } ב-{ $mailboxes ->
        [one] תיבת דואר אחת
       *[other] { $mailboxes } תיבות דואר
    }, { $events ->
        [one] אירוע או משימה אחת
       *[other] { $events } אירועים ומשימות
    }, { $contacts ->
        [one] איש קשר אחד
       *[other] { $contacts } אנשי קשר
    } ו-{ $notes ->
        [one] הערה אחת
       *[other] { $notes } הערות
    }.
manage-archive-left-out =
    { $count ->
        [one] הודעה אחת לא ניתן היה לקרוא והיא הושמטה.
       *[other] { $count } הודעות לא ניתן היה לקרוא והן הושמטו.
    }
manage-archive-not-listed =
    { $count ->
        [one] השרת לא הצליח לרשום הודעה אחת, שאינה בארכיון.
       *[other] השרתים לא הצליחו לרשום { $count } הודעות, שאינן בארכיון.
    }
manage-archive-offline =
    { $count ->
        [one] לא ניתן היה להגיע לשרת של חשבון אחד: הדואר שבמחשב הזה הועבר לארכיון.
       *[other] לא ניתן היה להגיע לשרתים של { $count } חשבונות: הדואר שבמחשב הזה הועבר לארכיון.
    }
manage-archive-not-sealed-archive = זה אינו ארכיון מוצפן של Picacho.
manage-archive-damaged = הארכיון הזה פגום, או שאינו שלם.
manage-archive-newer-version = הארכיון הזה נוצר על ידי Picacho חדש יותר ({ $version }). עדכנו את Picacho כדי לפתוח אותו.
manage-archive-needs-passphrase = הקלידו קודם את ביטוי הסיסמה של הארכיון בשדה ביטוי סיסמה.
manage-archive-wrong-passphrase = ביטוי הסיסמה הזה אינו פותח את הארכיון הזה.
manage-backup-schedule-off = כבוי
manage-backup-schedule-daily = יומי
manage-backup-schedule-weekly = שבועי
manage-backup-schedule-settings = הגדרות וחשבונות
manage-backup-schedule-everything = הכול
manage-backup-schedule-needs-passphrase = גיבויים מתוזמנים מוצפנים: שמרו קודם ביטוי סיסמה עבורם.
manage-backup-schedule-choose-folder = בחרו תיקייה לגיבויים.
manage-backup-schedule-folder-unwritable = אי אפשר לכתוב לתיקיית הגיבויים.
manage-backup-schedule-no-cloud = לא הוגדר אחסון ענן. הגדירו אחד בהגדרות ← כתיבה ← קבצים מצורפים גדולים.
manage-backup-schedule-cloud-unsupported = אי אפשר להשתמש באחסון הענן הזה במכשיר הזה.
migration-archive = ארכיון מלא
migration-archive-caption = הכול בקובץ ZIP אחד: הדואר של כל החשבונות שלכם בכל תיקייה, שמור בעץ שלו, עם הקבצים המצורפים, תיקיות מקומיות, יומנים ומשימות, אנשי קשר, הערות והגדרות. דואר שעדיין לא הורד מורד לשם כך, ומשוחרר שוב לאחר שנכתב. עם ביטוי סיסמה הארכיון מוצפן, ונפתח כאן שוב לקובץ ה-ZIP שלו.
migration-archive-export = ייצוא ארכיון…
migration-archive-open = פתיחת ארכיון מוצפן…
migration-archive-opened = הארכיון נפתח לקובץ ZIP.
migration-archiving = מעביר לארכיון תיבת דואר { $at } מתוך { $total }…
migration-schedule = גיבויים מתוזמנים
migration-schedule-caption = Picacho מגבה מעצמו, מוצפן בביטוי הסיסמה ששמור כאן, בזמן שהוא פתוח או רץ ברקע, ושומר את הגיבויים החדשים ביותר.
migration-schedule-how-often = באיזו תדירות
migration-schedule-what = מה
migration-schedule-settings-caption = הגדרות, כללים, חתימות, אנשי קשר ויומנים ששמורים כאן, וחשבונות: קטן ומהיר.
migration-schedule-everything-caption = ארכיון מלא: כל הדואר, היומנים, אנשי הקשר, ההערות וההגדרות. הוא יכול להיות גדול ולקחת זמן.
migration-schedule-where = לאן
migration-schedule-folder = תיקייה
migration-schedule-cloud = אחסון ענן
migration-schedule-no-folder = עדיין לא נבחרה תיקייה.
migration-schedule-device-folder = ב-קבצים › ב-iPhone שלי › Picacho › Backups.
migration-schedule-choose-folder = בחירת תיקייה…
migration-schedule-cloud-caption = בתיקייה “Backups” של { $place }.
migration-schedule-cloud-none = הגדירו קודם אחסון ענן בהגדרות ← כתיבה ← קבצים מצורפים גדולים.
migration-schedule-keep = שמירה
migration-schedule-keep-caption = כמה גיבויים נשמרים; ישנים יותר נמחקים.
migration-schedule-keep-all = הכול
migration-schedule-credentials-caption = הסיסמאות והכניסות של החשבונות שלכם, והמפתחות שלכם, בכל גיבוי.
migration-schedule-passphrase = ביטוי סיסמה לגיבוי
migration-schedule-passphrase-kept = ביטוי סיסמה שמור במחזיק המפתחות של המחשב הזה. שחזור גיבוי דורש אותו, לכן שמרו אותו גם במקום בטוח.
migration-schedule-passphrase-needed = גיבויים מתוזמנים תמיד מוצפנים. שמרו את ביטוי הסיסמה שבו הם מוצפנים; שחזור דורש אותו.
migration-schedule-save-passphrase = שמירת ביטוי הסיסמה
migration-schedule-change-passphrase = שינוי ביטוי הסיסמה
migration-schedule-forget-passphrase = שכחת ביטוי הסיסמה
migration-schedule-passphrase-saved = ביטוי הסיסמה נשמר עבור גיבויים מתוזמנים.
migration-schedule-now = גיבוי עכשיו
migration-schedule-making = מגבה…
migration-schedule-never = עדיין לא נוצר גיבוי.
migration-schedule-last = גיבוי אחרון { $when }, אל { $place }.
migration-schedule-failed = לא ניתן היה ליצור את הגיבוי של { $when }: { $error }
migration-schedule-made = גובה בתור { $name }, אל { $place }.
migration-schedule-already-running = גיבוי כבר נוצר.
migration-schedule-stopped = הגיבוי נעצר.
