# Picacho in Arabic: a community translation of locales/en/manage.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

manage-applock-a-passcode-needs-at-least-characters = يحتاج رمز المرور إلى { $min_passcode } أحرف على الأقل.
manage-applock-a-passcode-cant-begin-or-end = لا يمكن أن يبدأ رمز المرور بمسافة أو ينتهي بها.
manage-archive-the-export-was-stopped = أُوقف التصدير.
manage-archive-mail-cant-be-imported-into-this = لا يمكن استيراد البريد إلى صندوق البريد هذا. اختر الوارد أو الأرشيف أو أحد مجلداتك.
manage-archive-the-import-was-stopped = أُوقف الاستيراد.
manage-archive-these-messages-are-already-in-this = هذه الرسائل موجودة بالفعل في هذا الحساب.
manage-archive-message-belongs-to-another-account = الرسالة تخص حسابًا آخر
manage-archive-mail-cant-be-moved-into-this = لا يمكن نقل البريد إلى صندوق البريد هذا.
manage-archive-exported = صُدّرت { $count ->
        [one] رسالة واحدة
        [two] رسالتان
        [few] { $count } رسائل
        [many] { $count } رسالة
       *[other] { $count } رسالة
    }
manage-archive-imported = استُوردت { $count ->
        [one] رسالة واحدة
        [two] رسالتان
        [few] { $count } رسائل
        [many] { $count } رسالة
       *[other] { $count } رسالة
    }
manage-archive-moved-to = نُقلت { $count ->
        [one] رسالة واحدة
        [two] رسالتان
        [few] { $count } رسائل
        [many] { $count } رسالة
       *[other] { $count } رسالة
    } إلى { $name }
manage-archive-and = { $notice }؛ { $more }
manage-archive-skipped = { $count ->
        [one] تعذّر التعامل مع رسالة واحدة
        [two] تعذّر التعامل مع رسالتين
        [few] تعذّر التعامل مع { $count } رسائل
        [many] تعذّر التعامل مع { $count } رسالة
       *[other] تعذّر التعامل مع { $count } رسالة
    }
manage-archive-marked-deleted = { $count ->
        [one] أُبقيت رسالة واحدة معلَّمة كمحذوفة في الملف
        [two] أُبقيت رسالتان معلَّمتان كمحذوفتين في الملف
        [few] أُبقيت { $count } رسائل معلَّمة كمحذوفة في الملف
        [many] أُبقيت { $count } رسالة معلَّمة كمحذوفة في الملف
       *[other] أُبقيت { $count } رسالة معلَّمة كمحذوفة في الملف
    }
manage-avatar-this-image-could-not-be-read = تعذّرت قراءة هذه الصورة.
manage-backend-the-server-didnt-allow-this-account = لم يسمح الخادم لهذا الحساب بـ { $what }: { $why }
manage-backend-couldnt = تعذّر { $what }
manage-backend-sign-in-to-proton-with-its = سجّل الدخول إلى Proton بخطواته الخاصة.
manage-backend-choose-the-same-email-address-to = اختر عنوان البريد الإلكتروني نفسه لإعادة ربط صندوق البريد هذا.
manage-backend-enter-your-password-or-app-password = أدخل كلمة مرورك أو كلمة مرور التطبيق.
manage-backend-this-sign-in-can-no-longer = لم تعد إعادة محاولة تسجيل الدخول هذا ممكنة. سجّل الدخول مرة أخرى.
manage-backend-the-server-didnt-say-which-address = لم يذكر الخادم أي عنوان سجّل الدخول. أدخل عنوان بريدك الإلكتروني وحاول مرة أخرى.
manage-backend-is-already-added = { $email } مضاف بالفعل.
manage-backend-sign-in-cancelled = أُلغي تسجيل الدخول.
manage-backend-microsoft-signed-you-in-but-outlooks = سجّلت Microsoft دخولك، لكن خادم بريد Outlook رفض { $email }. يوقف Outlook.com بروتوكول IMAP للحسابات الجديدة: في outlook.live.com، افتح الإعدادات ← البريد ← إعادة التوجيه وIMAP، وفعّل IMAP، واحفظ، ثم اختر «إعادة المحاولة». وإذا كنت تسجّل الدخول إلى Microsoft بعنوان غير عنوان Outlook، فاجعل عنوان Outlook اسمك المستعار الأساسي. ويمكن إضافة حسابات العمل والمدرسة التي أُوقف IMAP فيها عبر «استخدام Microsoft Graph» بدلًا من ذلك.
manage-backend-the-account-this-one-was-shared = الحساب الذي شُورك معه هذا الحساب لم يعد موجودًا. أزل هذا الحساب.
manage-backend-the-account-was-removed = أُزيل الحساب.
manage-backend-already-sends-as = { $email } يرسل بالفعل باسم { $address }.
manage-backend-enter-the-password-for-its-outgoing = أدخل كلمة مرور خادمه الصادر.
manage-backend-couldnt-sign-in-to = تعذّر تسجيل الدخول إلى { $host }
manage-backend-remove-first-with-this-accounts-sign = أزل { $accounts } أولًا: { $count ->
        [one] فقد شُورك
        [two] فقد شُورَكا
       *[other] فقد شُورِكت
    } مع تسجيل دخول هذا الحساب.
manage-backend-this-account-has-no-saved-password = ليس لهذا الحساب كلمة مرور محفوظة. سجّل الدخول مرة أخرى بكلمة المرور للتوقف عن استخدام Kerberos.
manage-backend-client-certificates-are-for-imap-pop3 = شهادات العميل لحسابات IMAP وPOP3 وJMAP وExchange.
manage-backend-this-account-signs-in-as-sign = يسجّل هذا الحساب الدخول بوصفه { $owner }: سجّل الدخول مرة أخرى هناك.
manage-backend-this-accounts-mail-is-not-encrypted = بريد هذا الحساب غير مشفّر.
manage-backend-this-message-is-encrypted-remove-this = هذه الرسالة مشفّرة. أزل حساب Pinal هذا وأضفه مرة أخرى ليتلقى Picacho مفاتيح تشفيرك.
manage-backend-the-server-omitted-requested-headers-cached = أغفل الخادم بعض الترويسات؛ والبريد هنا محفوظ. حدّث لإعادة المحاولة.
manage-backend-the-server-reset-this-mailboxs-message = أعاد الخادم ضبط هويات رسائل صندوق البريد هذا. حدّث صندوق البريد هذا.
manage-backend-duplicate-imap-header-response = رد مكرر لترويسة IMAP
manage-backend-this-message-isnt-from-this-pop3 = هذه الرسالة ليست من حساب POP3 هذا.
manage-backend-this-message-is-no-longer-on = لم تعد هذه الرسالة على خادم POP3.
manage-backend-a-download-failed = فشل تنزيل.
manage-backend-the-original-message-is-not-available = الرسالة الأصلية غير متاحة دون اتصال.
manage-backend-message-no-longer-exists-on-the = لم تعد الرسالة موجودة على الخادم
manage-backend-message-exceeds-the-download-limit = الرسالة تتجاوز حد التنزيل.
manage-backend-this-accounts-folders-arent-kept-on = مجلدات هذا الحساب غير محفوظة على الخادم.
manage-backend-message-belongs-to-another-account = الرسالة تخص حسابًا آخر
manage-backend-gmail-deletes-mail-for-good-only = لا يحذف Gmail البريد نهائيًا إلا من المهملات والبريد العشوائي. انقله إلى المهملات أولًا.
manage-backend-only-trash-and-spam-can-be = لا يمكن إفراغ سوى المهملات والبريد العشوائي.
manage-backend-the-pop3-server-didnt-confirm-deleting = لم يؤكد خادم POP3 حذف البريد المنزَّل؛ وسيُتحقق منه مرة أخرى في المرة القادمة.
manage-backend-the-folder-is-no-longer-on = المجلد «{ $folder }» لم يعد على الخادم.
manage-backend-this-server-doesnt-allow-new-labels = لا يسمح هذا الخادم بتصنيفات جديدة في «{ $folder }».
manage-backend-could-not-download-messages-from-their = تعذّر تنزيل الرسائل من صندوق بريدها. حدّث صندوق البريد ذاك أولًا.
manage-backend-this-sender-offers-no-way-to = لا يتيح هذا المرسل أي طريقة لإلغاء الاشتراك.
manage-backend-sends-only-as-its-aliases-settings = لا يرسل { $email } إلا بأسمائه المستعارة (الإعدادات ← إعادة التوجيه). اختر اسمًا مستعارًا في «من».
manage-backend-autocrypt-reset-not-an-address = «{ $email }» ليس عنوان بريد إلكتروني.
manage-backend-the-message-has-no-sender = ليس للرسالة مرسل.
manage-backend-the-server-didnt-say-where-it = لم يذكر الخادم أين صنّف الرسالة.
manage-backend-the-server-didnt-keep-the-uploaded = لم يحتفظ الخادم بالمسودة المرفوعة.
manage-backend-a-draft-on-the-server-is = مسودة على الخادم مشفّرة بشهادة ليست لدى هذا الجهاز.
manage-backend-a-draft-on-the-server-couldnt = تعذّر فك تشفير مسودة على الخادم.
manage-backend-a-draft-on-the-server-is-2 = مسودة على الخادم مشفّرة بمفتاح ليس لدى هذا الجهاز.
manage-backend-open-this-message-first = افتح هذه الرسالة أولًا
manage-backend-attachment-not-found = المرفق غير موجود
manage-attachments-couldnt-read = تعذّرت قراءة نص هذا المرفق
manage-backend-the-folder-no-longer-exists-on = المجلد «{ $name }» لم يعد موجودًا على الخادم.
manage-backend-the-account-it-was-shared-with = الحساب الذي شُورك معه
manage-backend-make-folders = إنشاء المجلدات
manage-backend-create = إنشاء «{ $label }»
manage-backend-rename-the-folder = إعادة تسمية المجلد
manage-backend-rename = إعادة تسمية «{ $label }»
manage-backend-delete-the-folder = حذف المجلد
manage-backend-delete = حذف «{ $label }»
manage-backend-delete-messages = حذف الرسائل
manage-backend-put-messages = وضع الرسائل
manage-backend-move-messages-out = نقل الرسائل خارجه
manage-backend-change-labels = تغيير التصنيفات
manage-backend-change-messages = تغيير الرسائل
manage-backend-remove-messages = إزالة الرسائل
manage-backend-mark-messages-read = تعليم الرسائل كمقروءة
manage-backend-star-messages = وضع نجمة على الرسائل
manage-backend-a-copy-wasnt-saved-in-sent = لم تُحفظ نسخة في المرسلة: { $error }
manage-backend-a-copy-couldnt-be-saved-in = تعذّر حفظ نسخة في المرسلة بعد ({ $error })؛ وسيحاول Picacho مرة أخرى عند التحقق التالي من البريد.
manage-backend-its-larger-than-the-server-keeps = إنها أكبر مما يحتفظ به الخادم ({ $kb } كيلوبايت)
manage-backend-it-was-encrypted-to-keys-found = { $count ->
        [one] شُفّرت بمفتاح عُثر عليه تلقائيًا لـ { $addresses }. قارن بصمته مع صاحبه في الإعدادات ← التشفير.
        [two] شُفّرت بمفتاحين عُثر عليهما تلقائيًا لـ { $addresses }. قارن بصمة كل منهما مع صاحبه في الإعدادات ← التشفير.
       *[other] شُفّرت بمفاتيح عُثر عليها تلقائيًا لـ { $addresses }. قارن كل بصمة مع صاحبها في الإعدادات ← التشفير.
    }
manage-backend-it-may-bounce-at = { $count ->
        [one] قد تُرتَد عند { $domains }: طُلب التشفير طوال المسار، ولا ينشر ذلك النطاق سياسة MTA-STS أو سجلات DANE تُلزم الخوادم به.
        [two] قد تُرتَد عند { $domains }: طُلب التشفير طوال المسار، ولا ينشر هذان النطاقان سياسة MTA-STS أو سجلات DANE تُلزم الخوادم به.
       *[other] قد تُرتَد عند { $domains }: طُلب التشفير طوال المسار، ولا تنشر تلك النطاقات سياسة MTA-STS أو سجلات DANE تُلزم الخوادم به.
    }
manage-backend-cant-request-delivery-receipts = لا يستطيع { $host } طلب إيصالات التسليم، لذا لم يُطلب أي منها.
manage-background-its-account-was-removed = أُزيل حسابها.
manage-calendar-files-is-read-only = { $name } للقراءة فقط.
manage-calendar-files-too-large = { $path } أكبر من أن يكون تقويمًا.
manage-calendar-files-no-events = لم يُعثر على أحداث في ذلك الملف.
manage-calendar-the-calendar-servers-password-is-missing = كلمة مرور خادم التقويم مفقودة. أعدّه مرة أخرى.
manage-calendar-no-calendar-server-is-set-up = لم يُعدّ أي خادم تقويم.
manage-calendar-this-jmap-server-doesnt-say-which = لا يذكر خادم JMAP هذا أي عناوينك يرسل الدعوات بها، لذا يواصل Picacho إرسالها بالبريد.
manage-calendar-this-calendar-server-doesnt-send-invitations = لا يرسل خادم التقويم هذا الدعوات بنفسه (فهو لا يتيح calendar-auto-schedule)، لذا يواصل Picacho إرسالها بالبريد.
manage-calendar-only-jmap-accounts-keep-calendars-this = حسابات JMAP وحدها تحتفظ بالتقويمات بهذه الطريقة.
manage-calendar-the-account-your-calendars-come-from = أُزيل الحساب الذي تأتي منه تقويماتك. أعدّ تقويمًا مرة أخرى.
manage-calendar-not-a-jmap-calendar = ليس تقويم JMAP.
manage-calendar-give-the-calendar-a-name = أعطِ التقويم اسمًا.
manage-calendar-set-up-a-calendar-server-in = أعدّ خادم تقويم في الإعدادات ← التقويم أولًا.
manage-calendar-this-task-is-no-longer-on = لم تعد هذه المهمة في قائمتك. اقرأها مرة أخرى.
manage-calendar-give-the-task-a-name = أعطِ المهمة اسمًا.
manage-calendar-none-of-your-calendars-can-take = لا يستطيع أي من تقويماتك قبول مهام جديدة.
manage-calendar-this-jmap-server-doesnt-keep-tasks = لا يحتفظ خادم JMAP هذا بالمهام.
manage-calendar-tasks = المهام
manage-calendar-add-someone-to-see-when-theyre = أضف شخصًا لترى متى يكون متاحًا.
manage-calendar-attach-files-to-events-on-a = أرفق ملفات بالأحداث في تقويم CalDAV.
manage-calendar-this-event-is-no-longer-in = لم يعد هذا الحدث في تقويمك. اقرأه مرة أخرى.

