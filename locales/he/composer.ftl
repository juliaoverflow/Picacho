# Picacho בעברית: תרגום של locales/en/composer.ftl

composer-recipients = נמענים
composer-cc = עותק
composer-bcc = עותק מוסתר
composer-where-replies-go = לאן תשובות הולכות
composer-subject = נושא
composer-find-an-address = חיפוש כתובת
composer-write-your-message = כתבו את ההודעה…
composer-forward = העברה
composer-reply = תשובה
composer-new-message = הודעה חדשה
composer-pasted-image = תמונה מודבקת.{ $extension }
composer-paste-without-formatting = הדבקה ללא עיצוב
composer-paste-with-formatting = הדבקה עם עיצוב
composer-choose-a-time-in-the-future = בחרו זמן בעתיד.
composer-sends-only-as-its-aliases-choose = { $email } שולח רק בתור הכינויים שלו. בחרו כינוי ב"מאת".
composer-add-at-least-one-recipient = הוסיפו לפחות נמען אחד.
composer-reply-to = Reply-To: { $e }
composer-send-unencrypted = לשלוח ללא הצפנה?
composer-send-without-the-quote = שליחה ללא הציטוט
composer-keep-editing = המשך עריכה
composer-this-message-has-no-subject = להודעה הזו אין נושא.
composer-the-message-mentions-an-attachment-but = ההודעה מזכירה קובץ מצורף, אבל דבר לא צורף.
composer-recipients-outside-organization =
    { $count ->
        [one] נמען אחד מחוץ לארגון שלכם: { $names }.
       *[other] { $count } נמענים מחוץ לארגון שלכם: { $names }.
    }
composer-recipients-outside-organization-more =
    { $count ->
        [one] נמען אחד מחוץ לארגון שלכם: { $names } ועוד { $more }.
       *[other] { $count } נמענים מחוץ לארגון שלכם: { $names } ועוד { $more }.
    }
composer-reply-goes-to-many =
    { $count ->
        [one] התשובה הזו נשלחת לאדם אחד.
       *[other] התשובה הזו נשלחת ל-{ $count } אנשים.
    }
composer-schedule-anyway = לתזמן בכל זאת?
composer-send-anyway = לשלוח בכל זאת?
composer-schedule = תזמון
composer-send = שליחה
composer-not-sent = לא נשלחה { $when }: { $send_error }
composer-scheduled-to-send-it-waits-in = מתוזמנת לשליחה { $when }. היא ממתינה בטיוטות עד אז כל עוד Picacho פתוח.
composer-dont-send-later = ביטול שליחה מאוחרת
composer-remind-me-if-no-reply = תזכורת אם אין תשובה
composer-reminds-you-if-no-reply =
    { $days ->
        [1] אם איש לא ישיב תוך יום, Picacho יזכיר לכם.
        [7] אם איש לא ישיב תוך שבוע, Picacho יזכיר לכם.
        [14] אם איש לא ישיב תוך שבועיים, Picacho יזכיר לכם.
       *[other] אם איש לא ישיב תוך { $days } ימים, Picacho יזכיר לכם.
    }
