# Picacho in Arabic: a community translation of locales/en/tray.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

tray-open-picacho = فتح Picacho

tray-desktop-widget = أداة سطح المكتب

tray-quit-picacho = إنهاء Picacho

tray-workspace = مساحة العمل

tray-no-unread = لا يوجد بريد غير مقروء

tray-unread =
    { $count ->
        [zero] لا توجد رسائل غير مقروءة
        [one] رسالة واحدة غير مقروءة
        [two] رسالتان غير مقروءتين
        [few] { $count } رسائل غير مقروءة
        [many] { $count } رسالة غير مقروءة
       *[other] { $count } رسالة غير مقروءة
    }

tray-in-workspace = { $unread } في { $name }
