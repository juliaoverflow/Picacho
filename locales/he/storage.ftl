# Picacho בעברית: תרגום של locales/en/storage.ftl

storage-title = אחסון

storage-caption = כמה מקום הדואר שלך תופס בשרתים ובמכשיר הזה, ומה כדאי לנקות קודם. „הסרה” מוציאה את הקבצים המצורפים מהודעה, גם בשרת, ומשאירה הערה קצרה במקום כל אחד; „ניתוק” שומר אותם קודם בקובץ.

storage-refresh = רענון

storage-measuring = מודד…

storage-measured = נמדד ב־{ $when }

storage-couldnt-measure = לא ניתן היה למדוד את האחסון: { $e }

storage-mailboxes = תיבות דואר

storage-account-here =
    { $count ->
        [one] הודעה אחת כאן, { $size }
       *[other] { $shown } הודעות כאן, { $size }
    }

storage-account-attachments = { $size } בהודעות עם קבצים מצורפים

storage-deleted-storage = { $size } מתוכו הוא דואר שנמחק והשרת עדיין שומר.

storage-server-folders = בשרת: { $folders }

storage-show-for = הצגת הרשימות עבור

storage-all-accounts = כל החשבונות

storage-on-this-device = במכשיר הזה

storage-device-total = ‏Picacho תופס { $size } במכשיר הזה

storage-database = מסד נתוני הדואר

storage-database-caption = רשימות, טקסט והגדרות, מתוכם { $size } של הודעות שהורדו.

storage-database-free = { $size } מתוכו הוא מקום פנוי שאפשר להחזיר.

storage-database-free-on-quit = { $size } מתוכו הוא מקום פנוי, שמוחזר כש־Picacho נסגר.

storage-give-back = החזרת המקום הפנוי

storage-giving-back = מחזיר…

storage-space-given-back = מסד נתוני הדואר קטן ב־{ $size }.

storage-nothing-to-give-back = עדיין לא היה מקום פנוי להחזיר. הוא מוחזר כש־Picacho נסגר.

storage-maildir = אחסון Maildir

storage-maildir-caption = הודעות שהורדו ונשמרו כקבצים, כפי שאחסון Maildir של גיבוי וסנכרון שומר אותן.

storage-local-folders-caption = דואר שנשמר במכשיר הזה, בנפרד מכל חשבון.

storage-models-caption = מודלים לקודי כניסה, תאריכים, קטגוריות וסיכומים.

storage-translation-models = מודלי תרגום

storage-translation-models-caption = השפות של Envoy Translate, לתרגום דואר במכשיר הזה.

storage-opened = קבצים מצורפים שנפתחו

storage-opened-caption = עותקים שנוצרו כדי לפתוח קבצים מצורפים ביישומים אחרים, ונוצרים מחדש לפי הצורך.

storage-clear = ניקוי

storage-clearing = מנקה…

storage-opened-cleared = נוקו { $size } של עותקי קבצים מצורפים שנפתחו.

storage-partials = הורדות שלא הסתיימו

storage-partials-caption = חלקים של הודעות גדולות שעדיין יורדות. הם מוסרים שבוע אחרי שההורדה נעצרת.

storage-manage = ניהול

storage-open = פתיחה

storage-at-least = לפחות { $size }

storage-top-senders = השולחים המובילים

storage-senders-caption = הדואר של מי תופס הכי הרבה מקום, כפי שהשרתים מודדים אותו.

storage-unknown-sender = אין שולח

storage-messages =
    { $count ->
        [one] הודעה אחת
       *[other] { $shown } הודעות
    }

storage-show-mail = הצגת הדואר

storage-largest-messages = ההודעות הגדולות ביותר

storage-largest-attachments = הקבצים המצורפים הגדולים ביותר

storage-strip-caption = „הסרה” ו„ניתוק” שואלים קודם. ההודעה נכתבת מחדש בלי הקבצים המצורפים ומוחזרת למקומה, עם הסימונים והתאריך שלה, לפני שהמקור נמחק.

storage-largest-local = הגדולות ביותר בתיקיות המקומיות

storage-nothing-here = אין כאן עדיין כלום.

storage-strip = הסרה

storage-detach = ניתוק…

storage-local-detach-body = { $names } יישמרו במקום שתבחר בשלב הבא, ואז יוסרו מקובץ ההודעה הזו. הערה בהודעה תציין היכן נשמר כל אחד. אי אפשר לבטל את הפעולה. אם ההודעה חתומה, גם החתימה שלה מוסרת.

storage-local-delete-body = { $names } יוסרו לצמיתות מקובץ ההודעה הזו, והערה קצרה תישאר במקום כל אחד. אי אפשר לבטל את הפעולה, לכן כדאי לשמור קודם את מה שרוצים לשמור. אם ההודעה חתומה, גם החתימה שלה מוסרת.

storage-local-changed = קובץ ההודעה השתנה בזמן שהקבצים המצורפים הוסרו, ולכן לא הוסר דבר. נסה שוב.

storage-deleted-messages = { $count ->
        [one] הודעה אחת ({ $shown }) בשרת מסומנת כמחוקה.
        [two] שתי הודעות ({ $shown }) בשרת מסומנות כמחוקות.
       *[other] { $shown } הודעות בשרת מסומנות כמחוקות.
    }
