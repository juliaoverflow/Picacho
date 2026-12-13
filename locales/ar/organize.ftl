# Picacho in Arabic: a community translation of locales/en/organize.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

organize-mark-read = تعليم كمقروءة
organize-star = نجمة
organize-archive = أرشفة
organize-spam = البريد العشوائي
organize-trash = المهملات
organize-move-to-folder = نقل إلى مجلد
organize-label = تصنيف
organize-text-to-look-for-as-newsletter = النص المراد البحث عنه، مثل newsletter@shop.example
organize-folder-or-label-name = اسم المجلد أو التصنيف
organize-copy-to-folder = نسخ إلى مجلد
organize-forward = إعادة توجيه
organize-redirect = تمرير كما هي
organize-reply-with-template = الرد بقالب
organize-delete-permanently = حذف نهائي
organize-play-sound = تشغيل صوت
organize-run-command = تشغيل أمر
organize-addresses-to-send-to = العناوين، مثل ana@example.com, team@example.com
organize-command-to-run = الأمر، مثل notify-send "New invoice"
organize-command-not-allowed-here = لا يعمل أمرها على هذا الجهاز حتى تسمح به
organize-allow-command = السماح بالأمر
organize-when-mail-arrives = عند وصول البريد
organize-after-sending = بعد الإرسال
organize-no-templates-yet = اكتب قالبًا في الإعدادات ← الكتابة أولًا، ثم اخترْه هنا.
organize-forward-caption = يُرسل من الحساب كإعادة توجيه، مع نصه ومرفقاته. يبقى البريد المشفّر مشفّرًا، أو لا يُعاد توجيهه.
organize-redirect-caption = يُمرَّر دون تغيير، كأنه سُلّم إليهم. وحيث يرسل الحساب عبر واجهة مزوّده البرمجية (Gmail أو Outlook أو Exchange أو Proton أو JMAP)، يُعاد توجيهه كمرفق بدلًا من ذلك.
organize-reply-caption = يتلقاه كل مرسل مرة واحدة في الأسبوع على الأكثر. ولا تتلقاه القوائم البريدية والبريد الآلي وعناوين عدم الرد أبدًا.
organize-delete-caption = يُحذف نهائيًا، ولا يُنقل إلى المهملات. يحذف Gmail من المهملات فقط، لذا يذهب هناك إلى المهملات.
organize-command-caption = يعمل دون صَدَفة (shell). مصدر الرسالة على مُدخله، وPICACHO_FROM وPICACHO_TO وPICACHO_SUBJECT وPICACHO_MESSAGE_ID وPICACHO_DATE وPICACHO_ACCOUNT وPICACHO_DIRECTION في بيئته. ويُوقَف بعد دقيقة.
organize-copy-caption = تُوضع نسخة في المجلد؛ وتبقى الرسالة حيث هي.
organize-address-or-domain-to-block = العنوان أو @النطاق المراد حظره
organize-already-in-all-mail = موجودة بالفعل في «كل البريد»
organize-started-in-drafts = { $n ->
        [one] بُدئت مسودة واحدة في المسودات
        [two] بُدئت مسودتان في المسودات
        [few] بُدئت { $n } مسودات في المسودات
        [many] بُدئت { $n } مسودة في المسودات
       *[other] بُدئت { $n } مسودة في المسودات
    }
organize-moving-to = { $n ->
        [one] جارٍ نقل رسالة واحدة إلى { $name }…
        [two] جارٍ نقل رسالتين إلى { $name }…
        [few] جارٍ نقل { $n } رسائل إلى { $name }…
        [many] جارٍ نقل { $n } رسالة إلى { $name }…
       *[other] جارٍ نقل { $n } رسالة إلى { $name }…
    }
