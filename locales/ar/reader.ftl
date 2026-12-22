# Picacho in Arabic: a community translation of locales/en/reader.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

reader-names-and-more = { $count ->
        [one] { $names } وواحد آخر
        [two] { $names } واثنان آخران
        [few] { $names } و{ $shown } آخرون
        [many] { $names } و{ $shown } آخرًا
       *[other] { $names } و{ $shown } آخر
    }
reader-message = الرسالة
reader-messages-selected = { $count ->
        [one] تم تحديد رسالة واحدة
        [two] تم تحديد رسالتين
        [few] تم تحديد { $shown } رسائل
        [many] تم تحديد { $shown } رسالة
       *[other] تم تحديد { $shown } رسالة
    }
reader-unread-from = { $count ->
       *[other] { $shown } غير مقروءة · من { $who }
    }
reader-from = من { $who }
reader-mark-as-read = تعليم كمقروءة
reader-mark-as-unread = تعليم كغير مقروءة
reader-unstar = إزالة النجمة
reader-star = نجمة
reader-archive = أرشفة
reader-move-to-inbox = نقل إلى الوارد
reader-move-to-spam = نقل إلى البريد العشوائي
reader-move-to-trash = نقل إلى سلة المهملات
reader-move-to-folder = نقل إلى مجلد…
reader-copy-to-folder = نسخ إلى مجلد…
reader-clear-selection = مسح التحديد
reader-no-message-selected = لم تُحدَّد أي رسالة
reader-message-actions = إجراءات الرسالة
reader-back-to-messages = @العودة إلى الرسائل
reader-reply = رد
reader-reply-all = @رد على الجميع
reader-reply-all-2 = رد على الجميع
reader-reply-list = @رد على القائمة
reader-reply-list-2 = رد على القائمة
reader-mailing-list = القائمة البريدية
reader-list-help = مساعدة
reader-list-subscribe = اشتراك
reader-list-unsubscribe = إلغاء الاشتراك
reader-list-post = نشر
reader-list-owner = المالك
reader-list-archive = الأرشيف
reader-list-on-the-web = { $kind } (ويب)
reader-list-by-email = { $kind } (بريد إلكتروني)
reader-view-in-archive = عرض في الأرشيف
reader-forward = إعادة توجيه
reader-open-in-new-window = @فتح في نافذة جديدة
reader-archive-message = @أرشفة الرسالة
reader-snooze-until = @غفوة حتى…
reader-remind-me-if-no-reply = @ذكّرني إن لم يأتِ رد…
reader-mark-read-unread = @تعليم كمقروءة / غير مقروءة
reader-move-to-trash-2 = @نقل إلى سلة المهملات
reader-delete-permanently = @حذف نهائيًا…
reader-preview = معاينة
reader-save = حفظ
reader-failed = فشل
reader-delayed = متأخر
reader-delivered = سُلّم
reader-relayed = رُحِّل
reader-expanded = موسَّع
reader-transferred = مُرِّر
reader-opaque = غير معروف
reader-unknown = غير معروف
reader-delivery-report = تقرير التسليم
reader-this-message-is-encrypted = هذه الرسالة مشفّرة
reader-enter-your-pinal-password-to-read = أدخل كلمة مرور Pinal لقراءة البريد المشفّر على هذا الجهاز. بعد إعادة ضبط كلمة المرور، استخدم كلمة مرورك السابقة أو مفتاح الاسترداد.
reader-password-or-recovery-key = كلمة المرور أو مفتاح الاسترداد
reader-unlocking = جارٍ فتح القفل…
reader-unlock = فتح القفل
reader-loading-message = جارٍ تحميل الرسالة…
reader-hide-details = إخفاء التفاصيل
reader-show-details = إظهار التفاصيل
reader-message-details = تفاصيل الرسالة
reader-checking-the-sender = جارٍ التحقق من المرسل…
reader-check-sender = التحقق من المرسل
reader-looks-up-spf-dkim-and-dmarc = يبحث عن SPF وDKIM وDMARC وشعار العلامة التجارية؛ ويستطيع DNS الخاص بالمرسل أن يرى وقت ذلك.
reader-couldnt-check-the-sender-no-dns = تعذّر التحقق من المرسل (لا رد من DNS)
reader-show-raw = إظهار المصدر الخام
reader-light-email = بريد فاتح
reader-dark-email = بريد داكن
reader-formatted = منسّق
reader-show-the-senders-formatting = إظهار تنسيق المرسل
reader-plain-text = نص عادي
reader-show-the-plain-text-version = إظهار نسخة النص العادي
reader-remote-images-and-styles-load-from = تُحمَّل الصور والأنماط البعيدة من خوادم المرسل
reader-remote-images-are-blocked-so-senders = الصور البعيدة محظورة حتى لا يعرف المرسلون أنك فتحت هذه الرسالة
reader-remote-images = الصور البعيدة

