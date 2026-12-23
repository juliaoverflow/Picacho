# Picacho בעברית: תרגום של locales/en/diagnostics.ftl

diagnostics-title = אבחון סנכרון
diagnostics-intro = איך עברו החיבורים של Picacho לשרתים של כל חשבון: מה השרתים אומרים שהם יודעים לעשות (וה־RFC שמגדירים זאת), איך החיבורים אובטחו ואיך עברו הסנכרונים האחרונים.
diagnostics-no-accounts = הוסיפו חשבון כדי לראות את האבחון שלו.
diagnostics-loading = בטעינה…
diagnostics-refresh = רענון
diagnostics-copy-summary = העתקת הסיכום
diagnostics-summary-copied = הסיכום הועתק, בלי סיסמאות, אסימונים או הכתובות שלכם
diagnostics-overview = סקירה
diagnostics-provider = ספק
diagnostics-sign-in = התחברות
diagnostics-sign-in-password = סיסמה
diagnostics-sign-in-oauth = התחברות בדפדפן (OAuth)
diagnostics-sign-in-kerberos = Kerberos
diagnostics-sign-in-certificate = תעודת לקוח
diagnostics-sign-in-app-password = סיסמת אפליקציה
diagnostics-last-success = הסנכרון המוצלח האחרון
diagnostics-never = אף פעם
diagnostics-last-error = השגיאה האחרונה
diagnostics-none = אין
diagnostics-runs = סנכרונים ושליחות אחרונים
diagnostics-failures = נכשלו
diagnostics-failing-now = כשלים ברצף
diagnostics-median = משך סנכרון רגיל
diagnostics-slowest = הסנכרון האיטי ביותר
diagnostics-servers = שרתים
diagnostics-role-incoming = דואר נכנס
diagnostics-role-outgoing = דואר יוצא
diagnostics-role-api = ממשק API של דואר
diagnostics-role-identity = דואר יוצא עבור { $address }
diagnostics-role-other = הגיע גם אל
diagnostics-security-tls = TLS
diagnostics-security-starttls = STARTTLS
diagnostics-last-connection = החיבור האחרון
diagnostics-not-connected-yet = עדיין לא נראה חיבור. הוא יירשם בפעם הבאה ש־Picacho יתחבר.
diagnostics-handshake-failed = לחיצת היד של TLS נכשלה: { $error }
diagnostics-verified = התעודה אומתה
diagnostics-by-exception = התקבלה בזכות חריגה לתעודה
diagnostics-client-certificate = תעודת הלקוח שלכם הוצגה
diagnostics-seen = נראה ב־{ $when }
diagnostics-certificate = תעודה
diagnostics-issued-by = הונפקה על ידי { $issuer }
diagnostics-valid-until = בתוקף עד { $date }
diagnostics-expired = פג תוקפה ב־{ $date }
diagnostics-capabilities = יכולות
diagnostics-not-heard-yet = עדיין לא ידוע. הן יירשמו בפעם הבאה ש־Picacho יתחבר לחשבון.
diagnostics-sasl = שיטות התחברות מוצעות
diagnostics-detail-greeting = ברכה
diagnostics-detail-before-sign-in = רק לפני ההתחברות
diagnostics-detail-software = תוכנת השרת
diagnostics-detail-push = התראות פוש
diagnostics-recent-syncs = סנכרונים אחרונים
diagnostics-no-runs = עדיין לא נרשמו סנכרונים.
diagnostics-run-sync = סנכרון
diagnostics-run-send = שליחה
diagnostics-run-ok = הושלם
diagnostics-run-retried = נוסה פעמיים
diagnostics-checks = בדיקות אבטחה
diagnostics-checks-caption = מתחבר לכל שרת כדי לבדוק את ה־TLS והתעודה שלו, ושואל את ה־DNS על רשומות ה־DANE שלו ועל רשומות ה־MX, ה־MTA-STS וה־TLS-RPT של דומיין הדואר שלכם. לא נשלח דבר מעבר למה שנדרש לכך: לא סיסמה ולא דואר.
diagnostics-run-checks = הרצת בדיקות
diagnostics-checking = בבדיקה…
diagnostics-checked-at = נבדק ב־{ $when }
diagnostics-refused = נדחה: { $error }
diagnostics-problems = בעיות
diagnostics-chain = התעודות שהשרת הציג
diagnostics-dnssec-secure = חתום ב־DNSSEC
diagnostics-dnssec-insecure = לא חתום ב־DNSSEC
diagnostics-dnssec-bogus = אימות DNSSEC נכשל
diagnostics-dane-none = אין רשומות TLSA
diagnostics-dane-unsigned = יש רשומות TLSA, אבל הן לא חתומות ב־DNSSEC ולכן אינן נחשבות
diagnostics-dane-bogus = רשומות ה־TLSA נכשלות באימות DNSSEC
diagnostics-dane-matched = תואם לתעודת השרת ({ $record })
diagnostics-dane-mismatch = אף רשומת TLSA לא תואמת לתעודת השרת
diagnostics-dane-unusable = אף אחת מרשומות ה־TLSA אינה מסוג ש־DANE מגדיר
diagnostics-dane-not-compared = לא ניתן היה לראות את תעודת השרת כדי להשוות
diagnostics-domain = דומיין הדואר { $domain }
diagnostics-domain-caption = איך שרתים אחרים מוסרים לכם דואר.
diagnostics-mx = שרתי דואר (MX)
diagnostics-mx-none = אין רשומות MX
diagnostics-mta-sts-none = לא פורסמה מדיניות MTA-STS
diagnostics-mta-sts-no-policy = רשומת ה־MTA-STS פורסמה, אבל המדיניות שלה לא נמצאה
diagnostics-mta-sts-enforce = נאכפת
diagnostics-mta-sts-testing = בבדיקה בלבד
diagnostics-mta-sts-off = כבויה
diagnostics-mta-sts-covers-all = המדיניות מציינת את כל שרתי ה־MX
diagnostics-mta-sts-uncovered = המדיניות לא מציינת את שרתי ה־MX האלה: { $hosts }
diagnostics-tls-rpt-none = לא מבקש דוחות TLS
diagnostics-mx-dane-usable = מוגן ב־DANE
diagnostics-mx-dane-none = אין רשומות DANE שמישות
diagnostics-rejections = תעודות שנדחו לאחרונה
diagnostics-export-title = חבילת אבחון
diagnostics-export-caption = קובץ ZIP לצירוף לדיווח על באג: מה שהדף הזה מציג לכל חשבון, הבדיקות שהרצתם והודעות היומן של Picacho עצמו. סיסמאות, אסימונים, הכתובות והשמות שלכם, שמות התיקיות שלכם וכל הדואר אינם נכללים.
diagnostics-export = ייצוא חבילת אבחון מושחרת
diagnostics-exported = חבילת האבחון נשמרה
diagnostics-clear-title = ניקוי האבחון שנרשם
diagnostics-clear-caption = שוכח את הסנכרונים שנרשמו לכל חשבון ואת מה שנודע על השרתים שלו. הסנכרונים מעכשיו יירשמו מחדש.
diagnostics-clear-body = הסנכרונים שנרשמו לכל חשבון, השגיאות שלהם ומה שנודע על השרתים שלו יישכחו. הדואר וההגדרות שלכם לא ישתנו.
diagnostics-clear = ניקוי
diagnostics-cleared = האבחון שנרשם נוקה

