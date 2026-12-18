meetings-answer-yes = כן
meetings-answer-maybe = אולי
meetings-answer-no = לא
meetings-poll-subject = בחרו זמן: { $title }
meetings-poll-intro = { $name } מחפש/ת זמן ל{ $title }.
meetings-poll-where = איפה: { $place }
meetings-poll-times = אילו מהזמנים האלה מתאימים לך? ({ $zone })
meetings-poll-how = השיבו כן, אולי או לא אחרי כל מספר, או השתמשו בקישורים.
meetings-poll-only-this = רק הזמן הזה מתאים
meetings-poll-answer = לענות על כל זמן
meetings-poll-form-intro = שנו כל תשובה ל־כן, אולי או לא, ואז שלחו.
meetings-polls = סקרי פגישות
meetings-polls-about = למצוא זמן עם אנשים מחוץ ללוח השנה שלך
meetings-polls-about-caption = הציעו כמה זמנים בדואר. עונים בתשובה, וההזמנה יוצאת כשהתשובות מגיעות.
meetings-poll-new = סקר חדש
meetings-poll-check = לבדוק תשובות
meetings-poll-checking = בודק…
meetings-poll-title = כותרת
meetings-poll-title-hint = פגישת תכנון
meetings-poll-people = לשאול את
meetings-poll-people-hint = ana@example.com, bo@example.com
meetings-poll-place = איפה
meetings-poll-place-hint = חדר או קישור לשיחת וידאו
meetings-poll-from = לשלוח מ
meetings-poll-length = משך
meetings-minutes = { $minutes } דק׳
meetings-days =
    { $days ->
        [one] יום אחד
        [two] יומיים
       *[other] { $days } ימים
    }
meetings-poll-times-label = זמנים להצעה
meetings-poll-times-caption = זמנים פנויים בשעות העבודה שלך. בחרו בין 2 ל־{ $most }.
meetings-poll-looking = מחפש זמנים פנויים…
meetings-poll-no-free-times = אין זמנים פנויים בשבועיים הקרובים.
meetings-poll-look-again = לחפש שוב
meetings-poll-open-for = פתוח למשך
meetings-poll-auto = לשלוח את ההזמנה לבד
meetings-poll-auto-caption = כשכולם עונים, או כשהסקר נסגר, הזמן הטוב ביותר יוצא כהזמנה.
meetings-poll-send = לשלוח סקר
meetings-poll-sent =
    { $count ->
        [one] הסקר נשלח לאדם אחד.
        [two] הסקר נשלח לשני אנשים.
       *[other] הסקר נשלח ל־{ $count } אנשים.
    }
meetings-poll-state-open = { $answered } מתוך { $asked } ענו · נסגר { $closes }
meetings-poll-state-ready = התשובות הגיעו. בחרו זמן.
meetings-poll-state-sending = שולח את ההזמנה…
meetings-poll-state-scheduled = ההזמנה נשלחה ל־{ $time }
meetings-poll-state-no-time = אין זמן שמתאים לכולם. בחרו אחד בכל זאת, או עצרו את הסקר.
meetings-poll-state-cancelled = נעצר
meetings-poll-tally = כן { $yes }, אולי { $maybe }, לא { $no }
meetings-poll-pick-hint = בחרו זמן כדי לשלוח את ההזמנה שלו עכשיו.
meetings-poll-pick = לשלוח הזמנה
meetings-poll-pick-title = לשלוח את ההזמנה?
meetings-poll-pick-body =
    { $count ->
        [one] { $title } ב־{ $time } יישלח לאדם שנשאל.
        [two] { $title } ב־{ $time } יישלח לשני האנשים שנשאלו.
       *[other] { $title } ב־{ $time } יישלח ל־{ $count } האנשים שנשאלו.
    }
