# Picacho in Arabic: a community translation of locales/en/tasks.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

manage-tasks-no-subject = (بلا موضوع)
manage-tasks-from-email = من { $from }، { $when }
manage-tasks-microsoft-to-do = Microsoft To Do ({ $email })
manage-tasks-google-tasks = Google Tasks ({ $email })
manage-tasks-only-outlook-and-google = حسابات Outlook التي تستخدم Microsoft Graph وحسابات Google وحدها لها خدمة مهام يمكن إضافتها.
manage-tasks-this-account-keeps-only-tasks = يحتفظ هذا الحساب بالمهام فقط.
manage-tasks-not-a-task-list = تلك ليست إحدى قوائم مهام هذا الحساب.
manage-tasks-the-service-didnt-say-which-task = لم تحدد خدمة المهام أي مهمة أنشأتها.
manage-tasks-exchange-tasks = مهام Exchange ({ $email })
manage-tasks-only-tasks-go-in-a-task-list = لا يوضع في قائمة المهام إلا المهام.
manage-tasks-give-the-list-a-name = أعطِ القائمة اسمًا.
manage-tasks-that-list-name-cant-be-used = اسم القائمة سطر واحد من 255 حرفًا على الأكثر.
manage-tasks-this-list-doesnt-repeat-tasks = لا يمكن تكرار المهام في هذه القائمة.

