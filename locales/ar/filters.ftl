# Picacho in Arabic: a community translation of locales/en/filters.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

filters-text-to-look-for = النص المراد البحث عنه
filters-header-name = اسم الترويسة
filters-address-reason-or-label = عنوان أو سبب أو تصنيف
filters-out-of-office = خارج المكتب
filters-im-away-until-monday-and-will = أنا غائب حتى يوم الاثنين وسأرد عند عودتي.
filters-2026-12-20-optional = 2026-12-20 (اختياري)
filters-2026-12-31-optional = 2026-12-31 (اختياري)
filters-type-what-the-filter-looks-for = اكتب ما يبحث عنه عامل التصفية.
filters-choose-what-the-filter-does = اختر ما يفعله عامل التصفية.
filters-name-the-header-the-filter-looks = سمِّ الترويسة التي ينظر فيها عامل التصفية.
filters-enter-the-address-mail-is-sent = أدخل العنوان الذي يُمرَّر إليه البريد.
filters-write-why-mail-is-refused = اكتب سبب رفض البريد.
filters-name-the-label = سمِّ التصنيف.
filters-filters-saved-on-the-server = عوامل التصفية المحفوظة على الخادم
filters-from-the-server = من الخادم: { $t }
filters-server-administrator = مسؤول الخادم: { $t }
filters-this-server-also-offers-this-mailbox = يتيح هذا الخادم صندوق البريد هذا أيضًا عبر JMAP ({ $host })، وهو أسرع مزامنة وتُدفَع إليه التغييرات.
filters-made-while-offline-will-reach-the = { $count ->
        [one] تغيير واحد
        [two] تغييران
        [few] { $shown } تغييرات
        [many] { $shown } تغييرًا
       *[other] { $shown } تغيير
    } أُجري دون اتصال سيصل إلى الخادم عند الاتصال التالي.
filters-asking-the-server = جارٍ سؤال الخادم…
filters-asking-the-server-for-its-filters = جارٍ سؤال الخادم عن عوامل التصفية لديه…
filters-this-server-doesnt-offer-filters-managesieve = لا يتيح هذا الخادم عوامل التصفية (ManageSieve).
filters-try-again = حاول مرة أخرى
filters-archive = الأرشيف
filters-spam = البريد العشوائي
filters-trash = المهملات
filters-keep-in-the-inbox = الإبقاء في الوارد
filters-move-to = النقل إلى { $folder }
filters-mark-as-read = التعليم كمقروءة
filters-send-a-copy-to = إرسال نسخة إلى { $to }
filters-send-on-to = تمرير إلى { $to }
filters-label = التصنيف «{ $l }»
filters-header = الترويسة { $header }
filters-has-picacho-can-show = لدى «{ $other }» { $n ->
        [one] عامل تصفية واحد
        [two] عاملا تصفية
        [few] { $n } عوامل تصفية
        [many] { $n } عامل تصفية
       *[other] { $n } عامل تصفية
    } يستطيع Picacho عرضها{ $left_out ->
        [0] {""}
       *[other] ، و{ $left_out } أخرى لا يستطيع عرضها
    }.