manage-calendar-reminders-unreadable = تعذّرت قراءة التذكيرات التي شاركتها أجهزتك الأخرى.
manage-calendar-attachments-are-kept-on-caldav-calendars = تُحفظ المرفقات في تقويمات CalDAV.
manage-calendar-give-the-event-a-title = أعطِ الحدث عنوانًا.
manage-calendar-the-event-ends-before-it-starts = ينتهي الحدث قبل أن يبدأ.
manage-calendar-none-of-your-calendars-can-take-2 = لا يستطيع أي من تقويماتك قبول أحداث جديدة.
manage-calendar-this-message-has-no-invitation = ليس في هذه الرسالة دعوة.
manage-calendar-this-event-was-cancelled = أُلغي هذا الحدث.
manage-calendar-this-invitation-doesnt-say-who-to = لا تذكر هذه الدعوة من يُرد عليه.
manage-calendar-this-message-has-no-answer-to = ليس في هذه الرسالة رد على دعوة.
manage-calendar-this-message-isnt-an-answer-to = هذه الرسالة ليست ردًا على دعوة.
manage-calendar-the-answer-doesnt-say-who-its = لا يذكر الرد ممن هو.
manage-calendar-this-answer-is-for-but-came = هذا الرد لـ { $email }، لكنه جاء من { $from }؛ ولم يُطبَّق.
manage-calendar-the-event-this-answers-isnt-in = الحدث الذي يرد عليه هذا ليس في تقويمك.
manage-calendar-isnt-a-guest-of-this-event = { $email } ليس ضيفًا في هذا الحدث.
manage-calendar-this-message-proposes-no-time = لا تقترح هذه الرسالة وقتًا.
manage-calendar-this-proposal-is-for-but-came = هذا الاقتراح لـ { $guest }، لكنه جاء من { $from }.
manage-calendar-this-proposal-isnt-from-a-guest = هذا الاقتراح، من { $from }، ليس من ضيف في الحدث؛ ولم يُطبَّق.
manage-calendar-the-event-this-proposal-is-for = الحدث الذي يخصه هذا الاقتراح ليس في تقويمك.
manage-calendar-the-proposal-doesnt-say-who-its = لا يذكر الاقتراح ممن هو.
manage-calendar-this-update-is-from-not-the = هذا التحديث من { $from }، وليس من منظِّم الحدث { $email }؛ ولم يُطبَّق.
manage-calendar-sender-isnt-vouched-for = لا يزكّي نطاق { $from } هذه الرسالة (DMARC: { $result })، لذا قد تكون من أي شخص. لم يتغيّر تقويمك.
manage-calendar-this-event-is-already-in-your-calendar = هذا الحدث موجود بالفعل في تقويمك.
manage-calendar-this-update-would-replace-your-own = هذا التحديث لحدث خاص بك، وليس لحدث دُعيت إليه؛ ولم يُطبَّق.
manage-calendar-this-update-is-older-than-the = هذا التحديث أقدم من الحدث في تقويمك؛ ولم يُطبَّق.
manage-calendar-this-message-asks-for-no-event = لا تطلب هذه الرسالة أي حدث.
manage-calendar-the-event-they-ask-about-isnt = الحدث الذي يسألون عنه ليس في تقويمك.
manage-calendar-isnt-a-guest-of-this-event-2 = { $from } ليس ضيفًا في هذا الحدث.
manage-calendar-this-message-adds-nothing = لا تضيف هذه الرسالة شيئًا.
manage-calendar-the-event-this-adds-to-isnt = الحدث الذي تضيف إليه هذه الرسالة ليس في تقويمك؛ اطلبه من المنظِّم.
manage-calendar-this-addition-isnt-from-the-events = هذه الإضافة ليست من منظِّم الحدث؛ ولم تُطبَّق.
manage-calendar-this-cancellation-isnt-from-the-events = هذا الإلغاء ليس من منظِّم الحدث؛ ولم يُطبَّق.
manage-calendar-this-event-is-no-longer-in-2 = لم يعد هذا الحدث في تقويمك.
manage-calendar-edits-that-calendar-is-no-longer-here = ذلك التقويم لم يعد هنا. اقرأ تقويماتك مرة أخرى.
manage-calendar-edits-that-calendar-cant-take-events = لا يستطيع ذلك التقويم قبول الأحداث.
manage-calendar-edits-this-is-the-only-calendar = هذا هو التقويم الوحيد الذي فيه الحدث. احذف الحدث بدلًا من ذلك.
manage-calendar-only-the-organizer-sends-the-invitations = المنظِّم وحده يرسل الدعوات.
manage-calendar-only-the-organizer-can-send-this = المنظِّم وحده يستطيع إرسال دعوات هذا الحدث.
manage-calendar-this-event-has-no-guests-to = ليس لهذا الحدث ضيوف لدعوتهم.
manage-calendar-isnt-a-valid-address = «{ $to }» ليس عنوانًا صالحًا.
manage-calendar-the-answer-was-sent-but-the = أُرسل الرد، لكن لم يتغيّر التقويم: { $error }
manage-calendar-guest-answered = { $answer ->
        [accepted] قبل { $who } { $event }.
        [declined] رفض { $who } { $event }.
        [tentative] قد يحضر { $who } { $event }.
       *[other] رد { $who } على { $event }.
    }
manage-calendar-invited-you = دعاك { $who } إلى { $event }.
manage-calendar-someone-invited-you = دعاك شخص إلى { $event }.
manage-calendar-was-cancelled = أُلغي { $event }.
manage-composing-later-today = لاحقًا اليوم
manage-composing-tomorrow-morning = صباح الغد
manage-composing-tomorrow-afternoon = ظهر الغد
manage-composing-monday-morning = صباح الاثنين
manage-composing-this-evening = هذا المساء
manage-composing-tomorrow = غدًا
manage-composing-this-weekend = نهاية هذا الأسبوع
manage-composing-next-week = الأسبوع القادم
manage-composing-today-at = اليوم الساعة { $time }
manage-composing-tomorrow-at = غدًا الساعة { $time }
manage-composing-at = { $day } الساعة { $time }
manage-composing-later = لاحقًا

manage-custom-headers-name-missing = تحتاج الترويسة المخصّصة إلى اسم قبل النقطتين الرأسيتين.
manage-custom-headers-name-invalid = «{ $name }» ليس اسم ترويسة: استخدم أحرفًا وأرقامًا وشرطات، دون مسافات.
manage-custom-headers-name-not-x = «{ $name }» ليست ترويسة مخصّصة: تبدأ الترويسات المخصّصة بـ «X-».
manage-custom-headers-name-reserved = «{ $name }» ترويسة يضبطها Picacho بنفسه.
manage-custom-headers-name-twice = «{ $name }» موجودة أكثر من مرة.
manage-custom-headers-value-control = لا يمكن أن تحتوي قيمة «{ $name }» على فواصل أسطر أو علامات جدولة.
manage-custom-headers-value-too-long = قيمة «{ $name }» أطول من { $limit } حرفًا.
manage-custom-headers-too-many = يمكن أن تحتوي الرسالة على { $limit } ترويسات مخصّصة على الأكثر.
manage-custom-headers-line-without-colon = يحتاج «{ $line }» إلى نقطتين رأسيتين بين اسم الترويسة وقيمتها.
manage-connection-this-connection-cant-send-messages-that = لا يستطيع هذا الاتصال إرسال الرسائل بهذه الطريقة.
manage-connection-the-server-cant-authorize-urls-no = لا يستطيع الخادم تفويض عناوين URL (لا يوجد URLAUTH).
manage-connection-this-build-cant-read-the-servers = لا يستطيع هذا الإصدار قراءة تفويضات عناوين URL من الخادم.
manage-connection-the-server-didnt-authorize-the-url = لم يفوّض الخادم عنوان URL.
manage-connection-the-server-has-no-folder-and = ليس على الخادم مجلد { $label } ولم ينشئ واحدًا.
manage-connection-this-account-doesnt-have-permission-to = ليست لهذا الحساب صلاحية { $what } في «{ $label }» (يمنحه الخادم «{ $rights }»، دون «{ $missing }»). اسأل مالك صندوق البريد أو مسؤوله.
manage-connection-can-only-be-read-on-the = «{ $folder }» للقراءة فقط على الخادم، لذا لا يستطيع Picacho { $what } هناك. وقد يكون تطبيق بريد آخر أو إعدادات الخادم هي ما يمسكه.
manage-connection-other-messages-in-this-folder-are = رسائل أخرى في هذا المجلد معلَّمة بالفعل للحذف، ولا يستطيع هذا الخادم إزالة بعضها فقط (لا يوجد UIDPLUS). أزلها أو ألغِ تعليمها في تطبيق بريد آخر أولًا.
manage-connection-cached-message-identity-is-invalid-refresh = هوية الرسالة المخزّنة مؤقتًا غير صالحة. حدّث صندوق البريد هذا.
manage-connection-the-server-reset-this-mailboxs-message = أعاد الخادم ضبط هويات رسائل صندوق البريد هذا. حدّث قبل فتح هذه الرسالة أو تغييرها.
manage-connection-the-mailbox-is-full-the-servers = صندوق البريد ممتلئ: استُنفدت حصة التخزين على الخادم. احذف بريدًا أو أرشفه لإفساح المجال.
manage-connection-remove-messages = إزالة الرسائل
manage-connection-message-from-your-mail-server = رسالة من خادم بريدك
manage-contacts-the-contacts-servers-password-is-missing = كلمة مرور خادم جهات الاتصال مفقودة. أعدّه مرة أخرى.
manage-contacts-only-jmap-accounts-keep-contacts-this = حسابات JMAP وحدها تحتفظ بجهات الاتصال بهذه الطريقة.
manage-contacts-the-account-your-contacts-come-from = أُزيل الحساب الذي تأتي منه جهات اتصالك. أعدّ جهات الاتصال مرة أخرى.
manage-contacts-give-the-address-book-a-name = أعطِ دفتر العناوين اسمًا.
manage-contacts-set-up-a-contacts-server-in = أعدّ خادم جهات اتصال في الإعدادات ← جهات الاتصال أولًا.
manage-contacts-no-contacts-server-is-set-up = لم يُعدّ أي خادم جهات اتصال.
manage-contacts-this-servers-contacts-are-all-read = جهات اتصال هذا الخادم كلها مقروءة بالفعل.
manage-contacts-google-directory-workspace-only = حساب Google Workspace وحده له دليل يُبحث فيه؛ أما جهات اتصال حساب Google الشخصي فمقروءة كلها بالفعل.
manage-contacts-not-a-jmap-address-book = ليس دفتر عناوين JMAP.
manage-contacts-give-the-contact-a-name-or = أعطِ جهة الاتصال اسمًا أو عنوان بريد إلكتروني.
manage-contacts-isnt-a-valid-email-address = «{ $email }» ليس عنوان بريد إلكتروني صالحًا.
manage-contacts-is-too-large-to-be-an = { $path } أكبر من أن يكون دفتر عناوين.
manage-contacts-no-contacts-were-found-in-that = لم يُعثر على جهات اتصال في ذلك الملف.
manage-contacts-merge-choose-two-or-more = اختر جهتي اتصال أو أكثر للدمج.
manage-crl-files-that-isnt-a-certificate-revocation-list = هذه ليست قائمة إبطال شهادات (‎.crl أو .pem).
manage-crl-files-theres-no-such-revocation-list = لا توجد قائمة إبطال كهذه.
manage-crl-files-its-issuers-certificate-isnt-here = { $who }: شهادة جهة إصداره ليست هنا
manage-crl-files-revoked-s-certificate-has-been-revoked = مُبطَلة: أُبطلت شهادة { $who }.
manage-crl-files-revocation-couldnt-be-checked = تعذّر التحقق من الإبطال ({ $reasons }).
manage-crl-files-not-revoked-checked-with-the-certificates = غير مُبطَلة: جرى التحقق مع جهة إصدار الشهادة.

