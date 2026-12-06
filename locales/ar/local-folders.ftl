# Picacho in Arabic: a community translation of locales/en/local-folders.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

local-folders-enter-a-name = أدخل اسم مجلد.
local-folders-name-too-long = يمكن أن يبلغ اسم المجلد { $max } بايتًا على الأكثر.
local-folders-name-characters = لا يمكن أن يحتوي اسم المجلد على / \ : * ? " < > | أو أحرف تحكم.
local-folders-name-dots = لا يمكن أن يبدأ اسم المجلد بنقطة أو ينتهي بها.
local-folders-name-reserved = «{ $name }» اسم يحتفظ به هذا الجهاز لنفسه؛ اختر اسمًا آخر.
local-folders-too-deep = يمكن تداخل المجلدات { $max } مستويات على الأكثر.
local-folders-folder-exists = يوجد هنا بالفعل مجلد باسم «{ $name }».
local-folders-folder-missing = المجلد المحلي { $path } لم يعد موجودًا.
local-folders-cant-move-into-itself = لا يمكن نقل مجلد إلى نفسه أو إلى أحد مجلداته.
local-folders-already-there = هذه الرسائل موجودة بالفعل في هذا المجلد.
local-folders-cant-remove-from-mailbox = يمكن أرشفة البريد من صندوق البريد هذا، لكن لا يمكن إزالته من الخادم: فرسائله محفوظة في مجلدات أخرى.
local-folders-message-missing = لم تعد هذه الرسالة في مجلدها المحلي.
local-folders-message-too-large = هذه الرسالة أكبر من أن تُفتح.
local-folders-couldnt-write = تعذّرت الكتابة إلى { $path }.
local-folders-couldnt-delete = تعذّر حذف { $path }.
local-folders-location-unavailable = موقع المجلدات المحلية، { $path }، غير متاح. وصّل قرصه، أو اختر موقعًا آخر.
local-folders-location-not-absolute = اختر مجلدًا بمساره الكامل.
local-folders-location-not-a-folder = هذا ليس مجلدًا.
local-folders-location-overlaps = لا يمكن حفظ المجلدات المحلية هناك: اختر مجلدًا خارج بيانات Picacho، وليس قرصًا كاملًا.
local-folders-location-not-empty = اختر مجلدًا فارغًا، أو مجلدًا يحتوي على مجلدات Maildir فقط: تعامل المجلدات المحلية كل مجلد فيه على أنه بريد.
local-folders-title = المجلدات المحلية
local-folders-more = المزيد
local-folders-search = ابحث في المرسلين والمستلمين والمواضيع
local-folders-folder-name = اسم المجلد
local-folders-new-folder = مجلد محلي جديد…
local-folders-new-folder-inside = مجلد جديد بداخله…
local-folders-move-folder = نقل المجلد إلى…
local-folders-to-the-top = إلى الأعلى
local-folders-show-in-files = إظهار في مدير الملفات
local-folders-change-location = تغيير الموقع…
local-folders-default-location = الإبقاء في مجلد بيانات Picacho
local-folders-choose = اختيار
local-folders-location-set = تُحفظ المجلدات المحلية الآن في { $path }.
local-folders-none = لا مجلدات محلية بعد. أنشئ واحدًا لحفظ البريد على هذا الجهاز، بمعزل عن أي حساب.
local-folders-intro = اختر مجلدًا. البريد المحفوظ هنا لا ينتمي إلى أي حساب: أرشف صندوق بريد هنا من قائمته، أو انسخ رسائل إلى هنا من قوائم صناديق البريد.
local-folders-all-folders = كل المجلدات
local-folders-folder-actions = إجراءات المجلد
local-folders-message-actions = إجراءات الرسالة
local-folders-close-preview = إغلاق المعاينة
local-folders-count = { $count ->
        [one] رسالة واحدة
        [two] رسالتان
        [few] { $shown } رسائل
        [many] { $shown } رسالة
       *[other] { $shown } رسالة
    }
