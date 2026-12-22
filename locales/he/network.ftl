# Picacho בעברית: תרגום של locales/en/network.ftl

sync-proxy-connection-failed = החיבור נכשל: { $error }
sync-proxy-auth-required = הפרוקסי מבקש שם משתמש וסיסמה
sync-proxy-auth-rejected = הפרוקסי לא קיבל את שם המשתמש והסיסמה
sync-proxy-refused = הפרוקסי סירב: { $reason }
sync-proxy-garbled = התשובה של הפרוקסי אינה כזו ש-Picacho מבין
sync-proxy-unsendable = אי אפשר לשלוח לפרוקסי את שם השרת או את פרטי הכניסה
sync-proxy-closed-early = הפרוקסי סגר את החיבור
sync-proxy-timed-out = הזמן הקצוב חלף
sync-proxy-proxy-unresolved = לא ניתן היה לפענח את שם הפרוקסי
sync-proxy-unresolved = לא ניתן היה לפענח את { $host }
sync-proxy-inside = { $host } מוביל למחשב הזה או לרשת שלו, שאסור לחיבור הזה להגיע אליהם
sync-proxy-could-not-connect = לא ניתן להתחבר אל { $host }:{ $port }: { $error }
sync-proxy-proxied-inside = { $host } לא התבקש דרך הפרוקסי, שעלול להגיע למחשב הזה או לרשת שלו (ראו הגדרות ← קריאה)
sync-proxy-through-failed = לא ניתן להתחבר אל { $host }:{ $port } דרך הפרוקסי { $proxy }: { $error }
sync-proxy-unsupported = לפרוקסי { $proxy } מתחברים באמצעות TLS, שחיבורי דואר אינם יכולים להשתמש בו
sync-proxy-socks-general-failure = כשל כללי
sync-proxy-socks-not-allowed = אינו מותר לפי הכללים שלו
sync-proxy-socks-network-unreachable = הרשת אינה זמינה
sync-proxy-socks-host-unreachable = השרת אינו זמין
sync-proxy-socks-connection-refused = החיבור נדחה על ידי השרת
sync-proxy-socks-ttl-expired = החיבור פג בדרך
sync-proxy-socks-command-not-supported = הוא אינו תומך בחיבור
sync-proxy-socks-address-not-supported = הוא אינו תומך בסוג הכתובת הזה
sync-proxy-socks-code = תשובה { $code }
sync-proxy-pac-bad-url = כתובת קובץ ה-PAC חייבת להתחיל ב-http://‎, https://‎ או file://‎.
sync-proxy-pac-too-large = קובץ ה-PAC גדול מ-1 MB.
sync-proxy-pac-unreadable = קובץ ה-PAC אינו JavaScript תקין: { $error }
sync-proxy-pac-no-function = בקובץ ה-PAC אין פונקציה FindProxyForURL.
sync-proxy-pac-too-slow = קובץ ה-PAC לקח זמן רב מדי להשיב.
sync-proxy-pac-timed-out = קובץ ה-PAC לא השיב בזמן.
sync-proxy-pac-busy = קובץ ה-PAC עסוק במענה לבקשות אחרות.
sync-proxy-pac-wedged = קובץ ה-PAC הפסיק להשיב.
sync-proxy-pac-stopped = העובד של קובץ ה-PAC נעצר.
sync-proxy-pac-failed = לא ניתן היה להשתמש בקובץ ה-PAC: { $error }
sync-proxy-problem-host = הזינו את שם השרת או הכתובת של הפרוקסי.
sync-proxy-problem-port = הזינו את היציאה של הפרוקסי (1–65535).
sync-proxy-problem-user = שם המשתמש ארוך מדי, או מכיל תווים שהפרוקסי אינו יכול לקבל (בפרוקסי HTTP אסור נקודתיים).
sync-proxy-problem-password = הסיסמה ארוכה מדי (255 בייטים לכל היותר), או מכילה שבירות שורה.
sync-proxy-problem-tor-host = הזינו את הכתובת ש-Tor מאזין בה, כמו 127.0.0.1.
sync-proxy-problem-tor-port = הזינו את יציאת ה-SOCKS של Tor: 9050, או 9150 עבור Tor Browser.
sync-proxy-problem-pac-url = הזינו את כתובת קובץ ה-PAC, המתחילה ב-http://‎, https://‎ או file://‎.
sync-proxy-problem-bypass = רשימת השרתים שפונים אליהם ישירות ארוכה מדי, או מכילה שבירות שורה או תווי בקרה אחרים.
sync-proxy-test-through = התחברתם אל { $server } דרך { $proxy }.
sync-proxy-test-direct = התחברתם אל { $server } ישירות (ההגדרות האלה אינן משתמשות בפרוקסי עבורו).
sync-proxy-test-reached = הגעתם לפרוקסי ב-{ $proxy }. הוסיפו חשבון כדי לבדוק חיבור שלם דרכו.
sync-proxy-test-unreachable = לא ניתן להגיע לפרוקסי ב-{ $proxy }: { $error }
sync-proxy-test-pac-loaded = קובץ ה-PAC נטען. הוסיפו חשבון כדי לבדוק חיבור שלם דרכו.
sync-proxy-test-nothing = ההגדרות האלה אינן משתמשות בפרוקסי משלהן.
network-proxy = פרוקסי
network-explained = החיבורים של Picacho, לשירותי אינטרנט ו(אלא אם תכבו זאת) לשרתי דואר, יכולים לעבור דרך פרוקסי. שרתים במחשב הזה, כמו Proton Mail Bridge, תמיד מגיעים אליהם ישירות.
network-mode-system = המערכת
network-mode-direct = ללא פרוקסי
network-mode-manual = ידני
network-mode-tor = Tor
network-mode-pac = אוטומטי (PAC)
network-system-web = בקשות אינטרנט משתמשות בפרוקסי של המערכת: { $proxy }.
network-system-web-none = למערכת אין פרוקסי מוגדר לבקשות אינטרנט.
network-system-mail = שרתי דואר משתמשים בפרוקסי ב-ALL_PROXY: { $proxy }.
network-system-mail-none = שרתי דואר מקבלים גישה ישירה: ALL_PROXY, ההגדרה לכל הפרוטוקולים, אינה מוגדרת (HTTP_PROXY ו-HTTPS_PROXY הם לבקשות אינטרנט בלבד).
network-direct-explained = כל השרתים מקבלים גישה ישירה, בלי קשר להגדרות הפרוקסי של המערכת.
network-kind = סוג
network-host = שרת
network-host-placeholder = proxy.example.com
network-port = יציאה
network-user = שם משתמש
network-password = סיסמה
network-optional = לא חובה
network-password-kept = סיסמה שמורה; השאירו את השדה ריק כדי לשמור אותה.
network-password-forgotten = הסיסמה השמורה תישכח כשתשמרו.
network-forget-password = שכחת הסיסמה
network-keep-password = שמירת הסיסמה
network-remote-dns = חיפוש שמות דרך הפרוקסי
network-remote-dns-caption = הפרוקסי מוצא את הכתובת של כל שרת, כך שה-DNS של המחשב הזה לא לומד לאילו שרתים Picacho מתחבר.
network-bypass = חיבור ישיר אל
network-bypass-caption = שרתים שלא עוברים דרך הפרוקסי, מופרדים בפסיקים: שמות (שם מכסה גם את תת-הדומיינים שלו), כתובות או טווחים כמו 10.0.0.0/8, ו-<local> לשמות ללא נקודה.
network-bypass-placeholder = intranet.example.com, 10.0.0.0/8, <local>
network-mail-too = שימוש עבור שרתי דואר
network-mail-too-caption = חיבורי IMAP, POP3, SMTP ו-ManageSieve עוברים גם הם דרך הפרוקסי, לא רק בקשות אינטרנט. פרוקסי HTTP חייב לאפשר CONNECT ליציאות הדואר.
network-tor-explained = Tor חייב לפעול במחשב הזה. כל חיבור עובר דרכו, כל שרת במעגל משלו, ושום דבר אינו עוקף אותו: אם Tor אינו פועל, דבר אינו מתחבר.
network-tor-host = הכתובת של Tor
network-tor-port = יציאת SOCKS
network-tor-port-caption = 9050 לשירות Tor, 9150 עבור Tor Browser.
network-tor-privacy = עם Tor, Picacho אינו מחפש שמות בעצמו, ולכן אינו בודק את רשומות ה-DKIM, ה-SPF וה-DMARC של שולחים או את רשומות ה-DANE של שרתים.
network-pac-url = כתובת קובץ PAC
network-pac-url-caption = קובץ התצורה האוטומטית של הפרוקסי שהרשת שלכם משתמשת בו (לרוב wpad.dat), בכתובת http://‎, https://‎ או file://‎. הוא תמיד נמשך ישירות.
network-pac-credentials = עבור פרוקסי שקובץ ה-PAC מציין ושמבקשים לדעת מי מתחבר:
network-pac-last-error = קובץ ה-PAC נכשל לאחרונה: { $error }. Picacho מתחבר ישירות עד שהוא יעבוד.
network-test = בדיקה
network-testing = בודק…
network-save = שמירה
network-saving = שומר…
network-saved = הגדרות הרשת נשמרו.
sync-proxy-kerberos-not-through-tor = כניסה באמצעות Kerberos אינה יכולה לעבור דרך Tor: ה-Kerberos של המערכת פונה בעצמו לשרתי התחום שלכם, וכך עוקף את Tor. בחרו הגדרה אחרת בהגדרות ← רשת, או היכנסו בדרך אחרת.
network-kerberos-tor = חשבונות שנכנסים באמצעות Kerberos אינם מתחברים דרך Tor: ה-Kerberos של המערכת יפנה לשרתי התחום שלכם בעקיפתו.
network-kerberos-direct = כניסה באמצעות Kerberos פונה לשרתי התחום שלכם לפי הגדרת ה-Kerberos של המערכת (krb5.conf, או תחום Windows), לא דרך הפרוקסי הזה; שרתי הדואר עצמם כן עוברים דרכו.
sync-proxy-pac-stopped-running = קובץ ה-PAC נעצר: הוא רץ זמן רב מדי או השתמש ביותר מדי זיכרון.
sync-proxy-pac-no-process = לא ניתן היה להפעיל תהליך להרצת קובץ ה-PAC: { $error }

