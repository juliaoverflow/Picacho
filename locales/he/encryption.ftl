# Picacho בעברית: תרגום של locales/en/encryption.ftl

encryption-never = אף פעם
encryption-1-year = שנה אחת
encryption-years = { $n } שנים
encryption-good = תקין
encryption-untrusted-no-trusted-authority-vouches-for = לא מהימן: אף רשות מהימנה אינה ערבה לתעודה

encryption-weak-a-key-in-its-chain-is-too-short = חלש: מפתח בשרשרת התעודות שלו קצר מכדי לסמוך עליו
encryption-unverified-the-message-doesnt-include-the = לא מאומת: ההודעה אינה כוללת את התעודה
encryption-revoked-the-certificate-was-withdrawn = נשלל: התעודה בוטלה
encryption-bad-the-signature-doesnt-match = לא תקין: החתימה אינה תואמת
encryption-expired = פג תוקפו { $date }
encryption-expires = יפוג תוקפו { $date }
encryption-your-key = המפתח שלכם
encryption-public-key = מפתח ציבורי
encryption-revoked = נשלל
encryption-no-name = (ללא שם)
encryption-revoked-2 = נשלל
encryption-your-key-2 = המפתח שלכם
encryption-found-automatically-checked-by-you = נמצא אוטומטית, נבדק על ידכם
encryption-found-automatically-not-checked-compare-the = נמצא אוטומטית, לא נבדק: השוו את טביעת האצבע עם הבעלים שלו
encryption-public-key-2 = מפתח ציבורי
encryption-remove-expiry = הסרת תפוגה
encryption-renew = חידוש…
encryption-show = הצגה
encryption-fingerprint = טביעת אצבע
encryption-check = בדיקה…
encryption-remove = הסרה
encryption-no-keys-yet = עדיין אין מפתחות.
encryption-openpgp-keys = מפתחות OpenPGP
encryption-import-keys = הוספת מפתחות
encryption-new-and-renewed-keys-expire = תוקף מפתחות חדשים ומחודשים פג:
encryption-import-keys-2 = ייבוא מפתחות…
encryption-create-a-key = יצירת מפתח
encryption-share-your-public-key = שיתוף המפתח הציבורי שלכם
encryption-save-public-keys = שמירת מפתחות ציבוריים…
encryption-publish-on-keys-openpgp-org = פרסום ב-keys.openpgp.org
encryption-export-for-wkd = ייצוא עבור WKD…
encryption-publish-on-keyserver = פרסום בשרת מפתחות…
encryption-ask-for-encrypted-replies = בקשת תשובות מוצפנות ({ $email })
encryption-find-keys = חיפוש מפתחות
encryption-looking = מחפש…
encryption-find-key = חיפוש מפתח
encryption-import-certificates = ייבוא תעודות
encryption-your-own-p12-pfx-with-the = ‎.p12 או ‎.pfx (עם הסיסמה שלמעלה), ‎.pem, ‎.crt או ‎.cer.
encryption-import-certificates-2 = ייבוא תעודות…
encryption-signers = חותמים
encryption-certificates-in-this-message = תעודות בהודעה הזו
encryption-this-message-carries-certificates =
    { $count ->
        [one] ההודעה הזו נושאת תעודה אחת
       *[other] ההודעה הזו נושאת { $count } תעודות
    }