organize-unpin = إلغاء التثبيت
organize-pin-to-top = تثبيت في الأعلى
organize-unmute-conversation = إلغاء كتم المحادثة
organize-mute-conversation = كتم المحادثة
organize-watch-conversation = مراقبة المحادثة
organize-stop-watching-conversation = إيقاف مراقبة المحادثة
organize-watched-conversation = محادثة مراقَبة
organize-print = طباعة…
organize-unblock = إلغاء حظر { $from }
organize-block = حظر { $from }
organize-group-by-conversation = التجميع حسب المحادثة
organize-comfortable-rows = صفوف مريحة
organize-compact-rows = صفوف مضغوطة
organize-reader-beside-list = القارئ بجانب القائمة
organize-reader-below-list = القارئ أسفل القائمة
organize-conversation-unmuted = أُلغي كتم المحادثة
organize-conversation-muted-new-messages-in-it = كُتمت المحادثة: تُعلَّم الرسائل الجديدة فيها كمقروءة ولا يُعلَن عنها
organize-conversation-watched-new-messages-in-it = مراقبة المحادثة: تُبرَز الرسائل الجديدة فيها ويُعلَن عنها دائمًا
organize-stopped-watching-conversation = أُوقفت مراقبة المحادثة
organize-blocked-their-mail-goes-to-trash = حُظر { $from }: يذهب بريده إلى المهملات
organize-unblocked = أُلغي حظر { $from }
organize-type-an-address-or-and-a = اكتب عنوانًا، أو @ ونطاقًا
organize-saved-its-in-the-sidebar-under = تم الحفظ: وهو في الشريط الجانبي تحت «عمليات البحث المحفوظة»
organize-type-the-folder-or-labels-name = اكتب اسم المجلد أو التصنيف
organize-a-rule-couldnt-be-applied = تعذّر تطبيق قاعدة: { $e }
organize-add-a-rule-or-block-a = أضف قاعدة أو احظر مرسلًا أولًا
organize-no-mail-in-your-inboxes-matches = لا بريد في صناديق الوارد يطابق القواعد
organize-rules-applied-to-1-message = طُبّقت القواعد على رسالة واحدة
organize-rules-applied-to-messages = { $count ->
        [one] طُبّقت القواعد على رسالة واحدة
        [two] طُبّقت القواعد على رسالتين
        [few] طُبّقت القواعد على { $shown } رسائل
        [many] طُبّقت القواعد على { $shown } رسالة
       *[other] طُبّقت القواعد على { $shown } رسالة
    }
organize-rules-couldnt-be-applied-everywhere = تعذّر تطبيق القواعد في كل مكان: { $e }
organize-searching-message-text = جارٍ البحث في نص الرسائل…
organize-asking-the-server-about-mail-not = جارٍ سؤال الخادم عن البريد الذي لم يُنزَّل بعد…
organize-save-search = حفظ البحث
organize-search-all-mail-on-this-computer = البحث في كل البريد على هذا الجهاز
organize-search-in-folder = البحث في { $folder }
organize-back-to-where-you-were = @العودة إلى حيث كنت
organize-results-on-this-computer = النتائج على هذا الجهاز
organize-no-messages-found-in-every-accounts = لم يُعثر على رسائل في بريد كل حساب
organize-1-message-from-every-accounts-mail = رسالة واحدة، من بريد كل حساب
organize-messages-from-every-accounts-mail = { $count ->
        [one] رسالة واحدة، من بريد كل حساب
        [two] رسالتان، من بريد كل حساب
        [few] { $shown } رسائل، من بريد كل حساب
        [many] { $shown } رسالة، من بريد كل حساب
       *[other] { $shown } رسالة، من بريد كل حساب
    }
