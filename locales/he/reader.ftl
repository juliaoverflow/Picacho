# Picacho בעברית: תרגום של locales/en/reader.ftl

reader-names-and-more =
    { $count ->
        [one] { $names } ועוד { $shown }
       *[other] { $names } ועוד { $shown }
    }
reader-message = הודעה
reader-messages-selected =
    { $count ->
        [one] הודעה אחת נבחרה
       *[other] { $shown } הודעות נבחרו
    }
reader-unread-from =
    { $count ->
       *[other] { $shown } שלא נקראו · מאת { $who }
    }
reader-from = מאת { $who }
reader-mark-as-read = סימון כנקרא
reader-mark-as-unread = סימון כלא נקרא
reader-unstar = הסרת כוכב
reader-star = כוכב
reader-archive = ארכיון
reader-move-to-inbox = העברה לדואר הנכנס
reader-move-to-spam = העברה לספאם
reader-move-to-trash = העברה לאשפה
reader-move-to-folder = העברה לתיקייה…
reader-copy-to-folder = העתקה לתיקייה…
reader-clear-selection = ניקוי הבחירה
reader-no-message-selected = לא נבחרה הודעה
reader-message-actions = פעולות הודעה
reader-back-to-messages = @חזרה להודעות
reader-reply = תשובה
reader-reply-all = @תשובה לכולם
reader-reply-all-2 = תשובה לכולם
reader-reply-list = @תשובה לרשימה
reader-reply-list-2 = תשובה לרשימה
reader-mailing-list = רשימת תפוצה
reader-list-help = עזרה
reader-list-subscribe = הרשמה
reader-list-unsubscribe = ביטול הרשמה
reader-list-post = פרסום
reader-list-owner = בעלים
reader-list-archive = ארכיון
reader-list-on-the-web = { $kind } (אינטרנט)
reader-list-by-email = { $kind } (דואר אלקטרוני)
reader-view-in-archive = הצגה בארכיון
reader-forward = העברה
reader-open-in-new-window = @פתיחה בחלון חדש
reader-archive-message = @העברת ההודעה לארכיון
reader-snooze-until = @נודניק עד…
reader-remind-me-if-no-reply = @תזכורת אם אין תשובה…
reader-mark-read-unread = @סימון כנקרא / כלא נקרא
reader-move-to-trash-2 = @העברה לאשפה
reader-delete-permanently = @מחיקה לצמיתות…
reader-preview = תצוגה מקדימה
reader-save = שמירה
reader-failed = נכשלה
reader-delayed = התעכבה
reader-delivered = נמסרה
reader-relayed = הועברה הלאה
reader-expanded = הורחבה
reader-transferred = הועברה
reader-opaque = לא ידוע
reader-unknown = לא ידוע
reader-delivery-report = דוח מסירה
reader-this-message-is-encrypted = ההודעה הזו מוצפנת
reader-enter-your-pinal-password-to-read = הזינו את סיסמת Pinal שלכם כדי לקרוא דואר מוצפן במכשיר הזה. לאחר איפוס סיסמה, השתמשו בסיסמה הקודמת או במפתח השחזור שלכם.
reader-password-or-recovery-key = סיסמה או מפתח שחזור
reader-unlocking = מבטל נעילה…
reader-unlock = ביטול נעילה
reader-loading-message = טוען הודעה…
reader-hide-details = הסתרת פרטים
reader-show-details = הצגת פרטים
reader-message-details = פרטי ההודעה
reader-checking-the-sender = בודק את השולח…
reader-check-sender = בדיקת השולח
reader-looks-up-spf-dkim-and-dmarc = בודק SPF, DKIM, DMARC ואת לוגו המותג; ה-DNS של השולח יכול לראות מתי.
reader-couldnt-check-the-sender-no-dns = לא ניתן לבדוק את השולח (אין תשובת DNS)
reader-show-raw = הצגת המקור הגולמי
reader-light-email = הודעה בהירה
reader-dark-email = הודעה כהה
reader-formatted = מעוצב
reader-show-the-senders-formatting = הצגת העיצוב של השולח
reader-plain-text = טקסט פשוט
reader-show-the-plain-text-version = הצגת גרסת הטקסט הפשוט
reader-remote-images-and-styles-load-from = תמונות וסגנונות מרוחקים נטענים מהשרתים של השולח
reader-remote-images-are-blocked-so-senders = תמונות מרוחקות חסומות כדי ששולחים לא יידעו שפתחתם את ההודעה
reader-remote-images = תמונות מרוחקות

