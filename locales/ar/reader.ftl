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
