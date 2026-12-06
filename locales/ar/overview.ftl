# Picacho in Arabic: a community translation of locales/en/overview.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

overview-good-morning = صباح الخير
overview-good-afternoon = طاب يومك
overview-good-evening = مساء الخير
overview-brief-unread = { $count ->
    [one] رسالة واحدة غير مقروءة
    [two] رسالتان غير مقروءتين
    [few] { $count } رسائل غير مقروءة
    [many] { $count } رسالة غير مقروءة
   *[other] { $count } رسالة غير مقروءة
}
overview-brief-needs = { $count ->
    [one] أمر واحد يحتاج إليك
    [two] أمران يحتاجان إليك
    [few] { $count } أمور تحتاج إليك
    [many] { $count } أمرًا يحتاج إليك
   *[other] { $count } أمر يحتاج إليك
}
overview-brief-inbox = { $count ->
    [one] { $unread } بانتظارك في الوارد.
   *[other] { $unread } بانتظارك في الوارد.
}
overview-brief-inbox-and-needs = { $count ->
    [one] { $unread } بانتظارك في الوارد، ووجد آخر ملخص { $needs }.
   *[other] { $unread } بانتظارك في الوارد، ووجد آخر ملخص { $needs }.
}
overview-brief-read-but-needs = لا جديد لديك، لكن آخر ملخص وجد { $needs }.
overview-brief-all-read = كل ما في { $inbox } مقروء.
overview-brief-inbox-word = الوارد
overview-brief-all-quiet = لا جديد لديك. لا شيء بانتظارك اليوم.
overview-brief-replies = { $count ->
    [one] ردًّا
    [two] ردّين
    [few] { $count } ردود
    [many] { $count } ردًّا
   *[other] { $count } رد
}
overview-brief-overdue = { $count ->
    [one] { $all ->
        [one] تأخّر موعده
       *[other] تأخّر موعد واحد منها
    }
   *[other] تأخّرت مواعيد { $count } منها
}
overview-brief-waiting = أنت تنتظر { $replies }.
overview-brief-waiting-overdue = أنت تنتظر { $replies }، و{ $overdue }.
overview-brief-next-event = التالي هو { $event }.
overview-brief-event = { $title } { $when }
overview-brief-packages = { $count ->
    [one] طرد واحد
    [two] طردان
    [few] { $count } طرود
    [many] { $count } طردًا
   *[other] { $count } طرد
}
overview-brief-on-the-way = { $count ->
    [one] { $packages } في الطريق إليك.
   *[other] { $packages } في الطريق إليك.
}
overview-brief-on-the-way-due = { $count ->
    [one] { $packages } في الطريق إليك، ويصل { $when }.
   *[other] { $packages } في الطريق إليك، وأولها يصل { $when }.
}
overview-brief-snoozed-link = { $count ->
    [one] رسالة غافية واحدة
    [two] رسالتان غافيتان
    [few] { $count } رسائل غافية
    [many] { $count } رسالة غافية
   *[other] { $count } رسالة غافية
}
overview-brief-snoozed = { $count ->
    [one] { $snoozed } تعود { $when }.
   *[other] { $snoozed } تعود هذا الأسبوع، وأولها { $when }.
}
overview-brief-spent = { $count ->
    [one] أنفقت { $amount } هذا الشهر، في إيصال واحد.
    [two] أنفقت { $amount } هذا الشهر، في إيصالين.
    [few] أنفقت { $amount } هذا الشهر، في { $count } إيصالات.
    [many] أنفقت { $amount } هذا الشهر، في { $count } إيصالًا.
   *[other] أنفقت { $amount } هذا الشهر، في { $count } إيصال.
}

overview-brief-trip-starts = تبدأ { $trip } { $when }.

overview-brief-trip-under-way = بدأت { $trip }.

overview-brief-trip-to = رحلتك إلى { $place }

overview-brief-next-trip = رحلتك القادمة
overview-brief-when-at = في { $time }
overview-brief-when-today = اليوم
overview-brief-when-tomorrow = غدًا
overview-brief-when-tomorrow-at = غدًا في { $time }
overview-brief-when-on = في { $date }
overview-brief-when-on-at = في { $date } في { $time }
overview-coming-up = قريبًا
overview-nothing-scheduled = لا شيء في تقويمك خلال الأسبوعين القادمين.
overview-all-day = طوال اليوم
overview-tomorrow = غدًا
overview-back-soon = عادت من الغفوة
overview-open-calendar = فتح التقويم
overview-waiting-for-replies = بانتظار الردود
overview-waiting-meta = { $count ->
    [one] رسالة واحدة
    [two] رسالتان
    [few] { $count } رسائل
    [many] { $count } رسالة
   *[other] { $count } رسالة
}
overview-waiting-meta-overdue = { $count ->
    [one] رسالة واحدة
    [two] رسالتان
    [few] { $count } رسائل
    [many] { $count } رسالة
   *[other] { $count } رسالة
} · { $overdue } متأخرة
overview-to-sent = إلى { $to } · أُرسلت { $sent }
overview-overdue-tag = متأخرة
overview-remind = ذكّرني { $when }
overview-more = { $count ->
    [one] واحدة أخرى
    [two] اثنتان أخريان
    [few] { $count } أخرى
    [many] { $count } أخرى
   *[other] { $count } أخرى
}
overview-open-waiting = فتح «بانتظار الرد»
overview-inbox-activity = نشاط الوارد
overview-last-two-weeks = آخر 14 يومًا
overview-this-week = { $count ->
    [one] رسالة في آخر 7 أيام
    [two] رسالتان في آخر 7 أيام
    [few] رسائل في آخر 7 أيام
    [many] رسالة في آخر 7 أيام
   *[other] رسالة في آخر 7 أيام
}
overview-vs-last-week = { $percent }٪ مقارنة بالأسبوع الماضي
overview-day-count = { $day }: { $count ->
    [one] رسالة واحدة
    [two] رسالتان
    [few] { $count } رسائل
    [many] { $count } رسالة
   *[other] { $count } رسالة
}
overview-top-senders = من كتب أكثر
overview-no-mail-lately = لا بريد جديدًا في آخر أسبوعين.
