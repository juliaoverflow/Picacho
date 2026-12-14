# Picacho בעברית: תרגום של locales/en/subscriptions.ftl

subscriptions-mark-all-as-read = סימון הכול כנקרא
subscriptions-mark-all-as-unread = סימון הכול כלא נקרא
subscriptions-move-all-to-inbox = העברת הכול לדואר הנכנס
subscriptions-archive-all = העברת הכול לארכיון
subscriptions-move-all-to-spam = העברת הכול לספאם
subscriptions-move-all-to-trash = העברת הכול לאשפה
subscriptions-move-all-to-folder = העברת הכול לתיקייה…
subscriptions-message =
    { $count ->
        [one] הודעה אחת
        [two] שתי הודעות
       *[other] { $shown } הודעות
    }
subscriptions-marked-from-as-read = { $messages } מ-{ $who } סומנו כנקראו
subscriptions-marked-from-as-unread = { $messages } מ-{ $who } סומנו כלא נקראו
subscriptions-moved-from-to = { $messages } מ-{ $who } הועברו אל { $to }
subscriptions-couldnt-change-s-mail = לא ניתן לשנות את הדואר של { $who }: { $e }
subscriptions-add-this-mailboxs-account-to-unsubscribe = הוסיפו את החשבון של תיבת הדואר הזו כדי לבטל מנוי.
subscriptions-checking-how-to-unsubscribe-from = בודק איך לבטל מנוי אצל { $who }…
subscriptions-couldnt-unsubscribe = לא ניתן לבטל מנוי: { $e }
subscriptions-email-to-unsubscribe = לשלוח דואר אל { $to } כדי לבטל מנוי?
subscriptions-a-message-saying-unsubscribe-with-the = הודעה שאומרת "unsubscribe", עם הנושא "{ $subject }", תישלח מ-{ $email } אל { $to }.
subscriptions-send = שליחה
subscriptions-open-s-unsubscribe-page = לפתוח את דף ביטול המנוי של { $who }?
subscriptions-will-open-in-your-browser = { $url } ייפתח בדפדפן שלכם.
subscriptions-open = פתיחה
subscriptions-the-senders-signature-doesnt-cover-this =
    {""}
    החתימה של השולח אינה מכסה את הבקשה הזו, ולכן ייתכן שהיא לא מגיעה מ-{ $address }.
subscriptions-cancel = ביטול
subscriptions-unsubscribed-from = המנוי אצל { $who } בוטל
subscriptions-picacho-only-opens-web-and-email = Picacho פותח רק קישורי אינטרנט ודואר אלקטרוני.
subscriptions-finish-unsubscribing-from-on-the-page = סיימו לבטל את המנוי אצל { $who } בדף שנפתח
subscriptions-unsubscribed = המנוי בוטל
subscriptions-unsubscribing = מבטל מנוי…
subscriptions-unsubscribe = ביטול מנוי
subscriptions-this-message-is-from-a-mailing = ההודעה הזו היא מרשימת תפוצה או ממנוי.
subscriptions-subscriptions = מנויים
subscriptions-choose-a-subscription-to-see-its = בחרו מנוי כדי לראות את הדואר שלו
subscriptions-subscribed = מנויים · { $shown }
subscriptions-unsubscribed-2 = מנויים שבוטלו · { $shown }
subscriptions-senders-whose-mail-offers-to-unsubscribe = שולחים שהדואר שלהם מציע ביטול מנוי
subscriptions-sender-message-unread =
    { $senders ->
        [one] שולח אחד
       *[other] { $senders_shown } שולחים
    } · { $messages ->
        [one] הודעה אחת
       *[other] { $messages_shown } הודעות
    } · { $unread } שלא נקראו
subscriptions-loading = טוען…
subscriptions-you-havent-unsubscribed-from-anything-yet = עדיין לא ביטלתם אף מנוי
subscriptions-no-subscriptions-found = לא נמצאו מנויים
subscriptions-more-actions = @עוד פעולות
subscriptions-unread =
    { $count ->
        [one] { $shown } שלא נקרא
       *[other] { $shown } שלא נקראו
    }
subscriptions-message-2 =
    { $count ->
        [one] הודעה אחת
        [two] שתי הודעות
       *[other] { $shown } הודעות
    }
subscriptions-selected =
    { $count ->
       *[other] { $shown } נבחרו
    }
subscriptions-mark-as-read = @סימון כנקרא
subscriptions-move-to-trash = @העברה לאשפה
subscriptions-done = סיום
subscriptions-back-to-subscriptions = @חזרה למנויים
subscriptions-message-unread =
    { $address } · { $count ->
        [one] הודעה אחת
       *[other] { $shown } הודעות
    } · { $unread } שלא נקראו
subscriptions-no-messages = אין הודעות
subscriptions-back-to-the-list = @חזרה לרשימה
subscriptions-subscriptions-2 = מנויים ‹ { $name }

subscriptions-last-email = ההודעה האחרונה { $date }

# The stream of newsletters from the Inbox, read one article at a time
subscriptions-reading = קריאה

# Button over the subscriptions that opens Reading
subscriptions-read = קריאה

subscriptions-read-newsletters = קריאת ניוזלטרים

subscriptions-back-to-reading = @חזרה לקריאה

subscriptions-reading-archive = @העברה לארכיון

subscriptions-reading-nothing = אין ניוזלטרים בתיבת הדואר הנכנס

subscriptions-reading-no-subject = (ללא נושא)

subscriptions-reading-articles = { $count ->
        [one] מאמר אחד
        [two] שני מאמרים
       *[other] { $shown } מאמרים
    } · { $unread } שלא נקראו

# Switch in Reading and in Settings → Rules & Layout; off at first
subscriptions-reading-hide-inbox = הסתרת ניוזלטרים מתיבת הדואר הנכנס

subscriptions-reading-hide-inbox-caption = ניוזלטרים משולחים שנרשמת אליהם יופיעו רק בקריאה.
