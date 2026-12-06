# Picacho in Arabic: a community translation of locales/en/read-aloud.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

read-aloud-read-message = القراءة بصوت عالٍ
read-aloud-read-digest = القراءة بصوت عالٍ
read-aloud-player = القراءة بصوت عالٍ
read-aloud-play = تشغيل
read-aloud-pause = إيقاف مؤقت
read-aloud-play-again = تشغيل مرة أخرى
read-aloud-previous = الجملة السابقة
read-aloud-next = الجملة التالية
read-aloud-stop = إيقاف القراءة
read-aloud-speed-value = { $speed }×
read-aloud-speed = السرعة: { $speed }
read-aloud-progress = { $at } من { $count }
read-aloud-preparing = جارٍ التحضير…
read-aloud-finished = انتهت القراءة.
read-aloud-shortcut-read = القراءة بصوت عالٍ أو الإيقاف المؤقت أو الاستئناف
read-aloud-shortcut-stop = إيقاف القراءة بصوت عالٍ
read-aloud-shortcut-faster = القراءة بصوت عالٍ أسرع
read-aloud-shortcut-slower = القراءة بصوت عالٍ أبطأ
read-aloud-settings = القراءة بصوت عالٍ
read-aloud-settings-speed = السرعة
read-aloud-settings-speed-explained = مدى سرعة قراءة الرسائل والملخصات بأصوات نظامك.
read-aloud-settings-quoted = قراءة النص المقتبس والتواقيع
read-aloud-settings-quoted-explained = قراءة الرسالة السابقة التي يقتبسها الرد أيضًا، وتوقيع المرسل.
read-aloud-from = من { $sender }.
read-aloud-subject = الموضوع: { $subject }.
read-aloud-no-subject = بلا موضوع
read-aloud-received = وصلت في { $date } الساعة { $time }.
read-aloud-sent = أُرسلت في { $date } الساعة { $time }.
read-aloud-no-text = لا تحتوي هذه الرسالة على نص.
read-aloud-attachments = { $count ->
    [zero] لا مرفقات فيها.
    [one] فيها مرفق واحد.
    [two] فيها مرفقان.
    [few] فيها { $count } مرفقات.
    [many] فيها { $count } مرفقًا.
   *[other] فيها { $count } مرفق.
}
read-aloud-has-attachments = فيها مرفقات.
read-aloud-link = رابط إلى { $site }
read-aloud-cut = الباقي أطول من أن يُقرأ بصوت عالٍ.
read-aloud-digest-title = الملخص اليومي، { $day }
read-aloud-digest-count = { $category }: { $count }
read-aloud-message-gone = لم تعد الرسالة موجودة هنا.
read-aloud-unavailable = القراءة بصوت عالٍ غير متاحة على هذا الجهاز.
read-aloud-no-voices = لا يوجد صوت على هذا الجهاز للقراءة به. أضف صوتًا من إعدادات الكلام في نظامك.
read-aloud-no-sound = لا يوجد مخرج صوت للقراءة بصوت عالٍ.
read-aloud-synthesis-failed = تعذّر على صوت نظامك قراءة هذا.
read-aloud-install-dispatcher = تستخدم القراءة بصوت عالٍ Speech Dispatcher. ثبّته (حزمة speech-dispatcher) مع صوت مثل espeak-ng.
read-aloud-flatpak-needs-dispatcher = تستخدم القراءة بصوت عالٍ Speech Dispatcher على هذا الحاسوب. ثبّته (حزمة speech-dispatcher) مع صوت مثل espeak-ng، ثم شغّله.
read-aloud-dispatcher-address = عنوان Speech Dispatcher ‏(SPEECHD_ADDRESS) ليس عنوانًا يمكن لـ Picacho استخدامه: يجب أن يكون مقبسًا على هذا الحاسوب.
read-aloud-dispatcher-gone = توقف Speech Dispatcher.
read-aloud-dispatcher-silent = لم يستجب Speech Dispatcher.
read-aloud-dispatcher-refused = رفض Speech Dispatcher: { $reason }
