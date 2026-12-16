# Picacho in Arabic: a community translation of locales/en/notify.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

notify-new-messages = { $count ->
        [1] رسالة جديدة
        [2] رسالتان جديدتان
       *[other] { $count } رسائل جديدة
    }
notify-a-snoozed-message-is-back-in = عادت رسالة غافية إلى الوارد
notify-snoozed-messages-are-back-in-the = عادت { $count } رسائل غافية إلى الوارد
notify-back-from-snooze = عادت من الغفوة
notify-scheduled-message-sent = أُرسلت الرسالة المجدولة
notify-no-reply-yet = لا رد بعد
notify-a-message-without-a-reply = رسالة تنتظر ردها بلا رد
notify-messages-without-a-reply = { $count } رسائل تنتظر ردها بلا رد
notify-to = { $subject } — إلى { $to }
notify-a-scheduled-message-wasnt-sent = لم تُرسل رسالة مجدولة
notify-its-in-drafts = وهي في المسودات.
notify-its-in-drafts-2 = { $subject }: { $error } وهي في المسودات.
notify-no-subject = (بلا موضوع)
notify-upcoming-event = حدث قادم
notify-calendar = التقويم
notify-open = فتح
notify-actions = الإجراءات
notify-mark-as-read = تعليم كمقروءة
notify-archive = أرشفة
notify-delete = حذف
notify-reply = رد
notify-join-meeting = انضمام إلى الاجتماع
notify-mark-all-as-read = تعليم الكل كمقروء
notify-archive-all = أرشفة الكل
notify-delete-all = حذف الكل
notify-the-account-is-gone = لم يعد الحساب موجودًا
notify-digest-title = ملخصك · { $day }
notify-digest-ready = { $count ->
    [one] ملخصك لمحادثة أو رسالة واحدة جاهز.
   *[other] ملخصك لـ { $count } من المحادثات والرسائل جاهز.
}
notify-digest-ready-needs = { $needs ->
    [one] ملخصك لـ { $count } من المحادثات والرسائل جاهز؛ واحدة منها تحتاج إليك.
   *[other] ملخصك لـ { $count } من المحادثات والرسائل جاهز؛ { $needs } منها تحتاج إليك.
}
notify-outbox-message-sent = أُرسلت رسالة من صندوق الصادر
notify-an-outbox-message-wasnt-sent = تعذّر إرسال رسالة في صندوق الصادر
notify-its-in-the-outbox = وهي بانتظار الإرسال في صندوق الصادر.
notify-its-in-the-outbox-2 = { $subject }: { $error } وهي بانتظار الإرسال في صندوق الصادر.

notify-picacho-is-locked-with-a-security-key = Picacho مقفل بمفتاح أمان

notify-open-picacho-and-unlock-it = لن يُتحقق من البريد حتى تفتح Picacho وتفتح قفله بمفتاح الأمان.

notify-keep-in-touch = البقاء على تواصل
notify-keep-in-touch-one = حان وقت مراسلة { $name }
notify-keep-in-touch-many = { $count } أشخاص لمعاودة التواصل معهم
notify-keep-in-touch-someone = حان وقت مراسلة شخص تبقى على تواصل معه
notify-contacts = جهات الاتصال

notify-dismiss = تجاهل

notify-snooze-minutes = غفوة 10 دقائق
