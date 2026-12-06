# Picacho בעברית: תרגום של locales/en/local-ai.ftl

local-ai-hide-code = הסתרת הקוד
local-ai-show-code = הצגת הקוד
local-ai-copy-code = העתקת הקוד
local-ai-this-messages-sign-in-code-is = קוד הכניסה של ההודעה הזו מוצג.
local-ai-this-messages-sign-in-code-is-2 = קוד הכניסה של ההודעה הזו מוסתר.
local-ai-code-copied = הקוד הועתק

local-ai-code-copied-cleared-after =
    { $minutes ->
        [one] הקוד הועתק. הוא יימחק מהלוח בעוד דקה.
        [two] הקוד הועתק. הוא יימחק מהלוח בעוד שתי דקות.
       *[other] הקוד הועתק. הוא יימחק מהלוח בעוד { $minutes } דקות.
    }
local-ai-code-not-copied = זה לא נראה כמו קוד כניסה, ולכן הוא לא הועתק. הציגו את הקוד כדי להעתיק אותו בעצמכם.
local-ai-the-code-model-isnt-ready = מודל קודי הכניסה עדיין לא מוכן, ולכן אי אפשר לבחור את הקוד. הציגו את הקוד כדי להעתיק אותו בעצמכם.
local-ai-picacho-forgot-which-replies-you-chose = Picacho שכח אילו תשובות בחרתם ודחיתם
local-ai-deleted-the = { $to_lowercase } נמחק
local-ai-try-again = ניסיון חוזר
local-ai-local-ai = בינה מלאכותית מקומית
local-ai-turning-this-off-deletes-every-model = כיבוי האפשרות הזו מוחק כל מודל שהורד.
local-ai-features = תכונות
local-ai-hide-sign-in-codes = הסתרת קודי כניסה
local-ai-find-two-factor-verification-and-sign = הצגת קודי כניסה כ-{ $b }{ $b }{ $b }{ $b }{ $b }{ $b } בנושאים ובהתראות. הורדה של { $size }.
local-ai-understand-typed-dates = הבנת תאריכים שהוקלדו
local-ai-type-when-to-snooze-a-message = נודניק או שליחה מאוחרת עם מילים כמו “tmrw at 6”. הורדה של { $size }.
local-ai-find-tracking-numbers = איתור מספרי מעקב
local-ai-confirm-the-tracking-numbers-found-in = זיהוי אמין יותר של מספרי מעקב. הורדה של { $size }.
local-ai-suggest-replies = הצעת תשובות
local-ai-offer-a-few-short-replies-under = הצעת תשובות קצרות מתחת לדואר שהתקבל. הורדה של { $size }.
local-ai-picacho-remembers-which-suggested-replies-you = Picacho זוכר את התשובות המוצעות שאתם בוחרים.
local-ai-picacho-remembers-which-suggested-replies-you-2 = Picacho זוכר את התשובות המוצעות שאתם בוחרים, ו-{ $hidden } שדחיתם.
local-ai-forget = שכחה
local-ai-models = מודלים

local-ai-on-this-computer = { $size } במכשיר הזה.
local-ai-installing = מתקין…
local-ai-downloading-of = מוריד… { $percent }% מתוך { $size }
local-ai-installed = מותקן · { $size }
local-ai-not-installed-download = לא מותקן · הורדה של { $size }
local-ai-used-by = { $detail } · בשימוש { $features }
local-ai-delete-model = @מחיקת המודל
local-ai-delete-the = למחוק את { $model } ({ $size })?
local-ai-deleting-it-turns-off-these-features =
    { $count ->
        [one] מחיקתו מכבה את התכונה הזו:
       *[other] מחיקתו מכבה את התכונות האלה:
    }
