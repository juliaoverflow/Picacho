# Picacho בעברית: תרגום של locales/en/server-extras.ftl

server-extras-show = הצגה
server-extras-save = שמירה
server-extras-remove = הסרה
server-extras-cancel = ביטול
server-extras-edit = עריכה
server-extras-check = בדיקה
server-extras-folder-notes = הערות על תיקיות
server-extras-folder-notes-caption = הערות שהשרת שומר על התיקיות של החשבון הזה, שנכתבו כאן או באפליקציות דואר אחרות.
server-extras-no-folder-has-a-note = לאף תיקייה אין הערה.
server-extras-junk-filter = מסנן לדואר שהועבר לזבל
server-extras-junk-filter-caption = מסנן בשרת (לפי שמו) שרץ בכל פעם שדואר מועבר לזבל, כמו מסנן שמלמד את מסנן הספאם של השרת.

server-extras-junk-filter-now = השרת מריץ את “{ $script }” בכל פעם שדואר מועבר לזבל.
server-extras-filter-name = שם המסנן
server-extras-write-the-filters-name = כתבו קודם את שם המסנן.
server-extras-junk-filter-saved = המסנן רץ עכשיו על דואר שמועבר לזבל.
server-extras-junk-filter-removed = כעת אף מסנן לא רץ על דואר שמועבר לזבל.
server-extras-saved-searches-on-the-server = חיפושים שמורים בשרת
server-extras-saved-searches-caption = חיפושים ששמורים בשרת של החשבון הזה, שם גם אפליקציות דואר אחרות מוצאות אותם: העתיקו לשם את החיפושים השמורים שלכם, והריצו אחד על תיקייה מתפריט המסננים של רשימת ההודעות.
server-extras-copy-to-server = העתקה לשרת

server-extras-copied-searches =
    { $n ->
        [one] חיפוש אחד הועתק לשרת.
       *[other] { $n } חיפושים הועתקו לשרת.
    }
server-extras-mail-waiting-at-a-relay = דואר שממתין ברילאי
server-extras-relay-caption = עבור דומיין ששרת הדואר שלו עצמו אינו תמיד מחובר: הדואר שלו ממתין בשרת היוצא של החשבון הזה. כתבו את הדומיינים, מופרדים בפסיקים.

server-extras-relay-domains-now = דואר עבור { $domains } ממתין בשרת היוצא של החשבון הזה.
server-extras-relay-domains-saved = דומייני הרילאי נשמרו.
server-extras-ask-to-send-it = בקשת שליחה
server-extras-take-it-now = משיכה עכשיו
server-extras-the-relay-is-sending-it = הרילאי שולח הלאה את הדואר שממתין.

server-extras-took-relayed-mail =
    { $n ->
        [0] לא ממתין דואר.
        [one] הודעה אחת נמשכה לדואר הנכנס.
       *[other] { $n } הודעות נמשכו לדואר הנכנס.
    }

server-extras-tls-reports-for = דוחות TLS עבור { $domain }
server-extras-tls-reports-caption = האם שרתי דואר שמוסרים דואר לדומיין שלכם מתבקשים לדווח איך עברה ההצפנה (TLS-RPT).

server-extras-tls-reports-go-to = שרתי דואר שולחים את הדוחות שלהם אל { $to }.
server-extras-no-tls-reports = { $domain } אינו מבקש דוחות TLS. כדי לקבל אותם, פרסמו רשומת TXT ב-_smtp._tls.{ $domain } כמו “v=TLSRPTv1; rua=mailto:reports@{ $domain }”.
server-extras-add-note = הוספת הערה
server-extras-note = הערה
server-extras-the-server-kept-no-note = השרת לא שמר את ההערה.
server-extras-read-again = קריאה מחדש
server-extras-no-searches-are-kept-on-the-server = עדיין לא נשמרו חיפושים בשרת של החשבון הזה.

server-extras-kept-search-in-menu = בשרת: { $name }

server-extras-shared-search-in-menu = משותף בשרת: { $name }
server-extras-shared-with-everyone = משותף עם כולם
server-extras-the-server-kept-the-search = השרת לא הסיר את החיפוש.

server-extras-search-removed-from-the-server = “{ $name }” הוסר מהשרת.