composer-remind-me-if-nobody-replies = תזכורת אם איש לא משיב
composer-dont-remind-me = ללא תזכורת
composer-rich-text = טקסט עשיר
composer-send-later = שליחה מאוחרת
composer-send-later-2 = שליחה מאוחרת
composer-no-templates-yet-write-a-message = עדיין אין תבניות. כתבו הודעה שאתם שולחים לעיתים קרובות, ושמרו אותה כאן.
composer-save-this-message-as-a-template = שמירת ההודעה הזו כתבנית
composer-write-something-first-then-save-it = כתבו משהו קודם, ואז שמרו אותו כתבנית
composer-template = תבנית
composer-attach = צירוף
composer-save-draft = שמירת טיוטה
composer-move-into-main-window = העברה לחלון הראשי
composer-restore = שחזור
composer-minimize = מזעור
composer-exit-full-size = יציאה מגודל מלא
composer-full-size = גודל מלא
composer-open-in-new-window = פתיחה בחלון חדש
composer-pop-out-reply = הוצאת התשובה לחלון נפרד
composer-save-and-close = שמירה וסגירה
composer-new-alias-for = כינוי { $label } חדש עבור { $email }
composer-removed-address = כתובת שהוסרה
composer-this-address-was-removed-from-choose = הכתובת הזו הוסרה מ-{ $email }. בחרו אחרת.
composer-sent-through = נשלחת דרך { $host }.
composer-sent-through-s-server = נשלחת דרך השרת של { $email }.
composer-choose-an-alias = בחירת כינוי
composer-sends-only-as-its-aliases-settings = { $email } שולח רק בתור הכינויים שלו (הגדרות ← העברה).
composer-no-longer-exists-choose-another-address = { $send_as } כבר אינו קיים. בחרו כתובת אחרת.
composer-sent-through-from-recipients-see = נשלחת דרך { $label } מ-{ $email }. הנמענים רואים { $email2 }.
composer-from = מאת
composer-accounts = חשבונות
composer-through = דרך { $host }
composer-through-2 = דרך { $email }
composer-aliases = כינויי { $label }
composer-sends-through = שולח דרך { $email }
composer-through-3 = { $note } · דרך { $email }
composer-no-address-matches = אין כתובת שמתאימה.
composer-to = אל
composer-reply-to-2 = Reply-To
composer-bold = מודגש
composer-italic = נטוי
composer-underline = קו תחתון
composer-strikethrough = קו חוצה
composer-code = קוד
composer-heading = כותרת
composer-bulleted-list = רשימת תבליטים
composer-numbered-list = רשימה ממוספרת
composer-quote = ציטוט
composer-link = קישור
composer-link-address = כתובת הקישור
composer-remove-link = הסרת קישור
composer-aligned-left-center = מיושר לשמאל: מרכוז
composer-centered-align-right = ממורכז: יישור לימין
composer-aligned-right-align-left = מיושר לימין: יישור לשמאל
composer-clear-formatting = ניקוי עיצוב
composer-no-spelling-suggestions = אין הצעות
composer-learn-spelling = לימוד האיות
composer-ignore-spelling = התעלמות מהאיות

composer-spelling-language = שפת האיות: { $language }

composer-spelling-automatic = אוטומטי
composer-spelling-automatic-hint = השפות של האפליקציה ושל המערכת
composer-check-spelling-in = בדיקת האיות של ההודעה הזו ב
composer-spelling-looking = מחפש מילונים…
composer-spelling-no-dictionaries = לא מותקנים מילוני איות

composer-spelling-missing = { $language } (אין מילון כאן)
composer-cut = גזירה
composer-copy = העתקה
composer-paste = הדבקה
composer-select-all = בחירת הכול
composer-preview = תצוגה מקדימה
composer-remove = הסרה
composer-sending = שולח…
composer-draft-saved = הטיוטה נשמרה
composer-editing = עורך…
composer-send-later-3 = שליחה מאוחרת…
composer-attach-files-or-drop-them-here = צירוף קבצים (או שחררו אותם כאן)
composer-templates = תבניות

