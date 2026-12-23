# Picacho בעברית: תרגום של locales/en/sync.ftl

sync-auth-dns-isnt-available = DNS אינו זמין
sync-auth-dns-didnt-answer-in-time = DNS לא השיב בזמן
sync-auth-s-mail-servers-dns-records-fail = רשומות ה-DNS של שרתי הדואר של { $domain } נכשלות באימות DNSSEC
sync-auth-s-dane-records-fail-dnssec-validation = רשומות ה-DANE של { $host } נכשלות באימות DNSSEC, ולכן אי אפשר למסור דואר אל { $domain } באופן מאובטח
sync-auth-not-an-address = אינה כתובת

sync-caldav-the-calendar-server-didnt-list-your = שרת היומן לא פירט את המשימות שלכם.
sync-caldav-the-server-couldnt-say-when-free = השרת לא הצליח לומר מתי { $people } { $count ->
        [one] פנוי/ה
       *[other] פנויים
    }.
sync-caldav-the-servers-answer-couldnt-be-read = לא ניתן היה לקרוא את התשובה של השרת.
sync-caldav-the-time-asked-about-ends-before = הזמן שנשאל עליו מסתיים לפני שהוא מתחיל.
sync-caldav-this-calendar-takes-at-most-guests = היומן הזה מקבל לכל היותר { $most } אורחים לאירוע.
sync-caldav-this-calendar-doesnt-take-events-at = היומן הזה אינו מקבל אירועים בתאריך הזה.
sync-caldav-this-calendar-takes-at-most-repeats = היומן הזה מקבל לכל היותר { $most } חזרות של אירוע. תנו לחזרות סוף.
sync-caldav-the-event-has-no-identifier = לאירוע אין מזהה.
sync-caldav-this-event-is-too-large-for = האירוע הזה גדול מדי עבור היומן ({ $kilobytes } KB לכל היותר). קצרו את ההערות שלו או הסירו אורחים.
sync-caldav-give-the-calendar-a-name = תנו שם ליומן.
sync-caldav-save-the-event-before-attaching-files = שמרו את האירוע לפני צירוף קבצים.
sync-caldav-this-calendar-server-cant-keep-attachments = שרת היומן הזה אינו יכול לשמור קבצים מצורפים.
sync-caldav-this-event-has-as-many-attachments = באירוע הזה יש כמה קבצים מצורפים שהשרת מאפשר ({ $most }).
sync-caldav-this-attachment-isnt-kept-by-the = הקובץ המצורף הזה אינו נשמר על ידי שרת היומן.
sync-caldav-this-event-has-no-resource-name = לאירוע הזה אין שם משאב.
sync-caldav-this-calendar-server-cant-show-one-event = שרת היומן הזה אינו יכול להציג אירוע אחד בכמה יומנים.
sync-caldav-this-file-is-too-large-to-mb = הקובץ הזה גדול מדי לצירוף לאירוע הזה ({ $megabytes } MB לכל היותר).
sync-caldav-this-file-is-too-large-to-kb = הקובץ הזה גדול מדי לצירוף לאירוע הזה ({ $kilobytes } KB לכל היותר).

sync-carddav-write-something-to-look-for = כתבו משהו לחיפוש.

sync-carddav-no-resource-name = לאיש הקשר הזה אין שם בשרת שלפיו אפשר להעביר אותו.
sync-carddav-give-the-address-book-a-name = תנו שם לפנקס הכתובות.
sync-carddav-no-address-book-on-the-server = אף פנקס כתובות בשרת אינו יכול לקבל אנשי קשר חדשים.
sync-carddav-this-contact-is-too-large-for = איש הקשר הזה גדול מדי עבור פנקס הכתובות ({ $kilobytes } KB לכל היותר). השתמשו בתמונה קטנה יותר.

sync-dav-the-servers-answer-couldnt-be-read = לא ניתן היה לקרוא את התשובה של השרת.
sync-dav-couldnt-reach = לא ניתן להגיע אל { $host }
sync-dav-the-server-is-out-of-storage = לשרת נגמר האחסון עבור החשבון שלכם. פנו מקום שם ונסו שוב.
sync-dav-the-server-didnt-accept-the-user = השרת לא קיבל את שם המשתמש והסיסמה.
sync-dav-this-was-changed-on-the-server = זה שונה בינתיים בשרת. קראו אותו שוב ונסו שוב.
sync-dav-the-server-sent-picacho-to-an = השרת שלח את Picacho לכתובת ללא הצפנה.
sync-dav-the-server-sent-picacho-to-outside = השרת שלח את Picacho אל { $host }, מחוץ לדומיין שלו; הזינו את הכתובת הזו במקום, אם היא נכונה.
sync-dav-the-server-redirected-too-many-times = השרת הפנה יותר מדי פעמים.
sync-dav-this-server-doesnt-say-where-your = השרת הזה אינו אומר לאן האוספים שלכם הולכים.
sync-dav-this-server-cant-say-when-people = השרת הזה אינו יכול לומר מתי אנשים פנויים (אין תיבת יוצא לתזמון).
sync-dav-the-server-refused = השרת סירב ל-{ $properties }.
sync-dav-the-server-didnt-say-the-saved = השרת לא אמר את ה-ETag של הגרסה השמורה.
sync-dav-the-server-didnt-accept-the-new = השרת לא קיבל את השם או הצבע החדשים.
sync-dav-this-server-has-no-scheduling-inbox = לשרת הזה אין תיבת נכנס לתזמון.
sync-dav-the-server-has-no-room-for = לשרת אין מקום לקובץ המצורף הזה.
sync-dav-the-server-didnt-change-the-attachment = השרת לא שינה את הקובץ המצורף ({ $status }).
sync-dav-a-copy-or-move-stays-on = העתקה או העברה נשארות בשרת אחד.
sync-dav-the-server-didnt-all-of-it =
    { $action ->
        [copy] השרת לא העתיק את כולו.
       *[move] השרת לא העביר את כולו.
    }
sync-dav-the-server-didnt-say-the-locks = השרת לא אמר את האסימון של הנעילה.
sync-dav-someone-else-is-editing-this-on = מישהו אחר עורך את זה בשרת. נסו שוב כשיסיים.
sync-dav-the-servers-answer-is-too-large = התשובה של השרת גדולה מדי.
sync-dav-the-servers-changes-came-without-a = השינויים של השרת הגיעו בלי אסימון סנכרון.
sync-dav-enter-the-servers-address = הזינו את כתובת השרת.
sync-dav-the-servers-address-isnt-valid = כתובת השרת אינה תקינה.
sync-dav-the-servers-address-must-start-with = כתובת השרת חייבת להתחיל ב-https://.
sync-dav-this-server-doesnt-list-any-for = השרת הזה אינו מפרט כאלה עבור החשבון שלכם.
sync-dav-nothing-was-found-on-the-server = לא נמצא דבר בשרת עבור החשבון שלכם.
sync-dav-the-server-no-longer-knows-what = השרת כבר אינו יודע מה השתנה מאז הסנכרון האחרון.
sync-dav-the-server = השרת
sync-dav-another-server = שרת אחר
sync-dav-this-file-is-larger-than-the = הקובץ הזה גדול ממה ששרת היומן מקבל.
sync-dav-this-event-has-as-many-attachments = באירוע הזה יש כמה קבצים מצורפים שהשרת מאפשר.
sync-dav-that-attachment-is-no-longer-on = הקובץ המצורף הזה כבר אינו באירוע. קראו אותו שוב.
sync-dav-that-occurrence-isnt-part-of-the = המופע הזה אינו חלק מהאירוע.
sync-dav-the-calendar-server-refused-the-attachment = שרת היומן סירב לקובץ המצורף.
sync-dav-the-server-doesnt-allow-this-change = השרת אינו מאפשר את השינוי הזה.
sync-dav-another-address = כתובת אחרת
sync-dav-the-server-has-no-such-item = בשרת אין פריט כזה (404).
sync-dav-the-server-answered = השרת השיב { $status }.
sync-dav-the-server-is-busy-seconds =
    השרת עסוק; נסו שוב בעוד { $seconds ->
        [one] שנייה
        [two] שתי שניות
       *[other] { $seconds } שניות
    }.
sync-dav-the-server-is-busy-minutes =
    השרת עסוק; נסו שוב בעוד { $minutes ->
        [one] דקה
        [two] שתי דקות
       *[other] { $minutes } דקות
    }.
sync-dav-the-server-moved-this-to = השרת העביר את זה אל { $host }.

sync-dsn-status =
    { $action ->
        [failed] לא ניתן היה למסור אל { $recipient }.
        [delayed] המסירה אל { $recipient } מתעכבת; השרת עדיין מנסה.
        [delivered] ההודעה נמסרה אל { $recipient }.
        [relayed] ההודעה הועברה הלאה עבור { $recipient } לשרת שאינו מדווח על מסירה.
        [expanded] ההודעה נמסרה אל { $recipient } והועברה הלאה לכתובות אחרות.
        [transferred] ההודעה הועברה הלאה עבור { $recipient } לשרת אחר שעוקב אחר דואר.
        [opaque] ייתכן שההודעה הגיעה או לא הגיעה אל { $recipient } בשרת הזה; הוא לא אומר.
       *[other] הסטטוס של { $recipient } לא ידוע.
    }

sync-dsn-status-why =
    { $action ->
        [failed] לא ניתן היה למסור אל { $recipient }: { $why }.
       *[delayed] המסירה אל { $recipient } מתעכבת; השרת עדיין מנסה: { $why }.
    }

sync-fido-proton-didnt-say-which-security-keys = Proton לא אמר באילו מפתחות אבטחה להשתמש.
sync-fido-proton-sent-no-challenge = Proton לא שלח אתגר.
sync-fido-proton-didnt-name-itself-for-the = Proton לא נקב בשמו עבור המפתח.
sync-fido-proton-asked-for-a-security-key = Proton ביקש מפתח אבטחה עבור { $rp_id }, שאינו Proton.
sync-fido-this-security-key-is-locked-after = מפתח האבטחה הזה ננעל לאחר יותר מדי קודי PIN שגויים. נתקו אותו וחברו אותו שוב, או אפסו אותו.
sync-fido-the-security-key-wasnt-touched-in = לא נגעו במפתח האבטחה בזמן. נסו שוב.
sync-fido-using-the-security-key-was-cancelled = השימוש במפתח האבטחה בוטל.
sync-fido-picacho-isnt-allowed-to-use-bluetooth = Picacho אינו מורשה להשתמש כאן ב-Bluetooth או במפתחות אבטחה של USB. אפשרו זאת בהגדרות המערכת ונסו שוב.
sync-fido-a-passkey-on-another-device-needs = passkey במכשיר אחר דורש Bluetooth פועל, כאן ושם, כדי לדעת שהוא בקרבת מקום. הפעילו Bluetooth (ואפשרו ל-Picacho להשתמש בו בהגדרות ← פרטיות ואבטחה ← Bluetooth), או השתמשו במפתח אבטחה.
sync-fido-a-passkey-on-a-phone-needs = passkey בטלפון דורש Bluetooth פועל במחשב הזה, כדי לדעת שהטלפון בקרבת מקום. הפעילו Bluetooth, או השתמשו במפתח אבטחה.
sync-fido-that-key-or-passkey-isnt-registered = המפתח או ה-passkey הזה אינו רשום בחשבון Proton הזה. השתמשו באחר, או בקוד מאפליקציית האימות שלכם.
sync-fido-the-connection-to-the-security-key = החיבור למפתח האבטחה אבד. השאירו אותו במקומו עד שזה יסתיים, ונסו שוב.
sync-fido-the-security-key-or-passkey-didnt = מפתח האבטחה או ה-passkey לא עבד ({ $error }).
sync-fido-windows-hello-isnt-available-on-this = Windows Hello אינו זמין בגרסה הזו של Windows.
sync-fido-that-security-key-couldnt-be-used = לא ניתן היה להשתמש במפתח האבטחה הזה. השאירו אותו במקומו עד שזה יסתיים, או נסו אחר.
sync-fido-no-security-key-was-found-plug = לא נמצא מפתח אבטחה. חברו אחד ונסו שוב.
sync-fido-flatpak-cant-see-security-keys = לא נמצא מפתח אבטחה: ה-Flatpak הזה אינו רואה מפתחות אבטחה של USB אלא אם תתנו לו לראות את ההתקנים שלכם. הריצו `flatpak override --user --device=all tech.pinal.picacho`, הפעילו את Picacho מחדש ונסו שוב.
sync-fido-sign-in-cancelled = הכניסה בוטלה.
sync-fido-your-phone-didnt-connect-in-time = הטלפון שלכם לא התחבר בזמן. נסו שוב, עם Bluetooth פועל בשני המכשירים.
sync-fido-proton-named-itself-oddly-for-the = Proton נקב בשמו בצורה מוזרה עבור המפתח.
sync-fido-windows-hello-stopped-unexpectedly = Windows Hello נעצר באופן בלתי צפוי ({ $error }).
sync-fido-that-security-key-couldnt-be-used-2 = לא ניתן היה להשתמש במפתח האבטחה הזה. החזיקו אותו במקומו עד שזה יסתיים, או נסו אחר.
sync-fido-use-a-security-key = שימוש במפתח אבטחה
sync-fido-use-a-passkey = שימוש ב-passkey
sync-fido-use-a-passkey-on-another-device = שימוש ב-passkey במכשיר אחר
sync-fido-use-a-passkey-on-your-phone = שימוש ב-passkey בטלפון שלכם
sync-fido-use-a-passkey-or-security-key = שימוש ב-passkey או במפתח אבטחה
sync-fido-connecting-to-your-phone = מתחבר לטלפון שלכם…
sync-fido-confirm-the-sign-in-on-your = אשרו את הכניסה בטלפון שלכם.
sync-fido-talking-to-your-phone = מדבר עם הטלפון שלכם…
sync-fido-that-pin-isnt-right-enter-your = קוד ה-PIN הזה אינו נכון. הזינו את קוד ה-PIN של מפתח האבטחה שלכם.
sync-fido-this-security-key-has-a-pin = למפתח האבטחה הזה יש קוד PIN. הזינו אותו כדי להשתמש במפתח.
sync-fido-that-pin-isnt-the-right-length = קוד ה-PIN הזה אינו באורך הנכון. הזינו את קוד ה-PIN של מפתח האבטחה שלכם.
sync-fido-plug-in-your-security-key-or = חברו את מפתח האבטחה שלכם, או הפעילו NFC כדי להחזיק אותו מול הטלפון…
sync-fido-plug-in-your-security-key = חברו את מפתח האבטחה שלכם…
sync-fido-keep-holding-your-security-key = המשיכו להחזיק את מפתח האבטחה שלכם…
sync-fido-that-security-key-couldnt-be-used-3 = לא ניתן היה להשתמש במפתח האבטחה הזה.
sync-fido-the-security-key-didnt-sign-in = מפתח האבטחה לא נכנס.

sync-forwarding-enter-the-servers-address-like-https = הזינו את כתובת השרת, כמו https://…
sync-forwarding-the-server-must-use-https = השרת חייב להשתמש ב-https://.
sync-forwarding-enter-an-api-key = הזינו מפתח API.
sync-forwarding-the-api-key-has-a-line = במפתח ה-API יש שבירת שורה.
sync-forwarding-could-not-reach = לא ניתן להגיע אל { $label }
sync-forwarding-did-not-accept-the-api-key = { $label } לא קיבל את מפתח ה-API. בדקו אותו ונסו שוב.
sync-forwarding-answered = { $label } השיב { $status }{ $detail }
sync-forwarding-sent-a-reply-picacho-cant-read = { $label } שלח תשובה ש-Picacho לא מסוגל לקרוא
sync-forwarding-firefox-relay-sent-an-unexpected-reply = Firefox Relay שלח תשובה בלתי צפויה
sync-forwarding-simplelogin-wont-make-more-aliases-on = SimpleLogin לא ייצור עוד כינויים במסלול הזה.
sync-forwarding-simplelogin-no-longer-offers-that-domain = SimpleLogin כבר אינו מציע את הדומיין הזה. בחרו אחר.
sync-forwarding-simplelogin-has-no-mailbox-to-forward = ל-SimpleLogin אין תיבת דואר שאליה אפשר להעביר את הכינוי
sync-forwarding-the-new-alias-was-made-but = הכינוי החדש נוצר, אבל הכתובת שלו חסרה בתשובה
sync-forwarding-answered-2 = { $label } השיב { $status }
sync-forwarding-simplelogin-did-not-change-the-alias = SimpleLogin לא שינה את הכינוי
sync-forwarding-only-simplelogin-has-reverse-aliases = רק ל-SimpleLogin יש כינויים הפוכים
sync-forwarding-listing-the-reverse-aliases-failed = הצגת הכינויים ההפוכים נכשלה
sync-forwarding-only-simplelogin-lists-an-aliass-activity = רק SimpleLogin מציג את הפעילות של כינוי
sync-forwarding-reading-the-aliass-activity-failed = קריאת הפעילות של הכינוי נכשלה
sync-forwarding-only-simplelogin-contacts-can-be-blocked = אפשר לחסום רק אנשי קשר של SimpleLogin
sync-forwarding-simplelogin-did-not-say-whether-the = SimpleLogin לא אמר אם איש הקשר חסום
sync-forwarding-only-simplelogin-contacts-can-be-deleted = אפשר למחוק רק אנשי קשר של SimpleLogin
sync-forwarding-simplelogin-did-not-give-an-address = SimpleLogin לא נתן כתובת עבור איש הקשר
sync-forwarding-firefox-relay-aliases-have-no-display = לכינויים של Firefox Relay אין שם תצוגה
sync-forwarding-firefox-relay-aliases-cant-be-pinned = אי אפשר להצמיד כינויים של Firefox Relay
sync-forwarding-an-alias-needs-somewhere-to-forward = לכינוי נדרש מקום להעביר אליו.
sync-forwarding-firefox-relay-forwards-to-your-accounts = Firefox Relay מעביר אל כתובת החשבון שלכם
sync-forwarding-only-simplelogin-encrypts-forwarded-mail-per = רק SimpleLogin מצפין דואר מועבר לפי כינוי
sync-forwarding-simplelogin-did-not-give-an-address-2 = SimpleLogin לא נתן כתובת לכתיבה אל { $contact }

sync-gss-kerberos-sign-in-failed-get-a = הכניסה באמצעות Kerberos נכשלה: { $detail }. השיגו קודם כרטיס עבור התחום שלכם (kinit, או כניסה לתחום), ואז נסו שוב.
sync-gss-this-computer-has-no-kerberos-gss = במחשב הזה אין ספריית Kerberos (GSS-API){ $detail }. התקינו את חבילת ה-Kerberos של המערכת שלכם (krb5 או heimdal).
sync-gss-the-kerberos-library-lacks = בספריית ה-Kerberos חסר { $function }
sync-gss-the-kerberos-library-doesnt-name-host = ספריית ה-Kerberos אינה מכירה שירותים מבוססי מארח
sync-gss-the-kerberos-library-has-no-host = בספריית ה-Kerberos אין סוג שם שירות מבוסס מארח.
sync-gss-the-kerberos-sign-in-was-already = הכניסה באמצעות Kerberos כבר הושלמה.
sync-gss-the-servers-kerberos-answer-was-replayed = התשובה של השרת ב-Kerberos הושמעה מחדש או שהייתה שלא לפי הסדר; לא נכנסתם.
sync-gss-the-server-didnt-prove-it-is = השרת לא הוכיח שהוא השירות שהוא טוען להיות (אין אימות הדדי של Kerberos); לא נכנסתם.
sync-gss-the-kerberos-sign-in-has-no = לכניסה באמצעות Kerberos אין הגנת שלמות; לא נכנסתם.
sync-gss-the-kerberos-sign-in-isnt-complete = הכניסה באמצעות Kerberos אינה שלמה.
sync-gss-the-servers-kerberos-message-couldnt-be = לא ניתן היה לקרוא את הודעת ה-Kerberos של השרת: { $error }
sync-gss-picacho-couldnt-sign-its-kerberos-answer = Picacho לא הצליח לחתום על התשובה שלו ב-Kerberos: { $error }
sync-gss-the-servers-kerberos-message-couldnt-be-2 = לא ניתן היה לקרוא את הודעת ה-Kerberos של השרת (SSPI { $status }).
sync-gss-the-servers-kerberos-message-couldnt-be-3 = לא ניתן היה לקרוא את הודעת ה-Kerberos של השרת.
sync-gss-picacho-couldnt-sign-its-kerberos-answer-2 = Picacho לא הצליח לחתום על התשובה שלו ב-Kerberos (SSPI { $status }).
sync-gss-kerberos-sign-in-isnt-available-on = כניסה באמצעות Kerberos אינה זמינה בטלפונים ובטאבלטים.
sync-gss-windows-has-no-kerberos-credentials-for = ל-Windows אין פרטי כניסה של Kerberos עבורכם (SSPI { $status })
sync-gss-sspi-refused = SSPI סירב ({ $status })