reader-trackers-blocked = { $count ->
        [zero] لم تُحظر أي صورة تتبع مخفية
        [one] حُظرت صورة تتبع مخفية واحدة تُعلم المرسل بموعد فتحك لهذه الرسالة
        [two] حُظرت صورتا تتبع مخفيتان تُعلمان المرسل بموعد فتحك لهذه الرسالة
        [few] حُظرت { $shown } صور تتبع مخفية تُعلم المرسل بموعد فتحك لهذه الرسالة
        [many] حُظرت { $shown } صورة تتبع مخفية تُعلم المرسل بموعد فتحك لهذه الرسالة
       *[other] حُظرت { $shown } صورة تتبع مخفية تُعلم المرسل بموعد فتحك لهذه الرسالة
    }

reader-trackers-blocked-from = { $count ->
        [zero] لم يُحظر أي متتبع: { $providers }
        [one] حُظر متتبع واحد يُعلم المرسل بموعد فتحك لهذه الرسالة: { $providers }
        [two] حُظر متتبعان يُعلمان المرسل بموعد فتحك لهذه الرسالة: { $providers }
        [few] حُظرت { $shown } متتبعات تُعلم المرسل بموعد فتحك لهذه الرسالة: { $providers }
        [many] حُظر { $shown } متتبعًا يُعلم المرسل بموعد فتحك لهذه الرسالة: { $providers }
       *[other] حُظر { $shown } متتبع يُعلم المرسل بموعد فتحك لهذه الرسالة: { $providers }
    }

reader-trackers-separator = { "، " }

reader-trackers-sites-you-blocked = مواقع حظرتها

reader-trackers-your-address = صور تحمل عنوان بريدك الإلكتروني
reader-view-headers = عرض الترويسات
reader-view-html = عرض HTML
reader-view-raw = عرض المصدر الخام
reader-couldnt-verify-the-signing-key-may = تعذّر التحقق (قد يكون مفتاح التوقيع قد تغيّر منذ ذلك الحين)
reader-with-domain = { $to_uppercase } مع النطاق { $d }
reader-not-checked-use-check-sender-in = لم يُتحقق (استخدم «التحقق من المرسل» في تفاصيل الرسالة)
reader-not-recorded = غير مسجّل
reader-message-id = معرّف الرسالة
reader-created-at = أُنشئت في
reader-from-2 = من
reader-sent-by = أرسلها
reader-to = إلى
reader-subject = الموضوع
reader-domain-asks-to-failures = { $verdict } (يطلب النطاق { $p } الإخفاقات)
reader-note = ملاحظة
reader-only-the-start-of-the-message = بداية الرسالة فقط موقّعة؛ وقد يكون النص بعدها أُضيف.
reader-security = الأمان
reader-copy-to-clipboard = نسخ إلى الحافظة
reader-download-raw = تنزيل المصدر الخام
reader-this-message-has-no-html-part = ليس في هذه الرسالة جزء HTML؛ فهي نص عادي.
reader-suggested-replies = الردود المقترحة
reader-suggested-by-local-ai-right-click = اقترحها الذكاء الاصطناعي المحلي. انقر بزر الفأرة الأيمن لإيقاف اقتراحه.
reader-couldnt-verify-key-may-have-changed = تعذّر التحقق من { $name } (قد يكون المفتاح قد تغيّر)
reader-conversation-messages = المحادثة · { $count } رسائل
reader-to-2 = إلى { $to }
reader-more-messages = { $hidden } رسائل أخرى
reader-to-undisclosed-recipients = إلى مستلمين غير معلنين
reader-to-cc = إلى { $to } · نسخة إلى { $cc }
reader-cc-only = إلى مستلمين غير معلنين · نسخة إلى { $cc }
reader-this-message-has-no-text-body = ليس لهذه الرسالة متن نصي.
reader-hide-quoted-text = إخفاء النص المقتبس
reader-show-quoted-text = إظهار النص المقتبس
reader-show-mail-labeled = إظهار البريد المصنَّف «{ $shown }»
reader-me = أنا
reader-server-check = الخادم:
reader-the-server-verified-the-signature = تحقق خادم البريد من توقيع S/MIME.
reader-the-server-found-the-signature-isnt-valid = وجد خادم البريد أن توقيع S/MIME غير صالح.
reader-signed-the-server-hasnt-checked-it = موقّعة بـ S/MIME؛ لم يتحقق منها خادم البريد بعد.
reader-the-server-couldnt-check-the-signature = تعذّر على خادم البريد التحقق من التوقيع.
reader-tls-report = تقرير TLS
reader-tls-report-from = تقرير TLS من { $organization }، من { $start } إلى { $end }
reader-tls-report-no-policy = بلا سياسة
reader-tls-report-sessions = { $successes } سُلّمت عبر TLS، و{ $failures } فشلت
reader-converted-by = { $known ->
        [both] حوّل { $by } جزءًا في { $date }، من { $was } إلى { $now }.
        [date] حوّل { $by } جزءًا في { $date }، من { $was }.
        [now] حوّل { $by } جزءًا من { $was } إلى { $now }.
       *[neither] حوّل { $by } جزءًا من { $was }.
    }
