# Picacho בעברית: תרגום של locales/en/certificates.ftl

trust-not-a-certificate = זו אינה תעודה ש-Picacho מסוגל לקרוא.
trust-no-certificates-in-file = לא נמצאו תעודות בקובץ הזה (PEM, DER או PKCS#7).
trust-too-many-in-file = קובץ יכול להכיל לכל היותר { $n } תעודות.
trust-file-too-large = { $file } גדול מדי להיות קובץ תעודות.
trust-not-an-authority = “{ $name }” אינה רשות אישורים. כדי לקבל את התעודה של שרת בודד, בדקו את השרת למטה ובטחו בתעודה שלו.
trust-authority-expired = תוקפה של “{ $name }” פג, ולכן היא אינה יכולה לערוב לדבר.
trust-too-many-authorities = Picacho בוטח לכל היותר ב-{ $n } רשויות משלו.
trust-too-many-exceptions = Picacho שומר לכל היותר { $n } חריגות שרתים.
trust-invalid-host = הזינו את שם השרת או את כתובת ה-IP שלו.
trust-invalid-port = הזינו יציאה בין 1 ל-65535.
trust-hint-settings = כדי לבטוח בה, ראו הגדרות ← רשת ← תעודות
trust-exception-mismatch = { $host }:{ $port } הציג תעודה שונה מזו שבטחתם בה עבורו (SHA-256 { $found }). אם התעודה של השרת הוחלפה, בדקו אותה שוב בהגדרות ← רשת ← תעודות.
trust-exception-unverifiable-with-client-certificate = תעודת הלקוח שלכם נשלחת רק לשרת שאומת קודם, ואת התעודה של { $host }, שמהימנה בגלל חריגה, אי אפשר לאמת בפני עצמה (תוקפה פג, או שאינה חתומה עצמית); לא נוצר חיבור. בקשו תעודה שמתאמתת, או הוסיפו את הרשות שהנפיקה אותה בהגדרות ← רשת ← תעודות.
trust-no-certificate = השרת לא הציג תעודה.
trust-encrypted-hello-refused = { $host } דחה את החיבור שמסתיר את שמו (Encrypted Client Hello).
trust-certificate-changed = { $host } הציג תעודה שונה בחיבור שני; נסו שוב
trust-unknown-destination = Picacho לא הצליח לדעת לאיזה שרת החיבור הזה מיועד
trust-handshake-failed = לא ניתן היה להקים את החיבור המאובטח: { $error }
trust-starttls-refused = השרת לא התחיל הצפנה: { $said }
trust-starttls-garbled = התשובה של השרת לפני ההצפנה אינה כזו ש-Picacho מבין.
trust-data-before-tls = השרת שלח נתונים בלתי צפויים לפני שההצפנה התחילה.
trust-upgrade = הצפנה
trust-upgrade-none = TLS
trust-upgrade-imap = IMAP STARTTLS
trust-upgrade-pop = POP3 STLS
trust-upgrade-smtp = SMTP STARTTLS
trust-upgrade-sieve = Sieve STARTTLS
trust-upgrade-ldap = LDAP StartTLS
trust-problem-expired = תוקף התעודה פג.
trust-problem-not-yet-valid = התעודה עדיין אינה בתוקף.
trust-problem-self-signed = התעודה ערבה לעצמה (חתומה עצמית); אף רשות מהימנה אינה ערבה לה.
trust-problem-unknown-issuer = התעודה הונפקה על ידי רשות שאינה מהימנה, או שהשרת לא שלח את הרשויות שבדרך.
trust-problem-name-mismatch = התעודה מיועדת לשמות אחרים מזה של השרת.
trust-problem-other = התעודה אינה מתאמתת: { $error }
trust-authorities = רשויות אישורים
trust-authorities-explained = רשויות ש-Picacho בוטח בהן בנוסף לאלה של המערכת, כמו שורש של החברה שלכם. אפשר לבטוח בכל אחת לחיבורים לשרתים, לחתימות S/MIME, או לשניהם. מאגר האמון של המערכת אינו משתנה.
trust-no-authorities = אין: Picacho בוטח ברשויות שהמערכת בוטחת בהן.
trust-add-authority = הוספת רשות…
trust-authority-caption = הונפקה על ידי { $issuer } · עד { $until } · { $fingerprint }…
trust-for-connections = חיבורים
trust-for-smime = S/MIME
trust-show-details = פרטים
trust-hide-details = הסתרת פרטים
trust-remove = הסרה
trust-remove-authority-title = להפסיק לבטוח ברשות הזו?
trust-remove-authority-body = שרתים וחותמי S/MIME שרק “{ $name }” ערבה להם לא יהיו מהימנים עוד.
trust-authorities-added =
    { $n ->
        [0] בטחו כבר ברשויות האלה.
        [one] בוטחים ברשות אחת.
       *[other] בוטחים ב-{ $n } רשויות.
    }
trust-authority-added = בוטחים ב-“{ $name }” כרשות.
trust-authority-removed = כבר לא בוטחים ברשות.
trust-saved = נשמר.
trust-saving = שומר…
trust-exceptions = חריגות שרתים
trust-exceptions-explained = שרתים ש-Picacho מקבל את התעודה שלהם אף שהיא אינה מתאמתת, כמו תעודה חתומה עצמית. כל חריגה היא לשרת אחד וליציאה אחת ולתעודה המדויקת הזו: אם השרת מציג אחרת, Picacho מסרב להתחבר.
trust-no-exceptions = אין.
trust-exception-caption = { $name } · עד { $until } · SHA-256 { $fingerprint }
trust-remove-exception-title = להסיר את החריגה הזו?
trust-remove-exception-body = Picacho יאמת שוב את התעודה של { $host }:{ $port } כרגיל.
trust-exception-added = Picacho מקבל את התעודה הזו עבור { $host }:{ $port }.
trust-exception-removed = החריגה הוסרה.
trust-examine-title = בדיקת התעודה של שרת
trust-recent-explained = סורבו לאחרונה בגלל התעודות שלהם:
trust-examine-explained = ראו איזו תעודה שרת מציג ולמה אין בוטחים בה, לפני שבוטחים בה. דבר אינו נשלח לשרת מלבד מה שנדרש כדי להתחיל הצפנה.
trust-host = שרת
trust-host-placeholder = mail.example.com
trust-port = יציאה
trust-examine = בדיקה
trust-examining = מתחבר…
trust-dismiss = סגירה
trust-close = סגירה
trust-accepted-verified = Picacho בוטח בתעודה הזו: היא מתאמתת.
trust-accepted-exception = Picacho מקבל את התעודה הזו: עשיתם עבורה חריגה.
trust-refused = Picacho אינו בוטח בתעודה הזו: { $error }
trust-chain = הונפקה דרך: { $names }
trust-this-certificate = לבטוח בתעודה הזו עבור השרת הזה
trust-its-authority = לבטוח ברשות שלה, “{ $name }”
trust-before-trusting = בטחו רק בתעודה שמנהל השרת אישר לכם את טביעת האצבע SHA-256 שלה. אחרת ייתכן שמישהו ברשת מתחזה לשרת כדי לקרוא את הדואר והסיסמה שלכם.
trust-subject = הונפקה עבור
trust-issuer = הונפקה על ידי
trust-names = שמות
trust-valid = תקפה
trust-valid-range = מ-{ $from } עד { $until }
trust-serial = מספר סידורי
trust-and-more = , ועוד { $n }

trust-managed-connections = מהימנה על ידי הארגון שלכם לחיבורים

trust-managed-smime = מהימנה על ידי הארגון שלכם ל-S/MIME

trust-managed-both = מהימנה על ידי הארגון שלכם לחיבורים ול-S/MIME

trust-dane-mismatch = { $host }:{ $port } הציג תעודה שרשומות ה-DANE שלו לא מזכירות; לא התחבר.

trust-dane-records-bogus = רשומות ה-DANE של { $host }:{ $port } נכשלו בבדיקות DNSSEC; לא התחבר.
