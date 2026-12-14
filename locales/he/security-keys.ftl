# Picacho בעברית: תרגום של locales/en/security-keys.ftl

security-keys-no-reader = אין קורא כרטיסים חכמים או מפתח אבטחה מחוברים.
security-keys-no-pcsc-service = שירות הכרטיסים החכמים אינו פועל (pcscd ב-Linux).
security-keys-no-card-in-reader = אין כרטיס בקורא.
security-keys-pcsc-error = שירות הכרטיסים החכמים השיב { $code }.
security-keys-no-pcsc-library = שירות הכרטיסים החכמים אינו מותקן ({ $error }). ב-Linux, התקינו את pcsc-lite והפעילו את pcscd; ב-Flatpak, Picacho זקוק לגישה אליו.
security-keys-not-on-this-device = מפתחות אבטחה דרך USB אינם זמינים במכשיר הזה.
security-keys-no-pinpad = קוראים עם לוח PIN משלהם אינם נתמכים.
security-keys-insert-the-card = חברו את מפתח האבטחה { $ident }.
security-keys-insert-the-token = חברו את מפתח האבטחה או הכניסו את הכרטיס החכם.
security-keys-enter-the-pin = הזינו את קוד ה-PIN של מפתח האבטחה.
security-keys-wrong-pin =
    { $tries ->
        [0] קוד ה-PIN שגוי, והמפתח חסם אותו. בטלו את החסימה באמצעות ה-PUK או קוד ה-PIN של המנהל שלו.
        [one] קוד ה-PIN שגוי. נותר ניסיון אחד לפני שהמפתח יחסום אותו.
       *[other] קוד ה-PIN שגוי. נותרו { $tries } ניסיונות לפני שהמפתח יחסום אותו.
    }
security-keys-the-card-refused-the-pin = מפתח האבטחה דחה את קוד ה-PIN. בטלו שוב את הנעילה.
security-keys-the-token-refused-the-pin = קוד ה-PIN שגוי. כל ניסיון שגוי נספר לקראת החסימה.
security-keys-the-pin-is-blocked = קוד ה-PIN חסום. בטלו את החסימה באמצעות הכלים של המפתח עצמו.
security-keys-unlock-to-use = בטלו את הנעילה של מפתח האבטחה { $name } כדי להשתמש בו.
security-keys-the-card-doesnt-sign = למפתח האבטחה הזה אין מפתח חתימה.
security-keys-the-card-holds-another-key = מפתח האבטחה מכיל מפתח אחר מזה שנוסף. הסירו אותו והוסיפו אותו שוב.
security-keys-the-certificate-isnt-the-cards = התעודה הזו אינה שייכת למפתחות שבמפתח האבטחה הזה.
security-keys-no-module-there = אין מודול PKCS#11 ב-{ $path }.
security-keys-module-wont-load = לא ניתן היה לטעון את מודול ה-PKCS#11: { $error }
security-keys-no-identity-on-the-token = במפתח האבטחה אין תעודת S/MIME עבור כתובת דואר אלקטרוני עם המפתח הפרטי שלה.
security-keys-the-key-isnt-on-the-token = המפתח הפרטי כבר אינו במפתח האבטחה.
security-keys-paste-the-certificate = Picacho לא מצא את התעודה של המפתח הזה (המפתח הציבורי שלו) כאן, בכתובת ה-URL של המפתח או ב-keys.openpgp.org. ייבאו אותה באמצעות "ייבוא מפתחות" (שיוצאה מ-GnuPG או מהאפליקציה של המפתח שלכם), ואז הוסיפו את מפתח האבטחה שוב.
security-keys-no-longer-added = מפתח האבטחה הזה כבר אינו מוסף.
security-keys-title = מפתחות אבטחה
security-keys-none-yet = עדיין אין מפתחות אבטחה. המפתחות שלכם ב-YubiKey, ב-Nitrokey או בכרטיס חכם חותמים ומפענחים שם, ולעולם לא עוזבים אותו.
security-keys-pin = PIN
security-keys-pin-caption = קוד ה-PIN של מפתח האבטחה, לביטול נעילה או להוספה שלו. הוא נשמר בזיכרון בלבד, עד 30 דקות ללא שימוש או עד ש-Picacho ננעל; קודי PIN שגויים נספרים לקראת חסימת המפתח.
security-keys-pin-placeholder = PIN
security-keys-openpgp-cards = כרטיסי OpenPGP
security-keys-openpgp-cards-caption = YubiKey, Nitrokey, Gnuk וכרטיסי OpenPGP אחרים, דרך שירות הכרטיסים החכמים. התעודה של המפתח שלכם נמצאת כאן, בכתובת ה-URL של הכרטיס או ב-keys.openpgp.org.
security-keys-find-cards = חיפוש מפתחות אבטחה
security-keys-looking = מחפש…
security-keys-no-new-cards = אין מחובר כרטיס OpenPGP שטרם נוסף.
security-keys-card-facts =
    { $ident } · { $tries ->
        [one] ניסיון PIN אחד נותר
       *[other] { $tries } ניסיונות PIN נותרו
    }