organize-saved-searches = عمليات البحث المحفوظة
organize-open = فتح
organize-remove-saved-search = إزالة البحث المحفوظ
organize-comfortable = مريح
organize-compact = مضغوط
organize-beside-the-list = بجانب القائمة
organize-below-the-list = أسفل القائمة
organize-layout = التخطيط
organize-rows = الصفوف
organize-reader = القارئ
organize-group-by-conversation-2 = التجميع حسب المحادثة
organize-saved-searches-2 = عمليات البحث المحفوظة
organize-search-then-choose-save-search-beside = ابحث، ثم اختر «حفظ البحث» بجانب حقل البحث.
organize-blocked-senders = المرسلون المحظورون
organize-unblock-2 = إلغاء الحظر
organize-block-2 = حظر
organize-rules = القواعد
organize-remove-rule = @إزالة القاعدة
organize-when = عندما
organize-applying = جارٍ التطبيق…
organize-apply-rules-now = تطبيق القواعد الآن
organize-add-rule = إضافة قاعدة
organize-dont-notify = عدم الإشعار
organize-header-name = الترويسة، مثل X-Mailer
organize-then-stop = لا تُطبَّق القواعد اللاحقة على ما تطابقه
organize-being-changed-below = قيد التغيير أدناه
organize-move-up = @نقل لأعلى
organize-edit-rule = تحرير
organize-remove-part = إزالة «{ $part }»
organize-attachment-condition = البريد ذو المرفقات (فعّل «لا يطابق» للبريد بلا مرفقات)
organize-new-rule = قاعدة جديدة
organize-change-rule = تغيير القاعدة
organize-all-conditions = كل الشروط
organize-any-condition = أي شرط
organize-doesnt-match = لا يطابق
organize-add-condition = إضافة شرط
organize-then = ثم
organize-add-action = إضافة إجراء
organize-stop-other-rules = التوقف بعد هذه القاعدة
organize-stop-other-rules-caption = لا تُطبَّق القواعد اللاحقة على البريد الذي تطابقه هذه
organize-cancel = إلغاء
organize-save-rule = حفظ القاعدة
organize-favorites = المفضلة
organize-favorites-label = المجلدات المفضلة
organize-add-to-favorites = إضافة إلى المفضلة
organize-remove-from-favorites = إزالة من المفضلة
organize-too-many-favorites = يمكنك الاحتفاظ بما يصل إلى { $n } مجلدات مفضلة.
organize-sidebar-move-up = نقل لأعلى
organize-sidebar-move-down = نقل لأسفل
organize-new-virtual-folder = مجلد افتراضي جديد…
organize-new-virtual-folder-with-this = مجلد افتراضي جديد بهذا المجلد…
organize-new-virtual-folder-title = مجلد افتراضي جديد
organize-edit-virtual-folder = تحرير المجلد الافتراضي
organize-edit-saved-search = تحرير…
organize-virtual-folder-name = الاسم (اختياري)
organize-virtual-folder-name-label = الاسم
organize-virtual-folder-query = اتركه فارغًا لعرض كل ما في المجلدات
organize-virtual-folder-query-label = البحث
organize-virtual-folder-query-caption = ما يُسرد من المجلدات المختارة، كما يُكتب في حقل البحث: is:unread وfrom:ana وhas:attachment…
organize-virtual-folder-folders = المجلدات
organize-virtual-folder-folders-caption = اختر المجلدات التي يُبحث فيها. ويمكن أن تكون من حسابات مختلفة.
organize-virtual-folder-folders-chosen = { $n ->
        [one] تم اختيار مجلد واحد
        [two] تم اختيار مجلدين
        [few] تم اختيار { $n } مجلدات
        [many] تم اختيار { $n } مجلدًا
       *[other] تم اختيار { $n } مجلد
    }
organize-virtual-folder-save = حفظ المجلد الافتراضي
organize-virtual-folder-choose-folders = اختر مجلدًا واحدًا على الأقل ينظر فيه المجلد الافتراضي.
organize-virtual-folder-too-many-folders = يمكن للمجلد الافتراضي النظر في { $n } مجلدات على الأكثر.
organize-virtual-folder-folders-gone = المجلدات التي كان ينظر فيها هذا المجلد الافتراضي لم تعد موجودة هنا.
organize-too-many-saved-searches = عمليات البحث المحفوظة كثيرة جدًا. أزل واحدة لحفظ أخرى.
organize-virtual-folder-and-more = { $names } و{ $n } أخرى
organize-virtual-folder-tip = { $query }، في { $folders }
organize-virtual-folder-tip-all = كل ما في { $folders }
organize-virtual-folder-in = في { $folders }
organize-virtual-folder-everything = كل شيء
organize-saved-search-everywhere = في بريد كل حساب
organize-saved-search-found-nothing = لم يُعثر على رسائل
organize-saved-search-found = { $count ->
        [one] رسالة واحدة
        [two] رسالتان
        [few] { $shown } رسائل
        [many] { $shown } رسالة
       *[other] { $shown } رسالة
    }