reader-converted-a-server = خادم
reader-converted-another-form = صيغة أخرى
reader-remote-content-for-this-sender = المحتوى البعيد لهذا المرسل

reader-thread-show-as-tree = شجرة

reader-thread-show-by-date = حسب التاريخ

# The open message, where a conversation's tree lists it
reader-thread-reading = تقرؤها الآن

# A hunk of a patch in a message, quoted alone in a reply to comment under it
reader-quote-hunk = اقتباس في الرد

reader-copy-hunk = نسخ المقطع

reader-hunk-copied = نُسخ المقطع

reader-hunk-too-large-to-copy = المقطع أكبر من أن تتسع له حافظة Android

reader-patch-more-lines = { $count } أسطر أخرى من الرقعة

# Bidirectional control characters ("Trojan Source") in a patch
reader-patch-reordering = تحتوي هذه الرقعة على { $count } من المحارف التي تعيد ترتيب النص، وقد تُخفي ما يفعله التغيير. تُعرض برموزها.

reader-dmarc-report = تقرير DMARC
reader-dmarc-report-from = تقرير DMARC من { $organization } عن { $domain }، من { $start } إلى { $end }
reader-dmarc-report-totals = عدد الرسائل: { $messages }. اجتاز DMARC: { $passed }، ولم يجتزه: { $failed } (في الحجر: { $quarantined }، مرفوض: { $rejected })
reader-dmarc-report-policy = سياسة النطاق للبريد الذي لا يجتاز التحقق: { $policy }، على { $percent }% منه
reader-dmarc-report-policy-all = سياسة النطاق للبريد الذي لا يجتاز التحقق: { $policy }
reader-dmarc-report-policy-testing = سياسة النطاق للبريد الذي لا يجتاز التحقق: { $policy }، في وضع الاختبار
reader-dmarc-report-nonexistent = النطاقات الفرعية غير الموجودة: { $policy }
reader-report-domain = النطاق
reader-report-policy = السياسة
reader-report-successful = الناجحة
reader-report-failed = الفاشلة
reader-report-failures = حالات الفشل
reader-report-failure = الفشل
reader-report-receiving-server = الخادم المستقبِل
reader-report-sending-server = الخادم المرسِل
reader-report-sessions = الجلسات
reader-report-messages = الرسائل
reader-report-applied = المُطبَّق
reader-report-from-domain = نطاق المرسل
reader-report-pass = اجتاز
reader-report-fail = فشل
reader-report-neutral = محايد
reader-report-delivered = سُلِّم
reader-report-quarantined = في الحجر
reader-report-rejected = مرفوض
reader-report-more = غير معروض: { $n }

reader-feedback-report = تقرير ملاحظات

reader-feedback-report-kind = { $kind ->
        [abuse] بلاغ رسائل مزعجة
        [fraud] بلاغ احتيال
        [virus] بلاغ فيروس
        [not-spam] بلاغ ليست مزعجة
        [auth-failure] تقرير فشل المصادقة
        *[other] تقرير ملاحظات
    }

reader-feedback-report-says = { $kind ->
        [abuse] وضع أحد المستلمين علامة رسالة مزعجة على رسالة.
        [fraud] أبلغ أحد المستلمين عن رسالة بأنها احتيال أو تصيّد.
        [virus] أُبلغ عن رسالة بأنها تحمل فيروسًا.
        [not-spam] وضع أحد المستلمين علامة ليست مزعجة على رسالة.
        [auth-failure] فشلت رسالة في فحص المرسِل (DKIM أو SPF أو DMARC).
        *[other] أرسل مزوّد بريد ملاحظات عن رسالة.
    }

reader-feedback-detail = البيان

reader-feedback-value = القيمة

reader-feedback-from = من

reader-feedback-to = إلى

reader-feedback-subject = الموضوع

reader-feedback-sent = أُرسلت

reader-feedback-message-id = معرّف الرسالة

reader-feedback-envelope-from = مرسِل الظرف

