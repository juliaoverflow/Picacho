# Picacho בעברית: תרגום של locales/en/plugins.ftl

plugins-title = תוספים
plugins-intro = תוספים מוסיפים לשונית לצד ההודעה, תגים להודעות וכפתורים לחלון הכתיבה. כל תוסף רץ מבודד מהקבצים והאפליקציות שלכם, ומקבל רק את מה שהוא מבקש למטה.
plugins-none = אין עדיין תוספים. התקינו תוסף מקובץ ה-zip שלו, או שימו את התיקייה שלו ב-{ $path }.
plugins-none-phone = אין עדיין תוספים. התקינו תוסף מקובץ ה-zip שלו.
plugins-install = התקנת תוסף…
plugins-show-folder = הצגת התיקייה
plugins-installed = { $name } הותקן. אפשרו אותו למטה כדי להשתמש בו.
plugins-problems = לא הותקנו
plugins-cant-read = { $id }: { $why }
plugins-adds = מוסיף { $slots }.
plugins-adds-panel = לשונית לצד הודעות
plugins-adds-badges = תגים על הודעות
plugins-adds-buttons = { $count ->
        [one] כפתור בחלון הכתיבה
        [two] שני כפתורים בחלון הכתיבה
       *[other] { $count } כפתורים בחלון הכתיבה
    }
plugins-newer-manifest = נבנה עבור Picacho חדש יותר (גרסת מניפסט { $version }).
plugins-needs-newer-picacho = נדרש Picacho { $version } ומעלה.
plugins-adds-rules = { $count ->
        [one] פעולה לכללים
        [two] שתי פעולות לכללים
       *[other] { $count } פעולות לכללים
    }
plugins-optional = אופציונלי
plugins-ask-title = לאפשר ל-{ $name } יותר?
plugins-ask-body = הוא מבקש: { $asks }.
plugins-ask-allow = אפשר
plugins-version = גרסה { $version }.
plugins-by = מאת { $author }.
plugins-version-by = גרסה { $version }, מאת { $author }.
plugins-changed = עודכן או מבקש יותר מאז שאפשרתם אותו. אפשרו אותו שוב כדי להשתמש בו.
plugins-permissions = הרשאות
plugins-asks-nothing = שום דבר מעבר למה שהוא מוסיף.
plugins-sees-envelope = לראות ממי ואל מי ההודעות, את הנושאים והתאריכים שלהן
plugins-reads-text = לקרוא את הטקסט של ההודעה שפתחתם
plugins-reads-draft = לקרוא את מה שאתם כותבים כשאתם לוחצים על הכפתורים שלו
plugins-writes-mark = לסמן הודעות כנקראו או כלא נקראו
plugins-writes-star = לסמן הודעות בכוכב
plugins-writes-label = להוסיף תוויות להודעות
plugins-writes-note = להוסיף להערות של הודעות
plugins-writes-compose = לכתוב בהודעה שאתם מחברים
plugins-connects-to = להתחבר אל { $hosts }
plugins-accounts = חשבונות שהוא רואה
plugins-settings = הגדרות
plugins-edit-settings = עריכת ההגדרות
plugins-save = שמירה
plugins-cancel = ביטול
plugins-settings-saved = ההגדרות נשמרו.
plugins-secret-saved = נשמר
plugins-not-set = לא הוגדר
plugins-setting-too-long = ההגדרה הזו ארוכה מדי.
plugins-remove = הסרה
plugins-remove-title = להסיר את { $name }?
plugins-remove-body = גם ההגדרות שלו ומה ששמר במכשיר הזה יימחקו.
plugins-panel-empty = אין מה להציג להודעה הזו.
plugins-try-again = ניסיון חוזר
plugins-turned-off = הארגון שלכם כיבה את התוספים.
plugins-not-installed = לא מותקן תוסף { $id }.
plugins-not-allowed = { $name } אינו מותר במכשיר הזה.
plugins-not-for-account = ל-{ $name } אין הרשאה לראות את הדואר של החשבון הזה.
plugins-changed-while-read = { $name } השתנה בזמן שנקרא. נסו שוב.
plugins-bad-answer = { $name } ענה משהו ש-Picacho לא יכול להשתמש בו.
plugins-too-much-work = { $name } לקח יותר מדי זמן ונעצר.
plugins-failed = { $name } נעצר עם שגיאה.
plugins-not-a-package = זו לא חבילת תוסף. היא צריכה plugin.json ו-plugin.wasm.
plugins-package-too-large = התוסף הזה גדול מדי.
plugins-bad-manifest = אי אפשר להשתמש ב-plugin.json שלו: { $why }
plugins-bad-module = אי אפשר להריץ את ה-plugin.wasm שלו: { $why }
