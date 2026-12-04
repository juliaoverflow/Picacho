# Picacho בעברית: תרגום של locales/en/translate.ftl

manage-translate-not-agreed = Picacho לא ישלח דואר אל { $service } עד שתתירו זאת.
manage-translate-unavailable = דבר במכשיר הזה אינו מתרגם בין השפות האלה.
manage-translate-incomplete = { $service } לא תרגם את כל ההודעה.
manage-translate-couldnt-reach = לא ניתן להגיע אל { $service }.
manage-translate-key-refused = { $service } דחה את מפתח ה-API שלו.

manage-translate-key-needed = { $service } דורש מפתח API: הגדירו את { $variable } בהגדרות ← מפתחים.
manage-translate-quota = מפתח ה-API של { $service } מיצה את המכסה שלו לעת עתה.
manage-translate-busy = { $service } מקבל יותר מדי בקשות כרגע. נסו שוב מאוחר יותר.
manage-translate-answered = { $service } השיב עם שגיאה { $status }.

manage-translate-answered-with = { $service } השיב עם שגיאה { $status }: { $message }
manage-translate-system-failed = { $service } לא הצליח לתרגם את ההודעה.
manage-translate-model-wont-load = מודל התרגום { $model } לא נטען. מחקו אותו והורידו אותו שוב.

translate-this-message-is-in = ההודעה הזו ב-{ $language }.
translate-translate = תרגום
translate-always-translate = תרגום { $language } תמיד
translate-never-translate = אף פעם לא לתרגם { $language }
translate-translating-from = מתרגם מ-{ $language }…
translate-allow = התרת { $service }
translate-download-instead = הורדת מודל במקום זאת ({ $size })
translate-sends-to = תרגום ההודעה הזו ב-{ $language } שולח אותה אל { $service } ({ $host }).
translate-needs-download = תרגום { $language } במכשיר הזה דורש את מודל Envoy Translate שלה (הורדה של { $size }).
translate-download = הורדה
translate-downloading = מוריד את מודל התרגום ל-{ $language }… { $percent }%
translate-original-in = מוצג המקור, ב-{ $language }.
translate-translated-from = תורגם מ-{ $language } על ידי { $service }.
translate-show-translation = הצגת התרגום
translate-show-original = הצגת המקור
translate-couldnt = לא ניתן לתרגם את ההודעה הזו ב-{ $language }: { $error }
translate-try-again = ניסיון חוזר
translate-nothing-translates = ההודעה הזו ב-{ $language }, ודבר במכשיר הזה עדיין אינו מתרגם אותה.
translate-nothing-translates-keys = ההודעה הזו ב-{ $language }. ל-Picacho עדיין אין מודל תרגום עבורה, ולא הוגדר שירות תרגום: הגדירו את { $variables } בהגדרות ← מפתחים (או בסביבה של Picacho) כדי להשתמש באחד.

translate-translation = תרגום
translate-translate-mail = תרגום דואר
translate-translate-mail-caption = הצעה לתרגם הודעות שנכתבו בשפות שאינכם קוראים. כיבוי האפשרות הזו מוחק את מודלי התרגום ש-Picacho הוריד.
translate-into = תרגום ל
translate-into-system = שפת המערכת שלכם
translate-target-system = שפת המערכת ({ $language })
translate-always-title = תרגום תמיד
translate-always-caption = הודעות בשפות האלה מתורגמות ברגע שהן נפתחות.
translate-never-title = לא להציע תרגום
translate-never-caption = שפות שאתם קוראים מלבד { $language }.
translate-add = הוספה
translate-services = מי מתרגם
translate-services-caption = נוסו לפי הסדר הזה: הראשון שמכיר את שפת ההודעה מתרגם. דואר מוצפן אף פעם לא נשלח לשום מקום.
translate-pill-on-device = במכשיר הזה
translate-pill-sends = שולח דואר אל { $host }
translate-asks-first = שואל קודם
translate-stop-allowing = הפסקת היתר
translate-services-need-keys = הגדירו את { $variables } בהגדרות ← מפתחים (או בסביבה של Picacho) כדי לתרגם עם עוד שירותים.
translate-models = Envoy Translate
translate-own-models = שימוש בהם תחילה
translate-own-models-caption = תרגום במכשיר הזה עם Envoy Translate לפני התרגום והשירותים של המערכת.
translate-models-caption = כל שפה שהורדה מתרגמת אל { $language }, כ-80 MB.
translate-download-language = הורדת שפה
translate-language-size = { $language } · { $size }
translate-none-downloaded = עדיין לא הורדו שפות.
translate-no-models-into = Envoy Translate עדיין אינו מתרגם אל { $language }.
translate-no-models-here = בגרסה הזו של Picacho עדיין אין מודלים של Envoy Translate להורדה.
translate-model-downloading = מוריד… { $percent }%
translate-delete = מחיקה
translate-models-credit = מודלי התרגום של Picacho עצמו, במכשיר הזה. נבנו מהמודלים OPUS-MT של Helsinki-NLP (Apache-2.0) ושל פרויקט HPLT (CC-BY-4.0), והומרו ל-8 סיביות על ידי Picacho.
translate-local-ai-link = הגדרות בינה מלאכותית מקומית
translate-mb = { $mb } MB

translate-local-ai-off = כבוי. Envoy Translate, מודלי התרגום של Picacho עצמו, מתרגם דואר במכשיר הזה, ומורד לפי שפה.
translate-local-ai-none = לא הורדו שפות של Envoy Translate.
translate-local-ai-downloaded =
    { $count ->
        [one] שפה אחת הורדה, { $size } MB
       *[other] { $count } שפות הורדו, { $size } MB
    }
translate-open-settings = הגדרות תרגום
