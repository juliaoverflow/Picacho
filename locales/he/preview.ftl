# Picacho בעברית: תרגום של locales/en/preview.ftl

preview-view = הצגה
preview-pages = עמודים
preview-text = טקסט
preview-table = טבלה
preview-source = מקור
preview-zoom-out = הקטנה
preview-zoom-in = הגדלה
preview-fit = התאמה לרוחב
preview-wrap = גלישת שורות
preview-summary-pdf =
    { $pages ->
        [one] PDF · עמוד אחד
        [two] PDF · שני עמודים
       *[other] PDF · { $pages } עמודים
    }
preview-summary-table =
    { $rows ->
        [one] שורה אחת
        [two] שתי שורות
       *[other] { $rows } שורות
    } × { $columns ->
        [one] עמודה אחת
        [two] שתי עמודות
       *[other] { $columns } עמודות
    }
preview-summary-text =
    { $encoding } · { $lines ->
        [one] שורה אחת
        [two] שתי שורות
       *[other] { $lines } שורות
    }
preview-summary-document = טקסט שנקרא מהמסמך (בלי הפריסה שלו)
preview-pdf-no-pages = { $error } הטקסט שלו מוצג במקום.
preview-more-pages =
    { $count ->
        [one] עמוד נוסף אחד לא מוצג.
        [two] שני עמודים נוספים לא מוצגים.
       *[other] { $count } עמודים נוספים לא מוצגים.
    }
preview-truncated = הקובץ הזה ארוך: רק תחילתו מוצגת.
preview-bidi =
    { $count ->
        [one] בטקסט הזה יש תו שמשנה את הסדר שבו הטקסט מוצג. הוא מוצג כקוד שלו (כמו ⟨U+202E⟩), כדי שלא יוכל להסוות את הטקסט.
       *[other] בטקסט הזה יש { $count } תווים שמשנים את הסדר שבו הטקסט מוצג. הם מוצגים כקודים שלהם (כמו ⟨U+202E⟩), כדי שלא יוכלו להסוות את הטקסט.
    }
preview-loading = { $name } נפתח…
preview-pdf-text-loading = הטקסט של ה-PDF נקרא…
preview-page-of = עמוד { $page } מתוך { $count }
preview-read-only = תצוגה מקדימה לקריאה בלבד: שום דבר בקובץ הזה לא מורץ, ושום דבר שהוא מקשר אליו לא נטען.
preview-copy-text = העתקת הטקסט
preview-copied = הטקסט הועתק ללוח.
preview-open-elsewhere = פתיחה באפליקציה אחרת
preview-file-too-large = הקובץ הזה גדול מדי לתצוגה מקדימה. אפשר לפתוח אותו באפליקציה אחרת או לשמור אותו.
preview-not-text = הקובץ הזה אינו טקסט, ולכן אי אפשר להציג אותו כטקסט.
preview-no-text = לא ניתן היה לקרוא טקסט מהקובץ הזה.
preview-pdf-invalid = זה לא קובץ PDF ש-Picacho יכול לקרוא, או שהוא פגום.
preview-pdf-encrypted = קובץ ה-PDF הזה מוגן בסיסמה, ולכן אי אפשר להציג את העמודים שלו.
preview-pdf-no-such-page = העמוד הזה לא נמצא ב-PDF.
preview-pdf-page-size-invalid = הגודל של העמוד הזה לא תקין.
preview-pdf-page-unreadable = לא ניתן היה לצייר את העמוד הזה.
preview-pdf-too-slow = ציור העמוד הזה ארך זמן רב מדי, ולכן הופסק.
preview-pdf-renderer-stopped = לא ניתן היה לצייר את עמודי ה-PDF: הציור הופסק, אולי כי הקובץ צריך יותר מדי זיכרון.

preview-document = מסמך
preview-summary-word =
    { $blocks ->
        [one] מסמך · פסקה אחת
        [two] מסמך · שתי פסקאות
       *[other] מסמך · { $blocks } פסקאות
    }
preview-summary-sheets =
    { $sheets ->
        [one] גיליון אחד
        [two] שני גיליונות
       *[other] { $sheets } גיליונות
    }
preview-sheet-number = גיליון { $n }
preview-pdf-encrypted-ask = קובץ ה-PDF הזה מוגן בסיסמה. יש להקליד אותה כדי להציג את העמודים והטקסט שלו.
preview-pdf-password = סיסמה
preview-pdf-unlock = פתיחה
preview-pdf-wrong-password = הסיסמה הזו לא פותחת את קובץ ה-PDF הזה.
preview-pdf-password-kept = הסיסמה משמשת רק לפתיחת ה-PDF הזה כאן, ונשכחת כשהתצוגה המקדימה נסגרת.
preview-pdf-unsupported-encryption = קובץ ה-PDF הזה מוצפן בדרך ש-Picacho לא יכול לקרוא.
preview-pdf-text-progress = הטקסט של ה-PDF נקרא: עמוד { $page } מתוך { $count }…
preview-pdf-no-text = אין בקובץ ה-PDF הזה טקסט שאפשר לקרוא: ייתכן שהעמודים שלו הם תמונות (סריקה).

preview-server-couldnt-convert = שרת הדואר לא הצליח להמיר את הקובץ הזה לתצוגה מקדימה.
