# Picacho בעברית: תרגום של locales/en/contacts.ftl

contacts-contacts = אנשי קשר
contacts-in-your-address-book-the-composer =
    { $count ->
        [0] לא נשמרו כתובות.
        [one] כתובת אחת נשמרה.
       *[other] { $count } כתובות נשמרו.
    }
contacts-contacts-server-carddav = שרת אנשי קשר (CardDAV או LDAP)
contacts-signed-in-as-read-read-again =
    { $how ->
        [account] { $user }, דרך החשבון { $email } שלכם · נקרא { $synced }
        [anonymous] ללא כניסה · נקרא { $synced }
        [kerberos] עם Kerberos · נקרא { $synced }
        [browser] נכנסתם דרך הדפדפן · נקרא { $synced }
       *[password] { $user } · נקרא { $synced }
    }
contacts-reading = קורא…
contacts-read-now = קריאה עכשיו
contacts-disconnect = ניתוק
contacts-new-address-book = פנקס כתובות חדש
contacts-make-address-book = יצירת פנקס כתובות
contacts-read-and-edit-your-address-books = Fastmail, iCloud, Nextcloud, Radicale או שרת CardDAV אחר, או ספריית LDAP כמו Active Directory או OpenLDAP.
contacts-server = שרת
contacts-user-name = שם משתמש
contacts-password = סיסמה

contacts-client-id = מזהה לקוח
contacts-connecting = מתחבר…
contacts-connect = חיבור
contacts-files = קבצים
contacts-vcard-files = קובצי vCard, CSV ו-LDIF
contacts-files-hint = הייבוא קורא קובצי vCard (2.1, 3.0 ו-4.0), CSV (מ-Google, Outlook או Thunderbird) ו-LDIF.
contacts-import = ייבוא…
contacts-export = ייצוא…
contacts-export-csv = ייצוא CSV…
contacts-export-ldif = ייצוא LDIF…
contacts-remove-those-on-this-computer = הסרת אלה שבמכשיר הזה
contacts-read-contacts =
    { $n ->
        [one] נקרא איש קשר אחד
       *[other] נקראו { $n } אנשי קשר
    }
contacts-import-2 = ייבוא
contacts-imported-contacts =
    { $n ->
        [one] יובא איש קשר אחד
       *[other] יובאו { $n } אנשי קשר
    }
contacts-contacts-vcf = Contacts.vcf
contacts-contacts-csv = Contacts.csv
contacts-contacts-ldif = Contacts.ldif
contacts-exported-contacts =
    { $n ->
        [one] יוצא איש קשר אחד
       *[other] יוצאו { $n } אנשי קשר
    }
contacts-read-contacts-from =
    { $n ->
        [one] נקרא איש קשר אחד מ-{ $email }
       *[other] נקראו { $n } אנשי קשר מ-{ $email }
    }
contacts-the-server-has-no-one-else = בשרת אין אף אחד נוסף כזה.
contacts-found-1-more-on-the-server = נמצא אחד נוסף בשרת
contacts-found-more-on-the-server = נמצאו { $n } נוספים בשרת
contacts-write-the-new-name-in-the = כתבו קודם את השם החדש בשדה.
contacts-renamed-the-address-book = שם פנקס הכתובות שונה ל-{ $name }
contacts-deleted-the-address-book = פנקס הכתובות נמחק
contacts-made-the-address-book = פנקס הכתובות { $name } נוצר
contacts-saved = { $name } נשמר
contacts-address-books = פנקסי כתובות
contacts-rename-or-delete-the-servers-address = שינוי שם או מחיקה של פנקסי הכתובות של השרת.
contacts-show = הצגה
contacts-new-contacts-go-here = { $name } (אנשי קשר חדשים נכנסים לכאן)
contacts-rename = שינוי שם
contacts-delete = מחיקה
contacts-the-server-keeps-mb-of-yours = { $used } MB בשימוש, { $left } MB נותרו.
contacts-rename-uses-the-name-written-in = "שינוי שם" משתמש בשם שבשדה שלמעלה.
contacts-new-contact = איש קשר חדש
contacts-edit-contact = עריכת איש קשר
contacts-new-contact-2 = איש קשר חדש
contacts-edit-contact-2 = עריכת איש קשר
contacts-name = שם
contacts-email-addresses = כתובות דואר אלקטרוני
contacts-phone-numbers = מספרי טלפון
contacts-organization = ארגון
contacts-note = הערה
contacts-postal-addresses = כתובות דואר
contacts-birthday = יום הולדת
contacts-job-title = תפקיד
contacts-nicknames = כינויים
contacts-web-and-chat = אינטרנט וצ'אט
contacts-anniversary = יום נישואין
contacts-members-makes-it-a-group = חברים (הופך אותו לקבוצה)
contacts-saved-to-your-contacts-server = נשמר בשרת אנשי הקשר שלכם.
contacts-saved-on-this-computer = נשמר במכשיר הזה.
contacts-save = שמירה
contacts-cancel = ביטול
contacts-no-contacts-yet = עדיין אין אנשי קשר.
contacts-no-one-matches = אף אחד לא מתאים.
contacts-search-the-server = חיפוש בשרת
contacts-people = אנשים
contacts-showing-200-of-type-to-narrow = מוצגים 200 מתוך { $total }. הקלידו כדי לצמצם.