encryption-imported-they-let-you-write-to = לאחר הייבוא הן מאפשרות לכתוב לבעליהן בהצפנה. הייבוא אינו ערב לדבר: כל אחד יכול לשלוח תעודה, ואמון בחתימה שלה ניתן רק כשהונפקה על ידי רשות שהמערכת שלכם בוטחת בה.
encryption-import-certificates-3 = ייבוא תעודות
encryption-revocation-lists-crl = רשימות שלילה (CRL)
encryption-lists-of-withdrawn-certificates-as-your = תעודות שבוטלו שמולן בודקים חתימות (‎.crl או ‎.pem).
encryption-revocation-lists = רשימות שלילה
encryption-revoked-3 = { $revoked } נשללו
encryption-an-unnamed-issuer = מנפיק ללא שם
encryption-add-revocation-lists = הוספת רשימות שלילה…
encryption-save-revocation-certificate = שמירת תעודת שלילה…
encryption-keep-it-somewhere-safe-away-from = שמרו אותה במקום בטוח, הרחק מהמכשיר הזה. ייבוא שלה, כאן או בכל אפליקציה, שולל את המפתח הזה לצמיתות: השתמשו בה רק אם המפתח אבד או שייתכן שמישהו אחר מחזיק בו.
encryption-autocrypt-setup-message = הודעת הגדרה של Autocrypt
encryption-your-encryption-key-from-another-mail = מפתח ההצפנה שלכם, מאפליקציית דואר אחרת
encryption-type-the-setup-code-that-app = הקלידו את קוד ההגדרה שהאפליקציה ההיא הציגה לכם (36 ספרות) כדי להשתמש כאן באותו מפתח.
encryption-import-key = ייבוא מפתח
encryption-import = ייבוא
encryption-isnt-an-armored-key-file = { $path } אינו קובץ מפתח משוריין.
encryption-imported-keys =
    { $n ->
        [one] מפתח אחד יובא
       *[other] { $n } מפתחות יובאו
    }
encryption-your-key-from-the-other-app = המפתח שלכם מהאפליקציה האחרת מוכן לשימוש
encryption-add-an-account-first-the-key = הוסיפו קודם חשבון: המפתח מיועד לכתובת שלו.
encryption-your-new-key-is-ready-save = המפתח החדש שלכם מוכן. שמרו את המפתח הציבורי שלכם כדי לשתף אותו.
encryption-renewed-share-your-public-key-again = חודש. שתפו שוב את המפתח הציבורי שלכם כדי שאחרים יראו את התאריך החדש.
encryption-the-fingerprints-match-the-key-is = טביעות האצבע תואמות: המפתח נבדק
encryption-key-marked-as-checked = המפתח סומן כנבדק
encryption-key-removed = המפתח הוסר
encryption-public-key-saved = המפתח הציבורי נשמר
encryption-revocation-certificate-saved-keep-it-somewhere = תעודת השלילה נשמרה. שמרו אותה במקום בטוח.
encryption-found-the-key-on-keys-openpgp = המפתח נמצא ב-keys.openpgp.org
encryption-enter-an-email-address-or-a = הזינו כתובת דואר אלקטרוני או טביעת אצבע של מפתח כדי לחפש אותו.
encryption-no-key-was-found-for = לא נמצא מפתח עבור { $email }.
encryption-found-the-key-for-on = המפתח עבור { $email } נמצא ב-{ $label }
encryption-found-another-key-for-on = נמצא מפתח אחר עבור { $email } ב-{ $label }. הוא מחליף את זה שהיה לכם.
encryption-imported-certificates =
    { $n ->
        [one] תעודה אחת יובאה
       *[other] { $n } תעודות יובאו
    }
encryption-without-an-email-address-an-authoritys =
    { $skipped ->
        [one] תעודה אחת ללא כתובת דואר אלקטרוני (של רשות) הושמטה
       *[other] { $skipped } תעודות ללא כתובת דואר אלקטרוני (של רשות) הושמטו
    }
encryption-imported-and-left-out = { $imported }; { $left_out }
encryption-add = הוספה
encryption-couldnt-be-added = לא ניתן היה להוסיף את { $path }.
encryption-added-revocation =
    { $n ->
        [one] רשימת שלילה אחת נוספה
       *[other] { $n } רשימות שלילה נוספו
    }