meetings-poll-stop = לעצור
meetings-poll-stop-title = לעצור את הסקר?
meetings-poll-stop-body = תשובות ל{ $title } לא ייקראו יותר. אף אחד לא מקבל הודעה.
meetings-poll-forget = להסיר
meetings-poll-sent-invitation = ההזמנה נשלחה.
meetings-poll-scheduled = ההזמנה ל{ $title } נשלחה.
meetings-poll-ready = התשובות ל{ $title } הגיעו. בחרו זמן.
meetings-poll-no-time = אין זמן שמתאים לכולם ב{ $title }.
meetings-poll-not-sent = לא ניתן לשלוח את ההזמנה ל{ $title }: { $why }
meetings-poll-gone = הסקר הזה כבר לא קיים.
meetings-poll-no-account = החשבון שממנו נשלח הסקר כבר לא קיים.
meetings-poll-needs-title = תנו לסקר כותרת.
meetings-poll-bad-address = { $address } אינה כתובת דוא״ל.
meetings-poll-needs-people = הוסיפו מישהו לשאול.
meetings-poll-too-many-people = סקר יכול לשאול עד { $most } אנשים.
meetings-poll-needs-times = בחרו לפחות שני זמנים.
meetings-poll-too-many-times = סקר יכול להציע עד { $most } זמנים.
meetings-poll-already-sent = ההזמנה של הסקר הזה כבר נשלחה.
meetings-poll-being-sent = ההזמנה של הסקר הזה נשלחת עכשיו.
meetings-booking-links = קישורי הזמנה
meetings-booking-add = להוסיף דפי הזמנה מ
meetings-booking-add-caption = דפים שבהם אנשים קובעים איתך זמן בעצמם. שתפו אותם מ„הוספת זמנים פנויים” בעורך.
meetings-booking-kept = קישור משלך
meetings-booking-calcom-about = צרו מפתח API ב־Cal.com תחת Settings → Developer → API keys.
meetings-booking-nextcloud-about = פגישות מאפליקציית לוח השנה של Nextcloud. צרו סיסמת אפליקציה תחת הגדרות ← אבטחה.
meetings-booking-proton-about = דפי הזמנה מ־Proton Calendar, דרך חשבון ה־Proton שלך.
meetings-booking-kept-about = ללוחות שנה של CalDAV ו־Pinal אין דפי הזמנה. שמרו כאן דף שיצרתם במקום אחר כדי לשתף אותו.
meetings-booking-api-key = מפתח API
meetings-booking-calcom-server = שרת API (לאירוח עצמי בלבד)
meetings-booking-app-password = סיסמת אפליקציה
meetings-booking-proton-account = חשבון Proton
meetings-booking-connect = להוסיף
meetings-booking-count =
    { $count ->
        [one] דף אחד
        [two] שני דפים
       *[other] { $count } דפים
    }
