# Picacho בעברית: תרגום של locales/en/later.ftl

later-snoozing-needs-mail-kept-on-the = נודניק דורש דואר ששמור בשרת (IMAP).
later-snooze-until = נודניק עד
later-snoozed-messages-until =
    { $count ->
        [1] בנודניק עד { $when }
       *[other] { $count } הודעות בנודניק עד { $when }
    }
later-couldnt-snooze = לא ניתן להעביר לנודניק: { $e }
later-back-from-snooze = חזרה מנודניק: { $subject }
later-snoozed-messages-are-back-in-the = { $count } הודעות בנודניק חזרו לדואר הנכנס
later-couldnt-bring-back-snoozed-mail = לא ניתן להחזיר דואר מנודניק: { $e }
later-unsnooze = ביטול נודניק
later-snooze-until-another-time = @נודניק עד זמן אחר
later-snoozed-until-it-comes-back-to = בנודניק עד { $when }. היא תחזור לדואר הנכנס, כשלא נקראה.
later-searching-on-the-server = מחפש ב-{ $mailbox_label } בשרת…
later-try-again = ניסיון חוזר
later-the-newest-of-matches-on-the =
    { $count ->
        [one] ה-{ $newest } החדשים מתוך { $total } התאמה בשרת
       *[other] ה-{ $newest } החדשים מתוך { $total } ההתאמות בשרת
    }
later-no-matches-on-the-server = אין התאמות בשרת
later-matches-on-the-server =
    { $count ->
        [one] { $shown } התאמה בשרת
       *[other] { $shown } התאמות בשרת
    }
later-show-local-matches = הצגת התאמות מקומיות
later-only-mail-on-this-computer-is = החיפוש מתבצע רק בדואר שבמכשיר הזה.
later-search-gmail = חיפוש ב-Gmail · ↩
later-search-the-server = חיפוש בשרת · ↩
later-show-all-mail = הצגת כל הדואר
later-searches-on-the-server-look-in-an-accounts-folders = חיפושים ששמורים בשרת מחפשים בתיקיות של חשבון אחד: פתחו קודם אחת מהן, או את "כל הדואר" של החשבון.

later-running-a-search-kept-on-the-server = מריץ את “{ $name }” ב-{ $mailbox_label } בשרת…

later-a-search-kept-on-the-server-found-nothing = “{ $name }” בשרת לא מוצא כאן כלום

later-the-newest-a-search-kept-on-the-server-found =
    { $count ->
        [one] ההודעות החדשות ביותר, { $newest } מתוך { $total } הודעה ש-“{ $name }” בשרת מוצא
       *[other] ההודעות החדשות ביותר, { $newest } מתוך { $total } הודעות ש-“{ $name }” בשרת מוצא
    }

later-what-a-search-kept-on-the-server-found =
    { $count ->
        [one] { $shown } הודעה ש-“{ $name }” בשרת מוצא
       *[other] { $shown } הודעות ש-“{ $name }” בשרת מוצא
    }
later-dont-send = לא לשלוח
later-send-receipt = שליחת אישור
later-asks-to-be-told-when-youve = { $sender } מבקש/ת לקבל הודעה כשקראתם את ההודעה הזו.
later-asks-that-be-told-when-youve = { $sender } מבקש/ת שהודעה תישלח אל { $receipt_to } כשקראתם את ההודעה הזו.
later-read-receipt-sent = אישור קריאה נשלח
later-the-read-receipt-wasnt-sent = אישור הקריאה לא נשלח: { $e }
later-the-originals-attachments-couldnt-be-added = לא ניתן היה להוסיף את הקבצים המצורפים של המקור: { $e }
