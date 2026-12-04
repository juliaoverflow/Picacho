# Picacho בעברית: תרגום של locales/en/attachments.ftl

attachments-attachments = קבצים מצורפים
attachments-browse-attachments = עיון בקבצים מצורפים
attachments-search = חיפוש לפי שמות, שולחים ותוכן
attachments-all-accounts = כל החשבונות
attachments-every-mailbox = כל תיבות הדואר
attachments-with-person = עם { $person }
attachments-all-kinds = הכול
attachments-kind-images = תמונות
attachments-kind-pdfs = קובצי PDF
attachments-kind-documents = מסמכים
attachments-kind-spreadsheets = גיליונות אלקטרוניים
attachments-kind-presentations = מצגות
attachments-kind-archives = ארכיונים
attachments-kind-audio = שמע
attachments-kind-video = וידאו
attachments-kind-calendar = הזמנות וכרטיסים
attachments-kind-emails = הודעות דואר
attachments-kind-other = אחר
attachments-newest-first = החדשים תחילה
attachments-oldest-first = הישנים תחילה
attachments-largest-first = הגדולים תחילה
attachments-by-name = לפי שם
attachments-loading = טוען…
attachments-loading-preview = טוען תצוגה מקדימה…
attachments-count =
    { $count ->
        [one] קובץ מצורף אחד · { $size }
       *[other] { $shown } קבצים מצורפים · { $size }
    }
attachments-unlisted =
    { $count ->
        [one] עוד הודעה אחת מכילה קבצים מצורפים שיופיעו ברשימה לאחר שתורד.
       *[other] עוד { $shown } הודעות מכילות קבצים מצורפים שיופיעו ברשימה לאחר שיורדו.
    }
attachments-none = אין כאן קבצים מצורפים
attachments-none-match = אין קבצים מצורפים שמתאימים
attachments-pick = בחירה
attachments-pick-all = בחירת הכול
attachments-pick-none = ניקוי הבחירה
attachments-picked =
    { $count ->
        [one] אחד נבחר
       *[other] { $shown } נבחרו
    }
attachments-save-picked = שמירה בתיקייה…
attachments-saving-short = שומר…
attachments-save-here = שמירה כאן

attachments-delete-picked = מחיקה מההודעות…
attachments-deleting-short = מוחק…
attachments-delete-picked-title =
    { $count ->
        [one] למחוק קובץ מצורף אחד מההודעה שלו?
       *[other] למחוק { $shown } קבצים מצורפים מההודעות שלהם?
    }
attachments-delete-picked-body =
    { $count ->
        [one] { $size } יוסרו לצמיתות מהודעה אחת, גם בשרת, ובמקום כל קובץ מצורף תישאר הערה קצרה. אי אפשר לבטל זאת, ולכן שמרו קודם כל מה שברצונכם לשמור.
       *[other] { $size } יוסרו לצמיתות מ-{ $shown } הודעות, גם בשרת, ובמקום כל קובץ מצורף תישאר הערה קצרה. אי אפשר לבטל זאת, ולכן שמרו קודם כל מה שברצונכם לשמור.
    }
attachments-delete-picked-button = מחיקה
attachments-deleted-some =
    { $count ->
        [one] לא ניתן היה למחוק את הקבצים המצורפים של הודעה אחת. “{ $subject }”: { $e }
       *[other] לא ניתן היה למחוק את הקבצים המצורפים של { $shown } הודעות. “{ $subject }”: { $e }
    }
attachments-saving =
    { $count ->
        [one] שומר קובץ מצורף אחד…
       *[other] שומר { $shown } קבצים מצורפים…
    }
attachments-saved =
    { $count ->
        [one] קובץ מצורף אחד נשמר
       *[other] { $shown } קבצים מצורפים נשמרו
    }
attachments-saved-some =
    { $count ->
        [one] נשמר { $saved } מתוך קובץ מצורף אחד. לא ניתן לשמור את { $name }: { $e }
       *[other] נשמרו { $saved } מתוך { $shown } קבצים מצורפים. לא ניתן לשמור את { $name }: { $e }
    }
attachments-show-message = הצגת ההודעה
attachments-preview = תצוגה מקדימה
attachments-close-preview = @סגירת התצוגה המקדימה
attachments-no-preview = אין תצוגה מקדימה לסוג הקובץ הזה