filters-edit-them-here = تحريرها هنا
filters-keep-running = الإبقاء على تشغيل «{ $other }»
filters-another-apps-filters-are-on-picachos = عوامل تصفية تطبيق آخر مفعّلة. يمكن لعوامل تصفية Picacho تشغيلها أولًا، فيُطبَّق الاثنان.
filters-another-apps-filters-are-on-this = عوامل تصفية تطبيق آخر («{ $other }») مفعّلة. لا يستطيع هذا الخادم تشغيل أكثر من مجموعة واحدة، لذا فإن حفظ عوامل تصفية Picacho يوقف تلك.
filters-no-filters-yet-mail-arriving-on = لا عوامل تصفية بعد. يُفرز البريد الواصل إلى الخادم بواسطتها، حتى مع إغلاق Picacho.
filters-then-stop = ثم التوقف
filters-then-continue = ثم المتابعة
filters-remove-filter = @إزالة عامل التصفية
filters-filters = عوامل التصفية
filters-delete = حذف
filters-star = نجمة
filters-mark-read = تعليم كمقروءة
filters-label-2 = تصنيف
filters-send-on = تمرير
filters-refuse = رفض
filters-move-to-folder = نقل إلى مجلد
filters-new-filter-when = عامل تصفية جديد: عندما
filters-make-a-folder-in-the-sidebar = أنشئ مجلدًا في الشريط الجانبي أولًا؛ تنقل عوامل التصفية البريد إلى مجلدات الحساب نفسه.
filters-add-filter = إضافة عامل تصفية
filters-vacation-reply = رد الإجازة
filters-the-server-answers-mail-to-this = يرد الخادم على البريد الموجّه إلى هذا الحساب أثناء غيابك، مرة واحدة لكل مرسل.
filters-the-server-answers-mail-to-this-2 = يرد الخادم على البريد الموجّه إلى عناوين هذا الحساب أثناء غيابك، مرة واحدة لكل مرسل خلال الأيام المختارة أدناه.
filters-subject = الموضوع
filters-message = الرسالة
filters-answer-each-sender-once-every = الرد على كل مرسل مرة كل
filters-day = يوم
filters-3-days = 3 أيام
filters-week = أسبوع
filters-2-weeks = أسبوعين
filters-only-between = فقط بين
filters-leave-empty-to-answer-from-now = اتركه فارغًا للرد من الآن حتى توقفه.
filters-picachos-filters-are-on-for-this = عوامل تصفية Picacho مفعّلة لهذا الحساب.
filters-save-to-turn-these-filters-on = احفظ لتفعيل عوامل التصفية هذه.
filters-saving = جارٍ الحفظ…
filters-save-filters = حفظ عوامل التصفية
filters-act-star = وضع نجمة
filters-act-delete = حذف
filters-act-refuse = رفض
filters-kept-as-they-are = { $n ->
        [one] لدى عامل تصفية واحد أُنشئ في مكان آخر أكثر مما تستطيع عوامل تصفية Picacho التعبير عنه؛ ويُبقى كما هو.
        [two] لدى عاملي تصفية أُنشئا في مكان آخر أكثر مما تستطيع عوامل تصفية Picacho التعبير عنه؛ ويُبقيان كما هما.
        [few] لدى { $n } عوامل تصفية أُنشئت في مكان آخر أكثر مما تستطيع عوامل تصفية Picacho التعبير عنه؛ وتُبقى كما هي.
        [many] لدى { $n } عامل تصفية أُنشئت في مكان آخر أكثر مما تستطيع عوامل تصفية Picacho التعبير عنه؛ وتُبقى كما هي.
       *[other] لدى { $n } عامل تصفية أُنشئت في مكان آخر أكثر مما تستطيع عوامل تصفية Picacho التعبير عنه؛ وتُبقى كما هي.
    }
filters-test = { $field } { $negate ->
        [yes] { $matching ->
            [contains] لا يحتوي على
            [is] لا يساوي
            [matches] لا يطابق
           *[pattern] لا يطابق النمط
        }
       *[no] { $matching ->
            [contains] يحتوي على
            [is] يساوي
            [matches] يطابق
           *[pattern] يطابق النمط
        }
    } «{ $text }»
filters-test-larger = { $negate ->
        [yes] ليس أكبر من { $kb } كيلوبايت
       *[no] أكبر من { $kb } كيلوبايت
    }
filters-test-smaller = { $negate ->
        [yes] ليس أصغر من { $kb } كيلوبايت
       *[no] أصغر من { $kb } كيلوبايت
    }
filters-test-attachment = { $negate ->
        [yes] ليس له مرفقات
       *[no] له مرفقات
    }
filters-rule = { $tests }: { $what }
filters-and = و
filters-or = أو
filters-then = ثم
filters-add-test = إضافة شرط
filters-add-action = إضافة إجراء
filters-all-tests = تتطابق كل الشروط
filters-any-test = يتطابق أي شرط
filters-remove-part = إزالة «{ $part }»
filters-one-folder-per-filter = يمكن لعامل التصفية نقل البريد إلى مجلد واحد فقط
filters-two-folders = نقل البريد إلى مجلدين
filters-two-redirects = تمرير البريد إلى عنوانين
filters-these-tests-together = هذه الشروط معًا
filters-any-of-these-tests = أي شرط من هذه الشروط
filters-write-filters-as = كتابة عوامل التصفية بصيغة
filters-write-filters-as-caption = تُنشأ القواعد هنا. السكربت هو Sieve مكتوب يدويًا، لما لا تستطيع القواعد التعبير عنه: المتغيرات والإشعارات ودرجات البريد العشوائي وامتدادات الخادم الأخرى.
filters-mode-rules = القواعد
filters-mode-script = سكربت
filters-script = السكربت
filters-script-caption = Sieve (RFC 5228). يتحقق Picacho من قواعده النحوية والامتدادات التي يتطلبها؛ ويتحقق الخادم من الباقي عند فحصه أو حفظه.
filters-script-placeholder = require "fileinto";
filters-server-extensions = امتدادات Sieve في هذا الخادم: { $list }
filters-server-didnt-list-extensions = لم يذكر هذا الخادم امتدادات Sieve التي لديه.
filters-script-replaces-other = «{ $other }» مفعّل. يؤدي حفظ هذا السكربت إلى إيقافه، ما لم يتضمنه السكربت.
filters-start-from = البدء من «{ $other }»
filters-check-script = فحص السكربت
filters-checking-script = جارٍ الفحص…
filters-script-checked = لم يجد الخادم أخطاء في السكربت.
filters-script-checked-with-warnings = لم يجد الخادم أخطاء في السكربت، مع تحذيرات: { $warnings }
filters-script-checked-here = لم يجد Picacho أخطاء في السكربت. لا يستطيع هذا الخادم فحص السكربتات بنفسه؛ ويُظهر الحفظ ما يفهمه منه.
filters-script-saved-with-warnings = حفظ الخادم السكربت، مع تحذيرات: { $warnings }
filters-script-cant-be-read-as-rules = لا يمكن قراءة السكربت كقواعد. يبدأ التحويل إلى القواعد بلا أي قاعدة.
filters-script-parts-would-be-lost = { $n ->
        [one] جزء واحد من السكربت لا يمكن عرضه كقاعدة وسيضيع.
        [two] جزآن من السكربت لا يمكن عرضهما كقواعد وسيضيعان.
        [few] { $n } أجزاء من السكربت لا يمكن عرضها كقواعد وستضيع.
        [many] { $n } جزءًا من السكربت لا يمكن عرضها كقواعد وستضيع.
       *[other] { $n } جزء من السكربت لا يمكن عرضها كقواعد وستضيع.
    }