local-folders-picked = { $count ->
        [one] تم اختيار واحدة
        [two] تم اختيار اثنتين
        [few] تم اختيار { $shown }
        [many] تم اختيار { $shown }
       *[other] تم اختيار { $shown }
    }
local-folders-none-match = لا رسائل تطابق البحث.
local-folders-folder-empty = هذا المجلد فارغ.
local-folders-unknown-sender = مرسل غير معروف
local-folders-from = من
local-folders-to = إلى
local-folders-cc = نسخة
local-folders-date = التاريخ
local-folders-move = نقل إلى…
local-folders-restore = نقل إلى حساب…
local-folders-stop = إيقاف
local-folders-stopped = توقف قبل الباقي
local-folders-busy = انتظر حتى ينتهي هذا: { $job }
local-folders-save-file = حفظ كملف…
local-folders-saved-file = حُفظ { $path }
local-folders-copy-to-local = { $count ->
        [one] نسخ إلى مجلد محلي…
       *[other] نسخ إلى مجلد محلي…
    }
local-folders-move-to-local = { $count ->
        [one] نقل إلى مجلد محلي…
       *[other] نقل إلى مجلد محلي…
    }
local-folders-move-to-folder = { $count ->
        [one] نقل إلى مجلد…
       *[other] نقل المحدد إلى مجلد…
    }
local-folders-copy-to-folder = { $count ->
        [one] نسخ إلى مجلد…
       *[other] نسخ المحدد إلى مجلد…
    }
local-folders-copy-to-account = { $count ->
        [one] نسخ إلى حساب…
       *[other] نسخ المحدد إلى حساب…
    }
local-folders-move-to-account = { $count ->
        [one] نقل إلى حساب…
       *[other] نقل المحدد إلى حساب…
    }
local-folders-archive-mailbox = أرشفة إلى المجلدات المحلية…
local-folders-new-named = مجلد جديد { $folder }
local-folders-new-folder-title = مجلد محلي جديد
local-folders-rename-title = إعادة تسمية المجلد المحلي
local-folders-create = إنشاء
local-folders-new-at-top = مجلد في أعلى المجلدات المحلية.
local-folders-new-inside = مجلد داخل { $folder }.
local-folders-new-for-messages = { $count ->
        [one] مجلد لهذه الرسالة، في أعلى المجلدات المحلية.
        [two] مجلد لهاتين الرسالتين، في أعلى المجلدات المحلية.
        [few] مجلد لهذه الرسائل الـ { $shown }، في أعلى المجلدات المحلية.
        [many] مجلد لهذه الرسائل الـ { $shown }، في أعلى المجلدات المحلية.
       *[other] مجلد لهذه الرسائل الـ { $shown }، في أعلى المجلدات المحلية.
    }
local-folders-rename-caption = اسم جديد لـ { $folder }.
local-folders-delete-folder-body = { $count ->
        [one] يُحذف { $folder } ورسالته الواحدة والمجلدات بداخله من هذا الجهاز نهائيًا.
        [two] يُحذف { $folder } ورسالتاه والمجلدات بداخله من هذا الجهاز نهائيًا.
        [few] يُحذف { $folder } ورسائله الـ { $shown } والمجلدات بداخله من هذا الجهاز نهائيًا.
        [many] يُحذف { $folder } ورسائله الـ { $shown } والمجلدات بداخله من هذا الجهاز نهائيًا.
       *[other] يُحذف { $folder } ورسائله الـ { $shown } والمجلدات بداخله من هذا الجهاز نهائيًا.
    }
local-folders-delete-body = { $count ->
        [one] تُحذف هذه الرسالة من هذا الجهاز نهائيًا. ولا يُحتفظ بها في مكان آخر ما لم تكن قد نسختها.
        [two] تُحذف هاتان الرسالتان من هذا الجهاز نهائيًا. ولا يُحتفظ بهما في مكان آخر ما لم تكن قد نسختهما.
        [few] تُحذف هذه الرسائل الـ { $shown } من هذا الجهاز نهائيًا. ولا يُحتفظ بها في مكان آخر ما لم تكن قد نسختها.
        [many] تُحذف هذه الرسائل الـ { $shown } من هذا الجهاز نهائيًا. ولا يُحتفظ بها في مكان آخر ما لم تكن قد نسختها.
       *[other] تُحذف هذه الرسائل الـ { $shown } من هذا الجهاز نهائيًا. ولا يُحتفظ بها في مكان آخر ما لم تكن قد نسختها.
    }