contacts-never = אף פעם
contacts-more-address-books = עוד פנקסי כתובות
contacts-add-another-account = הוסיפו את אנשי הקשר של חשבון אחר לצד אלה: הספק של חשבון דואר, שכבר נכנסתם אליו, או שרת אנשי קשר אחר.
contacts-add-address-books = הוספת פנקסי כתובות
contacts-address-book-removed = פנקס הכתובות הוסר
contacts-remove = הסרה
contacts-source-caption =
    { $kind ->
        [google] אנשי הקשר של Google · נקרא { $synced }
        [proton] אנשי הקשר של Proton · נקרא { $synced }
        [exchange] Exchange · נקרא { $synced }
        [jmap] JMAP · נקרא { $synced }
        [ldap] ספרייה (LDAP) · נקרא { $synced }
       *[carddav] CardDAV · נקרא { $synced }
    }
contacts-delete-address-book-title = למחוק את פנקס הכתובות?
contacts-delete-address-book-body = “{ $name }” וכל איש קשר שבו נמחקים מהשרת. אי אפשר לבטל זאת.
contacts-delete-contact-title = למחוק את איש הקשר?
contacts-delete-contact-body = “{ $name }” נמחק מאנשי הקשר שלכם. אי אפשר לבטל זאת.
contacts-server-disconnected = שרת אנשי הקשר נותק
contacts-imported-removed = אנשי הקשר שיובאו הוסרו
contacts-contact-deleted = איש הקשר נמחק
contacts-contacts-settings = הגדרות אנשי קשר
contacts-optional = לא חובה
contacts-pronouns = כינויי גוף
contacts-grammatical-gender = מין דקדוקי
contacts-gender-placeholder = feminine, masculine, neuter, common… (לא חובה)
contacts-grammatical-gender-is-one-of = המין הדקדוקי הוא אחד מ-animate, common, feminine, inanimate, masculine או neuter.
contacts-language = שפה
contacts-language-placeholder = en, de-CH… (לא חובה)
contacts-contact-uris = טפסי יצירת קשר
contacts-social-profiles = פרופילים חברתיים
contacts-birthplace = מקום לידה
contacts-place-of-death = מקום פטירה
contacts-date-of-death = תאריך פטירה
contacts-address-book = פנקס כתובות
contacts-all-address-books = הכול
contacts-duplicates = כפילויות
contacts-duplicates-title = אנשי קשר כפולים
contacts-duplicates-hint = מוצא אנשים ששמורים יותר מפעם אחת, לפי כתובת דואר אלקטרוני, מספר טלפון או שם מלא משותפים, בכל פנקסי הכתובות.
contacts-find-duplicates = חיפוש כפילויות
contacts-no-duplicates = אף אחד אינו שמור פעמיים.
contacts-duplicates-found =
    { $n ->
        [one] אדם אחד שמור יותר מפעם אחת. כל אחד ממוזג לכרטיס שמוצג ראשון.
       *[other] { $n } אנשים שמורים יותר מפעם אחת. כל אחד ממוזג לכרטיס שמוצג ראשון.
    }
contacts-duplicates-close = סיום
contacts-merge = מיזוג
contacts-merge-all = מיזוג הכול
contacts-merge-all-title = למזג את כל הכפילויות?
contacts-merge-all-body =
    { $n ->
        [one] הכרטיסים של אדם אחד יהפכו לכרטיס אחד, והאחרים יימחקו.
       *[other] הכרטיסים של { $n } אנשים יהפכו כל אחד לכרטיס אחד, והאחרים יימחקו.
    }
contacts-merged =
    { $n ->
        [one] מוזג אל { $name }
       *[other] { $n } כרטיסים מוזגו אל { $name }
    }