local-ai-turning-the-feature-on-again-downloads = הפעלה מחדש של התכונה מורידה את המודל שוב.
local-ai-cancel = ביטול
local-ai-delete = מחיקה
local-ai-delete-model-2 = מחיקת המודל
local-ai-mb = { $mb } MB
local-ai-sort-the-inbox = מיון הדואר הנכנס
local-ai-sort-the-inbox-caption = מודל של { $size } קורא את השולח, הנושא והתצוגה המקדימה של כל הודעה כדי לבחור את קטגוריית הדואר הנכנס שלה כשהכללים אינם בטוחים, ולומד מהדואר שאתם מעבירים
local-ai-picacho-learned-from-messages-you-moved =
    { $count ->
        [one] Picacho למד מהודעה אחת שהעברתם לקטגוריה אחרת.
       *[other] Picacho למד מ-{ $count } הודעות שהעברתם לקטגוריה אחרת.
    }
local-ai-picacho-forgot-how-you-sorted = Picacho שכח את מה שלמד מהדואר שהעברתם.
local-ai-translation = תרגום
local-ai-ocr-text-in-pictures = טקסט בתמונות
local-ai-ocr-read-text-in-pictures = קריאת טקסט בתמונות ובסריקות
local-ai-ocr-read-text-in-pictures-caption = קבצים מצורפים שהם תמונות, וקובצי PDF שהם סריקות, נקראים על ידי Tesseract במחשב הזה כדי שהחיפוש ימצא את המילים שלהם. דבר אינו מורד ושום דבר אינו עוזב את המחשב; דואר שכבר כאן נקרא ברקע.
local-ai-ocr-looking = מחפש את Tesseract…
local-ai-ocr-found = Tesseract { $version }, קורא { $languages }.
local-ai-ocr-not-found = Tesseract אינו מותקן. התקינו אותו באמצעות מנהל החבילות שלכם (tesseract-ocr), Homebrew (‏brew install tesseract) או תוכנית ההתקנה שלו ל-Windows, ואז הפעילו מחדש את Picacho, או ציינו את התוכנית ב-{ $variable }.

local-ai-semantic-search = חיפוש לפי משמעות

local-ai-semantic-search-caption = מודל של { $size } מוצא דואר על מה שאתם מחפשים, ולא רק דואר שיש בו את המילים האלה: “אישור טיסה מהסתיו שעבר” מוצא את ההזמנה של חברת התעופה מאוקטובר. הנושא והטקסט של כל הודעה נקראים פעם אחת, ברקע

local-ai-semantic-ready = { $count ->
        [one] אפשר למצוא הודעה { $shown } לפי משמעות.
       *[other] אפשר למצוא את כל { $shown } ההודעות לפי משמעות.
    }

local-ai-semantic-indexing = { $count ->
        [one] קורא הודעות לחיפוש לפי משמעות: { $done } מתוך { $shown }…
       *[other] קורא הודעות לחיפוש לפי משמעות: { $done } מתוך { $shown }…
    }

# The group's heading
local-ai-writing-help = עזרה בכתיבה

local-ai-writing-help-me-write = עזרו לי לכתוב

local-ai-writing-help-me-write-caption = במחבר ההודעות: הצעת תשובות, כתיבת הערות כהודעה שלמה, שינוי הטון של טיוטה והגהה שלה. פועלת במכשיר הזה: דבר ממה שאתם כותבים אינו נשלח לשום מקום או נשמר. דבר אינו פועל עד שתבקשו.

local-ai-writing-who = מי עוזר

local-ai-writing-checking = בודק מה יש במכשיר הזה…

# $service: "Apple Foundation Models", "Gemini Nano", "Qwen3 1.7B"; $language: a language's name
local-ai-writing-ready = { $service } עוזר לכתוב ב-{ $language }.

# $model: "Qwen3 1.7B"; $language: a language's name
local-ai-writing-plan-download = הורידו את { $model } למטה כדי לקבל עזרה בכתיבה ב-{ $language }.

local-ai-writing-unavailable = שום דבר במכשיר הזה אינו עוזר לכתוב ב-{ $language }.

local-ai-writing-replies-on-open = הצעת תשובות כשמתחילים תשובה

local-ai-writing-replies-on-open-caption = כשאתם משיבים להודעה ועדיין לא כתבתם דבר, מוצעות כמה תשובות קצרות. כל הצעה מפעילה את המודל במכשיר הזה.
