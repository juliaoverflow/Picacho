# Picacho in Arabic: a community translation of locales/en/sync.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

sync-auth-dns-isnt-available = DNS غير متاح
sync-auth-dns-didnt-answer-in-time = لم يردّ DNS في الوقت المناسب
sync-auth-s-mail-servers-dns-records-fail = تفشل سجلات DNS لخوادم بريد { $domain } في التحقق عبر DNSSEC
sync-auth-s-dane-records-fail-dnssec-validation = تفشل سجلات DANE لـ { $host } في التحقق عبر DNSSEC، لذا لا يمكن تسليم البريد إلى { $domain } بأمان
sync-auth-not-an-address = ليس عنوانًا
sync-caldav-the-calendar-server-didnt-list-your = لم يسرد خادم التقويم مهامك.
sync-caldav-the-server-couldnt-say-when-free = تعذّر على الخادم تحديد متى { $count ->
        [one] يكون { $people } متاحًا
        [two] يكون { $people } متاحين
       *[other] يكون { $people } متاحين
    }.
sync-caldav-the-servers-answer-couldnt-be-read = تعذّرت قراءة رد الخادم.
sync-caldav-the-time-asked-about-ends-before = ينتهي الوقت المسؤول عنه قبل أن يبدأ.
sync-caldav-this-calendar-takes-at-most-guests = يقبل هذا التقويم { $most } ضيوف على الأكثر للحدث.
sync-caldav-this-calendar-doesnt-take-events-at = لا يقبل هذا التقويم أحداثًا في ذلك التاريخ.
sync-caldav-this-calendar-takes-at-most-repeats = يقبل هذا التقويم { $most } تكرارات على الأكثر للحدث. حدّد نهاية للتكرارات.
sync-caldav-the-event-has-no-identifier = ليس للحدث معرّف.
sync-caldav-this-event-is-too-large-for = هذا الحدث أكبر من أن يتسع في التقويم ({ $kilobytes } كيلوبايت على الأكثر). اختصر ملاحظاته أو أزل ضيوفًا.
sync-caldav-give-the-calendar-a-name = أعطِ التقويم اسمًا.
sync-caldav-save-the-event-before-attaching-files = احفظ الحدث قبل إرفاق الملفات.
sync-caldav-this-calendar-server-cant-keep-attachments = لا يستطيع خادم التقويم هذا حفظ المرفقات.
sync-caldav-this-event-has-as-many-attachments = لهذا الحدث من المرفقات أقصى ما يسمح به الخادم ({ $most }).
sync-caldav-this-attachment-isnt-kept-by-the = هذا المرفق غير محفوظ لدى خادم التقويم.
sync-caldav-this-event-has-no-resource-name = ليس لهذا الحدث اسم مورد.
sync-caldav-this-calendar-server-cant-show-one-event = لا يستطيع خادم التقويم هذا عرض حدث واحد في عدة تقويمات.
sync-caldav-this-file-is-too-large-to-mb = هذا الملف أكبر من أن يُرفق بهذا الحدث ({ $megabytes } ميغابايت على الأكثر).
sync-caldav-this-file-is-too-large-to-kb = هذا الملف أكبر من أن يُرفق بهذا الحدث ({ $kilobytes } كيلوبايت على الأكثر).
sync-carddav-write-something-to-look-for = اكتب شيئًا للبحث عنه.

sync-carddav-no-resource-name = ليس لجهة الاتصال هذه اسم على الخادم يمكن نقلها به.
sync-carddav-give-the-address-book-a-name = أعطِ دفتر العناوين اسمًا.
sync-carddav-no-address-book-on-the-server = لا يستطيع أي دفتر عناوين على الخادم قبول جهات اتصال جديدة.
sync-carddav-this-contact-is-too-large-for = جهة الاتصال هذه أكبر من أن تتسع في دفتر العناوين ({ $kilobytes } كيلوبايت على الأكثر). استخدم صورة أصغر.
sync-dav-the-servers-answer-couldnt-be-read = تعذّرت قراءة رد الخادم.
sync-dav-couldnt-reach = تعذّر الوصول إلى { $host }
sync-dav-the-server-is-out-of-storage = نفدت مساحة التخزين على الخادم لحسابك. حرّر بعض المساحة هناك وأعد المحاولة.
sync-dav-the-server-didnt-accept-the-user = لم يقبل الخادم اسم المستخدم وكلمة المرور.
sync-dav-this-was-changed-on-the-server = تغيّر هذا على الخادم في هذه الأثناء. اقرأه مرة أخرى وأعد المحاولة.
sync-dav-the-server-sent-picacho-to-an = وجّه الخادم Picacho إلى عنوان دون تشفير.
sync-dav-the-server-sent-picacho-to-outside = وجّه الخادم Picacho إلى { $host }، خارج نطاقه؛ أدخل ذلك العنوان بدلًا من ذلك إن كان صحيحًا.
sync-dav-the-server-redirected-too-many-times = أعاد الخادم التوجيه مرات كثيرة جدًا.
sync-dav-this-server-doesnt-say-where-your = لا يذكر هذا الخادم أين تذهب مجموعاتك.
sync-dav-this-server-cant-say-when-people = لا يستطيع هذا الخادم تحديد متى يكون الأشخاص متاحين (لا يوجد صندوق جدولة صادر).
sync-dav-the-server-refused = رفض الخادم { $properties }.
sync-dav-the-server-didnt-say-the-saved = لم يذكر الخادم ETag النسخة المحفوظة.
sync-dav-the-server-didnt-accept-the-new = لم يقبل الخادم الاسم أو اللون الجديد.
sync-dav-this-server-has-no-scheduling-inbox = ليس لهذا الخادم صندوق جدولة وارد.
sync-dav-the-server-has-no-room-for = ليس للخادم مساحة لهذا المرفق.
sync-dav-the-server-didnt-change-the-attachment = لم يغيّر الخادم المرفق ({ $status }).
sync-dav-a-copy-or-move-stays-on = يبقى النسخ أو النقل على خادم واحد.
sync-dav-the-server-didnt-all-of-it = { $action ->
        [copy] لم ينسخ الخادم كل ذلك.
       *[move] لم ينقل الخادم كل ذلك.
    }
sync-dav-the-server-didnt-say-the-locks = لم يذكر الخادم رمز القفل.
sync-dav-someone-else-is-editing-this-on = شخص آخر يحرر هذا على الخادم. حاول مرة أخرى عندما ينتهي.
sync-dav-the-servers-answer-is-too-large = رد الخادم كبير جدًا.
sync-dav-the-servers-changes-came-without-a = وصلت تغييرات الخادم دون رمز مزامنة.
sync-dav-enter-the-servers-address = أدخل عنوان الخادم.
sync-dav-the-servers-address-isnt-valid = عنوان الخادم غير صالح.
sync-dav-the-servers-address-must-start-with = يجب أن يبدأ عنوان الخادم بـ https://.
sync-dav-this-server-doesnt-list-any-for = لا يسرد هذا الخادم أيًّا منها لحسابك.
sync-dav-nothing-was-found-on-the-server = لم يُعثر على شيء على الخادم لحسابك.
sync-dav-the-server-no-longer-knows-what = لم يعد الخادم يعرف ما تغيّر منذ آخر مزامنة.
sync-dav-the-server = الخادم
sync-dav-another-server = خادم آخر
sync-dav-this-file-is-larger-than-the = هذا الملف أكبر مما يقبله خادم التقويم.
sync-dav-this-event-has-as-many-attachments = لهذا الحدث من المرفقات أقصى ما يسمح به الخادم.
sync-dav-that-attachment-is-no-longer-on = ذلك المرفق لم يعد في الحدث. اقرأه مرة أخرى.
sync-dav-that-occurrence-isnt-part-of-the = ذلك التكرار ليس جزءًا من الحدث.
sync-dav-the-calendar-server-refused-the-attachment = رفض خادم التقويم المرفق.
sync-dav-the-server-doesnt-allow-this-change = لا يسمح الخادم بهذا التغيير.
sync-dav-another-address = عنوان آخر
sync-dav-the-server-has-no-such-item = ليس لدى الخادم هذا العنصر (404).
sync-dav-the-server-answered = ردّ الخادم بالرمز { $status }.
sync-dav-the-server-is-busy-seconds = الخادم مشغول؛ حاول مرة أخرى بعد { $seconds ->
        [one] ثانية واحدة
        [two] ثانيتين
        [few] { $seconds } ثوانٍ
        [many] { $seconds } ثانية
       *[other] { $seconds } ثانية
    }.
sync-dav-the-server-is-busy-minutes = الخادم مشغول؛ حاول مرة أخرى بعد { $minutes ->
        [one] دقيقة واحدة
        [two] دقيقتين
        [few] { $minutes } دقائق
        [many] { $minutes } دقيقة
       *[other] { $minutes } دقيقة
    }.
sync-dav-the-server-moved-this-to = نقل الخادم هذا إلى { $host }.
sync-dsn-status = { $action ->
        [failed] تعذّر تسليم { $recipient }.
        [delayed] تأخّر { $recipient }؛ ولا يزال الخادم يحاول.
        [delivered] سُلّم { $recipient }.
        [relayed] مُرِّر { $recipient } إلى خادم لا يبلّغ عن التسليم.
        [expanded] سُلّم { $recipient } ومُرِّر إلى عناوين أخرى.
        [transferred] مُرِّر { $recipient } إلى خادم آخر يتتبع البريد.
        [opaque] قد يكون { $recipient } وصل إلى هذا الخادم أو لم يصل؛ ولن يخبر.
       *[other] حالة { $recipient } غير معروفة.
    }
sync-dsn-status-why = { $action ->
        [failed] تعذّر تسليم { $recipient }: { $why }.
       *[delayed] تأخّر { $recipient }؛ ولا يزال الخادم يحاول: { $why }.
    }
sync-fido-proton-didnt-say-which-security-keys = لم يذكر Proton أي مفاتيح أمان تُستخدم.
sync-fido-proton-sent-no-challenge = لم يرسل Proton تحديًا.
sync-fido-proton-didnt-name-itself-for-the = لم يسمِّ Proton نفسه للمفتاح.
sync-fido-proton-asked-for-a-security-key = طلب Proton مفتاح أمان لـ { $rp_id }، وهو ليس Proton.
sync-fido-this-security-key-is-locked-after = مفتاح الأمان هذا مقفل بعد أرقام PIN خاطئة كثيرة جدًا. افصله وأعد توصيله، أو أعد ضبطه.
sync-fido-the-security-key-wasnt-touched-in = لم يُلمس مفتاح الأمان في الوقت المناسب. حاول مرة أخرى.
sync-fido-using-the-security-key-was-cancelled = أُلغي استخدام مفتاح الأمان.
sync-fido-picacho-isnt-allowed-to-use-bluetooth = لا يُسمح لـ Picacho باستخدام مفاتيح الأمان عبر Bluetooth أو USB هنا. اسمح بذلك في إعدادات النظام وحاول مرة أخرى.
sync-fido-a-passkey-on-another-device-needs = يحتاج مفتاح المرور على جهاز آخر إلى تفعيل Bluetooth، هنا وهناك، ليعرف أنه قريب. فعّل Bluetooth (واسمح لـ Picacho باستخدامه في الإعدادات ← الخصوصية والأمان ← Bluetooth)، أو استخدم مفتاح أمان.
sync-fido-a-passkey-on-a-phone-needs = يحتاج مفتاح المرور على هاتف إلى Bluetooth على هذا الحاسوب، ليعرف أن الهاتف قريب. فعّل Bluetooth، أو استخدم مفتاح أمان.
sync-fido-that-key-or-passkey-isnt-registered = ذلك المفتاح أو مفتاح المرور غير مسجّل في حساب Proton هذا. استخدم غيره، أو الرمز من تطبيق المصادقة.
sync-fido-the-connection-to-the-security-key = فُقد الاتصال بمفتاح الأمان. أبقِه في مكانه حتى ينتهي الأمر، وحاول مرة أخرى.
sync-fido-the-security-key-or-passkey-didnt = لم يعمل مفتاح الأمان أو مفتاح المرور ({ $error }).
sync-fido-windows-hello-isnt-available-on-this = Windows Hello غير متاح في هذا الإصدار من Windows.
sync-fido-that-security-key-couldnt-be-used = تعذّر استخدام مفتاح الأمان ذاك. أبقِه في مكانه حتى ينتهي الأمر، أو جرّب آخر.
sync-fido-no-security-key-was-found-plug = لم يُعثر على مفتاح أمان. وصّل واحدًا وحاول مرة أخرى.
sync-fido-flatpak-cant-see-security-keys = لم يُعثر على مفتاح أمان: لا يرى Flatpak هذا مفاتيح الأمان عبر USB ما لم تسمح له برؤية أجهزتك. شغّل `flatpak override --user --device=all tech.pinal.picacho`، ثم ابدأ Picacho مرة أخرى وحاول ثانية.
sync-fido-sign-in-cancelled = أُلغي تسجيل الدخول.
sync-fido-your-phone-didnt-connect-in-time = لم يتصل هاتفك في الوقت المناسب. حاول مرة أخرى، مع تفعيل Bluetooth على الجهازين.
sync-fido-proton-named-itself-oddly-for-the = سمّى Proton نفسه تسمية غريبة للمفتاح.
sync-fido-windows-hello-stopped-unexpectedly = توقف Windows Hello بشكل غير متوقع ({ $error }).
sync-fido-that-security-key-couldnt-be-used-2 = تعذّر استخدام مفتاح الأمان ذاك. أمسكه في مكانه حتى ينتهي الأمر، أو جرّب آخر.
sync-fido-use-a-security-key = استخدام مفتاح أمان
sync-fido-use-a-passkey = استخدام مفتاح مرور
sync-fido-use-a-passkey-on-another-device = استخدام مفتاح مرور على جهاز آخر
sync-fido-use-a-passkey-on-your-phone = استخدام مفتاح مرور على هاتفك
sync-fido-use-a-passkey-or-security-key = استخدام مفتاح مرور أو مفتاح أمان
sync-fido-connecting-to-your-phone = جارٍ الاتصال بهاتفك…
sync-fido-confirm-the-sign-in-on-your = أكّد تسجيل الدخول على هاتفك.
sync-fido-talking-to-your-phone = جارٍ التواصل مع هاتفك…
sync-fido-that-pin-isnt-right-enter-your = رقم PIN ذاك غير صحيح. أدخل رقم PIN لمفتاح الأمان.
sync-fido-this-security-key-has-a-pin = لهذا المفتاح الأمني رقم PIN. أدخله لاستخدام المفتاح.
sync-fido-that-pin-isnt-the-right-length = رقم PIN ذاك ليس بالطول الصحيح. أدخل رقم PIN لمفتاح الأمان.
sync-fido-plug-in-your-security-key-or = وصّل مفتاح الأمان، أو فعّل NFC لتقريبه من هاتفك…
sync-fido-plug-in-your-security-key = وصّل مفتاح الأمان…
sync-fido-keep-holding-your-security-key = أبقِ مفتاح الأمان ممسوكًا…
sync-fido-that-security-key-couldnt-be-used-3 = تعذّر استخدام مفتاح الأمان ذاك.
sync-fido-the-security-key-didnt-sign-in = لم يسجّل مفتاح الأمان الدخول.
sync-forwarding-enter-the-servers-address-like-https = أدخل عنوان الخادم، مثل https://…
sync-forwarding-the-server-must-use-https = يجب أن يستخدم الخادم https://.
sync-forwarding-enter-an-api-key = أدخل مفتاح API.
sync-forwarding-the-api-key-has-a-line = في مفتاح API فاصل سطر.
sync-forwarding-could-not-reach = تعذّر الوصول إلى { $label }
sync-forwarding-did-not-accept-the-api-key = لم يقبل { $label } مفتاح API. تحقق منه وحاول مرة أخرى.
sync-forwarding-answered = ردّ { $label } بالرمز { $status }{ $detail }
sync-forwarding-sent-a-reply-picacho-cant-read = أرسل { $label } ردًا لا يستطيع Picacho قراءته
sync-forwarding-firefox-relay-sent-an-unexpected-reply = أرسل Firefox Relay ردًا غير متوقع
sync-forwarding-simplelogin-wont-make-more-aliases-on = لن ينشئ SimpleLogin مزيدًا من الأسماء المستعارة في هذه الخطة.
sync-forwarding-simplelogin-no-longer-offers-that-domain = لم يعد SimpleLogin يتيح ذلك النطاق. اختر آخر.
sync-forwarding-simplelogin-has-no-mailbox-to-forward = ليس لدى SimpleLogin صندوق بريد يُعاد توجيه الاسم المستعار إليه
sync-forwarding-the-new-alias-was-made-but = أُنشئ الاسم المستعار الجديد، لكن عنوانه كان مفقودًا من الرد
sync-forwarding-answered-2 = ردّ { $label } بالرمز { $status }
sync-forwarding-simplelogin-did-not-change-the-alias = لم يغيّر SimpleLogin الاسم المستعار
sync-forwarding-only-simplelogin-has-reverse-aliases = SimpleLogin وحده له أسماء مستعارة عكسية
sync-forwarding-listing-the-reverse-aliases-failed = تعذّر سرد الأسماء المستعارة العكسية
sync-forwarding-only-simplelogin-lists-an-aliass-activity = SimpleLogin وحده يسرد نشاط اسم مستعار
sync-forwarding-reading-the-aliass-activity-failed = تعذّرت قراءة نشاط الاسم المستعار
sync-forwarding-only-simplelogin-contacts-can-be-blocked = جهات اتصال SimpleLogin وحدها يمكن حظرها
sync-forwarding-simplelogin-did-not-say-whether-the = لم يذكر SimpleLogin هل جهة الاتصال محظورة
sync-forwarding-only-simplelogin-contacts-can-be-deleted = جهات اتصال SimpleLogin وحدها يمكن حذفها
sync-forwarding-simplelogin-did-not-give-an-address = لم يعطِ SimpleLogin عنوانًا لجهة الاتصال
sync-forwarding-firefox-relay-aliases-have-no-display = ليس لأسماء Firefox Relay المستعارة اسم معروض
sync-forwarding-firefox-relay-aliases-cant-be-pinned = لا يمكن تثبيت أسماء Firefox Relay المستعارة
sync-forwarding-an-alias-needs-somewhere-to-forward = يحتاج الاسم المستعار إلى مكان يُعاد التوجيه إليه.
sync-forwarding-firefox-relay-forwards-to-your-accounts = يعيد Firefox Relay التوجيه إلى عنوان حسابك
sync-forwarding-only-simplelogin-encrypts-forwarded-mail-per = SimpleLogin وحده يشفّر البريد المعاد توجيهه لكل اسم مستعار
sync-forwarding-simplelogin-did-not-give-an-address-2 = لم يعطِ SimpleLogin عنوانًا للكتابة إلى { $contact }
sync-gss-kerberos-sign-in-failed-get-a = فشل تسجيل الدخول عبر Kerberos: { $detail }. احصل على تذكرة لنطاقك أولًا (kinit، أو سجّل الدخول إلى نطاقك)، ثم حاول مرة أخرى.
sync-gss-this-computer-has-no-kerberos-gss = ليست في هذا الحاسوب مكتبة Kerberos (GSS-API){ $detail }. ثبّت حزمة Kerberos لنظامك (krb5 أو heimdal).
sync-gss-the-kerberos-library-lacks = تفتقر مكتبة Kerberos إلى { $function }
sync-gss-the-kerberos-library-doesnt-name-host = لا تسمّي مكتبة Kerberos الخدمات المعتمدة على المضيف
sync-gss-the-kerberos-library-has-no-host = ليس في مكتبة Kerberos نوع اسم خدمة معتمد على المضيف.
sync-gss-the-kerberos-sign-in-was-already = كان تسجيل الدخول عبر Kerberos مكتملًا بالفعل.
sync-gss-the-servers-kerberos-answer-was-replayed = أُعيد تشغيل رد Kerberos من الخادم أو جاء خارج الترتيب؛ لم يتم تسجيل الدخول.
sync-gss-the-server-didnt-prove-it-is = لم يثبت الخادم أنه الخدمة التي يدّعيها (لا مصادقة متبادلة عبر Kerberos)؛ لم يتم تسجيل الدخول.
sync-gss-the-kerberos-sign-in-has-no = لا حماية للسلامة في تسجيل الدخول عبر Kerberos؛ لم يتم تسجيل الدخول.
sync-gss-the-kerberos-sign-in-isnt-complete = تسجيل الدخول عبر Kerberos غير مكتمل.
sync-gss-the-servers-kerberos-message-couldnt-be = تعذّرت قراءة رسالة Kerberos من الخادم: { $error }
sync-gss-picacho-couldnt-sign-its-kerberos-answer = تعذّر على Picacho توقيع رده في Kerberos: { $error }
sync-gss-the-servers-kerberos-message-couldnt-be-2 = تعذّرت قراءة رسالة Kerberos من الخادم (SSPI { $status }).
sync-gss-the-servers-kerberos-message-couldnt-be-3 = تعذّرت قراءة رسالة Kerberos من الخادم.
sync-gss-picacho-couldnt-sign-its-kerberos-answer-2 = تعذّر على Picacho توقيع رده في Kerberos (SSPI { $status }).
sync-gss-kerberos-sign-in-isnt-available-on = تسجيل الدخول عبر Kerberos غير متاح على الهواتف والأجهزة اللوحية.
sync-gss-windows-has-no-kerberos-credentials-for = ليس لدى Windows بيانات اعتماد Kerberos لك (SSPI { $status })
sync-gss-sspi-refused = رفض SSPI ({ $status })
sync-ical-this-invitation-has-no-identifier-to = ليس لهذه الدعوة معرّف للرد عليها.
sync-ical-this-invitation-doesnt-say-who-to = لا تذكر هذه الدعوة من يُرد عليه.
sync-ical-the-time-proposed-ends-before-it = ينتهي الوقت المقترح قبل أن يبدأ.
sync-ical-accepted = مقبولة
sync-ical-tentatively-accepted = مقبولة مبدئيًا
sync-ical-declined = مرفوضة
sync-ical-invitation = دعوة
sync-ical-delegated = مفوَّضة
sync-ical-completed = مكتملة
sync-ical-in-progress = قيد التنفيذ
sync-ical-failed = فشلت
sync-ical-join = انضمام
sync-ical-join-meeting = انضمام إلى الاجتماع
sync-ical-join-service = انضمام إلى { $service }
sync-ical-where = أين
sync-ical-categories = الفئات
sync-ical-privacy = الخصوصية
sync-ical-confidential = سري
sync-ical-private = خاص
sync-ical-min-before = { $how ->
        [email] بريد إلكتروني قبل { $minutes } د
        [sound] صوت قبل { $minutes } د
       *[other] آخر قبل { $minutes } د
    }
