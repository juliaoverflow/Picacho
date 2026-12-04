# Picacho בעברית: תרגום של locales/en/outbox.ftl

outbox-title = דואר יוצא
outbox-caption = הודעות שנשלחו במצב לא מקוון ממתינות כאן ויישלחו ברגע שיהיה חיבור. פתחו הודעה כדי לשנות אותה לפני שתישלח.
outbox-empty = דבר אינו ממתין לשליחה.
outbox-status =
    { $count ->
        [one] הודעה אחת ממתינה לשליחה
        [two] שתי הודעות ממתינות לשליחה
       *[other] { $count } הודעות ממתינות לשליחה
    }
outbox-status-failed =
    { $failed ->
        [one] { $count } בדואר היוצא, אחת לא נשלחה
       *[other] { $count } בדואר היוצא, { $failed } לא נשלחו
    }
outbox-to = אל { $to }
outbox-waiting = ממתינה לחיבור מאז { $since }
outbox-waiting-tried =
    { $count ->
        [one] ממתינה מאז { $since }, נוסתה פעם אחת: { $reason }
       *[other] ממתינה מאז { $since }, נוסתה { $count } פעמים: { $reason }
    }
outbox-sending = שולח…
outbox-failed = לא נשלחה: { $error }
outbox-send-now = שליחה עכשיו
outbox-try-again = ניסיון חוזר
outbox-send-all = שליחת הכול עכשיו
outbox-edit = עריכה
outbox-move-to-drafts = העברה לטיוטות
outbox-delete = מחיקה
outbox-being-sent = ההודעה הזו נשלחת כעת.
outbox-moved-to-drafts = הועברה לטיוטות. היא תישלח רק כששלחו אותה שוב.
outbox-saved-offline = אין חיבור: ההודעה ממתינה בדואר היוצא ותישלח כשתחזרו להיות מקוונים.
outbox-message-sent = הודעה מהדואר היוצא נשלחה. { $notes }
outbox-couldnt-send = לא ניתן היה לשלוח הודעה מהדואר היוצא: { $error } היא ממתינה שם עד שתתקנו אותה.
outbox-draft-waiting = בדואר היוצא, ממתינה לחיבור · { $body }
outbox-draft-failed = בדואר היוצא, לא נשלחה: { $send_error } · { $body }
outbox-banner-waiting = בדואר היוצא: היא תישלח ברגע שיהיה חיבור, אלא אם היא פתוחה כאן.
outbox-banner-failed = בדואר היוצא, לא נשלחה: { $send_error } שנו אותה ושלחו שוב.