manage-crl-files-no-revocation-published = لا يجري التحقق من الإبطال لـ { $who }: تذكر الشهادة أن جهة إصدارها لا تنشره.
manage-crypto-these-key-settings-are-not-allowed = إعدادات المفتاح هذه غير مسموح بها.
manage-crypto-the-password-slot-has-no-key = ليس في خانة كلمة المرور إعدادات مفتاح.
manage-crypto-bad-salt = ملح (salt) غير صالح.
manage-crypto-check-the-recovery-key-it-has = تحقق من مفتاح الاسترداد. يتكون من 56 حرفًا ورقمًا.
manage-crypto-a-mail-key-could-not-be = تعذّرت قراءة مفتاح بريد.
manage-crypto-a-mail-keys-public-half-could = تعذّرت قراءة النصف العام لمفتاح بريد.
manage-crypto-a-mail-key-does-not-match = مفتاح بريد لا يطابق مفتاحه العام.
manage-crypto-this-message-is-too-large-to = هذه الرسالة أكبر من أن تُفتح.
manage-crypto-this-mail-is-encrypted-enter-your = هذا البريد مشفّر. أدخل كلمة مرور Pinal لقراءته على هذا الجهاز.
manage-crypto-that-does-not-unlock-your-mail = ذلك لا يفتح بريدك. إذا غيّرت كلمة مرور Pinal مؤخرًا، فاستخدم كلمة مرورك السابقة أو مفتاح الاسترداد.
manage-dav-accounts-the-mail-account-your-calendars-or = أُزيل حساب البريد الذي تستخدمه تقويماتك أو جهات اتصالك. اختر حسابًا آخر في الإعدادات.
manage-dav-accounts-this-accounts-provider-doesnt-offer-calendars = لا يتيح مزوّد هذا الحساب التقويمات للتطبيقات الأخرى.
manage-dav-accounts-this-accounts-provider-doesnt-offer-contacts = لا يتيح مزوّد هذا الحساب جهات الاتصال للتطبيقات الأخرى.
manage-dav-accounts-this-accounts-address-has-no-domain = ليس لعنوان هذا الحساب نطاق يُعثر على خادم به.
manage-detach-this-message-has-no-attachments = ليست لهذه الرسالة مرفقات.
manage-detach-inside-a-language-version = لا يمكن إزالة الملفات الموجودة داخل إحدى لغات الرسالة.
manage-detach-message-changed = تغيّرت الرسالة. افتحها مرة أخرى واختر الملفات من جديد.
manage-detach-saved-copy-differs = النسخة المحفوظة لا تطابق المرفق.
manage-saving-file-appeared = لم يكن «{ $path }» موجودًا عندما اخترته، وهو موجود الآن. اختر اسمًا آخر.
manage-saving-file-changed = تغيّر «{ $path }» منذ أن اخترت استبداله. اختر اسمًا آخر.
manage-detach-the-copy-wasnt-kept-whole = لم تُحفظ النسخة دون مرفقات كاملة، لذا لم يُزل شيء.
manage-detach-the-copy-is-left-beside = أُضيفت نسخة دون مرفقات، لكنها غير كاملة. تبقى الرسالة الأصلية؛ احذف النسخة بنفسك.
manage-detach-copy-differs = النسخة الموجودة على الخادم ليست ما أُرسل.
manage-detach-copy-not-found = لم يُعثر على النسخة دون مرفقات على الخادم، لذا تبقى الرسالة الأصلية.
manage-detach-service-wouldnt-keep-it-whole = لن يحفظ { $service } هذه الرسالة كاملة دون مرفقاتها، لذا لا يمكن إزالتها.
manage-detach-move-it-out-of-trash = انقل هذه الرسالة من المهملات لإزالة مرفقاتها.
manage-detach-drafts-attachments-are-changed-in-the = تُغيَّر مرفقات المسودة في المحرر. افتح المسودة لإزالتها.
manage-detach-this-message-is-too-large-to = هذه الرسالة أكبر من أن يعيد Picacho كتابتها دون مرفقاتها (أكثر من 200 ميغابايت).
manage-detach-attachments-cant-be-removed-from-encrypted = لا يمكن إزالة المرفقات من رسالة مشفّرة: فهي مختومة داخل تشفيرها، وإخراجها يعني إبقاء الرسالة مفكوكة التشفير.
manage-detach-choose-a-folder-for-several-attachments = اختر مجلدًا لفصل عدة مرفقات إليه.
manage-detach-the-folder-isnt-there = المجلد المختار لم يعد موجودًا. اختر آخر.
manage-detach-couldnt-save-nothing-was-removed = تعذّر حفظ «{ $name }»، لذا لم يُزل شيء من الرسالة.
manage-detach-remove-attachments = إزالة المرفقات
manage-detach-the-server-kept-the-original-message = احتفظ الخادم بالرسالة الأصلية بدلًا من النسخة التي بلا مرفقات، لذا لم يُزل شيء.
manage-detach-the-copy-without-attachments-was-added = أُضيفت النسخة التي بلا مرفقات، لكن تعذّرت إزالة الأصل: كلاهما على الخادم الآن. احذف الأصل بنفسك.
manage-detach-this-message-isnt-from-this-account = هذه الرسالة ليست من هذا الحساب. تحقق من الحساب وحاول مرة أخرى.
manage-extras-the-sender-didnt-ask-for-a = لم يطلب المرسل إيصال قراءة.
manage-extras-the-read-receipts-address-isnt-valid = عنوان إيصال القراءة «{ $to }» غير صالح.
manage-extras-message-belongs-to-another-account = الرسالة تخص حسابًا آخر
manage-extras-this-account-has-no-domain = ليس لعنوان هذا الحساب نطاق.
manage-extras-this-message-is-too-large-to = هذه الرسالة أكبر من أن تُعاد كاملة. أعد توجيهها مضمّنة، مع مرفقاتها.
manage-extras-this-message-couldnt-be-decrypted-to = تعذّر فك تشفير هذه الرسالة، لذا لا يمكن تحريرها كرسالة جديدة.
manage-extras-this-mail-service-doesnt-offer-server = لا تتيح خدمة البريد هذه عوامل تصفية الخادم (ManageSieve).
manage-extras-this-server-runs-no-sieve-scripts = عوامل تصفية هذا الحساب ليست سكربتات Sieve، لذا لا يمكن كتابتها يدويًا.
manage-extras-only-imap-mailboxes-have-access-lists = صناديق IMAP وحدها لها قوائم وصول هنا.
manage-extras-this-server-doesnt-share-mailboxes-no = لا يشارك هذا الخادم صناديق البريد (لا يوجد ACL).
manage-mailbox-acl-name-someone = اكتب اسم الشخص أو المجموعة المراد المشاركة معه.
manage-mailbox-acl-name-too-long = هذا الاسم طويل جدًا ({ $most } حرفًا على الأكثر).
manage-mailbox-acl-name-has-control-characters = في هذا الاسم أحرف لا يمكن إرسالها إلى الخادم.
manage-mailbox-acl-not-a-server-folder = صندوق البريد هذا ليس مجلدًا على الخادم، لذا لا يمكن مشاركته.
manage-forwarding-proton-aliases-use-the-accounts-sign-in = تستخدم أسماء Proton المستعارة (أسماء إخفاء بريدي المستعارة، المحفوظة في Proton Pass) تسجيل دخول حساب Proton نفسه: دون مفتاح API.
manage-forwarding-proton-address = عنوان Proton
manage-forwarding-premium-address = عنوان مميز
manage-forwarding-external-address = عنوان خارجي
manage-forwarding-proton-aliases-need-a-proton-account = { $email } غير مسجّل الدخول إلى Proton مباشرة، لذا لا يمكن سرد أسمائه المستعارة في Proton هنا.
manage-forwarding-reading-the-aliass-activity-failed = تعذّرت قراءة نشاط الاسم المستعار
manage-forwarding-is-turned-off-at-turn-it = { $email } متوقف عند { $label }. فعّله في إعدادات إعادة التوجيه، أو اختر عنوانًا آخر في «من».
manage-forwarding-is-not-an-email-address = { $alias } ليس عنوان بريد إلكتروني
manage-forwarding-is-not-an-email-address-2 = { $recipient } ليس عنوان بريد إلكتروني
manage-forwarding-mailboxes = صناديق البريد
manage-forwarding-recipients = المستلمون
manage-forwarding-make-an-api-key-in-simplelogin = أنشئ مفتاح API في SimpleLogin ضمن «API Keys».
manage-forwarding-make-an-api-access-token-in = أنشئ رمز وصول API في addy.io ضمن الإعدادات، API.
manage-forwarding-copy-the-api-key-from-the = انسخ مفتاح API من أسفل إعدادات Firefox Relay.
manage-forwarding-your-domain = نطاقك
manage-forwarding-your-subdomain = نطاقك الفرعي
manage-forwarding-premium = مميز
manage-forwarding-free = مجاني
manage-forwarding-random-words = كلمات عشوائية
manage-forwarding-random-characters = أحرف عشوائية
manage-forwarding-no-longer-exists-at = لم يعد { $email } موجودًا عند { $service }.
manage-forwarding-is-no-longer-an-alias-picacho = لم يعد { $email } اسمًا مستعارًا يستطيع Picacho الإرسال به.
manage-jmap-this-account-has-no-folder = ليس لهذا الحساب مجلد { $label }.
manage-jmap-the-folder-no-longer-exists-on = المجلد «{ $name }» لم يعد موجودًا على الخادم.
manage-jmap-mail-cant-be-moved-to = لا يمكن نقل البريد إلى { $label }.
manage-jmap-only-jmap-accounts-are-shared-this = حسابات JMAP وحدها تُشارَك بهذه الطريقة.
manage-jmap-only-a-jmap-accounts-own-sign = تسجيل دخول حساب JMAP نفسه وحده تُشارَك معه حسابات.
manage-jmap-this-shared-account-is-already-added = هذا الحساب المشترك مضاف بالفعل.
manage-jmap-this-message-isnt-from-this-jmap = هذه الرسالة ليست من حساب JMAP هذا.
manage-jmap-add-at-least-one-recipient = أضف مستلمًا واحدًا على الأقل.
manage-jmap-the-server-has-no-sending-identity = ليس لدى الخادم هوية إرسال لـ { $from }. أضفها في إعدادات خدمة بريدك.
manage-jmap-the-message-has-no-sender = ليس للرسالة مرسل.
manage-jmap-the-message-went-to-its-other = ذهبت الرسالة إلى مستلميها الآخرين، لكن ليس إلى { $address }.
manage-jmap-only-jmap-servers-hold-messages-this = خوادم JMAP وحدها تحتفظ بالرسائل بهذه الطريقة.
manage-jmap-only-jmap-servers-keep-threads = خوادم JMAP وحدها تحتفظ بالمحادثات المتسلسلة.
manage-jmap-only-jmap-servers-report-this = خوادم JMAP وحدها تبلّغ بهذا.
manage-jmap-only-jmap-servers-keep-identities = خوادم JMAP وحدها تحتفظ بالهويات.
manage-jmap-this-message-has-no-conversation-on = ليست لهذه الرسالة محادثة على الخادم.
manage-jmap-only-jmap-accounts-copy-between-themselves = حسابات JMAP وحدها تنسخ فيما بينها على الخادم.
manage-jmap-these-accounts-dont-share-a-sign = لا تتشارك هذه الحسابات تسجيل دخول، لذا لا يستطيع الخادم النسخ بينها.
manage-jmap-the-account-to-copy-from-isnt = الحساب المراد النسخ منه غير معروف.
manage-jmap-attachment-not-found = المرفق غير موجود
manage-jmap-enter-a-folder-name-without = أدخل اسم مجلد دون «/».
manage-jmap-only-jmap-folders-are-moved-this = مجلدات JMAP وTuta وحدها تُنقل بهذه الطريقة.
manage-jmap-a-folder-cant-go-inside-itself = لا يمكن لمجلد أن يوضع داخل نفسه.
manage-jmap-you-may-not-make-folders-inside = لا يُسمح لك بإنشاء مجلدات داخل «{ $folder }».
manage-jmap-only-jmap-folders-are-subscribed-to = مجلدات IMAP وJMAP وحدها يُشترك فيها بهذه الطريقة.
manage-jmap-only-jmap-folders-are-listed-this = مجلدات IMAP وJMAP وحدها تُسرد بهذه الطريقة.
manage-jmap-this-jmap-server-has-no-server = ليس لدى خادم JMAP هذا عوامل تصفية خادم، بل رد غياب فقط.
manage-jmap-this-jmap-server-doesnt-offer-server = لا يتيح خادم JMAP هذا عوامل تصفية الخادم (JMAP for Sieve Scripts).
manage-large-invalid-download-folder = مجلد التنزيل غير صالح
manage-large-this-message-is-larger-than-picacho = هذه الرسالة أكبر مما ينزّله Picacho كاملًا.
manage-large-message-no-longer-exists-on-the = لم تعد الرسالة موجودة على الخادم
manage-large-this-attachment-is-larger-than-picacho = هذا المرفق أكبر مما ينزّله Picacho (1 غيغابايت).
manage-large-invalid-imap-section = قسم IMAP غير صالح
manage-large-the-message-no-longer-exists-on = لم تعد الرسالة موجودة على الخادم
manage-large-this-attachment-is-too-large = هذا المرفق كبير جدًا.
manage-large-the-attachments-encoding-is-damaged = ترميز المرفق تالف
manage-local-ai-the-downloaded-model-isnt-the-published = النموذج المنزَّل ليس النموذج المنشور، لذا لم يُثبَّت.
manage-local-ai-the-isnt-published-yet-and-isnt = لم يُنشر { $model } بعد، و{ $path } ليس موجودًا لتثبيته منه (درّبه بـ models/{ $id }/train.py)
manage-local-ai-isnt-installed = { $label } غير مثبّت.
manage-local-ai-the-model-has-no-threshold = ليس للنموذج عتبة
manage-local-ai-couldnt-delete = تعذّر حذف { $path }
manage-local-ai-couldnt-delete-2 = تعذّر حذف { $dir }
manage-local-ai-the-model-wont-load = لا يُحمَّل { $model }: الملف ليس نموذجًا يشغّله Picacho. احذفه ونزّله مرة أخرى.
manage-local-ai-replies-the-reply-model-has-outputs-but = لنموذج الردود { $classes } مخرجات، لكن المتوقع { $count } ردًا
manage-local-ai-categories-the-model-has-outputs-but = لنموذج فئات الوارد { $classes } مخرجات، لكن المتوقع { $count } فئة
manage-local-ai-runtime-couldnt-read = تعذّرت قراءة { $path }
manage-local-ai-runtime-not-a-picacho-model = ليس نموذج Picacho
manage-local-ai-runtime-the-models-dimensions-are-out-of = أبعاد النموذج خارج النطاق
manage-local-ai-runtime-the-model-file-is-incomplete = ملف النموذج غير كامل
manage-local-ai-runtime-the-model-has-invalid-weights = للنموذج أوزان غير صالحة
manage-local-ai-runtime-not-a-picacho-tagger-model = ليس نموذج وسم من Picacho
manage-model-enter-a-valid-email-address = أدخل عنوان بريد إلكتروني صالحًا.
manage-model-enter-a-name-without-line-breaks = أدخل اسمًا دون فواصل أسطر.
manage-model-enter-a-valid-reply-to-address = أدخل عنوان Reply-To صالحًا.
manage-model-enter-valid-automatic-cc-addresses = أدخل ما يصل إلى 20 عنوان Cc تلقائيًا صالحًا، مفصولة بفواصل.
manage-model-enter-valid-automatic-bcc-addresses = أدخل ما يصل إلى 20 عنوان Bcc تلقائيًا صالحًا، مفصولة بفواصل.
manage-model-enter-a-valid-outgoing-server-hostname = أدخل اسم مضيف صالحًا للخادم الصادر.
manage-model-ports-must-be-between-1-and = يجب أن تكون المنافذ بين 1 و65535.
manage-model-enter-a-sign-in-name-without = أدخل اسم تسجيل دخول دون فواصل أسطر.
manage-model-enter-valid-incoming-and-smtp-server = أدخل أسماء مضيف صالحة لخادمي الوارد وSMTP.
manage-model-browser-sign-in-isnt-set-up = تسجيل الدخول عبر المتصفح غير مُعدّ لـ { $label } في هذا الإصدار.
manage-model-oauth-is-available-for-pinal-mail = OAuth متاح لـ Pinal Mail وGmail وOutlook وخوادم JMAP، وخوادم IMAP وPOP3 وExchange مع تسجيل دخول المؤسسة.
manage-model-single-sign-on-needs-browser-sign = يتطلب تسجيل الدخول الموحّد تسجيل الدخول عبر المتصفح.
manage-model-the-gmail-api-and-microsoft-graph = واجهة Gmail البرمجية وMicrosoft Graph لحسابات Gmail وOutlook مع تسجيل الدخول عبر المتصفح.
manage-model-single-sign-on-is-for-imap = تسجيل الدخول الموحّد لحسابات IMAP وPOP3 وExchange Server.
manage-model-enter-the-exchange-server-to-sign-in = أدخل خادم Exchange لتسجّل الدخول عبر مؤسستك: فتسجيل الدخول لذلك الخادم.
manage-model-choose-kerberos-or-single-sign-on = اختر Kerberos أو تسجيل الدخول الموحّد، وليس كليهما.
manage-model-enter-the-sign-in-services-address = أدخل عنوان خدمة تسجيل الدخول (عنوان المُصدِر).
manage-model-the-sign-in-services-address-must = يجب أن يبدأ عنوان خدمة تسجيل الدخول بـ https://.
manage-model-the-sign-in-scopes-cant-contain = لا يمكن أن تحتوي نطاقات تسجيل الدخول على فواصل أسطر.
manage-model-starttls-is-only-used-for-imap = لا يُستخدم STARTTLS إلا مع IMAP وPOP3.
manage-model-the-sign-in-name-cant-contain = لا يمكن أن يحتوي اسم تسجيل الدخول على فواصل أسطر.
manage-model-kerberos-sign-in-is-for-imap = تسجيل الدخول عبر Kerberos لحسابات IMAP وPOP3.
manage-model-kerberos-sign-in-isnt-available-on = تسجيل الدخول عبر Kerberos غير متاح على الهواتف والأجهزة اللوحية.
manage-model-basic-sign-in-is-for-exchange = تسجيل الدخول الأساسي لحسابات Exchange التي تسجّل الدخول بكلمة مرور.
manage-model-other = أخرى
manage-model-api-token = رمز API
manage-model-app-password = كلمة مرور تطبيق
manage-model-app-password-2 = كلمة مرور التطبيق
manage-model-app-specific-password = كلمة مرور خاصة بالتطبيق
manage-model-bridge-password = كلمة مرور Bridge
manage-model-proton-password = كلمة مرور Proton
manage-model-password = كلمة المرور
manage-model-this-copy-of-picacho-was-built = بُنيت هذه النسخة من Picacho دون تسجيل الدخول عبر Google، لذا فكلمة مرور التطبيق هي الطريقة الوحيدة لربط Gmail.
manage-model-this-copy-of-picacho-was-built-2 = بُنيت هذه النسخة من Picacho دون تسجيل الدخول عبر Microsoft، لذا فكلمة مرور التطبيق هي الطريقة الوحيدة لربط Outlook.
manage-model-turn-on-2-step-verification-in = فعّل التحقق بخطوتين في حساب Google، ثم أنشئ كلمة مرور تطبيق والصقها هنا. تُتجاهل المسافات.
manage-model-icloud-needs-an-app-specific-password = يحتاج iCloud إلى كلمة مرور خاصة بالتطبيق، تُنشأ في حساب Apple الخاص بك.
manage-model-picacho-talks-to-fastmail-over-jmap = يتحدث Picacho إلى Fastmail عبر JMAP. أنشئ رمز API بصلاحية الوصول إلى البريد (وإلى الإرسال وعوامل التصفية لاستخدامها هنا)، ثم الصقه هنا.
manage-model-turn-on-imap-in-zoho-mail = فعّل IMAP في إعدادات Zoho Mail، ثم أنشئ كلمة مرور تطبيق.
manage-model-open-proton-mail-bridge-choose-your = افتح Proton Mail Bridge، واختر حسابك وانسخ كلمة مرور صندوق بريده. يجب أن يكون Bridge قيد التشغيل، مع الوثوق بشهادته.
manage-model-picacho-signs-in-to-proton-directly = يسجّل Picacho الدخول إلى Proton مباشرة؛ ولا حاجة إلى Proton Mail Bridge. يُفك تشفير البريد على هذا الجهاز بمفاتيحك، التي لا تغادره أبدًا.
manage-model-turn-on-two-step-verification-in = فعّل التحقق بخطوتين في حساب Microsoft، ثم أنشئ كلمة مرور تطبيق والصقها هنا. لا تستطيع حسابات العمل والمدرسة استخدام واحدة إلا إذا سمح بذلك مسؤولها.
manage-model-inbox = الوارد
manage-model-starred = المميّزة بنجمة
manage-model-sent = المرسلة
manage-model-drafts = المسودات
manage-model-archive = الأرشيف
manage-model-spam = البريد العشوائي
manage-model-trash = المهملات
manage-model-folder = مجلد
manage-model-all-mail = كل البريد
manage-openpgp-the-openpgp-keyring-couldnt-be-read = تعذّرت قراءة حلقة مفاتيح OpenPGP.
manage-openpgp-paste-or-choose-an-armored-openpgp = الصق مفتاح OpenPGP مدرَّعًا (armored) أو اخترْه.
manage-openpgp-that-secret-key-couldnt-be-read = تعذّرت قراءة ذلك المفتاح السري.

