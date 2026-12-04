# Picacho in Arabic: a community translation of locales/en/outbox.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

outbox-title = صندوق الصادر
outbox-caption = تنتظر هنا الرسائل المرسلة دون اتصال وتُرسل فور توفر اتصال. افتح إحداها لتعديلها قبل إرسالها.
outbox-empty = لا شيء بانتظار الإرسال.
outbox-status = { $count ->
    [one] رسالة واحدة بانتظار الإرسال
    [two] رسالتان بانتظار الإرسال
    [few] { $count } رسائل بانتظار الإرسال
    [many] { $count } رسالة بانتظار الإرسال
   *[other] { $count } رسالة بانتظار الإرسال
}
outbox-status-failed = { $failed ->
    [one] { $count } في صندوق الصادر، واحدة لم تُرسل
    [two] { $count } في صندوق الصادر، اثنتان لم تُرسلا
    [few] { $count } في صندوق الصادر، { $failed } لم تُرسل
    [many] { $count } في صندوق الصادر، { $failed } لم تُرسل
   *[other] { $count } في صندوق الصادر، { $failed } لم تُرسل
}
outbox-to = إلى { $to }
outbox-waiting = بانتظار الاتصال منذ { $since }
outbox-waiting-tried = { $count ->
    [one] بانتظار منذ { $since }، جُرّب مرة واحدة: { $reason }
    [two] بانتظار منذ { $since }، جُرّب مرتين: { $reason }
    [few] بانتظار منذ { $since }، جُرّب { $count } مرات: { $reason }
    [many] بانتظار منذ { $since }، جُرّب { $count } مرة: { $reason }
   *[other] بانتظار منذ { $since }، جُرّب { $count } مرة: { $reason }
}
outbox-sending = جارٍ الإرسال…
outbox-failed = لم تُرسل: { $error }
outbox-send-now = إرسال الآن
outbox-try-again = حاول مرة أخرى
outbox-send-all = إرسال الكل الآن
outbox-edit = تحرير
outbox-move-to-drafts = نقل إلى المسودات
outbox-delete = حذف
outbox-being-sent = هذه الرسالة قيد الإرسال.
outbox-moved-to-drafts = نُقلت إلى المسودات. ولن تُرسل إلا عندما ترسلها مجددًا.
outbox-saved-offline = لا يوجد اتصال: تنتظر الرسالة في صندوق الصادر وتُرسل عند عودتك إلى الاتصال.
outbox-message-sent = أُرسلت رسالة من صندوق الصادر. { $notes }
outbox-couldnt-send = تعذّر إرسال رسالة في صندوق الصادر: { $error } وهي تنتظر هناك لتصلحها.
outbox-draft-waiting = في صندوق الصادر، بانتظار الاتصال · { $body }
outbox-draft-failed = في صندوق الصادر، لم تُرسل: { $send_error } · { $body }
outbox-banner-waiting = في صندوق الصادر: تُرسل فور توفر اتصال، ما لم تكن مفتوحة هنا.
outbox-banner-failed = في صندوق الصادر، لم تُرسل: { $send_error } عدّلها وأرسلها مجددًا.