encryption-revocation-list-removed = רשימת השלילה הוסרה
encryption-certificate-removed = התעודה הוסרה
encryption-fingerprint-of = טביעת האצבע של { $who }
encryption-your-fingerprint = טביעת האצבע שלכם
encryption-check-2 = בדיקת { $who }
encryption-read-it-out-to-people-who = הקריאו אותה לאנשים שכותבים לכם בהצפנה, או תנו להם לסרוק את הקוד, כדי שידעו שהמפתח שברשותם הוא שלכם.
encryption-ask-them-for-their-fingerprint-in = בקשו מהם את טביעת האצבע שלהם (פנים אל פנים, בשיחה, או בכל מקום מלבד הדואר הזה) והשוו. אם הם מדביקים אותה אליכם, הדביקו אותה למטה.
encryption-fingerprint-2 = טביעת אצבע { $fingerprint }
encryption-qr-code-of-this-keys-fingerprint = קוד QR של טביעת האצבע של המפתח הזה
encryption-compare = השוואה
encryption-they-match-compared-in-person = הן תואמות (הושוו פנים אל פנים)
encryption-no-certificates-yet = עדיין אין תעודות.
encryption-expires-2 =
    { $who }, { $own ->
        [yes] התעודה שלכם
       *[no] תעודה
    }, יפוג תוקפה { $expires }
encryption-issued-by-expires = { $kind } · הונפקה על ידי { $issuer } · יפוג תוקפה { $expires }
encryption-s-mime-certificates = תעודות S/MIME
encryption-standard-v4 = רגיל (v4)
encryption-modern-v6 = מודרני (v6)

encryption-post-quantum-keys-are-readable-by = מעט אפליקציות דואר יכולות לקרוא כבר מפתחות פוסט-קוונטיים.

encryption-post-quantum = פוסט-קוונטי
encryption-cant-encrypt-to-it = אי אפשר להצפין אליו: { $algorithm }
encryption-key-type = סוג מפתח:
encryption-modern-keys-arent-yet-readable-by = אפליקציות דואר רבות עדיין לא יכולות לקרוא מפתחות מודרניים.
encryption-out-of-date-since-add-a = לא מעודכן מאז { $d }: הוסיפו חדש יותר
encryption-next-update = העדכון הבא { $d }
encryption-your-certificate-2 = התעודה שלכם
encryption-certificate = תעודה
encryption-an-unnamed-issuer-2 = מנפיק ללא שם
encryption-you-already-have-a-key-for = כבר יש לכם מפתח עבור { $email }.
encryption-no-key-with-that-fingerprint-was = לא נמצא מפתח עם טביעת האצבע הזו.
encryption-the-key-found-couldnt-be-read = לא ניתן היה לקרוא את המפתח שנמצא.
encryption-you-already-have-a-key-for-2 = כבר יש לכם מפתח עבור { $email } שייבאתם בעצמכם.
encryption-found-key-isnt-the-checked-one = המפתח שנמצא עבור { $email } אינו המפתח שיש לכם, שכבר נבדק. אם המפתח שלהם השתנה, הסירו קודם את הישן.
encryption-found-key-is-no-use = אי אפשר להצפין למפתח שנמצא עבור { $email }, ולכן המפתח שיש לכם נשאר.
encryption-found-key-is-gnupgs = מעט יישומים מלבד GnuPG קוראים את המפתח שנמצא עבור { $email }, ולכן המפתח שיש לכם נשאר.
encryption-from-autocrypt = מ-Autocrypt
encryption-reset-autocrypt = איפוס Autocrypt
encryption-reset-autocrypt-for = איפוס Autocrypt עבור מישהו
encryption-reset-autocrypt-caption = שוכח מה שכותרות Autocrypt בדואר שלו סיפרו ל-Picacho: אם הוא מעדיף דואר מוצפן, ומפתח ש-Autocrypt בלבד נתן. מפתחות שייבאתם, שנמצאו בדומיין שלו או בשרת מפתחות, או שנבדקו, נשארים. ההודעה הבאה שלו מתחילה מחדש.
encryption-enter-an-email-address-to-reset = הזינו את כתובת הדואר האלקטרוני שמצב ה-Autocrypt שלה יאופס.
encryption-autocrypt-reset = Autocrypt אופס עבור { $email }
encryption-autocrypt-nothing-to-reset = Autocrypt לא למד דבר על { $email }
