# Picacho in Arabic: a community translation of locales/en/forwarding.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

forwarding-description = الوصف
forwarding-display-name = الاسم المعروض
forwarding-the-name-recipients-see-like-jane = الاسم الذي يراه المستلمون، مثل جين دو
forwarding-unknown-contact = جهة اتصال غير معروفة
forwarding-last-written = آخر كتابة { $date }
forwarding-received = المستلمة
forwarding-sent = المرسلة
forwarding-d-total = { $what } { $recent } ({ $contact_recent_days } ي) · { $total }{ $partial ->
        [yes] +
       *[no] {""}
    } في المجموع
forwarding-cancel = إلغاء
forwarding-forwarding = إعادة التوجيه
forwarding-add-service = إضافة خدمة
forwarding-add-a-service = إضافة خدمة
forwarding-api-key = مفتاح API
forwarding-proton-account = حساب Proton
forwarding-proton-pass-extra-password = كلمة المرور الإضافية لـ Proton Pass
forwarding-proton-password = كلمة مرور Proton
forwarding-sign-in-to-proton-pass-to-manage = أنهى Proton جلسة Proton Pass. سجّل الدخول إلى Proton Pass مرة أخرى لإدارة هذه الأسماء المستعارة.
forwarding-proton-ended-the-pass-session-sign-in = يحتفظ Proton بهذه الأسماء المستعارة في Proton Pass، الذي يسجّل الدخول بنفسه. سجّل الدخول بكلمة مرور Proton الخاصة بالحساب.
forwarding-sign-in = تسجيل الدخول…
forwarding-sign-in-to-proton-pass-again = تسجيل الدخول إلى Proton Pass…
forwarding-signed-in-to-proton-pass = تم تسجيل الدخول إلى Proton Pass
forwarding-proton-pass-signs-in-on-its-own = يسجّل Proton Pass، حيث يحتفظ Proton بهذه الأسماء المستعارة، الدخول بنفسه: فلا يمنح Proton تسجيل دخول البريد أي وصول إليه. لا تُحفظ إلا جلسة Pass في سلسلة مفاتيح النظام؛ أما كلمة المرور فلا.
forwarding-only-if-you-protect-proton-pass = فقط إذا كنت تحمي Proton Pass بكلمة مرور إضافية. وتُحفظ في سلسلة مفاتيح النظام، مثل مفاتيح API.
forwarding-no-proton-account = لا يوجد حساب Proton هنا مسجّل الدخول إليه مباشرة، أو أن أسماء كل حساب المستعارة مدرجة بالفعل. أضف أولًا حساب Proton (وليس عبر Proton Mail Bridge).
forwarding-open = فتح
forwarding-server = الخادم
forwarding-only-for-a-self-hosted-server = لخادم مستضاف ذاتيًا فقط. يستخدم الفارغ { $default_server }.
forwarding-connecting = جارٍ الاتصال…
forwarding-loading-proton-addresses = جارٍ تحميل عناوين Proton وأسمائه المستعارة…
forwarding-connect = اتصال
forwarding-alias = { $count ->
        [one] اسم مستعار واحد
        [two] اسمان مستعاران
        [few] { $count } أسماء مستعارة
        [many] { $count } اسمًا مستعارًا
       *[other] { $count } اسم مستعار
    }
forwarding-to = إلى { $email }
forwarding-to-any-mailbox = إلى أي صندوق بريد
forwarding-more = المزيد
forwarding-remove-its-aliases-keep-working-picacho = هل تريد إزالة { $label }؟ تبقى أسماؤه المستعارة تعمل؛ ويتوقف Picacho عن إدارتها.
forwarding-remove = إزالة
forwarding-a-removed-mailbox = صندوق بريد محذوف
forwarding-any-mailbox = أي صندوق بريد
forwarding-where-the-aliases-mail-arrives-any = المكان الذي يصل إليه بريد الأسماء المستعارة. «أي صندوق بريد» يبحث في كل حساب.
forwarding-send-as-an-alias-by-choosing = أرسل باسم مستعار باختياره في «من». يخرج البريد من { $mailbox }، الذي يجب أن يكون صندوق بريد موثّقًا عند { $label }.
forwarding-only-relays-replies-to-mail-it = لا يرحّل { $label } إلا الردود على بريد أعاد توجيهه؛ ولا يمكن إرسال رسائل جديدة باسم مستعار.
forwarding-forwards-to = يعيد التوجيه إلى
forwarding-new-alias = اسم مستعار جديد
forwarding-no-mailbox-here-receives-its-aliases = لا يوجد صندوق بريد هنا يستقبل أسماءه المستعارة بعد؛ اختر واحدًا في «يعيد التوجيه إلى».
forwarding-cant-write-as-new-mail-and = لا يستطيع { $aliases } الكتابة بصفة { $count ->
        [one] نفسه
        [two] نفسيهما
       *[other] أنفسهم
    }: يخرج البريد الجديد والردود باسم مستعار، ويظهر الاسم المستعار المستخدم أينما كان عنوانه، في البريد المستلم والمرسل.
forwarding-send-only-as-aliases = الإرسال بأسماء مستعارة فقط
forwarding-no-aliases-yet = لا أسماء مستعارة بعد.
forwarding-no-alias-matches = لا اسم مستعار يطابق.
forwarding-of-aliases = { $count ->
        [one] { $first }–{ $end } من اسم مستعار واحد
        [two] { $first }–{ $end } من اسمين مستعارين
        [few] { $first }–{ $end } من { $count } أسماء مستعارة
        [many] { $first }–{ $end } من { $count } اسمًا مستعارًا
       *[other] { $first }–{ $end } من { $count } اسم مستعار
    }