sync-ical-this-invitation-has-no-identifier-to = להזמנה הזו אין מזהה להשיב אליו.
sync-ical-this-invitation-doesnt-say-who-to = ההזמנה הזו אינה אומרת למי להשיב.
sync-ical-the-time-proposed-ends-before-it = הזמן המוצע מסתיים לפני שהוא מתחיל.
sync-ical-accepted = אושר
sync-ical-tentatively-accepted = אושר באופן זמני
sync-ical-declined = נדחה
sync-ical-invitation = הזמנה
sync-ical-delegated = הואצל
sync-ical-completed = הושלם
sync-ical-in-progress = בתהליך
sync-ical-failed = נכשלה
sync-ical-join = הצטרפות
sync-ical-join-meeting = הצטרפות לפגישה
sync-ical-join-service = הצטרפות ל־{ $service }
sync-ical-where = היכן
sync-ical-categories = קטגוריות
sync-ical-privacy = פרטיות
sync-ical-confidential = חסוי
sync-ical-private = פרטי
sync-ical-min-before =
    { $how ->
        [email] הודעה { $minutes } דקות לפני
        [sound] צליל { $minutes } דקות לפני
       *[other] אחר { $minutes } דקות לפני
    }
sync-ical-min-after =
    { $how ->
        [email] הודעה { $minutes } דקות אחרי
        [sound] צליל { $minutes } דקות אחרי
       *[other] אחר { $minutes } דקות אחרי
    }

sync-ical-more-every-min = { $reminder }, { $repeat } פעמים נוספות כל { $minutes } דקות
sync-ical-reminders = תזכורות
sync-ical-all-day = { $date }, כל היום

sync-ical-every =
    { $unit ->
        [day] { $interval ->
            [1] כל יום
           *[other] כל { $interval } ימים
        }
        [week] { $interval ->
            [1] כל שבוע
           *[other] כל { $interval } שבועות
        }
        [month] { $interval ->
            [1] כל חודש
           *[other] כל { $interval } חודשים
        }
       *[year] { $interval ->
            [1] כל שנה
           *[other] כל { $interval } שנים
        }
    }
sync-ical-month-name =
    { $month ->
        [1] ינואר
        [2] פברואר
        [3] מרץ
        [4] אפריל
        [5] מאי
        [6] יוני
        [7] יולי
        [8] אוגוסט
        [9] ספטמבר
        [10] אוקטובר
        [11] נובמבר
       *[12] דצמבר
    }
sync-ical-in-months = בחודשים { $months }

sync-ical-on-the-nth-kind-of-day =
    ב{ $kind ->
        [weekday] יום החול
       *[weekend] יום סוף השבוע
    } { $pos ->
        [-1] האחרון
        [1] הראשון
        [2] השני
        [3] השלישי
        [4] הרביעי
       *[other] מספר { $pos }
    }
sync-ical-weekday-name =
    { $day ->
        [0] שני
        [1] שלישי
        [2] רביעי
        [3] חמישי
        [4] שישי
        [5] שבת
       *[6] ראשון
    }

sync-ical-nth-weekday =
    { $pos ->
        [0] { $day }
        [-1] { $day } האחרון
        [1] { $day } הראשון
        [2] { $day } השני
        [3] { $day } השלישי
        [4] { $day } הרביעי
       *[other] { $day } מספר { $pos }
    }
sync-ical-month-day =
    { $kind ->
        [last] היום האחרון
        [before-end] { $before_end ->
            [one] יום אחד לפני הסוף
           *[other] { $before_end } ימים לפני הסוף
        }
       *[day] יום { $day }
    }
sync-ical-on-days = בימים { $days }
sync-ical-times =
    { $count ->
        [one] פעם אחת
        [two] פעמיים
       *[other] { $count } פעמים
    }
sync-ical-until = עד { $date }

sync-ical-repeat-detail = { $repeat } { $detail }

sync-ical-repeat-end = { $repeat }, { $end }

sync-imap-imap-tls-handshake-failed = לחיצת היד של IMAP TLS נכשלה: { $error }
sync-imap-doesnt-offer-kerberos-sign-in-auth = { $host } אינו מציע כניסה באמצעות Kerberos (AUTH=GSSAPI). כבו את Kerberos עבור החשבון הזה כדי להשתמש בסיסמה.
sync-imap-offers-no-sign-in-method-picacho = { $host } אינו מציע שיטת כניסה ש-Picacho תומך בה.
sync-imap-imap-authentication-failed = האימות של IMAP נכשל
sync-imap-session-cant-send-command = לא ניתן לשלוח את הפקודה הזו לשרת.
sync-imap-session-idle-refused = השרת סירב להמתין לדואר חדש (IDLE).
sync-imap-session-cant-send-sign-in = לא ניתן לשלוח את שם הכניסה או הסיסמה לשרת הזה.
sync-imap-session-sign-in-too-many-steps = הכניסה דרשה יותר מדי שלבים.
sync-imap-the-server-refused-the-token = השרת סירב לאסימון ({ $reason })
sync-imap-imap-server-rejected-connection = שרת IMAP דחה את החיבור
sync-imap-the-imap-server-refused-capability = שרת IMAP סירב ל-CAPABILITY
sync-imap-the-imap-servers-reply-is-too = התשובה של שרת IMAP ארוכה מדי
sync-imap-the-imap-server-closed-the-connection = שרת IMAP סגר את החיבור
sync-imap-is-no-longer-on-the-server = “{ $name }” כבר אינה בשרת.
sync-imap-is-one-of-the-mailboxs-standard = “{ $name }” היא אחת מהתיקיות הסטנדרטיות של תיבת הדואר ואי אפשר למחוק אותה.
sync-imap-has-folders-inside-it-delete-those = ב-“{ $name }” יש תיקיות. מחקו אותן קודם.
sync-imap-enter-a-name-for-the-folder = הזינו שם לתיקייה.
sync-imap-folder-names-cant-contain-line-breaks = שמות תיקיות אינם יכולים להכיל שבירות שורה או תווי בקרה.
sync-imap-folder-names-cant-contain-or = שמות תיקיות אינם יכולים להכיל * או %.
sync-imap-folder-names-cant-contain = שמות תיקיות אינם יכולים להכיל “{ $delimiter }”.
sync-imap-that-folder-name-is-too-long = שם התיקייה הזה ארוך מדי.
sync-imap-is-the-name-of-a-standard = “{ $label }” הוא שם של תיקייה סטנדרטית. בחרו שם אחר.
sync-imap-theres-already-a-folder-named-there = כבר יש שם תיקייה בשם “{ $label }”.
sync-imap-is-no-longer-on-the-server-2 = “{ $folder }” כבר אינה בשרת.
sync-imap-folders-cant-be-made-inside = אי אפשר ליצור תיקיות בתוך “{ $folder }”.
sync-imap-the-server-doesnt-allow-folders-inside = השרת אינו מאפשר תיקיות בתוך “{ $folder }”.
sync-imap-is-one-of-the-mailboxs-standard-2 = “{ $folder }” היא אחת מהתיקיות הסטנדרטיות של תיבת הדואר ואי אפשר לשנות את שמה.
sync-imap-all-mail-is-not-a-folder = "כל הדואר" אינה תיקייה בשרת.
sync-imap-the-server-has-no-folder = בשרת אין תיקיית { $label }.
sync-imap-invalid-imap-starttls-response = תשובת IMAP STARTTLS לא תקינה
sync-imap-imap-starttls-was-rejected-credentials-were = IMAP STARTTLS נדחה; הסיסמה שלכם לא נשלחה
sync-imap-unexpected-data-following-starttls = נתונים בלתי צפויים אחרי STARTTLS
sync-imap-rights-are-written-as-letters-rfc = הרשאות נכתבות כאותיות (RFC 4314 §2.1), כמו “lrs”.
sync-imap-enter-a-name-for-the-label = הזינו שם לתווית.
sync-imap-labels-on-this-server-cant-contain = תוויות בשרת הזה אינן יכולות להכיל רווחים, ניקוד או ( ) {"{"} {"}"} % * " \ ]. נסו “{ $suggestion }”.
sync-imap-is-used-by-mail-apps-themselves = “{ $label }” משמש את אפליקציות הדואר עצמן. בחרו שם אחר.
sync-imap-is-one-of-gmails-own-labels = “{ $label }” היא אחת מהתוויות של Gmail עצמו.
sync-imap-invalid-mailbox-name-from-the-server = שם תיבת דואר לא תקין מהשרת
sync-imap-the-server-did-not-supply-a = השרת לא שלח UIDVALIDITY תקין; הדואר כאן נשמר.
sync-imap-invalid-imap-fetch = IMAP FETCH לא תקין
sync-imap-invalid-imap-response = תשובת IMAP לא תקינה
sync-imap-the-message-is-too-large-for = ההודעה גדולה מדי עבור השרת הזה.
sync-imap-a-folder-with-that-name-already = כבר קיימת תיקייה בשם הזה.
sync-imap-that-folder-doesnt-exist-on-the = התיקייה הזו כבר אינה קיימת בשרת.
sync-imap-the-folder-doesnt-exist-on-the = התיקייה אינה קיימת בשרת; צרו אותה קודם.
sync-imap-this-account-isnt-allowed-to-do = החשבון הזה אינו מורשה לעשות זאת כאן.
sync-imap-someone-or-something-else-is-using = מישהו או משהו אחר משתמש כעת בתיקייה הזו; נסו שוב בקרוב.
sync-imap-the-server-cant-do-that-its = השרת אינו יכול לעשות זאת (הכללים שלו אינם מתירים).
sync-imap-that-goes-past-one-of-the = זה חורג מאחת ממגבלות השרת.
sync-imap-some-of-those-messages-were-deleted = חלק מההודעות האלה נמחקו בינתיים.
sync-imap-the-server-says-that-folder-is = השרת אומר שהתיקייה הזו פגומה; פנו למנהל שלו.
sync-imap-the-server-failed-try-again-later = השרת נכשל; נסו שוב מאוחר יותר.
sync-imap-the-server-wants-an-encrypted-connection = השרת רוצה חיבור מוצפן לשם כך.
sync-imap-the-server-asks-you-to-contact = השרת מבקש שתפנו למנהל שלו.
sync-imap-delete-the-folders-inside-it-first = מחקו קודם את התיקיות שבתוכה.
sync-imap-that-folder-can-only-be-read = התיקייה הזו ניתנת לקריאה בלבד, לא לשינוי.
sync-imap-this-folder-cant-keep-message-numbers = התיקייה הזו אינה יכולה לשמור מספרי הודעות; ייתכן שתיקרא שוב במלואה.
sync-imap-the-server-cant-search-for-text = השרת אינו יכול לחפש טקסט באלפבית הזה.

sync-imap-ext-the-server-only-accepts-utf-8 = השרת מקבל רק מפגשי UTF-8 וסירב להפעיל אחד.
sync-imap-ext-the-server-only-accepts-utf-8-2 = השרת מקבל רק מפגשי UTF-8 ולא הפעיל אחד.
sync-imap-ext-invalid-imap-sequence-set = קבוצת רצף IMAP לא תקינה
sync-imap-ext-invalid-imap-uid-0 = IMAP UID 0 לא תקין
sync-imap-ext-the-servers-search-result-is-too = תוצאת החיפוש של השרת גדולה מדי
sync-imap-ext-invalid-imap-search = חיפוש IMAP לא תקין
sync-imap-ext-invalid-imap-uid-in-search-response = IMAP UID לא תקין בתשובת החיפוש
sync-imap-ext-invalid-imap-sort-response = תשובת IMAP SORT לא תקינה
sync-imap-ext-invalid-imap-thread-response = תשובת IMAP THREAD לא תקינה
sync-imap-ext-invalid-metadata-entry = רשומת METADATA לא תקינה
sync-imap-ext-the-server-didnt-describe-this-messages = השרת לא תיאר את חלקי ההודעה הזו.
sync-imap-ext-invalid-imap-section = מקטע IMAP לא תקין
sync-imap-ext-this-part-is-larger-than-picacho = החלק הזה גדול ממה ש-Picacho מוריד ({ $megabytes } MB).
sync-imap-ext-the-message-no-longer-exists-on = ההודעה כבר אינה קיימת בשרת
sync-imap-ext-the-server-named-an-invalid-transfer = השרת נקב בקידוד העברה לא תקין.
sync-imap-ext-this-connection-cant-send-text-with = החיבור הזה אינו יכול לשלוח טקסט עם ניקוד לחיפוש של השרת.
sync-imap-extra-this-connection-cant-send-this-note = החיבור הזה אינו יכול לשלוח לשרת הערה של כמה שורות, או עם ניקוד.

sync-jmap-the-jmap-server-sent-picacho-on = שרת ה-JMAP שלח את Picacho הלאה אל { $target } בלי https://, ולכן לא עקבו אחריו.
sync-jmap-the-jmap-server-sent-picacho-on-2 = שרת ה-JMAP שלח את Picacho הלאה אל { $target }; הזינו אותו בתור השרת במקום.
sync-jmap-jmap-failed =
    { $what ->
        [sign-in] הכניסה ל-JMAP נכשלה
        [download] ההורדה מ-JMAP נכשלה
        [upload] ההעלאה ל-JMAP נכשלה
        [event-stream] זרם האירועים של JMAP נכשל
       *[request] בקשת JMAP נכשלה
    }
sync-jmap-the-jmap-server-answered = שרת ה-JMAP השיב { $status }: { $detail }
sync-jmap-enter-your-password-or-api-token = הזינו את הסיסמה או אסימון ה-API שלכם.
sync-jmap-your-sign-in-expired-reconnect-the = הכניסה שלכם פגה. חברו מחדש את החשבון.
sync-jmap-the-jmap-server-redirected-without-saying = שרת ה-JMAP הפנה בלי לומר לאן.
sync-jmap-the-jmap-server-didnt-accept-the = שרת ה-JMAP לא קיבל את הכניסה. בדקו את הסיסמה, או השתמשו באסימון API אם השרת מבקש כזה.
sync-jmap-doesnt-offer-jmap-no-well-known = { $host } אינו מציע JMAP (אין /.well-known/jmap).
sync-jmap-couldnt-read-the-jmap-servers-session = לא ניתן היה לקרוא את המפגש של שרת ה-JMAP.
sync-jmap-the-jmap-servers-session-isnt-json = המפגש של שרת ה-JMAP אינו JSON ש-Picacho יכול לקרוא.
sync-jmap-the-jmap-server-redirected-too-many = שרת ה-JMAP הפנה יותר מדי פעמים.
sync-jmap-this-jmap-server-doesnt-offer-mail = שרת ה-JMAP הזה אינו מציע דואר.
sync-jmap-this-jmap-account-has-no-mail = לחשבון ה-JMAP הזה אין דואר.
sync-jmap-this-shared-mail-account-is-no = חשבון הדואר המשותף הזה כבר אינו משותף איתכם.
sync-jmap-the-jmap-session-has-no = במפגש ה-JMAP אין { $key }.
sync-jmap-the-jmap-sessions-isnt-an-address = ה-{ $key } של מפגש ה-JMAP אינו כתובת.
sync-jmap-the-jmap-servers-doesnt-use-https = ה-{ $key } של שרת ה-JMAP אינו משתמש ב-https://.
sync-jmap-this-jmap-server-takes-only-method = { $max_calls ->
        [one] שרת ה-JMAP הזה מקבל רק קריאת שיטה אחת בכל פעם.
       *[other] שרת ה-JMAP הזה מקבל רק { $max_calls } קריאות שיטה בכל פעם.
    }
sync-jmap-this-request-is-larger-than-the = הבקשה הזו גדולה ממה ששרת ה-JMAP מקבל ({ $max_request } בייטים לכל היותר).
sync-jmap-the-jmap-server-no-longer-accepts = שרת ה-JMAP כבר אינו מקבל את הכניסה.
sync-jmap-couldnt-read-the-jmap-servers-reply = לא ניתן היה לקרוא את התשובה של שרת ה-JMAP.
sync-jmap-the-jmap-servers-reply-isnt-json = התשובה של שרת ה-JMAP אינה JSON.
sync-jmap-the-jmap-servers-reply-has-no = בתשובה של שרת ה-JMAP אין תשובות שיטה.
sync-jmap-the-jmap-server-didnt-answer = שרת ה-JMAP לא השיב על { $name }.
sync-jmap-the-jmap-servers-mailboxes-arent-in = תיבות הדואר של שרת ה-JMAP אינן בצורה ש-Picacho יכול לקרוא.
sync-jmap-this-server-takes-folder-names-of = השרת הזה מקבל שמות תיקיות של עד { $max_size_mailbox_name } בייטים.
sync-jmap-this-server-makes-new-folders-only = השרת הזה יוצר תיקיות חדשות רק בתוך אחרות.
sync-jmap-you-may-not-make-folders-inside = אסור לכם ליצור תיקיות בתוך “{ $name }”.
sync-jmap-this-server-takes-folders-only-deep = השרת הזה מקבל תיקיות בעומק של { $most } בלבד.
sync-jmap-the-server-didnt-make-the-folder = השרת לא יצר את התיקייה: { $error }
sync-jmap-the-server-didnt-say-which-folder = השרת לא אמר איזו תיקייה יצר.
sync-jmap-you-may-not-the-folder =
    { $what ->
        [rename] אסור לכם לשנות את שם התיקייה “{ $name }”.
        [move] אסור לכם להעביר את התיקייה “{ $name }”.
       *[subscribe] אסור לכם להירשם לתיקייה “{ $name }”.
    }
sync-jmap-the-server-didnt-the-folder =
    { $what ->
        [rename] השרת לא שינה את שם התיקייה: { $error }
        [move] השרת לא העביר את התיקייה: { $error }
       *[subscribe] השרת לא רשם לתיקייה: { $error }
    }
sync-jmap-you-may-not-delete-the-folder = אסור לכם למחוק את התיקייה “{ $name }”.
sync-jmap-the-folder-still-has-mail-in = בתיקייה עדיין יש דואר. העבירו או מחקו קודם את הדואר שלה.
sync-jmap-the-folder-has-folders-inside-it = בתיקייה יש תיקיות. מחקו אותן קודם.
sync-jmap-the-server-didnt-delete-the-folder = השרת לא מחק את התיקייה: { $error }
sync-jmap-the-jmap-server-didnt-answer-the = שרת ה-JMAP לא השיב על השאילתה.
sync-jmap-the-jmap-servers-messages-arent-in = ההודעות של שרת ה-JMAP אינן בצורה ש-Picacho יכול לקרוא.
sync-jmap-you-may-not-put-messages-in = אסור לכם להניח הודעות בתיקייה “{ $name }”.
sync-jmap-the-server-didnt-change =
    השרת לא שינה { $count ->
        [one] הודעה אחת
       *[other] { $count } הודעות
    }: { $reasons }
sync-jmap-the-server-didnt-delete =
    השרת לא מחק { $count ->
        [one] הודעה אחת
       *[other] { $count } הודעות
    }: { $reasons }
