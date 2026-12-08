# Picacho בעברית: תרגום של locales/en/compose.ftl

compose-that-email-link-isnt-valid = קישור הדואר האלקטרוני הזה אינו תקין.
compose-no-list-to-reply-to = ההודעה הזו אינה מרשימת תפוצה שמקבלת תשובות בדואר אלקטרוני.
compose-this-scheduled-message-is-being-sent = ההודעה המתוזמנת הזו נשלחת עכשיו.
compose-new-message = הודעה חדשה
compose-connect-an-account-before-sending-your = חברו חשבון לפני השליחה. הטיוטה שלכם נשמרה.
compose-message-sent = ההודעה נשלחה
compose-message-sent-waiting = ההודעה נשלחה. היא ב"ממתינים לתשובה" עד שמישהו ישיב.
compose-message-sent-2 = ההודעה נשלחה. { $notes }
compose-scheduled-to-send = מתוזמנת לשליחה { $when }.
compose-handed-to-the-server-which-sends = נמסרה לשרת, שישלח אותה { $when }, גם כש-Picacho סגור.
compose-the-server-couldnt-take-it-picacho = השרת לא הצליח לקבל אותה ({ $e }); Picacho ישלח אותה { $when }.
compose-its-account-was-removed = החשבון שלה הוסר.
compose-scheduled-message-sent = ההודעה המתוזמנת נשלחה. { $notes }
compose-a-scheduled-message-wasnt-sent-its = הודעה מתוזמנת לא נשלחה: { $error } היא בטיוטות.
compose-from-was-reset-to = { $gone } השדה "מאת" אופס ל-{ $from }.
compose-sending-messages =
    { $count ->
        [one] שולח הודעה אחת…
        [two] שולח שתי הודעות…
       *[other] שולח { $count } הודעות…
    }
compose-sending = שולח…
compose-undo = ביטול
compose-merge-sent =
    { $count ->
        [one] הודעה אחת נשלחה
        [two] שתי הודעות נשלחו
       *[other] { $count } הודעות נשלחו
    }
compose-merge-some-failed = נשלחו { $sent } מתוך { $count }. לא נשלחו: { $failed }
compose-merge-already-sending = מיזוג דואר כבר נשלח; אפשר לשלוח את זה כשיסתיים.
compose-merge-resuming =
    { $count ->
        [one] שולח את ההודעה האחרונה של מיזוג הדואר, שנותרה כש-Picacho נעצר
       *[other] שולח את { $count } ההודעות של מיזוג הדואר שנותרו כש-Picacho נעצר
    }
compose-saved-to-drafts = נשמרה בטיוטות
compose-this-message-cant-be-edited-as-new = החשבון של ההודעה הזו אינו מוגדר כאן, ולכן אי אפשר לערוך אותה כהודעה חדשה.
compose-the-message-couldnt-be-opened-as-new = לא ניתן היה לפתוח את ההודעה כהודעה חדשה: { $e }

compose-plus-tag-refused = { $error } השולח חזר להיות { $from }: יש לשלוח שוב כדי לשלוח ממנה. תשובות מ־{ $from } יישלחו עכשיו ממנה ולא מכתובות הפלוס שלה, עד שאחת מהן תישלח בהצלחה.