manage-openpgp-that-keys-signatures-dont-check-out = توقيعات ذلك المفتاح غير سليمة.
manage-openpgp-that-public-key-couldnt-be-read = تعذّرت قراءة ذلك المفتاح العام.
manage-openpgp-no-openpgp-keys-were-found-keys = لم يُعثر على مفاتيح OpenPGP. تبدأ المفاتيح بـ -----BEGIN PGP PUBLIC KEY BLOCK----- أو -----BEGIN PGP PRIVATE KEY BLOCK-----.
manage-openpgp-no-usable-key-for-was-found = لم يُعثر على مفتاح صالح للاستخدام لـ { $email }.
manage-openpgp-paste-the-whole-fingerprint = الصق البصمة كاملة ({ $count } حرفًا)؛ فمعرّف المفتاح القصير يمكن تزويره.
manage-openpgp-that-fingerprint-doesnt-match-this-key = تلك البصمة لا تطابق هذا المفتاح. لا تستخدم المفتاح حتى تعرف السبب: فقد لا يكون مفتاحهم.
manage-openpgp-this-key-has-a-passphrase-enter = لهذا المفتاح عبارة مرور. أدخلها لاستيراد المفتاح.
manage-openpgp-the-passphrase-is-wrong = عبارة المرور خاطئة.
manage-openpgp-the-key-couldnt-be-unlocked = تعذّر فتح قفل المفتاح.
manage-openpgp-a-subkey-couldnt-be-unlocked = تعذّر فتح قفل مفتاح فرعي.
manage-openpgp-theres-no-openpgp-key-of-yours = ليس لديك مفتاح OpenPGP لـ { $from }. استورد واحدًا من الإعدادات ← التشفير، أو أوقف «توقيع».
manage-openpgp-v5-keys-dont-sign = لا يستطيع التحقق من توقيع مفتاحك ذي الإصدار 5 إلا GnuPG. أوقف «توقيع» أو استخدم مفتاحًا آخر.
manage-openpgp-v5-keys-arent-changed = لا يستطيع Picacho تغيير مفاتيح الإصدار 5. استخدم GnuPG.
manage-openpgp-v5-keys-arent-published = لا تُنشر مفاتيح الإصدار 5: قليل من التطبيقات غير GnuPG يقرؤها.
manage-openpgp-key-version-unsupported = لا يستطيع Picacho قراءة مفاتيح الإصدار { $version }.
manage-openpgp-key-algorithm-unsupported = لا يستطيع Picacho استخدام هذا المفتاح: لا يدعم { $algorithm }.
manage-openpgp-your-key-doesnt-sign = مفتاح OpenPGP الخاص بك { $key } ليس للتوقيع. أنشئ أو استورد آخر من الإعدادات ← التشفير، أو أوقف «توقيع».
manage-openpgp-theres-no-openpgp-key-for-import = لا يوجد مفتاح OpenPGP لـ { $addresses }. استورد مفتاحهم من الإعدادات ← التشفير، أو أوقف «تشفير».
manage-openpgp-cant-be-encrypted = لا يمكن تشفير هذا: { $reasons }.
manage-openpgp-your-key-cant-be-encrypted-to = لا يمكن التشفير إلى مفتاح OpenPGP الخاص بك لـ { $email }، فلن تتمكن من قراءة النسخة في «المرسلة». جدّده أو أنشئ آخر من الإعدادات ← التشفير، أو أوقف «تشفير».
manage-openpgp-inline-pgp-sends-plain-text-only = ترسل PGP المضمّنة نصًا عاديًا فقط. أوقف التنسيق، أو بدّل إلى PGP/MIME.
manage-openpgp-enter-the-address-the-key-is = أدخل العنوان الذي يخصه المفتاح.
manage-openpgp-the-key-couldnt-be-made = تعذّر إنشاء المفتاح.
manage-openpgp-this-isnt-an-autocrypt-setup-message = هذه ليست رسالة إعداد Autocrypt.
manage-openpgp-enter-the-setup-codes-36-digits = أدخل أرقام رمز الإعداد الـ 36.
manage-openpgp-the-setup-message-cant-be-read = تتعذّر قراءة رسالة الإعداد.
manage-openpgp-that-setup-code-doesnt-open-it = رمز الإعداد ذلك لا يفتحها.
manage-openpgp-warning-the-sender-inside-the-message = تحذير: المرسل داخل الرسالة ({ $protected }) ليس المرسل المعروض ({ $outer })، ولا يثبت ذلك أي توقيع
manage-openpgp-not-signed = غير موقّعة
manage-openpgp-files-not-signed = تحذير: لا يغطي التوقيع هذه الملفات، وكان يمكن لأي شخص إضافتها: { $files }
manage-openpgp-files-not-encrypted = تحذير: لم تُشفَّر هذه الملفات مع الرسالة، وكان يمكن لأي شخص إضافتها: { $files }
manage-openpgp-an-unnamed-file = ملف بلا اسم
manage-openpgp-signed-by = وقّعها { $who }
manage-openpgp-signed-by-who-isnt-the-sender = وقّعها { $who }، وهو ليس المرسل المعروض
manage-openpgp-signed-by-unconfirmed-key = وقّعها { $who }، بمفتاح جاء في بريده فقط ولم يُتحقق منه
manage-openpgp-signed-by-a-key-you-havent = موقّعة، بمفتاح لم تستورده
manage-openpgp-the-signature-doesnt-match-the-message = التوقيع لا يطابق: ربما تغيّرت الرسالة
manage-openpgp-keys-the-revocation-couldnt-be-made = تعذّر إنشاء الإبطال.
manage-openpgp-keys-a-self-signature-on-the-key = تتعذّر قراءة التوقيع الذاتي على المفتاح.
manage-openpgp-keys-choose-a-time-between-a-second = اختر وقتًا بين ثانية و136 سنة بعد إنشاء المفتاح.
manage-openpgp-keys-the-key-couldnt-be-re-signed = تعذّر إعادة توقيع المفتاح.
manage-openpgp-keys-this-key-has-no-self-signature = ليس لهذا المفتاح توقيع ذاتي لضبط انتهاء صلاحيته عليه.
manage-openpgp-keys-that-isnt-one-of-your-keys = ذلك ليس أحد مفاتيحك.
manage-organize-from = من
manage-organize-to-or-cc = إلى أو نسخة
manage-organize-subject = الموضوع
manage-organize-anywhere = في أي مكان
manage-organize-mark-as-read = تعليم كمقروءة
manage-organize-star = نجمة
manage-organize-archive = أرشفة
manage-organize-move-to-spam = نقل إلى البريد العشوائي
manage-organize-move-to-trash = نقل إلى سلة المهملات
manage-organize-move-to = النقل إلى «{ $folder }»
manage-organize-label = التصنيف «{ $label }»
manage-parcels-order = الطلب { $order }
manage-parcels-ordered = تم الطلب
manage-parcels-shipped = تم الشحن
manage-parcels-in-transit = في الطريق
manage-parcels-out-for-delivery = خرج للتوصيل
manage-parcels-ready-for-pickup = جاهز للاستلام
manage-parcels-delivered = تم التسليم
manage-parcels-delayed-or-a-problem = متأخر أو توجد مشكلة
manage-parcels-returned = مُرتجع
manage-parcels-cancelled = ملغى
manage-parcels-summary-probably-delivered = من المرجح أنه سُلّم
manage-proton-the-proton-account-its-aliases-come = حساب Proton الذي تأتي منه هذه الأسماء المستعارة لم يعد في Picacho.
manage-proton-choose-one-of-the-accounts-folders = اختر أحد مجلدات الحساب.
manage-proton-the-folder-no-longer-exists-at = المجلد «{ $name }» لم يعد موجودًا عند Proton.
manage-proton-enter-your-proton-password = أدخل كلمة مرور Proton.
manage-proton-sign-in-cancelled = أُلغي تسجيل الدخول.
manage-proton-this-sign-in-has-ended-start = انتهى تسجيل الدخول هذا. ابدأ من جديد بكلمة مرورك.
manage-proton-that-proton-account-doesnt-have-sign = ليس في حساب Proton ذاك { $email }. سجّل الدخول إلى الحساب الذي ينتمي إليه.
manage-proton-is-already-added = { $email } مضاف بالفعل.
manage-proton-this-message-isnt-from-proton = هذه الرسالة ليست من Proton.
manage-proton-message-exceeds-the-download-limit = الرسالة تتجاوز حد التنزيل.
manage-proton-proton-doesnt-move-mail-to = لا ينقل Proton البريد إلى { $label }.
manage-proton-a-draft-at-proton-is-too = مسودة عند Proton أكبر من أن تُفتح هنا.
manage-proton-add-at-least-one-recipient = أضف مستلمًا واحدًا على الأقل.
manage-remote-search-pop3-servers-cant-search-only-mail = لا تستطيع خوادم POP3 البحث؛ ويُبحث في البريد الموجود على هذا الجهاز فقط.
manage-remote-search-drafts-are-searched-on-this-computer = يُبحث في المسودات على هذا الجهاز.
manage-remote-search-type-something-to-search-for = اكتب شيئًا للبحث عنه.
manage-smime-the-s-mime-certificates-couldnt-be = تعذّرت قراءة شهادات S/MIME.
manage-smime-that-isnt-a-pkcs-12-file = هذا ليس ملف PKCS#12 (‎.p12 أو .pfx).
manage-smime-the-password-is-wrong-or-the = كلمة المرور خاطئة، أو الملف تالف.
manage-smime-the-file-has-no-certificate = لا توجد شهادة في الملف.
manage-smime-the-file-has-no-private-key = لا يوجد مفتاح خاص في الملف.
manage-smime-the-files-key-doesnt-belong-to = مفتاح الملف لا يخص شهادته.
manage-smime-the-certificate-names-no-email-address = لا تذكر الشهادة أي عنوان بريد إلكتروني.
manage-smime-that-isnt-a-certificate-pem-crt = هذه ليست شهادة (‎.pem أو .crt أو .cer).
manage-smime-theres-no-s-mime-certificate-of = ليس لديك شهادة S/MIME لـ { $from }. استورد واحدة من الإعدادات ← التشفير، أو أوقف «توقيع».
manage-smime-theres-no-s-mime-certificate-for = لا توجد شهادة S/MIME لـ { $addresses }. عليهم أن يرسلوا إليك بريدًا موقّعًا أولًا، أو يمكنك استيراد شهادتهم من الإعدادات ← التشفير.
manage-smime-the-message-couldnt-be-encrypted-with = تعذّر تشفير الرسالة بـ S/MIME.
manage-smime-a-revocation-lists-path-cant-be = تتعذّر قراءة مسار قائمة إبطال: { $file }
manage-smime-isnt-a-revocation-list-pem = { $file } ليس قائمة إبطال (PEM).
manage-smime-the-signers-certificate-names-no-address = لا تذكر شهادة الموقّع أي عنوان.
manage-smime-not-signed = غير موقّعة
manage-smime-signed-by-s-mime = وقّعها { $who } (S/MIME)
manage-smime-signed-by-s-mime-with-a = وقّعها { $who } (S/MIME)، بشهادة لا تزكّيها أي جهة موثوقة

