# Picacho בעברית: תרגום של locales/en/tasks.ftl

manage-tasks-no-subject = (ללא נושא)
manage-tasks-from-email = מאת { $from }, { $when }
manage-tasks-microsoft-to-do = Microsoft To Do ({ $email })
manage-tasks-google-tasks = Google Tasks ({ $email })
manage-tasks-only-outlook-and-google = רק לחשבונות Outlook שמשתמשים ב-Microsoft Graph ולחשבונות Google יש שירות משימות להוספה.
manage-tasks-this-account-keeps-only-tasks = החשבון הזה שומר משימות בלבד.
manage-tasks-not-a-task-list = זו אינה אחת מרשימות המשימות של החשבון הזה.
manage-tasks-the-service-didnt-say-which-task = שירות המשימות לא אמר איזו משימה יצר.
manage-tasks-exchange-tasks = משימות Exchange ({ $email })
manage-tasks-only-tasks-go-in-a-task-list = רק משימות נכנסות לרשימת משימות.
manage-tasks-give-the-list-a-name = תנו שם לרשימה.
manage-tasks-that-list-name-cant-be-used = שם רשימה הוא שורה אחת של 255 תווים לכל היותר.
manage-tasks-this-list-doesnt-repeat-tasks = משימות ברשימה הזו לא יכולות לחזור.

manage-tasks-repeat-needs-due = תנו למשימה תאריך יעד כדי שתחזור.
manage-tasks-this-account-cant-make-task-lists = אף אחד משירותי המשימות שלכם אינו מאפשר ל-Picacho ליצור רשימות משימות. Exchange, שרתי JMAP ששומרים משימות, Microsoft To Do ו-Google Tasks מאפשרים.
manage-tasks-this-list-cant-be-changed = אי אפשר לשנות כאן את שם הרשימה הזו או למחוק אותה: זו רשימה של השירות עצמו, או שהשירות אינו מאפשר ל-Picacho לשנות את הרשימות שלו.
manage-tasks-the-service-didnt-say-which-list = שירות המשימות לא אמר איזו רשימה יצר.
tasks-today = היום
tasks-upcoming = בקרוב
tasks-overdue = באיחור
tasks-all = הכול
tasks-completed = הושלמו
tasks-no-due-date = ללא תאריך יעד
tasks-priority = עדיפות
tasks-priority-none = ללא
tasks-priority-low = נמוכה
tasks-priority-medium = בינונית
tasks-priority-high = גבוהה
tasks-add-a-task = הוספת משימה
tasks-due-placeholder = יעד: 2026-11-24, ‎2026-11-24 17:00 או “tomorrow 5pm”
tasks-title = משימה
tasks-due = יעד
tasks-notes = הערות
tasks-tags = תגים
tasks-lists = רשימות
tasks-list = רשימה
tasks-write-the-due-date = כתבו את תאריך היעד כ-2026-11-24 או 2026-11-24 17:00, או במילים (“tomorrow 5pm”).
tasks-deleted = המשימה נמחקה
tasks-done = המשימה הושלמה
tasks-opened-again = “{ $summary }” שוב לביצוע
tasks-history-cleared = היסטוריית המשימות שהושלמו נוקתה
tasks-read =
    { $n ->
        [one] משימה אחת לביצוע
       *[other] { $n } משימות לביצוע
    }
tasks-read-from =
    { $n ->
        [one] משימה אחת לביצוע מ-{ $email }
       *[other] { $n } משימות לביצוע מ-{ $email }
    }