manage-tasks-repeat-needs-due = أعطِ المهمة موعد استحقاق لتكرارها.
manage-tasks-this-account-cant-make-task-lists = لا تتيح أي من خدمات المهام لديك لـ Picacho إنشاء قوائم مهام. أما Exchange وخوادم JMAP التي تحتفظ بالمهام وMicrosoft To Do وGoogle Tasks فتتيح ذلك.
manage-tasks-this-list-cant-be-changed = لا يمكن إعادة تسمية هذه القائمة أو حذفها هنا: فهي قائمة الخدمة نفسها، أو لا تسمح الخدمة لـ Picacho بتغيير قوائمها.
manage-tasks-the-service-didnt-say-which-list = لم تحدد خدمة المهام أي قائمة أنشأتها.
tasks-today = اليوم
tasks-upcoming = القادمة
tasks-overdue = المتأخرة
tasks-all = الكل
tasks-completed = المكتملة
tasks-no-due-date = بلا موعد استحقاق
tasks-priority = الأولوية
tasks-priority-none = بلا
tasks-priority-low = منخفضة
tasks-priority-medium = متوسطة
tasks-priority-high = عالية
tasks-add-a-task = إضافة مهمة
tasks-due-placeholder = الاستحقاق: 2026-11-24 أو 2026-11-24 17:00 أو «غدًا 5 مساءً»
tasks-title = المهمة
tasks-due = الاستحقاق
tasks-notes = الملاحظات
tasks-tags = الوسوم
tasks-lists = القوائم
tasks-list = القائمة
tasks-write-the-due-date = اكتب موعد الاستحقاق بصيغة 2026-11-24 أو 2026-11-24 17:00، أو بالكلمات («غدًا 5 مساءً»).
tasks-deleted = حُذفت المهمة
tasks-done = أُنجزت المهمة
tasks-opened-again = «{ $summary }» عادت إلى قائمة الإنجاز
tasks-history-cleared = مُسح سجل المكتملة
tasks-read = { $n ->
    [one] مهمة واحدة للإنجاز
    [two] مهمتان للإنجاز
    [few] { $n } مهام للإنجاز
    [many] { $n } مهمة للإنجاز
   *[other] { $n } مهمة للإنجاز
}
tasks-read-from = { $n ->
    [one] مهمة واحدة للإنجاز من { $email }
    [two] مهمتان للإنجاز من { $email }
    [few] { $n } مهام للإنجاز من { $email }
    [many] { $n } مهمة للإنجاز من { $email }
   *[other] { $n } مهمة للإنجاز من { $email }
}
tasks-service-removed = أُزيلت خدمة المهام
tasks-set-up-a-task-list-first = أعدّ مكانًا لحفظ المهام أولًا: خادم تقويم في الإعدادات ← التقويم، أو Microsoft To Do أو Google Tasks أو مهام حساب Exchange في المهام.
tasks-added-to-tasks = أُضيفت «{ $summary }» إلى المهام
tasks-reading = جارٍ القراءة…
tasks-read-now = اقرأ الآن
tasks-new-task = مهمة جديدة
tasks-new-subtask = مهمة فرعية جديدة من «{ $parent }»
tasks-add = إضافة
tasks-all-lists = كل القوائم
tasks-unnamed-list = المهام
tasks-make-default-list = المهام الجديدة تذهب إلى هذه القائمة
tasks-no-task-lists = لا مكان يحفظ المهام بعد. اربط خادم تقويم يحتفظ بالمهام من الإعدادات ← التقويم، أو أضف أدناه Microsoft To Do أو Google Tasks أو مهام حساب Exchange.
tasks-nothing-today = لا شيء مستحق اليوم.
tasks-nothing-upcoming = لا شيء قادم.
tasks-nothing-overdue = لا شيء متأخر.
tasks-nothing-to-do = لا شيء للإنجاز.
tasks-nothing-done = لم تُنجز مهام هنا مؤخرًا.
tasks-mark-done = تعليم «{ $summary }» كمنجزة
tasks-open-email = فتح الرسالة
tasks-open-link = فتح الرابط
tasks-open-linked-email = فتح الرسالة التي أُنشئت منها هذه المهمة
tasks-add-subtask = مهمة فرعية
tasks-done-on-in = أُنجزت { $when } · { $list }
tasks-done-on = أُنجزت { $when }
tasks-reopen = للإنجاز مرة أخرى
tasks-clear-history = مسح سجل المكتملة
tasks-task-services = خدمات المهام
tasks-service-read = تُقرأ منها المهام المطلوب إنجازها. آخر قراءة: { $synced }.
tasks-google-tasks-caption = Google Tasks، بتسجيل دخول هذا الحساب. تطلب Google مرة واحدة صلاحية الوصول إلى مهامك.
tasks-microsoft-to-do-caption = Microsoft To Do، بتسجيل دخول هذا الحساب. تطلب Microsoft مرة واحدة صلاحية الوصول إلى مهامك.
tasks-add-google-tasks = إضافة Google Tasks
tasks-add-microsoft-to-do = إضافة Microsoft To Do
tasks-exchange-tasks-caption = مهام Exchange، بتسجيل دخول هذا الحساب: مجلد المهام فيه ومجلدات المهام بداخله، بما في ذلك المهام المتكررة.
tasks-add-exchange-tasks = إضافة مهام Exchange
tasks-repeat = التكرار
tasks-repeat-never = أبدًا
tasks-repeat-daily = يوميًا
tasks-repeat-weekly = أسبوعيًا
tasks-repeat-monthly = شهريًا
tasks-repeat-yearly = سنويًا
tasks-repeats = تتكرر
tasks-new-list = قائمة جديدة
tasks-rename-list = إعادة تسمية القائمة
tasks-delete-list = حذف القائمة
tasks-list-name = اسم القائمة
tasks-list-made = أُنشئت القائمة «{ $name }»
tasks-list-renamed = أُعيدت تسمية القائمة «{ $name }»
tasks-list-deleted = حُذفت القائمة
tasks-delete-list-title = حذف القائمة
tasks-delete-list-body = ستُحذف «{ $name }» ومهامها على الخدمة المحفوظة عليها. يحتفظ Exchange بها في «العناصر المحذوفة».
tasks-add-to-tasks = إضافة إلى المهام
tasks-add-to-tasks-button = @إضافة إلى المهام
tasks-add-selection-to-tasks = إضافة التحديد إلى المهام
sync-todo-steps-have-no-steps = يحتفظ Microsoft To Do بالخطوات تحت المهام فقط، وليس تحت خطوات أخرى.
sync-ews-tasks-exchange-cant-repeat-so = لا يستطيع Exchange تكرار مهمة بهذه الطريقة. فهو يكرر المهام يوميًا، أو أسبوعيًا في أيام مختارة، أو شهريًا أو سنويًا في يوم من الشهر أو في يوم من أيام الأسبوع («الثلاثاء الثاني»)، حتى تاريخ أو عدد من المرات.
sync-ews-tasks-a-repeating-task-needs-a-due-date = تحتاج المهمة المتكررة إلى موعد استحقاق.
sync-ews-tasks-exchange-has-no-tasks-folder = لم يحدد Exchange أين يحتفظ صندوق البريد هذا بالمهام.
sync-ews-tasks-exchange-didnt-say-which-folder = لم يحدد Exchange أي مجلد أنشأه.