manage-smime-signed-by-s-mime-weak-key = وقّعها { $who } (S/MIME)، بمفتاح أقصر من أن يُوثق به

manage-smime-signed-by-s-mime-on-behalf = وقّعها { $who } (S/MIME)، وأرسلها نيابةً عن المرسل الظاهر

manage-smime-signed-by-s-mime-on-behalf-untrusted = وقّعها { $who } (S/MIME)، وأرسلها نيابةً عن المرسل الظاهر، بشهادة لا تزكّيها أي جهة موثوقة
manage-smime-signed-by-s-mime-who-isnt = وقّعها { $who } (S/MIME)، وهو ليس المرسل المعروض
manage-smime-signed-by-s-mime-whose-certificate = وقّعها { $who } (S/MIME)، وقد أُبطلت شهادته
manage-smime-signed-with-s-mime-by-a = موقّعة بـ S/MIME، بشهادة لا تتضمنها الرسالة: تعذّر التحقق منها
manage-smime-the-s-mime-signature-doesnt-match = توقيع S/MIME لا يطابق: ربما تغيّرت الرسالة
manage-smime-an-unknown-signer = موقّع غير معروف
manage-smime-revocation-isnt-a-valid-address = { $url } ليس عنوانًا صالحًا.
manage-smime-revocation-revocation-is-fetched-over-http-only = يُجلب الإبطال عبر HTTP فقط، وليس { $scheme }.
manage-smime-revocation-names-no-server = { $url } لا يذكر أي خادم.
manage-smime-revocation-is-on-a-local-network = { $url } على شبكة محلية.
manage-smime-revocation-the-revocation-servers-answer-is-too = رد خادم الإبطال كبير جدًا.
manage-smime-revocation-answered = ردّ { $url } بالرمز { $status }.
manage-smime-revocation-couldnt-fetch = تعذّر جلب { $url }.
manage-smime-revocation-couldnt-ask = تعذّر سؤال { $url }.
manage-smime-revocation-the-revocation-servers-answer-isnt-a = رد خادم الإبطال ليس قائمة إبطال.
manage-smime-revocation-its-certificate-names-no-revocation-list = لا تذكر شهادته أي قائمة إبطال.
manage-smime-revocation-its-revocation-list-hasnt-been-fetched = لم تُجلب قائمة إبطاله.
manage-smime-revocation-no-revocation-list-could-be-fetched = تعذّر جلب أي قائمة إبطال.
manage-smime-revocation-gave-a-list-its-issuer-didnt = أعطى { $url } قائمة لم توقّعها جهة إصدارها، أو قائمة قديمة.
manage-smime-revocation-list-doesnt-apply = أعطى { $url } قائمة لا تغطي هذه الشهادة: { $why }
manage-smime-revocation-list-unreadable = تعذّرت قراءتها
manage-smime-revocation-list-indirect = صدرت نيابة عن جهة أخرى
manage-smime-revocation-list-delta = تسرد التغييرات فقط منذ قائمة أخرى
manage-smime-revocation-list-unsupported = فيها حد لا يفهمه Picacho
manage-smime-revocation-list-for-other-certificates = هي لشهادات أخرى
manage-smime-revocation-list-only-some-reasons = أعطى { $url } قائمة بشهادات أُبطلت لبعض الأسباب فقط، ولا تذكر هذه الشهادة.
manage-smime-revocation-list-after-it-ended = أعطى { $url } قائمة صدرت بعد انتهاء الشهادة، وقد لا تذكرها.
manage-smime-revocation-the-request-couldnt-be-made = تعذّر إنشاء الطلب
manage-smime-revocation-the-answer-isnt-an-ocsp-response = الرد ليس استجابة OCSP
manage-smime-revocation-the-responder-couldnt-answer = تعذّر على المجيب الرد
manage-smime-revocation-the-answer-is-incomplete = الرد غير كامل
manage-smime-revocation-the-answer-isnt-signed-by-the = الرد غير موقّع من جهة إصدار الشهادة
manage-smime-revocation-the-answer-isnt-about-this-certificate = الرد ليس عن هذه الشهادة
manage-smime-revocation-the-answer-is-out-of-date = الرد قديم
manage-smime-revocation-answer-after-it-ended = انتهت الشهادة، والرد لا يعود إلى ذلك الوقت
manage-smime-revocation-the-responder-doesnt-know-this-certificate = لا يعرف المجيب هذه الشهادة
manage-follow-up-in-a-day = بعد يوم
manage-follow-up-in-days = بعد { $count } أيام
manage-follow-up-in-a-week = بعد أسبوع
manage-follow-up-in-two-weeks = بعد أسبوعين
manage-follow-up-tomorrow = غدًا
manage-follow-up-no-message-id = ليس لهذه الرسالة معرّف رسالة (Message-ID)، لذا لا يمكن التعرف على الردود عليها.
manage-follow-up-another-account = الرسالة تخص حسابًا آخر
manage-follow-up-choose-a-time-in-the-future = اختر وقتًا في المستقبل.
manage-follow-up-already-replied = رد { $sender } بالفعل.
manage-follow-up-not-noted = لم يُضبط تذكير لها: { $error }
manage-snooze-snoozing-needs-mail-kept-on-the = تتطلب الغفوة أن يكون البريد محفوظًا على الخادم.
manage-snooze-choose-a-time-in-the-future = اختر وقتًا في المستقبل.
manage-snooze-choose-messages-to-snooze = اختر الرسائل المراد إغفاؤها.
manage-snooze-message-belongs-to-another-account = الرسالة تخص حسابًا آخر
manage-snooze-this-message-has-no-message-id = ليس لهذه الرسالة معرّف رسالة (Message-ID)، لذا تعذّر العثور عليها مجددًا لإيقاظها.
manage-snooze-proton-didnt-keep-the-new-folder = لم يحتفظ Proton بالمجلد الجديد.
manage-snooze-the-server-didnt-keep-the-new = لم يحتفظ الخادم بالمجلد الجديد.
manage-snooze-create-the-folder = إنشاء المجلد «{ $label }»
manage-snooze-move-snoozed-mail-back = إعادة البريد الغافي
manage-status-waiting-for-your-browser = بانتظار متصفحك…
manage-status-signed-in-finishing-up = تم تسجيل الدخول. جارٍ الإنهاء…
manage-status-connecting-to-your-mailbox = جارٍ الاتصال بصندوق بريدك…
manage-status-finish-protons-check-in-the-window = أكمل تحقق Proton في النافذة التي فُتحت…
manage-status-cannot-access-saved-credentials = تتعذّر قراءة بيانات تسجيل الدخول المحفوظة
manage-status-sign-in-needs-attention = تسجيل الدخول يحتاج إلى انتباه
manage-status-proton-didnt-register-this-device-for = لم يسجّل Proton هذا الجهاز للإشعارات الفورية
manage-status-checking-mail = جارٍ التحقق من البريد
manage-status-downloading-messages = جارٍ تنزيل الرسائل
manage-status-opening-a-message = جارٍ فتح رسالة
manage-status-updating-messages = جارٍ تحديث الرسائل
manage-status-sending-mail = جارٍ إرسال البريد
manage-status-push-notifications = الإشعارات الفورية
manage-status-this-mailbox-gets-no-new-mail = لا يتلقى صندوق البريد هذا إشعارات بريد جديد حتى يقبل Proton هذا الجهاز: فمع تفعيل الإشعارات الفورية، لا تُعلن عمليات التحقق من البريد الجديد عنه. اختر «حاول مرة أخرى»، أو أوقف الإشعارات الفورية لتُعلن عمليات التحقق عن البريد الجديد مجددًا.
manage-status-your-draft-has-been-kept-check = مسودتك محفوظة. تحقق من تسجيل دخولك والمستلمين والخادم الصادر، ثم أرسل مرة أخرى.
manage-status-the-server-is-limiting-how-much = يحدّ الخادم مقدار ما يستطيع هذا الحساب تنزيله، كما يفعل Gmail بعد الاستخدام الكثيف. تتوقف عمليات التحقق والتنزيل وتُستأنف من تلقاء نفسها؛ ولا يزال البريد هنا وفتح الرسائل يعملان.
manage-status-allow-picacho-to-access-your-system = اسمح لـ Picacho باستخدام سلسلة مفاتيح النظام، ثم اختر «حاول مرة أخرى». وإذا كانت بيانات تسجيل الدخول المحفوظة مفقودة، فسجّل الدخول مرة أخرى. أُوقف التحقق مؤقتًا لصندوق البريد هذا.
manage-status-the-server-could-not-accept-your = رفض الخادم تسجيل دخولك. سجّل الدخول مرة أخرى أو حدّث كلمة مرور تطبيقك. أُوقف التحقق مؤقتًا لصندوق البريد هذا.
manage-status-check-your-connection-and-server-settings = تحقق من اتصالك وإعدادات الخادم، ثم حاول مرة أخرى. يبقى البريد هنا قابلًا للقراءة، ويستمر التحقق وفق جدول صندوق البريد هذا.
manage-status-todays-background-download-allowance = استُنفدت حصة التنزيل في الخلفية لهذا اليوم لهذا الحساب؛ وتُستأنف عند { $local }
manage-status-the-server-is-limiting-this-account = يحدّ الخادم من هذا الحساب؛ وتُستأنف المزامنة في الخلفية عند { $local }
manage-store-couldnt-copy-the-local-database = تعذّر نسخ قاعدة البيانات المحلية
manage-store-couldnt-replace-the-local-database = تعذّر استبدال قاعدة البيانات المحلية
manage-store-couldnt-open-the-local-database-again = تعذّر فتح قاعدة البيانات المحلية مرة أخرى
manage-sealed-files-couldnt-encrypt-a-file = تعذّر تشفير ملف مسودة.
manage-sealed-files-an-encrypted-file-is-damaged = ملف مشفّر لمسودة تالف وتتعذّر قراءته.
manage-sealed-files-this-file-is-encrypted-with-a-key = ملف هذه المسودة مشفّر بمفتاح قاعدة البيانات المحلية، الذي لم يعد هنا.
manage-sealed-files-some-files-couldnt-follow = تعذّر تحويل { $count ->
        [one] ملف مسودة واحد
        [two] ملفي مسودة
        [few] { $count } ملفات مسودات
        [many] { $count } ملف مسودة
       *[other] { $count } ملف مسودة
    } لتتبع تشفير قاعدة البيانات المحلية. يحتفظ Picacho بالمفتاح الذي تحتاجه وسيحاول مرة أخرى.
manage-sealed-files-couldnt-keep-track = تعذّر تتبّع تحويل ملفات المسودات
manage-store-the-server-did-not-supply-a = لم يوفّر الخادم UIDVALIDITY صالحًا
manage-store-invalid-mailbox-snapshot = لقطة صندوق بريد غير صالحة
manage-store-couldnt-compact-the-mail-cache = تعذّر ضغط ذاكرة البريد المؤقتة
manage-store-invalid-mailbox-update = تحديث صندوق بريد غير صالح
manage-store-couldnt-save-this-setting = تعذّر حفظ هذا الإعداد: { $why }
manage-store-couldnt-save-this-setting-the-cache = تعذّر حفظ هذا الإعداد: ظلّت الذاكرة المؤقتة مشغولة
manage-store-a-saved-message-source-is-damaged = مصدر رسالة محفوظة تالف
manage-store-a-saved-message-source-is-damaged-2 = مصدر رسالة محفوظة تالف: يتضخم إلى ما يتجاوز { $limit } بايتًا
manage-store-cannot-access-the-system-keychain = تتعذّر الإتاحة إلى سلسلة مفاتيح النظام
manage-store-cannot-access-the-system-keychain-2 = تتعذّر الإتاحة إلى سلسلة مفاتيح النظام: { $error }
manage-store-the-keychain-entry-is-missing-locked = إدخال سلسلة المفاتيح مفقود أو مقفل أو رُفض الوصول
manage-store-saved-credentials-could-not-be-read = تعذّرت قراءة بيانات تسجيل الدخول المحفوظة
manage-store-a-part-of-a-keychain-entry = جزء من إدخال سلسلة المفاتيح مفقود
manage-store-the-keychain-entry-is-locked-or = إدخال سلسلة المفاتيح مقفل، أو رُفض الوصول
manage-store-could-not-securely-save-to-the = تعذّر الحفظ في سلسلة مفاتيح النظام
manage-store-could-not-remove-a-keychain-entry = تعذّرت إزالة إدخال من سلسلة المفاتيح
manage-store-could-not-securely-save-credentials-to = تعذّر حفظ بيانات تسجيل الدخول في سلسلة مفاتيح النظام
manage-subscriptions-the-senders-request-to-unsubscribe-couldnt = تعذّر التحقق من طلب المرسل لإلغاء الاشتراك.
manage-subscriptions-the-senders-unsubscribe-address-isnt-valid = عنوان إلغاء الاشتراك لدى المرسل غير صالح.
manage-subscriptions-the-senders-unsubscribe-address-is-on = عنوان إلغاء الاشتراك لدى المرسل على شبكة محلية.
manage-subscriptions-the-senders-redirect-had-no-address = لم يكن في إعادة توجيه المرسل عنوان.