organize-favorites-2 = المجلدات المفضلة
organize-favorites-empty = اختر «إضافة إلى المفضلة» من قائمة مجلد لإبقائه في أعلى الشريط الجانبي.
organize-favorite-not-here = غير معروض: حسابه أو مجلده ليس هنا، أو ليس في مساحة العمل هذه
organize-favorite-move-down = @نقل لأسفل
organize-includes-mail-similar-in-meaning = يشمل البريد المشابه في المعنى
organize-run-extension = إرسال إلى امتداد
organize-no-extensions-yet = لا توجد امتدادات مثبّتة على هذا الكمبيوتر بعد: انظر الامتدادات أدناه.
organize-extension-caption = يحصل الامتداد على مرسل الرسالة ومستلميها وموضوعها وتاريخها، وعلى ما يتيح له extension.json قراءته. ولا يمكن لإجابته إلا أن تعلّم الرسالة أو تضع عليها نجمة أو تصنيفًا أو تضيف ملاحظة، بحسب ما يسمح به extension.json.
organize-extension-not-installed-here = امتدادها غير مثبّت على هذا الكمبيوتر
organize-extension-not-allowed-here = لا يعمل امتدادها على هذا الكمبيوتر حتى تسمح به
organize-run-plugin = إرسال إلى إضافة
organize-no-plugin-rules = لا تقدّم أي إضافة مسموح بها شيئًا للقواعد بعد: راجع الإعدادات ← الإضافات.
organize-plugin-caption = تحصل الإضافة على مُرسِل الرسالة ومستلميها وموضوعها وتاريخها، وما تسمح لها الإعدادات ← الإضافات بقراءته. لا يمكن لردّها إلا التعليم أو التمييز بنجمة أو إضافة تسمية أو ملاحظة، بحسب ما سمحت به.
organize-plugin-not-installed-here = إضافتها غير مثبّتة على هذا الجهاز
organize-plugin-not-allowed-here = إضافتها غير مسموح بها على هذا الجهاز: راجع الإعدادات ← الإضافات
organize-extensions-title = الامتدادات
organize-extensions-none = لا امتدادات بعد. الامتداد مجلد في { $path } يحتوي على extension.json يسمّي برنامجه وما يجوز له قراءته وفعله: فيمكن عندئذ لتطبيق ملاحظات أو متتبع مشكلات أو CRM أن يحصل على الرسائل من القواعد ومن قائمة الرسالة، بصيغة JSON مصنَّفة.
organize-extensions-intro = الامتدادات مجلدات في { $path }. لا يعمل أي منها إلا بعد السماح به هنا، ويُسأل مجددًا إذا غيّر extension.json ما يشغّله أو ما يجوز له فعله.
organize-extensions-confined = على هذا الكمبيوتر يكتب الامتداد في مجلده الخاص والمجلدات التي يسمّيها extension.json فقط، ولا يستخدم الشبكة إلا إذا نص extension.json على "network": true.
organize-extensions-confined-files = على هذا الكمبيوتر يكتب الامتداد في مجلده الخاص والمجلدات التي يسمّيها extension.json فقط؛ ولا يستطيع هذا النظام منعه من استخدام الشبكة.
organize-extensions-not-confined = لا يستطيع هذا النظام حصر الامتداد في مجلداته الخاصة أو منعه من استخدام الشبكة: فهو يعمل بصلاحياتك، كأي برنامج تثبّته.
organize-extensions-uses-network = يستخدم الشبكة.
organize-extensions-writes-to = يكتب في { $places }.
organize-extensions-show-folder = إظهار المجلد
organize-extensions-not-allowed = غير مسموح به على هذا الكمبيوتر: لا تشغّله القواعد ولا القوائم.
organize-extensions-reads-envelope = المرسل والمستلمين والموضوع والتاريخ
organize-extensions-reads-text = نص الرسالة
organize-extensions-reads-source = الرسالة كاملة
organize-extensions-writes-mark = التعليم كمقروءة أو غير مقروءة
organize-extensions-writes-star = وضع نجمة
organize-extensions-writes-label = إضافة تصنيفات
organize-extensions-writes-note = الإضافة إلى الملاحظة
organize-extensions-permissions = يحصل على { $reads }. يجوز له: { $writes }.
organize-extensions-permissions-read-only = يحصل على { $reads }. لا يغيّر شيئًا.
organize-extensions-send-to = إرسال إلى { $name }
organize-extensions-sending = جارٍ الإرسال إلى { $name }…
organize-extensions-answered = { $name }: { $log }
organize-extensions-sent = { $count ->
        [one] أُرسلت إلى { $name }.
        [two] أُرسلت رسالتان إلى { $name }.
        [few] أُرسلت { $count } رسائل إلى { $name }.
        [many] أُرسلت { $count } رسالة إلى { $name }.
       *[other] أُرسلت { $count } رسالة إلى { $name }.
    }
organize-extensions-refused = { $count ->
        [one] طلب شيئًا واحدًا غير مسموح به، فتُرك.
        [two] طلب شيئين غير مسموح بهما، فتُركا.
        [few] طلب { $count } أشياء غير مسموح بها، فتُركت.
        [many] طلب { $count } شيئًا غير مسموح بها، فتُركت.
       *[other] طلب { $count } شيء غير مسموح بها، فتُركت.
    }

# A conversation's row in the message list, shown as a tree of its replies
organize-open-conversation = فتح المحادثة

organize-close-conversation = إغلاق المحادثة