local-folders-move-title = نقل إلى مجلد محلي
local-folders-move-body = { $count ->
        [one] تُحفظ هذه الرسالة في { $folder } على هذا الجهاز، ثم تُحذف من خادمها (وفي Gmail تُنقل إلى المهملات).
        [two] تُحفظ هاتان الرسالتان في { $folder } على هذا الجهاز، ثم تُحذفان من خادميهما (وفي Gmail تُنقلان إلى المهملات).
        [few] تُحفظ هذه الرسائل الـ { $shown } في { $folder } على هذا الجهاز، ثم تُحذف من خوادمها (وفي Gmail تُنقل إلى المهملات).
        [many] تُحفظ هذه الرسائل الـ { $shown } في { $folder } على هذا الجهاز، ثم تُحذف من خوادمها (وفي Gmail تُنقل إلى المهملات).
       *[other] تُحفظ هذه الرسائل الـ { $shown } في { $folder } على هذا الجهاز، ثم تُحذف من خوادمها (وفي Gmail تُنقل إلى المهملات).
    }
local-folders-move-confirm = نقل
local-folders-archive-title = أرشفة إلى المجلدات المحلية
local-folders-archive-intro = يحفظ { $mailbox } من { $account } على هذا الجهاز، كل رسالة تمامًا كما سُلّمت، في مجلد محلي لا ينتمي إلى أي حساب.
local-folders-into = إلى
local-folders-which = الرسائل
local-folders-all-mail = الكل
local-folders-older-than = { $days ->
        [30] الأقدم من شهر
        [90] الأقدم من 3 أشهر
        [365] الأقدم من سنة
        [730] الأقدم من سنتين
       *[other] الأقدم من { $days } يومًا
    }
local-folders-remove-from-server = الإزالة من الخادم
local-folders-remove-caption = تُحذف كل رسالة من الخادم بعد حفظها هنا (وفي Gmail تُنقل إلى المهملات). وتُعدّ الرسائل الموجودة بالفعل في المجلد محفوظة.
local-folders-archive-whole = يُسرد صندوق البريد كاملًا على الخادم أولًا، فيُؤرشف أيضًا البريد الذي لم يُنزَّل إلى هذا الجهاز بعد.
local-folders-archive = أرشفة
local-folders-archive-and-remove = أرشفة وإزالة
local-folders-copying = { $count ->
        [one] جارٍ نسخ رسالة واحدة إلى { $place }…
        [two] جارٍ نسخ رسالتين إلى { $place }…
        [few] جارٍ نسخ { $shown } رسائل إلى { $place }…
        [many] جارٍ نسخ { $shown } رسالة إلى { $place }…
       *[other] جارٍ نسخ { $shown } رسالة إلى { $place }…
    }
local-folders-moving = { $count ->
        [one] جارٍ نقل رسالة واحدة إلى { $place }…
        [two] جارٍ نقل رسالتين إلى { $place }…
        [few] جارٍ نقل { $shown } رسائل إلى { $place }…
        [many] جارٍ نقل { $shown } رسالة إلى { $place }…
       *[other] جارٍ نقل { $shown } رسالة إلى { $place }…
    }
local-folders-archiving = جارٍ الأرشفة إلى { $place }…
local-folders-archiving-removing = جارٍ الأرشفة إلى { $place } والإزالة من الخادم…
local-folders-importing = جارٍ الاستيراد إلى { $place }…
local-folders-restoring = { $count ->
        [one] جارٍ نقل رسالة واحدة إلى { $place }…
        [two] جارٍ نقل رسالتين إلى { $place }…
        [few] جارٍ نقل { $shown } رسائل إلى { $place }…
        [many] جارٍ نقل { $shown } رسالة إلى { $place }…
       *[other] جارٍ نقل { $shown } رسالة إلى { $place }…
    }