composer-templates-heading = תבניות
composer-formatting-on-sent-with-bold-lists = עיצוב פועל: נשלח עם הדגשה, רשימות וקישורים
composer-plain-text-turn-formatting-on = טקסט פשוט: הפעלת עיצוב
composer-signed-with-your-openpgp-key = חתום עם מפתח ה-OpenPGP שלכם
composer-sign-with-your-openpgp-key = חתימה עם מפתח ה-OpenPGP שלכם
composer-signed-with-your-s-mime-certificate = חתום עם תעודת ה-S/MIME שלכם
composer-sign-with-your-s-mime-certificate = חתימה עם תעודת ה-S/MIME שלכם
composer-normal-priority-mark-as-important = עדיפות רגילה: סימון כחשוב
composer-high-priority-mark-as-low-priority = עדיפות גבוהה: סימון כעדיפות נמוכה
composer-low-priority-back-to-normal = עדיפות נמוכה: חזרה לרגילה
composer-encrypted-to-each-recipients-openpgp-key = מוצפן למפתח ה-OpenPGP של כל נמען
composer-encrypt-with-openpgp-picacho-looks-up = הצפנה עם OpenPGP (Picacho מחפש את המפתחות של הנמענים)
composer-encrypted-to-each-recipients-s-mime = מוצפן לתעודת ה-S/MIME של כל נמען
composer-encrypt-with-s-mime-recipients-must = הצפנה עם S/MIME (הנמענים חייבים לשלוח לכם דואר חתום)
composer-the-subject-is-encrypted-too-others = גם הנושא מוצפן (אחרים רואים “...”)
composer-encrypt-the-subject-too = הצפנת הנושא גם כן
composer-using-s-mime-switch-to-openpgp = משתמשים ב-S/MIME: מעבר ל-OpenPGP
composer-using-openpgp-switch-to-s-mime = משתמשים ב-OpenPGP: מעבר ל-S/MIME
composer-sent-as-inline-pgp = נשלח כ-PGP בתוך הטקסט (טקסט פשוט, לאפליקציות בלי PGP/MIME): מעבר ל-PGP/MIME
composer-sent-as-pgp-mime = נשלח כ-PGP/MIME: מעבר ל-PGP בתוך הטקסט עבור אפליקציות שקוראות רק אותו
composer-discard-draft = השלכת הטיוטה
composer-new-message-2 = הודעה חדשה
composer-slash-heading-1 = כותרת 1
composer-slash-heading-1-detail = כותרת גדולה של מקטע
composer-slash-heading-2 = כותרת 2
composer-slash-heading-2-detail = כותרת של מקטע
composer-slash-heading-3 = כותרת 3
composer-slash-heading-3-detail = כותרת קטנה יותר
composer-slash-bulleted-list = רשימת תבליטים
composer-slash-bulleted-list-detail = רשימה עם תבליטים
composer-slash-numbered-list = רשימה ממוספרת
composer-slash-numbered-list-detail = רשימה עם מספרים
composer-slash-quote = ציטוט
composer-slash-quote-detail = טקסט שמובדל כציטוט
composer-slash-code-block = בלוק קוד
composer-slash-code-block-detail = טקסט בגופן ברוחב קבוע, כפי שהוקלד
composer-slash-table = טבלה
composer-slash-table-detail = רשת של 2 שורות ו-3 עמודות
composer-slash-divider = מפריד
composer-slash-divider-detail = קו לרוחב ההודעה
composer-slash-emoji = אמוג'י
composer-slash-emoji-detail = בחירת אמוג'י
composer-slash-date = התאריך של היום
composer-slash-date-detail = התאריך, כתוב במלואו
composer-slash-time = השעה
composer-slash-time-detail = השעה עכשיו
composer-slash-no-match = אין פקודות שמתאימות
composer-slash-template = תבנית
composer-find = חיפוש
composer-replace-with = החלפה ב
composer-replaced =
    { $count ->
        [one] התאמה אחת הוחלפה
       *[other] { $count } התאמות הוחלפו
    }
