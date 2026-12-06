# Picacho בעברית: תרגום של locales/en/local-folders.ftl

local-folders-enter-a-name = הזינו שם תיקייה.
local-folders-name-too-long = שם תיקייה יכול להיות באורך של { $max } בייטים לכל היותר.
local-folders-name-characters = שם תיקייה אינו יכול להכיל / \ : * ? " < > | או תווי בקרה.
local-folders-name-dots = שם תיקייה אינו יכול להתחיל או להסתיים בנקודה.
local-folders-name-reserved = “{ $name }” הוא שם שהמחשב הזה שומר לעצמו; בחרו אחר.
local-folders-too-deep = אפשר לקנן תיקיות עד עומק { $max } לכל היותר.
local-folders-folder-exists = כבר יש כאן תיקייה בשם “{ $name }”.
local-folders-folder-missing = התיקייה המקומית { $path } כבר אינה שם.
local-folders-cant-move-into-itself = אי אפשר להעביר תיקייה לתוך עצמה או לתוך אחת מהתיקיות שלה.
local-folders-already-there = ההודעות האלה כבר בתיקייה הזו.
local-folders-cant-remove-from-mailbox = אפשר להעביר דואר מתיבת הדואר הזו לארכיון, אבל לא להסיר אותו מהשרת: ההודעות שלה נשמרות בתיקיות אחרות.
local-folders-message-missing = ההודעה הזו כבר אינה בתיקייה המקומית שלה.
local-folders-message-too-large = ההודעה הזו גדולה מדי לפתיחה.
local-folders-couldnt-write = לא ניתן לכתוב אל { $path }.
local-folders-couldnt-delete = לא ניתן למחוק את { $path }.
local-folders-location-unavailable = המיקום של התיקיות המקומיות, { $path }, אינו זמין. חברו את הדיסק שלו, או בחרו מיקום אחר.
local-folders-location-not-absolute = בחרו תיקייה לפי הנתיב המלא שלה.
local-folders-location-not-a-folder = זו אינה תיקייה.
local-folders-location-overlaps = אי אפשר לשמור את התיקיות המקומיות שם: בחרו תיקייה מחוץ לנתונים של Picacho, ולא דיסק שלם.
local-folders-location-not-empty = בחרו תיקייה ריקה, או כזו שמכילה רק תיקיות Maildir: התיקיות המקומיות מתייחסות לכל תיקייה שבה כאל דואר.
local-folders-title = תיקיות מקומיות
local-folders-more = עוד
local-folders-search = חיפוש שולחים, נמענים ונושאים
local-folders-folder-name = שם התיקייה
local-folders-new-folder = תיקייה מקומית חדשה…
local-folders-new-folder-inside = תיקייה חדשה בפנים…
local-folders-move-folder = העברת התיקייה אל…
local-folders-to-the-top = לראש
local-folders-show-in-files = הצגה במנהל הקבצים
local-folders-change-location = שינוי מיקום…
local-folders-default-location = שמירה בתיקיית הנתונים של Picacho
local-folders-choose = בחירה
local-folders-location-set = התיקיות המקומיות נשמרות כעת ב-{ $path }.
local-folders-none = עדיין אין תיקיות מקומיות. צרו אחת כדי לשמור דואר במחשב הזה, בנפרד מכל חשבון.
local-folders-intro = בחרו תיקייה. דואר שנשמר כאן אינו שייך לאף חשבון: העבירו לכאן לארכיון תיבת דואר מהתפריט שלה, או העתיקו לכאן הודעות מהן.
local-folders-all-folders = כל התיקיות
local-folders-folder-actions = פעולות תיקייה
local-folders-message-actions = פעולות הודעה
local-folders-close-preview = סגירת התצוגה המקדימה
local-folders-count =
    { $count ->
        [one] הודעה אחת
       *[other] { $shown } הודעות
    }
local-folders-picked =
    { $count ->
        [one] אחת נבחרה
       *[other] { $shown } נבחרו
    }
local-folders-none-match = אין הודעות שמתאימות לחיפוש.
local-folders-folder-empty = התיקייה הזו ריקה.
local-folders-unknown-sender = שולח לא ידוע
local-folders-from = מאת
local-folders-to = אל
local-folders-cc = עותק
local-folders-date = תאריך
local-folders-move = העברה אל…
local-folders-restore = העברה לחשבון…
local-folders-stop = עצירה
local-folders-stopped = נעצר לפני השאר
local-folders-busy = המתינו עד שזה יסתיים: { $job }
local-folders-save-file = שמירה כקובץ…
local-folders-saved-file = { $path } נשמר
local-folders-copy-to-local =
    { $count ->
        [one] העתקה לתיקייה מקומית…
       *[other] העתקה לתיקייה מקומית…
    }
local-folders-move-to-local =
    { $count ->
        [one] העברה לתיקייה מקומית…
       *[other] העברה לתיקייה מקומית…
    }