local-folders-copied-to = { $count ->
        [one] نُسخت رسالة واحدة إلى { $place }
        [two] نُسخت رسالتان إلى { $place }
        [few] نُسخت { $shown } رسائل إلى { $place }
        [many] نُسخت { $shown } رسالة إلى { $place }
       *[other] نُسخت { $shown } رسالة إلى { $place }
    }
local-folders-moved-to = { $count ->
        [one] نُقلت رسالة واحدة إلى { $place }
        [two] نُقلت رسالتان إلى { $place }
        [few] نُقلت { $shown } رسائل إلى { $place }
        [many] نُقلت { $shown } رسالة إلى { $place }
       *[other] نُقلت { $shown } رسالة إلى { $place }
    }
local-folders-restored-to = { $count ->
        [one] أُضيفت رسالة واحدة إلى { $place }
        [two] أُضيفت رسالتان إلى { $place }
        [few] أُضيفت { $shown } رسائل إلى { $place }
        [many] أُضيفت { $shown } رسالة إلى { $place }
       *[other] أُضيفت { $shown } رسالة إلى { $place }
    }
local-folders-imported-into = { $count ->
        [one] استُوردت رسالة واحدة إلى { $place }
        [two] استُوردت رسالتان إلى { $place }
        [few] استُوردت { $shown } رسائل إلى { $place }
        [many] استُوردت { $shown } رسالة إلى { $place }
       *[other] استُوردت { $shown } رسالة إلى { $place }
    }
local-folders-exported = { $count ->
        [one] صُدّرت رسالة واحدة
        [two] صُدّرت رسالتان
        [few] صُدّرت { $shown } رسائل
        [many] صُدّرت { $shown } رسالة
       *[other] صُدّرت { $shown } رسالة
    }
local-folders-already-kept = { $count ->
        [one] كانت واحدة موجودة بالفعل
        [two] كانت اثنتان موجودتين بالفعل
        [few] كانت { $shown } موجودة بالفعل
        [many] كانت { $shown } موجودة بالفعل
       *[other] كانت { $shown } موجودة بالفعل
    }
local-folders-deleted = { $count ->
        [one] حُذفت رسالة واحدة
        [two] حُذفت رسالتان
        [few] حُذفت { $shown } رسائل
        [many] حُذفت { $shown } رسالة
       *[other] حُذفت { $shown } رسالة
    }
local-folders-deleted-folder = { $count ->
        [one] حُذف { $folder } ورسالته الواحدة
        [two] حُذف { $folder } ورسالتاه
        [few] حُذف { $folder } ورسائله الـ { $shown }
        [many] حُذف { $folder } ورسائله الـ { $shown }
       *[other] حُذف { $folder } ورسائله الـ { $shown }
    }
local-folders-key-missing = مفتاح المجلدات المحلية ليس في سلسلة مفاتيح هذا الجهاز، لذا لا يمكن فتح رسائلها المشفّرة.
local-folders-key-not-saved = تعذّر حفظ مفتاح المجلدات المحلية في سلسلة المفاتيح، لذا لم يُشفَّر شيء.
local-folders-other-key = شُفّرت هذه الرسالة على جهاز أو ملف شخصي آخر، بمفتاح ليس لدى هذا الجهاز.
local-folders-converting = جارٍ مواءمة المجلدات المحلية مع تشفير قاعدة البيانات…
local-folders-converted = تتبع المجلدات المحلية الآن تشفير قاعدة البيانات.
local-folders-trash-stays = لا يمكن إعادة تسمية سلة مهملات المجلدات المحلية أو نقلها أو حذفها؛ أفرغها بدلًا من ذلك.
local-folders-empty-trash-body = يُحذف كل ما في سلة مهملات المجلدات المحلية من هذا الجهاز نهائيًا.
local-folders-emptied = { $count ->
        [one] أُفرغت سلة المهملات: حُذفت رسالة واحدة
        [two] أُفرغت سلة المهملات: حُذفت رسالتان
        [few] أُفرغت سلة المهملات: حُذفت { $shown } رسائل
        [many] أُفرغت سلة المهملات: حُذفت { $shown } رسالة
       *[other] أُفرغت سلة المهملات: حُذفت { $shown } رسالة
    }
