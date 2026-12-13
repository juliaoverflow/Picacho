# Picacho בעברית: תרגום של locales/en/ask.ftl

ask-turn-on-first = קודם יש להפעיל את „לשאול את תיבת הדואר” בהגדרות ← בינה מלאכותית מקומית.

ask-type-a-question = יש להקליד שאלה.

ask-no-model = עדיין אין כאן מודל שיכול לענות. אפשר להגדיר שרת מודלים, או להוריד את Qwen3 תחת סיכומים.

ask-empty-answer = { $model } לא נתן תשובה.

ask-server-bad-address = זו לא כתובת של שרת. יש להשתמש ב־http:// או https:// עם שם מארח, כמו http://127.0.0.1:11434.

ask-server-off = הארגון שלך לא מאפשר לשלוח דואר לשרתי מודלים.

ask-server-internet = השרת הזה נמצא באינטרנט. אפשר להשתמש רק בשרתים במכשיר הזה או ברשת שלך.

ask-server-not-this-computer = כאן אפשר להשתמש רק בשרת מודלים במכשיר הזה.

ask-server-unresolved = השם של השרת הזה לא נמצא.

ask-server-unreachable = אין גישה לשרת המודלים.

ask-server-answered = שרת המודלים השיב { $status }.

ask-server-unreadable = אי אפשר לקרוא את התשובה של שרת המודלים.

ask-server-choose-a-model = יש לבחור מודל.

ask-server-bad-key = אי אפשר להשתמש במפתח הזה.

ask-server-kind-other = שרת אחר

ask-policy-sets-no-model-servers = דואר אף פעם לא נשלח לשרתי מודלים.

ask-policy-sets-model-servers-here = אפשר להשתמש רק בשרתי מודלים במכשיר הזה.

ask-policy-invalid-model-servers = ההגדרה { $key } במדיניות לא תקינה, ולכן שום דבר לא נשלח לשרתי מודלים.

ask-inbox-ask-your-inbox = לשאול את תיבת הדואר

ask-inbox-palette-keywords = שאלה תשובה בינה מלאכותית חיפוש דואר

ask-inbox-placeholder = לשאול על הדואר שלך, כמו „מתי מתחדש ביטוח הרכב שלי?”

ask-inbox-ask = לשאול

ask-inbox-stop = עצירה

ask-inbox-caption = התשובות מגיעות מהדואר, הקבצים המצורפים, האירועים וההערות במכשיר הזה, עם קישור למקור של כל פרט.

ask-inbox-searching = מחפש בדואר שלך…

ask-inbox-writing = { $model } כותב את התשובה…

ask-inbox-writing-plain = כותב את התשובה…

ask-inbox-nothing-found = שום דבר במכשיר הזה לא מתאים. כדאי לנסות מילים אחרות.

ask-inbox-uncited = התשובה הזו לא מצטטת שום מקור. כדאי לבדוק אותה לפני שסומכים עליה.

ask-inbox-sources = מקורות

ask-inbox-page = עמוד { $page }

ask-inbox-answered-by = { $count ->
    [one] { $model } ענה מפריט אחד במכשיר הזה.
    [two] { $model } ענה משני פריטים במכשיר הזה.
   *[other] { $model } ענה מ־{ $count } פריטים במכשיר הזה.
}

ask-inbox-check = דואר יכול לנסות להטעות מודל. כדאי לבדוק את מה שחשוב במקורות.

ask-inbox-withheld = { $count ->
    [one] פריט מוצפן אחד לא נמסר לשרת המודלים.
    [two] שני פריטים מוצפנים לא נמסרו לשרת המודלים.
   *[other] { $count } פריטים מוצפנים לא נמסרו לשרת המודלים.
}

ask-inbox-switch-caption = עונה על שאלות מהדואר, הקבצים המצורפים, האירועים וההערות במכשיר הזה, עם קישורים למקור של כל תשובה.

ask-inbox-who = לשאול שאלה

ask-inbox-who-caption = שרת מודלים עונה אם הוגדר אחד, ואם לא, המודל של Apple, ‏Gemini Nano או Qwen3 אם הוא במכשיר הזה. זמין גם בלוח הפקודות.

ask-inbox-open = לפתוח את „לשאול את תיבת הדואר”

ask-inbox-use-a-server = להשתמש בשרת מודלים

ask-inbox-server-caption = Ollama, ‏llama.cpp, ‏LM Studio או שרת אחר עם API תואם OpenAI, במכשיר הזה או ברשת שלך. דואר מוצפן נשלח רק לשרת במכשיר הזה.

ask-inbox-server-caption-here = Ollama, ‏llama.cpp, ‏LM Studio או שרת אחר עם API תואם OpenAI, במכשיר הזה.

ask-inbox-server-kind = שרת

ask-inbox-address = כתובת

ask-inbox-address-caption = להשאיר ריק לכתובת הרגילה של השרת במכשיר הזה. לשרת ברשת שלך או ב־tailnet: הכתובת שלו שם, כמו http://192.168.1.20:11434.

ask-inbox-model = מודל

ask-inbox-find-models = חיפוש מודלים

ask-inbox-no-models = השרת לא מציג אף מודל.

ask-inbox-key = מפתח

ask-inbox-key-caption = רק אם השרת מבקש. נשמר במחזיק המפתחות של המערכת.

ask-inbox-key-kept = מפתח שמור במחזיק המפתחות של המערכת. אפשר להקליד אחר כדי להחליף אותו.

ask-inbox-key-placeholder = מפתח

ask-inbox-forget-key = לשכוח את המפתח

ask-inbox-context = הקשר

ask-inbox-context-caption = כמה המודל קורא בבת אחת. גדול יותר מוצא יותר, אם השרת מוגדר לכך.

ask-inbox-context-k = { $size }K

ask-inbox-save = שמירה

ask-inbox-saving = שומר…

ask-inbox-server-saved = נשמר.

ask-server-service-name = שרת המודלים שלך

ask-server-private = דואר מוצפן לא נשלח לשרת מודלים במחשב אחר, ושום דבר במכשיר הזה לא מסכם אותו.

ask-inbox-server-summaries = להשתמש בו לסיכומים

ask-inbox-server-summaries-caption = דואר חדש נשלח לשרת לסיכום כשהוא מגיע. דואר מוצפן רק לשרת במכשיר הזה.

ask-inbox-server-writing = להשתמש בו לעזרה בכתיבה

ask-inbox-server-writing-caption = הטיוטה שלך וההודעה שעליה עונים נשלחות לשרת כשמבקשים עזרה. דואר מוצפן רק לשרת במכשיר הזה.