sync-ical-min-after = { $how ->
        [email] بريد إلكتروني بعد { $minutes } د
        [sound] صوت بعد { $minutes } د
       *[other] آخر بعد { $minutes } د
    }
sync-ical-more-every-min = { $reminder }، و{ $repeat } أخرى كل { $minutes } د
sync-ical-reminders = التذكيرات
sync-ical-all-day = { $date }، طوال اليوم
sync-ical-every = { $unit ->
        [day] { $interval ->
            [1] كل يوم
           *[other] كل { $interval } أيام
        }
        [week] { $interval ->
            [1] كل أسبوع
           *[other] كل { $interval } أسابيع
        }
        [month] { $interval ->
            [1] كل شهر
           *[other] كل { $interval } أشهر
        }
       *[year] { $interval ->
            [1] كل سنة
           *[other] كل { $interval } سنوات
        }
    }
sync-ical-month-name = { $month ->
        [1] يناير
        [2] فبراير
        [3] مارس
        [4] أبريل
        [5] مايو
        [6] يونيو
        [7] يوليو
        [8] أغسطس
        [9] سبتمبر
        [10] أكتوبر
        [11] نوفمبر
       *[12] ديسمبر
    }
sync-ical-in-months = في { $months }
sync-ical-on-the-nth-kind-of-day = في { $pos ->
        [-1] آخر
        [1] أول
        [2] ثاني
        [3] ثالث
        [4] رابع
       *[other] الـ{ $pos }
    } { $kind ->
        [weekday] يوم عمل
       *[weekend] يوم عطلة
    }
sync-ical-weekday-name = { $day ->
        [0] الاثنين
        [1] الثلاثاء
        [2] الأربعاء
        [3] الخميس
        [4] الجمعة
        [5] السبت
       *[6] الأحد
    }
sync-ical-nth-weekday = { $pos ->
        [0] { $day }
        [-1] آخر { $day }
        [1] أول { $day }
        [2] ثاني { $day }
        [3] ثالث { $day }
        [4] رابع { $day }
       *[other] { $day } رقم { $pos }
    }
sync-ical-month-day = { $kind ->
        [last] اليوم الأخير
        [before-end] { $before_end ->
            [one] يوم قبل النهاية
            [two] يومان قبل النهاية
            [few] { $before_end } أيام قبل النهاية
            [many] { $before_end } يومًا قبل النهاية
           *[other] { $before_end } يوم قبل النهاية
        }
       *[day] اليوم { $day }
    }
sync-ical-on-days = في { $days }
sync-ical-times = { $count ->
        [one] مرة واحدة
        [two] مرتين
        [few] { $count } مرات
        [many] { $count } مرة
       *[other] { $count } مرة
    }
sync-ical-until = حتى { $date }
sync-ical-repeat-detail = { $repeat } { $detail }
sync-ical-repeat-end = { $repeat }، { $end }
sync-imap-imap-tls-handshake-failed = فشلت مصافحة TLS لـ IMAP: { $error }
sync-imap-doesnt-offer-kerberos-sign-in-auth = لا يتيح { $host } تسجيل الدخول عبر Kerberos (AUTH=GSSAPI). أوقف Kerberos لهذا الحساب لاستخدام كلمة مرور.

sync-imap-offers-no-sign-in-method-picacho = لا يتيح { $host } أي طريقة تسجيل دخول يدعمها Picacho.
sync-imap-imap-authentication-failed = فشلت مصادقة IMAP
sync-imap-session-cant-send-command = تعذّر إرسال هذا الأمر إلى الخادم.
sync-imap-session-idle-refused = رفض الخادم انتظار البريد الجديد (IDLE).
sync-imap-session-cant-send-sign-in = تعذّر إرسال اسم تسجيل الدخول أو كلمة المرور إلى هذا الخادم.
sync-imap-session-sign-in-too-many-steps = استغرق تسجيل الدخول خطوات كثيرة جدًا.
sync-imap-the-server-refused-the-token = رفض الخادم الرمز ({ $reason })
sync-imap-imap-server-rejected-connection = رفض خادم IMAP الاتصال
sync-imap-the-imap-server-refused-capability = رفض خادم IMAP الأمر CAPABILITY
sync-imap-the-imap-servers-reply-is-too = رد خادم IMAP طويل جدًا
sync-imap-the-imap-server-closed-the-connection = أغلق خادم IMAP الاتصال
sync-imap-is-no-longer-on-the-server = «{ $name }» لم يعد على الخادم.
sync-imap-is-one-of-the-mailboxs-standard = «{ $name }» أحد المجلدات القياسية لصندوق البريد ولا يمكن حذفه.
sync-imap-has-folders-inside-it-delete-those = في «{ $name }» مجلدات. احذفها أولًا.
sync-imap-enter-a-name-for-the-folder = أدخل اسمًا للمجلد.
sync-imap-folder-names-cant-contain-line-breaks = لا يمكن أن تحتوي أسماء المجلدات على فواصل أسطر أو أحرف تحكم.
sync-imap-folder-names-cant-contain-or = لا يمكن أن تحتوي أسماء المجلدات على * أو %.
sync-imap-folder-names-cant-contain = لا يمكن أن تحتوي أسماء المجلدات على «{ $delimiter }».
sync-imap-that-folder-name-is-too-long = اسم المجلد هذا طويل جدًا.
sync-imap-is-the-name-of-a-standard = «{ $label }» اسم مجلد قياسي. اختر اسمًا آخر.
sync-imap-theres-already-a-folder-named-there = يوجد هناك بالفعل مجلد باسم «{ $label }».
sync-imap-is-no-longer-on-the-server-2 = «{ $folder }» لم يعد على الخادم.
sync-imap-folders-cant-be-made-inside = لا يمكن إنشاء مجلدات داخل «{ $folder }».
sync-imap-the-server-doesnt-allow-folders-inside = لا يسمح الخادم بمجلدات داخل «{ $folder }».
sync-imap-is-one-of-the-mailboxs-standard-2 = «{ $folder }» أحد المجلدات القياسية لصندوق البريد ولا يمكن إعادة تسميته.
sync-imap-all-mail-is-not-a-folder = «كل البريد» ليس مجلدًا على الخادم.
sync-imap-the-server-has-no-folder = ليس على الخادم مجلد { $label }.
sync-imap-invalid-imap-starttls-response = رد IMAP STARTTLS غير صالح
sync-imap-imap-starttls-was-rejected-credentials-were = رُفض IMAP STARTTLS؛ ولم تُرسل كلمة مرورك
sync-imap-unexpected-data-following-starttls = بيانات غير متوقعة بعد STARTTLS
sync-imap-rights-are-written-as-letters-rfc = تُكتب الحقوق كأحرف (RFC 4314 §2.1)، مثل «lrs».
sync-imap-enter-a-name-for-the-label = أدخل اسمًا للتصنيف.
sync-imap-labels-on-this-server-cant-contain = لا يمكن أن تحتوي التصنيفات على هذا الخادم على مسافات أو حركات أو ( ) {"{"} {"}"} % * " \ ]. جرّب «{ $suggestion }».
sync-imap-is-used-by-mail-apps-themselves = «{ $label }» تستخدمه تطبيقات البريد نفسها. اختر اسمًا آخر.
sync-imap-is-one-of-gmails-own-labels = «{ $label }» أحد تصنيفات Gmail نفسه.
sync-imap-invalid-mailbox-name-from-the-server = اسم صندوق بريد غير صالح من الخادم
sync-imap-the-server-did-not-supply-a = لم يرسل الخادم UIDVALIDITY صالحًا؛ والبريد هنا محفوظ.
sync-imap-invalid-imap-fetch = IMAP FETCH غير صالح
sync-imap-invalid-imap-response = رد IMAP غير صالح
sync-imap-the-message-is-too-large-for = الرسالة أكبر من أن يقبلها هذا الخادم.
sync-imap-a-folder-with-that-name-already = يوجد مجلد بهذا الاسم بالفعل.
sync-imap-that-folder-doesnt-exist-on-the = ذلك المجلد لم يعد موجودًا على الخادم.
sync-imap-the-folder-doesnt-exist-on-the = المجلد غير موجود على الخادم؛ أنشئه أولًا.
sync-imap-this-account-isnt-allowed-to-do = لا يُسمح لهذا الحساب بفعل ذلك هنا.
sync-imap-someone-or-something-else-is-using = شخص أو شيء آخر يستخدم ذلك المجلد الآن؛ حاول مرة أخرى بعد قليل.
sync-imap-the-server-cant-do-that-its = لا يستطيع الخادم فعل ذلك (قواعده لا تسمح به).
sync-imap-that-goes-past-one-of-the = ذلك يتجاوز أحد حدود الخادم.
sync-imap-some-of-those-messages-were-deleted = حُذفت بعض تلك الرسائل في هذه الأثناء.
sync-imap-the-server-says-that-folder-is = يقول الخادم إن ذلك المجلد تالف؛ اسأل مسؤوله.
sync-imap-the-server-failed-try-again-later = فشل الخادم؛ حاول مرة أخرى لاحقًا.
sync-imap-the-server-wants-an-encrypted-connection = يريد الخادم اتصالًا مشفّرًا لذلك.
sync-imap-the-server-asks-you-to-contact = يطلب منك الخادم الاتصال بمسؤوله.
sync-imap-delete-the-folders-inside-it-first = احذف المجلدات التي بداخله أولًا.
sync-imap-that-folder-can-only-be-read = ذلك المجلد للقراءة فقط، لا للتغيير.
sync-imap-this-folder-cant-keep-message-numbers = لا يستطيع هذا المجلد الاحتفاظ بأرقام الرسائل؛ وقد يُقرأ مرة أخرى كاملًا.
sync-imap-the-server-cant-search-for-text = لا يستطيع الخادم البحث عن نص بتلك الأبجدية.
sync-imap-ext-the-server-only-accepts-utf-8 = لا يقبل الخادم إلا جلسات UTF-8 ورفض تفعيل واحدة.
sync-imap-ext-the-server-only-accepts-utf-8-2 = لا يقبل الخادم إلا جلسات UTF-8 ولم يفعّل واحدة.
sync-imap-ext-invalid-imap-sequence-set = مجموعة تسلسل IMAP غير صالحة
sync-imap-ext-invalid-imap-uid-0 = معرّف IMAP UID 0 غير صالح
sync-imap-ext-the-servers-search-result-is-too = نتيجة بحث الخادم كبيرة جدًا
sync-imap-ext-invalid-imap-search = بحث IMAP غير صالح
sync-imap-ext-invalid-imap-uid-in-search-response = معرّف IMAP UID غير صالح في رد البحث
sync-imap-ext-invalid-imap-sort-response = رد IMAP SORT غير صالح
sync-imap-ext-invalid-imap-thread-response = رد IMAP THREAD غير صالح
sync-imap-ext-invalid-metadata-entry = إدخال METADATA غير صالح
sync-imap-ext-the-server-didnt-describe-this-messages = لم يصف الخادم أجزاء هذه الرسالة.
sync-imap-ext-invalid-imap-section = قسم IMAP غير صالح
sync-imap-ext-this-part-is-larger-than-picacho = هذا الجزء أكبر مما ينزّله Picacho ({ $megabytes } ميغابايت).
sync-imap-ext-the-message-no-longer-exists-on = لم تعد الرسالة موجودة على الخادم
sync-imap-ext-the-server-named-an-invalid-transfer = سمّى الخادم ترميز نقل غير صالح.
sync-imap-ext-this-connection-cant-send-text-with = لا يستطيع هذا الاتصال إرسال نص بحركات إلى بحث الخادم.
sync-imap-extra-this-connection-cant-send-this-note = لا يستطيع هذا الاتصال إرسال ملاحظة من عدة أسطر، أو بحركات، إلى الخادم.
sync-jmap-the-jmap-server-sent-picacho-on = وجّه خادم JMAP Picacho إلى { $target } دون https://، لذا لم يُتَّبع.
sync-jmap-the-jmap-server-sent-picacho-on-2 = وجّه خادم JMAP Picacho إلى { $target }؛ أدخل ذلك كخادم بدلًا من ذلك.
sync-jmap-jmap-failed = { $what ->
        [sign-in] فشل تسجيل الدخول إلى JMAP
        [download] فشل تنزيل JMAP
        [upload] فشل رفع JMAP
        [event-stream] فشل تدفق أحداث JMAP
       *[request] فشل طلب JMAP
    }
sync-jmap-the-jmap-server-answered = ردّ خادم JMAP بالرمز { $status }: { $detail }
sync-jmap-enter-your-password-or-api-token = أدخل كلمة مرورك أو رمز API.
sync-jmap-your-sign-in-expired-reconnect-the = انتهت صلاحية تسجيل دخولك. أعد ربط الحساب.
sync-jmap-the-jmap-server-redirected-without-saying = أعاد خادم JMAP التوجيه دون أن يذكر إلى أين.
sync-jmap-the-jmap-server-didnt-accept-the = لم يقبل خادم JMAP تسجيل الدخول. تحقق من كلمة المرور، أو استخدم رمز API إن طلبه الخادم.
sync-jmap-doesnt-offer-jmap-no-well-known = لا يتيح { $host } JMAP (لا يوجد /.well-known/jmap).
sync-jmap-couldnt-read-the-jmap-servers-session = تعذّرت قراءة جلسة خادم JMAP.
sync-jmap-the-jmap-servers-session-isnt-json = جلسة خادم JMAP ليست JSON يستطيع Picacho قراءته.
sync-jmap-the-jmap-server-redirected-too-many = أعاد خادم JMAP التوجيه مرات كثيرة جدًا.
sync-jmap-this-jmap-server-doesnt-offer-mail = لا يتيح خادم JMAP هذا البريد.
sync-jmap-this-jmap-account-has-no-mail = ليس لحساب JMAP هذا بريد.
sync-jmap-this-shared-mail-account-is-no = لم يعد حساب البريد المشترك هذا مشتركًا معك.
sync-jmap-the-jmap-session-has-no = ليس في جلسة JMAP { $key }.
sync-jmap-the-jmap-sessions-isnt-an-address = { $key } في جلسة JMAP ليس عنوانًا.
sync-jmap-the-jmap-servers-doesnt-use-https = لا يستخدم { $key } في خادم JMAP البروتوكول https://.
sync-jmap-this-jmap-server-takes-only-method = { $max_calls ->
        [one] يقبل خادم JMAP هذا استدعاء أسلوب واحدًا فقط في المرة الواحدة.
       *[other] يقبل خادم JMAP هذا { $max_calls } استدعاءات أساليب فقط في المرة الواحدة.
    }
sync-jmap-this-request-is-larger-than-the = هذا الطلب أكبر مما يقبله خادم JMAP ({ $max_request } بايتًا على الأكثر).
sync-jmap-the-jmap-server-no-longer-accepts = لم يعد خادم JMAP يقبل تسجيل الدخول.
sync-jmap-couldnt-read-the-jmap-servers-reply = تعذّرت قراءة رد خادم JMAP.
sync-jmap-the-jmap-servers-reply-isnt-json = رد خادم JMAP ليس JSON.
sync-jmap-the-jmap-servers-reply-has-no = ليس في رد خادم JMAP ردود على الأساليب.
sync-jmap-the-jmap-server-didnt-answer = لم يردّ خادم JMAP على { $name }.
sync-jmap-the-jmap-servers-mailboxes-arent-in = صناديق بريد خادم JMAP ليست بصيغة يستطيع Picacho قراءتها.
sync-jmap-this-server-takes-folder-names-of = يقبل هذا الخادم أسماء مجلدات تصل إلى { $max_size_mailbox_name } بايتًا.
sync-jmap-this-server-makes-new-folders-only = ينشئ هذا الخادم مجلدات جديدة داخل غيرها فقط.
sync-jmap-you-may-not-make-folders-inside = لا يُسمح لك بإنشاء مجلدات داخل «{ $name }».
sync-jmap-this-server-takes-folders-only-deep = يقبل هذا الخادم مجلدات بعمق { $most } مستويات فقط.
sync-jmap-the-server-didnt-make-the-folder = لم ينشئ الخادم المجلد: { $error }
sync-jmap-the-server-didnt-say-which-folder = لم يذكر الخادم أي مجلد أنشأه.
sync-jmap-you-may-not-the-folder = { $what ->
        [rename] لا يُسمح لك بإعادة تسمية المجلد «{ $name }».
        [move] لا يُسمح لك بنقل المجلد «{ $name }».
       *[subscribe] لا يُسمح لك بالاشتراك في المجلد «{ $name }».
    }
sync-jmap-the-server-didnt-the-folder = { $what ->
        [rename] لم يعد الخادم تسمية المجلد: { $error }
        [move] لم ينقل الخادم المجلد: { $error }
       *[subscribe] لم يشترك الخادم في المجلد: { $error }
    }
sync-jmap-you-may-not-delete-the-folder = لا يُسمح لك بحذف المجلد «{ $name }».
sync-jmap-the-folder-still-has-mail-in = لا يزال في المجلد بريد. انقل بريده أو احذفه أولًا.
sync-jmap-the-folder-has-folders-inside-it = في المجلد مجلدات. احذفها أولًا.
sync-jmap-the-server-didnt-delete-the-folder = لم يحذف الخادم المجلد: { $error }
sync-jmap-the-jmap-server-didnt-answer-the = لم يردّ خادم JMAP على الاستعلام.
sync-jmap-the-jmap-servers-messages-arent-in = رسائل خادم JMAP ليست بصيغة يستطيع Picacho قراءتها.
sync-jmap-you-may-not-put-messages-in = لا يُسمح لك بوضع رسائل في المجلد «{ $name }».
sync-jmap-the-server-didnt-change = لم يغيّر الخادم { $count ->
        [one] رسالة واحدة
        [two] رسالتين
        [few] { $count } رسائل
        [many] { $count } رسالة
       *[other] { $count } رسالة
    }: { $reasons }
sync-jmap-the-server-didnt-delete = لم يحذف الخادم { $count ->
        [one] رسالة واحدة
        [two] رسالتين
        [few] { $count } رسائل
        [many] { $count } رسالة
       *[other] { $count } رسالة
    }: { $reasons }