reader-trackers-blocked = { $count ->
        [one] נחסמה תמונת מעקב נסתרת אחת שמודיעה לשולח מתי פתחתם את ההודעה
       *[other] נחסמו { $shown } תמונות מעקב נסתרות שמודיעות לשולח מתי פתחתם את ההודעה
    }

reader-trackers-blocked-from = { $count ->
        [one] נחסם רכיב מעקב אחד שמודיע לשולח מתי פתחתם את ההודעה: { $providers }
       *[other] נחסמו { $shown } רכיבי מעקב שמודיעים לשולח מתי פתחתם את ההודעה: { $providers }
    }

reader-trackers-separator = { ", " }

reader-trackers-sites-you-blocked = אתרים שחסמתם

reader-trackers-your-address = תמונות שמכילות את כתובת הדוא״ל שלכם
reader-view-headers = הצגת כותרות
reader-view-html = הצגת HTML
reader-view-raw = הצגת המקור הגולמי
reader-couldnt-verify-the-signing-key-may = לא ניתן לאמת (ייתכן שמפתח החתימה השתנה מאז)
reader-with-domain = { $to_uppercase } עם הדומיין { $d }
reader-not-checked-use-check-sender-in = לא נבדק (השתמשו ב"בדיקת השולח" בפרטי ההודעה)
reader-not-recorded = לא נרשם
reader-message-id = מזהה ההודעה
reader-created-at = נוצרה ב
reader-from-2 = מאת
reader-sent-by = נשלחה על ידי
reader-to = אל
reader-subject = נושא
reader-domain-asks-to-failures = { $verdict } (הדומיין מבקש { $p } כשלים)
reader-note = הערה
reader-only-the-start-of-the-message = רק תחילת ההודעה חתומה; ייתכן שהטקסט שאחריה נוסף.
reader-security = אבטחה
reader-copy-to-clipboard = העתקה ללוח
reader-download-raw = הורדת המקור הגולמי
reader-this-message-has-no-html-part = להודעה הזו אין חלק HTML; היא טקסט פשוט.
reader-suggested-replies = תשובות מוצעות
reader-suggested-by-local-ai-right-click = מוצע על ידי בינה מלאכותית מקומית. לחצו לחיצה ימנית כדי להפסיק להציע זאת.
reader-couldnt-verify-key-may-have-changed = { $name } לא ניתן לאמת (ייתכן שהמפתח השתנה)
reader-conversation-messages = שיחה · { $count } הודעות
reader-to-2 = אל { $to }
reader-more-messages = עוד { $hidden } הודעות
reader-to-undisclosed-recipients = אל נמענים שלא נחשפו

reader-to-cc = אל { $to } · עותק אל { $cc }

reader-cc-only = אל נמענים שלא נחשפו · עותק אל { $cc }
reader-this-message-has-no-text-body = להודעה הזו אין גוף טקסט.
reader-hide-quoted-text = הסתרת טקסט מצוטט
reader-show-quoted-text = הצגת טקסט מצוטט
reader-show-mail-labeled = הצגת דואר עם התווית “{ $shown }”

reader-me = אני

reader-server-check = שרת:
reader-the-server-verified-the-signature = שרת הדואר אימת את חתימת ה-S/MIME.
reader-the-server-found-the-signature-isnt-valid = שרת הדואר מצא שחתימת ה-S/MIME אינה תקינה.
reader-signed-the-server-hasnt-checked-it = חתום ב-S/MIME; שרת הדואר עדיין לא בדק אותה.
reader-the-server-couldnt-check-the-signature = שרת הדואר לא הצליח לבדוק את החתימה.

reader-tls-report = דוח TLS
reader-tls-report-from = דוח TLS מאת { $organization }, { $start } עד { $end }
reader-tls-report-no-policy = ללא מדיניות
reader-tls-report-sessions = { $successes } נמסרו ב-TLS, { $failures } נכשלו