manage-subscriptions-the-sender-redirected-the-request-to = أعاد المرسل توجيه الطلب إلى عنوان ليس HTTPS.
manage-subscriptions-the-sender-redirected-the-request-to-2 = أعاد المرسل توجيه الطلب إلى عنوان على شبكة محلية.
manage-subscriptions-the-sender-refused-the-request = رفض المرسل الطلب ({ $status }).
manage-subscriptions-the-sender-redirected-the-request-too = أعاد المرسل توجيه الطلب مرات كثيرة جدًا.
manage-summarize-turn-on-first = فعّل الملخصات أولًا.
manage-summarize-stopped = أُوقف التلخيص.
manage-summarize-unavailable = لا شيء على هذا الجهاز يلخّص البريد بلغتك.
manage-summarize-download-first = نزّل نموذج التلخيص أولًا (الإعدادات ← الذكاء الاصطناعي المحلي ← الملخصات).
manage-summarize-empty = لم يكتب { $service } شيئًا لهذا البريد.
manage-summarize-system-failed = تعذّر على { $service } تلخيص هذا البريد.
manage-summarize-system-refused = رفض { $service } تلخيص هذا البريد.
manage-summarize-too-long = هذا البريد أطول من أن يعالجه { $service }.
manage-summarize-system-language = لا يكتب { $service } بلغتك.
manage-summarize-system-unavailable = { $service } ليس جاهزًا بعد. حاول مرة أخرى لاحقًا.
manage-summarize-system-busy = { $service } مشغول. حاول مرة أخرى بعد قليل.
manage-undo-only-moves-of-this-accounts-mail = يمكن التراجع فقط عن نقل بريد هذا الحساب.
manage-undo-move-messages-back = إعادة الرسائل
manage-vault-couldnt-move-the-unreadable-database-aside = تعذّر نقل قاعدة البيانات التي تعذّرت قراءتها جانبًا
manage-vault-couldnt-read-the-local-database = تعذّرت قراءة قاعدة البيانات المحلية
manage-vault-couldnt-read-which-keychain-entry-has = تعذّرت قراءة إدخال سلسلة المفاتيح الذي يحتوي على مفتاح قاعدة البيانات
manage-vault-picachos-local-database-is-encrypted-and = قاعدة بيانات Picacho المحلية مشفّرة، ولم تعطِ سلسلة مفاتيح النظام مفتاحها. افتح قفل سلسلة المفاتيح، أو اسمح لـ Picacho باستخدامها، وحاول مرة أخرى.
manage-vault-couldnt-save-the-database-key-in = تعذّر حفظ مفتاح قاعدة البيانات في سلسلة مفاتيح النظام
manage-vault-the-system-keychain-didnt-keep-the = لم تحتفظ سلسلة مفاتيح النظام بمفتاح قاعدة البيانات، لذا لم تُشفَّر القاعدة.
manage-vault-picachos-local-database-is-encrypted-but = قاعدة بيانات Picacho المحلية مشفّرة، لكن مفتاحها ليس في سلسلة مفاتيح النظام. وإذا أُعيد ضبط سلسلة المفاتيح، أو جاء هذا المجلد من حاسوب أو حساب آخر، فلا يمكن قراءة قاعدة البيانات.
manage-vault-picachos-local-database-couldnt-be-decrypted = تعذّر فك تشفير قاعدة بيانات Picacho المحلية بالمفتاح الموجود في سلسلة مفاتيح النظام.
manage-watch-protons-events-failed = فشلت أحداث Proton
manage-watch-jmaps-events-failed = فشلت أحداث JMAP
manage-watch-idle-failed = فشل IDLE
manage-widgets-details-hidden = التفاصيل مخفية
manage-widgets-account-number = الحساب { $number }
manage-widgets-workspace-number = مساحة العمل { $number }
manage-widgets-event = حدث
manage-widgets-package = طرد
manage-widgets-refund = استرداد
manage-widgets-purchase = شراء

manage-widgets-trip = رحلة

manage-widgets-no-title = (بلا عنوان)
manage-widgets-picacho-open-to-sign-in = Picacho — افتحه لتسجيل الدخول
manage-widgets-picacho-all-caught-up = Picacho — لا جديد
manage-widgets-picacho-unread-messages = Picacho — { $count ->
        [one] رسالة غير مقروءة واحدة
        [two] رسالتان غير مقروءتين
        [few] { $count } رسائل غير مقروءة
        [many] { $count } رسالة غير مقروءة
       *[other] { $count } رسالة غير مقروءة
    }
manage-widgets-unknown = (غير معروف)
manage-widgets-no-subject = (بلا موضوع)
manage-widgets-upcoming = القادم:
manage-widgets-workspace = مساحة العمل: { $name }
manage-gmail-this-message-isnt-from-this-gmail = هذه الرسالة ليست من هذا الحساب.
manage-gmail-gmail-doesnt-move-mail-to = لا يمكن نقل البريد إلى { $label } هنا.
manage-gmail-a-draft-at-gmail-is-too-large = مسودة على الخادم أكبر من أن تُفتح هنا.
manage-connection-this-isnt-available-for-accounts = هذا غير متاح لحسابات { $service } التي تستخدم واجهة { $service } البرمجية الخاصة به بدلًا من IMAP.
manage-api-filters-cant-do-this = لا تستطيع عوامل تصفية { $service } فعل هذا: { $what }.
manage-calendar-exchange-always-sends-invitations = يرسل Exchange دائمًا الدعوات للأحداث ذات الضيوف بنفسه.
manage-calendar-not-an-exchange-calendar = ليس تقويم Exchange.
manage-calendar-only-accounts-that-use-microsoft = حسابات Outlook التي تستخدم Microsoft Graph وحدها تحتفظ بتقويمات Exchange هنا.
manage-contacts-only-accounts-that-use-microsoft = حسابات Outlook التي تستخدم Microsoft Graph وحدها تحتفظ بجهات اتصال Exchange هنا.
manage-contacts-exchange-contacts-have-one-address-book = تُحفظ جهات اتصال Exchange في دفتر عناوين واحد هنا.
manage-contacts-contacts = جهات الاتصال
manage-contacts-on-this-computer = على هذا الجهاز
manage-backend-it-went-as-inline-pgp = أُرسلت بصيغة PGP المضمّنة، وكل ملف محمي على حدة: فلا يستطيع Microsoft 365 قبول بريد موقّع أو مشفّر بهذا الحجم كاملًا.
manage-model-the-exchange-address-must-start-with = يجب أن يبدأ عنوان Exchange (EWS) بـ https://.
manage-calendar-only-exchange-accounts = حسابات Exchange وحدها تحتفظ بالتقويمات وجهات الاتصال هنا بهذه الطريقة.
manage-calendar-not-a-google-calendar = ذلك ليس أحد تقويمات Google الخاصة بك.
manage-calendar-not-a-proton-calendar = ذلك ليس أحد تقويمات Proton الخاصة بك.
manage-calendar-only-google-accounts = حسابات Google المسجّل الدخول إليها عبر Google وحدها تحتفظ بالتقويمات وجهات الاتصال هنا بهذه الطريقة.
manage-calendar-only-proton-accounts = حسابات Proton المسجّل الدخول إليها دون Bridge وحدها تحتفظ بالتقويمات وجهات الاتصال هنا بهذه الطريقة.
manage-calendar-proton-calendar-doesnt-send-invitations = لا ترسل خوادم Proton الدعوات: يرسلها Picacho بالبريد من عنوان التقويم، كما تفعل تطبيقات Proton نفسها.
manage-calendar-proton-keeps-the-series-answer = لا يحتوي تقويم Proton الخاص بك على هذا التكرار؛ وعند المنظِّم الرد الذي أرسلته.
manage-calendar-subscribed-calendars-are-read-only = التقويم المشترَك فيه للقراءة فقط: أحداثه ملك ناشره.
manage-calendar-this-calendar-cant-say-when-people = لا يستطيع هذا التقويم تحديد متى يكون الأشخاص مشغولين.
manage-calendar-this-calendar-is-no-longer-on = لم يعد هذا التقويم موجودًا؛ اقرأ تقويماتك مرة أخرى.
manage-pim-sources-couldnt-read = تعذّرت قراءة { $source }
manage-organize-text = النص
manage-organize-header = الترويسة
manage-organize-mailing-list = القائمة البريدية
manage-organize-size-kb = الحجم (كيلوبايت)
manage-organize-attachments = المرفقات
manage-organize-category = الفئة
manage-organize-op-contains = يحتوي على
manage-organize-op-is = يساوي
manage-organize-op-starts-with = يبدأ بـ
manage-organize-op-ends-with = ينتهي بـ
manage-organize-op-matches-pattern = يطابق النمط
manage-organize-op-over = أكبر من
manage-organize-op-under = أصغر من
manage-organize-condition = { $field } { $op } «{ $value }»
manage-organize-condition-not = ليس { $field } { $op } «{ $value }»
manage-organize-has-attachments = له مرفقات
manage-organize-has-no-attachments = ليس له مرفقات
manage-organize-and = و
manage-organize-or = أو
manage-organize-rule = عندما { $conditions } ← { $actions }
manage-organize-dont-notify = عدم الإشعار
manage-organize-each-condition-needs-a-value = اكتب ما يبحث عنه الشرط
manage-organize-name-the-header = سمِّ الترويسة التي ينظر فيها الشرط، مثل X-Mailer
manage-organize-enter-a-size-in-kilobytes = أدخل حجمًا بالكيلوبايت، مثل 500
manage-organize-choose-a-category = اختر فئة
manage-organize-the-pattern-isnt-valid = النمط ليس تعبيرًا نمطيًا صالحًا
manage-organize-name-the-folder-or-label = اكتب اسم المجلد أو التصنيف
manage-organize-add-a-condition = أضف شرطًا إلى القاعدة
manage-organize-add-an-action = أضف إجراءً إلى القاعدة
manage-organize-a-rule-moves-mail-once = يمكن للقاعدة نقل البريد إلى مكان واحد فقط
manage-organize-forward-to = إعادة توجيه إلى { $to }
manage-organize-redirect-to = تمرير إلى { $to }
manage-organize-auto-reply = الرد بـ «{ $template }»
manage-organize-copy-to = نسخ إلى «{ $folder }»
manage-organize-delete-forever = حذف نهائي
manage-organize-play-sound = تشغيل «{ $sound }»
manage-organize-run-command = تشغيل «{ $command }»
manage-organize-choose-a-template = اختر القالب المراد الرد به
manage-organize-commands-arent-run-here = لا تستطيع القواعد تشغيل أوامر على هذا الجهاز
manage-organize-the-command-isnt-valid = الأمر غير مكتمل: تحقق من علامات اقتباسه
manage-organize-type-valid-addresses = اكتب العناوين المراد الإرسال إليها، مفصولة بفواصل
manage-organize-too-many-addresses = ترسل القاعدة إلى 10 عناوين على الأكثر
manage-organize-not-after-sending = بعد الإرسال، لا يمكن للقاعدة أن ترد، أو تستخدم «البريد العشوائي» أو «عدم الإشعار»، أو تنظر في الفئات
manage-organize-rule-sent = بعد الإرسال، عندما { $conditions } ← { $actions }
manage-composing-image-size-actual = الحجم الفعلي
manage-composing-image-size-large = كبير (2048 بكسل)
manage-composing-image-size-medium = متوسط (1280 بكسل)
manage-composing-image-size-small = صغير (640 بكسل)
manage-merge-too-many-rows = في جدول البيانات أكثر من { $max } صف.
manage-merge-the-file-is-empty = الملف فارغ.
manage-merge-no-rows-below-the-headings = ليس في الملف صفوف أسفل عناوينه.
manage-merge-too-large = الملف أكبر من أن يُستخدم في دمج البريد.
manage-outgoing-cloud-couldnt-share = تعذّرت مشاركة { $name } كرابط
manage-outgoing-cloud-full = التخزين السحابي ممتلئ.
manage-outgoing-cloud-no-link = لم يعطِ التخزين السحابي رابطًا للملف.
manage-outgoing-cloud-not-set-up = التخزين السحابي غير مُعدّ.
manage-outgoing-cloud-server-answered = ردّ التخزين السحابي بالخطأ { $status }.
manage-outgoing-cloud-sign-in-failed = لم يقبل التخزين السحابي اسم المستخدم وكلمة المرور.
manage-outgoing-cloud-the-address-isnt-valid = عنوان التخزين السحابي غير صالح.
manage-backend-shared-as-links = { $count ->
        [one] شُورك { $names } كرابط.
        [two] شُورك { $names } كرابطين.
       *[other] شُورك { $names } كروابط.
    }
manage-outgoing-cloud-server-said = قال التخزين السحابي: { $message }
manage-outgoing-cloud-sign-in-again = لم يقبل التخزين تسجيل دخول الحساب: اربطه مرة أخرى من الإعدادات ← الكتابة ← المرفقات الكبيرة.
manage-outgoing-cloud-account-gone = أُزيل الحساب الذي تذهب إلى تخزينه المرفقات الكبيرة. اختر حسابًا آخر في الإعدادات ← الكتابة.
manage-outgoing-cloud-not-this-account = لا يستطيع هذا الحساب مشاركة الملفات بهذه الطريقة.
manage-merge-interrupted = توقف Picacho أثناء إرسالها؛ وقد لا تكون أُرسلت
manage-system-search-isnt-allowed = لا يمكن أن يذهب البريد إلى بحث النظام ما دام مخفيًا خارج Picacho أو قاعدة البيانات المحلية مشفّرة.
manage-system-search-stopped = توقفت إضافة البريد إلى بحث النظام بشكل غير متوقع. وستُعاد المحاولة قريبًا.
manage-system-search-no-subject = (بلا موضوع)
manage-system-search-no-folder = لا يوجد مجلد لملفات بحث Windows.
manage-system-search-windows-search-off = بحث Windows لا يعمل على هذا الجهاز، لذا لا يمكن العثور على هذه الرسائل منه بعد. فعّل خدمة بحث Windows، أو أضف «{ $path }» في خيارات الفهرسة.
manage-system-search-windows-search-denied = لم يسمح بحث Windows لـ Picacho بإضافة مجلده. أضف «{ $path }» في خيارات الفهرسة.
manage-system-search-windows-search-failed = تعذّر على بحث Windows إضافة مجلد Picacho ({ $e }). أضف «{ $path }» في خيارات الفهرسة.
manage-system-search-couldnt-make-folder = تعذّر إنشاء المجلد «{ $path }»
manage-system-search-couldnt-remove-folder = تعذّرت إزالة المجلد «{ $path }»
manage-system-search-spotlight-unavailable = Spotlight غير متاح لـ Picacho هنا. افتح Picacho من حزمة تطبيقه.
manage-system-search-spotlight-said = قال Spotlight: { $e }
manage-system-search-spotlight-didnt-answer = لم يردّ Spotlight.
manage-system-search-android-said = قال بحث Android: { $e }
manage-system-search-android-didnt-answer = لم يردّ بحث Android.
manage-system-search-android-full = { $count ->
        [one] لم تكن في بحث Android مساحة لرسالة واحدة. يُحتفظ بأحدث بريد.
        [two] لم تكن في بحث Android مساحة لرسالتين. يُحتفظ بأحدث بريد.
        [few] لم تكن في بحث Android مساحة لـ { $count } رسائل. يُحتفظ بأحدث بريد.
        [many] لم تكن في بحث Android مساحة لـ { $count } رسالة. يُحتفظ بأحدث بريد.
       *[other] لم تكن في بحث Android مساحة لـ { $count } رسالة. يُحتفظ بأحدث بريد.
    }