sync-jmap-message-no-longer-exists-on-the = لم تعد الرسالة موجودة على الخادم
sync-jmap-message-exceeds-the-download-limit = الرسالة تتجاوز حد التنزيل.
sync-jmap-jmap-download-failed = فشل تنزيل JMAP
sync-jmap-the-jmap-download-address-isnt-an = عنوان تنزيل JMAP ليس عنوانًا.
sync-jmap-the-jmap-server-redirected-the-download = أعاد خادم JMAP توجيه التنزيل دون أن يذكر إلى أين.
sync-jmap-the-jmap-server-redirected-the-download-2 = أعاد خادم JMAP توجيه التنزيل إلى عنوان ليس https://.
sync-jmap-the-jmap-server-redirected-the-download-3 = أعاد خادم JMAP توجيه التنزيل مرات كثيرة جدًا.
sync-jmap-the-message-is-larger-than-the = الرسالة أكبر مما يقبله الخادم.
sync-jmap-couldnt-read-the-jmap-servers-answer = تعذّرت قراءة رد خادم JMAP على الرفع.
sync-jmap-the-jmap-uploads-reply-isnt-json = رد رفع JMAP ليس JSON.
sync-jmap-the-jmap-server-didnt-say-where = لم يذكر خادم JMAP أين ذهب الرفع.
sync-jmap-this-server-keeps-a-message-in = { $most ->
        [one] يحتفظ هذا الخادم بالرسالة في مجلد واحد على الأكثر.
        [two] يحتفظ هذا الخادم بالرسالة في مجلدين على الأكثر.
        [few] يحتفظ هذا الخادم بالرسالة في { $most } مجلدات على الأكثر.
        [many] يحتفظ هذا الخادم بالرسالة في { $most } مجلدًا على الأكثر.
       *[other] يحتفظ هذا الخادم بالرسالة في { $most } مجلد على الأكثر.
    }
sync-jmap-the-attachments-are-larger-than-this = المرفقات أكبر مما يرسله هذا الخادم ({ $megabytes } ميغابايت على الأكثر).
sync-jmap-this-jmap-server-doesnt-send-mail = لا يرسل خادم JMAP هذا البريد.
sync-jmap-the-jmap-servers-identities-arent-in = هويات خادم JMAP ليست بصيغة يستطيع Picacho قراءتها.
sync-jmap-this-jmap-server-cant-promise-this = لا يستطيع خادم JMAP هذا ضمان بقاء هذه الرسالة مشفّرة طوال المسار (فهو لا يتيح REQUIRETLS)، لذا لم تُرسل. أوقف «اشتراط التشفير أثناء النقل» (الإعدادات ← الإرسال) لإرسالها على أي حال.
sync-jmap-this-jmap-server-cant-hold-a = لا يستطيع خادم JMAP هذا إمساك رسالة كل هذه المدة قبل إرسالها.
sync-jmap-the-time-to-send-is-out = وقت الإرسال خارج النطاق.
sync-jmap-the-account-has-neither-a-drafts = ليس للحساب مجلد مسودات ولا مجلد مرسلة للإرسال منه.
sync-jmap-the-jmap-server-didnt-answer-the-2 = لم يردّ خادم JMAP على الإرسال.
sync-jmap-the-server-didnt-send-the-message = لم يرسل الخادم الرسالة.
sync-jmap-the-server-didnt-send-the-message-2 = لم يرسل الخادم الرسالة: { $error }
sync-jmap-the-server-didnt-say-whether-it = لم يذكر الخادم هل أرسل الرسالة.
sync-jmap-the-server-kept-its-record-of = احتفظ الخادم بسجل الإرسال: { $error }
sync-jmap-the-server-couldnt-take-the-message = تعذّر على الخادم استرجاع الرسالة: { $error }
sync-jmap-the-server-didnt-change-the-sending = لم يغيّر الخادم عنوان الإرسال: { $error }
sync-jmap-the-server-doesnt-let-this-account = لا يسمح الخادم لهذا الحساب بالإرسال باسم { $email }.
sync-jmap-the-server-didnt-add-the-sending = لم يضف الخادم عنوان الإرسال: { $error }
sync-jmap-the-server-didnt-say-which-sending = لم يذكر الخادم أي عنوان إرسال أضافه.
sync-jmap-the-server-didnt-remove-the-sending = لم يزل الخادم عنوان الإرسال: { $error }
sync-jmap-the-jmap-servers-reading-of-the = قراءة خادم JMAP للرسالة ليست بصيغة يستطيع Picacho قراءتها.
sync-jmap-the-server-didnt-take-the-data = لم يقبل الخادم البيانات: { $error }
sync-jmap-the-server-didnt-say-where-it = لم يذكر الخادم أين حفظ البيانات.
sync-jmap-the-servers-data-isnt-base64 = بيانات الخادم ليست base64.
sync-jmap-the-servers-data-doesnt-match-its = بيانات الخادم لا تطابق ملخّصها؛ فقد تغيّرت في الطريق.
sync-jmap-this-jmap-server-cant-send-read = لا يستطيع خادم JMAP هذا إرسال إيصالات القراءة.
sync-jmap-the-server-didnt-send-the-read = لم يرسل الخادم إيصال القراءة: { $error }
sync-jmap-the-jmap-servers-away-reply-isnt = رد الغياب في خادم JMAP ليس بصيغة يستطيع Picacho قراءتها.
sync-jmap-this-jmap-server-doesnt-offer-an = لا يتيح خادم JMAP هذا ردًا تلقائيًا أثناء الغياب.
sync-jmap-the-server-didnt-save-the-away = لم يحفظ الخادم رد الغياب: { $error }
sync-jmap-this-jmap-server-doesnt-push-changes = لا يدفع خادم JMAP هذا التغييرات.
sync-jmap-the-jmap-event-stream-answered = ردّ تدفق أحداث JMAP بالرمز { $status }.
sync-jmap-the-jmap-event-stream-sent-more = أرسل تدفق أحداث JMAP أكثر مما يمكن أن يكون حدثًا.
sync-jmap-this-jmap-server-doesnt-offer-server = لا يتيح خادم JMAP هذا عوامل تصفية الخادم (JMAP for Sieve Scripts).
sync-jmap-the-jmap-servers-filter-scripts-arent = سكربتات عوامل التصفية في خادم JMAP ليست بصيغة يستطيع Picacho قراءتها.
sync-jmap-these-filters-are-larger-than-the = عوامل التصفية هذه أكبر مما يحتفظ به الخادم ({ $most } بايتًا على الأكثر). أزل بعض القواعد.
sync-jmap-this-server-takes-filter-names-of = يقبل هذا الخادم أسماء عوامل تصفية تصل إلى { $most } بايتًا.
sync-jmap-the-filter-server-rejected-the-filters = رفض خادم عوامل التصفية عوامل التصفية: { $error }
sync-jmap-the-server-keeps-at-most-filter = يحتفظ الخادم بـ { $most } سكربتات عوامل تصفية على الأكثر، ولديه هذا العدد. أزل واحدًا أولًا.
sync-jmap-the-server-didnt-save-the-filters = لم يحفظ الخادم عوامل التصفية: { $error }
sync-jmap-the-server-didnt-take-the-message = لم يقبل الخادم الرسالة: { $error }
sync-jmap-the-server-didnt-say-where-the = لم يذكر الخادم أين ذهبت الرسالة.
sync-jmap-the-jmap-server-didnt-answer-2 = لم يردّ خادم JMAP على { $method }.
sync-jmap-another-server = خادم آخر
sync-jmap-couldnt-reach-the-jmap-server = تعذّر الوصول إلى خادم JMAP: { $error }
sync-jmap-the-server-didnt-copy-message = لم ينسخ الخادم الرسالة { $id }: { $error }
sync-jmap-the-jmap-event-stream-went-silent = صمت تدفق أحداث JMAP.
sync-jmap-the-jmap-server-is-limiting-requests = يحدّ خادم JMAP من الطلبات ({ $status })؛ وتنتظر المزامنة في الخلفية قليلًا.
sync-jmap-the-jmap-server-refused-the-request = رفض خادم JMAP الطلب
sync-jmap-the-jmap-server-refused-method = رفض خادم JMAP { $method }
sync-jmap-this-account-is-shared-with-you = هذا الحساب مشترك معك للقراءة فقط، لذا لا يمكن تغييره ({ $method }).
sync-jmap-the-jmap-server-cant-say-what = لا يستطيع خادم JMAP تحديد ما تغيّر ({ $method })، لذا يُقرأ كل شيء مرة أخرى.
sync-jscal-this-jmap-server-has-no-calendars = ليس لخادم JMAP هذا تقويمات.
sync-jscal-this-jmap-server-doesnt-keep-those = لا يحتفظ خادم JMAP هذا بتلك.
sync-jscal-only-calendars-and-address-books-are = التقويمات وقوائم المهام ودفاتر العناوين وحدها تُشارَك بهذه الطريقة.
sync-jscal-the-server-didnt-share-it = لم يشاركه الخادم: { $error }
sync-jscal-this-jmap-server-has-no-directory = ليس لخادم JMAP هذا دليل للأشخاص.
sync-jscal-this-jmap-server-doesnt-share = لا يشارك خادم JMAP هذا التقويمات ولا قوائم المهام ولا دفاتر العناوين: ليس لديه دليل للأشخاص.
sync-jscal-not-an-id-the-server-gave = ذلك ليس معرّفًا أعطاه هذا الخادم.
sync-jscal-address-books-have-no-free-busy = تُشارَك دفاتر العناوين للقراءة، أو للقراءة والكتابة؛ أما متاح/مشغول فللتقويم.
sync-jscal-the-server-no-longer-has-it = لم يعد الخادم يملكه. اقرأ تقويماتك أو دفاتر عناوينك مرة أخرى.
sync-jscal-its-yours-already = إنه لك بالفعل: شاركه مع شخص آخر.
sync-jscal-the-server-didnt-change-the-event = لم يغيّر الخادم الحدث: { $error }
sync-jscal-the-server-didnt-add-the-event = لم يضف الخادم الحدث: { $error }
sync-jscal-the-server-didnt-say-which-event = لم يذكر الخادم أي حدث أضافه.
sync-jscal-the-server-didnt-remove-the-event = لم يزل الخادم الحدث.
sync-jscal-the-server-didnt-make-the-calendar = لم ينشئ الخادم التقويم: { $error }
sync-jscal-no-calendar-id = لا معرّف تقويم.
sync-jscal-this-jmap-server-has-no-contacts = ليس لخادم JMAP هذا جهات اتصال.
sync-jscal-the-server-didnt-change-the-contact = لم يغيّر الخادم جهة الاتصال: { $error }
sync-jscal-no-address-book-on-the-server = لا يستطيع أي دفتر عناوين على الخادم قبول جهات اتصال جديدة.
sync-jscal-the-server-didnt-add-the-contact = لم يضف الخادم جهة الاتصال: { $error }
sync-jscal-no-contact-id = لا معرّف جهة اتصال.
sync-jscal-this-contact-isnt-on-the-jmap = جهة الاتصال هذه ليست على خادم JMAP.
sync-jscal-the-server-didnt-remove-the-contact = لم يزل الخادم جهة الاتصال.
sync-jscal-the-server-didnt-make-the-address = لم ينشئ الخادم دفتر العناوين: { $error }
sync-jscal-no-address-book-id = لا معرّف دفتر عناوين.
sync-jscal-your-calendar-server-cant-say-when = لا يستطيع خادم تقويمك تحديد متى يكون الآخرون متاحين.
sync-jscal-the-server-didnt-rename-the-calendar = لم يعد الخادم تسمية التقويم: { $error }
sync-jscal-the-server-didnt-delete-the-calendar = لم يحذف الخادم التقويم: { $error }
sync-jscal-the-server-didnt-rename-the-address = لم يعد الخادم تسمية دفتر العناوين: { $error }
sync-jscal-the-server-didnt-delete-the-address = لم يحذف الخادم دفتر العناوين: { $error }
sync-jscal-this-jmap-server-doesnt-offer-calendars = لا يتيح خادم JMAP هذا التقويمات.
sync-jscal-this-jmap-server-doesnt-offer-contacts = لا يتيح خادم JMAP هذا جهات الاتصال.
sync-jscal-someone = شخص ما
sync-jscal-a-calendar = تقويم
sync-jscal-stopped-sharing-with-you = أوقف { $who } مشاركة { $name } معك.
sync-jscal-shared-with-you = شارك { $who } { $name } معك.
sync-jscal-changed-what-you-may-do-with = غيّر { $who } ما يُسمح لك بفعله مع { $name }.
sync-jscal-an-event = حدث
sync-jscal-added = أضاف { $who } { $title }.
sync-jscal-removed = أزال { $who } { $title }.
sync-jscal-changed = غيّر { $who } { $title }.
sync-jscal-refused = رُفض
sync-jscal-this-jmap-server-has-no-tasks = ليس لخادم JMAP هذا مهام.
sync-jscal-the-server-didnt-make-the-task-list = لم ينشئ الخادم قائمة المهام: { $error }
sync-jscal-the-server-didnt-rename-the-task-list = لم يعد الخادم تسمية قائمة المهام: { $error }
sync-jscal-the-server-didnt-delete-the-task-list = لم يحذف الخادم قائمة المهام: { $error }
sync-jscal-no-task-list-id = لا معرّف قائمة مهام.
sync-jscal-the-server-didnt-change-the-task = لم يغيّر الخادم المهمة: { $error }
sync-jscal-the-server-didnt-add-the-task = لم يضف الخادم المهمة: { $error }
sync-jscal-the-server-didnt-say-which-task = لم يذكر الخادم أي مهمة أضافها.
sync-jscal-the-server-didnt-remove-the-task = لم يزل الخادم المهمة.
sync-jscal-you-may-not-make-task-lists = لا يتيح لك هذا الحساب إنشاء قوائم مهام.

