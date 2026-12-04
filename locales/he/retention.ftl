# Picacho בעברית: תרגום של locales/en/retention.ftl

retention-archive-single = תיקייה אחת
retention-archive-yearly = לפי שנה
retention-archive-monthly = לפי חודש
retention-disposal-trash = העברה לאשפה
retention-disposal-delete = מחיקה לצמיתות
retention-no-date = אין תיקייה מתוארכת להודעה הזו.
retention-folder-not-made = השרת לא יצר את התיקייה { $name }.
retention-not-for-this-mailbox = אי אפשר להגדיר כללי ניקוי לתיבת הדואר הזו.
retention-archiving = ארכוב
retention-file-archived-mail = סידור דואר בארכיון
retention-file-archived-mail-caption = לפי שנה או חודש, בתיקיות בתוך תיקיית הארכיון (Archive/2026/2026-11), או ב-Archives כשתיקיית הארכיון אינה מקבלת תיקיות, כמו זו של Gmail.
retention-on-closing = כש-Picacho נסגר
retention-on-closing-caption = מתרוקנים עם סגירת החלון, תוך המתנה של { $seconds } שניות לכל היותר. מה שלא הסתיים עד אז ממתין לפעם הבאה.
retention-empty-trash-of = ריקון האשפה של { $account }
retention-empty-spam-of = ריקון הספאם של { $account }
retention-cleanup = ניקוי תיקיות
retention-cleanup-caption = כללים מסירים דואר ישן מתיקייה כל כמה שעות, ומבקשים מהשרת את כולו, לא רק את הדואר שכאן. לתיקיות אחרות, בחרו "כלל ניקוי…" בתפריט של תיקייה בסרגל הצד.
retention-cleanup-rule = כלל ניקוי…
retention-rule-title = { $mailbox } · { $account }
retention-edit = עריכה
retention-remove = הסרה
retention-add-rule-for = הוספת כלל עבור { $account }
retention-clean-up-now = ניקוי עכשיו
retention-cleaning-up = מנקה…
retention-editing = כלל ניקוי עבור { $mailbox } · { $account }
retention-older-than = הסרת דואר ישן מ
retention-keep-newest = שמירת החדשים בלבד
retention-never = אף פעם
retention-keep-all = הכול
retention-days =
    { $count ->
        [one] יום אחד
        [two] יומיים
       *[other] { $count } ימים
    }
retention-years =
    { $count ->
        [one] שנה אחת
        [two] שנתיים
       *[other] { $count } שנים
    }
retention-removed-mail = דואר שהוסר
retention-delete-caption = נמחק לצמיתות בשרת: אי אפשר לבטל.
retention-deleted-for-good-here = דואר שמוסר מכאן נמחק לצמיתות.
retention-spare-starred = לעולם לא להסיר דואר מסומן בכוכב
retention-spare-unread = לעולם לא להסיר דואר שלא נקרא
retention-removes-nothing = הכלל הזה אינו מסיר דבר: שמירתו מסירה את הכלל של התיקייה.
retention-save = שמירת הכלל
retention-cancel = ביטול
retention-too-many-rules = אפשר לקבוע עד { $count } כללי ניקוי.
retention-summary-older = ישן מ-{ $days ->
    [one] יום אחד
    [two] יומיים
   *[other] { $days } ימים
}
retention-summary-keep = שומר את { $shown } החדשים ביותר
retention-summary-deleted = נמחק לצמיתות
retention-summary-trashed = הועבר לאשפה
retention-summary-spares-starred = משאיר דואר מסומן בכוכב
retention-summary-spares-unread = משאיר דואר שלא נקרא
retention-not-run-yet = עדיין לא רץ.
retention-last-run = רץ לאחרונה { $when }: { $count ->
    [0] אין מה להסיר.
    [one] הודעה אחת הוסרה.
   *[other] { $shown } הודעות הוסרו.
}
retention-last-failed = רץ לאחרונה { $when }: { $e }
retention-cleaned-up =
    { $count ->
        [0] אין מה לנקות.
        [one] הודעה אחת הוסרה.
       *[other] { $shown } הודעות הוסרו.
    }
retention-some-failed =
    { $count ->
        [one] כלל ניקוי אחד לא הצליח לרוץ. הסטטוס שלו מסביר מדוע.
       *[other] { $count } כללי ניקוי לא הצליחו לרוץ. הסטטוס שלהם מסביר מדוע.
    }