manage-system-search-from-on = { $from } · { $date }
manage-system-search-no-session-bus = لا يستطيع بحث سطح المكتب الوصول إلى Picacho: { $e }
manage-connection-this-folder-is-kept-on = هذا المجلد محفوظ على خادم آخر ({ $host }).
manage-jmap-push-no-such-account = لا يوجد حساب JMAP كهذا للإشعارات الفورية.
manage-unified-push-description = بريد جديد في Picacho
manage-extras-this-server-keeps-no-folder-notes = لا يحتفظ هذا الخادم بملاحظات على المجلدات.
manage-extras-this-server-doesnt-run-filters-for = لا يشغّل هذا الخادم عوامل تصفية للمجلدات.
manage-extras-this-server-cant-keep-searches = لا يستطيع هذا الخادم حفظ عمليات البحث.
manage-extras-this-server-cant-send-decoded-parts = لا يستطيع هذا الخادم إرسال أجزاء مفكوكة الترميز بالعنوان.
manage-extras-relayed-mail-goes-to-an-imap = يذهب البريد المرحَّل إلى وارد حساب IMAP.
manage-calendar-only-caldav-servers-keep-working-hours = خوادم تقويم CalDAV وحدها تحتفظ بساعات العمل هنا.
manage-calendar-this-calendar-isnt-shared-from-here = لا يُشارَك هذا التقويم من هنا: فقط تقويمات CalDAV وJMAP وGoogle وMicrosoft 365 وExchange الخاصة بك تُشارَك.
manage-calendar-not-someone-to-share-with = ذلك ليس شخصًا يُشارَك معه.
manage-contacts-these-address-books-arent-shared-from-here = لا تُشارَك دفاتر العناوين هذه من هنا: فقط دفاتر CardDAV وJMAP وExchange وGoogle Workspace تُشارَك.
manage-contacts-microsoft-365-doesnt-share-address-books = لا يتيح Microsoft 365 للتطبيقات مشاركة دفاتر العناوين؛ شاركها في Outlook.
manage-pim-sharing-thats-too-long-to-search-for = ذلك أطول من أن يُبحث عنه.
manage-pim-sharing-google-delegates-contacts-whole = تشارك Google جهات الاتصال للقراءة والكتابة فقط: يقرأ المفوَّض كلها ويغيّرها.
manage-pim-sharing-not-an-exchange-address-book = ذلك ليس أحد دفاتر عناوين صندوق البريد.
manage-contacts-a-directory-is-read-only = الدليل للقراءة فقط: لا يمكن إنشاء دفاتر عناوينه أو إعادة تسميتها أو حذفها هنا.
manage-contacts-directory = الدليل
manage-contacts-no-directory-is-set-up = لم يُعدّ أي دليل لجهات الاتصال هذه.
manage-redirect-type-valid-addresses = اكتب العناوين المراد التمرير إليها، مفصولة بفواصل
manage-redirect-isnt-a-valid-address = «{ $address }» ليس عنوانًا صالحًا
manage-redirect-too-many-addresses = يمكن تمرير الرسالة إلى { $count } عناوين على الأكثر
manage-redirect-not-a-message = تعذّرت قراءة مصدر هذه الرسالة، لذا لا يمكن تمريرها
manage-redirect-cant-redirect-a-draft = لا يمكن تمرير مسودة: افتحها وأرسلها بدلًا من ذلك
manage-offline-the-folder-got-new-mail = وصل بريد إلى { $folder } بعد حذفه دون اتصال، لذا لم يُحذف
manage-offline-too-many-changes-are-waiting = تغييرات كثيرة جدًا أُجريت دون اتصال بانتظار الاتصال: اتصل لإرسالها أولًا
manage-offline-making-the-folder = جارٍ إنشاء المجلد { $folder }
manage-offline-renaming-the-folder = جارٍ إعادة تسمية المجلد { $folder } إلى { $name }
manage-offline-moving-the-folder = جارٍ نقل المجلد { $folder }
manage-offline-subscribing-to-the-folder = { $subscribed ->
        [yes] جارٍ الاشتراك في المجلد { $folder }
       *[other] جارٍ إلغاء الاشتراك في المجلد { $folder }
    }
manage-offline-deleting-the-folder = جارٍ حذف المجلد { $folder }
manage-offline-deleting-messages = { $count ->
        [one] جارٍ حذف رسالة نهائيًا
        [two] جارٍ حذف رسالتين نهائيًا
        [few] جارٍ حذف { $count } رسائل نهائيًا
        [many] جارٍ حذف { $count } رسالة نهائيًا
       *[other] جارٍ حذف { $count } رسالة نهائيًا
    }
manage-offline-saving-the-filters = جارٍ حفظ عوامل التصفية
manage-offline-saving = { $kind ->
        [task] جارٍ حفظ المهمة { $title }
        [event] جارٍ حفظ الحدث { $title }
       *[other] جارٍ حفظ جهة الاتصال { $title }
    }
manage-offline-deleting = { $kind ->
        [task] جارٍ حذف المهمة { $title }
        [event] جارٍ حذف الحدث { $title }
       *[other] جارٍ حذف جهة الاتصال { $title }
    }
manage-offline-couldnt = لم ينجح { $what } (المُنفَّذ دون اتصال): { $error }
manage-offline-a-change-made-offline-wasnt-made = لم يُنفَّذ تغيير أُجري دون اتصال
manage-offline-this-change-isnt-for-this-account = لا يمكن إجراء هذا التغيير هنا
manage-offline-the-server-is-another-now = أُجري لخادم غير الخادم المُعدّ الآن
manage-cloud-file-changed = تغيّر الملف أثناء رفعه.
manage-cloud-clock-wrong = رفض التخزين الطلب لأن ساعة هذا الجهاز خاطئة.
manage-cloud-too-many-requests = يتلقى التخزين طلبات كثيرة جدًا؛ حاول مرة أخرى بعد بضع دقائق.
manage-cloud-s3-needs-bucket = أدخل اسم الحاوية.
manage-cloud-s3-bucket-isnt-valid = اسم الحاوية غير صالح.
manage-cloud-s3-region-isnt-valid = المنطقة غير صالحة: هي أحرف وأرقام وشرطات، مثل eu-west-1.
manage-cloud-s3-key-refused = لم يقبل التخزين معرّف مفتاح الوصول ومفتاح الوصول السري.
manage-cloud-s3-access-denied = لا يُسمح لمفتاح الوصول بوضع ملفات في هذه الحاوية.
manage-cloud-s3-no-bucket = لا توجد حاوية باسم { $bucket } هناك.
manage-cloud-s3-wrong-region = الحاوية في منطقة أخرى: اضبط منطقتها في الإعدادات ← الكتابة.
manage-cloud-s3-wrong-region-named = الحاوية في المنطقة { $region }: اضبطها في الإعدادات ← الكتابة.
manage-cloud-s3-no-upload = لم يقبل التخزين رفع ملف كبير.
manage-cloud-dropbox-no-token = لم يمنح Dropbox صلاحية الوصول إلى Picacho.
manage-cloud-dropbox-connect-again = لم يعد Dropbox يمنح Picacho صلاحية الوصول: اربطه مرة أخرى من الإعدادات ← الكتابة ← المرفقات الكبيرة.
manage-cloud-icloud-only-on-apple = لا يمكن استخدام iCloud Drive إلا على Mac أو iPhone أو iPad.
manage-cloud-icloud-not-available-ios = iCloud Drive غير متاح: سجّل الدخول إلى iCloud وفعّل iCloud Drive في الإعدادات.
manage-cloud-icloud-not-entitled = هذا الإصدار من Picacho غير موقّع بحاوية iCloud الخاصة به، لذا لا يستطيع استخدام iCloud Drive.
manage-cloud-icloud-not-available = iCloud Drive غير متاح: سجّل الدخول إلى iCloud وفعّل iCloud Drive في إعدادات النظام.
manage-cloud-icloud-upload-failed = تعذّر على iCloud رفع الملف: { $reason }
manage-cloud-icloud-upload-slow = يستغرق iCloud وقتًا طويلًا في رفع الملف.
manage-cloud-icloud-no-link = لم ينشئ iCloud رابطًا للملف: { $reason }
manage-cloud-proton-drive-upload-failed = لم يقبل Proton Drive الملف

# src/manage/vault_keys.rs: the database key wrapped by security keys.

manage-vault-keys-the-local-database-is-locked-with = قاعدة بيانات Picacho المحلية مقفلة بمفتاح أمان. وصّل مفتاحًا أُعدّ لها والمسه.

manage-vault-keys-the-keychain-kept-its-copy = احتفظت سلسلة مفاتيح النظام بنسختها من مفتاح قاعدة البيانات، لذا لا يحميه مفتاح الأمان وحده بعد. حاول مرة أخرى.

manage-vault-keys-the-file-is-damaged = الملف الذي يحوي مفتاح قاعدة البيانات المحمي بمفاتيح الأمان (mail.sqlite3.securitykeys) تالف.

manage-vault-keys-at-most = يمكن إعداد { $most } مفاتيح أمان على الأكثر.

manage-vault-keys-already-set-up = مفتاح الأمان هذا مُعدّ بالفعل.

manage-vault-keys-couldnt-wrap = تعذّر تشفير مفتاح قاعدة البيانات بمفتاح الأمان.

manage-vault-keys-didnt-unwrap = لم يُعطِ مفتاح الأمان هذا السرّ الذي أعطاه عند إعداده (هل أُعيد ضبطه، أو أُضيف رقم PIN أو أُزيل؟). استخدم مفتاحًا آخر مُعدًّا لـ Picacho.

manage-vault-keys-couldnt-read = تعذّرت قراءة مفاتيح الأمان التي تحفظ مفتاح قاعدة البيانات.

manage-vault-keys-couldnt-save = تعذّر حفظ مفتاح قاعدة البيانات المحمي بمفتاح الأمان.

manage-vault-keys-couldnt-remove = تعذّرت إزالة مفتاح قاعدة البيانات المحمي بمفاتيح الأمان.

manage-vault-keys-encrypt-first = شفّر قاعدة البيانات المحلية أولًا.

manage-vault-keys-changed-meanwhile = تغيّرت مفاتيح الأمان أثناء إعداد هذا المفتاح. حاول مرة أخرى.

manage-automation-too-many-settings = عدد المجلدات المحجوبة عن البرامج أكبر من أن يُحفظ. احجب عنها بدلًا من ذلك مجلدًا موجودة فيه.

manage-compose-assist-turn-on-first = فعّل المساعدة في الكتابة أولًا.

manage-compose-assist-unavailable = لا شيء على هذا الجهاز يساعد في الكتابة بهذه اللغة.

manage-compose-assist-download-first = نزّل نموذج الكتابة أولًا (الإعدادات ← الذكاء الاصطناعي المحلي ← المساعدة في الكتابة).

manage-compose-assist-nothing-written = اكتب شيئًا أولًا، أو حدّد النص المراد العمل عليه.

manage-compose-assist-no-message = لا توجد رسالة لاقتراح ردود عليها.

manage-compose-assist-too-long = هذا النص أطول من أن يُعالج دفعة واحدة. حدّد جزءًا منه وحاول مرة أخرى.

manage-compose-assist-empty = لم يكتب { $service } شيئًا صالحًا للاستخدام.

manage-compose-assist-system-failed = تعذّرت مساعدة { $service } في هذا النص.

manage-compose-assist-system-refused = رفض { $service } المساعدة في هذا النص.

manage-compose-assist-system-too-long = هذا النص أطول مما يقبله { $service }. حدّد جزءًا منه وحاول مرة أخرى.

manage-organize-run-extension = إرسال إلى الامتداد «{ $extension }»

manage-organize-choose-an-extension = اختر الامتداد الذي سيُرسل إليه

manage-outgoing-cloud-not-allowed = لا تسمح مؤسستك بهذا التخزين السحابي.

manage-delegation-send-as-denied = لا يحق لـ { $account } الإرسال باسم { $mailbox }. اطلب من مسؤوله إذن «الإرسال باسم» على صندوق البريد هذا، أو اختر له «الإرسال نيابةً عن» في الإعدادات إن كان هذا ما مُنح.

manage-delegation-on-behalf-denied = لا يحق لـ { $account } الإرسال نيابةً عن { $mailbox }. اطلب من مسؤوله إذن «الإرسال نيابةً عن» على صندوق البريد هذا، أو اختر له «الإرسال باسم» في الإعدادات إن كان هذا ما مُنح.

manage-delegation-send-as-caption = صندوق بريد مشترك · يُرسل باسمه عبر { $email }

manage-delegation-on-behalf-caption = مفوَّض · { $name } نيابةً عنه

manage-delegation-on-behalf-line = { $name } نيابةً عن { $mailbox }

manage-headless-drafts-couldnt-attach = تعذّر إرفاق «{ $name }» بالمسودة.

manage-compose-assist-strayed = كتب { $service } شيئًا غير ما طُلب منه. حاول مرة أخرى.

manage-delegation-copy-not-allowed = نسخة هذه الرسالة موجودة في المرسلة الخاصة بك: لم تسمح Microsoft بعد لـ Picacho بحفظ نسخ في المرسلة الخاصة بـ { $mailbox }. احفظ ذلك العنوان مرة أخرى في الإعدادات للسماح بذلك.

manage-delegation-copy-unreachable = نسخة هذه الرسالة موجودة في المرسلة الخاصة بك: لا يستطيع حسابك فتح المرسلة الخاصة بـ { $mailbox }. يمكن لمسؤوله منحك حق الوصول إلى ذلك الصندوق.
manage-activesync-not-offered = لا يستطيع Exchange ActiveSync فعل ذلك.
manage-activesync-cant-hold = لا يستطيع Exchange ActiveSync الاحتفاظ برسالة لإرسالها لاحقًا.

manage-delegation-copy-access-declined = لم تمنح Microsoft تطبيق Picacho حق الإرسال من الصناديق المشتركة، لذلك لا يمكن حفظ نسخها في المرسلة الخاصة بها.

manage-delegation-no-shared-list = حسابات Exchange وحدها يمكنها سرد الصناديق المشتركة التي يمكنك فتحها.

manage-subaddress-refused = رفض خادم البريد الصادر الإرسال من العنوان بعلامة + { $address }.

manage-calendar-proton-first-list = المهام
manage-calendar-proton-tasks-waiting = لم تصل تغييرات المهام التي أُجريت هنا إلى Proton Drive بعد. حاول مجددًا عندما يمكن الوصول إليه.
manage-calendar-proton-tasks-turned-off = فعّل المهام لحساب Proton هذا في الإعدادات ← التقويم أولًا.
manage-calendar-proton-task-too-large = المهمة أكبر من أن تُحفظ في Proton Drive.