local-folders-move-to-folder =
    { $count ->
        [one] העברה לתיקייה…
       *[other] העברת הנבחרות לתיקייה…
    }
local-folders-copy-to-folder =
    { $count ->
        [one] העתקה לתיקייה…
       *[other] העתקת הנבחרות לתיקייה…
    }
local-folders-copy-to-account =
    { $count ->
        [one] העתקה לחשבון…
       *[other] העתקת הנבחרות לחשבון…
    }
local-folders-move-to-account =
    { $count ->
        [one] העברה לחשבון…
       *[other] העברת הנבחרות לחשבון…
    }
local-folders-archive-mailbox = העברה לארכיון בתיקיות מקומיות…
local-folders-new-named = תיקייה חדשה { $folder }
local-folders-new-folder-title = תיקייה מקומית חדשה
local-folders-rename-title = שינוי שם תיקייה מקומית
local-folders-create = יצירה
local-folders-new-at-top = תיקייה בראש התיקיות המקומיות.
local-folders-new-inside = תיקייה בתוך { $folder }.
local-folders-new-for-messages =
    { $count ->
        [one] תיקייה להודעה הזו, בראש התיקיות המקומיות.
       *[other] תיקייה ל-{ $shown } ההודעות האלה, בראש התיקיות המקומיות.
    }
local-folders-rename-caption = שם חדש עבור { $folder }.
local-folders-delete-folder-body =
    { $count ->
        [one] { $folder }, ההודעה האחת שבה והתיקיות שבתוכה נמחקות מהמחשב הזה לצמיתות.
       *[other] { $folder }, { $shown } ההודעות שבה והתיקיות שבתוכה נמחקות מהמחשב הזה לצמיתות.
    }
local-folders-delete-body =
    { $count ->
        [one] ההודעה הזו נמחקת מהמחשב הזה לצמיתות. היא אינה נשמרת בשום מקום אחר אלא אם העתקתם אותה.
       *[other] { $shown } ההודעות האלה נמחקות מהמחשב הזה לצמיתות. הן אינן נשמרות בשום מקום אחר אלא אם העתקתם אותן.
    }
local-folders-move-title = העברה לתיקייה מקומית
local-folders-move-body =
    { $count ->
        [one] ההודעה הזו נשמרת ב-{ $folder } במחשב הזה, ואז נמחקת מהשרת שלה (ב-Gmail, מועברת לאשפה).
       *[other] { $shown } ההודעות האלה נשמרות ב-{ $folder } במחשב הזה, ואז נמחקות מהשרתים שלהן (ב-Gmail, מועברות לאשפה).
    }
local-folders-move-confirm = העברה
local-folders-archive-title = העברה לארכיון בתיקיות מקומיות
local-folders-archive-intro = שומר את { $mailbox } של { $account } במחשב הזה, כל הודעה בדיוק כפי שנמסרה, בתיקייה מקומית שאינה שייכת לאף חשבון.
local-folders-into = אל
local-folders-which = הודעות
local-folders-all-mail = הכול
local-folders-older-than =
    { $days ->
        [30] ישנות מחודש
        [90] ישנות מ-3 חודשים
        [365] ישנות משנה
        [730] ישנות משנתיים
       *[other] ישנות מ-{ $days } ימים
    }
local-folders-remove-from-server = הסרה מהשרת
local-folders-remove-caption = כל הודעה נמחקת מהשרת לאחר שנשמרה כאן (ב-Gmail, מועברת לאשפה). הודעות שכבר בתיקייה נחשבות כשמורות.
local-folders-archive-whole = תיבת הדואר כולה נרשמת קודם ברשימה בשרת, כך שגם דואר שעדיין לא הורד למחשב הזה מועבר לארכיון.
local-folders-archive = העברה לארכיון
local-folders-archive-and-remove = העברה לארכיון והסרה
local-folders-copying =
    { $count ->
        [one] מעתיק הודעה אחת אל { $place }…
       *[other] מעתיק { $shown } הודעות אל { $place }…
    }
local-folders-moving =
    { $count ->
        [one] מעביר הודעה אחת אל { $place }…
       *[other] מעביר { $shown } הודעות אל { $place }…
    }
local-folders-archiving = מעביר לארכיון אל { $place }…
local-folders-archiving-removing = מעביר לארכיון אל { $place } ומסיר מהשרת…
local-folders-importing = מייבא אל { $place }…
local-folders-restoring =
    { $count ->
        [one] מעביר הודעה אחת אל { $place }…
       *[other] מעביר { $shown } הודעות אל { $place }…
    }
local-folders-copied-to =
    { $count ->
        [one] הודעה אחת הועתקה אל { $place }
       *[other] { $shown } הודעות הועתקו אל { $place }
    }
local-folders-moved-to =
    { $count ->
        [one] הודעה אחת הועברה אל { $place }
       *[other] { $shown } הודעות הועברו אל { $place }
    }
local-folders-restored-to =
    { $count ->
        [one] הודעה אחת נוספה אל { $place }
       *[other] { $shown } הודעות נוספו אל { $place }
    }