tasks-status = الحالة
tasks-status-not-started = لم تبدأ
tasks-status-in-progress = قيد التنفيذ
tasks-status-waiting = في الانتظار
tasks-status-failed = فشلت
tasks-estimate-minutes = ~{ $minutes } د
tasks-estimate-hours = ~{ $hours } س
tasks-estimate-hours-minutes = ~{ $hours } س { $minutes } د
tasks-estimate = المدة المقدّرة
tasks-estimate-none = بلا
tasks-layout = عرض المهام كـ
tasks-layout-list = قائمة
tasks-layout-board = لوحة
tasks-board-group-by = التجميع حسب
tasks-board-by-status = الحالة
tasks-board-no-priority = بلا أولوية
tasks-board-drop-here = أفلت المهام هنا
tasks-board-nothing-here = لا مهام
tasks-board-show-all = عرض الكل ({ $n })
tasks-board-column = { $column }، { $n ->
    [zero] لا مهام
    [one] مهمة واحدة
    [two] مهمتان
    [few] { $n } مهام
    [many] { $n } مهمة
   *[other] { $n } مهمة
}
tasks-board-card-done = { $summary }، منجزة
tasks-subtask-of = مهمة فرعية من «{ $parent }»
tasks-subtasks = { $n ->
    [zero] لا مهام فرعية
    [one] مهمة فرعية واحدة
    [two] مهمتان فرعيتان
    [few] { $n } مهام فرعية
    [many] { $n } مهمة فرعية
   *[other] { $n } مهمة فرعية
}
tasks-move-task = نقل «{ $summary }»
tasks-moved = نُقلت «{ $summary }» إلى { $column }
tasks-put-back = عادت «{ $summary }» إلى مكانها
tasks-board-still-saving = ما زالت آخر المهام المنقولة قيد الحفظ. انقل هذه مرة أخرى بعد قليل.
tasks-extract-action-items = استخراج بنود العمل
tasks-added-action-items = { $count ->
        [one] أُضيف بند عمل واحد إلى المهام
        [two] أُضيف بندا عمل إلى المهام
        [few] أُضيفت { $count } بنود عمل إلى المهام
        [many] أُضيف { $count } بند عمل إلى المهام
       *[other] أُضيف { $count } بند عمل إلى المهام
    }
tasks-added-action-items-but = { $count ->
        [one] أُضيف بند عمل واحد إلى المهام؛ وتعذّرت إضافة الباقي: { $error }
        [two] أُضيف بندا عمل إلى المهام؛ وتعذّرت إضافة الباقي: { $error }
        [few] أُضيفت { $count } بنود عمل إلى المهام؛ وتعذّرت إضافة الباقي: { $error }
        [many] أُضيف { $count } بند عمل إلى المهام؛ وتعذّرت إضافة الباقي: { $error }
       *[other] أُضيف { $count } بند عمل إلى المهام؛ وتعذّرت إضافة الباقي: { $error }
    }
tasks-action-items-already-tasks = بنود العمل في هذه المحادثة موجودة في المهام بالفعل
tasks-no-action-items-found = لم يُعثر على مواعيد نهائية أو بنود عمل في هذه المحادثة
tasks-action-items-encrypted = لم يُعثر على بنود عمل؛ تُركت الرسائل المشفّرة، لتبقى كلماتها خارج مهامك
tasks-action-items-removed = { $count ->
        [one] حُذفت المهمة
        [two] حُذفت المهمتان
        [few] حُذفت { $count } مهام
        [many] حُذفت { $count } مهمة
       *[other] حُذفت { $count } مهمة
    }

tasks-reading-action-items = جارٍ قراءة هذه المحادثة بحثًا عن بنود العمل…

manage-tasks-this-list-isnt-shared-from-here = لا تتم مشاركة هذه القائمة من هنا.
