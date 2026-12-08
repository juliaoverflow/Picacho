# Picacho בעברית: תרגום של locales/en/redirect.ftl

redirect-title = הפניית הודעה

redirect-menu = הפניה…
redirect-send = הפניה
redirect-to-placeholder = אל: כתובות, מופרדות בפסיקים
redirect-explained = ההודעה ממשיכה כמות שהיא: מאת { $sender }, עם הנושא, הטקסט והקבצים המצורפים ללא שינוי. הנמענים החדשים שלה יכולים לראות שהפניתם אותה, ותשובות נשלחות אל { $sender }.
redirect-service-cant = { $service } אינו יכול להפנות הודעות כמות שהן, ולכן ההודעה הזו נשלחת כקובץ מצורף להודעה חדשה מכם.
redirect-stays-encrypted = ההודעה הזו מוצפנת עבורכם: אם תופנה כמות שהיא, הנמענים החדשים שלה לא יוכלו לקרוא אותה.
redirect-account-gone = החשבון של ההודעה הזו כבר אינו ב-Picacho.
redirect-redirecting =
    { $count ->
        [1] מפנה אל { $to }
       *[other] מפנה אל { $count } כתובות: { $to }
    }
redirect-sent =
    { $count ->
        [1] הופנתה אל { $to }
       *[other] הופנתה אל { $count } כתובות: { $to }
    }
redirect-sent-as-attachment =
    { $count ->
        [1] נשלחה אל { $to } כקובץ מצורף
       *[other] נשלחה אל { $count } כתובות כקובץ מצורף: { $to }
    }
redirect-canceled = ההפניה בוטלה
redirect-failed = לא ניתן להפנות: { $error }

redirect-sent-encrypted = { $count ->
        [1] נשלחה אל { $to } כקובץ מצורף להודעה מוצפנת, כפי שכלל נמענים מחייב
       *[other] נשלחה אל { $count } כתובות כקובץ מצורף להודעה מוצפנת, כפי שכלל נמענים מחייב: { $to }
    }