## הגדרות הרשת של חשבון עצמו

network-applies-to = הגדרות עבור
network-applies-to-profile = כל החשבונות (הפרופיל)
network-account-own = { $account } (הגדרות משלו)
network-account-explained = { $account } יכול להתחבר בדרך משלו במקום בדרך של הפרופיל: דרך Tor או פרוקסי משלו, או ישירות לשרתים שלו, בזמן שהחשבונות האחרים שומרים על הגדרות הפרופיל.
network-accounts-own = חשבונות עם הגדרות משלהם: { $accounts }.
network-mode-profile = של הפרופיל
network-account-follows = { $account } פועל לפי הגדרות הפרופיל ({ $mode }).
network-account-everything = כל החיבורים של החשבון הזה עוברים בדרך הזו: לשרתי הדואר שלו ובקשות הרשת שלו.
network-proton-push-tor = התראות הפוש של Proton Mail אינן מגיעות דרך Tor: הן מגיעות בחיבור של Firebase עצמו, שיעקוף אותו. Picacho בודק במקום זאת אם הגיע דואר חדש.
sync-proxy-proton-push-not-through-tor = התראות הפוש של Proton Mail אינן יכולות לעבור דרך Tor: הן מגיעות בחיבור של Firebase עצמו, שיעקוף את Tor. Picacho בודק במקום זאת אם הגיע דואר חדש.
sync-proxy-webview-cannot-follow = Proton רוצה לוודא שזה אתם, אבל לא ניתן להציג כאן את הבדיקה בהגדרות הרשת האלה: החלון שלה אינו יכול להשתמש בפרוקסי שמבקש סיסמה, ובמערכת הזו באף פרוקסי. בחרו הגדרה אחרת בהגדרות ← רשת כדי להתחבר, ואז בחרו שוב בהגדרה הזו.