contacts-merged-all =
    { $n ->
        [one] הכרטיסים של אדם אחד מוזגו
       *[other] הכרטיסים של { $n } אנשים מוזגו
    }
contacts-ldap-hint = לספרייה: ldaps://ldap.example.com/dc=example,dc=com (או ldap://‎, שמשתמש ב-StartTLS), או ldap:///dc=example,dc=com כדי למצוא את השרתים שלה ב-DNS. היכנסו כ-DN או user@domain, עם Kerberos, או בלי אף אחד מהם כדי לקרוא אותה בלי כניסה.
contacts-ldap-kept-offline = אנשים ששמורים במכשיר הזה
contacts-ldap-kept-offline-hint = האנשים בספרייה עם כתובת, להצעות תוך כדי הקלדה. חפשו בה כל אחד אחר.
contacts-ldap-search-only = חיפוש בלבד

contacts-ldap-people = { $n }
contacts-ldap-kerberos = כניסה באמצעות Kerberos
contacts-ldap-kerberos-hint = לספרייה: משתמש בכרטיס ה-Kerberos של המחשב הזה (kinit, או כניסה לתחום Windows) במקום סיסמה.
contacts-ldap-live = חיפוש תוך כדי הקלדה
contacts-ldap-live-hint = שאילת הספרייה על אנשים תוך כדי הקלדת נמענים, לצד אלה ששמורים במכשיר הזה.
contacts-ldap-live-on = הספרייה נשאלת תוך כדי הקלדה.
contacts-ldap-live-off = הספרייה כבר אינה נשאלת תוך כדי הקלדה.
contacts-ldap-signed-in-as = מחוברים בתור { $who }
contacts-ldap-signed-in-as-no-one = הספרייה מתייחסת אליכם כמשתמש אנונימי.
contacts-ldap-password = סיסמת הספרייה
contacts-ldap-password-hint = משנה אותה בספרייה, לכל מה שמשתמש בה.
contacts-ldap-change-password = שינוי סיסמה
contacts-ldap-current-password = סיסמה נוכחית
contacts-ldap-new-password = סיסמה חדשה
contacts-ldap-new-password-again = סיסמה חדשה שוב
contacts-ldap-passwords-differ = הסיסמאות החדשות אינן תואמות.
contacts-ldap-password-changed = הסיסמה שונתה
contacts-ldap-password-not-saved = הסיסמה שונתה, אבל המכשיר הזה לא הצליח לשמור אותה. רשמו אותה: Picacho שוכח אותה ביציאה. { $error }
contacts-ldap-password-not-saved-for = לא ניתן היה לשמור את הסיסמה החדשה עבור { $directory }, שמשתמש באותם פרטי כניסה. רשמו אותה: Picacho שוכח אותה ביציאה. { $error }
contacts-ldap-password-chosen = הספרייה בחרה סיסמה אחרת
contacts-ldap-password-chosen-hint = זו הסיסמה שלכם עכשיו. היא מוצגת רק כאן.
contacts-ldap-password-copy = העתקה
contacts-ldap-password-done = סיום

crm-people = אנשים
crm-companies = חברות
crm-keep-in-touch = לשמור על קשר
crm-keep-in-touch-due = לשמור על קשר · { $count } ממתינים
crm-cadence-7 = כל שבוע
crm-cadence-14 = כל שבועיים
crm-cadence-30 = כל חודש
crm-cadence-90 = כל 3 חודשים
crm-cadence-180 = כל 6 חודשים
crm-cadence-365 = כל שנה
crm-cadence-other = { $days ->
        [one] כל יום
       *[other] כל { $days } ימים
    }
crm-off = כבוי
crm-never-written = עוד לא נשלח דוא״ל
crm-last-written = { $days ->
        [0] דוא״ל אחרון היום
        [1] דוא״ל אחרון אתמול
       *[other] דוא״ל אחרון לפני { $days } ימים
    }
crm-due-today = מועד היום
crm-overdue = { $days ->
        [one] באיחור של יום
       *[other] באיחור של { $days } ימים
    }
crm-due-in = { $days ->
        [one] בעוד יום
       *[other] בעוד { $days } ימים
    }
crm-snooze = לדחות בשבוע
crm-done = לסמן שהיה קשר
crm-stop = להפסיק לשמור על קשר
crm-keep-in-touch-empty = עוד אין אף אחד. אפשר לבחור באיש קשר כל כמה זמן לשמור על קשר.
crm-no-companies = עוד אין חברות. אפשר להקליד דומיין כדי לפתוח אחת.
crm-open-domain = לפתוח את { $domain }
crm-people-count = { $count ->
        [one] אדם אחד
       *[other] { $count } אנשים
    }