local-folders-to-trash-menu = { $count ->
        [one] نقل إلى سلة المهملات
       *[other] نقل المحدد إلى سلة المهملات
    }
local-folders-to-trash = { $count ->
        [one] نُقلت رسالة واحدة إلى سلة المهملات
        [two] نُقلت رسالتان إلى سلة المهملات
        [few] نُقلت { $shown } رسائل إلى سلة المهملات
        [many] نُقلت { $shown } رسالة إلى سلة المهملات
       *[other] نُقلت { $shown } رسالة إلى سلة المهملات
    }
local-folders-folder-to-trash-menu = نقل المجلد إلى سلة المهملات
local-folders-delete-folder-for-good = حذف المجلد نهائيًا…
local-folders-folder-to-trash = { $count ->
        [one] نُقل { $folder } ورسالته الواحدة إلى سلة المهملات
        [two] نُقل { $folder } ورسالتاه إلى سلة المهملات
        [few] نُقل { $folder } ورسائله الـ { $shown } إلى سلة المهملات
        [many] نُقل { $folder } ورسائله الـ { $shown } إلى سلة المهملات
       *[other] نُقل { $folder } ورسائله الـ { $shown } إلى سلة المهملات
    }
local-folders-unlisted = { $count ->
        [one] تعذّر سرد رسالة واحدة على الخادم وتُركت هناك
        [two] تعذّر سرد رسالتين على الخادم وتُركتا هناك
        [few] تعذّر سرد { $shown } رسائل على الخادم وتُركت هناك
        [many] تعذّر سرد { $shown } رسالة على الخادم وتُركت هناك
       *[other] تعذّر سرد { $shown } رسالة على الخادم وتُركت هناك
    }
local-folders-offline = تعذّر الوصول إلى الخادم، لذا أُرشف البريد الموجود على هذا الجهاز فقط
local-folders-show-html = إظهار التنسيق
local-folders-plain-text = نص عادي
local-folders-load-remote = تحميل المحتوى البعيد
local-folders-save-attachment = حفظ { $name }
local-folders-synced = تتم مزامنته بتطبيق آخر (mbsync وofflineimap)
local-folders-synced-on = تبقى ملفات المجلدات المحلية غير مشفّرة للتطبيق الذي يزامنها، وتظهر هنا التغييرات التي يجريها فور حدوثها.
local-folders-synced-off = تُشفَّر ملفات المجلدات المحلية مرة أخرى ما دامت بيانات Picacho مشفّرة.
local-folders-synced-needs-location = لا يمكن لتطبيق آخر مزامنة إلا موقعًا اخترته.
local-folders-layout-nested = مجلدات داخل مجلدات (mbsync «Verbatim»)
local-folders-layout-maildir-plus = Maildir++: صندوق الوارد في الأعلى، .Folder.Subfolder
local-folders-layout-flat = مسطّح: Folder.Subfolder (offlineimap)
local-folders-name-dots-flat = لا يمكن أن يحتوي اسم المجلد على نقطة هنا: يفصل هذا الموقع بين المجلدات بنقاط.
local-folders-inbox-is-the-root = في موقع Maildir++ يكون صندوق الوارد هو الموقع نفسه: لا مجلدات بداخله، ولا يجوز تسمية أي مجلد آخر INBOX.
local-folders-synced-zero-access = لا يمكن حفظ تشفير هذه الرسالة في مجلد يزامنه تطبيق آخر: فقد تصل مقروءة إلى خادم ذلك التطبيق.