composer-no-matches = אין התאמות
composer-match-of = { $current } מתוך { $count }
composer-previous-match = הקודם
composer-next-match = הבא
composer-match-case = התאמת רישיות
composer-replace = החלפה
composer-replace-all = החלפת הכול
composer-close-find = סגירת החיפוש
composer-find-and-replace = חיפוש והחלפה
composer-find-an-emoji = חיפוש אמוג'י
composer-recently-used = בשימוש לאחרונה
composer-no-emoji-found = לא נמצא אמוג'י
composer-insert-emoji = הוספת אמוג'י
composer-text-style = צבע, גופן וגודל טקסט
composer-automatic-color = אוטומטי
composer-no-highlight = ללא הדגשה
composer-default-font = הגופן של ההודעה
composer-normal-size = רגיל
composer-text-color = צבע טקסט
composer-highlight = הדגשה
composer-size = גודל
composer-font = גופן
composer-table = טבלה
composer-insert-table = הוספת טבלה
composer-table-size = טבלה של { $rows } × { $columns }
composer-insert-row-above = הוספת שורה מעל
composer-insert-row-below = הוספת שורה מתחת
composer-insert-column-left = הוספת עמודה משמאל
composer-insert-column-right = הוספת עמודה מימין
composer-widen-column = הרחבת עמודה
composer-narrow-column = הצרת עמודה
composer-equal-columns = רוחב עמודות שווה
composer-delete-row = מחיקת שורה
composer-delete-column = מחיקת עמודה
composer-delete-table = מחיקת הטבלה
composer-drag-column-edges = גררו את הקצוות שבין העמודות כדי לשנות את גודלן.
composer-pictures-size = תמונות: { $size }
composer-pictures-size-tip = באיזה גודל תמונות נשלחות: קטנות יותר נשלחות מהר יותר וממלאות פחות מתיבת הדואר של כולם. לחצו כדי לשנות.
composer-too-large-encrypted = ייתכן שהקבצים המצורפים האלה גדולים מדי לשליחה, ואי אפשר לשתף אותם כקישורים בהודעה מוצפנת.
composer-too-large-shared = גדולים מדי לשליחה בדואר: הקבצים הגדולים ביותר נשלחים כקישורים מ-{ $host }.
composer-too-large-set-up-cloud = ייתכן שהקבצים המצורפים האלה גדולים מדי לשליחה. הגדירו אחסון ענן בהגדרות ← כתיבה כדי לשתף אותם כקישורים.
composer-more = עוד
composer-mail-merge = מיזוג דואר
composer-mail-merge-2 = מיזוג דואר…
composer-close-mail-merge = סגירת מיזוג הדואר
composer-merge-explained = שלחו את ההודעה הזו לכל אדם בגיליון אלקטרוני שנשמר כ-CSV. הציבו את המציין של עמודה בנושא או בטקסט, וכל הודעה תקבל את הערך של אותו אדם.
composer-merge-choose = בחירת קובץ CSV…
composer-merge-other-file = קובץ אחר…
composer-merge-file =
    { $file }: { $count ->
        [one] שורה אחת
       *[other] { $count } שורות
    }
composer-merge-addresses-from = כתובות מהעמודה
composer-merge-next-column = שימוש בעמודה הבאה
composer-merge-placeholders = מציינים (מוצבים במקום הסמן)
composer-merge-preview = הודעה { $current } מתוך { $count }
composer-merge-to = אל: { $to }
composer-merge-skipped =
    { $count ->
        [one] לשורה אחת אין כתובת דואר אלקטרוני והיא מדולגת.
       *[other] ל-{ $count } שורות אין כתובת דואר אלקטרוני והן מדולגות.
    }
composer-merge-no-copies = עותק ועותק מוסתר אינם בשימוש: כל הודעה נשלחת רק לכתובת של השורה שלה.
composer-merge-no-addresses = באף שורה אין כתובת דואר אלקטרוני בעמודה שנבחרה.
composer-merge-confirm =
    { $count ->
        [one] לשלוח הודעה מותאמת אישית אחת?
       *[other] לשלוח { $count } הודעות מותאמות אישית?
    }
composer-merge-send =
    { $count ->
        [one] שליחת הודעה אחת
       *[other] שליחת { $count } הודעות
    }
composer-merge-sending = שולח { $current } מתוך { $count }…
composer-snippets = קטעי טקסט
composer-snippet = קטע טקסט
composer-save-selection-as-snippet = שמירת הבחירה כקטע טקסט
composer-select-text-for-a-snippet = בחרו קודם את הטקסט לשמירה כקטע טקסט.
composer-ask-for-read-receipt = בקשת אישור קריאה
composer-ask-for-delivery-receipt = בקשת דוחות מסירה
composer-custom-headers = כותרות מותאמות אישית
composer-custom-headers-add = הוספת כותרות מותאמות אישית…
composer-custom-headers-edit =
    { $count ->
        [one] כותרות מותאמות אישית (1)…
       *[other] כותרות מותאמות אישית ({ $count })…
    }
