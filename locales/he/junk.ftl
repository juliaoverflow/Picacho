# Picacho בעברית: תרגום של locales/en/junk.ftl

junk-section = דואר זבל
junk-filter-on-this-computer = סינון דואר זבל במכשיר הזה
junk-filter-on-this-computer-caption = לומד מהדואר שאתם מעבירים אל הספאם וממנו, ומעביר לספאם דואר חדש שהוא בטוח שהוא זבל. הוא לומד גם כשהוא כבוי.
junk-sensitivity = רגישות
junk-sensitivity-caption = עד כמה הוא צריך להיות בטוח לפני שהוא מכריז על דואר כזבל.
junk-sensitivity-cautious = זהיר
junk-sensitivity-balanced = מאוזן
junk-sensitivity-aggressive = אגרסיבי
junk-spare-known = לעולם לא לסמן כזבל דואר מאנשים שאתם מכירים
junk-spare-known-caption = אנשים שבפנקס הכתובות שלכם ואנשים שכתבתם להם.
junk-mark-read = סימון זבל כנקרא
junk-reading-what-it-learned = קורא מה שלמד…
junk-taught = עד כה למד מ-{ $spam } הודעות זבל ו-{ $ham } הודעות תקינות.
junk-needs-more = הוא יתחיל לשפוט כשיהיו לו עוד { $spam } הודעות זבל ועוד { $ham } הודעות תקינות ללמוד מהן.
junk-learning = לומד מהדואר כאן…
junk-checking = מחפש זבל בתיבות הדואר הנכנס שלכם…
junk-forgetting = שוכח מה שלמד…
junk-learn-from-mail-here = למידה מהדואר כאן
junk-check-inboxes-now = בדיקת תיבות הדואר הנכנס עכשיו
junk-forget-what-it-learned = שכחת מה שלמד…
junk-forget-for-good = שכחה לצמיתות
junk-keep-it = שמירה
junk-learn-caption = "למידה מהדואר כאן" מתייחסת לספאם של כל חשבון כאל זבל, ולדואר שנקרא בדואר הנכנס שלו כאל תקין. מה שהוא לומד נשאר במכשיר הזה, ונשמר כטביעות אצבע מעורבלות ולא כמילים.
junk-trained =
    { $total ->
        [0] אין חדש ללמוד: כבר למדו מהדואר כאן.
       *[other] למד מ-{ $spam } הודעות זבל ו-{ $ham } הודעות תקינות.
    }
junk-couldnt-learn = מסנן הזבל לא הצליח ללמוד: { $e }
junk-swept =
    { $count ->
        [0] לא נמצא זבל בתיבות הדואר הנכנס שלכם.
        [one] הודעה אחת הועברה לספאם.
       *[other] { $shown } הודעות הועברו לספאם.
    }
junk-couldnt-check = לא ניתן היה להעביר זבל בכל מקום: { $e }
junk-forgotten = מסנן הזבל שכח כל מה שלמד.
junk-couldnt-forget = מסנן הזבל לא הצליח לשכוח: { $e }
junk-accounts = חשבונות שמסנן הזבל שופט
junk-server-headers = כותרות ספאם של שרתים
junk-server-headers-caption = שרתי דואר שמריצים מסנן ספאם (SpamAssassin, Rspamd, Microsoft 365) כותבים את פסק הדין שלהם בכל הודעה. האמינו לו רק עבור שרתים שאתם יודעים שמריצים כזה: כל אחד יכול לכתוב כותרות כאלה. שרת שאומר שדואר אינו ספאם אף פעם לא מונע ממנו להגיע לספאם.
junk-trust-server = העברה לספאם של דואר שמסנן הספאם של השרת מכריז עליו כספאם
junk-score = זבל מציון
junk-score-caption = הסף שלכם לציונים של SpamAssassin, של Rspamd ושל אחרים. רמת הביטחון בספאם של Microsoft פועלת לפי הכללים שלה.
junk-score-servers-own = פסק הדין של השרת
junk-score-at-least = { $score } ומעלה
junk-engine-spamassassin = SpamAssassin
junk-engine-rspamd = Rspamd
junk-engine-microsoft = Microsoft 365 ו-Exchange
junk-engine-other = סימוני ספאם אחרים
junk-server-says-spam = { $engine } בשרת סימן את ההודעה הזו כספאם.
junk-server-says-spam-score = { $engine } בשרת סימן את ההודעה הזו כספאם (ציון { $score }).