reader-feedback-envelope-to = مستلم الظرف

reader-feedback-arrived = وصلت

reader-feedback-failed-check = الفحص الفاشل
reader-feedback-check = { $check ->
        [adsp] يقول النطاق إنه يوقّع كل بريده (ADSP)
        [bodyhash] DKIM: تغيّر النص بعد التوقيع
        [revoked] DKIM: أُبطل المفتاح
        [signature] DKIM: تعذّر التحقق من التوقيع
        [spf] SPF
        [dmarc] DMARC
        *[other] غير ذلك
    }
reader-feedback-unaligned = غير متوافق
reader-feedback-dkim-signature = توقيع DKIM
reader-feedback-requested = طُلب التقرير
reader-feedback-requested-by-signature = بتوقيع DKIM ‏(r=y)
reader-feedback-spf-record = سجل SPF
reader-feedback-delivery = التسليم

reader-feedback-link = الرابط

reader-feedback-auth-results = نتائج المصادقة

reader-feedback-incidents = عدد البلاغات

reader-feedback-reported-by = أبلغ عنها

reader-feedback-reported-with = أُبلغ عبر

reader-keep-on-server = الاحتفاظ على الخادم

reader-tuta-sender-verified = تحقق Tuta من مفتاح المرسل.

reader-tuta-sender-verified-by-you = تحقق Tuta من مفتاح المرسل، وقد تحققت منه أنت أيضًا.

reader-tuta-sender-failed = تعذّر على Tuta التحقق من مفتاح المرسل.

reader-tuta-sender-downgraded = تشفير أقدم: المرسل غير متحقق منه.

reader-smime-when-it-arrived = عند الوصول: { $status }.

reader-smime-state-verified = تم التحقق منه

reader-smime-state-not-valid = غير صالح

reader-smime-state-not-checked = لم يُفحص

reader-smime-checked-at = جرى الفحص { $date }.

proton-extras-deletes-itself = ستُحذف هذه الرسالة لدى الجميع في { $when }.

proton-extras-keep = الاحتفاظ بها

proton-extras-kept = لن تُحذف تلقائيًا.

proton-extras-scheduled = يرسل Proton هذه الرسالة في الوقت المجدول.

proton-extras-tuta-scheduled = يرسل Tuta هذه الرسالة في الوقت المجدول.

proton-extras-take-back = استرجاع

proton-extras-taken-back = أُعيدت إلى المسودات.

proton-extras-eo-banner = تشير هذه الرسالة إلى رسالة محمية بكلمة مرور.

proton-extras-eo-password = كلمة المرور

proton-extras-eo-open = فتح

proton-extras-eo-reply = رد

proton-extras-eo-send-reply = إرسال الرد

proton-extras-eo-attach = إرفاق ملفات…

proton-extras-eo-remove-file = إزالة { $name }

proton-extras-eo-replied = أُرسل الرد عبر Proton.

proton-extras-eo-replied-tuta = أُرسل الرد عبر Tuta.

proton-extras-eo-password-first = اكتب كلمة مرور الرسالة أولًا.

tuta-report-spam = الإبلاغ عن بريد مزعج

tuta-report-phishing = الإبلاغ عن تصيّد احتيالي

tuta-reported-spam = تم الإبلاغ إلى Tuta بأنها بريد مزعج.

tuta-reported-phishing = تم الإبلاغ إلى Tuta بأنها تصيّد احتيالي.

tuta-report-asked-title = { $count ->
        [one] الإبلاغ عن هذه الرسالة إلى Tuta كبريد مزعج؟
        [two] الإبلاغ عن رسالتين إلى Tuta كبريد مزعج؟
        [few] الإبلاغ عن { $count } رسائل إلى Tuta كبريد مزعج؟
        [many] الإبلاغ عن { $count } رسالة إلى Tuta كبريد مزعج؟
       *[other] الإبلاغ عن { $count } رسالة إلى Tuta كبريد مزعج؟
    }

tuta-report-asked-body = عندها يستطيع Tuta قراءة هذه الرسائل، دون غيرها، لتحسين مرشّح البريد المزعج لديه.

tuta-report-asked-report = إبلاغ

reader-expired-on = انتهت صلاحيتها في { $date }

reader-expired = منتهية الصلاحية

reader-reactions = التفاعلات
reader-reacted = تفاعل: { $emoji }
reader-reaction-chip = { $emoji }، التفاعلات: { $count }
reader-reaction-you = أنت
reader-reaction-add = إضافة تفاعل
reader-reaction-more = مزيد من الرموز التعبيرية
reader-reaction-fewer = رموز تعبيرية أقل
reader-reaction-failed = لم يُرسل التفاعل: { $error }