reader-converted-by =
    { $known ->
        [both] { $by } המיר חלק ב-{ $date }, מ-{ $was } ל-{ $now }.
        [date] { $by } המיר חלק ב-{ $date }, מ-{ $was }.
        [now] { $by } המיר חלק מ-{ $was } ל-{ $now }.
       *[neither] { $by } המיר חלק מ-{ $was }.
    }
reader-converted-a-server = שרת
reader-converted-another-form = צורה אחרת
reader-remote-content-for-this-sender = תוכן מרוחק עבור השולח הזה

reader-thread-show-as-tree = עץ

reader-thread-show-by-date = לפי תאריך

# The open message, where a conversation's tree lists it
reader-thread-reading = נקראת עכשיו

# A hunk of a patch in a message, quoted alone in a reply to comment under it
reader-quote-hunk = ציטוט בתשובה

reader-copy-hunk = העתקת מקטע

reader-hunk-copied = המקטע הועתק

reader-hunk-too-large-to-copy = המקטע גדול מדי עבור הלוח של Android

reader-patch-more-lines = עוד { $count } שורות של התיקון

# Bidirectional control characters ("Trojan Source") in a patch
reader-patch-reordering = בתיקון הזה יש { $count } תווים שמשנים את סדר הטקסט, וכך עלולים להסתיר מה שינוי עושה. הם מוצגים כקודים שלהם.

reader-dmarc-report = דוח DMARC
reader-dmarc-report-from = דוח DMARC מאת { $organization } על { $domain }, מ־{ $start } עד { $end }
reader-dmarc-report-totals = הודעות: { $messages }. עברו DMARC: { $passed }, נכשלו: { $failed } (בהסגר: { $quarantined }, נדחו: { $rejected })
reader-dmarc-report-policy = מדיניות הדומיין לדואר שנכשל: { $policy }, על { $percent }% ממנו
reader-dmarc-report-policy-all = מדיניות הדומיין לדואר שנכשל: { $policy }
reader-dmarc-report-policy-testing = מדיניות הדומיין לדואר שנכשל: { $policy }, במצב בדיקה
reader-dmarc-report-nonexistent = תת־דומיינים שאינם קיימים: { $policy }
reader-report-domain = דומיין
reader-report-policy = מדיניות
reader-report-successful = הצליחו
reader-report-failed = נכשלו
reader-report-failures = כשלים
reader-report-failure = כשל
reader-report-receiving-server = שרת מקבל
reader-report-sending-server = שרת שולח
reader-report-sessions = הפעלות
reader-report-messages = הודעות
reader-report-applied = הוחל
reader-report-from-domain = דומיין השולח
reader-report-pass = עבר
reader-report-fail = נכשל
reader-report-neutral = ניטרלי
reader-report-delivered = נמסר
reader-report-quarantined = בהסגר
reader-report-rejected = נדחה
reader-report-more = לא מוצגים: { $n }

reader-feedback-report = דוח משוב

reader-feedback-report-kind = { $kind ->
        [abuse] דיווח על דואר זבל
        [fraud] דיווח על הונאה
        [virus] דיווח על וירוס
        [not-spam] דיווח שאינו דואר זבל
        [auth-failure] דוח כשל אימות
        *[other] דוח משוב
    }

reader-feedback-report-says = { $kind ->
        [abuse] נמען סימן הודעה כדואר זבל.
        [fraud] נמען דיווח על הודעה כהונאה או דיוג.
        [virus] דווח שהודעה נושאת וירוס.
        [not-spam] נמען סימן הודעה כלא דואר זבל.
        [auth-failure] הודעה נכשלה בבדיקת שולח (DKIM, SPF או DMARC).
        *[other] ספק דואר שלח משוב על הודעה.
    }

reader-feedback-detail = פרט

reader-feedback-value = ערך

reader-feedback-from = מאת

reader-feedback-to = אל

reader-feedback-subject = נושא

reader-feedback-sent = נשלחה

reader-feedback-message-id = מזהה הודעה

reader-feedback-envelope-from = שולח המעטפה

reader-feedback-envelope-to = נמען המעטפה