diagnostics-health-mx-null = לא מקבל דואר (MX ריק)
diagnostics-health-spf-none = אין רשומת SPF: המקבלים לא יכולים לדעת אילו שרתים רשאים לשלוח בשם הדומיין
diagnostics-health-spf-lookups-ok = שאילתות DNS: { $n } מתוך 10 שהמקבלים עוקבים אחריהן
diagnostics-health-spf-lookups = שאילתות DNS: { $n }; המקבלים עוקבים אחרי 10 ומחשיבים את השאר ככשל
diagnostics-health-spf-neutral-all = מסתיימת ב־„?all”: דואר משרתים אחרים ניטרלי ולא נכשל
diagnostics-health-spf-several = יותר מרשומת SPF אחת: המקבלים מחשיבים את כולן ככשל
diagnostics-health-spf-ptr = משתמשת ב־„ptr”, שהמקבלים מתבקשים לא להסתמך עליו
diagnostics-health-spf-no-all = אין „-all” או „~all” בסוף: דואר משרתים אחרים ניטרלי
diagnostics-health-spf-pass-all = ‏„+all” מאשר כל שרת
diagnostics-health-spf-missing-include = ‏{ $domain } כלול, אבל אינו מפרסם רשומת SPF
diagnostics-health-spf-unknown = המקבלים לא יכולים לקרוא את „{ $term }”
diagnostics-health-dkim-none = לא נמצא מפתח DKIM (בוררים שנוסו: { $n }, מהדואר שלך, מדוחות ה־DMARC שלו ומבוררים נפוצים)
diagnostics-health-dkim-broken = { $selector }: לא ניתן לקרוא את המפתח
diagnostics-health-dkim-revoked = { $selector }: בוטל (מפתח ריק)
diagnostics-health-dkim-testing = { $selector }: במצב בדיקה (t=y), ולכן החתימות שלו נחשבות כלא קיימות
diagnostics-health-dkim-short = { $selector }: מפתח RSA באורך { $bits } סיביות חלש; יש להשתמש ב־2048
diagnostics-health-dkim-key = { $selector }: { $kind }, { $bits } סיביות
diagnostics-health-dkim-reports = דוחות על חתימות שנכשלו נשלחים אל { $to } ({ $percent }% מהחתימות שנכשלו)
diagnostics-health-dkim-reports-no-address = רשומת _report._domainkey אינה מציינת כתובת (ra=), ולכן לא נשלחים דוחות
diagnostics-health-dkim-reports-unusable = רשומת _report._domainkey אינה קריאה או שיש כמה כאלה, ולכן לא נשלחים דוחות
diagnostics-health-dmarc-none = אין מדיניות DMARC: המקבלים מחליטים לבדם מה לעשות בדואר שנכשל
diagnostics-health-dmarc-invalid = רשומת ה־DMARC לא מציינת מדיניות תקפה (p=)
diagnostics-health-dmarc-policy = מדיניות „{ $policy }” על { $percent }% מהדואר שנכשל, מפורסמת ב־{ $at }
diagnostics-health-dmarc-policy-at = מדיניות „{ $policy }”, מפורסמת ב־{ $at }
diagnostics-health-dmarc-testing = במצב בדיקה (t=y): השרתים המקבלים מחילים מדיניות מתונה בדרגה אחת
diagnostics-health-dmarc-pct = pct={ $percent } כבר אינו חלק מ־DMARC: יש להשתמש ב־t=y כדי לבדוק מדיניות
diagnostics-health-dmarc-monitor = ‏„p=none” רק מנטרת: יש להעלות ל־quarantine או ל־reject כשהדוחות נראים תקינים
diagnostics-health-dmarc-no-reports = לא מבקשת דוחות מצטברים (rua)
diagnostics-health-dmarc-reports = הדוחות המצטברים נשלחים אל { $to }
diagnostics-health-dmarc-unauthorized = ‏{ $to } לא הסכים לקבל את הדוחות של הדומיין, ולכן המקבלים לא שולחים אליו דבר
diagnostics-health-tls-rpt = הדוחות נשלחים אל { $to }
diagnostics-health-bimi-none = אין רשומת BIMI
diagnostics-health-bimi-not-eligible = לוגואים מוצגים רק עם מדיניות DMARC של quarantine או reject על 100% מהדואר
diagnostics-health-bimi-location = כתובת הלוגו חייבת להיות קישור HTTPS לקובץ SVG
diagnostics-health-bimi-no-certificate = אין תעודת סימן (a=): ‏Gmail ו־Apple Mail לא מציגים לוגו בלעדיה
diagnostics-health-bimi-verified = תעודת סימן מאומת (VMC) עבור { $holder }, בתוקף עד { $until }
diagnostics-health-bimi-common = תעודת סימן כללי (CMC) עבור { $holder }, בתוקף עד { $until }
diagnostics-health-bimi-certificate-failed = תעודת הסימן אינה תקפה: { $error }
diagnostics-health-wkd-advanced = השיטה המתקדמת
diagnostics-health-wkd-direct = השיטה הישירה
diagnostics-health-wkd-key = מגיש את המפתח { $fingerprint } עבור { $email } ({ $method })
diagnostics-health-wkd-no-key = מדריך מפתחות רשת מוגדר ({ $method }), אבל אינו מגיש מפתח שמיש עבור { $email }
diagnostics-health-wkd-none = אין מדריך מפתחות רשת: אנשי הקשר שלך לא ימצאו את מפתח ה־OpenPGP שלך דרך הדומיין
diagnostics-health-dnsbl-listed = { $subject } מופיע ב־{ $list }: שרתים שמשתמשים בה דוחים את הדואר שלו או מסמנים אותו כספאם
diagnostics-health-dnsbl-clear = לא מופיע ב־{ $lists }
diagnostics-health-dnsbl-checked = נבדקו: { $subjects }
diagnostics-health-dnsbl-unusable = { $lists } לא ענו כראוי דרך שרת ה־DNS שלך, ולכן לא נבדקו
diagnostics-health-dnsbl-nothing = אין כתובות ציבוריות לבדיקה
diagnostics-tab = אבחון סנכרון
diagnostics-record = תיעוד אבחון הסנכרון
diagnostics-record-caption-off = כבוי: שום דבר על השרתים, החיבורים או הסנכרונים שלכם לא נרשם. הפעילו כדי לראות מעכשיו מה השרתים שלכם יודעים לעשות, איך החיבורים אובטחו ואיך עוברים הסנכרונים, וכדי לייצא חבילה לדיווח על באג.
diagnostics-record-caption-on = מופעל: Picacho רושם איך עוברים החיבורים והסנכרונים שלו, במחשב הזה בלבד (אף פעם לא מסונכרן). כיבוי שוכח את כל מה שנרשם.
diagnostics-pim = יומנים ואנשי קשר
diagnostics-pinned = התעודה אומתה ותואמת להצמדה
diagnostics-run-drafts = טיוטות
diagnostics-run-calendar = יומן
diagnostics-run-contacts = אנשי קשר
diagnostics-dns-reason =
    { $code ->
        [0] שגיאה אחרת
        [1] סוג מפתח DNSSEC לא נתמך
        [2] סוג תמצית DNSSEC לא נתמך
        [3] תשובה לא עדכנית
        [4] תשובה שהוחלפה לפי מדיניות
        [5] לא ניתן לבדוק DNSSEC
        [6] אימות DNSSEC נכשל
        [7] תוקף חתימת DNSSEC פג
        [8] חתימת DNSSEC עדיין לא בתוקף
        [9] חסר מפתח DNSSEC
        [10] חסרות חתימות DNSSEC
        [11] מפתח DNSSEC שלא מיועד לאזורים
        [12] חסרה הוכחת DNSSEC
        [13] שגיאה שנשמרה
        [14] השרת לא מוכן
        [15] נחסם על ידי מפעיל השרת
        [16] נחסם בהוראה חיצונית
        [17] נחסם על ידי מסנן שביקשת
        [18] אסור לשאול את השרת הזה
        [19] תשובה לא עדכנית שהשם לא קיים
        [20] השרת לא אחראי על הדומיין
        [21] שאילתה לא נתמכת
        [22] אין גישה לשרתי השמות של הדומיין
        [23] שגיאת רשת
        [24] אי אפשר להשתמש בנתוני הדומיין
        [25] חתימת DNSSEC פגה לפני שהיא מתחילה
        [26] השאילתה מוקדמת מדי
        [27] מספר חזרות NSEC3 לא נתמך
        [28] אי אפשר לפעול לפי המדיניות המבוקשת
        [29] תשובה שהשרת יצר
        [30] סוג רשומה לא תקין
        [31] יותר מדי שאילתות
        [32] המכסה נוצלה
        [33] DNSSEC כבוי עבור הדומיין
        [34] הדומיין דורש DNS מסוג חדש יותר
        [35] נחסם על ידי שרת DNS אחר
       *[other] סיבה לא ידועה
    }
diagnostics-dns-says = שרת ה-DNS מדווח: { $reason } (קוד { $code })
diagnostics-dns-says-more = שרת ה-DNS מדווח: { $reason } (קוד { $code }), „{ $text }”

diagnostics-health-caa-none = אין רשומת CAA מסוג „issuemail“: כל רשות יכולה להנפיק אישורי S/MIME לכתובות שלו

# $issuers: certificate authorities, by domain; $at: the domain whose record it is
diagnostics-health-caa-issuers = לפי { $at }, רק { $issuers } יכולה להנפיק אישורי S/MIME לכתובות שלו

diagnostics-health-caa-nobody = לפי { $at }, אף רשות אינה יכולה להנפיק אישורי S/MIME לכתובות שלו