filters-keep-the-script = الإبقاء على السكربت
filters-switch-anyway = التحويل على أي حال
filters-not-made-from-what-was-done-offline = لم يُنفَّذ مما أُجري دون اتصال:
filters-dismiss = تجاهل
filters-filters-will-be-saved-on-the-server = ستُحفظ عوامل التصفية على الخادم عند الاتصال التالي

filters-switch-to-jmap = التبديل إلى JMAP

filters-server-reply = رد الغياب المضبوط على الخادم

filters-server-reply-on = مفعّل.

filters-server-reply-between = مفعّل من { $from } حتى { $until }.

filters-server-reply-until = مفعّل حتى { $until }.

filters-server-reply-subject = الموضوع: { $subject }

filters-server-reply-edit-here = التحرير هنا

filters-server-reply-turn-off = إيقاف

filters-vacation-formatted = النسخة المنسّقة

filters-vacation-formatted-caption = تُرسل بدل النص في تطبيقات البريد التي تعرض التنسيق. إن غيّرت النص وحده، تُنشأ هذه النسخة منه من جديد؛ أفرغها لإرسال النص وحده.

filters-vacation-html-placeholder = <p>أنا غائب حتى يوم الاثنين.</p>

filters-add-to-calendar = إضافة إلى التقويم

filters-act-calendar = إضافة الدعوات إلى التقويم

filters-act-calendar-with = إضافة الدعوات إلى التقويم ({ $options })

filters-act-calendar-updates-only = الأحداث الموجودة فقط

filters-act-calendar-public-events = والأحداث بلا دعوة أيضًا

filters-act-calendar-delete-cancelled = إزالة الأحداث الملغاة

filters-calendar-updates-only = تحديث الأحداث الموجودة فقط

filters-calendar-public-events = والأحداث بلا دعوة أيضًا

filters-calendar-delete-cancelled = إزالة الأحداث الملغاة

filters-calendar-caption = للمرسلين الموثوقين فقط: يغيّر الخادم تقويمك دون أن يسأل.

filters-test-address-book = { $negate ->
        [yes] { $field } ليس في دفتر العناوين
       *[no] { $field } في دفتر العناوين
    }

filters-test-list = { $negate ->
        [yes] { $field } ليس في القائمة «{ $list }»
       *[no] { $field } في القائمة «{ $list }»
    }

filters-address-book-caption = دفتر العناوين الذي يحتفظ به خادم بريدك لهذا الحساب، وقد يختلف عن جهات الاتصال في Picacho.

filters-notify = إشعار

filters-act-notify = إشعار { $to }

filters-act-notify-with = إشعار { $to } بالموضوع «{ $text }»

filters-notify-subject = الموضوع (اختياري)

filters-notify-caption = يرسل الخادم إلى هذا العنوان بريدًا قصيرًا عن كل رسالة. وإن لم تكتب موضوعًا، حمل موضوع الرسالة نفسها.

filters-no-failure-notices = بلا إشعارات فشل

filters-no-failure-notices-caption = إذا تعذر تسليم البريد إلى هذا العنوان، فلن يُبلَّغ أحد.

filters-act-without-failure-notices = { $action }، بلا إشعارات فشل

# A filter's action, on a button
filters-snooze = غفوة

filters-snooze-time = الوقت، مثل 08:00

filters-snooze-caption = ينتظر البريد في الغفوة حتى هذا الوقت في أحد الأيام التي تختارها، أو في أي يوم إن لم تختر شيئًا. وإذا اخترت مجلدًا أيضًا، يعود البريد إليه.

# Lowercase: part of a sentence describing a filter. $time: a time of day, "08:00"
filters-act-snooze = غفوة حتى { $time }

# $days: short weekday names, "Mon, Tue"
filters-act-snooze-days = غفوة حتى { $time } ({ $days })