local-folders-imported-into =
    { $count ->
        [one] הודעה אחת יובאה אל { $place }
       *[other] { $shown } הודעות יובאו אל { $place }
    }
local-folders-exported =
    { $count ->
        [one] הודעה אחת יוצאה
       *[other] { $shown } הודעות יוצאו
    }
local-folders-already-kept =
    { $count ->
        [one] אחת כבר הייתה שם
       *[other] { $shown } כבר היו שם
    }
local-folders-deleted =
    { $count ->
        [one] הודעה אחת נמחקה
       *[other] { $shown } הודעות נמחקו
    }
local-folders-deleted-folder =
    { $count ->
        [one] { $folder } והודעה אחת נמחקו
       *[other] { $folder } ו-{ $shown } הודעות נמחקו
    }
local-folders-key-missing = המפתח של התיקיות המקומיות אינו במחזיק המפתחות של המחשב הזה, ולכן אי אפשר לפתוח את ההודעות המוצפנות שלהן.
local-folders-key-not-saved = לא ניתן היה לשמור את המפתח של התיקיות המקומיות במחזיק המפתחות, ולכן דבר לא הוצפן.
local-folders-other-key = ההודעה הזו הוצפנה במחשב או בפרופיל אחר, עם מפתח שאין לזה.
local-folders-converting = מעביר את התיקיות המקומיות להצפנה של מסד הנתונים…
local-folders-converted = התיקיות המקומיות עוקבות כעת אחר ההצפנה של מסד הנתונים.
local-folders-trash-stays = אי אפשר לשנות את שם האשפה של התיקיות המקומיות, להעביר אותה או למחוק אותה; רוקנו אותה במקום זאת.
local-folders-empty-trash-body = כל מה שבאשפה של התיקיות המקומיות נמחק מהמחשב הזה לצמיתות.
local-folders-emptied =
    { $count ->
        [one] האשפה רוקנה: הודעה אחת נמחקה
       *[other] האשפה רוקנה: { $shown } הודעות נמחקו
    }
local-folders-to-trash-menu =
    { $count ->
        [one] העברה לאשפה
       *[other] העברת הנבחרות לאשפה
    }
local-folders-to-trash =
    { $count ->
        [one] הודעה אחת הועברה לאשפה
       *[other] { $shown } הודעות הועברו לאשפה
    }
local-folders-folder-to-trash-menu = העברת התיקייה לאשפה
local-folders-delete-folder-for-good = מחיקת התיקייה לצמיתות…
local-folders-folder-to-trash =
    { $count ->
        [one] { $folder } וההודעה האחת שבה הועברו לאשפה
       *[other] { $folder } ו-{ $shown } ההודעות שבה הועברו לאשפה
    }
local-folders-unlisted =
    { $count ->
        [one] לא ניתן היה לרשום ברשימה הודעה אחת בשרת והיא נותרה שם
       *[other] לא ניתן היה לרשום ברשימה { $shown } הודעות בשרת והן נותרו שם
    }
local-folders-offline = לא ניתן היה להגיע לשרת, ולכן רק דואר שבמחשב הזה הועבר לארכיון
local-folders-show-html = הצגת עיצוב
local-folders-plain-text = טקסט פשוט
local-folders-load-remote = טעינת תוכן מרוחק
local-folders-save-attachment = שמירת { $name }

## Kept in sync by another app (mbsync, isync, offlineimap)

local-folders-synced = סנכרון בידי אפליקציה אחרת (mbsync, offlineimap)

local-folders-synced-on = הקבצים של התיקיות המקומיות נשארים ללא הצפנה עבור האפליקציה שמסנכרנת אותם, ושינויים שהיא עושה מופיעים כאן תוך כדי.

local-folders-synced-off = הקבצים של התיקיות המקומיות מוצפנים שוב כל עוד הנתונים של Picacho מוצפנים.

local-folders-synced-needs-location = רק מיקום שבחרתם יכול להישמר מסונכרן על ידי אפליקציה אחרת.

local-folders-layout-nested = תיקיות בתוך תיקיות (mbsync “Verbatim”)

local-folders-layout-maildir-plus = Maildir++: תיבת הדואר הנכנס בראש, .Folder.Subfolder

local-folders-layout-flat = שטוח: Folder.Subfolder (offlineimap)

local-folders-name-dots-flat = שמות תיקיות אינם יכולים להכיל נקודה כאן: המיקום הזה מפריד בין תיקיות בנקודות.

local-folders-inbox-is-the-root = במיקום Maildir++ תיבת הדואר הנכנס היא המיקום עצמו: אין בה תיקיות, ואסור לקרוא לתיקייה אחרת INBOX.

local-folders-synced-zero-access = אי אפשר לשמור את ההצפנה של ההודעה הזו בתיקייה שאפליקציה אחרת מסנכרנת: היא הייתה מגיעה גלויה לשרת של אותה אפליקציה.