crm-everyone-at = כולם ב־{ $domain }
crm-all-companies = כל החברות
crm-conversations = שיחות
crm-meetings = פגישות
crm-company-no-people = עוד אין אף אחד
crm-company-no-mail = אין דואר איתם
crm-company-no-attachments = אין קבצים מצורפים משותפים
crm-company-no-meetings = אין פגישות איתם

contacts-export-vcard21 = ייצוא vCard 2.1…

contacts-labels-hint = התחילו שורה בתווית כדי לסווג אותה: work: …, home: …, cell: …, pref: … לזו שמשתמשים בה קודם.

contacts-alt-names = שם בשפות אחרות

contacts-alt-name-placeholder = sv: Ana Ek

contacts-alt-name-invalid = כתבו קוד שפה לפני השם, כמו sv: { $text }

contacts-role = תפקיד

contacts-sex = מגדר

contacts-sex-placeholder = M, F, O, N או U; ואז המילים שלהם (לא חובה)

contacts-categories = תגיות

contacts-category-placeholder = תגית

contacts-langs = שפות שהוא/היא דובר/ת

contacts-language-invalid = { $text } אינו קוד שפה, כמו en או de-CH.

contacts-tz = אזור זמן

contacts-tz-placeholder = Europe/Stockholm או +01:00 (לא חובה)

contacts-geo = מיקום

contacts-geo-placeholder = 59.33, 18.07 (לא חובה)

contacts-geo-invalid = כתבו את המיקום כקו רוחב, קו אורך.

contacts-keys = מפתחות ותעודות

contacts-key-placeholder = היכן המפתח שלהם: https://…

contacts-key-openpgp = מפתח OpenPGP ‏{ $id }

contacts-key-smime = תעודת S/MIME ‏{ $id }

contacts-key-other = מפתח

contacts-key-invalid = { $text } אינו מפתח ששמור כאן ואינו כתובת.

contacts-cal-uris = יומנים

contacts-fb-urls = זמני פנוי ועסוק

contacts-cal-adr-uris = לאן ההזמנות הולכות

contacts-address-placeholder = https://…

contacts-invitations-placeholder = name@example.com

contacts-address-invalid = { $text } אינו כתובת.

contacts-expertise = תחומי מומחיות

contacts-expertise-placeholder = expert: כימיה (beginner, average או expert)

contacts-hobbies = תחביבים

contacts-hobby-placeholder = high: שייט (high, medium או low)

contacts-interests = תחומי עניין

contacts-interest-placeholder = medium: ג'אז (high, medium או low)

contacts-directories = ספריות

contacts-logo = לוגו

contacts-sound = צליל

contacts-media-placeholder = הכתובת שלו: https://…

contacts-embedded-image = תמונה שנשמרה בכרטיס, { $size } KB

contacts-embedded-sound = צליל שנשמר בכרטיס, { $size } KB

contacts-media-invalid = { $text } אינו שמור כאן ואינו כתובת.

contacts-pgp = הצפנה דרך Proton

contacts-pgp-encrypt = הצפנת דואר אליהם

contacts-pgp-sign = חתימה על דואר אליהם

contacts-pgp-scheme = פורמט

contacts-pgp-default = ברירת המחדל של Proton

contacts-pgp-always = תמיד

contacts-pgp-never = אף פעם

contacts-pgp-mime = PGP/MIME

contacts-pgp-inline = מוטבע

contacts-pgp-pinned = מפתח ציבורי מוצמד עבורם.

contacts-pgp-pins = הצפנה מצמידה את המפתח הציבורי ש-Picacho מחזיקה עבורם.

contacts-pgp-for = הגדרות עבור

contacts-pgp-all = כל הכתובות

contacts-pgp-mime-type = שליחה בתור

contacts-pgp-mime-type-caption = משמש כשדואר אליהם לא חתום ולא מוצפן.

contacts-pgp-plain = טקסט פשוט

contacts-pgp-html = HTML

contacts-tuta-shares-lists = Tuta משתפת רשימות אנשי קשר עם משתמשי Tuta אחרים, לא את אנשי הקשר שלכם.

contacts-tuta-list-invitations = רשימות אנשי קשר ששותפו איתכם

contacts-tuta-list-accepted = רשימת אנשי הקשר נוספה.

contacts-write-the-servers-address = הקלידו קודם את כתובת השרת.

contacts-sign-in-with-browser = כניסה דרך הדפדפן