network-set-by-organization = הארגון שלכם קובע איך Picacho מתחבר, ולכן אי אפשר לשנות את ההגדרות האלה כאן.

network-organization-default = הארגון שלכם מציע את ההגדרות האלה; שמירת הגדרות משלכם מחליפה אותן.

network-doh-explained = חיפוש שמות שרתים דרך שירות מוצפן, כך שהרשת שלך לא תראה לאילו שרתים Picacho מתחבר.

network-doh-service = שירות

network-doh-off = כבוי (DNS של המערכת)

network-doh-custom = מותאם אישית

network-doh-address = כתובת

network-doh-address-caption = כתובת ה-https של השירות, למשל https://dns.example/dns-query.

network-doh-tor = כש-Tor פועל, Tor מחפש את השמות במקום.

network-encrypted-dns = DNS מוצפן

network-dns-protocol = פרוטוקול

network-dns-over-https = DNS על גבי HTTPS

network-dns-over-tls = DNS על גבי TLS

network-dot-address-caption = שם השירות, עם הפורט אם הוא לא 853, כמו dns.example או dns.example:853.

network-dns-over-quic = DNS על גבי QUIC

network-doh-network = שרת ה-DNS של הרשת שלי

network-doh-network-caption = מוצפן אם שרת ה-DNS של הרשת שלך מציע זאת, ואם לא, החיפוש נעשה כמו במצב כבוי.

network-dns-now-checking = בודק מה הרשת שלך מציעה…

network-dns-now-encrypted = מוצפן עכשיו, עם { $protocol }, דרך שרת ה-DNS של הרשת שלך ({ $resolver }).

network-dns-now-not-offered = לא מוצפן עכשיו: שרת ה-DNS של הרשת שלך לא מציע חיבור מוצפן ש-Picacho יכול להשתמש בו.

network-dns-now-unverified = לא מוצפן עכשיו: שרת ה-DNS של הרשת שלך מציע זאת, אבל Picacho לא הצליח לאמת שהשרת שייך לו.

network-dns-now-local = Picacho לא מצפין עכשיו: שרת DNS במחשב הזה עונה, ו-Picacho לא יכול לדעת אם הוא מצפין.