security-keys-add = הוספה
security-keys-added = { $name } נוסף
security-keys-pkcs11 = אסימוני PKCS#11 (S/MIME)
security-keys-pkcs11-caption = מודול PKCS#11, כמו של OpenSC או ykcs11 של Yubico, מגיע אל תעודות ה-S/MIME שבכרטיס חכם או ב-PIV של YubiKey.
security-keys-pkcs11-found = מודול PKCS#11, כמו של OpenSC או ykcs11 של Yubico, מגיע אל תעודות ה-S/MIME שבכרטיס חכם או ב-PIV של YubiKey. נמצאו כאן: { $modules }
security-keys-module-placeholder = נתיב למודול PKCS#11
security-keys-add-from-token = הוספת תעודות
security-keys-certificates-added =
    { $count ->
        [one] תעודה אחת נוספה
       *[other] { $count } תעודות נוספו
    }
security-keys-kind-openpgp = כרטיס OpenPGP
security-keys-kind-smime = אסימון S/MIME
security-keys-locked = נעול
security-keys-unlocked = פתוח
security-keys-unlock = ביטול נעילה
security-keys-unlock-named = ביטול נעילה של { $name }
security-keys-lock = נעילה
security-keys-remove = הסרה
security-keys-message-needs-key = ההודעה הזו מוצפנת עבור מפתח האבטחה שלכם. הזינו את קוד ה-PIN שלו כדי לקרוא אותה.
security-keys-on-key = ב-{ $name }

security-keys-piv-pin-length = קוד PIN של PIV הוא באורך של 6 עד 8 תווים. הוא לא נשלח, ולכן לא נוצל ניסיון.

security-keys-piv-card-refused = כרטיס ה-PIV סירב לפעולה ({ $code }).

security-keys-piv-unsupported-key = המפתח בכרטיס ה-PIV הוא מסוג ש-S/MIME אינו יכול להשתמש בו כאן (RSA של 1024 עד 4096 סיביות, או EC P-256 או P-384).

security-keys-piv-yubikey = YubiKey { $serial }

security-keys-piv-card = כרטיס PIV { $serial }

security-keys-already-added = האישורים שבמפתחות האבטחה המחוברים כבר נוספו. כדי להוסיף מפתח נוסף, חברו אותו.

security-keys-no-answer = מפתח האבטחה הפסיק להגיב.

security-keys-connection-lost = החיבור למפתח האבטחה אבד. חברו אותו שוב.

security-keys-reader-error = קורא הכרטיסים דיווח על שגיאה ({ $code }).

security-keys-reader-unsupported = קורא הכרטיסים הזה לא נתמך. מפתחות אבטחה כמו YubiKey או Nitrokey נתמכים.

security-keys-busy = מפתח האבטחה עסוק. נסו שוב.

security-keys-cancelled = בוטל.

security-keys-hold-to-device = קרבו את מפתח האבטחה לחלק העליון של ה-iPhone.

security-keys-none-found = לא נמצא מפתח אבטחה. קרבו אותו לטלפון או חברו אותו, ונסו שוב.

security-keys-none-found-nfc-off = לא נמצא מפתח אבטחה. חברו אותו, או הפעילו NFC וקרבו אותו לטלפון.

security-keys-waiting-hold = הניחו את מפתח האבטחה על גב הטלפון, או חברו אותו.

security-keys-waiting-plug-in = חברו את מפתח האבטחה.

security-keys-cancel = ביטול

security-keys-openpgp-cards-caption-phone = YubiKey, ‏Nitrokey וכרטיסי OpenPGP אחרים, מחוברים או מקורבים לטלפון. האישור של המפתח שלכם נמצא כאן, בכתובת ה-URL של הכרטיס או ב-keys.openpgp.org.

security-keys-piv = אישורי S/MIME‏ (PIV)

security-keys-piv-caption-phone = אישורי S/MIME ב-PIV של YubiKey או בכרטיס PIV אחר, מחובר או מקורב לטלפון.

security-keys-read-with-key = קריאה עם מפתח האבטחה

security-keys-message-needs-tap = ההודעה הזו מוצפנת למפתח האבטחה שלכם. חברו אותו או קרבו אותו לטלפון כדי לקרוא אותה.