meetings-booking-new = דף חדש
meetings-booking-remove = להסיר
meetings-booking-remove-title = להסיר את השירות?
meetings-booking-remove-body = { $service } והדפים שלו נשארים כמו שהם. Picacho שוכח את פרטי הכניסה.
meetings-booking-title = כותרת
meetings-booking-title-hint = שיחת היכרות
meetings-booking-address = כתובת
meetings-booking-make = להוסיף דף
meetings-booking-hidden = מוסתר
meetings-booking-no-link = אין קישור כאן
meetings-booking-copy = להעתיק קישור
meetings-booking-open = לפתוח
meetings-booking-hide = להסתיר
meetings-booking-show = להציג
meetings-booking-delete-title = למחוק את הדף?
meetings-booking-delete-body = { $title } יימחק בשירות שלו. זמנים שכבר נקבעו נשארים.
meetings-booking-insert = להוסיף את { $title }
meetings-booking-untitled = דף הזמנה
meetings-booking-bad-link = הזינו את כתובת הדף, שמתחילה ב־https://.
meetings-booking-service-gone = השירות הזה כבר לא מוגדר.
meetings-booking-sign-in-again = המפתח או הסיסמה שלו לא נמצאים במחזיק המפתחות. הסירו והוסיפו אותו מחדש.
meetings-booking-too-many-services = אפשר להוסיף עד { $most } שירותים.
meetings-booking-too-many-links = אפשר לשמור עד { $most } קישורים.
meetings-booking-needs-proton = בחרו חשבון Proton שמחובר כאן.
meetings-booking-needs-title = תנו לדף כותרת.
meetings-booking-cant-hide = השירות הזה לא יכול להסתיר דף.
sync-booking-bad-server = הזינו את כתובת השרת, למשל https://cloud.example.com.
sync-booking-https-only = השרת חייב להשתמש ב־HTTPS.
sync-booking-unreachable = לא ניתן להגיע אל { $service }.
sync-booking-refused-sign-in = { $service } לא קיבל את המפתח או הסיסמה.
sync-booking-answered = { $service } ענה { $status }{ $detail }.
sync-booking-unreadable = { $service } שלח תשובה ש־Picacho לא יכול לקרוא.
sync-booking-needs-key = הזינו מפתח API.
sync-booking-needs-password = הזינו שם משתמש וסיסמת אפליקציה.
sync-booking-bad-page = זה לא דף של השירות הזה.
sync-proton-booking-no-calendar = צרו קודם לוח שנה משלכם ב־Proton Calendar.
meetings-booking-no-hours = שעות העבודה שלך לא משאירות זמן לדף הזה.

meetings-booking-edit = עריכה

meetings-booking-notes = הערות

meetings-booking-notes-hint = על מה הפגישה

meetings-booking-place = מקום

meetings-booking-place-hint = איפה נפגשים

meetings-booking-calendar = הזמנות נכנסות אל

meetings-booking-calendar-caption = היומן שאליו מתווספות הזמנות חדשות.

meetings-booking-save = שמירת הדף

meetings-booking-changed = הדף שונה.

meetings-booking-with-meet = Proton Meet

meetings-booking-notice = הזמנה לפחות

meetings-booking-notice-caption = כמה זמן לפני מועד אפשר להזמין אותו.

meetings-booking-notice-none = בכל זמן

meetings-booking-notice-two-hours = שעתיים מראש

meetings-booking-notice-next-day = מהיום הבא

meetings-booking-notice-two-days = יומיים מראש

meetings-booking-busy-from = זמן עסוק לפי

meetings-booking-busy-from-caption = אירועים בהיומנים האלה מונעים הזמנה. היומן של הדף עצמו תמיד נספר.

meetings-booking-reading-calendars = קורא את היומנים שלכם…

meetings-booking-meet = הוספת קישור Proton Meet

meetings-booking-meet-caption = Proton יוצרת פגישת וידאו לכל הזמנה.

meetings-booking-cant-change = אי אפשר לשנות כאן את הדפים של השירות הזה.

meetings-booking-page-gone = הדף הזה כבר לא קיים. קראו שוב את הדפים.

sync-proton-booking-bad-notice = בחרו כמה מראש אפשר להזמין.

sync-proton-booking-not-your-calendar = בחרו יומנים של חשבון ה-Proton הזה.

sync-proton-booking-too-many-calendars = בחרו עד { $most } יומנים.

sync-proton-booking-page-gone = ל-Proton אין יותר את הדף הזה. קראו שוב את הדפים.

sync-proton-booking-cant-open = אי אפשר לפתוח כאן את הקישור של הדף הזה, ולכן אי אפשר לשנות אותו כאן.

meetings-no-poll-in-message = אין סקר בהודעה הזו.

meetings-poll-was-cancelled = הסקר הזה בוטל.

meetings-poll-is-closed = ההצבעה בסקר הזה הסתיימה.

meetings-vote-first = בחרו קודם כן, אולי או לא עבור מועד.

meetings-poll-other-mode = הסקר הזה מבקש סוג הצבעה ש-Picacho לא יכולה לשלוח.