manage-dav-server-policy = لا تسمح مؤسستك للتطبيقات بالاتصال بـ Picacho.
manage-dav-server-security-keys = غير متاح ما دامت قاعدة البيانات لا تُفتح إلا بمفتاح أمان.
manage-dav-server-port = اختر منفذًا من 1024 إلى 65535.
manage-dav-server-no-such-collection = هذا التقويم أو دفتر العناوين غير متاح للتطبيقات.
manage-dav-server-app-name = سمِّ التطبيق (سطر واحد، 64 حرفًا على الأكثر).
manage-dav-server-off = فعّل اتصال التطبيقات أولًا.
manage-dav-server-too-many-apps = يعطي Picacho كلمات مرور لـ 32 تطبيقًا على الأكثر. ألغِ واحدة أولًا.
manage-dav-server-wrong-kind = لا تقبل هذه المجموعة هذا العنصر.
manage-dav-server-read-only = يمكن لهذا التطبيق القراءة فقط.
manage-dav-server-uid-elsewhere = يوجد عنصر بهذا المعرّف UID باسم آخر.
manage-dav-server-locked = Picacho مقفل. افتح قفله لتتمكن التطبيقات من الاتصال.
manage-dav-server-port-taken = لا يمكن للتطبيقات الاتصال: تعذّر استخدام المنفذ ({ $error }). اختر منفذًا آخر أدناه.
manage-dav-server-no-such-app = أُلغي هذا التطبيق.
manage-dav-server-not-made = تعذّر العثور على التقويم أو دفتر العناوين الجديد بعد إنشائه.
manage-android-bridge-off = فعّل العرض في تطبيقات هذا الهاتف أولًا.
manage-android-bridge-wrong-app = لا يمكن لهذا التطبيق عرض هذه المجموعة.
manage-android-bridge-on-this-phone = على هذا الهاتف
manage-android-bridge-policy = لا تسمح مؤسستك بذلك.
manage-ios-bridge-off = فعّل العرض في تطبيقات هذا الـ iPhone أولًا.
manage-ios-bridge-unavailable = لا يسمح iOS بذلك الآن.
manage-pim-move-wrong-kind = اختر مجموعة من النوع نفسه.
manage-pim-move-read-only = هذه المجموعة للقراءة فقط.

manage-model-tuta-password = كلمة مرور Tuta
manage-model-picacho-signs-in-to-tuta = يسجّل Picacho الدخول إلى Tuta مباشرة. يُفك تشفير البريد على هذا الجهاز.
manage-backend-sign-in-to-tuta-with-its = سجّل الدخول إلى Tuta بخطواته الخاصة.
manage-tuta-the-folder-no-longer-exists-at = لم يعد المجلد «{ $name }» موجودًا في Tuta.
manage-tuta-enter-your-tuta-password = أدخل كلمة مرور Tuta.
manage-tuta-that-tuta-account-doesnt-have = ليس في حساب Tuta ذاك { $email }. سجّل الدخول إلى الحساب الذي ينتمي إليه.
manage-tuta-this-message-isnt-from-tuta = هذه الرسالة ليست من Tuta.

manage-reply-file-unreadable = تعذّرت قراءة { $name }.
manage-tuta-tuta-doesnt-move-mail-to = لا تنقل Tuta البريد إلى { $label }.
manage-tuta-a-draft-at-tuta-is-too = مسودة عند Tuta أكبر من أن تُفتح هنا.

manage-calendar-tuta-doesnt-send-invitations = لا ترسل خوادم Tuta الدعوات: يرسلها Picacho من عنوان Tuta الخاص بك.
manage-calendar-not-a-tuta-calendar = هذا ليس تقويم Tuta.
manage-contacts-only-tuta-accounts = حسابات Tuta وحدها تحفظ التقاويم وجهات الاتصال هنا بهذه الطريقة.

manage-calendar-tuta-shares-to-read-or-change = تشارك Tuta التقاويم للقراءة أو للتعديل، لا لأوقات الانشغال وحدها.
manage-mail-move-stopped = توقّف.
manage-mail-move-already-running = هذا النقل قيد التشغيل بالفعل.
manage-mail-move-account-gone = حُذف أحد حسابَي هذا النقل.
manage-mail-move-source-unsupported = لا يمكن نقل البريد من هذا النوع من الحسابات.
manage-mail-move-destination-keeps-nothing = يحفظ هذا الحساب البريد على هذا الجهاز لا على خادم.
manage-mail-move-originals-stay = قد يُسقط { $service } أجزاء من الرسالة، لذا لا يمكن إزالة الرسائل الأصلية. انسخ البريد بدلًا من ذلك.
manage-mail-move-no-folders = اختر مجلدًا واحدًا على الأقل.
manage-mail-move-under-way = لم ينتهِ نقلٌ من هذا الحساب. استأنفه أو انسَه أولًا.
manage-mail-move-nothing-kept = لا يوجد نقل لاستئنافه.
manage-mail-move-filters-unsupported = أحد هذين الحسابين ليس لديه عوامل تصفية على الخادم.
manage-mail-move-filters-by-hand = عوامل تصفية الحساب الجديد مكتوبة يدويًا. أضف هذه القواعد هناك بنفسك.
manage-mail-move-filters-other-app = يشغّل الحساب الجديد عوامل تصفية تطبيق آخر. تولَّ أمرها أولًا من إعدادات عوامل التصفية فيه.
manage-mail-move-filters-failed = عوامل التصفية: { $error }

manage-backend-subscribe = تغيير الاشتراك في «{ $label }»

manage-calendar-only-a-jmap-calendar-server = خادم تقويم JMAP وحده يحتفظ بعناوين الدعوات.

manage-calendar-edits-this-is-the-only-place-its-in = هذا هو المكان الوحيد الموجود فيه. احذفه بدلًا من ذلك.

manage-calendar-edits-that-address-book-is-no-longer-here = لم يعد دفتر العناوين هذا هنا. أعد قراءة جهات اتصالك.

manage-calendar-edits-that-calendar-cant-take-tasks = لا يمكن لهذا التقويم استقبال المهام.

manage-calendar-edits-this-contact-is-no-longer-here = لم تعد جهة الاتصال هذه هنا.

manage-calendar-edits-this-note-is-no-longer-here = لم تعد هذه الملاحظة هنا.

manage-calendar-edits-this-server-cant-show-one-contact = لا يستطيع هذا الخادم عرض جهة اتصال واحدة في عدة دفاتر عناوين.

manage-calendar-edits-this-cant-be-copied-here = لا يمكن نسخ هذا قبل حفظه على خادمه.

manage-imip-no-task = لا تحتوي هذه الرسالة على مهمة.

manage-imip-task-cancelled = أُلغيت هذه المهمة.

manage-imip-task-not-in-list = هذه المهمة ليست في قائمة مهامك.
manage-imip-task-not-yours = لست منظِّم هذه المهمة.

manage-imip-answer-sent-task-not-changed = أُرسل الرد، لكن قائمة المهام لم تتغير: { $error }

manage-imip-no-note = لا تحتوي هذه الرسالة على ملاحظة.

manage-imip-note-cancelled = سُحبت هذه الملاحظة.

manage-imip-note-not-kept = هذه الملاحظة ليست في ملاحظاتك.

manage-imip-no-free-busy = لا تطلب هذه الرسالة أوقات الفراغ والانشغال.

manage-imip-free-busy-not-from-asker = هذا الطلب من { $from } وليس من { $email }، لذا لم تُرسل أي أوقات.

manage-calendar-tuta-was-updated = حدّث المنظِّم { $event }.

manage-detach-tuta-copy-not-filed-yet = لا يزال Tuta يضيف النسخة بدون مرفقات، لذا بقيت الأصلية. احذفها عندما تظهر النسخة.

manage-mailbox-acl-jmap-shares-with-people = يشارك هذا الخادم المجلدات مع أشخاص في دليله، لا مع الجميع ولا بسحب الصلاحيات.

manage-mailbox-acl-no-one-by-that-name = لا أحد في دليل الخادم يحمل الاسم «{ $name }».

manage-mailbox-acl-more-than-one-by-that-name = أكثر من شخص يحمل الاسم «{ $name }». اكتب عنوانه.

manage-model-the-act-as-name-cant-contain = الاسم المراد التصرف باسمه طويل جدًا أو يحتوي على أحرف تحكم.

manage-contacts-tuta-list-unnamed = قائمة بلا اسم

manage-contacts-tuta-shares-lists = يشارك Tuta قوائم جهات الاتصال، لا جهات اتصالك. شارك قائمة جهات اتصال بدلًا من ذلك.

manage-backend-links-need-password = تحتاج الروابط إلى كلمة مرور روابط Tuta Drive الخاصة بك. أرسلها إلى المستلمين بطريقة أخرى.

manage-extras-this-server-cant-convert = لا يستطيع هذا الخادم تحويل المرفقات.

manage-extras-not-an-imap-link = هذا ليس رابطًا إلى جزء على خادم IMAP.

manage-extras-this-server-cant-revoke-links = لا يستطيع هذا الخادم إلغاء الروابط إلى بريدك.

manage-extras-this-server-doesnt-let-limits-be-set = لا يسمح هذا الخادم بضبط حدود التخزين.

manage-extras-relayed-mail-waits = { $count ->
        [zero] لا توجد رسائل مُمرَّرة محفوظة هنا
        [one] رسالة مُمرَّرة واحدة محفوظة هنا حتى يستلمها صندوق الوارد
        [two] رسالتان مُمرَّرتان محفوظتان هنا حتى يستلمهما صندوق الوارد
        [few] { $count } رسائل مُمرَّرة محفوظة هنا حتى يستلمها صندوق الوارد
        [many] { $count } رسالة مُمرَّرة محفوظة هنا حتى يستلمها صندوق الوارد
       *[other] { $count } رسالة مُمرَّرة محفوظة هنا حتى يستلمها صندوق الوارد
    }

manage-cloud-tuta-link-password-missing = تحتاج روابط Tuta Drive إلى كلمة مرور، لكن لا توجد كلمة محفوظة. عيّنها من جديد في الإعدادات ← الكتابة ← المرفقات الكبيرة.

manage-cloud-tuta-links-not-tuta-drive = لا تُشارَك المرفقات الكبيرة من Tuta Drive.

manage-calendar-drive-tasks-only = المهام في Drive مخصصة لتقاويم حساب Proton أو Tuta.

manage-calendar-tuta-tasks-waiting = لم تصل تغييرات المهام التي أجريتها هنا إلى Tuta Drive بعد. حاول مرة أخرى عندما يمكن الوصول إليه.

manage-calendar-tuta-tasks-turned-off = فعّل المهام لحساب Tuta هذا في الإعدادات ← التقويم أولًا.

manage-calendar-tuta-task-too-large = المهمة كبيرة جدًا بحيث لا يمكن حفظها في Tuta Drive.

manage-dav-server-full = لا يحتفظ Picacho بالمزيد من هذه للتطبيقات. أزل بعضها أولًا.

manage-dav-server-no-color = ليس لدفاتر العناوين لون.

manage-dav-server-no-calendars = لا يرى هذا التطبيق أي تقويم.

manage-dav-server-no-such-item = لم يعد هذا العنصر موجودًا.

manage-dav-server-cant-bind = لا يمكن وضع هذا العنصر في هذه المجموعة أيضًا.

manage-dav-server-sharing-off = لا يُسمح لهذا التطبيق بمشاركة المجموعات. فعّل المشاركة بين التطبيقات في الإعدادات ← التطبيقات المتصلة.

manage-tuta-filters-not = اختبار لا يتطابق

manage-tuta-filters-long-value = قيمة تزيد على 1000 حرف

manage-tuta-filters-header = ترويسة بلا اسم

manage-calendar-tuta-birthdays = أعياد الميلاد

manage-calendar-birthdays-read-only = تأتي أعياد الميلاد من جهات اتصالك. غيّرها هناك.

manage-calendar-proton-shares-to-read-or-change = يشارك Proton التقاويم للاطلاع أو للتغيير، وليس للفراغ/الانشغال فقط.

manage-calendar-proton-invited = { $email } (مدعو)

manage-calendar-tuta-invited = { $email } (مدعو)

manage-calendar-tuta-invitation-gone = لم تعد تلك الدعوة موجودة لدى Tuta.

manage-calendar-proton-declined = { $email } (رفض)

manage-calendar-no-public-links = التقاويم الخاصة بك في Proton وحدها لها روابط عامة.

manage-jmap-only-imap-accounts-move-to-jmap = حسابات IMAP وحدها يمكن نقلها إلى JMAP.

manage-jmap-kerberos-accounts-stay-on-imap = يبقى الحساب الذي سُجّل دخوله عبر Kerberos على IMAP.

manage-jmap-changes-made-offline-wait-for-the-imap-server = لا تزال التغييرات التي أُجريت دون اتصال بانتظار خادم IMAP. حاول مرة أخرى بعد إرسالها.

manage-jmap-the-imap-server-names-no-jmap-server = لا يحدد خادم IMAP أي خادم JMAP لصندوق البريد هذا.

manage-jmap-the-jmap-server-is-elsewhere = خادم JMAP الذي يحدده، { $host }، ليس ضمن نطاق خادم IMAP، لذا لن تُرسل كلمة مرورك إليه. أضفه كحساب JMAP إن كنت تثق به.

manage-proton-extras-proton-only = يعمل هذا فقط مع حسابات Proton المسجَّل دخولها بدون Bridge.

manage-proton-extras-no-premium = لا تتضمن باقة Proton الخاصة بك نطاقًا قصيرًا للعناوين.

manage-proton-extras-not-eo = هذا ليس رابطًا إلى رسالة Proton محمية بكلمة مرور.

manage-proton-extras-label-name = اكتب اسم وسم بدون «/».

manage-proton-extras-proton-place = هذا أحد مجلدات Proton الخاصة. لا يمكن إعادة تسميته أو حذفه.

manage-tuta-not-tuta = يعمل هذا فقط مع حسابات Tuta.

manage-tuta-domain-lookup-failed = تعذّر على Tuta البحث عن { $domain }. حاول لاحقًا.

manage-tuta-domain-not-found = لم يجد Tuta النطاق { $domain }.

manage-tuta-domain-taken = { $domain } مستخدم بالفعل مع حساب Tuta آخر.

manage-tuta-domain-verify = أضف سجل TXT هذا إلى { $domain }، ثم أضفه مرة أخرى: { $record }

manage-proton-kt-audit-failed-title = وجد Key Transparency مشكلة في مفاتيحك

manage-calendar-delegates-are-a-caldav-servers = يُعيَّن المفوَّضون على خادم CalDAV.

manage-calendar-too-many-delegators = اعرض تقاويم عدد أقل من الأشخاص أولًا.

manage-calendar-delegated-calendar-isnt-yours = ينتمي هذا التقويم إلى شخص جعلك مفوَّضًا عنه. هو وحده يستطيع تغييره.

manage-calendar-only-caldav-calendars-are-ordered = يمكن نقل تقويمات CalDAV وحدها.

manage-calendar-this-calendar-isnt-there-anymore = لم يعد هذا التقويم موجودًا.

manage-calendar-dav-shared-with-you = شارك { $who } «{ $name }» معك. اقبله في الإعدادات ← التقويم.

manage-calendar-this-calendar-keeps-no-default-reminders = لا يحتفظ خادم هذا التقويم بتذكيرات افتراضية.

manage-memos-the-server-didnt-keep-the-note = لم يحتفظ الخادم بالملاحظة.

manage-expiry-end-of-today = نهاية اليوم

manage-expiry-end-of-tomorrow = نهاية الغد

manage-expiry-end-of-the-week = نهاية الأسبوع

manage-expiry-in-a-week = بعد أسبوع

manage-expiry-in-a-month = بعد شهر
manage-reactions-not-an-emoji = يجب أن يكون التفاعل رمزًا تعبيريًا واحدًا