forwarding-first = « الأولى
forwarding-previous = ‹ السابقة
forwarding-page-of = صفحة { $page } من { $pages } · { $label }
forwarding-next = التالية ›
forwarding-last = الأخيرة »
forwarding-a-prefix = بادئة { $to_lowercase }
forwarding-a-random-prefix = بادئة عشوائية
forwarding-creates = ينشئ { $prefix }{ $suffix }
forwarding-creates-with = ينشئ { $random } مع { $suffix }
forwarding-creates-with-this-domain-only-takes = ينشئ { $random } مع { $suffix }. لا يقبل هذا النطاق إلا الأسماء المستعارة العشوائية.
forwarding-loading-domains = جارٍ تحميل النطاقات…
forwarding-default-domain = النطاق الافتراضي
forwarding-wont-make-more-aliases-on-this = لن ينشئ { $label } مزيدًا من الأسماء المستعارة في هذه الخطة.
forwarding-couldnt-list-domains-new-aliases-use = تعذّر سرد النطاقات: { $e }. تستخدم الأسماء المستعارة الجديدة النطاق الافتراضي.
forwarding-try-again = حاول مرة أخرى
forwarding-new-alias-2 = اسم مستعار جديد
forwarding-forwards-to-2 = يعيد التوجيه إلى { $email }
forwarding-random-prefix = بادئة عشوائية
forwarding-creating = جارٍ الإنشاء…
forwarding-create = إنشاء
forwarding-forward-mail-sent-to-this-alias = إعادة توجيه البريد المرسل إلى هذا الاسم المستعار
forwarding-off = متوقف
forwarding-own-account = حساب مستقل
forwarding-save = حفظ
forwarding-delete-mail-sent-to-it-will = هل تريد حذف { $email }؟ سيُرفض البريد المرسل إليه.
forwarding-delete = حذف
forwarding-reverse-aliases = الأسماء المستعارة العكسية
forwarding-refresh = تحديث
forwarding-writing-to-one-of-these-from = الكتابة إلى أحد هذه من صندوق بريدك ترسل باسم مستعار. وهي مخفية جزئيًا هنا؛ انسخ واحدًا لاستخدامه.
forwarding-loading = جارٍ التحميل…
forwarding-adding = جارٍ الإضافة…
forwarding-add = إضافة
forwarding-delete-the-contact-its-reverse-alias = هل تريد حذف جهة الاتصال { $title }؟ سيتوقف اسمها المستعار العكسي عن العمل.
forwarding-none-yet-simplelogin-makes-one-for = لا شيء بعد. ينشئ { $label } واحدًا لكل شخص يكتب إلى هذا الاسم المستعار، أو تكتب إليه منه؛ أضف واحدًا أعلاه للكتابة إلى شخص جديد.
forwarding-no-contact-matches = لا جهة اتصال تطابق.
forwarding-of-contacts = { $total_shown ->
        [one] { $first }–{ $end } من جهة اتصال واحدة
        [two] { $first }–{ $end } من جهتي اتصال
        [few] { $first }–{ $end } من { $total_shown } جهات اتصال
        [many] { $first }–{ $end } من { $total_shown } جهة اتصال
       *[other] { $first }–{ $end } من { $total_shown } جهة اتصال
    }
forwarding-blocked = محظورة
forwarding-copy-reverse-alias = نسخ الاسم المستعار العكسي
forwarding-copy-reverse-alias-2 = نسخ الاسم المستعار العكسي
forwarding-unblock-contact = إلغاء حظر جهة الاتصال
forwarding-block-contact = حظر جهة الاتصال
forwarding-delete-contact = حذف جهة الاتصال…
forwarding-contact-deleted = حُذفت جهة الاتصال
forwarding-enter-the-address-you-want-to = أدخل العنوان الذي تريد الكتابة إليه.
forwarding-reverse-alias-for-ready-copied = الاسم المستعار العكسي لـ { $contact } جاهز · ونُسخ
forwarding-default-recipient = المستلم الافتراضي
forwarding-an-alias-needs-at-least-one = يحتاج الاسم المستعار إلى صندوق بريد واحد على الأقل.
forwarding-refresh-aliases = تحديث الأسماء المستعارة
forwarding-remove-service = إزالة الخدمة…
forwarding-copy-address = نسخ العنوان
forwarding-add-description = إضافة وصف…
forwarding-edit-description = تحرير الوصف…
forwarding-set-display-name = تعيين الاسم المعروض…
forwarding-edit-display-name = تحرير الاسم المعروض…
forwarding-unpin = إلغاء التثبيت
forwarding-pin = تثبيت
forwarding-encrypt-with-pgp = التشفير باستخدام PGP
forwarding-hide-reverse-aliases = إخفاء الأسماء المستعارة العكسية
forwarding-show-reverse-aliases = إظهار الأسماء المستعارة العكسية
forwarding-show-in-its-mailbox = إظهار في صندوق بريده
forwarding-show-as-its-own-account = إظهار كحساب مستقل
forwarding-delete-alias = حذف الاسم المستعار…
forwarding-delete-address = حذف العنوان…
forwarding-the-mailbox-you-write-from = صندوق البريد الذي تكتب منه