tasks-service-removed = שירות המשימות הוסר
tasks-set-up-a-task-list-first = הגדירו קודם מקום לשמירת משימות: שרת יומן בהגדרות ← יומן, או Microsoft To Do, Google Tasks או משימות של חשבון Exchange ב"משימות".
tasks-added-to-tasks = “{ $summary }” נוספה למשימות
tasks-reading = קורא…
tasks-read-now = קריאה עכשיו
tasks-new-task = משימה חדשה
tasks-new-subtask = תת-משימה חדשה של “{ $parent }”
tasks-add = הוספה
tasks-all-lists = כל הרשימות
tasks-unnamed-list = משימות
tasks-make-default-list = משימות חדשות נכנסות לרשימה הזו
tasks-no-task-lists = עדיין אין מקום ששומר משימות. חברו שרת יומן ששומר משימות בהגדרות ← יומן, או הוסיפו למטה Microsoft To Do, Google Tasks או משימות של חשבון Exchange.
tasks-nothing-today = אין דבר שמועד היעד שלו היום.
tasks-nothing-upcoming = אין דבר בקרוב.
tasks-nothing-overdue = אין דבר באיחור.
tasks-nothing-to-do = אין מה לעשות.
tasks-nothing-done = לא הושלמו כאן משימות לאחרונה.
tasks-mark-done = סימון “{ $summary }” כהושלמה
tasks-open-email = פתיחת ההודעה
tasks-open-link = פתיחת הקישור
tasks-open-linked-email = פתיחת ההודעה שממנה נוצרה המשימה
tasks-add-subtask = תת-משימה
tasks-done-on-in = הושלמה { $when } · { $list }
tasks-done-on = הושלמה { $when }
tasks-reopen = שוב לביצוע
tasks-clear-history = ניקוי היסטוריית המשימות שהושלמו
tasks-task-services = שירותי משימות
tasks-service-read = משימות לביצוע נקראות ממנו. נקרא לאחרונה: { $synced }.
tasks-google-tasks-caption = Google Tasks, עם הכניסה של החשבון הזה. Google מבקש פעם אחת גישה למשימות שלכם.
tasks-microsoft-to-do-caption = Microsoft To Do, עם הכניסה של החשבון הזה. Microsoft מבקש פעם אחת גישה למשימות שלכם.
tasks-add-google-tasks = הוספת Google Tasks
tasks-add-microsoft-to-do = הוספת Microsoft To Do
tasks-exchange-tasks-caption = המשימות של Exchange, עם הכניסה של החשבון הזה: תיקיית המשימות שלו ותיקיות המשימות שבתוכה, כולל משימות חוזרות.
tasks-add-exchange-tasks = הוספת משימות Exchange
tasks-repeat = חזרה
tasks-repeat-never = אף פעם
tasks-repeat-daily = יומית
tasks-repeat-weekly = שבועית
tasks-repeat-monthly = חודשית
tasks-repeat-yearly = שנתית
tasks-repeats = חוזרת
tasks-new-list = רשימה חדשה
tasks-rename-list = שינוי שם רשימה
tasks-delete-list = מחיקת רשימה
tasks-list-name = שם הרשימה
tasks-list-made = הרשימה “{ $name }” נוצרה
tasks-list-renamed = שם הרשימה שונה ל-“{ $name }”
tasks-list-deleted = הרשימה נמחקה
tasks-delete-list-title = מחיקת רשימה
tasks-delete-list-body = “{ $name }” והמשימות שלה יימחקו בשירות ששומר אותה. Exchange שומר אותן ב"פריטים שנמחקו".
tasks-add-to-tasks = הוספה למשימות
tasks-add-to-tasks-button = @הוספה למשימות
tasks-add-selection-to-tasks = הוספת הבחירה למשימות
sync-todo-steps-have-no-steps = Microsoft To Do שומר שלבים רק תחת משימות, לא תחת שלבים אחרים.
sync-ews-tasks-exchange-cant-repeat-so = Exchange אינו יכול לחזור על משימה בדרך הזו. הוא חוזר על משימות מדי יום, מדי שבוע בימים נבחרים, מדי חודש או מדי שנה ביום בחודש או ביום בשבוע (“יום שלישי השני”), עד תאריך או מספר פעמים.
sync-ews-tasks-a-repeating-task-needs-a-due-date = משימה חוזרת דורשת תאריך יעד.
sync-ews-tasks-exchange-has-no-tasks-folder = Exchange לא אמר היכן תיבת הדואר הזו שומרת משימות.
sync-ews-tasks-exchange-didnt-say-which-folder = Exchange לא אמר איזו תיקייה יצר.

tasks-status = סטטוס
tasks-status-not-started = טרם התחילה
tasks-status-in-progress = בתהליך
tasks-status-waiting = בהמתנה
tasks-status-failed = נכשלה
tasks-estimate-minutes = ~{ $minutes } דק׳
tasks-estimate-hours = ~{ $hours } שע׳
tasks-estimate-hours-minutes = ~{ $hours } שע׳ { $minutes } דק׳
tasks-estimate = משך משוער
tasks-estimate-none = ללא
tasks-layout = הצגת המשימות כ
tasks-layout-list = רשימה
tasks-layout-board = לוח
tasks-board-group-by = קיבוץ לפי
tasks-board-by-status = סטטוס
tasks-board-no-priority = ללא עדיפות
tasks-board-drop-here = אפשר לשחרר כאן משימות
tasks-board-nothing-here = אין משימות
tasks-board-show-all = הצגת כל ה־{ $n }
tasks-board-column = { $column }, { $n ->
    [one] משימה אחת
    [two] שתי משימות
   *[other] { $n } משימות
}
tasks-board-card-done = { $summary }, הושלמה
tasks-subtask-of = תת־משימה של { $parent }
tasks-subtasks = { $n ->
    [one] תת־משימה אחת
    [two] שתי תת־משימות
   *[other] { $n } תת־משימות
}
tasks-move-task = העברת “{ $summary }”
tasks-moved = “{ $summary }” הועברה אל { $column }
tasks-put-back = “{ $summary }” חזרה למקומה
tasks-board-still-saving = המשימות שהועברו לאחרונה עדיין נשמרות. אפשר להעביר את זו שוב בעוד רגע.
tasks-extract-action-items = חילוץ פריטי פעולה
tasks-added-action-items = { $count ->
    [one] פריט פעולה אחד התווסף למשימות
    [two] שני פריטי פעולה התווספו למשימות
   *[other] { $count } פריטי פעולה התווספו למשימות
}
tasks-added-action-items-but = { $count ->
    [one] פריט פעולה אחד התווסף למשימות; את השאר לא ניתן היה להוסיף: { $error }
    [two] שני פריטי פעולה התווספו למשימות; את השאר לא ניתן היה להוסיף: { $error }
   *[other] { $count } פריטי פעולה התווספו למשימות; את השאר לא ניתן היה להוסיף: { $error }
}
tasks-action-items-already-tasks = פריטי הפעולה של השיחה הזו כבר במשימות
tasks-no-action-items-found = לא נמצאו מועדים או פריטי פעולה בשיחה הזו
tasks-action-items-encrypted = לא נמצאו פריטי פעולה; הודעות מוצפנות הושארו בחוץ, כדי שהמילים שלהן לא ייכנסו למשימות שלכם
tasks-action-items-removed = { $count ->
    [one] המשימה הוסרה
    [two] שתי משימות הוסרו
   *[other] { $count } משימות הוסרו
}

tasks-reading-action-items = קורא את השיחה הזו בחיפוש אחר פריטי פעולה…

manage-tasks-this-list-isnt-shared-from-here = הרשימה הזו לא משותפת מכאן.