sync-jmap-message-no-longer-exists-on-the = ההודעה כבר אינה קיימת בשרת
sync-jmap-message-exceeds-the-download-limit = ההודעה חורגת ממגבלת ההורדה.
sync-jmap-jmap-download-failed = ההורדה מ-JMAP נכשלה
sync-jmap-the-jmap-download-address-isnt-an = כתובת ההורדה של JMAP אינה כתובת.
sync-jmap-the-jmap-server-redirected-the-download = שרת ה-JMAP הפנה את ההורדה בלי לומר לאן.
sync-jmap-the-jmap-server-redirected-the-download-2 = שרת ה-JMAP הפנה את ההורדה לכתובת שאינה https://.
sync-jmap-the-jmap-server-redirected-the-download-3 = שרת ה-JMAP הפנה את ההורדה יותר מדי פעמים.
sync-jmap-the-message-is-larger-than-the = ההודעה גדולה ממה שהשרת מקבל.
sync-jmap-couldnt-read-the-jmap-servers-answer = לא ניתן היה לקרוא את התשובה של שרת ה-JMAP להעלאה.
sync-jmap-the-jmap-uploads-reply-isnt-json = התשובה של ההעלאה ל-JMAP אינה JSON.
sync-jmap-the-jmap-server-didnt-say-where = שרת ה-JMAP לא אמר לאן ההעלאה הלכה.
sync-jmap-this-server-keeps-a-message-in =
    { $most ->
        [one] השרת הזה שומר הודעה לכל היותר בתיקייה אחת.
       *[other] השרת הזה שומר הודעה לכל היותר ב-{ $most } תיקיות.
    }
sync-jmap-the-attachments-are-larger-than-this = הקבצים המצורפים גדולים ממה שהשרת הזה שולח ({ $megabytes } MB לכל היותר).
sync-jmap-this-jmap-server-doesnt-send-mail = שרת ה-JMAP הזה אינו שולח דואר.
sync-jmap-the-jmap-servers-identities-arent-in = הזהויות של שרת ה-JMAP אינן בצורה ש-Picacho יכול לקרוא.
sync-jmap-this-jmap-server-cant-promise-this = שרת ה-JMAP הזה אינו יכול להבטיח שההודעה נשארת מוצפנת לכל אורך הדרך (הוא אינו מציע REQUIRETLS), ולכן היא לא נשלחה. כבו את "דרישת הצפנה במעבר" (הגדרות ← שליחה) כדי לשלוח אותה בכל זאת.
sync-jmap-this-jmap-server-cant-hold-a = שרת ה-JMAP הזה אינו יכול להחזיק הודעה זמן רב כל כך לפני השליחה.
sync-jmap-the-time-to-send-is-out = זמן השליחה מחוץ לטווח.
sync-jmap-the-account-has-neither-a-drafts = לחשבון אין תיקיית טיוטות או תיקיית נשלח שממנה אפשר לשלוח.
sync-jmap-the-jmap-server-didnt-answer-the-2 = שרת ה-JMAP לא השיב על השליחה.
sync-jmap-the-server-didnt-send-the-message = השרת לא שלח את ההודעה.
sync-jmap-the-server-didnt-send-the-message-2 = השרת לא שלח את ההודעה: { $error }
sync-jmap-the-server-didnt-say-whether-it = השרת לא אמר אם שלח את ההודעה.
sync-jmap-the-server-kept-its-record-of = השרת שמר את רישום השליחה שלו: { $error }
sync-jmap-the-server-couldnt-take-the-message = השרת לא הצליח למשוך את ההודעה בחזרה: { $error }
sync-jmap-the-server-didnt-change-the-sending = השרת לא שינה את כתובת השליחה: { $error }
sync-jmap-the-server-doesnt-let-this-account = השרת אינו מאפשר לחשבון הזה לשלוח בתור { $email }.
sync-jmap-the-server-didnt-add-the-sending = השרת לא הוסיף את כתובת השליחה: { $error }
sync-jmap-the-server-didnt-say-which-sending = השרת לא אמר איזו כתובת שליחה הוסיף.
sync-jmap-the-server-didnt-remove-the-sending = השרת לא הסיר את כתובת השליחה: { $error }
sync-jmap-the-jmap-servers-reading-of-the = הקריאה של שרת ה-JMAP את ההודעה אינה בצורה ש-Picacho יכול לקרוא.
sync-jmap-the-server-didnt-take-the-data = השרת לא קיבל את הנתונים: { $error }
sync-jmap-the-server-didnt-say-where-it = השרת לא אמר היכן שמר את הנתונים.
sync-jmap-the-servers-data-isnt-base64 = הנתונים של השרת אינם base64.
sync-jmap-the-servers-data-doesnt-match-its = הנתונים של השרת אינם תואמים לתקציר שלהם; הם שונו בדרך.
sync-jmap-this-jmap-server-cant-send-read = שרת ה-JMAP הזה אינו יכול לשלוח אישורי קריאה.
sync-jmap-the-server-didnt-send-the-read = השרת לא שלח את אישור הקריאה: { $error }
sync-jmap-the-jmap-servers-away-reply-isnt = תשובת ההיעדרות של שרת ה-JMAP אינה בצורה ש-Picacho יכול לקרוא.
sync-jmap-this-jmap-server-doesnt-offer-an = שרת ה-JMAP הזה אינו מציע תשובה אוטומטית בזמן היעדרות.
sync-jmap-the-server-didnt-save-the-away = השרת לא שמר את תשובת ההיעדרות: { $error }
sync-jmap-this-jmap-server-doesnt-push-changes = שרת ה-JMAP הזה אינו דוחף שינויים.
sync-jmap-the-jmap-event-stream-answered = זרם האירועים של JMAP השיב { $status }.
sync-jmap-the-jmap-event-stream-sent-more = זרם האירועים של JMAP שלח יותר ממה שאירוע יכול להיות.
sync-jmap-this-jmap-server-doesnt-offer-server = שרת ה-JMAP הזה אינו מציע מסנני שרת (JMAP for Sieve Scripts).
sync-jmap-the-jmap-servers-filter-scripts-arent = סקריפטי המסננים של שרת ה-JMAP אינם בצורה ש-Picacho יכול לקרוא.
sync-jmap-these-filters-are-larger-than-the = המסננים האלה גדולים ממה שהשרת שומר ({ $most } בייטים לכל היותר). הסירו כמה כללים.
sync-jmap-this-server-takes-filter-names-of = השרת הזה מקבל שמות מסננים של עד { $most } בייטים.
sync-jmap-the-filter-server-rejected-the-filters = שרת המסננים דחה את המסננים: { $error }
sync-jmap-the-server-keeps-at-most-filter = השרת שומר לכל היותר { $most } סקריפטי מסננים, ויש לו כבר כל כך הרבה. הסירו אחד קודם.
sync-jmap-the-server-didnt-save-the-filters = השרת לא שמר את המסננים: { $error }
sync-jmap-the-server-didnt-take-the-message = השרת לא קיבל את ההודעה: { $error }
sync-jmap-the-server-didnt-say-where-the = השרת לא אמר לאן ההודעה הלכה.
sync-jmap-the-jmap-server-didnt-answer-2 = שרת ה-JMAP לא השיב על { $method }.
sync-jmap-another-server = שרת אחר
sync-jmap-couldnt-reach-the-jmap-server = לא ניתן להגיע לשרת ה-JMAP: { $error }
sync-jmap-the-server-didnt-copy-message = השרת לא העתיק את הודעה { $id }: { $error }
sync-jmap-the-jmap-event-stream-went-silent = זרם האירועים של JMAP השתתק.
sync-jmap-the-jmap-server-is-limiting-requests = שרת ה-JMAP מגביל בקשות ({ $status }); הסנכרון ברקע ממתין זמן מה.
sync-jmap-the-jmap-server-refused-the-request = שרת ה-JMAP סירב לבקשה
sync-jmap-the-jmap-server-refused-method = שרת ה-JMAP סירב ל-{ $method }
sync-jmap-this-account-is-shared-with-you = החשבון הזה משותף איתכם לקריאה בלבד, ולכן אי אפשר לשנות אותו ({ $method }).
sync-jmap-the-jmap-server-cant-say-what = שרת ה-JMAP אינו יכול לומר מה השתנה ({ $method }), ולכן הכול נקרא מחדש.

sync-jscal-this-jmap-server-has-no-calendars = בשרת ה-JMAP הזה אין יומנים.
sync-jscal-this-jmap-server-doesnt-keep-those = שרת ה-JMAP הזה אינו שומר אותם.
sync-jscal-only-calendars-and-address-books-are = רק יומנים, רשימות משימות ופנקסי כתובות משותפים בדרך הזו.
sync-jscal-the-server-didnt-share-it = השרת לא שיתף אותו: { $error }
sync-jscal-this-jmap-server-has-no-directory = לשרת ה-JMAP הזה אין ספריית אנשים.
sync-jscal-this-jmap-server-doesnt-share = שרת ה-JMAP הזה לא משתף יומנים, רשימות משימות או פנקסי כתובות: אין לו ספריית אנשים.
sync-jscal-not-an-id-the-server-gave = זה אינו מזהה שהשרת הזה נתן.
sync-jscal-address-books-have-no-free-busy = פנקסי כתובות משותפים לקריאה, או לקריאה וכתיבה; פנוי/עסוק שייך ליומן.
sync-jscal-the-server-no-longer-has-it = השרת כבר אינו מחזיק בו. קראו שוב את היומנים או פנקסי הכתובות שלכם.
sync-jscal-its-yours-already = הוא כבר שלכם: שתפו אותו עם מישהו אחר.
sync-jscal-the-server-didnt-change-the-event = השרת לא שינה את האירוע: { $error }
sync-jscal-the-server-didnt-add-the-event = השרת לא הוסיף את האירוע: { $error }
sync-jscal-the-server-didnt-say-which-event = השרת לא אמר איזה אירוע הוסיף.
sync-jscal-the-server-didnt-remove-the-event = השרת לא הסיר את האירוע.
sync-jscal-the-server-didnt-make-the-calendar = השרת לא יצר את היומן: { $error }
sync-jscal-no-calendar-id = אין מזהה יומן.
sync-jscal-this-jmap-server-has-no-contacts = בשרת ה-JMAP הזה אין אנשי קשר.
sync-jscal-the-server-didnt-change-the-contact = השרת לא שינה את איש הקשר: { $error }
sync-jscal-no-address-book-on-the-server = אף פנקס כתובות בשרת אינו יכול לקבל אנשי קשר חדשים.
sync-jscal-the-server-didnt-add-the-contact = השרת לא הוסיף את איש הקשר: { $error }
sync-jscal-no-contact-id = אין מזהה איש קשר.
sync-jscal-this-contact-isnt-on-the-jmap = איש הקשר הזה אינו בשרת ה-JMAP.
sync-jscal-the-server-didnt-remove-the-contact = השרת לא הסיר את איש הקשר.
sync-jscal-the-server-didnt-make-the-address = השרת לא יצר את פנקס הכתובות: { $error }
sync-jscal-no-address-book-id = אין מזהה פנקס כתובות.
sync-jscal-your-calendar-server-cant-say-when = שרת היומן שלכם אינו יכול לומר מתי אחרים פנויים.
sync-jscal-the-server-didnt-rename-the-calendar = השרת לא שינה את שם היומן: { $error }
sync-jscal-the-server-didnt-delete-the-calendar = השרת לא מחק את היומן: { $error }
sync-jscal-the-server-didnt-rename-the-address = השרת לא שינה את שם פנקס הכתובות: { $error }
sync-jscal-the-server-didnt-delete-the-address = השרת לא מחק את פנקס הכתובות: { $error }
sync-jscal-this-jmap-server-doesnt-offer-calendars = שרת ה-JMAP הזה אינו מציע יומנים.
sync-jscal-this-jmap-server-doesnt-offer-contacts = שרת ה-JMAP הזה אינו מציע אנשי קשר.
sync-jscal-someone = מישהו
sync-jscal-a-calendar = יומן
sync-jscal-stopped-sharing-with-you = { $who } הפסיק/ה לשתף איתכם את { $name }.
sync-jscal-shared-with-you = { $who } שיתף/ה איתכם את { $name }.
sync-jscal-changed-what-you-may-do-with = { $who } שינה/תה מה מותר לכם לעשות עם { $name }.
sync-jscal-an-event = אירוע
sync-jscal-added = { $who } הוסיף/ה את { $title }.
sync-jscal-removed = { $who } הסיר/ה את { $title }.
sync-jscal-changed = { $who } שינה/תה את { $title }.

sync-jscal-refused = סירב
sync-jscal-this-jmap-server-has-no-tasks = בשרת ה-JMAP הזה אין משימות.
sync-jscal-the-server-didnt-make-the-task-list = השרת לא יצר את רשימת המשימות: { $error }
sync-jscal-the-server-didnt-rename-the-task-list = השרת לא שינה את שם רשימת המשימות: { $error }
sync-jscal-the-server-didnt-delete-the-task-list = השרת לא מחק את רשימת המשימות: { $error }
sync-jscal-no-task-list-id = אין מזהה רשימת משימות.
sync-jscal-the-server-didnt-change-the-task = השרת לא שינה את המשימה: { $error }
sync-jscal-the-server-didnt-add-the-task = השרת לא הוסיף את המשימה: { $error }
sync-jscal-the-server-didnt-say-which-task = השרת לא אמר איזו משימה הוסיף.
sync-jscal-the-server-didnt-remove-the-task = השרת לא הסיר את המשימה.
sync-jscal-you-may-not-make-task-lists = החשבון הזה אינו מאפשר לכם ליצור רשימות משימות.

sync-jscal-a-task = משימה