reader-feedback-arrived = התקבלה

reader-feedback-failed-check = בדיקה שנכשלה
reader-feedback-check = { $check ->
        [adsp] הדומיין מצהיר שהוא חותם על כל הדואר שלו (ADSP)
        [bodyhash] DKIM: הטקסט השתנה אחרי החתימה
        [revoked] DKIM: המפתח בוטל
        [signature] DKIM: החתימה לא אומתה
        [spf] SPF
        [dmarc] DMARC
        *[other] אחר
    }
reader-feedback-unaligned = לא מיושר
reader-feedback-dkim-signature = חתימת DKIM
reader-feedback-requested = הדוח התבקש
reader-feedback-requested-by-signature = על ידי חתימת ה־DKIM ‏(r=y)
reader-feedback-spf-record = רשומת SPF
reader-feedback-delivery = מסירה

reader-feedback-link = קישור

reader-feedback-auth-results = תוצאות אימות

reader-feedback-incidents = מספר דיווחים

reader-feedback-reported-by = דווח על ידי

reader-feedback-reported-with = דווח באמצעות

reader-keep-on-server = שמירה בשרת

reader-tuta-sender-verified = Tuta אימתה את המפתח של השולח.

reader-tuta-sender-verified-by-you = Tuta אימתה את המפתח של השולח, שגם אתם אימתתם.

reader-tuta-sender-failed = Tuta לא הצליחה לאמת את המפתח של השולח.

reader-tuta-sender-downgraded = הצפנה ישנה יותר: השולח לא אומת.

reader-smime-when-it-arrived = בזמן ההגעה: { $status }.

reader-smime-state-verified = אומתה

reader-smime-state-not-valid = לא תקפה

reader-smime-state-not-checked = לא נבדקה

reader-smime-checked-at = נבדקה { $date }.

proton-extras-deletes-itself = ההודעה הזו תימחק מעצמה אצל כולם ב-{ $when }.

proton-extras-keep = לשמור

proton-extras-kept = היא לא תימחק מעצמה.

proton-extras-scheduled = Proton שולחת את ההודעה הזו בזמן שנקבע.

proton-extras-tuta-scheduled = Tuta שולחת את ההודעה הזו בזמן שנקבע.

proton-extras-take-back = החזרה

proton-extras-taken-back = הוחזרה לטיוטות.

proton-extras-eo-banner = ההודעה הזו מקשרת להודעה מוגנת בסיסמה.

proton-extras-eo-password = סיסמה

proton-extras-eo-open = פתיחה

proton-extras-eo-reply = תשובה

proton-extras-eo-send-reply = שליחת התשובה

proton-extras-eo-attach = צירוף קבצים…

proton-extras-eo-remove-file = הסרת { $name }

proton-extras-eo-replied = התשובה נשלחה דרך Proton.

proton-extras-eo-replied-tuta = התשובה נשלחה דרך Tuta.

proton-extras-eo-password-first = קודם הקלידו את הסיסמה של ההודעה.

tuta-report-spam = דיווח על ספאם

tuta-report-phishing = דיווח על פישינג

tuta-reported-spam = דווח ל-Tuta כספאם.

tuta-reported-phishing = דווח ל-Tuta כפישינג.

tuta-report-asked-title = { $count ->
        [one] לדווח ל-Tuta שההודעה הזו היא ספאם?
        [two] לדווח ל-Tuta ששתי הודעות הן ספאם?
       *[other] לדווח ל-Tuta ש-{ $count } הודעות הן ספאם?
    }

tuta-report-asked-body = כך Tuta תוכל לקרוא את ההודעות האלה, ולא אחרות, כדי לשפר את מסנן הספאם שלה.

tuta-report-asked-report = דיווח

reader-expired-on = פג תוקף ב־{ $date }

reader-expired = פג תוקף

reader-reactions = תגובות
reader-reacted = תגובה: { $emoji }
reader-reaction-chip = { $emoji }, תגובות: { $count }
reader-reaction-you = את/ה
reader-reaction-add = הוספת תגובה
reader-reaction-more = עוד אמוג'י
reader-reaction-fewer = פחות אמוג'י
reader-reaction-failed = התגובה לא נשלחה: { $error }