sync-jscal-a-task = مهمة
sync-keys-the-key-found-is-too-large = المفتاح الذي عُثر عليه كبير جدًا.
sync-keys-keys-openpgp-org-couldnt-be-reached = تعذّر الوصول إلى keys.openpgp.org.
sync-keys-keys-openpgp-org-answered = ردّ keys.openpgp.org بالرمز { $status }.
sync-keys-enter-a-keyserver-address = أدخل عنوان خادم مفاتيح.
sync-keys-that-isnt-a-valid-keyserver-address = ذلك ليس عنوان خادم مفاتيح صالحًا.
sync-keys-keyservers-must-use-https-or-hkps = يجب أن تستخدم خوادم المفاتيح HTTPS (أو hkps://).
sync-keys-keyserver-address-has-no-host = ليس لعنوان خادم المفاتيح مضيف.
sync-keys-couldnt-be-reached = تعذّر الوصول إلى { $host }.
sync-keys-answered = ردّ { $host } بالرمز { $status }.
sync-keys-no-email-addresses-on-your-keys = تعذّر تصدير أي عناوين بريد إلكتروني على مفاتيحك لـ WKD.
sync-keys-keys-openpgp-org-answered-2 = ردّ keys.openpgp.org بالرمز { $status }: { $why }
sync-keys-keys-openpgp-org-didnt-answer-as = لم يردّ keys.openpgp.org كما هو متوقع.
sync-keys-keys-openpgp-org-couldnt-send-the = تعذّر على keys.openpgp.org إرسال رسالة التأكيد ({ $status }).
sync-keys-a-whole-fingerprint-is-needed-to = البصمة كاملة لازمة للبحث عن مفتاح.
sync-keys-the-addresss-own-domain-wkd = نطاق العنوان نفسه (WKD)
sync-keys-the-addresss-domains-dnssec-signed-dns = DNS الموقّع بـ DNSSEC لنطاق العنوان (OPENPGPKEY)
sync-keys-the-addresss-domains-dns-openpgpkey-unverified = DNS لنطاق العنوان (OPENPGPKEY، غير متحقَّق منه)
sync-keys-it-refused-the-key = رفض المفتاح
sync-mime-end-to-end-encryption = تشفير من طرف إلى طرف
sync-mime-encrypted-but-not-decrypted-here = مشفّرة، لكن لم يُفك تشفيرها هنا
sync-mime-standard-encryption-tls = تشفير قياسي (TLS)
sync-mime-not-encrypted-in-transit = غير مشفّرة أثناء النقل
sync-mime-not-recorded = غير مسجّل
sync-mime-attachment-deleted-note = حُذف المرفق "{ $name }" ({ $size }، { $kind }) من هذه الرسالة في { $date }.
sync-mime-attachment-detached-note = فُصل المرفق "{ $name }" ({ $size }، { $kind }) عن هذه الرسالة في { $date } وحُفظ في: { $path }
sync-mime-choose-attachments-to-remove = اختر المرفقات المراد إزالتها.
sync-mime-the-attachment-is-no-longer-in = لم يعد المرفق في هذه الرسالة. افتح الرسالة مرة أخرى.
sync-mime-only-attachments-can-be-removed = لا يمكن إزالة سوى المرفقات من رسالة، وليس نصها.
sync-mime-the-message-couldnt-be-rewritten = تعذّرت إعادة كتابة الرسالة دون مرفقاتها؛ وتُركت كما كانت.
sync-mime-still-holds-files = يحتوي { $name } أيضًا على { $files }. أزلها معه أو أبقِه.
sync-mime-formatted-version-differs = يختلف { $name } بين النسخة النصية والنسخة المنسّقة، لذا لا يمكن إزالته.
sync-mime-line-endings-cant-be-kept = ستغيّر الإزالة ملفًا آخر في هذه الرسالة، لذا لم يُزل شيء.
sync-mime-saved-file-is-incomplete = سينقص الملف المحفوظ شيء مما في هذا الملف، لذا يبقى في الرسالة. يمكنك مع ذلك حفظه أو حذفه.
sync-models-couldnt-reach-the-model-download = تعذّر الوصول إلى تنزيل النموذج
sync-models-the-model-download-answered = ردّ تنزيل النموذج بالرمز { $status }
sync-models-the-model-download-is-larger-than = تنزيل النموذج أكبر من المتوقع
sync-models-the-model-download-was-interrupted = انقطع تنزيل النموذج
sync-msg-this-msg-file-couldnt-be-read = تعذّرت قراءة ملف ‎.msg هذا.
sync-msg-this-msg-file-is-too-large = ملف ‎.msg هذا أكبر من أن يُفتح.
sync-msg-embedded-msg-files-are-nested-too = ملفات ‎.msg المضمّنة متداخلة بعمق كبير.
sync-msg-unexpected-end-of-msg-file = نهاية غير متوقعة لملف ‎.msg
sync-msg-not-a-valid-outlook-msg-file = ليس ملف Outlook ‎.msg صالحًا (ترويسة OLE2 مفقودة).
sync-msg-unsupported-msg-sector-size = حجم قطاع ‎.msg غير مدعوم.
sync-msg-unsupported-msg-mini-sector-size = حجم قطاع صغير في ‎.msg غير مدعوم.
sync-msg-empty-msg-directory = دليل ‎.msg فارغ.
sync-msg-missing-msg-stream = تدفق ‎.msg مفقود
sync-msg-this-msg-file-is-larger-than = ملف ‎.msg هذا أكبر مما يذكر.
sync-msg-sector-overflow = فيض قطاع
sync-msg-truncated-msg-sector = قطاع ‎.msg مبتور
sync-msg-mini-sector-overflow = فيض قطاع صغير
sync-msg-an-embedded-message-in-this-msg = رسالة مضمّنة في ملف ‎.msg هذا تدور على نفسها.
sync-msg-truncated-compressed-rtf = RTF مضغوط مبتور
sync-msg-compressed-rtf-too-large = RTF مضغوط كبير جدًا
sync-msg-unsupported-compressed-rtf-magic = رقم سحري لـ RTF مضغوط غير مدعوم
sync-mta-sts-the-policy-gives-twice = تذكر السياسة { $key } مرتين
sync-mta-sts-unknown-policy-mode = وضع سياسة غير معروف { $mode }
sync-mta-sts-max-age-isnt-a-number = max_age ليس رقمًا
sync-mta-sts-not-an-stsv1-policy = ليست سياسة STSv1
sync-mta-sts-the-policy-has-no-mode = ليس للسياسة وضع
sync-mta-sts-the-policy-names-no-mail-servers = لا تذكر السياسة أي خوادم بريد
sync-mta-sts-the-policy-has-no-max-age = ليس للسياسة max_age
sync-mta-sts-the-policys-max-age-is-too = max_age للسياسة كبير جدًا
sync-mta-sts-isnt-a-domain-name-that-can = { $domain } ليس اسم نطاق يمكنه نشر سياسة
sync-mta-sts-couldnt-fetch = تعذّر جلب { $url }
sync-mta-sts-answered = ردّ { $url } بالرمز { $status }
sync-mta-sts-isnt-plain-text = { $url } ليس نصًا عاديًا
sync-mta-sts-couldnt-read = تعذّرت قراءة { $url }
sync-mta-sts-is-too-large = { $url } كبير جدًا
sync-mta-sts-isnt-a-domain-name = { $domain } ليس اسم نطاق
sync-oauth-the-servers-sign-in-keys-jwks = مفاتيح تسجيل الدخول في الخادم (jwks_uri) لا تُقدَّم عبر https.
sync-oauth-the-servers-sign-in-doesnt-support = لا يدعم تسجيل الدخول في الخادم PKCE مع S256، الذي يشترطه Picacho.
sync-oauth-the-servers-sign-in-settings-have = ليس في إعدادات تسجيل الدخول في الخادم نقطة نهاية تفويض https.
sync-oauth-the-servers-sign-in-settings-have-2 = ليس في إعدادات تسجيل الدخول في الخادم نقطة نهاية رمز https.
sync-oauth-doesnt-offer-browser-sign-in-for = لا يتيح { $host } تسجيل الدخول عبر المتصفح لتطبيقات البريد{ $detail }. استخدم كلمة مرور أو رمز API بدلًا من ذلك.
sync-oauth-the-sign-in-services-address-isnt = عنوان خدمة تسجيل الدخول غير صالح.
sync-oauth-the-sign-in-services-address-must = يجب أن يبدأ عنوان خدمة تسجيل الدخول بـ https://.
sync-oauth-its-sign-in-settings-are-for = إعدادات تسجيل الدخول فيه لـ { $named }، وليس { $issuer }
sync-oauth-isnt-a-sign-in-service-picacho = { $issuer } ليس خدمة تسجيل دخول يستطيع Picacho استخدامها{ $detail }. تحقق من العنوان مع مؤسستك.
sync-oauth-its-sign-in-settings-name-no = لا تذكر إعدادات تسجيل الدخول فيه أي مُصدِر
sync-oauth-its-sign-in-settings-are-for-2 = إعدادات تسجيل الدخول فيه لـ { $issuer }، وليس { $origin }
sync-oauth-the-server-registered-picacho-without-a = سجّل الخادم Picacho دون معرّف عميل.
sync-oauth-couldnt-reach-the-server-to-register = تعذّر الوصول إلى الخادم لتسجيل Picacho لتسجيل الدخول.
sync-oauth-the-server-didnt-register-picacho-for = لم يسجّل الخادم Picacho لتسجيل الدخول عبر المتصفح.
sync-oauth-tokens-are-only-given-up-over = لا تُسلَّم الرموز إلا عبر https.
sync-oauth-unexpected-profile-picture-address = عنوان صورة ملف شخصي غير متوقع
sync-oauth-could-not-open-the-system-browser = تعذّر فتح متصفح النظام
sync-oauth-sign-in-cancelled = أُلغي تسجيل الدخول.
sync-oauth-sign-in-timed-out-please-try = انتهت مهلة تسجيل الدخول. حاول مرة أخرى.
sync-oauth-the-sign-in-answered-for-another = ردّ تسجيل الدخول لخادم آخر ({ $given })؛ ولم يتم تسجيل دخول.
sync-oauth-the-sign-ins-id-token-couldnt = تعذّرت قراءة رمز المعرّف (ID token) لتسجيل الدخول.
sync-oauth-the-sign-ins-id-token-came = جاء رمز المعرّف لتسجيل الدخول من خادم آخر ({ $issuer }).
sync-oauth-the-sign-ins-id-token-was = صدر رمز المعرّف لتسجيل الدخول لتطبيق آخر.
sync-oauth-the-sign-ins-id-token-doesnt = لا يذكر رمز المعرّف لتسجيل الدخول لأي من تطبيقاته صدر.
sync-oauth-the-sign-ins-id-token-has = ليس لرمز المعرّف لتسجيل الدخول انتهاء صلاحية.
sync-oauth-the-sign-ins-id-token-has-2 = انتهت صلاحية رمز المعرّف لتسجيل الدخول. تحقق من ساعة هذا الجهاز.
sync-oauth-the-sign-ins-id-token-doesnt-2 = رمز المعرّف لتسجيل الدخول لا يخص تسجيل الدخول هذا.
sync-oauth-the-sign-ins-id-token-names = لا يذكر رمز المعرّف لتسجيل الدخول أي حساب.
sync-oauth-only-google-accounts-are-asked-for = حسابات Google، وحسابات Outlook التي تستخدم Microsoft Graph، وحدها يُطلب منها مزيد من الوصول بهذه الطريقة.
sync-oauth-doesnt-let-mail-apps-sign-in = لا يتيح { $host } لتطبيقات البريد تسجيل الدخول عبر المتصفح دون تسجيلها أولًا. استخدم كلمة مرور أو رمز API بدلًا من ذلك.
sync-oauth-your-organizations-sign-in-doesnt-let = لا يتيح تسجيل دخول مؤسستك لتطبيقات البريد تسجيل نفسها. اطلب من مسؤولك معرّف عميل لـ Picacho (عميل عام مع إعادة توجيه http://127.0.0.1) وأدخله ضمن «إعدادات الخادم».
sync-oauth-the-sign-in-didnt-allow-everything = لم يسمح تسجيل الدخول بكل ما طلبه Picacho (لم يُمنح { $scopes }). سجّل الدخول مرة أخرى واسمح به.
sync-oauth-could-not-reach-pinal-accounts-check = تعذّر الوصول إلى Pinal Accounts. تحقق من اتصالك.
sync-oauth-pinal-accounts-is-not-answering-sign = لا يردّ Pinal Accounts على طلبات تسجيل الدخول.
sync-oauth-pinal-accounts-is-misconfigured = Pinal Accounts مضبوط بشكل خاطئ
sync-oauth-pinal-accounts-returned-an-unexpected-sign = أعاد Pinal Accounts عنوان تسجيل دخول غير متوقع.
sync-oauth-pinal-accounts-answered-for-another-account = ردّ Pinal Accounts لحساب آخر.
sync-oauth-has-no-pinal-mail-address-pinal = ليس لدى { $account } عنوان Pinal Mail. Pinal Mail للحسابات المنشأة بعنوان @{ $domain }.
sync-oauth-pinal-did-not-let-picacho-stay = لم يسمح Pinal لـ Picacho بالبقاء مسجّلًا الدخول. حاول مرة أخرى.
sync-oauth-sign-in-failed-at-the-token = فشل تسجيل الدخول عند خطوة الرمز ({ $status }: { $code }{ $aadsts }). حاول مرة أخرى.
sync-oauth-provider-did-not-return-an-access = لم يعد المزوّد رمز وصول
sync-oauth-the-sign-in-issued-a-token = أصدر تسجيل الدخول { $kind ->
        [untyped] رمزًا بلا نوع
       *[other] رمزًا من النوع { $kind }
    }، ولا يستطيع Picacho استخدامه؛ فهو يحتاج إلى رمز حامل (bearer).
sync-oauth-your-sign-in-expired-reconnect-the = انتهت صلاحية تسجيل دخولك. أعد ربط الحساب.
sync-oauth-no-issuer = لا مُصدِر
sync-oauth-sign-in-was-cancelled = أُلغي تسجيل الدخول.
sync-oauth-sign-in-was-declined = رُفض تسجيل الدخول: { $error }
sync-oauth-sign-in-complete-you-can-return = سُجّل الدخول. عُد إلى Picacho.
sync-oauth-sign-in-could-not-be-completed = فشل تسجيل الدخول. عُد إلى Picacho وحاول مرة أخرى.
sync-oauth-none-named = لا شيء مسمّى
sync-oauth-this-pinal-account = حساب Pinal هذا
sync-pop-incomplete-or-oversized-pop3-status = حالة POP3 غير كاملة أو كبيرة جدًا
sync-pop-invalid-pop3-status = حالة POP3 غير صالحة
sync-pop-invalid-pop3-message-number = رقم رسالة POP3 غير صالح
sync-pop-invalid-pop3-command = أمر POP3 غير صالح
sync-pop-the-server-refused-the-token = رفض الخادم الرمز ({ $reason })
sync-pop-invalid-pop3-sign-in-reply = رد تسجيل دخول POP3 غير صالح
sync-pop-pop3-connection-closed-unexpectedly = أُغلق اتصال POP3 بشكل غير متوقع
sync-pop-incomplete-pop3-response-line = سطر رد POP3 غير كامل
sync-pop-pop3-response-exceeds-the-download-limit = رد POP3 يتجاوز حد التنزيل
sync-pop-invalid-pop3-stat-reply = رد POP3 STAT غير صالح
sync-pop-invalid-pop3-uidl-encoding = ترميز POP3 UIDL غير صالح
sync-pop-invalid-pop3-uidl = POP3 UIDL غير صالح
sync-pop-invalid-pop3-uidl-entry = إدخال POP3 UIDL غير صالح
sync-pop-invalid-pop3-uidl-identity = هوية POP3 UIDL غير صالحة
sync-pop-duplicate-pop3-uidl-identity-or-message = هوية POP3 UIDL مكررة أو رقم رسالة مكرر
sync-pop-doesnt-offer-encryption-stls-on-port = لا يتيح { $host } التشفير (STLS) على المنفذ { $port }؛ ولن يسجّل Picacho الدخول إليه. استخدم المنفذ 995 مع TLS من البداية.
sync-pop-the-pop3-server-refused-to-start = رفض خادم POP3 بدء التشفير (STLS)؛ ولم تُرسل كلمة مرورك
sync-pop-unexpected-data-from-the-pop3-server = بيانات غير متوقعة من خادم POP3 قبل بدء التشفير
sync-pop-pop3-tls-handshake-failed = فشلت مصافحة TLS لـ POP3: { $error }
sync-pop-doesnt-take-sign-in-tokens-sasl = لا يقبل { $host } رموز تسجيل الدخول (SASL OAUTHBEARER أو XOAUTH2). اسأل مؤسستك هل يدعم خادم POP3 لديها تسجيل الدخول الموحّد.
sync-pop-doesnt-offer-kerberos-sign-in-sasl = لا يتيح { $host } تسجيل الدخول عبر Kerberos (SASL GSSAPI). أوقف Kerberos لهذا الحساب لاستخدام كلمة مرور.
sync-pop-offers-no-sign-in-method-picacho = لا يتيح { $host } أي طريقة تسجيل دخول يدعمها Picacho.
sync-pop-cant-take-a-sign-in-name = لا يستطيع { $host } قبول اسم تسجيل دخول أو كلمة مرور بأحرف غير ASCII (POP3 UTF8 USER).
sync-pop-the-pop3-mailbox-is-in-use = صندوق POP3 قيد الاستخدام من جلسة أخرى
sync-pop-the-pop3-server-limits-how-often-this = يحدّ خادم POP3 من عدد مرات تسجيل دخول هذا الحساب
sync-pop-the-pop3-server-has-a-temporary = لدى خادم POP3 مشكلة مؤقتة
sync-pop-the-pop3-server-has-a-lasting = لدى خادم POP3 مشكلة دائمة
sync-pop-the-pop3-server-cant-handle-utf-8 = لا يستطيع خادم POP3 التعامل مع UTF-8 هنا
sync-pop-pop3-server-rejected-the-request = رفض خادم POP3 الطلب
sync-proton-proton-ended-this-session-sign-in = أنهى Proton هذه الجلسة. سجّل الدخول مرة أخرى لمواصلة استخدام هذا الحساب.
sync-proton-this-build-has-no-pass-registration = بُنيت هذه النسخة من Picacho دون تسجيل Proton Pass (PICACHO_PROTON_PASS_APP_TOKEN).
sync-proton-proton-wants-to-check-that-its = يريد Proton التحقق من أنك أنت، ولم يُجتز تحققه. حاول مرة أخرى لتراه.
sync-proton-proton-didnt-accept-this-app-proton = لم يقبل Proton هذا التطبيق ({ $message }). ولا يزال Proton Mail Bridge يعمل مع هذا الحساب.
sync-proton-proton-refused-this-sign-in-start = رفض Proton تسجيل الدخول هذا { $step } ({ $error }). ابدأ من جديد بكلمة مرورك.
sync-proton-protons-check-was-closed-before-it = أُغلق تحقق Proton قبل أن ينتهي. سجّل الدخول مرة أخرى لتجربته ثانية.
sync-proton-proton-wants-to-check-that-its-2 = يريد Proton التحقق من أنك أنت، وهذا يتطلب Microsoft Edge WebView2. ثبّته من go.microsoft.com/fwlink/p/?LinkId=2124703 وسجّل الدخول مرة أخرى.
sync-proton-couldnt-find-picacho-to-show-protons = تعذّر العثور على Picacho لعرض تحقق Proton
sync-proton-couldnt-open-a-window-for-protons = تعذّر فتح نافذة لتحقق Proton
sync-proton-sign-in-cancelled = أُلغي تسجيل الدخول.
sync-proton-proton-wants-to-check-that-its-3 = يريد Proton التحقق من أنك أنت، لكن تعذّر عرض تحققه هنا. استخدم Proton Mail Bridge، أو سجّل الدخول مرة واحدة في account.proton.me وحاول مرة أخرى.
sync-proton-proton-still-asks-to-check-that = لا يزال Proton يطلب التحقق من أنك أنت بعد { $checks } محاولات. انتظر قليلًا، ثم سجّل الدخول مرة أخرى.
sync-proton-proton-didnt-accept-this-email-address = لم يقبل Proton عنوان البريد الإلكتروني وكلمة المرور هذين.
sync-proton-protons-sign-in-couldnt-be-verified = تعذّر التحقق من تسجيل الدخول في Proton ({ $why }). لم يُرسل شيء؛ حاول مرة أخرى.
sync-proton-couldnt-sign-in-to-proton = تعذّر تسجيل الدخول إلى Proton
sync-proton-enter-the-code-from-your-authenticator = أدخل الرمز من تطبيق المصادقة.
sync-proton-proton-didnt-accept-that-code-enter = لم يقبل Proton ذلك الرمز. أدخل الرمز الحالي من تطبيق المصادقة.
sync-proton-proton-didnt-accept-that-security-key = لم يقبل Proton مفتاح الأمان أو مفتاح المرور ذاك. استخدم واحدًا مسجّلًا في هذا الحساب.
sync-proton-enter-the-mailbox-password = أدخل كلمة مرور صندوق البريد.
sync-proton-sign-in-to-proton-again = سجّل الدخول إلى Proton مرة أخرى.
sync-proton-this-accounts-keys-changed-at-proton = تغيّرت مفاتيح هذا الحساب عند Proton (كلمة مرور جديدة؟). سجّل الدخول مرة أخرى.
sync-proton-this-message-is-no-longer-at = لم تعد هذه الرسالة عند Proton.
sync-proton-the-keys-of-the-address-this = مفاتيح العنوان الذي أُرسلت إليه هذه الرسالة مقفلة أو مفقودة.
sync-proton-that-attachment-is-no-longer-at = لم يعد ذلك المرفق عند Proton.
sync-proton-proton-sent-an-attachment-key-that = أرسل Proton مفتاح مرفق تعذّرت قراءته.
sync-proton-that-folder-no-longer-exists-at = ذلك المجلد لم يعد موجودًا عند Proton.
sync-proton-this-proton-account-has-no-address = ليس لحساب Proton هذا عنوان للكتابة منه.
sync-proton-the-message-couldnt-be-read-to = تعذّرت قراءة الرسالة لحفظها عند Proton.
sync-proton-proton-didnt-say-whether-it-kept = لم يذكر Proton هل احتفظ بالرسالة.
sync-proton-isnt-one-of-this-proton-accounts = { $from } ليس أحد عناوين حساب Proton هذا.
sync-proton-couldnt-reach-proton = تعذّر الوصول إلى Proton: { $why }
sync-proton-proton-said-http-code = رفض Proton تسجيل الدخول هذا { $step }. قال Proton: «{ $message }» (HTTP { $status }، الرمز { $code }). ابدأ من جديد بكلمة مرورك.
sync-proton-http-code = رفض Proton تسجيل الدخول هذا { $step } (HTTP { $status }، الرمز { $code }). ابدأ من جديد بكلمة مرورك.
sync-proton-at-the-password = عند كلمة المرور
sync-proton-at-the-authenticator-code = عند رمز المصادقة
sync-proton-at-the-security-key = عند مفتاح الأمان
sync-proton-that-mailbox-password-didnt-unlock-this = كلمة مرور صندوق البريد تلك لم تفتح مفاتيح هذا الحساب.
sync-proton-the-password-signed-in-but-didnt = سجّلت كلمة المرور الدخول، لكنها لم تفتح مفاتيح هذا الحساب.
sync-proton-while-unlocking-the-account = أثناء فتح الحساب
sync-proton-this-sign-in-has-ended = انتهى تسجيل الدخول هذا. ابدأ من جديد بكلمة مرورك.
sync-proton-push-this-copy-of-picacho-has-no = ليس لهذه النسخة من Picacho مشروع Firebase للإشعارات الفورية.
sync-proton-push-couldnt-make-the-push-device-key = تعذّر إنشاء مفتاح جهاز الإشعارات الفورية: { $error }
sync-proton-push-couldnt-start-receiving-pushes = تعذّر بدء استقبال الإشعارات الفورية: { $error }
sync-public-net-the-address-leads-to-a-local = يؤدي العنوان إلى شبكة محلية.
sync-public-net-the-servers-answer-is-too-large = رد الخادم كبير جدًا.
sync-sasl-the-server-kept-asking-for-more = ظل الخادم يطلب المزيد أثناء تسجيل الدخول.
sync-sasl-the-connections-channel-binding-isnt-known = ربط قناة الاتصال غير معروف.
sync-sasl-the-servers-kerberos-sign-in-didnt = لم يعرض تسجيل الدخول عبر Kerberos في الخادم طبقاته الأمنية.
sync-sasl-the-servers-kerberos-security-layer-offer = عرض طبقة الأمان في Kerberos من الخادم مشوّه.
sync-sasl-the-server-requires-a-kerberos-security = يشترط الخادم طبقة أمان Kerberos لا يستخدمها Picacho (ولا يعرض شيئًا دونها).
sync-sasl-the-servers-scram-reply-isnt-text = رد SCRAM من الخادم ليس نصًا.
sync-sasl-the-server-refused-the-sign-in = رفض الخادم تسجيل الدخول ({ $error }).
sync-sasl-the-servers-scram-reply-has-no = ليس في رد SCRAM من الخادم توقيع.
sync-sasl-the-servers-scram-signature-isnt-base64 = توقيع SCRAM من الخادم ليس base64.
sync-sasl-the-server-couldnt-prove-it-knows = تعذّر على الخادم إثبات أنه يعرف كلمة مرورك (عدم تطابق توقيع SCRAM)؛ لم يتم تسجيل الدخول.
sync-sasl-the-server-sent-an-unexpected-challenge = أرسل الخادم تحدي { $name } غير متوقع.
sync-sasl-the-server-didnt-prove-it-knows = لم يثبت الخادم أنه يعرف كلمة مرورك (لا توقيع SCRAM)؛ لم يتم تسجيل الدخول.
sync-sasl-the-server-accepted-the-kerberos-sign = قبل الخادم تسجيل الدخول عبر Kerberos قبل أن يثبت هويته؛ لم يتم تسجيل الدخول.
sync-sasl-the-server-accepted-before-the-sign-in-ended = قبل الخادم تسجيل الدخول قبل أن ينتهي، دون أن يثبت هويته؛ لم يتم تسجيل الدخول.
sync-sasl-kerberos-made-a-malformed-first-token = أنشأ Kerberos رمزًا أوليًا مشوّهًا.
sync-sasl-the-servers-scram-challenge-isnt-text = تحدي SCRAM من الخادم ليس نصًا.
sync-sasl-the-server-refused-the-sign-in-2 = رفض الخادم تسجيل الدخول ({ $error }).
sync-sasl-the-server-asked-for-a-scram = طلب الخادم امتداد SCRAM لا يعرفه Picacho.
sync-sasl-the-servers-scram-challenge-has-no = ليس في تحدي SCRAM من الخادم nonce.
sync-sasl-the-servers-scram-nonce-doesnt-extend = لا يمتد nonce في SCRAM من الخادم من nonce الخاص بـ Picacho؛ لم يتم تسجيل الدخول.
sync-sasl-the-servers-scram-challenge-has-no-2 = ليس في تحدي SCRAM من الخادم ملح (salt).
sync-sasl-the-servers-scram-salt-isnt-base64 = ملح SCRAM من الخادم ليس base64.
sync-sasl-the-servers-scram-challenge-has-no-3 = ليس في تحدي SCRAM من الخادم عدد تكرارات.
sync-sasl-the-servers-scram-iteration-count-isnt = عدد تكرارات SCRAM من الخادم ليس رقمًا.
sync-sasl-the-server-asked-for-scram-iterations = طلب الخادم { $iterations } تكرارًا لـ SCRAM؛ ويسمح Picacho بما يصل إلى { $max_iterations }.
sync-sasl-the-password-has-a-character-scram = في كلمة المرور حرف لا يستطيع تسجيل الدخول عبر SCRAM استخدامه.
sync-sasl-the-servers-sign-in-challenge-isnt = تحدي تسجيل الدخول من الخادم ليس base64.
sync-sasl-it-needs = { $status }؛ ويحتاج إلى: { $scope }
sync-sieve-the-server-named-a-filter-script = سمّى الخادم سكربت عوامل تصفية باسم فيه فاصل سطر.
sync-sieve-this-server-cant-run-another-script = لا يستطيع هذا الخادم تشغيل سكربت آخر غير سكربت Picacho.
sync-sieve-this-server-cant-send-vacation-replies = لا يستطيع هذا الخادم إرسال ردود الإجازة.
sync-sieve-write-the-vacation-replys-message = اكتب رسالة رد الإجازة.
sync-sieve-enter-dates-like-2026-12-24 = أدخل تواريخ مثل 2026-12-24.
sync-sieve-this-server-cant-limit-vacation-replies = لا يستطيع هذا الخادم حصر ردود الإجازة بتواريخ.
sync-sieve-enter-the-time-zone-like-0100 = أدخل المنطقة الزمنية مثل ‎+0100.
sync-sieve-this-server-cant-send-vacation-replies-2 = لا يستطيع هذا الخادم إرسال ردود الإجازة أكثر من مرة يوميًا.
sync-sieve-enter-the-address-the-vacation-reply = أدخل العنوان الذي يأتي منه رد الإجازة.
sync-sieve-this-server-cant-keep-copies-of = لا يستطيع هذا الخادم الاحتفاظ بنسخ من ردود الإجازة.
sync-sieve-each-filter-needs-something-to-look = يحتاج كل عامل تصفية إلى شيء يبحث عنه.
sync-sieve-this-server-cant-match-patterns-in = لا يستطيع هذا الخادم مطابقة الأنماط في عوامل التصفية.
sync-sieve-this-server-cant-filter-on = لا يستطيع هذا الخادم التصفية حسب { $label } ({ $ext }).
sync-sieve-enter-a-size-in-kilobytes-such = أدخل حجمًا بالكيلوبايت، مثل 5000.
sync-sieve-name-the-header-the-filter-looks = سمِّ الترويسة التي ينظر فيها عامل التصفية.
sync-sieve-this-server-cant-file-mail-into = لا يستطيع هذا الخادم تصنيف البريد في مجلدات.
sync-sieve-isnt-a-folder-filters-can-use = «{ $folder }» ليس مجلدًا يمكن لعوامل التصفية استخدامه.
sync-sieve-this-server-cant-mark-mail-read = لا يستطيع هذا الخادم تعليم البريد كمقروء من عامل تصفية.
sync-sieve-this-server-cant-star-mail-from = لا يستطيع هذا الخادم وضع نجمة على البريد من عامل تصفية.
sync-sieve-enter-the-one-address-mail-is = أدخل العنوان الوحيد الذي يُمرَّر إليه البريد.
sync-sieve-this-server-cant-send-a-copy = لا يستطيع هذا الخادم إرسال نسخة مع الإبقاء على الرسالة أيضًا.
sync-sieve-this-server-cant-refuse-mail-from = لا يستطيع هذا الخادم رفض البريد من عامل تصفية.
sync-sieve-this-server-cant-label-mail-from = لا يستطيع هذا الخادم تصنيف البريد من عامل تصفية.
sync-sieve-the-filter-server-closed-the-connection = أغلق خادم عوامل التصفية الاتصال.
sync-sieve-the-filter-servers-reply-is-too = رد خادم عوامل التصفية طويل جدًا.
sync-sieve-the-filter-server-sent-too-much = أرسل خادم عوامل التصفية أكثر من اللازم.
sync-sieve-the-filter-server-refused-to = { $what ->
        [start-encryption] رفض خادم عوامل التصفية بدء التشفير: { $explain }
        [list-scripts] رفض خادم عوامل التصفية سرد سكربتات عوامل التصفية: { $explain }
        [read-filters] رفض خادم عوامل التصفية قراءة عوامل تصفية Picacho: { $explain }
        [turn-off] رفض خادم عوامل التصفية إيقاف عوامل التصفية: { $explain }
        [remove] رفض خادم عوامل التصفية إزالة عوامل التصفية: { $explain }
       *[turn-on] رفض خادم عوامل التصفية تفعيل عوامل التصفية: { $explain }
    }
sync-sieve-offers-no-filter-server-managesieve-on = لا يتيح { $host } خادم عوامل تصفية (ManageSieve) على المنفذ { $port }
sync-sieve-the-filter-server-refused-the-connection = رفض خادم عوامل التصفية الاتصال: { $text }

sync-sieve-s-filter-server-doesnt-offer-encryption = لا يتيح خادم عوامل التصفية لدى { $host } التشفير (STARTTLS)؛ ولن يسجّل Picacho الدخول إليه.
sync-sieve-unexpected-data-from-the-filter-server = بيانات غير متوقعة من خادم عوامل التصفية قبل بدء التشفير.
sync-sieve-tls-with-s-filter-server-failed = فشل TLS مع خادم عوامل التصفية لدى { $host }: { $error }
sync-sieve-the-filter-server-failed-after-starttls = فشل خادم عوامل التصفية بعد STARTTLS: { $text }
sync-sieve-the-filter-server-offers-no-sign = لا يتيح خادم عوامل التصفية أي طريقة تسجيل دخول يدعمها Picacho.
sync-sieve-the-filter-server-is-busy-try = خادم عوامل التصفية مشغول؛ حاول مرة أخرى لاحقًا.
sync-sieve-the-filter-server-refused-the-sign = رفض خادم عوامل التصفية تسجيل الدخول: { $reply }
sync-sieve-the-filter-server-isnt-answering = لا يردّ خادم عوامل التصفية: { $explain }
sync-sieve-the-filter-server-sends-this-account = يوجّه خادم عوامل التصفية هذا الحساب إلى { $host }، خارج نطاقه؛ ولن يسجّل Picacho الدخول هناك.
sync-sieve-this-accounts-filters-are-kept-on = تُحفظ عوامل تصفية هذا الحساب على { $authority }؛ عيّنه كخادم عوامل التصفية.
sync-sieve-the-filter-server-didnt-say-what = لم يذكر خادم عوامل التصفية ما تستطيعه عوامل التصفية لديه.
sync-sieve-the-filter-server-cant-take-the = لا يستطيع خادم عوامل التصفية قبول عوامل التصفية: { $explain }
sync-sieve-the-filter-server-rejected-the-filters = رفض خادم عوامل التصفية عوامل التصفية: { $explain }
sync-sieve-the-filter-server-refused-to-save = رفض خادم عوامل التصفية حفظ عوامل التصفية: { $explain }
sync-sieve-from = من
sync-sieve-to = إلى
sync-sieve-to-or-cc = إلى أو نسخة

sync-sieve-cc = نسخة (Cc)

sync-sieve-bcc = نسخة مخفية (Bcc)
sync-sieve-subject = الموضوع
sync-sieve-mailing-list = القائمة البريدية
sync-sieve-text = النص
sync-sieve-larger-than-kb = أكبر من (كيلوبايت)
sync-sieve-header = الترويسة
sync-sieve-delivered-to = سُلّمت إلى
sync-sieve-contains = يحتوي على
sync-sieve-is = يساوي
sync-sieve-matches = يطابق
sync-sieve-matches-the-pattern = يطابق النمط

sync-sieve-address-book = دفتر العناوين

sync-sieve-this-server-cant-look-in-lists = لا يستطيع هذا الخادم البحث في دفاتر العناوين أو القوائم بعامل التصفية هذا.

sync-sieve-isnt-a-list-filters-can-use = «{ $list }» ليست قائمة يمكن لعوامل التصفية استخدامها.

sync-sieve-this-server-cant-notify = لا يستطيع هذا الخادم إشعار أحد من عامل تصفية.

sync-sieve-this-server-cant-leave-out-failure-notices = لا يستطيع هذا الخادم إيقاف إشعارات الفشل للبريد الذي يمرره عامل تصفية.

sync-sieve-enter-the-address-notified = أدخل العنوان الوحيد المراد إشعاره.
sync-sieve-the-account-has-no-room-for = ليس للحساب مساحة لمزيد من عوامل التصفية
sync-sieve-the-server-is-busy-try-again = الخادم مشغول؛ حاول مرة أخرى لاحقًا
sync-sieve-the-script-doesnt-exist = السكربت غير موجود
sync-sieve-a-script-by-that-name-already = يوجد سكربت بهذا الاسم بالفعل
sync-sieve-the-script-is-in-use = السكربت قيد الاستخدام
sync-sieve-the-accounts-filters-are-kept-on = تُحفظ عوامل تصفية الحساب على خادم آخر ({ $server })
sync-sieve-the-accounts-filters-are-kept-on-unnamed = تُحفظ عوامل تصفية الحساب على خادم آخر (غير مسمّى)
sync-sieve-parse-a-comment-in-the-script-isnt = تعليق في السكربت غير مغلق.
sync-sieve-parse-a-string-in-the-script-isnt = سلسلة نصية في السكربت غير مغلقة.
sync-sieve-parse-a-text-string-in-the-script = سلسلة text: في السكربت غير مغلقة.
sync-sieve-parse-the-script-has-a-character-sieve = في السكربت حرف لا يستخدمه Sieve: { $character }
sync-sieve-parse-the-script-nests-too-deeply = السكربت متداخل بعمق كبير.
sync-sieve-parse-line = السطر { $line }
sync-sieve-parse-require-comes-first = يأتي «require» قبل كل أمر آخر، خارج أي كتلة.
sync-sieve-parse-require-names-extensions = يأخذ «require» أسماء الامتدادات التي يستخدمها السكربت، كسلسلة نصية أو قائمة سلاسل نصية.
sync-sieve-parse-this-server-doesnt-have = ليس لدى هذا الخادم الامتداد «{ $extension }».
sync-sieve-parse-comes-only-after-an-if = يأتي «{ $command }» فقط مباشرة بعد «if» أو «elsif».
sync-sieve-parse-needs-a-test-and-a-block = «{ $command }» غير مكتوب كما يريده Sieve: يأخذ «if» و«elsif» اختبارًا وكتلة، أما «else» فكتلة وحدها.
sync-sieve-parse-takes-no-test = لا يأخذ «{ $command }» اختبارًا: هل نقص «;» في نهايته؟

sync-sieve-parse-needs-the-extension = يحتاج «{ $command }» إلى الامتداد «{ $extension }» في «require».

sync-sieve-parse-ihave-names-extensions = يأخذ «ihave» أسماء امتدادات، كسلسلة نصية أو قائمة سلاسل نصية.

sync-sieve-parse-error-takes-a-message = يأخذ «error» رسالة واحدة.

sync-sieve-parse-environment-takes = يأخذ «environment» اسم عنصر والقيم التي يُقارَن بها.

sync-sieve-parse-convert-takes = يأخذ «convert» النوع المراد تحويله والنوع الناتج وقائمة معاملات.

sync-sieve-parse-argument-doesnt-fit = لا يمكن أن يأخذ «{ $command }» الوسم «{ $argument }» هنا.

sync-sieve-parse-write-it-like = اكتب «{ $argument }» هكذا: { $example }

sync-sieve-parse-needs-a-time-limit = يحتاج «{ $argument }» أيضًا إلى «:bytimerelative» أو «:bytimeabsolute».
sync-sieve-the-script-is-too-long = السكربت طويل جدًا: يرفع Picacho سكربتات تصل إلى { $kb } كيلوبايت.
sync-sieve-the-script-has-a-control-character = في السكربت حرف تحكم، وهو ما لا يسمح به Sieve.
sync-sieve-parse-the-script-has-something-where-a = في السكربت شيء حيث ينبغي أن يكون أمر.
sync-sieve-parse-a-block-in-the-script-isnt = كتلة في السكربت غير مغلقة.
sync-sieve-parse-a-command-in-the-script-doesnt = أمر في السكربت لا ينتهي بـ ; أو كتلة.
sync-sieve-parse-a-list-in-the-script-isnt = قائمة في السكربت غير مكتوبة بشكل صحيح.
sync-sieve-parse-a-test-list-in-the-script = قائمة اختبارات في السكربت غير مكتوبة بشكل صحيح.
sync-sieve-parse-the-script-has-something-where-a-2 = في السكربت شيء حيث ينبغي أن يكون اختبار.
sync-sieve-parse-the-script-has-an-unmatched-closing = في السكربت قوس إغلاق بلا مقابل.
sync-smtp-the-address-this-message-is-from = أُزيل العنوان الذي أُرسلت منه هذه الرسالة من { $email } (الإعدادات ← الإرسال). اختر آخر في «من».
sync-smtp-the-address-in-from-isnt-valid = العنوان في «من» غير صالح.
sync-smtp-add-at-least-one-recipient = أضف مستلمًا واحدًا على الأقل.
sync-smtp-isnt-a-valid-address = «{ $to }» ليس عنوانًا صالحًا.
sync-smtp-enter-a-valid-reply-to-address = أدخل عنوان Reply-To صالحًا.
sync-smtp-the-picture-cant-be-read = تتعذّر قراءة الصورة { $path }.
sync-smtp-attachments-are-too-large-to-send = المرفقات أكبر من أن تُرسل بالبريد الإلكتروني. شاركها برابط بدلًا من ذلك.
sync-smtp-the-attachment-cant-be-read = يتعذّر قراءة المرفق { $path }.
sync-smtp-the-outgoing-server-closed-the-connection = أغلق الخادم الصادر الاتصال.
sync-smtp-the-outgoing-server-sent-an-invalid = أرسل الخادم الصادر ردًا غير صالح.
sync-smtp-invalid-smtp-command = أمر SMTP غير صالح
sync-smtp-offers-no-sign-in-method-picacho = لا يتيح { $host } أي طريقة تسجيل دخول يدعمها Picacho.
sync-smtp-offers-no-sign-in-method-it-offers = لا يتيح { $host } أي طريقة تسجيل دخول يدعمها Picacho (يتيح { $methods }).
sync-smtp-no-reply-to-the-message = لا رد على الرسالة
sync-smtp-tls-with-failed = فشل TLS مع { $host }: { $error }
sync-smtp-refused-the-connection = رفض { $host } الاتصال: { $explained }
sync-smtp-doesnt-offer-starttls-on-port-picacho = لا يتيح { $host } STARTTLS على المنفذ { $port }؛ ولا يرسل Picacho إلا عبر اتصالات مشفّرة. وإذا كان هذا الخادم يستخدم TLS من البداية، ففعّل «TLS من البداية» له.
sync-smtp-refused-starttls = رفض { $host } الأمر STARTTLS: { $explained }
sync-smtp-unexpected-data-from-before-encryption-started = بيانات غير متوقعة من { $host } قبل بدء التشفير؛ ولم يُرسل شيء.
sync-smtp-the-message-went-to-its-other = ذهبت الرسالة إلى مستلميها الآخرين، لكن ليس إلى { $address }.
sync-smtp-this-message-is-with-its-attachments = حجم هذه الرسالة { $size } مع مرفقاتها؛ ويقبل { $host } حتى { $limit }. أزل مرفقًا أو شاركه برابط.
sync-smtp-cant-promise-this-message-stays-encrypted = لا يستطيع { $host } ضمان بقاء هذه الرسالة مشفّرة طوال المسار (فهو لا يتيح REQUIRETLS)، لذا لم تُرسل. أوقف «اشتراط التشفير أثناء النقل» (الإعدادات ← { $email } ← الإرسال) لإرسالها على أي حال.
sync-smtp-cant-send-to-or-from-addresses = لا يستطيع { $host } الإرسال إلى عناوين أو من عناوين فيها حركات أو أحرف غير لاتينية (لا يوجد SMTPUTF8).
sync-smtp-the-message-went-to-some-recipients = ذهبت الرسالة إلى بعض المستلمين فقط.
sync-smtp-refused-to-start-another-message = رفض { $host } بدء رسالة أخرى: { $explained }
sync-smtp-the-server-refused-the-recipient = رفض الخادم المستلم { $to }.
sync-smtp-the-message-went-to-some-recipients-2 = ذهبت الرسالة إلى بعض المستلمين، لكن الخادم رفض { $to }.
sync-smtp-took-none-of-this-messages-recipients = لم يقبل { $host } أيًّا من مستلمي هذه الرسالة (كثيرون جدًا).
sync-smtp-isnt-a-valid-address-2 = «{ $address }» ليس عنوانًا صالحًا.
sync-smtp-cant-promise-this-message-stays-encrypted-2 = لا يستطيع { $host } ضمان بقاء هذه الرسالة مشفّرة طوال المسار (لا يوجد REQUIRETLS)، لذا لم تُرسل.
sync-smtp-this-message-is-accepts-up-to = حجم هذه الرسالة { $size }؛ ويقبل { $host } حتى { $limit }.
sync-smtp-cant-send-to-this-address-no = لا يستطيع { $host } الإرسال إلى هذا العنوان (لا يوجد SMTPUTF8).
sync-smtp-cant-take-this-messages-8-bit = لا يستطيع { $host } قبول محتوى هذه الرسالة بـ 8 بتات (لا يوجد 8BITMIME).
sync-smtp-isnt-a-valid-address-3 = «{ $address }» ليس عنوانًا صالحًا.
sync-smtp-the-server-refused-to-send-from = رفض الخادم الإرسال من { $address }: { $explained }
sync-smtp-the-server-refused-the-recipient-2 = رفض الخادم المستلم { $address }: { $explained }
sync-smtp-enter-valid-recipient-email-addresses-separated = أدخل عناوين بريد إلكتروني صالحة للمستلمين، مفصولة بفواصل
sync-smtp-the-outgoing-server-cant-hold-this = لا يستطيع الخادم الصادر الاحتفاظ بهذه الرسالة حتى موعدها.
sync-smtp-mb = { $megabytes } ميغابايت
sync-smtp-that-mailbox-doesnt-exist = صندوق البريد ذاك غير موجود
sync-smtp-that-domain-doesnt-exist-or-takes = ذلك النطاق غير موجود أو لا يقبل بريدًا
sync-smtp-that-address-isnt-valid = ذلك العنوان غير صالح
sync-smtp-that-person-has-moved-and-no = انتقل ذلك الشخص ولم يعد يتلقى البريد هناك
sync-smtp-the-server-wont-send-from-this = لن يرسل الخادم من هذا العنوان
sync-smtp-that-domain-takes-no-mail-null = ذلك النطاق لا يقبل بريدًا (null MX)
sync-smtp-that-mailbox-isnt-taking-mail-now = صندوق البريد ذاك لا يقبل بريدًا الآن
sync-smtp-that-mailbox-is-full = صندوق البريد ذاك ممتلئ
sync-smtp-the-message-is-too-large = الرسالة كبيرة جدًا
sync-smtp-the-servers-storage-is-full = مساحة تخزين الخادم ممتلئة
sync-smtp-the-recipients-server-couldnt-be-reached = تعذّر الوصول إلى خادم المستلم
sync-smtp-the-recipients-domain-couldnt-be-routed = تعذّر توجيه البريد إلى نطاق المستلم
sync-smtp-too-many-recipients-for-one-message = مستلمون كثيرون جدًا لرسالة واحدة
sync-smtp-the-server-cant-take-this-messages = لا يستطيع الخادم قبول صيغة هذه الرسالة
sync-smtp-the-server-refused-this-by-its = رفض الخادم هذا بحسب سياسته
sync-smtp-the-sign-in-wasnt-accepted = لم يُقبل تسجيل الدخول
sync-smtp-this-account-is-disabled = هذا الحساب معطّل
sync-smtp-spf-says-this-server-may-not = يقول SPF إن هذا الخادم قد لا يرسل لهذا العنوان
sync-smtp-the-message-failed-the-receiving-servers = فشلت الرسالة في فحوص المرسل لدى الخادم المستقبِل
sync-smtp-the-server-cant-keep-the-message = لا يستطيع الخادم إبقاء الرسالة مشفّرة طوال المسار
sync-smtp-the-server-cant-take-this-now = لا يستطيع الخادم قبول هذا الآن؛ وقد يقبله لاحقًا
sync-smtp-the-outgoing-server-refused-ehlo = رفض الخادم الصادر EHLO: { $explained }
sync-smtp-refused-the-sign-in-with = رفض { $host } تسجيل الدخول بـ { $name }: { $why }
sync-smtp-the-server-refused-the-message = رفض الخادم الرسالة: { $explained }
sync-smtp-the-server-couldnt-fetch-the-message = تعذّر على الخادم جلب الرسالة لإرسالها: { $explained }
sync-smtp-smtp-delivery-failed-your-draft-has = فشل الإرسال عبر SMTP. مسودتك محفوظة؛ تحقق من إعدادات الخادم والحساب.
sync-smtp-the-server-refused-to-send-from-2 = رفض الخادم الإرسال من { $from }: { $explained }
sync-smtp-encrypted-mail-with-bcc-cant-be = لا يمكن إرسال بريد مشفّر مع نسخة مخفية (Bcc) عبر { $service } دون إظهار من تلقى نسخة مخفية. أرسل إليهم على حدة، أو أوقف «تشفير».
sync-stream-mail-server-response-exceeds-the-32 = رد خادم البريد يتجاوز حد أوامر الجلسة البالغ 32 ميغابايت
sync-stream-compressed-imap-stream = تدفق IMAP مضغوط: { $error }
sync-stream-the-server-ended-compression = أنهى الخادم الضغط
sync-websocket-the-jmap-server-agreed-to-more = وافق خادم JMAP على أكثر من امتداد WebSocket واحد.
sync-websocket-the-jmap-server-turned-on-a = فعّل خادم JMAP امتداد WebSocket لم يُطلب.
sync-websocket-the-jmap-server-asked-for-a = طلب خادم JMAP نافذة ضغط أصغر مما يستخدمه Picacho.
sync-websocket-the-jmap-server-agreed-to-websocket = وافق خادم JMAP على ضغط WebSocket بإعداد لا يعرفه Picacho.
sync-websocket-the-jmap-server-agreed-to-websocket-2 = وافق خادم JMAP على ضغط WebSocket دون ما طُلب.
sync-websocket-the-jmap-server-sent-a-websocket = أرسل خادم JMAP رسالة WebSocket لا تُفك ضغطًا.
sync-websocket-the-jmap-server-sent-too-large = أرسل خادم JMAP رسالة WebSocket كبيرة جدًا.
sync-websocket-the-websocket-address-isnt-valid = عنوان WebSocket غير صالح.
sync-websocket-the-websocket-address-doesnt-use-wss = لا يستخدم عنوان WebSocket البروتوكول wss://.
sync-websocket-the-websocket-address-has-no-host = ليس لعنوان WebSocket مضيف.
sync-websocket-tls-with-failed = فشل TLS مع { $host }: { $error }
sync-websocket-the-jmap-servers-websocket-address-isnt = عنوان WebSocket لخادم JMAP غير صالح.
sync-websocket-the-jmap-server-no-longer-accepts = لم يعد خادم JMAP يقبل تسجيل الدخول.
sync-websocket-the-jmap-server-didnt-open-the = لم يفتح خادم JMAP قناة WebSocket: { $reply }
sync-websocket-the-jmap-servers-websocket-answer-is = رد WebSocket من خادم JMAP طويل جدًا.
sync-websocket-the-jmap-servers-answer-didnt-upgrade = لم يرتقِ رد خادم JMAP إلى WebSocket.
sync-websocket-the-jmap-servers-websocket-answer-doesnt = رد WebSocket من خادم JMAP لا يطابق الطلب.
sync-websocket-the-jmap-server-didnt-agree-to = لم يوافق خادم JMAP على التخاطب بـ JMAP عبر WebSocket.
sync-websocket-the-jmap-server-sent-a-websocket-2 = أرسل خادم JMAP إطار WebSocket بتفعيل بتات محجوزة.
sync-websocket-the-jmap-server-sent-a-masked = أرسل خادم JMAP إطار WebSocket مقنَّعًا.
sync-websocket-the-jmap-server-sent-an-invalid = أرسل خادم JMAP إطار تحكم WebSocket غير صالح.
sync-websocket-the-jmap-server-sent-a-websocket-3 = أرسل خادم JMAP تكملة WebSocket دون رسالة.
sync-websocket-the-jmap-server-started-a-websocket = بدأ خادم JMAP رسالة WebSocket داخل أخرى.
sync-websocket-the-jmap-server-sent-a-binary = أرسل خادم JMAP رسالة WebSocket ثنائية.
sync-websocket-the-jmap-server-sent-text-that = أرسل خادم JMAP نصًا ليس UTF-8.
sync-websocket-the-jmap-server-sent-an-unknown = أرسل خادم JMAP إطار WebSocket غير معروف.
sync-wire-mail-server-response-exceeds-the-32 = رد خادم البريد يتجاوز حد أوامر الجلسة البالغ 32 ميغابايت
sync-wire-mail-server-command-timed-out = انتهت مهلة أمر خادم البريد
sync-rest-it-no-longer-exists-at-the = لم يعد موجودًا على الخادم.
sync-rest-your-sign-in-expired-reconnect-the = انتهت صلاحية تسجيل دخولك. أعد ربط الحساب من الإعدادات.
sync-rest-the-server-pointed-elsewhere = وجّه { $service } إلى مكان آخر؛ ولم يُرسل الطلب.
sync-rest-couldnt-reach = تعذّر الوصول إلى { $service }. تحقق من اتصالك.
sync-rest-didnt-accept-the-sign-in = لم يقبل { $service } تسجيل الدخول: { $message }
sync-rest-is-limiting-requests = يحدّ { $service } من الطلبات ({ $status })؛ وسيحاول Picacho مرة أخرى لاحقًا.
sync-rest-answered = ردّ { $service } بالرمز { $status }: { $message }
sync-rest-the-answer-was-too-large = كان رد الخادم كبيرًا جدًا.
sync-gmail-gmail-left-a-request-unanswered = ترك Gmail جزءًا من طلب بلا رد. حاول مرة أخرى.
sync-gmail-gmail-sent-no-source = لم يرسل Gmail مصدر الرسالة.
sync-gmail-gmail-answered-a-batch-in-a = ردّ Gmail بصيغة لا يقرؤها Picacho.
sync-graph-signed-or-encrypted-mail-this-large = لا يمكن إرسال بريد موقّع أو مشفّر بهذا الحجم كاملًا عبر Microsoft 365: أوقف التنسيق (فيُرسل عندئذ بصيغة PGP المضمّنة)، أو أرسل الملفات على حدة، أو أوقف «توقيع» و«تشفير».
sync-graph-microsoft-gave-nowhere-to-upload = لم يعطِ Microsoft 365 مكانًا لرفع المرفق.
sync-graph-the-message-is-too-large-to = الرسالة أكبر من أن تُحفظ قطعة واحدة عند Microsoft 365.
sync-ews-couldnt-reach-the-exchange-server = تعذّر الوصول إلى خادم Exchange في { $url }. تحقق من اتصالك.
sync-ews-exchange-didnt-accept-the-sign-in = لم يقبل Exchange تسجيل الدخول. تحقق من اسم المستخدم (DOMAIN\name أو name@domain) وكلمة المرور.
sync-ews-this-server-accepts-only-basic-sign-in = يقبل خادم Exchange هذا تسجيل الدخول الأساسي (Basic) فقط، الذي يرسل كلمة مرورك نفسها بدلًا من إثبات لها. وإذا كنت تثق بالخادم، ففعّل «السماح بتسجيل الدخول الأساسي» وحاول مرة أخرى.
sync-ews-basic-sign-in-is-only-sent-over-https = يرسل تسجيل الدخول الأساسي كلمة مرورك نفسها، لذا يستخدمه Picacho فقط مع خادم Exchange الخاص بالحساب عبر HTTPS.
sync-ews-exchange-wont-hold-the-stream-open = يُنهي Exchange (أو شيء في الطريق إليه) انتظار البريد الجديد فورًا؛ لذا يُفحص الوارد كل نصف دقيقة بدلًا من ذلك.
sync-ews-exchange-answered = ردّ Exchange بالرمز { $status }: { $message }
sync-activesync-folders-changed = تغيّرت المجلدات على الخادم. حاول مرة أخرى.
sync-activesync-device-not-allowed = لم يسمح Exchange لـ Picacho بمزامنة هذا الصندوق. قد تحتاج مؤسستك إلى السماح بهذا الجهاز.
sync-activesync-wipe-requested = طلبت مؤسستك مسح هذا الجهاز. لم يفعل Picacho ذلك، وأوقف مزامنة هذا الحساب.
sync-activesync-policy-refused = تشترط مؤسستك كلمة مرور للجهاز أو تشفيرًا لا يفرضهما Picacho.
# $status: a number the server answered with
sync-activesync-answered = ردّ Exchange ActiveSync بالحالة { $status }.
sync-activesync-not-offered = لا يوفّر هذا الخادم Exchange ActiveSync.
sync-feed-isnt-a-calendar-address = { $url } ليس عنوان تقويم: عناوين التقويم تبدأ بـ webcal:// أو https:// أو http://.
sync-feed-couldnt-reach = تعذّر الوصول إلى { $host }
sync-feed-answered = ردّ { $host } بالرمز { $status }
sync-feed-is-too-large = التقويم عند { $host } أكبر من أن يُشترك فيه.
sync-feed-isnt-a-calendar = ما أرسله { $host } ليس تقويمًا.
sync-feed-proton-booking-page = تلك صفحة حجز في تقويم Proton، لحجز موعد في متصفح، وليست تقويمًا يُشترك فيه. ينتهي الرابط العام لتقويم Proton بـ calendar.ics.
sync-google-youre-not-a-guest-of-this-event = لا تُدرجك Google ضيفًا في هذا الحدث.
sync-google-photo-too-large = صورة جهة الاتصال هذه أكبر من أن تُرسل إلى Google. استخدم صورة أصغر.
sync-google-photo-unreadable = صورة جهة الاتصال هذه ليست صورة يستطيع Picacho قراءتها، لذا لا تُرسل إلى Google.
sync-proton-pim-proton-answered = ردّ Proton بالرمز { $status } (الرمز { $code }): { $message }
sync-proton-pim-this-contact-couldnt-be-read-whole = تعذّرت قراءة جزء من جهة اتصال Proton هذه أو التحقق منه هنا، لذا لا تُغيَّر هنا: فحفظها سيفقد ذلك الجزء. حرّرها في Proton Mail.
sync-proton-pim-proton-didnt-take-the-contact = لم يقبل Proton جهة الاتصال: { $message }
sync-proton-pim-proton-didnt-take-the-event = لم يقبل Proton الحدث: { $message }
sync-proton-pim-this-calendars-keys-couldnt-be = تعذّر فتح قفل مفاتيح هذا التقويم.
sync-proton-pim-this-proton-calendar-is-read-only = تقويم Proton هذا للقراءة فقط.
sync-proton-pim-proton-didnt-delete-the-contact = لم يحذف Proton جهة الاتصال.
sync-proton-calendar-not-a-proton-id = ردّ Proton بمعرّف لا يقبله Picacho.
sync-proton-calendar-name-too-long = اسم تقويم Proton { $most } حرفًا على الأكثر.
sync-proton-calendar-no-address-for-a-calendar = ليس لحساب Proton هذا عنوان يمكن أن يكون له تقويم.
sync-proton-calendar-not-an-address = لا يقبل Proton { $email } كعنوان ضيف.
sync-proton-calendar-too-many-guests = لحدث تقويم Proton { $most } ضيوف على الأكثر.
sync-proton-calendar-uid-unusable = لا يمكن الاحتفاظ بمعرّف هذا الحدث في تقويم Proton.
sync-proton-calendar-not-an-answer = يقبل تقويم Proton القبول وربما والرفض كردود.
sync-proton-calendar-not-a-guest = لا يُدرجك تقويم Proton ضيفًا في هذا الحدث.
sync-proton-aliases-this-sign-in-has-no-pass-access = لم يمنح Proton تسجيل دخول Picacho صلاحية الوصول إلى Proton Pass، حيث يحتفظ Proton بأسمائه المستعارة (المفقود: { $missing }).
sync-proton-aliases-pass-has-an-extra-password = رفض Proton استخدام Proton Pass لهذه الجلسة (الرمز 9108): يحتاج إلى كلمة المرور الإضافية لـ Pass للحساب (أدخلها مع حساب Proton في الإعدادات ← إعادة التوجيه)، أو، بدونها، تسجيل يمنح Proton Pass صلاحية الوصول إليه.
sync-proton-aliases-the-pass-extra-password-is-wrong = لم يقبل Proton كلمة المرور الإضافية لـ Proton Pass.
sync-proton-aliases-pass-is-locked = Proton Pass مقفل برقم PIN لهذه الجلسة. افتح قفله في Proton Pass، ثم حاول مرة أخرى.
sync-proton-aliases-this-registration-has-no-pass-access = لا يمنح Proton الجلسة التي يستخدمها Picacho لـ Proton Pass ({ $app }) أي صلاحية وصول إلى Pass، وليس للحساب كلمة مرور إضافية لـ Pass تمنحها. نطاقاتها: { $scopes }.
sync-proton-aliases-sign-in-to-proton-pass = سجّل الدخول إلى Proton Pass لإدارة هذه الأسماء المستعارة.
sync-proton-aliases-proton-ended-the-pass-session = أنهى Proton جلسة Proton Pass. سجّل الدخول إلى Proton Pass مرة أخرى لإدارة هذه الأسماء المستعارة.
sync-proton-aliases-addresses-dont-have-that = { $email } أحد عناوين Proton الخاصة بالحساب، وليس لها ذلك؛ أسماء Proton Pass المستعارة وحدها لها.
sync-proton-aliases-proton-doesnt-let-this-account-delete-addresses = لا يتيح Proton لهذا الحساب حذف العناوين. أوقفه بدلًا من ذلك.
sync-proton-aliases-not-a-proton-alias = { $email } ليس أحد الأسماء المستعارة لحساب Proton هذا.
sync-proton-aliases-not-a-proton-contact = تلك الجهة ليست من جهات اتصال اسم Proton مستعار.
sync-proton-aliases-not-a-proton-mailbox = ذلك ليس أحد صناديق بريد الأسماء المستعارة في Proton.
sync-proton-aliases-a-pass-key-wouldnt-open = تعذّر فتح مفتاح في Proton Pass بمفاتيح هذا الحساب.
sync-proton-aliases-proton-wont-make-more-aliases = لن ينشئ Proton مزيدًا من الأسماء المستعارة في هذه الخطة.
sync-proton-aliases-proton-no-longer-offers-that-domain = لم يعد Proton يتيح ذلك النطاق. اختر آخر.
sync-proton-aliases-proton-has-no-mailbox-to-forward = ليس لدى Proton صندوق بريد يُعاد توجيه الاسم المستعار إليه.
sync-proton-aliases-the-new-alias-was-made-but = أُنشئ الاسم المستعار الجديد، لكن تعذّرت قراءة رد Proton. حدّث لرؤيته.
sync-proton-aliases-proton-didnt-give-a-reverse-alias = لم يعطِ Proton عنوانًا للكتابة إلى { $contact }.
sync-sieve-smaller-than-kb = أصغر من (كيلوبايت)
sync-sieve-has-attachments = له مرفقات
sync-dav-the-server-didnt-add-it = لم يضفه الخادم.
sync-dav-the-server-didnt-say-where-it = لم يذكر الخادم أين وضعه.
sync-dav-that-name-cant-be-used = لا يمكن استخدام ذلك الاسم.
sync-dav-the-server-didnt-change-the-binding = لم ينقله الخادم أو يربطه.
sync-dav-that-would-put-a-collection-inside = ذلك سيضع مجموعة داخل نفسها.
sync-dav-something-already-has-that-name = شيء هناك يحمل ذلك الاسم بالفعل.
sync-dav-acl-that-conflicts-with-access-the = ذلك يتعارض مع صلاحية وصول يبقيها الخادم ثابتة.
sync-dav-acl-the-server-only-takes-simpler = لا يقبل الخادم إلا مشاركة أبسط من تلك.

sync-dav-acl-the-server-doesnt-offer-that = لا يتيح الخادم ذلك النوع من الوصول.
sync-dav-acl-the-server-doesnt-know-that = لا يعرف الخادم ذلك الشخص.
sync-dav-acl-the-server-requires-an-entry = يشترط الخادم صلاحية وصول يحتفظ بها لنفسه.
sync-dav-acl-the-server-didnt-change-who = لم يغيّر الخادم من له صلاحية الوصول.
sync-jcal-the-data-is-malformed = بيانات التقويم أو جهة الاتصال مشوّهة.
sync-tzdist-the-answer-is-too-large = رد خدمة المناطق الزمنية كبير جدًا.
sync-tzdist-the-address-isnt-valid = عنوان خدمة المناطق الزمنية غير صالح.
sync-tzdist-the-address-must-start-with-https = يجب أن يبدأ عنوان خدمة المناطق الزمنية بـ https://.
sync-tzdist-the-service-pointed-elsewhere = وجّهت خدمة المناطق الزمنية إلى موقع آخر.
sync-tzdist-couldnt-reach-the-time-zone-service = تعذّر الوصول إلى خدمة المناطق الزمنية.
sync-tzdist-the-service-doesnt-have-that-zone = ليست لدى خدمة المناطق الزمنية تلك المنطقة الزمنية.
sync-tzdist-the-service-answered = ردّت خدمة المناطق الزمنية بالرمز { $status }.
sync-tzdist-the-services-answer-couldnt-be-read = تعذّرت قراءة رد خدمة المناطق الزمنية.
sync-tzdist-the-service-doesnt-offer-time-zones = لا تتيح خدمة المناطق الزمنية مناطق زمنية.
sync-caldav-share-type-a-name-or-address = اكتب اسمًا أو عنوانًا.
sync-caldav-share-the-server-didnt-keep-your-hours = لم يحتفظ خادم التقويم بساعات عملك.
sync-ical-participants = المشاركون
sync-ical-places = الأماكن
sync-ical-resources = الموارد
sync-ical-links = الروابط
sync-ical-about = حول
sync-ical-in-the-calendar = { $calendar ->
    [hebrew] في التقويم العبري
    [chinese] في التقويم الصيني
    [dangi] في التقويم الكوري
    [ethiopic] في التقويم الإثيوبي
    [ethioaa] في التقويم الإثيوبي
    [coptic] في التقويم القبطي
    [persian] في التقويم الفارسي
    [indian] في التقويم الوطني الهندي
    [buddhist] في التقويم البوذي
    [japanese] في التقويم الياباني
    [roc] في تقويم مينغو
    [julian] في التقويم اليولياني
    [islamic] في التقويم الهجري
    [islamic-civil] في التقويم الهجري
    [islamic-tbla] في التقويم الهجري
    [islamic-rgsa] في التقويم الهجري
    [islamic-umalqura] في التقويم الهجري (أم القرى)
   *[other] في تقويم { $calendar }
}
sync-caldav-this-calendar-cant-repeat-events-in = لا يستطيع هذا التقويم تكرار الأحداث بحسب تقويم { $calendar }.
sync-webpush-the-push-message-is-malformed = رسالة إشعار فوري من الخادم مشوّهة.
sync-webpush-the-push-message-couldnt-be-decrypted = تعذّر فك تشفير رسالة إشعار فوري من الخادم.
sync-jmap-push-the-push-address-isnt-valid = عنوان الإشعارات الفورية ليس عنوان https:// صالحًا.
sync-jmap-push-the-server-refused-the-subscription = رفض خادم JMAP اشتراك الإشعارات الفورية: { $reason }
sync-imap-extra-that-filter-name-cant-be-used = لا يمكن استخدام ذلك الاسم.
sync-imap-extra-the-server-didnt-sign-out = لم يسجّل خادم IMAP الخروج.
sync-imap-extra-the-server-wont-run-scripts-for = لن يشغّل الخادم عوامل التصفية لهذا المجلد.
sync-imap-this-accounts-mail-is-on = بريد هذا الحساب على { $host }. غيّر الخادم الوارد إليه.
sync-imap-that-folder-is-kept-on-another = ذلك المجلد محفوظ على خادم آخر.
sync-smtp-thats-not-a-domain-name = ذلك ليس اسم نطاق.
sync-smtp-the-server-cant-start-delivering-queued = لا يمكن أن يُطلب من { $host } تسليم البريد المنتظر (لا يوجد ETRN).
sync-smtp-the-server-refused-to-deliver-queued = رفض الخادم تسليم البريد المنتظر: { $explained }
sync-smtp-odmr-doesnt-relay-mail-on-demand = لا يرحّل { $host } البريد عند الطلب (لا يوجد ATRN).
sync-smtp-odmr-the-relay-refused = رفض المرحِّل تسليم البريد: { $explained }
sync-smtp-odmr-the-relay-closed-the-connection = أغلق المرحِّل الاتصال.
sync-smtp-odmr-a-relayed-message-is-too-large = رسالة مرحَّلة كبيرة جدًا.
sync-smtp-odmr-the-relay-sent-too-many-messages = أرسل المرحِّل رسائل كثيرة جدًا دفعة واحدة.
sync-ical-related-to = متعلق بـ
sync-ical-related = { $kind } { $target }
sync-ical-related-with-gap = { $kind } { $target } ({ $minutes } د)
sync-ical-groups = المجموعات
sync-ical-data = البيانات
sync-smtp-mtqp-not-a-tracking-server = لم يردّ الخادم بوصفه خادم تتبع رسائل.
sync-smtp-mtqp-the-server-closed-the-connection = أغلق خادم التتبع الاتصال.
sync-smtp-mtqp-the-answer-is-too-long = رد خادم التتبع طويل جدًا.
sync-smtp-mtqp-refused = رفض { $host } تتبع البريد: { $explained }
sync-smtp-mtqp-wouldnt-say = لم يرد { $host } أن يذكر ما آلت إليه الرسالة: { $explained }
sync-smtp-mtqp-data-before-encryption = أرسل { $host } بيانات قبل بدء التشفير.
sync-smtp-mtqp-couldnt-find = تعذّر العثور على خادم التتبع { $host }.
sync-smtp-mtqp-couldnt-connect = تعذّر الاتصال بخادم التتبع { $host }: { $error }
sync-smtp-mtqp-not-tracked = لم تُرسل هذه الرسالة مع التتبع.
sync-ldap-the-directory-sent-an-answer = أرسل الدليل ردًا تعذّرت قراءته.
sync-ldap-an-answer-from-the-directory-was-too-large = رد من الدليل كان أكبر من أن يُقرأ.
sync-ldap-isnt-a-search-filter = «{ $filter }» ليس مرشّح بحث، مثل (objectClass=person).
sync-ldap-isnt-an-ldap-address = «{ $url }» ليس عنوان دليل، مثل ldaps://ldap.example.com/dc=example,dc=com.
sync-ldap-the-address-asks-for-an-extension = يشترط عنوان الدليل الامتداد { $name }، الذي لا يدعمه Picacho.
sync-ldap-the-directory-didnt-accept-the-user = لم يقبل الدليل اسم المستخدم أو كلمة المرور.
sync-ldap-the-directory-wants-a-stronger-sign = يشترط الدليل تسجيل دخول أقوى من كلمة مرور عبر هذا الاتصال.
sync-ldap-the-directory-has-no-entry = ليس في الدليل إدخال { $base }. تحقق من DN الأساسي في عنوانه.
sync-ldap-the-directory-doesnt-let-this-user = لا يتيح الدليل لهذا المستخدم قراءة الأشخاص فيه.
sync-ldap-the-directory-sent-picacho-to-another = أحال الدليل Picacho إلى خادم آخر ({ $to }). استخدم عنوان ذلك الخادم بدلًا من ذلك.
sync-ldap-the-directory-is-busy-or-unavailable = الدليل مشغول أو غير متاح: { $message }
sync-ldap-the-directory-answered = ردّ الدليل بالخطأ { $code }: { $message }
sync-ldap-the-directory-closed-the-connection = أغلق الدليل الاتصال. { $message }
sync-ldap-couldnt-connect-securely-to-the-directory = تعذّر الاتصال بالدليل بأمان: { $error }
sync-ldap-a-client-certificate-needs-tls = يتطلب تسجيل الدخول بشهادة عميل اتصالًا مشفّرًا: عنوان ldaps://، أو دليلًا يتيح StartTLS.
sync-ldap-the-directory-doesnt-offer-starttls = لا يتيح الدليل StartTLS، لذا لا يمكن تشفير اتصاله. استخدم عنوان ldaps:// إن كان له. { $message }
sync-ldap-sign-in-with-both-a-user-and = أعطِ مستخدمًا (DN، أو user@domain لـ Active Directory) وكلمة مرور معًا، أو لا شيء منهما لقراءة الدليل دون تسجيل دخول.
sync-ldap-the-directory-didnt-say-where-its = لم يذكر الدليل أين أشخاصه. أضف DN أساسيًا إلى عنوانه، مثل ldaps://ldap.example.com/dc=example,dc=com.
sync-ldap-type-part-of-a-name-or-address = اكتب جزءًا من اسم أو عنوان للبحث عنه في الدليل.
sync-ldap-no-directory-server-was-found = لم يُعثر على خادم دليل.
sync-ldap-name-the-directorys-server-or-its = سمِّ خادم الدليل (ldaps://ldap.example.com)، أو أعطِ DN أساسيًا بنطاقه (ldap:///dc=example,dc=com) أو سجّل الدخول بـ user@domain ليُعثر عليه.
sync-ldap-the-current-password-is-wrong = كلمة المرور الحالية غير صحيحة.
sync-ldap-the-directory-refused-the-new-password = { $said ->
        [nothing] رفض الدليل كلمة المرور الجديدة.
       *[why] رفض الدليل كلمة المرور الجديدة: { $message }
    }
sync-ldap-the-directory-doesnt-let-you-change = لا يتيح لك الدليل تغيير كلمة المرور هذه.
sync-ldap-changing-the-password-needs-encryption = لا يمكن تغيير كلمة المرور إلا عبر اتصال مشفّر.
sync-ldap-the-directory-doesnt-change-passwords = لا يتيح الدليل تغيير كلمات المرور.
sync-ldap-the-directory-didnt-say-whether-the-password = لم يذكر الدليل هل تغيّرت كلمة المرور. إن توقفت القديمة عن العمل، فاستخدم الجديدة.
sync-ldap-write-a-new-password = اكتب كلمة مرور جديدة.
sync-google-share-not-someone-to-share-with = ذلك ليس شخصًا يُشارَك معه: اكتب عنوانه.
sync-google-share-its-yours-already = إنه لك بالفعل؛ شاركه مع شخص آخر.
sync-google-share-anyone = أي شخص (عام)
sync-google-share-everyone-at = كل من في { $domain }
sync-google-share-contacts-arent-delegated = لا تتيح Google لهذا الحساب تفويض جهات اتصاله: يتيح Google Workspace ذلك فقط للحسابات التي يسمح بها مسؤولوه، ولا تستطيعه حسابات Google الأخرى.
sync-graph-share-exchange-doesnt-allow-that-access = لا يتيح Exchange ذلك الوصول لهم.
sync-graph-share-your-organization = مؤسستك
sync-graph-share-its-yours-already = إنه لك بالفعل؛ شاركه مع شخص آخر.
sync-graph-share-not-an-address = اكتب عنوان الشخص المراد المشاركة معه.
sync-ews-share-only-calendars-have-free-busy = التقويمات وحدها تُشارَك كمتاح/مشغول؛ شارك هذا للقراءة، أو للقراءة والكتابة.
sync-ews-share-no-such-folder = لم يجد Exchange ذلك المجلد.
sync-ews-share-this-folder-isnt-shared = التقويمات ومجلدات جهات الاتصال وحدها تُشارَك من هنا.
sync-ews-share-too-many-entries = هذا المجلد مشترك مع أكثر من { $most } شخص ومجموعة؛ غيّر مشاركته في Outlook.
sync-ews-share-an-entry-names-no-one = أدرج Exchange شخصًا يُشارَك معه هذا المجلد دون أن يذكر من هو، لذا لا تُغيَّر مشاركته هنا؛ غيّرها في Outlook.
sync-ews-share-everyone-in-your-organization = كل من في مؤسستك
sync-ews-share-people-outside-your-organization = أشخاص خارج مؤسستك
sync-ews-share-its-yours-already = إنه لك بالفعل؛ شاركه مع شخص آخر.
sync-ews-share-not-an-address = اكتب عنوان الشخص المراد المشاركة معه.
sync-oauth-dropbox-port-busy = تطبيق آخر يستخدم المنفذ { $port }، حيث يعيد Dropbox تسجيل الدخول. أغلقه وحاول مرة أخرى.
sync-oauth-dropbox-not-registered = ليس في هذا الإصدار من Picacho مفتاح تطبيق Dropbox (PICACHO_DROPBOX_APP_KEY في الإعدادات ← المطوّر ← الضبط).
sync-proton-drive-no-access = لا يمنح Proton الجلسة التي سجّل Picacho الدخول بها ({ $app }) أي صلاحية وصول إلى Proton Drive. نطاقاتها: { $scopes }.

# src/sync/fido_secret.rs: security keys' hmac-secret.

fido-secret-this-security-key-isnt-set-up = لم يُعدّ مفتاح الأمان هذا لهذا الغرض. استخدم مفتاحًا آخر، أو أعدّ هذا المفتاح في الإعدادات ← الخصوصية.

fido-secret-this-security-key-has-no-hmac-secret = لا يستطيع مفتاح الأمان هذا الاحتفاظ بسرّ لـ Picacho (ينقصه امتداد hmac-secret في FIDO2). معظم مفاتيح FIDO2 تدعمه، أما مفاتيح U2F القديمة فلا.

fido-secret-this-security-key-no-longer-verifies = أُعدّ مفتاح الأمان هذا مع رقم PIN الخاص به، لكنه بلا رقم الآن (هل أُعيد ضبطه؟). عيّن له رقم PIN من جديد، أو استخدم مفتاحًا آخر.

fido-secret-the-security-key-didnt-answer = لم يستجب مفتاح الأمان. حاول مرة أخرى.

sync-smtp-the-plus-address-tag-isnt-valid = لا يمكن أن يكون «{ $tag }» وسمًا لعنوان بعلامة +: استخدم الحروف والأرقام و«-» و«_» و«.» حتى 40، على عنوان ليس فيه «+».

sync-dav-server-collections-made-elsewhere = تُنشأ التقويمات وقوائم المهام والدفاتر ودفاتر العناوين في Picacho أو في حسابها.
sync-dav-server-collections-deleted-elsewhere = تُحذف التقويمات وقوائم المهام والدفاتر ودفاتر العناوين في Picacho أو في حسابها.
sync-dav-server-read-only = هذه المجموعة للقراءة فقط لهذا التطبيق.
sync-dav-server-utf8 = تُرسَل العناصر نصًا بترميز UTF-8.
sync-dav-server-wrong-kind = ليس هذا عنصرًا من نوع هذه المجموعة.
sync-dav-server-report-of-collection = تُطلب التقارير من تقويم أو دفتر عناوين.
sync-dav-server-report-not-offered = هذا التقرير غير متاح.
sync-dav-server-this-device-only = يمكن لتطبيقات هذا الجهاز وحدها الاتصال.
sync-dav-server-no-web-pages = لا يمكن لصفحات الويب الاتصال.
sync-dav-server-sign-in = سجّل الدخول باسم المستخدم وكلمة مرور التطبيق اللذين أعطاهما Picacho لهذا التطبيق.
sync-dav-server-too-large = هذا أكبر من أن يُقبل.
sync-dav-server-wrong-password = هذه ليست كلمة مرور تطبيق أعطاها Picacho، أو أُلغيت.
sync-dav-server-not-answered = تعذّر الرد على الطلب.

sync-tuta-tuta-ended-this-session-sign-in = أنهت Tuta هذه الجلسة. سجّل الدخول مجددًا.
sync-tuta-couldnt-reach-tuta = تعذّر الوصول إلى Tuta: { $why }
sync-tuta-tuta-doesnt-accept-this-version = لا تقبل Tuta هذا الإصدار من Picacho. حدّث Picacho.
sync-tuta-tuta-says-this-account-cant = تقول Tuta إن هذا الحساب لا يمكن استخدامه الآن.
sync-tuta-tuta-didnt-accept-that-email = لم تقبل Tuta عنوان البريد وكلمة المرور هذين.
sync-tuta-this-sign-in-has-ended = انتهى تسجيل الدخول هذا. ابدأ من جديد.
sync-tuta-enter-the-code-from-your = أدخل الرمز من تطبيق المصادقة.
sync-tuta-tuta-didnt-accept-that-code = لم تقبل Tuta هذا الرمز. أدخل الرمز الحالي.
sync-tuta-this-tuta-account-has-no = لا يحتوي حساب Tuta هذا على صندوق بريد.
sync-tuta-that-folder-no-longer-exists = لم يعد ذلك المجلد موجودًا في Tuta.
sync-tuta-that-attachment-is-no-longer = لم يعد ذلك المرفق موجودًا في Tuta.
sync-tuta-the-message-couldnt-be-read = تعذّرت قراءة الرسالة.
sync-tuta-isnt-one-of-this-tuta = { $from } ليس أحد عناوين حساب Tuta هذا.
sync-tuta-these-addresses-dont-exist = هذه العناوين غير موجودة: { $addresses }
sync-tuta-this-message-is-no-longer = لم تعد هذه الرسالة موجودة في Tuta.

sync-proton-unavailable = لا تحتوي نسخة Picacho هذه على تسجيل تطبيق Proton، لذا لا يتصل Proton Mail إلا عبر Proton Mail Bridge. يمكن إضافته في الإعدادات ← المطوّر.
sync-tuta-unavailable = لا تحتوي نسخة Picacho هذه على إصدار عميل Tuta، لذا لا يمكن إضافة Tuta Mail. يمكن تعيينه في الإعدادات ← المطوّر.

sync-tuta-the-contact-couldnt-be-read = تعذّرت قراءة جهة الاتصال.
sync-tuta-that-calendar-no-longer-exists = لم يعد ذلك التقويم موجودًا في Tuta.
sync-tuta-the-event-couldnt-be-read = تعذّرت قراءة الحدث.

sync-tuta-only-shares-with-tuta-users = { $address } ليس عنوان Tuta. تشارك Tuta التقاويم مع مستخدمي Tuta فقط.

sync-fido-use-a-security-key-here = استخدم مفتاح أمان هنا.

sync-ical-travel-time = وقت التنقل

sync-ical-travel-minutes = { $minutes } د

sync-ical-location-reminders = تذكيرات في مكان

sync-ical-on-arriving = عند الوصول إلى { $places }

sync-ical-on-leaving = عند مغادرة { $places }

sync-ical-on-connecting = عند الاتصال بالسيارة

sync-ical-on-disconnecting = عند مغادرة السيارة

sync-ical-reminder = تذكير

sync-ical-formatted-notes = ملاحظات منسّقة

sync-ical-not-a-description = هذا العنوان لا يعطي وصفًا لعرضه.

sync-imap-preauth-before-starttls = تخطّى خادم IMAP‏ STARTTLS ‏(PREAUTH)، فأغلق Picacho الاتصال غير المشفّر

sync-imap-context-no-result = لم يرسل خادم IMAP نتيجة لبحث يُبقيه محدّثًا

sync-imap-context-invalid-update = تحديث بحث IMAP غير صالح

sync-jmap-this-server-cant-sort-mail-so = لا يستطيع هذا الخادم فرز البريد بهذه الطريقة.

sync-jmap-this-folder-is-no-longer-on = لم يعد هذا المجلد على الخادم.

sync-jmap-this-jmap-server-doesnt-share-folders = لا يشارك خادم JMAP هذا المجلدات: ليس لديه دليل أشخاص.

sync-jmap-the-server-didnt-share-the-folder = لم يشارك الخادم المجلد: { $error }

sync-jmap-this-jmap-server-takes-no-uploads = لا يقبل خادم JMAP هذا الرفع.

sync-jmap-this-jmap-server-offers-no-downloads = لا يوفّر خادم JMAP هذا التنزيل.

sync-jmap-this-jmap-server-keeps-no-files = لا يحتفظ خادم JMAP هذا بالملفات.

sync-jmap-the-server-didnt-keep-the-file = لم يحتفظ الخادم بالملف: { $error }

sync-jmap-the-server-has-no-place-for-files = ليس لدى الخادم مجلد يمكن لـ Picacho وضع الملفات فيه.

sync-jmap-the-file-is-too-large-to-attach = الملف أكبر من أن يُرفق.

sync-jmap-this-jmap-server-doesnt-snooze = لا يؤجّل خادم JMAP هذا البريد بنفسه.

sync-jmap-the-server-didnt-snooze = لم يؤجّل الخادم الرسالة: { $error }

sync-jmap-it-changed-on-the-server-meanwhile = تغيّر على الخادم في هذه الأثناء. ألقِ نظرة عليه مجددًا وحاول مرة أخرى.

sync-jscal-task-lists-have-no-free-busy = تُشارك قوائم المهام للقراءة، أو للقراءة والكتابة؛ أما الفراغ/الانشغال فللتقويم.

sync-jscal-enter-an-email-address = أدخل عنوان بريد إلكتروني.

sync-jscal-the-server-didnt-add-the-invitation-address = لم يضف الخادم العنوان: { $error }

sync-jscal-the-server-didnt-change-the-invitation-address = لم يغيّر الخادم العنوان: { $error }

sync-jscal-the-server-didnt-remove-the-invitation-address = لم يزل الخادم العنوان: { $error }

sync-jscal-a-shared-calendar-cant-be-the-default = لا يمكن أن يكون التقويم المشارَك معك تقويمك الافتراضي على الخادم.

sync-jscal-the-server-didnt-keep-the-default = لم يحتفظ الخادم بالإعداد الافتراضي: { $error }

sync-oauth-dav-the-servers-sign-in-settings-must-be-https = يجب قراءة إعدادات تسجيل الدخول للخادم عبر https.

sync-oauth-dav-the-servers-sign-in-settings-are-for-another = إعدادات تسجيل الدخول للخادم تخص خادمًا آخر.

sync-oauth-dav-the-server-doesnt-take-tokens-picacho-sends = لا يقبل الخادم رموز تسجيل الدخول بالطريقة التي يرسلها بها Picacho.

sync-oauth-dav-doesnt-offer-browser-sign-in = لا يوفّر { $host } تسجيل الدخول عبر المتصفح. استخدم كلمة مرور بدلًا من ذلك.

sync-oauth-dav-doesnt-let-apps-register = لا يسمح تسجيل الدخول في الخادم بتسجيل التطبيقات. أدخل معرّف العميل الذي أعطاه مسؤوله لـ Picacho، أو استخدم كلمة مرور.

sync-oauth-dav-sign-in-to-the-server-again = انتهت صلاحية تسجيل دخولك. سجّل الدخول إلى الخادم مرة أخرى.

sync-proton-kt-data-old = بيانات Key Transparency في هذا الإصدار من { $date }، قديمة جدًا للمقارنة. حدّث Picacho.

sync-proton-kt-recipient-failed = { $count ->
    [one] لم تُرسل: تعذّر على Key Transparency التحقق من المفاتيح التي قدّمها Proton لـ { $address } ({ $why }).
   *[other] لم تُرسل: تعذّر على Key Transparency التحقق من المفاتيح التي قدّمها Proton لـ { $address } و{ $count } آخرين ({ $why }).
}

sync-proton-pin-mismatch = ردّ { $host } بشهادة ليست من Proton، فلم يتصل Picacho. قد يكون شيء على هذه الشبكة يقرأ اتصالاتك. ({ $why })

sync-sasl-no-sign-in-can-act-as = لا يوفّر { $host } طريقة تسجيل دخول تستطيع التصرف باسم { $name }.

sync-proton-calendar-not-a-repeat = لا يتكرر هذا الحدث في ذلك الوقت.

sync-proton-share-not-an-address = { $address } ليس عنوان بريد إلكتروني.

sync-proton-share-purpose-too-long = اجعل التسمية في حدود { $most } حرفًا.

sync-proton-share-only-your-own = يمكن مشاركة تقاويم Proton الخاصة بك فقط أو إنشاء روابط لها.

sync-proton-share-not-with-yourself = هذا أحد عناوينك.

sync-proton-share-too-many = يمكن مشاركة تقويم Proton مع { $most } أشخاص كحد أقصى.

sync-proton-share-not-a-proton-user = { $address } ليس مستخدم Proton. تقاويم Proton تُشارك مع مستخدمي Proton فقط.

sync-proton-share-too-many-links = يمكن أن يكون لتقويم Proton { $most } روابط كحد أقصى.

sync-proton-share-invitation-gone = لم تعد هذه الدعوة موجودة.

sync-proton-share-not-your-address = شورك هذا التقويم مع عنوان ليس لهذا الحساب.

sync-proton-share-not-verified = لا يطابق توقيع الدعوة المفتاح المثبّت لـ { $from }، لذا لم تُقبل.

sync-proton-meet-not-made = لم ينشئ Proton Meet الاجتماع.

sync-proton-busy-bad-range = الفترة المطلوبة تنتهي قبل أن تبدأ.

sync-proton-group-needs-a-name = أعطِ المجموعة اسمًا.

sync-proton-group-name-too-long = اجعل اسم المجموعة في حدود { $most } حرفًا.

sync-proton-group-not-a-contact = يحتفظ Proton بالمجموعات منفصلة عن جهات الاتصال. أنشئ جهة اتصال جديدة للمجموعة.

sync-proton-group-gone = لم تعد هذه المجموعة موجودة لدى Proton. أعد قراءة جهات اتصالك.

sync-proton-group-exists = توجد بالفعل مجموعة باسم { $name }.

sync-proton-group-only-proton-contacts = يمكن أن تضم مجموعة Proton جهات اتصال Proton الخاصة بك فقط.

sync-proton-group-not-changed = لم يغيّر Proton المجموعة: { $message }

sync-ical-numbered-month = { $leap ->
    [yes] الشهر الكبيس { $month }
   *[no] الشهر { $month }
}

sync-ical-skip = { $skip ->
    [backward] (أبكر عندما لا يوجد التاريخ)
   *[forward] (أحدث عندما لا يوجد التاريخ)
}

sync-dav-server-not-kept = لا تُحفظ الخصائص هنا.

sync-dav-server-gone = لم يعد هذا العنصر موجودًا.

sync-dav-server-not-bound = لا يمكن وضع العناصر في أكثر من مجموعة واحدة هنا.

sync-dav-server-sharing-off = لا يُسمح للتطبيقات بمشاركة المجموعات. فعّل ذلك في إعدادات Picacho.

sync-dav-server-no-free-busy = لا يُجاب هنا عن أوقات الفراغ والانشغال.

sync-dav-server-no-attachments = لا تُحفظ هنا ملفات للعناصر.

sync-dav-server-items-only = تُنسخ العناصر وتُنقل وتُربط فقط. تبقى التقاويم ودفاتر العناوين حيث هي.

sync-tuta-no-security-key-picacho-can-use = لا يمكن استخدام أي من مفاتيح الأمان لهذا الحساب هنا. وافق على تسجيل الدخول على جهاز آخر بدلًا من ذلك.

sync-tuta-tuta-didnt-accept-that-security-key = لم يقبل Tuta مفتاح الأمان هذا.

sync-tuta-not-approved-in-time = لم تتم الموافقة على تسجيل الدخول في الوقت المناسب. حاول مرة أخرى.

sync-tuta-the-sign-in-was-declined = رُفض تسجيل الدخول أو انتهى. ابدأ من جديد.

sync-tuta-shared-folder-fixed = لا يمكن إعادة تسمية مجلدات صندوق البريد المشترك نفسها أو حذفها.

sync-tuta-too-many-rules = يحتفظ Tuta بما لا يزيد على { $most } من قواعد صندوق الوارد.

sync-tuta-cant-leave-own-calendar = هذا التقويم لك. احذفه بدلًا من ذلك.

sync-tuta-list-not-an-address = { $address } ليس عنوان بريد إلكتروني.

sync-tuta-list-too-long = تضم قائمة جهات الاتصال { $most } عنوانًا كحد أقصى.

sync-tuta-list-name-it = أعطِ قائمة جهات الاتصال اسمًا.

sync-tuta-list-gone = لم تعد قائمة جهات الاتصال هذه موجودة.

sync-tuta-list-read-only = شورِكت معك قائمة جهات الاتصال هذه للقراءة فقط.

sync-tuta-template-name-it = أعطه عنوانًا.

sync-tuta-template-too-long = طويل جدًا بحيث لا يمكن حفظه لدى Tuta.

sync-tuta-template-tag = لا يمكن أن يحتوي الاختصار على مسافات، وحدّه الأقصى 64 حرفًا.

sync-tuta-template-language = استخدم رمز لغة مثل en أو de، مرة واحدة لكل منها.

sync-tuta-template-write-it = اكتب نصه أولًا.

sync-tuta-template-gone = لم يعد موجودًا لدى Tuta.

sync-tuta-template-group-gone = لم تعد مجموعة القوالب هذه موجودة.

sync-tuta-template-read-only = شورِكت معك مجموعة القوالب هذه للقراءة فقط.

sync-tuta-template-not-yours-to-share = لا يستطيع مشاركة مجموعة القوالب هذه إلا مالكها، أو من يسمح له بذلك.

sync-proton-address-invalid = هذا ليس عنوانًا صالحًا.

sync-proton-already-sent = أرسل Proton هذه الرسالة بالفعل.

sync-proton-color-invalid = اختر لونًا مثل #3366ff.

sync-proton-domain-invalid = هذا ليس اسم نطاق صالحًا.

sync-proton-eo-too-large = هذه الرسالة المحمية بكلمة مرور كبيرة جدًا بحيث لا تُفتح هنا.

sync-proton-eo-unreadable = تعذّرت قراءة هذه الرسالة المحمية بكلمة مرور.

sync-proton-expiration-too-soon = اختر انتهاء صلاحية بعد 15 دقيقة على الأقل من الآن.

sync-proton-hint-too-long = اجعل تلميح كلمة المرور أقل من { $most } حرفًا.

sync-proton-import-host-invalid = هذا ليس اسم خادم صالحًا.

sync-proton-import-refused = لم يبدأ Proton الاستيراد.

sync-proton-no-such-recipient = { $address } غير موجود.

sync-proton-password-too-short = استخدم كلمة مرور من { $least } أحرف على الأقل.

sync-proton-reply-too-long = الرد التلقائي طويل جدًا.

sync-proton-schedule-in-the-past = اختر وقتًا في المستقبل.

sync-proton-signature-too-long = التوقيع طويل جدًا.

sync-proton-undo-too-late = فات أوان التراجع: أُرسلت الرسالة.

sync-proton-wrong-password = كلمة المرور خاطئة.

sync-proton-eo-reply-empty = اكتب ردًا أولًا.

sync-proton-eo-reply-too-long = هذا الرد طويل جدًا.

sync-proton-eo-too-many-replies = لم يعد Proton يقبل ردودًا أخرى على هذه الرسالة.

sync-proton-sieve-problem = السطر { $line }، العمود { $column }: { $message }

sync-proton-security-needs-password = يطلب Proton كلمة مرورك لهذا. اكتبها في حقل كلمة المرور وحاول مرة أخرى.

sync-proton-security-wrong-password = لم يقبل Proton كلمة المرور هذه.

sync-proton-security-needs-code = يطلب Proton الرمز من تطبيق المصادقة لهذا. اكتبه بجانب كلمة المرور وحاول مرة أخرى.

sync-proton-security-no-such-level = هذا ليس إعدادًا لسجل تسجيل الدخول.

sync-proton-security-not-this-session = هذه جلسة Picacho نفسه. أزل الحساب لإنهائها.

sync-proton-security-no-such-session = لم تعد تلك الجلسة موجودة.

sync-proton-security-no-such-address = لم يعد هذا العنوان تابعًا لهذا الحساب.

sync-proton-security-key-not-usable = لا يستطيع Picacho استخدام ذلك المفتاح. افتح قفله أولًا في إعدادات Proton.

sync-proton-security-compromised-not-primary = لا يمكن أن يكون المفتاح الموسوم كمخترق هو المفتاح الأساسي.

sync-proton-security-primary-stays = لا يمكن وسم المفتاح الأساسي أو حذفه. اجعل مفتاحًا آخر أساسيًا أولًا.

sync-proton-security-not-a-private-key = الصق مفتاح OpenPGP خاصًا بصيغة armored.

sync-proton-security-key-passphrase-wrong = عبارة المرور هذه لا تفتح قفل المفتاح.

sync-proton-security-key-unreadable = تعذّرت قراءة المفتاح: { $why }

sync-proton-security-encryption-fixed = لا يسمح Proton بتغيير تشفير هذا العنوان.

sync-proton-aliases-pass-has-no-pgp = ليس لأسماء Proton Pass المستعارة إعداد PGP: يُحفظ بريدها مشفّرًا في صندوق بريد Proton الخاص بك.

sync-proton-drive-no-such-item = لم يعد هذا العنصر في Proton Drive.

sync-proton-drive-bad-name = لا يمكن استخدام هذا الاسم في Proton Drive.

sync-proton-drive-not-a-file = يمكن رفع الملفات فقط.

sync-proton-drive-download-failed = فشل التنزيل.

sync-proton-drive-damaged = وصل الملف تالفًا، لذا لم يُحفظ.

sync-proton-pass-vault = الخزنة

sync-proton-pass-username = اسم المستخدم

sync-proton-pass-email = البريد الإلكتروني

sync-proton-pass-password = كلمة المرور

sync-proton-pass-passkeys = مفاتيح المرور

sync-proton-pass-cardholder = حامل البطاقة

sync-proton-pass-card-number = رقم البطاقة

sync-proton-pass-expires = تاريخ الانتهاء

sync-proton-pass-security-code = رمز الأمان

sync-proton-pass-pin = PIN

sync-proton-pass-full-name = الاسم الكامل

sync-proton-pass-phone = الهاتف

sync-proton-pass-birthdate = تاريخ الميلاد

sync-proton-pass-organization = المؤسسة

sync-proton-pass-address = العنوان

sync-proton-pass-postal-code = الرمز البريدي

sync-proton-pass-city = المدينة

sync-proton-pass-region = الولاية أو المنطقة

sync-proton-pass-country = البلد

sync-proton-pass-company = الشركة

sync-proton-pass-job-title = المسمى الوظيفي

sync-proton-pass-website = الموقع

sync-proton-pass-social-security = رقم الضمان الاجتماعي

sync-proton-pass-passport = رقم جواز السفر

sync-proton-pass-license = رقم الرخصة

sync-proton-pass-public-key = المفتاح العام

sync-proton-pass-private-key = المفتاح الخاص

sync-proton-pass-network = الشبكة

sync-proton-pass-alias = اسم مستعار

sync-proton-pass-too-long = طويل جدًا بحيث لا يمكن حفظه.

sync-proton-pass-needs-title = أعطه عنوانًا.

sync-proton-pass-no-such-item = لم يعد هذا العنصر في Proton Pass.

sync-proton-pass-change-in-pass = غيّر هذا النوع من العناصر في Proton Pass.

sync-tuta-bad-calendar-address = هذا ليس عنوان تقويم يستطيع Picacho قراءته.

sync-tuta-calendar-name-too-long = أعطِ التقويم اسمًا أقصر.

sync-tuta-too-many-reminders = يحتفظ التقويم بـ 10 تذكيرات افتراضية كحد أقصى.

sync-tuta-not-a-domain = { $domain } ليس اسم نطاق.

sync-tuta-not-an-alias = لا يمكن أن يبدأ عنوان بـ { $local }. استخدم الحروف والأرقام والنقاط والواصلات والشرطات السفلية.

sync-tuta-alias-not-available = { $address } غير متاح.

sync-tuta-no-more-aliases = ليس في باقة Tuta الخاصة بك المزيد من الأسماء المستعارة.

sync-tuta-primary-stays = لا يمكن إيقاف العنوان الأساسي.

sync-tuta-name-too-long = استخدم اسمًا أقصر.

sync-tuta-name-the-signature = أعطِ التوقيع اسمًا.

sync-tuta-signature-too-long = هذا التوقيع طويل جدًا.

sync-tuta-choose-a-signature = اختر توقيعًا للبريد الجديد.

sync-tuta-bad-reminder = يحتفظ Tuta بالتذكيرات بعدد صحيح من الدقائق قبل البدء.

sync-tuta-password-too-short = استخدم كلمة مرور من { $least } أحرف على الأقل.

sync-tuta-password-too-long = كلمة المرور هذه طويلة جدًا.

sync-tuta-recipient-keys-changed = لم يُرسل شيء. تغيّرت مفاتيح هؤلاء المستلمين منذ أن فحصتها: { $addresses }

sync-tuta-message-too-large = هذه الرسالة كبيرة جدًا بالنسبة إلى Tuta.

sync-tuta-too-many-failed-sends = فشلت عمليات إرسال كثيرة جدًا. حاول لاحقًا.

sync-tuta-no-passwords-from-shared = لا يمكن لصندوق بريد مشترك إرسال بريد محمي بكلمة مرور. أزل كلمة المرور، أو أرسل من عنوانك الخاص.

sync-tuta-too-late-to-take-back = فات الأوان: أرسله Tuta بالفعل.

sync-tuta-wrong-external-password = لم يقبل Tuta كلمة المرور هذه.

sync-tuta-link-outdated = هذا الرابط قديم. افتح أحدث رابط وصلك.

sync-tuta-not-a-protected-link = هذا ليس رابطًا إلى رسالة Tuta محمية بكلمة مرور.

sync-tuta-reply-empty = اكتب ردًا أولًا.

sync-tuta-reply-too-long = هذا الرد طويل جدًا.

sync-reply-too-many-files = يحمل الرد { $most } ملفات على الأكثر.

sync-reply-files-too-large = مجموع ملفات الرد { $most } ميغابايت على الأكثر.

sync-tuta-cant-reply-from-here = لا يمكن الرد على هذه الرسالة من صندوق بريد Tuta الخاص بها.

sync-tuta-drive-none = ليس لحساب Tuta هذا Tuta Drive.

sync-tuta-drive-unreadable = تعذّر فك تشفير مجلدات Tuta Drive.

sync-tuta-drive-link-gone = لم يعد ذلك الملف مشارَكًا من Tuta Drive.

sync-tuta-drive-link-password-empty = اكتب كلمة مرور للروابط.

sync-tuta-drive-link-password-invalid = استخدم كلمة مرور رابط أقصر، دون علامات جدولة أو فواصل أسطر.

sync-proton-kt-key-failed = تعذّر على Key Transparency التحقق من المفاتيح التي قدّمها Proton لـ { $address } ({ $why }).

sync-proton-drive-cant-move-there = يمكن نقل العناصر إلى مجلد آخر في القرص نفسه فقط.

sync-proton-pass-totp = سرّ رمز الاستخدام الواحد

sync-proton-pass-bad-date = اكتب التاريخ بصيغة YYYY-MM-DD.

sync-proton-pass-bad-totp = هذا ليس سرّ رمز استخدام واحد ولا عنوان otpauth://.

sync-proton-pass-file-too-large = هذا الملف كبير جدًا بحيث لا يمكن تنزيله هنا.

sync-tuta-label-name = اكتب اسم وسم بدون «/».

sync-tuta-not-a-label = هذا مجلد وليس وسمًا.

sync-tuta-label-exists = يوجد بالفعل وسم باسم { $name }.

sync-tuta-other-mailbox = يمكن نقل المجلد داخل صندوق بريده فقط.

sync-tuta-folder-holds-no-folders = لا يمكن لذلك المجلد أن يضم مجلدات أخرى.

sync-tuta-unsubscribe-link = رابط إلغاء الاشتراك هذا ليس رابط ويب آمنًا.

sync-tuta-too-many-reported = أبلغ عن رسائل أقل في المرة الواحدة.

sync-tuta-this-session = تلك جلسة Picacho نفسه. أزل الحساب لإنهائها.

sync-tuta-wrong-password = كلمة المرور خاطئة.

sync-tuta-code-doesnt-match = الرمز غير مطابق. تحقق من المفتاح في تطبيقك وحاول مرة أخرى.

sync-tuta-identity-key-not-made = لم يحتفظ Tuta بمفتاح الهوية الجديد. حاول مرة أخرى.

sync-tuta-not-an-address = أدخل عنوان بريد إلكتروني واحدًا.

sync-tuta-fingerprint-changed = تغيّر المفتاح أثناء مقارنتك له. ابحث عنه مرة أخرى.

sync-tuta-no-identity-key = ليس لدى Tuta مفتاح هوية لـ { $address }.

sync-caldav-journal-not-repeating = هذه الملاحظة لا تتكرر.

sync-dav-sharing-the-server-didnt-share-it = لم يغيّر الخادم من تُشارَك معه.

sync-dav-sharing-invitation-gone = لم تعد تلك الدعوة على الخادم.

sync-dav-sharing-the-server-didnt-take-the-answer = لم يقبل الخادم ردك.

sync-dav-sharing-invited = { $name } (مدعو)

sync-dav-sharing-declined = { $name } (رفض)

sync-dav-sharing-unknown = { $name } (غير معروف للخادم)

sync-dav-sharing-free-busy-isnt-shared-here = يشارك هذا الخادم التقاويم للقراءة أو التغيير، وليس للفراغ/الانشغال فقط.

sync-dav-push-the-push-couldnt-be-read = تعذّرت قراءة إشعار الدفع من خادم التقويم.

sync-dav-push-the-server-didnt-subscribe = لم يشترك الخادم في إشعارات الدفع.

sync-caldav-proxy-the-server-has-no-delegates = ليس لدى خادم التقويم هذا مفوَّضون.

sync-caldav-proxy-not-your-own-delegate = لا يمكنك أن تكون مفوَّضًا عن نفسك.

sync-caldav-proxy-the-server-didnt-change-it = لم يغيّر الخادم مفوَّضيك.

sync-dav-edit-that-collection-has-it-already = موجود فيها بالفعل.

sync-fido-the-key-made-an-odd-credential = تعذّرت قراءة رد المفتاح. جرّب مفتاحًا آخر.

sync-fido-the-key-made-a-credential-for-another-site = ردّ المفتاح لموقع آخر.

sync-fido-the-key-cant-make-the-kind-of = يحتاج Tuta إلى مفتاح P-256، وهذا المفتاح أنشأ نوعًا آخر.

sync-tuta-new-key-not-asked-for = لم يطلب Tuta المفتاح الجديد.

sync-tuta-new-key-removed = لم يُحتفظ بالمفتاح لأنه تعذّر عليه تسجيل الدخول: { $why }

sync-tuta-new-key-not-removed = تعذّر على المفتاح تسجيل الدخول، وتعذّرت إزالته مجددًا. أزله من تسجيل الدخول بخطوتين. { $why }

sync-dav-out-of-time = لم يكفِ الوقت لإنهاء قراءة الخادم.

sync-dns-address-invalid = هذا ليس عنوان DNS عبر HTTPS.

sync-dns-address-not-https = يجب أن يبدأ العنوان بـ https://.

sync-dns-not-found = لم يُعثر على الاسم.

sync-dns-address-not-tls = أدخل اسم الخدمة، مثل dns.example، أو عنوان tls://.

sync-dns-tls-address-invalid = هذا ليس عنوان DNS عبر TLS.

sync-dns-address-not-quic = أدخل اسم الخدمة، مثل dns.example، أو عنوان quic://.

sync-dns-quic-address-invalid = هذا ليس عنوان DNS عبر QUIC.

sync-dns-quic-port-refused = لا يمكن لـ DNS عبر QUIC استخدام المنفذ 53.

sync-dns-service-without-quic = لا تتيح هذه الخدمة DNS عبر QUIC.

sync-dns-encrypted-unavailable = لا يمكن استخدام خدمة DNS المشفّر.

sync-dns-encrypted-timed-out = لم تستجب خدمة DNS المشفّر في الوقت المحدد.
sync-dns-service-records-unavailable = تعذّر على خدمة DNS المشفّر معرفة كيفية الوصول إلى { $host }.

sync-oauth-signed-request-needs-key = تسجيل الدخول هذا يقبل الطلبات الموقّعة فقط. أدخل المفتاح الخاص للتطبيق بدل سرّ العميل.

sync-oauth-exchange-not-an-access-token = لم يمنح خادم تسجيل الدخول رمز وصول لهذا الخادم.

sync-oauth-key-kind-unsupported = يقبل Picacho مفاتيح RSA بطول 2048 بت أو أكثر، ومفاتيح P-256 وEd25519 وEd448.

sync-oauth-key-alg-not-taken = خدمة تسجيل الدخول لا تقبل مفاتيح { $alg }. اطلب من المسؤول مفتاح RSA أو P-256.

sync-oauth-token-bound-to-another-certificate = ربطت خدمة تسجيل الدخول رمزها بشهادة أخرى.

sync-oauth-key-unreadable = لا يحتوي الملف على مفتاح خاص يستطيع Picacho قراءته. المفاتيح المحمية بعبارة مرور غير مدعومة.

sync-oauth-pushed-request-refused = لم تقبل خدمة تسجيل الدخول الطلب.

sync-oauth-service-account-unreadable = هذا ليس ملف مفتاح حساب خدمة.

sync-oauth-service-account-google-only = تعمل مفاتيح حسابات الخدمة مع حسابات Google فقط.

sync-oauth-service-account-needs-address = أدخل العنوان الذي يعمل حساب الخدمة نيابةً عنه.

sync-oauth-device-unreadable = أرسلت خدمة تسجيل الدخول رمزًا لا يستطيع Picacho استخدامه.

sync-oauth-device-expired = انتهت صلاحية الرمز. حاول مرة أخرى.

sync-oauth-device-not-offered = لا يمكن لهذا الحساب تسجيل الدخول على جهاز آخر.

sync-oauth-step-up-sign-in-again = يطلب الخادم تسجيل دخول أحدث أو أقوى. سجّل الدخول مرة أخرى.

sync-oauth-step-up-still-refused = ما زال الخادم لا يقبل تسجيل الدخول هذا. اسأل مسؤوله عمّا يتطلبه.

sync-oauth-step-up-unmet = لا تستطيع خدمة تسجيل الدخول تلبية ما يطلبه الخادم. اسأل المسؤول لديك.

sync-sieve-this-server-cant-add-invitations = لا يستطيع هذا الخادم إضافة الدعوات إلى التقويم من عامل تصفية.

sync-sieve-only-one-filter-can-add = يمكن لعامل تصفية واحد فقط إضافة الدعوات إلى التقويم.

sync-sieve-a-filter-that-refuses-mail = لا يمكن لعوامل التصفية رفض البريد وإضافة الدعوات إلى التقويم معًا.

sync-sieve-enter-the-time-mail-comes-back = أدخل وقت عودة البريد، مثل 08:00.

sync-sieve-this-server-cant-snooze = لا يستطيع هذا الخادم جعل البريد يغفو من عامل تصفية.

sync-sieve-a-filter-cant-refuse-and-snooze = لا يمكن لعامل تصفية أن يرفض البريد ويجعله يغفو معًا.

sync-sieve-parse-snooze-takes-times = يأخذ «snooze» قائمة أوقات واحدة.