sync-keys-the-key-found-is-too-large = המפתח שנמצא גדול מדי.
sync-keys-keys-openpgp-org-couldnt-be-reached = לא ניתן להגיע ל-keys.openpgp.org.
sync-keys-keys-openpgp-org-answered = keys.openpgp.org השיב { $status }.
sync-keys-enter-a-keyserver-address = הזינו כתובת של שרת מפתחות.
sync-keys-that-isnt-a-valid-keyserver-address = זו אינה כתובת תקינה של שרת מפתחות.
sync-keys-keyservers-must-use-https-or-hkps = שרתי מפתחות חייבים להשתמש ב-HTTPS (או hkps://).
sync-keys-keyserver-address-has-no-host = לכתובת שרת המפתחות אין מארח.
sync-keys-couldnt-be-reached = לא ניתן להגיע אל { $host }.
sync-keys-answered = { $host } השיב { $status }.
sync-keys-no-email-addresses-on-your-keys = לא ניתן היה לייצא עבור WKD אף כתובת דואר אלקטרוני שבמפתחות שלכם.
sync-keys-keys-openpgp-org-answered-2 = keys.openpgp.org השיב { $status }: { $why }
sync-keys-keys-openpgp-org-didnt-answer-as = keys.openpgp.org לא השיב כמצופה.
sync-keys-keys-openpgp-org-couldnt-send-the = keys.openpgp.org לא הצליח לשלוח את הודעת האישור ({ $status }).
sync-keys-a-whole-fingerprint-is-needed-to = נדרשת טביעת אצבע שלמה כדי לחפש מפתח.
sync-keys-the-addresss-own-domain-wkd = הדומיין של הכתובת עצמה (WKD)
sync-keys-the-addresss-domains-dnssec-signed-dns = ה-DNS החתום ב-DNSSEC של הדומיין של הכתובת (OPENPGPKEY)
sync-keys-the-addresss-domains-dns-openpgpkey-unverified = ה-DNS של הדומיין של הכתובת (OPENPGPKEY, לא מאומת)
sync-keys-it-refused-the-key = הוא סירב למפתח

sync-mime-end-to-end-encryption = הצפנה מקצה לקצה
sync-mime-encrypted-but-not-decrypted-here = מוצפן, אך לא מפוענח כאן
sync-mime-standard-encryption-tls = הצפנה סטנדרטית (TLS)
sync-mime-not-encrypted-in-transit = לא מוצפן במעבר
sync-mime-not-recorded = לא נרשם

sync-mime-attachment-deleted-note = הקובץ המצורף "{ $name }" ({ $size }, { $kind }) נמחק מההודעה הזו ב-{ $date }.
sync-mime-attachment-detached-note = הקובץ המצורף "{ $name }" ({ $size }, { $kind }) נותק מההודעה הזו ב-{ $date } ונשמר בתור: { $path }
sync-mime-choose-attachments-to-remove = בחרו את הקבצים המצורפים להסרה.
sync-mime-the-attachment-is-no-longer-in = הקובץ המצורף כבר אינו בהודעה הזו. פתחו שוב את ההודעה.
sync-mime-only-attachments-can-be-removed = אפשר להסיר מהודעה רק קבצים מצורפים, לא את הטקסט שלה.
sync-mime-the-message-couldnt-be-rewritten = לא ניתן היה לכתוב מחדש את ההודעה בלי הקבצים המצורפים שלה; היא נותרה כפי שהייתה.

sync-mime-still-holds-files = { $name } מכיל גם את { $files }. הסירו גם אותם או השאירו אותו.

sync-mime-formatted-version-differs = { $name } אינו זהה בגרסת הטקסט ובגרסה המעוצבת, ולכן אי אפשר להסיר אותו.

sync-mime-line-endings-cant-be-kept = ההסרה הייתה משנה קובץ אחר בהודעה הזו, ולכן דבר לא הוסר.

sync-mime-saved-file-is-incomplete = בקובץ שיישמר יחסר משהו, ולכן הקובץ הזה נשאר בהודעה. עדיין אפשר לשמור או למחוק אותו.

sync-models-couldnt-reach-the-model-download = לא ניתן להגיע להורדת המודל
sync-models-the-model-download-answered = הורדת המודל השיבה { $status }
sync-models-the-model-download-is-larger-than = הורדת המודל גדולה מהצפוי
sync-models-the-model-download-was-interrupted = הורדת המודל הופסקה

sync-msg-this-msg-file-couldnt-be-read = לא ניתן היה לקרוא את קובץ ה-.msg הזה.
sync-msg-this-msg-file-is-too-large = קובץ ה-.msg הזה גדול מדי לפתיחה.
sync-msg-embedded-msg-files-are-nested-too = קובצי .msg מוטמעים מקוננים עמוק מדי.
sync-msg-unexpected-end-of-msg-file = סוף בלתי צפוי של קובץ .msg
sync-msg-not-a-valid-outlook-msg-file = זה אינו קובץ .msg תקין של Outlook (חסרה כותרת OLE2).
sync-msg-unsupported-msg-sector-size = גודל סקטור .msg לא נתמך.
sync-msg-unsupported-msg-mini-sector-size = גודל מיני-סקטור .msg לא נתמך.
sync-msg-empty-msg-directory = ספריית .msg ריקה.
sync-msg-missing-msg-stream = זרם .msg חסר
sync-msg-this-msg-file-is-larger-than = קובץ ה-.msg הזה גדול ממה שהוא אומר.
sync-msg-sector-overflow = גלישת סקטור
sync-msg-truncated-msg-sector = סקטור .msg קטוע
sync-msg-mini-sector-overflow = גלישת מיני-סקטור
sync-msg-an-embedded-message-in-this-msg = הודעה מוטמעת בקובץ ה-.msg הזה חוזרת לעצמה.
sync-msg-truncated-compressed-rtf = RTF דחוס קטוע
sync-msg-compressed-rtf-too-large = RTF דחוס גדול מדי
sync-msg-unsupported-compressed-rtf-magic = קוד קסם של RTF דחוס אינו נתמך

sync-mta-sts-the-policy-gives-twice = המדיניות נותנת את { $key } פעמיים
sync-mta-sts-unknown-policy-mode = מצב מדיניות לא מוכר { $mode }
sync-mta-sts-max-age-isnt-a-number = max_age אינו מספר
sync-mta-sts-not-an-stsv1-policy = זו אינה מדיניות STSv1
sync-mta-sts-the-policy-has-no-mode = למדיניות אין מצב
sync-mta-sts-the-policy-names-no-mail-servers = המדיניות אינה מציינת שרתי דואר
sync-mta-sts-the-policy-has-no-max-age = למדיניות אין max_age
sync-mta-sts-the-policys-max-age-is-too = ה-max_age של המדיניות גדול מדי
sync-mta-sts-isnt-a-domain-name-that-can = { $domain } אינו שם דומיין שיכול לפרסם מדיניות
sync-mta-sts-couldnt-fetch = לא ניתן היה למשוך את { $url }
sync-mta-sts-answered = { $url } השיב { $status }
sync-mta-sts-isnt-plain-text = { $url } אינו טקסט פשוט
sync-mta-sts-couldnt-read = לא ניתן היה לקרוא את { $url }
sync-mta-sts-is-too-large = { $url } גדול מדי
sync-mta-sts-isnt-a-domain-name = { $domain } אינו שם דומיין

sync-oauth-the-servers-sign-in-keys-jwks = מפתחות הכניסה של השרת (jwks_uri) אינם מוגשים ב-https.
sync-oauth-the-servers-sign-in-doesnt-support = הכניסה של השרת אינה תומכת ב-PKCE עם S256, ש-Picacho דורש.
sync-oauth-the-servers-sign-in-settings-have = בהגדרות הכניסה של השרת אין נקודת קצה של הרשאה ב-https.
sync-oauth-the-servers-sign-in-settings-have-2 = בהגדרות הכניסה של השרת אין נקודת קצה של אסימונים ב-https.
sync-oauth-doesnt-offer-browser-sign-in-for = { $host } אינו מציע כניסה דרך הדפדפן לאפליקציות דואר{ $detail }. השתמשו בסיסמה או באסימון API במקום זאת.
sync-oauth-the-sign-in-services-address-isnt = כתובת שירות הכניסה אינה תקינה.
sync-oauth-the-sign-in-services-address-must = כתובת שירות הכניסה חייבת להתחיל ב-https://.
sync-oauth-its-sign-in-settings-are-for = הגדרות הכניסה שלו מיועדות ל-{ $named }, לא ל-{ $issuer }
sync-oauth-isnt-a-sign-in-service-picacho = { $issuer } אינו שירות כניסה ש-Picacho יכול להשתמש בו{ $detail }. בדקו את הכתובת מול הארגון שלכם.
sync-oauth-its-sign-in-settings-name-no = הגדרות הכניסה שלו אינן מציינות issuer
sync-oauth-its-sign-in-settings-are-for-2 = הגדרות הכניסה שלו מיועדות ל-{ $issuer }, לא ל-{ $origin }
sync-oauth-the-server-registered-picacho-without-a = השרת רשם את Picacho בלי מזהה לקוח.
sync-oauth-couldnt-reach-the-server-to-register = לא ניתן היה להגיע לשרת כדי לרשום את Picacho לכניסה.
sync-oauth-the-server-didnt-register-picacho-for = השרת לא רשם את Picacho לכניסה דרך הדפדפן.
sync-oauth-tokens-are-only-given-up-over = אסימונים נמסרים רק דרך https.
sync-oauth-unexpected-profile-picture-address = כתובת תמונת פרופיל בלתי צפויה
sync-oauth-could-not-open-the-system-browser = לא ניתן היה לפתוח את דפדפן המערכת
sync-oauth-sign-in-cancelled = הכניסה בוטלה.
sync-oauth-sign-in-timed-out-please-try = הכניסה חרגה מהזמן. נסו שוב.
sync-oauth-the-sign-in-answered-for-another = הכניסה השיבה עבור שרת אחר ({ $given }); דבר לא נכנס.
sync-oauth-the-sign-ins-id-token-couldnt = לא ניתן היה לקרוא את אסימון ה-ID של הכניסה.
sync-oauth-the-sign-ins-id-token-came = אסימון ה-ID של הכניסה הגיע משרת אחר ({ $issuer }).
sync-oauth-the-sign-ins-id-token-was = אסימון ה-ID של הכניסה הונפק לאפליקציה אחרת.
sync-oauth-the-sign-ins-id-token-doesnt = אסימון ה-ID של הכניסה אינו אומר לאיזו מהאפליקציות שלו הוא הונפק.
sync-oauth-the-sign-ins-id-token-has = לאסימון ה-ID של הכניסה אין תפוגה.
sync-oauth-the-sign-ins-id-token-has-2 = תוקף אסימון ה-ID של הכניסה פג. בדקו את השעון של המכשיר הזה.
sync-oauth-the-sign-ins-id-token-doesnt-2 = אסימון ה-ID של הכניסה אינו שייך לכניסה הזו.
sync-oauth-the-sign-ins-id-token-names = אסימון ה-ID של הכניסה אינו מציין חשבון.
sync-oauth-only-google-accounts-are-asked-for = רק חשבונות Google, וחשבונות Outlook שמשתמשים ב-Microsoft Graph, מתבקשים בדרך הזו לגישה נוספת.
sync-oauth-doesnt-let-mail-apps-sign-in = { $host } אינו מאפשר לאפליקציות דואר להיכנס דרך הדפדפן בלי לרשום אותן קודם. השתמשו בסיסמה או באסימון API במקום זאת.
sync-oauth-your-organizations-sign-in-doesnt-let = הכניסה של הארגון שלכם אינה מאפשרת לאפליקציות דואר לרשום את עצמן. בקשו מהמנהל שלכם מזהה לקוח עבור Picacho (לקוח ציבורי עם הפניה ל-http://127.0.0.1) והזינו אותו תחת הגדרות שרת.
sync-oauth-the-sign-in-didnt-allow-everything = הכניסה לא אפשרה את כל מה ש-Picacho ביקש ({ $scopes } לא ניתן). היכנסו שוב ואפשרו זאת.
sync-oauth-could-not-reach-pinal-accounts-check = לא ניתן היה להגיע ל-Pinal Accounts. בדקו את החיבור.
sync-oauth-pinal-accounts-is-not-answering-sign = Pinal Accounts אינו משיב לבקשות כניסה.
sync-oauth-pinal-accounts-is-misconfigured = Pinal Accounts מוגדר בצורה שגויה
sync-oauth-pinal-accounts-returned-an-unexpected-sign = Pinal Accounts החזיר כתובת כניסה בלתי צפויה.
sync-oauth-pinal-accounts-answered-for-another-account = Pinal Accounts השיב עבור חשבון אחר.
sync-oauth-has-no-pinal-mail-address-pinal = ל-{ $account } אין כתובת Pinal Mail. Pinal Mail מיועד לחשבונות שנוצרו עם כתובת @{ $domain }.
sync-oauth-pinal-did-not-let-picacho-stay = Pinal לא איפשר ל-Picacho להישאר מחובר. נסו שוב.
sync-oauth-sign-in-failed-at-the-token = הכניסה נכשלה בשלב האסימון ({ $status }: { $code }{ $aadsts }). נסו שוב.
sync-oauth-provider-did-not-return-an-access = הספק לא החזיר אסימון גישה
sync-oauth-the-sign-in-issued-a-token =
    הכניסה הנפיקה { $kind ->
        [untyped] אסימון ללא סוג
       *[other] אסימון { $kind }
    }, ש-Picacho אינו יכול להשתמש בו; הוא צריך אסימון bearer.
sync-oauth-your-sign-in-expired-reconnect-the = הכניסה שלכם פגה. חברו מחדש את החשבון.
sync-oauth-no-issuer = אין issuer
sync-oauth-sign-in-was-cancelled = הכניסה בוטלה.
sync-oauth-sign-in-was-declined = הכניסה נדחתה: { $error }
sync-oauth-sign-in-complete-you-can-return = נכנסתם. חזרו ל-Picacho.
sync-oauth-sign-in-could-not-be-completed = הכניסה נכשלה. חזרו ל-Picacho ונסו שוב.
sync-oauth-none-named = אין שם
sync-oauth-this-pinal-account = חשבון Pinal הזה

sync-pop-incomplete-or-oversized-pop3-status = סטטוס POP3 לא שלם או גדול מדי
sync-pop-invalid-pop3-status = סטטוס POP3 לא תקין
sync-pop-invalid-pop3-message-number = מספר הודעת POP3 לא תקין
sync-pop-invalid-pop3-command = פקודת POP3 לא תקינה
sync-pop-the-server-refused-the-token = השרת סירב לאסימון ({ $reason })
sync-pop-invalid-pop3-sign-in-reply = תשובת כניסה של POP3 לא תקינה
sync-pop-pop3-connection-closed-unexpectedly = חיבור POP3 נסגר באופן בלתי צפוי
sync-pop-incomplete-pop3-response-line = שורת תשובה של POP3 לא שלמה
sync-pop-pop3-response-exceeds-the-download-limit = תשובת POP3 חורגת ממגבלת ההורדה
sync-pop-invalid-pop3-stat-reply = תשובת POP3 STAT לא תקינה
sync-pop-invalid-pop3-uidl-encoding = קידוד POP3 UIDL לא תקין
sync-pop-invalid-pop3-uidl = POP3 UIDL לא תקין
sync-pop-invalid-pop3-uidl-entry = רשומת POP3 UIDL לא תקינה
sync-pop-invalid-pop3-uidl-identity = זהות POP3 UIDL לא תקינה
sync-pop-duplicate-pop3-uidl-identity-or-message = זהות POP3 UIDL או מספר הודעה כפולים
sync-pop-doesnt-offer-encryption-stls-on-port = { $host } אינו מציע הצפנה (STLS) ביציאה { $port }; Picacho לא ייכנס אליו. השתמשו ביציאה 995 עם TLS מההתחלה.
sync-pop-the-pop3-server-refused-to-start = שרת ה-POP3 סירב להתחיל הצפנה (STLS); הסיסמה שלכם לא נשלחה
sync-pop-unexpected-data-from-the-pop3-server = נתונים בלתי צפויים משרת ה-POP3 לפני שההצפנה התחילה
sync-pop-pop3-tls-handshake-failed = לחיצת היד של POP3 TLS נכשלה: { $error }
sync-pop-doesnt-take-sign-in-tokens-sasl = { $host } אינו מקבל אסימוני כניסה (SASL OAUTHBEARER או XOAUTH2). שאלו את הארגון שלכם אם שרת ה-POP3 שלו תומך בכניסה יחידה.
sync-pop-doesnt-offer-kerberos-sign-in-sasl = { $host } אינו מציע כניסה באמצעות Kerberos (SASL GSSAPI). כבו את Kerberos עבור החשבון הזה כדי להשתמש בסיסמה.
sync-pop-offers-no-sign-in-method-picacho = { $host } אינו מציע שיטת כניסה ש-Picacho תומך בה.
sync-pop-cant-take-a-sign-in-name = { $host } אינו יכול לקבל שם כניסה או סיסמה עם תווים שאינם ASCII (POP3 UTF8 USER).
sync-pop-the-pop3-mailbox-is-in-use = תיבת הדואר של POP3 בשימוש מפגש אחר
sync-pop-the-pop3-server-limits-how-often-this = שרת ה-POP3 מגביל באיזו תדירות החשבון הזה נכנס
sync-pop-the-pop3-server-has-a-temporary = לשרת ה-POP3 יש בעיה זמנית
sync-pop-the-pop3-server-has-a-lasting = לשרת ה-POP3 יש בעיה מתמשכת
sync-pop-the-pop3-server-cant-handle-utf-8 = שרת ה-POP3 אינו יכול לטפל כאן ב-UTF-8
sync-pop-pop3-server-rejected-the-request = שרת POP3 דחה את הבקשה

sync-proton-proton-ended-this-session-sign-in = Proton סיים את המפגש הזה. היכנסו שוב כדי להמשיך להשתמש בחשבון הזה.
sync-proton-this-build-has-no-pass-registration = העותק הזה של Picacho נבנה בלי רישום ל-Proton Pass (PICACHO_PROTON_PASS_APP_TOKEN).
sync-proton-proton-wants-to-check-that-its = Proton רוצה לוודא שזה אתם, והבדיקה שלה לא עברה. נסו שוב כדי לראות אותה.
sync-proton-proton-didnt-accept-this-app-proton = Proton לא קיבל את האפליקציה הזו ({ $message }). Proton Mail Bridge עדיין עובד עם החשבון הזה.
sync-proton-proton-refused-this-sign-in-start = Proton סירב לכניסה הזו { $step } ({ $error }). התחילו שוב עם הסיסמה שלכם.
sync-proton-protons-check-was-closed-before-it = הבדיקה של Proton נסגרה לפני שהסתיימה. היכנסו שוב כדי לנסות אותה שוב.
sync-proton-proton-wants-to-check-that-its-2 = Proton רוצה לוודא שזה אתם, מה שדורש Microsoft Edge WebView2. התקינו אותו מ-go.microsoft.com/fwlink/p/?LinkId=2124703 והיכנסו שוב.
sync-proton-couldnt-find-picacho-to-show-protons = לא ניתן היה למצוא את Picacho כדי להציג את הבדיקה של Proton
sync-proton-couldnt-open-a-window-for-protons = לא ניתן היה לפתוח חלון לבדיקה של Proton
sync-proton-sign-in-cancelled = הכניסה בוטלה.
sync-proton-proton-wants-to-check-that-its-3 = Proton רוצה לוודא שזה אתם, אבל לא ניתן היה להציג כאן את הבדיקה שלו. השתמשו ב-Proton Mail Bridge, או היכנסו פעם אחת ב-account.proton.me ונסו שוב.
sync-proton-proton-still-asks-to-check-that = Proton עדיין מבקש לוודא שזה אתם לאחר { $checks } ניסיונות. המתינו זמן מה, ואז היכנסו שוב.
sync-proton-proton-didnt-accept-this-email-address = Proton לא קיבל את כתובת הדואר האלקטרוני והסיסמה האלה.
sync-proton-protons-sign-in-couldnt-be-verified = לא ניתן היה לאמת את הכניסה של Proton ({ $why }). דבר לא נשלח; נסו שוב.
sync-proton-couldnt-sign-in-to-proton = לא ניתן להיכנס ל-Proton
sync-proton-enter-the-code-from-your-authenticator = הזינו את הקוד מאפליקציית האימות שלכם.
sync-proton-proton-didnt-accept-that-code-enter = Proton לא קיבל את הקוד הזה. הזינו את הנוכחי מאפליקציית האימות שלכם.
sync-proton-proton-didnt-accept-that-security-key = Proton לא קיבל את מפתח האבטחה או ה-passkey הזה. השתמשו באחד שרשום בחשבון הזה.
sync-proton-enter-the-mailbox-password = הזינו את סיסמת תיבת הדואר.
sync-proton-sign-in-to-proton-again = היכנסו שוב ל-Proton.
sync-proton-this-accounts-keys-changed-at-proton = המפתחות של החשבון הזה השתנו ב-Proton (סיסמה חדשה?). היכנסו שוב.
sync-proton-this-message-is-no-longer-at = ההודעה הזו כבר אינה ב-Proton.
sync-proton-the-keys-of-the-address-this = המפתחות של הכתובת שההודעה הזו נשלחה אליה נעולים או נעלמו.
sync-proton-that-attachment-is-no-longer-at = הקובץ המצורף הזה כבר אינו ב-Proton.
sync-proton-proton-sent-an-attachment-key-that = Proton שלח מפתח של קובץ מצורף שלא ניתן היה לקרוא.
sync-proton-that-folder-no-longer-exists-at = התיקייה הזו כבר אינה קיימת ב-Proton.
sync-proton-this-proton-account-has-no-address = לחשבון Proton הזה אין כתובת לכתוב ממנה.
sync-proton-the-message-couldnt-be-read-to = לא ניתן היה לקרוא את ההודעה כדי לשמור אותה ב-Proton.
sync-proton-proton-didnt-say-whether-it-kept = Proton לא אמר אם שמר את ההודעה.
sync-proton-isnt-one-of-this-proton-accounts = { $from } אינה אחת מהכתובות של חשבון Proton הזה.
sync-proton-couldnt-reach-proton = לא ניתן להגיע ל-Proton: { $why }

sync-proton-proton-said-http-code = Proton סירב לכניסה הזו { $step }. Proton אמר: “{ $message }” (HTTP { $status }, קוד { $code }). התחילו שוב עם הסיסמה שלכם.
sync-proton-http-code = Proton סירב לכניסה הזו { $step } (HTTP { $status }, קוד { $code }). התחילו שוב עם הסיסמה שלכם.
sync-proton-at-the-password = בשלב הסיסמה
sync-proton-at-the-authenticator-code = בשלב קוד האימות
sync-proton-at-the-security-key = בשלב מפתח האבטחה
sync-proton-that-mailbox-password-didnt-unlock-this = סיסמת תיבת הדואר הזו לא פתחה את המפתחות של החשבון הזה.
sync-proton-the-password-signed-in-but-didnt = הסיסמה אפשרה כניסה, אבל לא פתחה את המפתחות של החשבון הזה.
sync-proton-while-unlocking-the-account = בעת פתיחת החשבון
sync-proton-this-sign-in-has-ended = הכניסה הזו הסתיימה. התחילו שוב עם הסיסמה שלכם.

sync-proton-push-this-copy-of-picacho-has-no = לעותק הזה של Picacho אין פרויקט Firebase לדחיפה.
sync-proton-push-couldnt-make-the-push-device-key = לא ניתן היה ליצור את מפתח מכשיר הדחיפה: { $error }
sync-proton-push-couldnt-start-receiving-pushes = לא ניתן היה להתחיל לקבל דחיפות: { $error }

sync-public-net-the-address-leads-to-a-local = הכתובת מובילה לרשת מקומית.
sync-public-net-the-servers-answer-is-too-large = התשובה של השרת גדולה מדי.

sync-sasl-the-server-kept-asking-for-more = השרת המשיך לבקש עוד במהלך הכניסה.
sync-sasl-the-connections-channel-binding-isnt-known = קישור הערוץ של החיבור אינו ידוע.
sync-sasl-the-servers-kerberos-sign-in-didnt = הכניסה של השרת באמצעות Kerberos לא הציעה את שכבות האבטחה שלה.
sync-sasl-the-servers-kerberos-security-layer-offer = הצעת שכבת האבטחה של השרת ב-Kerberos פגומה.
sync-sasl-the-server-requires-a-kerberos-security = השרת דורש שכבת אבטחה של Kerberos ש-Picacho אינו משתמש בה (הוא אינו מציע כזו בלעדיה).
sync-sasl-the-servers-scram-reply-isnt-text = התשובה של השרת ב-SCRAM אינה טקסט.
sync-sasl-the-server-refused-the-sign-in = השרת סירב לכניסה ({ $error }).
sync-sasl-the-servers-scram-reply-has-no = בתשובה של השרת ב-SCRAM אין חתימה.
sync-sasl-the-servers-scram-signature-isnt-base64 = החתימה של השרת ב-SCRAM אינה base64.
sync-sasl-the-server-couldnt-prove-it-knows = השרת לא הצליח להוכיח שהוא מכיר את הסיסמה שלכם (אי-התאמת חתימת SCRAM); לא נכנסתם.
sync-sasl-the-server-sent-an-unexpected-challenge = השרת שלח אתגר { $name } בלתי צפוי.
sync-sasl-the-server-didnt-prove-it-knows = השרת לא הוכיח שהוא מכיר את הסיסמה שלכם (אין חתימת SCRAM); לא נכנסתם.
sync-sasl-the-server-accepted-the-kerberos-sign = השרת קיבל את הכניסה באמצעות Kerberos לפני שהוכיח מי הוא; לא נכנסתם.
sync-sasl-the-server-accepted-before-the-sign-in-ended = השרת קיבל את הכניסה לפני שהסתיימה, בלי להוכיח מי הוא; לא נכנסתם.
sync-sasl-kerberos-made-a-malformed-first-token = Kerberos יצר אסימון ראשון פגום.
sync-sasl-the-servers-scram-challenge-isnt-text = האתגר של השרת ב-SCRAM אינו טקסט.
sync-sasl-the-server-refused-the-sign-in-2 = השרת סירב לכניסה ({ $error }).
sync-sasl-the-server-asked-for-a-scram = השרת ביקש הרחבת SCRAM ש-Picacho אינו מכיר.
sync-sasl-the-servers-scram-challenge-has-no = באתגר של השרת ב-SCRAM אין nonce.
sync-sasl-the-servers-scram-nonce-doesnt-extend = ה-nonce של השרת ב-SCRAM אינו מרחיב את זה של Picacho; לא נכנסתם.
sync-sasl-the-servers-scram-challenge-has-no-2 = באתגר של השרת ב-SCRAM אין salt.
sync-sasl-the-servers-scram-salt-isnt-base64 = ה-salt של השרת ב-SCRAM אינו base64.
sync-sasl-the-servers-scram-challenge-has-no-3 = באתגר של השרת ב-SCRAM אין מספר איטרציות.
sync-sasl-the-servers-scram-iteration-count-isnt = מספר האיטרציות של השרת ב-SCRAM אינו מספר.
sync-sasl-the-server-asked-for-scram-iterations = השרת ביקש { $iterations } איטרציות SCRAM; Picacho מאפשר עד { $max_iterations }.
sync-sasl-the-password-has-a-character-scram = בסיסמה יש תו שכניסת SCRAM אינה יכולה להשתמש בו.
sync-sasl-the-servers-sign-in-challenge-isnt = אתגר הכניסה של השרת אינו base64.
sync-sasl-it-needs = { $status }; נדרש: { $scope }

sync-sieve-the-server-named-a-filter-script = השרת נתן לסקריפט מסנן שם עם שבירת שורה.
sync-sieve-this-server-cant-run-another-script = השרת הזה אינו יכול להריץ סקריפט אחר מזה של Picacho.
sync-sieve-this-server-cant-send-vacation-replies = השרת הזה אינו יכול לשלוח תשובות חופשה.
sync-sieve-write-the-vacation-replys-message = כתבו את ההודעה של תשובת החופשה.
sync-sieve-enter-dates-like-2026-12-24 = הזינו תאריכים כמו 2026-12-24.
sync-sieve-this-server-cant-limit-vacation-replies = השרת הזה אינו יכול להגביל תשובות חופשה לתאריכים.
sync-sieve-enter-the-time-zone-like-0100 = הזינו את אזור הזמן כמו +0100.
sync-sieve-this-server-cant-send-vacation-replies-2 = השרת הזה אינו יכול לשלוח תשובות חופשה בתדירות גבוהה מפעם ביום.
sync-sieve-enter-the-address-the-vacation-reply = הזינו את הכתובת שממנה מגיעה תשובת החופשה.
sync-sieve-this-server-cant-keep-copies-of = השרת הזה אינו יכול לשמור עותקים של תשובות חופשה.
sync-sieve-each-filter-needs-something-to-look = לכל מסנן נדרש משהו לחפש.
sync-sieve-this-server-cant-match-patterns-in = השרת הזה אינו יכול להתאים תבניות במסננים.
sync-sieve-this-server-cant-filter-on = השרת הזה אינו יכול לסנן לפי { $label } ({ $ext }).
sync-sieve-enter-a-size-in-kilobytes-such = הזינו גודל בקילובייטים, כמו 5000.
sync-sieve-name-the-header-the-filter-looks = ציינו את הכותרת שהמסנן בודק.
sync-sieve-this-server-cant-file-mail-into = השרת הזה אינו יכול לסדר דואר בתיקיות.
sync-sieve-isnt-a-folder-filters-can-use = “{ $folder }” אינה תיקייה שמסננים יכולים להשתמש בה.
sync-sieve-this-server-cant-mark-mail-read = השרת הזה אינו יכול לסמן דואר כנקרא ממסנן.
sync-sieve-this-server-cant-star-mail-from = השרת הזה אינו יכול לסמן דואר בכוכב ממסנן.
sync-sieve-enter-the-one-address-mail-is = הזינו את הכתובת האחת שאליה הדואר מועבר.
sync-sieve-this-server-cant-send-a-copy = השרת הזה אינו יכול לשלוח עותק ולשמור גם את ההודעה.
sync-sieve-this-server-cant-refuse-mail-from = השרת הזה אינו יכול לדחות דואר ממסנן.
sync-sieve-this-server-cant-label-mail-from = השרת הזה אינו יכול לתייג דואר ממסנן.
sync-sieve-the-filter-server-closed-the-connection = שרת המסננים סגר את החיבור.
sync-sieve-the-filter-servers-reply-is-too = התשובה של שרת המסננים ארוכה מדי.
sync-sieve-the-filter-server-sent-too-much = שרת המסננים שלח יותר מדי.
sync-sieve-the-filter-server-refused-to =
    { $what ->
        [start-encryption] שרת המסננים סירב להתחיל הצפנה: { $explain }
        [list-scripts] שרת המסננים סירב להציג סקריפטי מסננים: { $explain }
        [read-filters] שרת המסננים סירב לקרוא את המסננים של Picacho: { $explain }
        [turn-off] שרת המסננים סירב לכבות את המסננים: { $explain }
        [remove] שרת המסננים סירב להסיר את המסננים: { $explain }
       *[turn-on] שרת המסננים סירב להפעיל את המסננים: { $explain }
    }
sync-sieve-offers-no-filter-server-managesieve-on = { $host } אינו מציע שרת מסננים (ManageSieve) ביציאה { $port }
sync-sieve-the-filter-server-refused-the-connection = שרת המסננים סירב לחיבור: { $text }
sync-sieve-s-filter-server-doesnt-offer-encryption = שרת המסננים של { $host } אינו מציע הצפנה (STARTTLS); Picacho לא ייכנס אליו.
sync-sieve-unexpected-data-from-the-filter-server = נתונים בלתי צפויים משרת המסננים לפני שההצפנה התחילה.
sync-sieve-tls-with-s-filter-server-failed = TLS עם שרת המסננים של { $host } נכשל: { $error }
sync-sieve-the-filter-server-failed-after-starttls = שרת המסננים נכשל לאחר STARTTLS: { $text }
sync-sieve-the-filter-server-offers-no-sign = שרת המסננים אינו מציע שיטת כניסה ש-Picacho תומך בה.
sync-sieve-the-filter-server-is-busy-try = שרת המסננים עסוק; נסו שוב מאוחר יותר.
sync-sieve-the-filter-server-refused-the-sign = שרת המסננים סירב לכניסה: { $reply }
sync-sieve-the-filter-server-isnt-answering = שרת המסננים אינו משיב: { $explain }
sync-sieve-the-filter-server-sends-this-account = שרת המסננים שולח את החשבון הזה אל { $host }, מחוץ לדומיין שלו; Picacho לא ייכנס שם.
sync-sieve-this-accounts-filters-are-kept-on = המסננים של החשבון הזה נשמרים ב-{ $authority }; הגדירו אותו כשרת המסננים.
sync-sieve-the-filter-server-didnt-say-what = שרת המסננים לא אמר מה המסננים שלו יכולים לעשות.
sync-sieve-the-filter-server-cant-take-the = שרת המסננים אינו יכול לקבל את המסננים: { $explain }
sync-sieve-the-filter-server-rejected-the-filters = שרת המסננים דחה את המסננים: { $explain }
sync-sieve-the-filter-server-refused-to-save = שרת המסננים סירב לשמור את המסננים: { $explain }
sync-sieve-from = מאת
sync-sieve-to = אל
sync-sieve-to-or-cc = אל או עותק

sync-sieve-cc = עותק

sync-sieve-bcc = עותק מוסתר
sync-sieve-subject = נושא
sync-sieve-mailing-list = רשימת תפוצה
sync-sieve-text = טקסט
sync-sieve-larger-than-kb = גדול מ (KB)
sync-sieve-header = כותרת
sync-sieve-delivered-to = נמסר אל

sync-sieve-contains = מכיל
sync-sieve-is = הוא

sync-sieve-matches = תואם
sync-sieve-matches-the-pattern = תואם לתבנית

sync-sieve-address-book = פנקס הכתובות

sync-sieve-this-server-cant-look-in-lists = השרת הזה אינו יכול לחפש בפנקסי כתובות או ברשימות במסנן הזה.

sync-sieve-isnt-a-list-filters-can-use = “{ $list }” אינה רשימה שמסננים יכולים להשתמש בה.

sync-sieve-this-server-cant-notify = השרת הזה אינו יכול להודיע לאיש ממסנן.

sync-sieve-this-server-cant-leave-out-failure-notices = השרת הזה אינו יכול לבטל הודעות כשל על דואר שמסנן מעביר הלאה.

sync-sieve-enter-the-address-notified = הזינו את הכתובת האחת שאליה תישלח ההתראה.
sync-sieve-the-account-has-no-room-for = בחשבון אין מקום לעוד מסננים
sync-sieve-the-server-is-busy-try-again = השרת עסוק; נסו שוב מאוחר יותר
sync-sieve-the-script-doesnt-exist = הסקריפט אינו קיים
sync-sieve-a-script-by-that-name-already = כבר קיים סקריפט בשם הזה
sync-sieve-the-script-is-in-use = הסקריפט בשימוש
sync-sieve-the-accounts-filters-are-kept-on = המסננים של החשבון נשמרים בשרת אחר ({ $server })
sync-sieve-the-accounts-filters-are-kept-on-unnamed = המסננים של החשבון נשמרים בשרת אחר (ללא שם)

sync-sieve-parse-a-comment-in-the-script-isnt = הערה בסקריפט אינה סגורה.
sync-sieve-parse-a-string-in-the-script-isnt = מחרוזת בסקריפט אינה סגורה.
sync-sieve-parse-a-text-string-in-the-script = מחרוזת text: בסקריפט אינה סגורה.
sync-sieve-parse-the-script-has-a-character-sieve = בסקריפט יש תו ש-Sieve אינו משתמש בו: { $character }
sync-sieve-parse-the-script-nests-too-deeply = הסקריפט מקונן עמוק מדי.
sync-sieve-parse-line = שורה { $line }
sync-sieve-parse-require-comes-first = “require” בא לפני כל פקודה אחרת, מחוץ לכל בלוק.
sync-sieve-parse-require-names-extensions = “require” מקבל את שמות ההרחבות שהסקריפט משתמש בהן, כמחרוזת או כרשימת מחרוזות.
sync-sieve-parse-this-server-doesnt-have = לשרת הזה אין את ההרחבה “{ $extension }”.
sync-sieve-parse-comes-only-after-an-if = “{ $command }” בא רק מיד אחרי “if” או “elsif”.
sync-sieve-parse-needs-a-test-and-a-block = “{ $command }” אינו כתוב כפי ש-Sieve מכיר אותו: “if” ו-“elsif” מקבלים בדיקה ובלוק, “else” בלוק בלבד.
sync-sieve-parse-takes-no-test = “{ $command }” אינו מקבל בדיקה: האם חסר “;” בסופו?

sync-sieve-parse-needs-the-extension = “{ $command }” צריך את ההרחבה “{ $extension }” בתוך “require”.

sync-sieve-parse-ihave-names-extensions = “ihave” מקבל שמות של הרחבות, כמחרוזת או כרשימת מחרוזות.

sync-sieve-parse-error-takes-a-message = “error” מקבל הודעה אחת.

sync-sieve-parse-environment-takes = “environment” מקבל שם של פריט ואת הערכים להשוואה.

sync-sieve-parse-convert-takes = “convert” מקבל את הסוג להמרה, את הסוג המבוקש ורשימת פרמטרים.

sync-sieve-parse-argument-doesnt-fit = “{ $command }” אינו יכול לקבל כאן “{ $argument }”.

sync-sieve-parse-write-it-like = יש לכתוב את “{ $argument }” כך: { $example }

sync-sieve-parse-needs-a-time-limit = “{ $argument }” צריך גם “:bytimerelative” או “:bytimeabsolute”.
sync-sieve-the-script-is-too-long = הסקריפט ארוך מדי: Picacho מעלה סקריפטים של עד { $kb } KB.
sync-sieve-the-script-has-a-control-character = בסקריפט יש תו בקרה, ש-Sieve אינו מתיר.
sync-sieve-parse-the-script-has-something-where-a = בסקריפט יש משהו במקום שבו אמורה להיות פקודה.
sync-sieve-parse-a-block-in-the-script-isnt = בלוק בסקריפט אינו סגור.
sync-sieve-parse-a-command-in-the-script-doesnt = פקודה בסקריפט אינה מסתיימת ב-; או בבלוק.
sync-sieve-parse-a-list-in-the-script-isnt = רשימה בסקריפט אינה כתובה נכון.
sync-sieve-parse-a-test-list-in-the-script = רשימת בדיקות בסקריפט אינה כתובה נכון.
sync-sieve-parse-the-script-has-something-where-a-2 = בסקריפט יש משהו במקום שבו אמורה להיות בדיקה.
sync-sieve-parse-the-script-has-an-unmatched-closing = בסקריפט יש סוגריים מסולסלים סוגרים ללא התאמה.

sync-smtp-the-address-this-message-is-from = הכתובת שההודעה הזו נשלחת ממנה הוסרה מ-{ $email } (הגדרות ← שליחה). בחרו אחרת ב"מאת".
sync-smtp-the-address-in-from-isnt-valid = הכתובת ב"מאת" אינה תקינה.
sync-smtp-add-at-least-one-recipient = הוסיפו לפחות נמען אחד.
sync-smtp-isnt-a-valid-address = “{ $to }” אינה כתובת תקינה.
sync-smtp-enter-a-valid-reply-to-address = הזינו כתובת Reply-To תקינה.
sync-smtp-the-picture-cant-be-read = לא ניתן לקרוא את התמונה { $path }.
sync-smtp-attachments-are-too-large-to-send = הקבצים המצורפים גדולים מדי לשליחה בדואר אלקטרוני. שתפו אותם בקישור במקום זאת.
sync-smtp-the-attachment-cant-be-read = לא ניתן לקרוא את הקובץ המצורף { $path }.
sync-smtp-the-outgoing-server-closed-the-connection = השרת היוצא סגר את החיבור.
sync-smtp-the-outgoing-server-sent-an-invalid = השרת היוצא שלח תשובה לא תקינה.
sync-smtp-invalid-smtp-command = פקודת SMTP לא תקינה
sync-smtp-offers-no-sign-in-method-picacho = { $host } אינו מציע שיטת כניסה ש-Picacho תומך בה.

sync-smtp-offers-no-sign-in-method-it-offers = { $host } אינו מציע שיטת כניסה ש-Picacho תומך בה (הוא מציע { $methods }).
sync-smtp-no-reply-to-the-message = אין תשובה להודעה
sync-smtp-tls-with-failed = TLS עם { $host } נכשל: { $error }
sync-smtp-refused-the-connection = { $host } סירב לחיבור: { $explained }
sync-smtp-doesnt-offer-starttls-on-port-picacho = { $host } אינו מציע STARTTLS ביציאה { $port }; Picacho שולח רק דרך חיבורים מוצפנים. אם השרת הזה משתמש ב-TLS מההתחלה, הפעילו עבורו "TLS מההתחלה".
sync-smtp-refused-starttls = { $host } סירב ל-STARTTLS: { $explained }
sync-smtp-unexpected-data-from-before-encryption-started = נתונים בלתי צפויים מ-{ $host } לפני שההצפנה התחילה; דבר לא נשלח.
sync-smtp-the-message-went-to-its-other = ההודעה נשלחה לנמענים האחרים שלה, אבל לא אל { $address }.
sync-smtp-this-message-is-with-its-attachments = ההודעה הזו היא { $size } עם הקבצים המצורפים שלה; { $host } מקבל עד { $limit }. הסירו קובץ מצורף או שתפו אותו בקישור.
sync-smtp-cant-promise-this-message-stays-encrypted = { $host } אינו יכול להבטיח שההודעה הזו נשארת מוצפנת לכל אורך הדרך (הוא אינו מציע REQUIRETLS), ולכן היא לא נשלחה. כבו את "דרישת הצפנה במעבר" (הגדרות ← { $email } ← שליחה) כדי לשלוח אותה בכל זאת.
sync-smtp-cant-send-to-or-from-addresses = { $host } אינו יכול לשלוח אל כתובות עם ניקוד או אותיות לא לטיניות או מהן (אין SMTPUTF8).
sync-smtp-the-message-went-to-some-recipients = ההודעה נשלחה רק לחלק מהנמענים.
sync-smtp-refused-to-start-another-message = { $host } סירב להתחיל הודעה נוספת: { $explained }
sync-smtp-the-server-refused-the-recipient = השרת סירב לנמען { $to }.
sync-smtp-the-message-went-to-some-recipients-2 = ההודעה נשלחה לחלק מהנמענים, אבל השרת סירב ל-{ $to }.
sync-smtp-took-none-of-this-messages-recipients = { $host } לא קיבל אף אחד מהנמענים של ההודעה הזו (יותר מדי).
sync-smtp-isnt-a-valid-address-2 = “{ $address }” אינה כתובת תקינה.
sync-smtp-cant-promise-this-message-stays-encrypted-2 = { $host } אינו יכול להבטיח שההודעה הזו נשארת מוצפנת לכל אורך הדרך (אין REQUIRETLS), ולכן היא לא נשלחה.
sync-smtp-this-message-is-accepts-up-to = ההודעה הזו היא { $size }; { $host } מקבל עד { $limit }.
sync-smtp-cant-send-to-this-address-no = { $host } אינו יכול לשלוח אל הכתובת הזו (אין SMTPUTF8).
sync-smtp-cant-take-this-messages-8-bit = { $host } אינו יכול לקבל את התוכן של ההודעה הזו ב-8 סיביות (אין 8BITMIME).
sync-smtp-isnt-a-valid-address-3 = “{ $address }” אינה כתובת תקינה.
sync-smtp-the-server-refused-to-send-from = השרת סירב לשלוח מ-{ $address }: { $explained }
sync-smtp-the-server-refused-the-recipient-2 = השרת סירב לנמען { $address }: { $explained }
sync-smtp-enter-valid-recipient-email-addresses-separated = הזינו כתובות דואר אלקטרוני תקינות של נמענים, מופרדות בפסיקים
sync-smtp-the-outgoing-server-cant-hold-this = השרת היוצא אינו יכול להחזיק את ההודעה הזו עד שיגיע זמנה.
sync-smtp-mb = { $megabytes } MB
sync-smtp-that-mailbox-doesnt-exist = תיבת הדואר הזו אינה קיימת
sync-smtp-that-domain-doesnt-exist-or-takes = הדומיין הזה אינו קיים או שאינו מקבל דואר
sync-smtp-that-address-isnt-valid = הכתובת הזו אינה תקינה
sync-smtp-that-person-has-moved-and-no = האדם הזה עבר ואינו מקבל עוד דואר שם
sync-smtp-the-server-wont-send-from-this = השרת לא ישלח מהכתובת הזו
sync-smtp-that-domain-takes-no-mail-null = הדומיין הזה אינו מקבל דואר (null MX)
sync-smtp-that-mailbox-isnt-taking-mail-now = תיבת הדואר הזו אינה מקבלת דואר כעת
sync-smtp-that-mailbox-is-full = תיבת הדואר הזו מלאה
sync-smtp-the-message-is-too-large = ההודעה גדולה מדי
sync-smtp-the-servers-storage-is-full = האחסון של השרת מלא
sync-smtp-the-recipients-server-couldnt-be-reached = לא ניתן היה להגיע לשרת של הנמען
sync-smtp-the-recipients-domain-couldnt-be-routed = לא ניתן היה לנתב אל הדומיין של הנמען
sync-smtp-too-many-recipients-for-one-message = יותר מדי נמענים להודעה אחת
sync-smtp-the-server-cant-take-this-messages = השרת אינו יכול לקבל את הפורמט של ההודעה הזו
sync-smtp-the-server-refused-this-by-its = השרת סירב לכך לפי המדיניות שלו
sync-smtp-the-sign-in-wasnt-accepted = הכניסה לא התקבלה
sync-smtp-this-account-is-disabled = החשבון הזה מושבת
sync-smtp-spf-says-this-server-may-not = SPF אומר שהשרת הזה אינו רשאי לשלוח עבור הכתובת הזו
sync-smtp-the-message-failed-the-receiving-servers = ההודעה נכשלה בבדיקות השולח של השרת המקבל
sync-smtp-the-server-cant-keep-the-message = השרת אינו יכול להשאיר את ההודעה מוצפנת לכל אורך הדרך
sync-smtp-the-server-cant-take-this-now = השרת אינו יכול לקבל זאת כעת; אולי בהמשך
sync-smtp-the-outgoing-server-refused-ehlo = השרת היוצא סירב ל-EHLO: { $explained }
sync-smtp-refused-the-sign-in-with = { $host } סירב לכניסה עם { $name }: { $why }
sync-smtp-the-server-refused-the-message = השרת סירב להודעה: { $explained }
sync-smtp-the-server-couldnt-fetch-the-message = השרת לא הצליח להביא את ההודעה לשליחה: { $explained }
sync-smtp-smtp-delivery-failed-your-draft-has = השליחה ב-SMTP נכשלה. הטיוטה שלכם נשמרה; בדקו את הגדרות השרת והחשבון.
sync-smtp-the-server-refused-to-send-from-2 = השרת סירב לשלוח מ-{ $from }: { $explained }
sync-smtp-encrypted-mail-with-bcc-cant-be = אי אפשר לשלוח דרך { $service } דואר מוצפן עם עותק מוסתר בלי לחשוף מי קיבל עותק מוסתר. שלחו להם בנפרד, או כבו את ההצפנה.

sync-stream-mail-server-response-exceeds-the-32 = תשובת שרת הדואר חורגת ממגבלת פקודת המפגש של 32 MB
sync-stream-compressed-imap-stream = זרם IMAP דחוס: { $error }
sync-stream-the-server-ended-compression = השרת סיים את הדחיסה

sync-websocket-the-jmap-server-agreed-to-more = שרת ה-JMAP הסכים ליותר מהרחבת WebSocket אחת.
sync-websocket-the-jmap-server-turned-on-a = שרת ה-JMAP הפעיל הרחבת WebSocket שלא התבקשה.
sync-websocket-the-jmap-server-asked-for-a = שרת ה-JMAP ביקש חלון דחיסה קטן יותר מזה ש-Picacho משתמש בו.
sync-websocket-the-jmap-server-agreed-to-websocket = שרת ה-JMAP הסכים לדחיסת WebSocket עם הגדרה ש-Picacho אינו מכיר.
sync-websocket-the-jmap-server-agreed-to-websocket-2 = שרת ה-JMAP הסכים לדחיסת WebSocket בלי מה שהתבקש.
sync-websocket-the-jmap-server-sent-a-websocket = שרת ה-JMAP שלח הודעת WebSocket שאינה מתפרסת.
sync-websocket-the-jmap-server-sent-too-large = שרת ה-JMAP שלח הודעת WebSocket גדולה מדי.
sync-websocket-the-websocket-address-isnt-valid = כתובת ה-WebSocket אינה תקינה.
sync-websocket-the-websocket-address-doesnt-use-wss = כתובת ה-WebSocket אינה משתמשת ב-wss://.
sync-websocket-the-websocket-address-has-no-host = לכתובת ה-WebSocket אין מארח.
sync-websocket-tls-with-failed = TLS עם { $host } נכשל: { $error }
sync-websocket-the-jmap-servers-websocket-address-isnt = כתובת ה-WebSocket של שרת ה-JMAP אינה תקינה.
sync-websocket-the-jmap-server-no-longer-accepts = שרת ה-JMAP כבר אינו מקבל את הכניסה.
sync-websocket-the-jmap-server-didnt-open-the = שרת ה-JMAP לא פתח את ה-WebSocket: { $reply }
sync-websocket-the-jmap-servers-websocket-answer-is = תשובת ה-WebSocket של שרת ה-JMAP ארוכה מדי.
sync-websocket-the-jmap-servers-answer-didnt-upgrade = התשובה של שרת ה-JMAP לא שודרגה ל-WebSocket.
sync-websocket-the-jmap-servers-websocket-answer-doesnt = תשובת ה-WebSocket של שרת ה-JMAP אינה תואמת לבקשה.
sync-websocket-the-jmap-server-didnt-agree-to = שרת ה-JMAP לא הסכים לדבר JMAP דרך ה-WebSocket.
sync-websocket-the-jmap-server-sent-a-websocket-2 = שרת ה-JMAP שלח מסגרת WebSocket עם סיביות שמורות מוגדרות.
sync-websocket-the-jmap-server-sent-a-masked = שרת ה-JMAP שלח מסגרת WebSocket מוסווית.
sync-websocket-the-jmap-server-sent-an-invalid = שרת ה-JMAP שלח מסגרת בקרה לא תקינה של WebSocket.
sync-websocket-the-jmap-server-sent-a-websocket-3 = שרת ה-JMAP שלח המשך WebSocket בלי הודעה.
sync-websocket-the-jmap-server-started-a-websocket = שרת ה-JMAP התחיל הודעת WebSocket בתוך אחרת.
sync-websocket-the-jmap-server-sent-a-binary = שרת ה-JMAP שלח הודעת WebSocket בינארית.
sync-websocket-the-jmap-server-sent-text-that = שרת ה-JMAP שלח טקסט שאינו UTF-8.
sync-websocket-the-jmap-server-sent-an-unknown = שרת ה-JMAP שלח מסגרת WebSocket לא מוכרת.

sync-wire-mail-server-response-exceeds-the-32 = תשובת שרת הדואר חורגת ממגבלת פקודת המפגש של 32 MB
sync-wire-mail-server-command-timed-out = פקודת שרת הדואר חרגה מהזמן

sync-rest-it-no-longer-exists-at-the = הוא כבר אינו קיים בשרת.
sync-rest-your-sign-in-expired-reconnect-the = הכניסה שלכם פגה. חברו מחדש את החשבון בהגדרות.
sync-rest-the-server-pointed-elsewhere = { $service } הצביע למקום אחר; הבקשה לא נשלחה.
sync-rest-couldnt-reach = לא ניתן להגיע אל { $service }. בדקו את החיבור.
sync-rest-didnt-accept-the-sign-in = { $service } לא קיבל את הכניסה: { $message }
sync-rest-is-limiting-requests = { $service } מגביל בקשות ({ $status }); Picacho ינסה שוב מאוחר יותר.
sync-rest-answered = { $service } השיב { $status }: { $message }
sync-rest-the-answer-was-too-large = התשובה של השרת הייתה גדולה מדי.
sync-gmail-gmail-left-a-request-unanswered = Gmail השאיר חלק מבקשה ללא מענה. נסו שוב.
sync-gmail-gmail-sent-no-source = Gmail לא שלח את מקור ההודעה.
sync-gmail-gmail-answered-a-batch-in-a = Gmail השיב בצורה ש-Picacho אינו קורא.
sync-graph-signed-or-encrypted-mail-this-large = אי אפשר לשלוח במלואו דרך Microsoft 365 דואר חתום או מוצפן בגודל כזה: כבו את העיצוב (אז הוא נשלח כ-PGP בתוך הטקסט), שלחו את הקבצים בנפרד, או כבו את החתימה וההצפנה.
sync-graph-microsoft-gave-nowhere-to-upload = Microsoft 365 לא נתן מקום להעלות את הקובץ המצורף.
sync-graph-the-message-is-too-large-to = ההודעה גדולה מדי לשמירה בחתיכה אחת ב-Microsoft 365.

sync-ews-couldnt-reach-the-exchange-server = לא ניתן להגיע לשרת Exchange ב-{ $url }. בדקו את החיבור.
sync-ews-exchange-didnt-accept-the-sign-in = Exchange לא קיבל את הכניסה. בדקו את שם המשתמש (DOMAIN\name או name@domain) ואת הסיסמה.
sync-ews-this-server-accepts-only-basic-sign-in = שרת Exchange הזה מקבל רק כניסת Basic, ששולחת את הסיסמה עצמה במקום הוכחה לה. אם אתם בוטחים בשרת, הפעילו “אפשר כניסת Basic” ונסו שוב.
sync-ews-basic-sign-in-is-only-sent-over-https = כניסת Basic שולחת את הסיסמה עצמה, ולכן Picacho משתמש בה רק עם שרת ה-Exchange של החשבון עצמו דרך HTTPS.
sync-ews-exchange-wont-hold-the-stream-open = Exchange (או משהו בדרך אליו) מסיים שוב ושוב מיד את ההמתנה לדואר חדש; במקום זאת הדואר הנכנס נבדק כל חצי דקה.
sync-ews-exchange-answered = Exchange השיב { $status }: { $message }
sync-activesync-folders-changed = התיקיות בשרת השתנו. נסו שוב.
sync-activesync-device-not-allowed = Exchange לא איפשר ל-Picacho לסנכרן את התיבה הזו. ייתכן שהארגון צריך לאשר את המכשיר הזה.
sync-activesync-wipe-requested = הארגון ביקש למחוק את המכשיר הזה. Picacho לא מחק, והפסיק לסנכרן את החשבון הזה.
sync-activesync-policy-refused = הארגון דורש סיסמת מכשיר או הצפנה ש-Picacho לא אוכף.
# $status: a number the server answered with
sync-activesync-answered = Exchange ActiveSync השיב בסטטוס { $status }.
sync-activesync-not-offered = השרת הזה לא מציע Exchange ActiveSync.
sync-feed-isnt-a-calendar-address = { $url } אינה כתובת של יומן: היא מתחילה ב-webcal://, https:// או http://.
sync-feed-couldnt-reach = לא ניתן להגיע אל { $host }
sync-feed-answered = { $host } השיב { $status }
sync-feed-is-too-large = היומן ב-{ $host } גדול מדי להרשמה.
sync-feed-isnt-a-calendar = מה ש-{ $host } שלח אינו יומן.
sync-feed-proton-booking-page = זהו דף הזמנת פגישות של Proton Calendar, להזמנת זמן בדפדפן, לא יומן שאפשר להירשם אליו. הקישור הציבורי של יומן Proton מסתיים ב-calendar.ics.
sync-google-youre-not-a-guest-of-this-event = Google אינו מציג אתכם כאורחים באירוע הזה.
sync-google-photo-too-large = התמונה של איש הקשר הזה גדולה מדי לשליחה ל-Google. השתמשו בקטנה יותר.
sync-google-photo-unreadable = התמונה של איש הקשר הזה אינה תמונה ש-Picacho יכול לקרוא, ולכן היא לא נשלחת ל-Google.
sync-proton-pim-proton-answered = Proton השיב { $status } (קוד { $code }): { $message }
sync-proton-pim-this-contact-couldnt-be-read-whole = חלק מאיש הקשר הזה ב-Proton לא ניתן היה לקרוא או לאמת כאן, ולכן הוא לא משתנה כאן: שמירתו הייתה מאבדת את החלק הזה. ערכו אותו ב-Proton Mail.
sync-proton-pim-proton-didnt-take-the-contact = Proton לא קיבל את איש הקשר: { $message }
sync-proton-pim-proton-didnt-take-the-event = Proton לא קיבל את האירוע: { $message }
sync-proton-pim-this-calendars-keys-couldnt-be = לא ניתן היה לפתוח את המפתחות של היומן הזה.
sync-proton-pim-this-proton-calendar-is-read-only = יומן Proton הזה הוא לקריאה בלבד.
sync-proton-pim-proton-didnt-delete-the-contact = Proton לא מחק את איש הקשר.

sync-proton-calendar-not-a-proton-id = Proton השיב עם מזהה ש-Picacho אינו מקבל.
sync-proton-calendar-name-too-long = שם יומן Proton יכול להיות עד { $most } תווים.
sync-proton-calendar-no-address-for-a-calendar = בחשבון Proton הזה אין כתובת שיכול להיות לה יומן.
sync-proton-calendar-not-an-address = Proton אינו מקבל את { $email } ככתובת של אורח.
sync-proton-calendar-too-many-guests = באירוע ב-Proton Calendar יכולים להיות { $most } אורחים לכל היותר.
sync-proton-calendar-uid-unusable = אי אפשר לשמור את המזהה של האירוע הזה ב-Proton Calendar.
sync-proton-calendar-not-an-answer = Proton Calendar מקבל אישור, אולי ודחייה בתור תשובות.
sync-proton-calendar-not-a-guest = Proton Calendar אינו מציג אתכם כאורחים באירוע הזה.

sync-proton-aliases-this-sign-in-has-no-pass-access = Proton לא נתן לכניסה של Picacho גישה ל-Proton Pass, שבו Proton שומר את הכינויים שלו (חסר: { $missing }).
sync-proton-aliases-pass-has-an-extra-password = Proton סירב ל-Proton Pass עבור המפגש הזה (קוד 9108): הוא דורש את הסיסמה הנוספת של Pass של החשבון (הזינו אותה עם חשבון Proton בהגדרות ← העברה), או, בלעדיה, רישום ש-Proton נותן לו גישה ל-Pass.
sync-proton-aliases-the-pass-extra-password-is-wrong = Proton לא קיבל את הסיסמה הנוספת של Proton Pass.
sync-proton-aliases-pass-is-locked = Proton Pass נעול בקוד PIN עבור המפגש הזה. בטלו את הנעילה ב-Proton Pass, ואז נסו שוב.
sync-proton-aliases-this-registration-has-no-pass-access = Proton לא נותן למפגש ש-Picacho משתמש בו עבור Proton Pass ({ $app }) גישה ל-Pass, ואין בחשבון סיסמה נוספת של Pass שהייתה נותנת. ההיקפים שלו: { $scopes }.
sync-proton-aliases-sign-in-to-proton-pass = היכנסו ל-Proton Pass כדי לנהל את הכינויים האלה.
sync-proton-aliases-proton-ended-the-pass-session = Proton סיים את מפגש Proton Pass. היכנסו שוב ל-Proton Pass כדי לנהל את הכינויים האלה.
sync-proton-aliases-addresses-dont-have-that = { $email } היא אחת מכתובות Proton של החשבון עצמו, שאין להן את זה; רק לכינויים של Proton Pass יש.
sync-proton-aliases-proton-doesnt-let-this-account-delete-addresses = Proton אינו מאפשר לחשבון הזה למחוק כתובות. כבו אותה במקום זאת.
sync-proton-aliases-not-a-proton-alias = { $email } אינה אחד מהכינויים של חשבון Proton הזה.
sync-proton-aliases-not-a-proton-contact = איש הקשר הזה אינו אחד מאנשי הקשר של כינוי Proton.
sync-proton-aliases-not-a-proton-mailbox = זו אינה אחת מתיבות הדואר של כינויי Proton.
sync-proton-aliases-a-pass-key-wouldnt-open = לא ניתן היה לפתוח מפתח של Proton Pass עם המפתחות של החשבון הזה.
sync-proton-aliases-proton-wont-make-more-aliases = Proton לא ייצור עוד כינויים במסלול הזה.
sync-proton-aliases-proton-no-longer-offers-that-domain = Proton כבר אינו מציע את הדומיין הזה. בחרו אחר.
sync-proton-aliases-proton-has-no-mailbox-to-forward = ל-Proton אין תיבת דואר שאליה אפשר להעביר את הכינוי.
sync-proton-aliases-the-new-alias-was-made-but = הכינוי החדש נוצר, אבל לא ניתן היה לקרוא את התשובה של Proton. רעננו כדי לראות אותו.
sync-proton-aliases-proton-didnt-give-a-reverse-alias = Proton לא נתן כתובת לכתיבה אל { $contact }.
sync-sieve-smaller-than-kb = קטן מ (KB)
sync-sieve-has-attachments = יש קבצים מצורפים

sync-dav-the-server-didnt-add-it = השרת לא הוסיף אותו.
sync-dav-the-server-didnt-say-where-it = השרת לא אמר היכן הניח אותו.
sync-dav-that-name-cant-be-used = אי אפשר להשתמש בשם הזה.
sync-dav-the-server-didnt-change-the-binding = השרת לא העביר או קישר אותו.
sync-dav-that-would-put-a-collection-inside = זה היה מכניס אוסף לתוך עצמו.
sync-dav-something-already-has-that-name = משהו שם כבר נושא את השם הזה.

sync-dav-acl-that-conflicts-with-access-the = זה סותר גישה שהשרת קובע כקבועה.
sync-dav-acl-the-server-only-takes-simpler = השרת מקבל רק שיתוף פשוט מזה.
sync-dav-acl-the-server-doesnt-offer-that = השרת אינו מציע סוג גישה כזה.
sync-dav-acl-the-server-doesnt-know-that = השרת אינו מכיר את האדם הזה.
sync-dav-acl-the-server-requires-an-entry = השרת דורש גישה שהוא שומר לעצמו.
sync-dav-acl-the-server-didnt-change-who = השרת לא שינה למי יש גישה.

sync-jcal-the-data-is-malformed = נתוני היומן או איש הקשר פגומים.

sync-tzdist-the-answer-is-too-large = התשובה של שירות אזורי הזמן גדולה מדי.
sync-tzdist-the-address-isnt-valid = כתובת שירות אזורי הזמן אינה תקינה.
sync-tzdist-the-address-must-start-with-https = כתובת שירות אזורי הזמן חייבת להתחיל ב-https://.
sync-tzdist-the-service-pointed-elsewhere = שירות אזורי הזמן הצביע לאתר אחר.
sync-tzdist-couldnt-reach-the-time-zone-service = לא ניתן היה להגיע לשירות אזורי הזמן.
sync-tzdist-the-service-doesnt-have-that-zone = לשירות אזורי הזמן אין את אזור הזמן הזה.
sync-tzdist-the-service-answered = שירות אזורי הזמן השיב { $status }.
sync-tzdist-the-services-answer-couldnt-be-read = לא ניתן היה לקרוא את התשובה של שירות אזורי הזמן.
sync-tzdist-the-service-doesnt-offer-time-zones = שירות אזורי הזמן אינו מציע אזורי זמן.

sync-caldav-share-type-a-name-or-address = הקלידו שם או כתובת.
sync-caldav-share-the-server-didnt-keep-your-hours = שרת היומן לא שמר את שעות העבודה שלכם.

sync-ical-participants = משתתפים
sync-ical-places = מקומות
sync-ical-resources = משאבים
sync-ical-links = קישורים
sync-ical-about = אודות

sync-ical-in-the-calendar =
    { $calendar ->
        [hebrew] בלוח השנה העברי
        [chinese] בלוח השנה הסיני
        [dangi] בלוח השנה הקוריאני
        [ethiopic] בלוח השנה האתיופי
        [ethioaa] בלוח השנה האתיופי
        [coptic] בלוח השנה הקופטי
        [persian] בלוח השנה הפרסי
        [indian] בלוח השנה הלאומי ההודי
        [buddhist] בלוח השנה הבודהיסטי
        [japanese] בלוח השנה היפני
        [roc] בלוח השנה של מינגו
        [julian] בלוח השנה היוליאני
    [islamic] בלוח השנה האסלאמי
    [islamic-civil] בלוח השנה האסלאמי
    [islamic-tbla] בלוח השנה האסלאמי
    [islamic-rgsa] בלוח השנה האסלאמי
    [islamic-umalqura] בלוח השנה האסלאמי (אום אל-קורא)
       *[other] בלוח השנה { $calendar }
    }
sync-caldav-this-calendar-cant-repeat-events-in = היומן הזה אינו יכול לחזור על אירועים לפי לוח השנה { $calendar }.

sync-webpush-the-push-message-is-malformed = הודעת דחיפה מהשרת פגומה.
sync-webpush-the-push-message-couldnt-be-decrypted = לא ניתן היה לפענח הודעת דחיפה מהשרת.
sync-jmap-push-the-push-address-isnt-valid = כתובת הדחיפה אינה כתובת https:// תקינה.
sync-jmap-push-the-server-refused-the-subscription = שרת ה-JMAP סירב למנוי הדחיפה: { $reason }

sync-imap-extra-that-filter-name-cant-be-used = אי אפשר להשתמש בשם הזה.
sync-imap-extra-the-server-didnt-sign-out = שרת ה-IMAP לא ביצע יציאה.
sync-imap-extra-the-server-wont-run-scripts-for = השרת לא יריץ מסננים עבור התיקייה הזו.
sync-imap-this-accounts-mail-is-on = הדואר של החשבון הזה נמצא ב-{ $host }. שנו את השרת הנכנס אליו.
sync-imap-that-folder-is-kept-on-another = התיקייה הזו נשמרת בשרת אחר.

sync-smtp-thats-not-a-domain-name = זה אינו שם דומיין.
sync-smtp-the-server-cant-start-delivering-queued = אי אפשר לבקש מ-{ $host } למסור דואר שממתין (אין ETRN).
sync-smtp-the-server-refused-to-deliver-queued = השרת סירב למסור את הדואר שממתין: { $explained }
sync-smtp-odmr-doesnt-relay-mail-on-demand = { $host } אינו מעביר דואר לפי דרישה (אין ATRN).
sync-smtp-odmr-the-relay-refused = הרילאי סירב למסור את הדואר: { $explained }
sync-smtp-odmr-the-relay-closed-the-connection = הרילאי סגר את החיבור.
sync-smtp-odmr-a-relayed-message-is-too-large = הודעה שהועברה ברילאי גדולה מדי.
sync-smtp-odmr-the-relay-sent-too-many-messages = הרילאי שלח יותר מדי הודעות בבת אחת.
sync-ical-related-to = קשור אל
sync-ical-related = { $kind } { $target }
sync-ical-related-with-gap = { $kind } { $target } ({ $minutes } דקות)
sync-ical-groups = קבוצות
sync-ical-data = נתונים

sync-smtp-mtqp-not-a-tracking-server = השרת לא השיב כשרת מעקב אחר הודעות.
sync-smtp-mtqp-the-server-closed-the-connection = שרת המעקב סגר את החיבור.
sync-smtp-mtqp-the-answer-is-too-long = התשובה של שרת המעקב ארוכה מדי.

sync-smtp-mtqp-refused = { $host } סירב לעקוב אחר דואר: { $explained }
sync-smtp-mtqp-wouldnt-say = { $host } לא אמר מה עלה בגורל ההודעה: { $explained }
sync-smtp-mtqp-data-before-encryption = { $host } שלח נתונים לפני שההצפנה התחילה.
sync-smtp-mtqp-couldnt-find = לא ניתן היה למצוא את שרת המעקב { $host }.

sync-smtp-mtqp-couldnt-connect = לא ניתן להתחבר לשרת המעקב { $host }: { $error }
sync-smtp-mtqp-not-tracked = ההודעה הזו לא נשלחה עם מעקב.
sync-ldap-the-directory-sent-an-answer = הספרייה שלחה תשובה שלא ניתן היה לקרוא.
sync-ldap-an-answer-from-the-directory-was-too-large = תשובה מהספרייה הייתה גדולה מדי לקריאה.

sync-ldap-isnt-a-search-filter = “{ $filter }” אינו מסנן חיפוש, כמו (objectClass=person).

sync-ldap-isnt-an-ldap-address = “{ $url }” אינה כתובת ספרייה, כמו ldaps://ldap.example.com/dc=example,dc=com.

sync-ldap-the-address-asks-for-an-extension = כתובת הספרייה דורשת את ההרחבה { $name }, ש-Picacho אינו תומך בה.
sync-ldap-the-directory-didnt-accept-the-user = הספרייה לא קיבלה את שם המשתמש או הסיסמה.
sync-ldap-the-directory-wants-a-stronger-sign = הספרייה דורשת כניסה חזקה יותר מסיסמה בחיבור הזה.

sync-ldap-the-directory-has-no-entry = בספרייה אין רשומה { $base }. בדקו את ה-base DN בכתובת שלה.
sync-ldap-the-directory-doesnt-let-this-user = הספרייה אינה מאפשרת למשתמש הזה לקרוא את האנשים שלה.

sync-ldap-the-directory-sent-picacho-to-another = הספרייה הפנתה את Picacho לשרת אחר ({ $to }). השתמשו במקום זאת בכתובת של אותו שרת.

sync-ldap-the-directory-is-busy-or-unavailable = הספרייה עסוקה או לא זמינה: { $message }

sync-ldap-the-directory-answered = הספרייה השיבה עם שגיאה { $code }: { $message }

sync-ldap-the-directory-closed-the-connection = הספרייה סגרה את החיבור. { $message }

sync-ldap-couldnt-connect-securely-to-the-directory = לא ניתן להתחבר באופן מאובטח לספרייה: { $error }

sync-ldap-a-client-certificate-needs-tls = כניסה עם תעודת לקוח דורשת חיבור מוצפן: כתובת ldaps://, או ספרייה שמציעה StartTLS.
sync-ldap-the-directory-doesnt-offer-starttls = הספרייה אינה מציעה StartTLS, ולכן אי אפשר להצפין את החיבור שלה. השתמשו בכתובת ldaps:// אם יש לה כזו. { $message }
sync-ldap-sign-in-with-both-a-user-and = תנו גם משתמש (DN, או user@domain עבור Active Directory) וגם סיסמה, או אף אחד מהם כדי לקרוא את הספרייה בלי כניסה.
sync-ldap-the-directory-didnt-say-where-its = הספרייה לא אמרה היכן האנשים שלה. הוסיפו base DN לכתובת שלה, כמו ldaps://ldap.example.com/dc=example,dc=com.
sync-ldap-type-part-of-a-name-or-address = הקלידו חלק משם או מכתובת כדי לחפש בספרייה.
sync-ldap-no-directory-server-was-found = לא נמצא שרת ספרייה.
sync-ldap-name-the-directorys-server-or-its = ציינו את השרת של הספרייה (ldaps://ldap.example.com), או תנו base DN עם הדומיין שלה (ldap:///dc=example,dc=com) או היכנסו כ-user@domain כדי שאפשר יהיה למצוא אותה.
sync-ldap-the-current-password-is-wrong = הסיסמה הנוכחית שגויה.
sync-ldap-the-directory-refused-the-new-password = { $said ->
        [nothing] הספרייה דחתה את הסיסמה החדשה.
       *[why] הספרייה דחתה את הסיסמה החדשה: { $message }
    }
sync-ldap-the-directory-doesnt-let-you-change = הספרייה אינה מאפשרת לכם לשנות את הסיסמה הזו.
sync-ldap-changing-the-password-needs-encryption = אפשר לשנות את הסיסמה רק בחיבור מוצפן.
sync-ldap-the-directory-doesnt-change-passwords = הספרייה אינה מציעה שינוי סיסמאות.
sync-ldap-the-directory-didnt-say-whether-the-password = הספרייה לא אמרה אם הסיסמה שונתה. אם הישנה מפסיקה לעבוד, השתמשו בחדשה.
sync-ldap-write-a-new-password = כתבו סיסמה חדשה.

sync-google-share-not-someone-to-share-with = זה אינו מישהו לשתף איתו: הקלידו את הכתובת שלו.
sync-google-share-its-yours-already = הוא כבר שלכם; שתפו אותו עם מישהו אחר.

sync-google-share-anyone = כל אחד (ציבורי)

sync-google-share-everyone-at = כולם ב-{ $domain }
sync-google-share-contacts-arent-delegated = Google אינו מאפשר לחשבון הזה להאציל את אנשי הקשר שלו: Google Workspace מאפשר זאת רק לחשבונות שהמנהלים שלו מתירים, וחשבונות Google אחרים אינם יכולים.
sync-graph-share-exchange-doesnt-allow-that-access = Exchange אינו מאפשר להם את הגישה הזו.
sync-graph-share-your-organization = הארגון שלכם
sync-graph-share-its-yours-already = הוא כבר שלכם; שתפו אותו עם מישהו אחר.
sync-graph-share-not-an-address = הקלידו את הכתובת של האדם לשיתוף.
sync-ews-share-only-calendars-have-free-busy = רק יומנים משותפים כפנוי/עסוק; שתפו את זה לקריאה, או לקריאה וכתיבה.
sync-ews-share-no-such-folder = Exchange לא מצא את התיקייה הזו.
sync-ews-share-this-folder-isnt-shared = רק יומנים ותיקיות אנשי קשר משותפים מכאן.

sync-ews-share-too-many-entries = התיקייה הזו משותפת עם יותר מ-{ $most } אנשים וקבוצות; שנו את השיתוף שלה ב-Outlook.
sync-ews-share-an-entry-names-no-one = Exchange פירט מישהו שהתיקייה הזו משותפת איתו בלי לומר מי, ולכן השיתוף שלה אינו משתנה כאן; שנו אותו ב-Outlook.
sync-ews-share-everyone-in-your-organization = כולם בארגון שלכם
sync-ews-share-people-outside-your-organization = אנשים מחוץ לארגון שלכם
sync-ews-share-its-yours-already = הוא כבר שלכם; שתפו אותו עם מישהו אחר.
sync-ews-share-not-an-address = הקלידו את הכתובת של האדם לשיתוף.
sync-oauth-dropbox-port-busy = אפליקציה אחרת משתמשת ביציאה { $port }, שאליה Dropbox מחזיר את הכניסה. סגרו אותה ונסו שוב.
sync-oauth-dropbox-not-registered = לגרסה הזו של Picacho אין מפתח אפליקציה של Dropbox (PICACHO_DROPBOX_APP_KEY בהגדרות ← מפתחים ← Config).
sync-proton-drive-no-access = Proton לא נותן למפגש ש-Picacho נכנס איתו ({ $app }) גישה ל-Proton Drive. ההיקפים שלו: { $scopes }.

# src/sync/fido_secret.rs: security keys' hmac-secret.

fido-secret-this-security-key-isnt-set-up = מפתח האבטחה הזה לא הוגדר לכך. השתמשו במפתח אחר, או הגדירו את המפתח הזה בהגדרות ← פרטיות.

fido-secret-this-security-key-has-no-hmac-secret = מפתח האבטחה הזה לא יכול לשמור סוד בשביל Picacho (חסרה לו ההרחבה hmac-secret של FIDO2). לרוב מפתחות FIDO2 היא קיימת; למפתחות U2F ישנים בלבד – לא.

fido-secret-this-security-key-no-longer-verifies = מפתח האבטחה הזה הוגדר עם קוד ה-PIN שלו, אבל עכשיו אין לו (האם אופס?). הגדירו לו שוב PIN, או השתמשו במפתח אחר.

fido-secret-the-security-key-didnt-answer = מפתח האבטחה לא ענה. נסו שוב.

sync-smtp-the-plus-address-tag-isnt-valid = „{ $tag }” לא יכולה להיות תגית של כתובת פלוס: יש להשתמש באותיות, ספרות, „-”, „_” או „.”, עד 40, בכתובת שאין בה „+”.

sync-dav-server-collections-made-elsewhere = יומנים, רשימות משימות, מחברות ופנקסי כתובות נוצרים ב-Picacho או בחשבון שלהם.
sync-dav-server-collections-deleted-elsewhere = יומנים, רשימות משימות, מחברות ופנקסי כתובות נמחקים ב-Picacho או בחשבון שלהם.
sync-dav-server-read-only = האוסף הזה לקריאה בלבד עבור האפליקציה הזו.
sync-dav-server-utf8 = פריטים נשלחים כטקסט UTF-8.
sync-dav-server-wrong-kind = זה לא פריט מהסוג של האוסף הזה.
sync-dav-server-report-of-collection = דוחות מבקשים מיומן או מפנקס כתובות.
sync-dav-server-report-not-offered = הדוח הזה לא זמין.
sync-dav-server-this-device-only = רק אפליקציות במכשיר הזה יכולות להתחבר.
sync-dav-server-no-web-pages = דפי אינטרנט לא יכולים להתחבר.
sync-dav-server-sign-in = התחברו עם שם המשתמש וסיסמת האפליקציה ש-Picacho נתן לאפליקציה הזו.
sync-dav-server-too-large = זה גדול מדי.
sync-dav-server-wrong-password = זו לא סיסמת אפליקציה ש-Picacho נתן, או שהיא בוטלה.
sync-dav-server-not-answered = לא ניתן היה לענות לבקשה.

sync-tuta-tuta-ended-this-session-sign-in = Tuta סיימה את ההפעלה הזו. יש להתחבר שוב.
sync-tuta-couldnt-reach-tuta = לא ניתן להגיע ל-Tuta: { $why }
sync-tuta-tuta-doesnt-accept-this-version = Tuta לא מקבלת את הגרסה הזו של Picacho. יש לעדכן את Picacho.
sync-tuta-tuta-says-this-account-cant = לפי Tuta, אי אפשר להשתמש בחשבון הזה כרגע.
sync-tuta-tuta-didnt-accept-that-email = Tuta לא קיבלה את כתובת הדוא״ל והסיסמה האלה.
sync-tuta-this-sign-in-has-ended = ההתחברות הזו הסתיימה. יש להתחיל מחדש.
sync-tuta-enter-the-code-from-your = יש להזין את הקוד מאפליקציית האימות.
sync-tuta-tuta-didnt-accept-that-code = Tuta לא קיבלה את הקוד הזה. יש להזין את הקוד הנוכחי.
sync-tuta-this-tuta-account-has-no = לחשבון Tuta הזה אין תיבת דואר.
sync-tuta-that-folder-no-longer-exists = התיקייה הזו כבר לא קיימת ב-Tuta.
sync-tuta-that-attachment-is-no-longer = הקובץ המצורף הזה כבר לא נמצא ב-Tuta.
sync-tuta-the-message-couldnt-be-read = לא ניתן לקרוא את ההודעה.
sync-tuta-isnt-one-of-this-tuta = { $from } אינה אחת מהכתובות של חשבון Tuta הזה.
sync-tuta-these-addresses-dont-exist = הכתובות האלה לא קיימות: { $addresses }
sync-tuta-this-message-is-no-longer = ההודעה הזו כבר לא נמצאת ב-Tuta.

sync-proton-unavailable = בעותק הזה של Picacho אין רישום אפליקציה של Proton, ולכן Proton Mail מתחבר רק דרך Proton Mail Bridge. אפשר להוסיף רישום בהגדרות ← מפתחים.
sync-tuta-unavailable = בעותק הזה של Picacho אין גרסת לקוח של Tuta, ולכן אי אפשר להוסיף את Tuta Mail. אפשר להגדיר אותה בהגדרות ← מפתחים.

sync-tuta-the-contact-couldnt-be-read = לא ניתן לקרוא את איש הקשר.
sync-tuta-that-calendar-no-longer-exists = לוח השנה הזה כבר לא קיים ב-Tuta.
sync-tuta-the-event-couldnt-be-read = לא ניתן לקרוא את האירוע.

sync-tuta-only-shares-with-tuta-users = { $address } אינה כתובת Tuta. ‏Tuta משתפת לוחות שנה רק עם משתמשי Tuta.

sync-fido-use-a-security-key-here = השתמשו כאן במפתח אבטחה.

sync-ical-travel-time = זמן נסיעה

sync-ical-travel-minutes = { $minutes } דק׳

sync-ical-location-reminders = תזכורות במקום

sync-ical-on-arriving = בהגעה ל-{ $places }

sync-ical-on-leaving = ביציאה מ-{ $places }

sync-ical-on-connecting = בהתחברות לרכב

sync-ical-on-disconnecting = ביציאה מהרכב

sync-ical-reminder = תזכורת

sync-ical-formatted-notes = הערות מעוצבות

sync-ical-not-a-description = הכתובת הזו לא מספקת תיאור להצגה.

sync-imap-preauth-before-starttls = שרת ה-IMAP דילג על STARTTLS ‏(PREAUTH), ולכן Picacho סגרה את החיבור הלא מוצפן

sync-imap-context-no-result = שרת ה-IMAP לא שלח תוצאה לחיפוש שהוא שומר מעודכן

sync-imap-context-invalid-update = עדכון חיפוש IMAP לא תקין

sync-jmap-this-server-cant-sort-mail-so = השרת הזה לא יכול למיין דואר בדרך הזו.

sync-jmap-this-folder-is-no-longer-on = התיקייה הזו כבר לא בשרת.

sync-jmap-this-jmap-server-doesnt-share-folders = שרת ה-JMAP הזה לא משתף תיקיות: אין לו ספריית אנשים.

sync-jmap-the-server-didnt-share-the-folder = השרת לא שיתף את התיקייה: { $error }

sync-jmap-this-jmap-server-takes-no-uploads = שרת ה-JMAP הזה לא מקבל העלאות.

sync-jmap-this-jmap-server-offers-no-downloads = שרת ה-JMAP הזה לא מציע הורדות.

sync-jmap-this-jmap-server-keeps-no-files = שרת ה-JMAP הזה לא שומר קבצים.

sync-jmap-the-server-didnt-keep-the-file = השרת לא שמר את הקובץ: { $error }

sync-jmap-the-server-has-no-place-for-files = בשרת אין תיקייה ש-Picacho רשאית לשים בה קבצים.

sync-jmap-the-file-is-too-large-to-attach = הקובץ גדול מכדי לצרף אותו.

sync-jmap-this-jmap-server-doesnt-snooze = שרת ה-JMAP הזה לא מנדנד דואר בעצמו.

sync-jmap-the-server-didnt-snooze = השרת לא נדנד את ההודעה: { $error }

sync-jmap-it-changed-on-the-server-meanwhile = זה השתנה בשרת בינתיים. הסתכלו עליו שוב ונסו פעם נוספת.

sync-jscal-task-lists-have-no-free-busy = רשימות משימות משותפות לקריאה, או לקריאה וכתיבה; פנוי/עסוק שייך ליומן.

sync-jscal-enter-an-email-address = הזינו כתובת אימייל.

sync-jscal-the-server-didnt-add-the-invitation-address = השרת לא הוסיף את הכתובת: { $error }

sync-jscal-the-server-didnt-change-the-invitation-address = השרת לא שינה את הכתובת: { $error }

sync-jscal-the-server-didnt-remove-the-invitation-address = השרת לא הסיר את הכתובת: { $error }

sync-jscal-a-shared-calendar-cant-be-the-default = יומן ששותף איתכם לא יכול להיות יומן ברירת המחדל שלכם בשרת.

sync-jscal-the-server-didnt-keep-the-default = השרת לא שמר את ברירת המחדל: { $error }

sync-oauth-dav-the-servers-sign-in-settings-must-be-https = את הגדרות הכניסה של השרת חייבים לקרוא דרך https.

sync-oauth-dav-the-servers-sign-in-settings-are-for-another = הגדרות הכניסה של השרת שייכות לשרת אחר.

sync-oauth-dav-the-server-doesnt-take-tokens-picacho-sends = השרת לא מקבל אסימוני כניסה כפי ש-Picacho שולחת אותם.

sync-oauth-dav-doesnt-offer-browser-sign-in = { $host } לא מציע כניסה דרך הדפדפן. השתמשו בסיסמה במקום.

sync-oauth-dav-doesnt-let-apps-register = הכניסה של השרת לא מאפשרת לאפליקציות להירשם. הזינו את מזהה הלקוח שהמנהל שלו נתן עבור Picacho, או השתמשו בסיסמה.

sync-oauth-dav-sign-in-to-the-server-again = הכניסה שלכם פגה. היכנסו לשרת שוב.

sync-proton-kt-data-old = נתוני Key Transparency בגרסה הזו הם מ-{ $date }, ישנים מדי לבדיקה. עדכנו את Picacho.

sync-proton-kt-recipient-failed = { $count ->
    [one] לא נשלח: Key Transparency לא הצליחה לאמת את המפתחות ש-Proton נתנה עבור { $address } ({ $why }).
   *[other] לא נשלח: Key Transparency לא הצליחה לאמת את המפתחות ש-Proton נתנה עבור { $address } ועוד { $count } ({ $why }).
}

sync-proton-pin-mismatch = { $host } ענה עם תעודה שאינה של Proton, ולכן Picacho לא התחברה. ייתכן שמשהו ברשת הזו קורא את החיבורים שלכם. ({ $why })

sync-sasl-no-sign-in-can-act-as = { $host } לא מציע שיטת כניסה שיכולה לפעול בשם { $name }.

sync-proton-calendar-not-a-repeat = האירוע הזה לא חוזר באותו זמן.

sync-proton-share-not-an-address = { $address } אינה כתובת אימייל.

sync-proton-share-purpose-too-long = הגבילו את התווית ל-{ $most } תווים.

sync-proton-share-only-your-own = אפשר לשתף או ליצור קישורים רק ליומני ה-Proton שלכם.

sync-proton-share-not-with-yourself = זו אחת הכתובות שלכם.

sync-proton-share-too-many = אפשר לשתף יומן Proton עם עד { $most } אנשים.

sync-proton-share-not-a-proton-user = { $address } אינו משתמש Proton. יומני Proton משותפים רק עם משתמשי Proton.

sync-proton-share-too-many-links = ליומן Proton יכולים להיות עד { $most } קישורים.

sync-proton-share-invitation-gone = ההזמנה הזו כבר לא קיימת.

sync-proton-share-not-your-address = היומן הזה שותף עם כתובת שאינה של החשבון הזה.

sync-proton-share-not-verified = החתימה של ההזמנה לא תואמת למפתח המוצמד עבור { $from }, ולכן היא לא התקבלה.

sync-proton-meet-not-made = Proton Meet לא יצרה את הפגישה.

sync-proton-busy-bad-range = פרק הזמן שנשאל עליו מסתיים לפני שהוא מתחיל.

sync-proton-group-needs-a-name = תנו שם לקבוצה.

sync-proton-group-name-too-long = הגבילו את שם הקבוצה ל-{ $most } תווים.

sync-proton-group-not-a-contact = Proton שומרת קבוצות בנפרד מאנשי קשר. צרו איש קשר חדש עבור הקבוצה.

sync-proton-group-gone = ל-Proton אין יותר את הקבוצה הזו. קראו שוב את אנשי הקשר שלכם.

sync-proton-group-exists = כבר יש קבוצה בשם { $name }.

sync-proton-group-only-proton-contacts = בקבוצת Proton יכולים להיות רק אנשי הקשר שלכם ב-Proton.

sync-proton-group-not-changed = Proton לא שינתה את הקבוצה: { $message }

sync-ical-numbered-month = { $leap ->
    [yes] חודש מעובר { $month }
   *[no] חודש { $month }
}

sync-ical-skip = { $skip ->
    [backward] (מוקדם יותר כשהתאריך לא קיים)
   *[forward] (מאוחר יותר כשהתאריך לא קיים)
}

sync-dav-server-not-kept = מאפיינים לא נשמרים כאן.

sync-dav-server-gone = הפריט הזה כבר לא קיים.

sync-dav-server-not-bound = אי אפשר לשים כאן פריטים ביותר מאוסף אחד.

sync-dav-server-sharing-off = אפליקציות לא רשאיות לשתף אוספים. הפעילו זאת בהגדרות של Picacho.

sync-dav-server-no-free-busy = כאן לא עונים על שאילתות של זמני פנוי ועסוק.

sync-dav-server-no-attachments = קבצים של פריטים לא נשמרים כאן.

sync-dav-server-items-only = רק פריטים מועתקים, מועברים ומקושרים. יומנים ופנקסי כתובות נשארים במקומם.

sync-tuta-no-security-key-picacho-can-use = אי אפשר להשתמש כאן באף אחד ממפתחות האבטחה של החשבון הזה. אשרו את הכניסה במכשיר אחר במקום.

sync-tuta-tuta-didnt-accept-that-security-key = Tuta לא קיבלה את מפתח האבטחה הזה.

sync-tuta-not-approved-in-time = הכניסה לא אושרה בזמן. נסו שוב.

sync-tuta-the-sign-in-was-declined = הכניסה נדחתה או שהסתיימה. התחילו שוב.

sync-tuta-shared-folder-fixed = אי אפשר לשנות שם או למחוק את התיקיות של תיבת דואר משותפת.

sync-tuta-too-many-rules = Tuta שומרת עד { $most } כללי תיבת דואר נכנס.

sync-tuta-cant-leave-own-calendar = היומן הזה שלכם. מחקו אותו במקום.

sync-tuta-list-not-an-address = { $address } אינה כתובת אימייל.

sync-tuta-list-too-long = רשימת אנשי קשר מכילה עד { $most } כתובות.

sync-tuta-list-name-it = תנו שם לרשימת אנשי הקשר.

sync-tuta-list-gone = רשימת אנשי הקשר הזו כבר לא קיימת.

sync-tuta-list-read-only = רשימת אנשי הקשר הזו שותפה איתכם לקריאה בלבד.

sync-tuta-template-name-it = תנו לזה כותרת.

sync-tuta-template-too-long = ארוך מדי מכדי להישמר ב-Tuta.

sync-tuta-template-tag = הקיצור לא יכול להכיל רווחים ואורכו עד 64 תווים.

sync-tuta-template-language = השתמשו בקוד שפה כמו en או de, פעם אחת לכל אחד.

sync-tuta-template-write-it = כתבו קודם את הטקסט שלו.

sync-tuta-template-gone = זה כבר לא קיים ב-Tuta.

sync-tuta-template-group-gone = קבוצת התבניות הזו כבר לא קיימת.

sync-tuta-template-read-only = קבוצת התבניות הזו שותפה איתכם לקריאה בלבד.

sync-tuta-template-not-yours-to-share = רק הבעלים של קבוצת התבניות הזו, או מי שהם מרשים לו, יכולים לשתף אותה.

sync-proton-address-invalid = זו לא כתובת תקינה.

sync-proton-already-sent = Proton כבר שלחה את ההודעה הזו.

sync-proton-color-invalid = בחרו צבע כמו #3366ff.

sync-proton-domain-invalid = זה לא שם דומיין תקין.

sync-proton-eo-too-large = ההודעה המוגנת בסיסמה הזו גדולה מדי מכדי להיפתח כאן.

sync-proton-eo-unreadable = לא ניתן היה לקרוא את ההודעה המוגנת בסיסמה הזו.

sync-proton-expiration-too-soon = בחרו תפוגה שלפחות 15 דקות מעכשיו.

sync-proton-hint-too-long = הגבילו את רמז הסיסמה לפחות מ-{ $most } תווים.

sync-proton-import-host-invalid = זה לא שם שרת תקין.

sync-proton-import-refused = Proton לא התחילה את הייבוא.

sync-proton-no-such-recipient = { $address } לא קיימת.

sync-proton-password-too-short = השתמשו בסיסמה של לפחות { $least } תווים.

sync-proton-reply-too-long = המענה האוטומטי ארוך מדי.

sync-proton-schedule-in-the-past = בחרו זמן עתידי.

sync-proton-signature-too-long = החתימה ארוכה מדי.

sync-proton-undo-too-late = מאוחר מדי לביטול: ההודעה נשלחה.

sync-proton-wrong-password = סיסמה שגויה.

sync-proton-eo-reply-empty = קודם כתבו תשובה.

sync-proton-eo-reply-too-long = התשובה הזו ארוכה מדי.

sync-proton-eo-too-many-replies = Proton לא מקבלת עוד תשובות להודעה הזו.

sync-proton-sieve-problem = שורה { $line }, עמודה { $column }: { $message }

sync-proton-security-needs-password = Proton דורשת את הסיסמה שלכם בשביל זה. הקלידו אותה בשדה הסיסמה ונסו שוב.

sync-proton-security-wrong-password = Proton לא קיבלה את הסיסמה הזו.

sync-proton-security-needs-code = Proton דורשת את הקוד מאפליקציית האימות בשביל זה. הקלידו אותו ליד הסיסמה ונסו שוב.

sync-proton-security-no-such-level = זו לא הגדרה של יומן הכניסות.

sync-proton-security-not-this-session = זו ההפעלה של Picacho עצמה. הסירו את החשבון כדי לסיים אותה.

sync-proton-security-no-such-session = ההפעלה הזו כבר לא קיימת.

sync-proton-security-no-such-address = הכתובת הזו כבר לא שייכת לחשבון הזה.

sync-proton-security-key-not-usable = Picacho לא יכולה להשתמש במפתח הזה. שחררו קודם את הנעילה שלו בהגדרות של Proton.

sync-proton-security-compromised-not-primary = מפתח שסומן כנפרץ לא יכול להיות המפתח הראשי.

sync-proton-security-primary-stays = אי אפשר לסמן או למחוק את המפתח הראשי. הפכו קודם מפתח אחר לראשי.

sync-proton-security-not-a-private-key = הדביקו מפתח פרטי של OpenPGP בפורמט armored.

sync-proton-security-key-passphrase-wrong = משפט הסיסמה הזה לא פותח את נעילת המפתח.

sync-proton-security-key-unreadable = לא ניתן היה לקרוא את המפתח: { $why }

sync-proton-security-encryption-fixed = Proton לא מאפשרת לשנות את ההצפנה של הכתובת הזו.

sync-proton-aliases-pass-has-no-pgp = לכינויים של Proton Pass אין הגדרת PGP: הדואר שלהם נשמר מוצפן בתיבת הדואר שלכם ב-Proton.

sync-proton-drive-no-such-item = הפריט הזה כבר לא ב-Proton Drive.

sync-proton-drive-bad-name = אי אפשר להשתמש בשם הזה ב-Proton Drive.

sync-proton-drive-not-a-file = אפשר להעלות רק קבצים.

sync-proton-drive-download-failed = ההורדה נכשלה.

sync-proton-drive-damaged = הקובץ הגיע פגום, ולכן לא נשמר.

sync-proton-pass-vault = כספת

sync-proton-pass-username = שם משתמש

sync-proton-pass-email = אימייל

sync-proton-pass-password = סיסמה

sync-proton-pass-passkeys = מפתחות גישה

sync-proton-pass-cardholder = בעל הכרטיס

sync-proton-pass-card-number = מספר כרטיס

sync-proton-pass-expires = תוקף

sync-proton-pass-security-code = קוד אבטחה

sync-proton-pass-pin = PIN

sync-proton-pass-full-name = שם מלא

sync-proton-pass-phone = טלפון

sync-proton-pass-birthdate = תאריך לידה

sync-proton-pass-organization = ארגון

sync-proton-pass-address = כתובת

sync-proton-pass-postal-code = מיקוד

sync-proton-pass-city = עיר

sync-proton-pass-region = מדינה או אזור

sync-proton-pass-country = מדינה

sync-proton-pass-company = חברה

sync-proton-pass-job-title = תפקיד

sync-proton-pass-website = אתר

sync-proton-pass-social-security = מספר ביטוח לאומי

sync-proton-pass-passport = מספר דרכון

sync-proton-pass-license = מספר רישיון

sync-proton-pass-public-key = מפתח ציבורי

sync-proton-pass-private-key = מפתח פרטי

sync-proton-pass-network = רשת

sync-proton-pass-alias = כינוי

sync-proton-pass-too-long = ארוך מדי לשמירה.

sync-proton-pass-needs-title = תנו לזה כותרת.

sync-proton-pass-no-such-item = הפריט הזה כבר לא ב-Proton Pass.

sync-proton-pass-change-in-pass = שנו את סוג הפריט הזה ב-Proton Pass.

sync-tuta-bad-calendar-address = זו לא כתובת יומן ש-Picacho יכולה לקרוא.

sync-tuta-calendar-name-too-long = תנו ליומן שם קצר יותר.

sync-tuta-too-many-reminders = יומן שומר עד 10 תזכורות ברירת מחדל.

sync-tuta-not-a-domain = { $domain } אינו שם דומיין.

sync-tuta-not-an-alias = { $local } לא יכול להתחיל כתובת. השתמשו באותיות, ספרות, נקודות, מקפים וקווים תחתונים.

sync-tuta-alias-not-available = { $address } לא זמינה.

sync-tuta-no-more-aliases = בתוכנית Tuta שלכם אין עוד כינויים.

sync-tuta-primary-stays = אי אפשר לכבות את הכתובת הראשית.

sync-tuta-name-too-long = השתמשו בשם קצר יותר.

sync-tuta-name-the-signature = תנו שם לחתימה.

sync-tuta-signature-too-long = החתימה הזו ארוכה מדי.

sync-tuta-choose-a-signature = בחרו חתימה לדואר חדש.

sync-tuta-bad-reminder = Tuta שומרת תזכורות בדקות שלמות לפני ההתחלה.

sync-tuta-password-too-short = השתמשו בסיסמה של לפחות { $least } תווים.

sync-tuta-password-too-long = הסיסמה הזו ארוכה מדי.

sync-tuta-recipient-keys-changed = לא נשלח דבר. המפתחות של הנמענים האלה השתנו מאז שבדקתם אותם: { $addresses }

sync-tuta-message-too-large = ההודעה הזו גדולה מדי עבור Tuta.

sync-tuta-too-many-failed-sends = יותר מדי שליחות נכשלו. נסו שוב מאוחר יותר.

sync-tuta-no-passwords-from-shared = תיבת דואר משותפת לא יכולה לשלוח דואר מוגן בסיסמה. הסירו את הסיסמה, או שלחו מהכתובת שלכם.

sync-tuta-too-late-to-take-back = מאוחר מדי: Tuta כבר שלחה אותה.

sync-tuta-wrong-external-password = Tuta לא קיבלה את הסיסמה הזו.

sync-tuta-link-outdated = הקישור הזה לא עדכני. פתחו את החדש ביותר שקיבלתם.

sync-tuta-not-a-protected-link = זה לא קישור להודעת Tuta מוגנת בסיסמה.

sync-tuta-reply-empty = קודם כתבו תשובה.

sync-tuta-reply-too-long = התשובה הזו ארוכה מדי.

sync-reply-too-many-files = תשובה נושאת לכל היותר { $most } קבצים.

sync-reply-files-too-large = הקבצים של תשובה מסתכמים לכל היותר ב-{ $most } MB.

sync-tuta-cant-reply-from-here = אי אפשר לענות להודעה הזו מתיבת ה-Tuta שלה.

sync-tuta-drive-none = לחשבון Tuta הזה אין Tuta Drive.

sync-tuta-drive-unreadable = לא ניתן היה לפענח את התיקיות של Tuta Drive.

sync-tuta-drive-link-gone = הקובץ הזה כבר לא משותף מ-Tuta Drive.

sync-tuta-drive-link-password-empty = הקלידו סיסמה לקישורים.

sync-tuta-drive-link-password-invalid = השתמשו בסיסמת קישור קצרה יותר, בלי טאבים או מעברי שורה.

sync-proton-kt-key-failed = Key Transparency לא הצליחה לאמת את המפתחות ש-Proton נתנה עבור { $address } ({ $why }).

sync-proton-drive-cant-move-there = אפשר להעביר פריטים רק לתיקייה אחרת באותו כונן.

sync-proton-pass-totp = סוד הקוד החד-פעמי

sync-proton-pass-bad-date = כתבו את התאריך בפורמט YYYY-MM-DD.

sync-proton-pass-bad-totp = זה לא סוד של קוד חד-פעמי ולא כתובת otpauth://.

sync-proton-pass-file-too-large = הקובץ הזה גדול מדי להורדה כאן.

sync-tuta-label-name = הקלידו שם תווית בלי „/”.

sync-tuta-not-a-label = זו תיקייה, לא תווית.

sync-tuta-label-exists = כבר יש תווית בשם { $name }.

sync-tuta-other-mailbox = אפשר להעביר תיקייה רק בתוך תיבת הדואר שלה.

sync-tuta-folder-holds-no-folders = התיקייה הזו לא יכולה להכיל תיקיות אחרות.

sync-tuta-unsubscribe-link = קישור ביטול ההרשמה הזה אינו קישור אינטרנט מאובטח.

sync-tuta-too-many-reported = דווחו על פחות הודעות בבת אחת.

sync-tuta-this-session = זו ההפעלה של Picacho עצמה. הסירו את החשבון כדי לסיים אותה.

sync-tuta-wrong-password = סיסמה שגויה.

sync-tuta-code-doesnt-match = הקוד לא תואם. בדקו את המפתח באפליקציה שלכם ונסו שוב.

sync-tuta-identity-key-not-made = Tuta לא שמרה את מפתח הזהות החדש. נסו שוב.

sync-tuta-not-an-address = הזינו כתובת אימייל אחת.

sync-tuta-fingerprint-changed = המפתח השתנה בזמן שהשוויתם אותו. חפשו אותו שוב.

sync-tuta-no-identity-key = ל-Tuta אין מפתח זהות עבור { $address }.

sync-caldav-journal-not-repeating = ההערה הזו לא חוזרת.

sync-dav-sharing-the-server-didnt-share-it = השרת לא שינה עם מי זה משותף.

sync-dav-sharing-invitation-gone = ההזמנה הזו כבר לא בשרת.

sync-dav-sharing-the-server-didnt-take-the-answer = השרת לא קיבל את התשובה שלכם.

sync-dav-sharing-invited = { $name } (הוזמן/ה)

sync-dav-sharing-declined = { $name } (דחה/תה)

sync-dav-sharing-unknown = { $name } (לא מוכר לשרת)

sync-dav-sharing-free-busy-isnt-shared-here = השרת הזה משתף יומנים לקריאה או לשינוי, לא לפנוי/עסוק בלבד.

sync-dav-push-the-push-couldnt-be-read = לא ניתן היה לקרוא את ה-push של שרת היומן.

sync-dav-push-the-server-didnt-subscribe = השרת לא נרשם ל-push.

sync-caldav-proxy-the-server-has-no-delegates = לשרת היומן הזה אין נציגים.

sync-caldav-proxy-not-your-own-delegate = אי אפשר להיות נציג של עצמכם.

sync-caldav-proxy-the-server-didnt-change-it = השרת לא שינה את הנציגים שלכם.

sync-dav-edit-that-collection-has-it-already = זה כבר שם.

sync-fido-the-key-made-an-odd-credential = לא ניתן היה לקרוא את התשובה של המפתח. נסו מפתח אחר.

sync-fido-the-key-made-a-credential-for-another-site = המפתח ענה עבור אתר אחר.

sync-fido-the-key-cant-make-the-kind-of = Tuta צריכה מפתח P-256, והמפתח הזה יצר סוג אחר.

sync-tuta-new-key-not-asked-for = Tuta לא ביקשה את המפתח החדש.

sync-tuta-new-key-removed = המפתח לא נשמר, כי הוא לא הצליח להיכנס: { $why }

sync-tuta-new-key-not-removed = המפתח לא הצליח להיכנס, וגם לא ניתן היה להסיר אותו. הסירו אותו תחת כניסה דו-שלבית. { $why }

sync-dav-out-of-time = לא היה מספיק זמן לסיים לקרוא את השרת.

sync-dns-address-invalid = זו לא כתובת של DNS דרך HTTPS.

sync-dns-address-not-https = הכתובת חייבת להתחיל ב-https://.

sync-dns-not-found = השם לא נמצא.

sync-dns-address-not-tls = יש לתת את שם השירות, כמו dns.example, או כתובת tls://.

sync-dns-tls-address-invalid = זו לא כתובת DNS על גבי TLS.

sync-dns-address-not-quic = יש לתת את שם השירות, כמו dns.example, או כתובת quic://.

sync-dns-quic-address-invalid = זו לא כתובת DNS על גבי QUIC.

sync-dns-quic-port-refused = DNS על גבי QUIC לא יכול להשתמש בפורט 53.

sync-dns-service-without-quic = השירות הזה לא מציע DNS על גבי QUIC.

sync-dns-encrypted-unavailable = אי אפשר להשתמש בשירות ה-DNS המוצפן.

sync-dns-encrypted-timed-out = שירות ה-DNS המוצפן לא ענה בזמן.
sync-dns-service-records-unavailable = שירות ה-DNS המוצפן לא הצליח לברר איך להגיע אל { $host }.

sync-oauth-signed-request-needs-key = הכניסה הזו מקבלת רק בקשות חתומות. יש לתת את המפתח הפרטי של האפליקציה במקום סוד הלקוח.

sync-oauth-exchange-not-an-access-token = שרת הכניסה לא נתן אסימון גישה לשרת הזה.

sync-oauth-key-kind-unsupported = Picacho מקבל מפתחות RSA של 2048 סיביות ומעלה, ומפתחות P-256,‏ Ed25519 ו-Ed448.

sync-oauth-key-alg-not-taken = שירות הכניסה לא מקבל מפתחות { $alg }. יש לבקש ממנהל המערכת מפתח RSA או P-256.

sync-oauth-token-bound-to-another-certificate = שירות הכניסה קשר את האסימון שלו לתעודה אחרת.

sync-oauth-key-unreadable = בקובץ אין מפתח פרטי ש-Picacho יכול לקרוא. מפתחות המוגנים בביטוי סיסמה אינם נתמכים.

sync-oauth-pushed-request-refused = שירות הכניסה לא קיבל את בקשת הכניסה.

sync-oauth-service-account-unreadable = זה לא קובץ מפתח של חשבון שירות.

sync-oauth-service-account-google-only = מפתחות של חשבון שירות עובדים רק עם חשבונות Google.

sync-oauth-service-account-needs-address = הזן את הכתובת שחשבון השירות פועל בשמה.

sync-oauth-device-unreadable = שירות הכניסה שלח קוד ש-Picacho לא יכול להשתמש בו.

sync-oauth-device-expired = תוקף הקוד פג. נסה שוב.

sync-oauth-device-not-offered = החשבון הזה לא יכול להיכנס במכשיר אחר.

sync-oauth-step-up-sign-in-again = השרת דורש כניסה עדכנית או חזקה יותר. היכנסו שוב.

sync-oauth-step-up-still-refused = השרת עדיין לא מקבל את הכניסה הזאת. שאלו את מנהל השרת מה נדרש.

sync-oauth-step-up-unmet = שירות הכניסה לא יכול לבצע את הכניסה שהשרת דורש. פנו למנהל המערכת שלכם.

sync-sieve-this-server-cant-add-invitations = השרת הזה אינו יכול להוסיף הזמנות ללוח השנה ממסנן.

sync-sieve-only-one-filter-can-add = רק מסנן אחד יכול להוסיף הזמנות ללוח השנה.

sync-sieve-a-filter-that-refuses-mail = מסננים אינם יכולים לדחות דואר ולהוסיף הזמנות ללוח השנה בו־זמנית.

sync-sieve-enter-the-time-mail-comes-back = יש להזין את השעה שבה הדואר חוזר, למשל 08:00.

sync-sieve-this-server-cant-snooze = השרת הזה לא יכול להעביר דואר לנודניק ממסנן.

sync-sieve-a-filter-cant-refuse-and-snooze = מסנן לא יכול גם לדחות דואר וגם להעביר אותו לנודניק.

sync-sieve-parse-snooze-takes-times = הפקודה „snooze“ מקבלת רשימת שעות אחת.