composer-custom-headers-summary = כותרות מותאמות אישית: { $names }
composer-custom-headers-placeholder = X-Header-Name: value
composer-custom-headers-caption = אחת בכל שורה, כמו “X-Name: value”. שמות מתחילים ב-“X-”.
composer-custom-headers-close = סגירת הכותרות המותאמות אישית
composer-edit-html = עריכת HTML
composer-html-source-back = חזרה לעורך המעוצב
composer-html-source-notice = עורכים את ה-HTML: הוא נשלח כפי שנכתב. חזרה לעורך המעוצב עשויה לפשט את מה שהוא אינו מסוגל להציג, כמו חלק מהפריסות.
composer-autocrypt-tip-encrypt = Autocrypt מציע להצפין
composer-autocrypt-tip-discourage = Autocrypt ממליץ שלא: ייתכן שחלק מהנמענים לא יקראו דואר מוצפן
composer-autocrypt-tip-disable = עדיין אין מפתח ידוע עבור חלק מהנמענים
composer-autocrypt-suggests-encrypting = כל מי שאתם כותבים לו יכול לקרוא דואר מוצפן ומעדיף אותו (Autocrypt).
composer-autocrypt-suggests-encrypting-reply = זו תשובה לדואר מוצפן, וכל מי שאתם כותבים לו יכול לקרוא דואר מוצפן: להצפין גם את התשובה?
composer-autocrypt-encrypt = הצפנה
composer-autocrypt-not-now = לא עכשיו
composer-autocrypt-discourages-encrypting = ייתכן שחלק מהנמענים לא יוכלו לקרוא דואר מוצפן: המפתח שלהם ישן (הדואר שלהם הגיע בלעדיו זמן מה) או שהגיע רק מהודעה של מישהו אחר.
composer-autocrypt-no-key-yet = עדיין אין מפתח ידוע עבור חלק מהנמענים; Picacho מחפש אותם בעת השליחה, ואומר למי אין.
composer-autocrypt-discouraged-doubt = ייתכן שחלק מהנמענים לא יוכלו לקרוא דואר מוצפן: המפתח שלהם ישן או שהגיע רק מהודעה של מישהו אחר (Autocrypt).

composer-available-times = הוספת זמנים פנויים…
composer-available-title = הוספת זמנים פנויים
composer-available-close = סגירת הזמנים הפנויים
composer-available-explained = הזמנים הפנויים שלך בשעות העבודה, מלוח השנה, נכתבים במקום הסמן.
composer-available-length = משך הפגישה
composer-available-minutes = { $minutes } דק׳
composer-available-within = בטווח של
composer-available-days = { $days ->
        [one] יום אחד
        [two] יומיים
       *[other] { $days } ימים
    }
composer-available-also-in = להציג את הזמנים גם לפי
composer-available-zone-hint = העיר או האזור שלהם (לא חובה)
composer-available-looking = בודקים את לוח השנה שלך…
composer-available-none = אין זמן פנוי בשעות העבודה שלך בטווח הזה.
composer-available-no-calendar = כדי להציע זמנים פנויים, חברו לוח שנה.
composer-available-insert = הוספה
composer-slash-available = זמנים פנויים
composer-slash-available-detail = הזמנים הפנויים שלך מלוח השנה

# Plus addressing (you+tag@domain) in From.
composer-plus-tag = +תגית
composer-plus-tag-make = שליחה מכתובת +תגית שנוצרה עבור הנמען
composer-plus-tag-another = יצירת תגית אחרת
composer-plus-tag-remove = שליחה מהכתובת בלי תגית
composer-plus-tag-placeholder = תגית
composer-plus-tag-invalid = „{ $tag }” לא יכולה להיות תגית: יש להשתמש באותיות, ספרות, „-”, „_” או „.”, עד 40.

## Writing help (src/display/composer/assist.rs)

# The footer's button and its menu's name
composer-assist = עזרה בכתיבה

composer-assist-menu-caption = פועלת על מה שבחרתם, או על כל מה שכתבתם.

# Tasks, in the menu, the slash menu and the panel's heading
composer-assist-replies = הצעת תשובות

composer-assist-expand = כתיבה מלאה

composer-assist-professional = ניסוח מקצועי

composer-assist-friendly = ניסוח ידידותי

composer-assist-concise = ניסוח תמציתי

composer-assist-proofread = הגהה

# Under each task in the slash menu
composer-assist-slash-detail = עזרה בכתיבה, במכשיר הזה

composer-assist-working = כותב במכשיר הזה…

composer-assist-stop = עצירה

composer-assist-close = סגירה

composer-assist-try-again = ניסיון חוזר

composer-assist-replace = החלפה

composer-assist-open-settings = פתיחת ההגדרות

composer-assist-unchanged = אין צורך בתיקונים.

composer-assist-ready = הצעה מוכנה.

composer-assist-replies-ready = { $count ->
        [one] הוצעה תשובה אחת.
        [two] הוצעו שתי תשובות.
       *[other] הוצעו { $count } תשובות.
    }

# Above a proofreading's changes, struck through and written in
composer-assist-changes = { $count ->
        [one] שינוי אחד
        [two] שני שינויים
       *[other] { $count } שינויים
    }

# $service: "Qwen3 1.7B", "Apple Foundation Models", "Gemini Nano"
composer-assist-written-by = נכתב על ידי { $service }. בדקו אותו לפני השליחה: הוא עלול לטעות.

composer-assist-on-device = פועלת במכשיר הזה. דבר אינו נשלח לשום מקום או נשמר.

composer-assist-not-in-html = העזרה בכתיבה פועלת על הטקסט של ההודעה, לא על HTML שנכתב ביד.

composer-assist-select-text = בחלק הזה יש תמונות, טבלאות או קווים. בחרו את הטקסט לעבוד עליו.

composer-assist-changed = הטקסט השתנה מאז שנכתב. נסו שוב.

composer-plus-tag-refused-before = השרת של כתובת זו כבר סירב לכתובות הפלוס שלה

composer-tuta-templates = תבניות Tuta

composer-tuta-knowledge-base = מאגר ידע

composer-tuta-keys-changed = { $count ->
        [one] המפתח של { $addresses } השתנה. Tuta לא תשלח עד שתאשרו אותו.
       *[other] המפתחות של { $addresses } השתנו. Tuta לא תשלח עד שתאשרו אותם.
    }

composer-tuta-keys-accept = אישור המפתחות החדשים

composer-tuta-keys-accepting = מאשר…

composer-proton-options = סיסמה ותפוגה

composer-proton-password = סיסמה לנמענים מחוץ ל-Proton

composer-proton-hint = רמז לסיסמה

composer-proton-password-caption = נמענים ש-Proton לא יכולה להצפין עבורם קוראים את ההודעה באתר של Proton עם הסיסמה הזו. מסרו להם את הסיסמה בדרך אחרת.

composer-proton-expires = מחיקה אצל כולם אחרי

composer-proton-expires-never = אף פעם

composer-proton-expires-hour = שעה אחת

composer-proton-expires-day = יום אחד

composer-proton-expires-week = שבוע אחד

composer-proton-expires-four-weeks = 4 שבועות

composer-proton-summary-both = מוגנת בסיסמה ונמחקת מעצמה אחרי השליחה

composer-proton-summary-password = מוגנת בסיסמה לנמענים מחוץ ל-Proton

composer-proton-summary-expires = נמחקת מעצמה אצל כולם אחרי השליחה

composer-tuta-options = סיסמה לנמענים מחוץ ל-Tuta

composer-tuta-password = סיסמה לנמענים מחוץ ל-Tuta

composer-tuta-password-caption = נמענים בלי Tuta קוראים את ההודעה ב-Tuta עם הסיסמה הזו. מסרו להם את הסיסמה בדרך אחרת.

composer-tuta-summary-password = מוגנת בסיסמה לנמענים מחוץ ל-Tuta

composer-server-files-title = צירוף מקובצי השרת

composer-server-files-reading = קוראים את קובצי השרת…

composer-server-files-none = עדיין אין קבצים בשרת.

composer-server-files-attach = צירוף { $name }

composer-set-expiry-date = הגדרת תאריך תפוגה…

composer-change-expiry-date = שינוי תאריך התפוגה…

composer-expiry-date = תאריך תפוגה

composer-expiry-date-2 = תאריך תפוגה

composer-set-expiry = הגדרה

composer-expires-on = פג תוקף { $when }

composer-change-expiry = שינוי

composer-remove-expiry = הסרה
