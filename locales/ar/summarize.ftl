# Picacho in Arabic: a community translation of locales/en/summarize.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

summarize-summarize = تلخيص
summarize-catch-me-up = أطلعني على المستجدات
summarize-offer = احصل على ملخص قصير، يُكتب على هذا الجهاز.
summarize-working-message = جارٍ تلخيص هذه الرسالة…
summarize-working-thread = جارٍ تلخيص هذه المحادثة…
summarize-stop = إيقاف
summarize-label-message = الملخص
summarize-label-thread = ملخص المحادثة
summarize-written-by = كُتب على هذا الجهاز بواسطة { $service }. قد تغفل الملخصات أمورًا أو تسيء قراءتها، وتكرر ما يدّعيه المرسل: تحقق مما يهمك في البريد نفسه.
summarize-hide = إخفاء
summarize-short-message = هذه الرسالة قصيرة بما يكفي لقراءتها كما هي.
summarize-short-thread = هذه المحادثة قصيرة بما يكفي لقراءتها كما هي.
summarize-needs-download = تحتاج الملخصات بـ{ $language } إلى { $model } ({ $size })، يُنزَّل مرة واحدة ويعمل على هذا الجهاز.
summarize-download = تنزيل
summarize-downloading = جارٍ تنزيل { $model }… { $percent }٪
summarize-couldnt = تعذّر التلخيص: { $error }
summarize-try-again = حاول مرة أخرى
summarize-unavailable = لا شيء على هذا الجهاز يكتب ملخصات بـ{ $language }.
summarize-summaries = الملخصات
summarize-summarize-mail = تلخيص البريد
summarize-summarize-mail-caption = ملخصات قصيرة لرسالة أو محادثة أو بريد اليوم، بلغتك، تُكتب على هذا الجهاز. ولا يغادره البريد أبدًا.
summarize-who = من يلخّص
summarize-checking = جارٍ التحقق…
summarize-ready = يكتب { $service } ملخصاتك، بـ{ $language }.
summarize-plan-download = نزّل { $model } لتلخيص البريد بـ{ $language }.
summarize-order = تُجرَّب بهذا الترتيب: { $services }.
summarize-local-downloaded = مُنزَّل · { $size }
summarize-local-not-downloaded = غير مُنزَّل · حجم التنزيل { $size }
summarize-local-downloading = جارٍ التنزيل… { $percent }٪ من { $size }
summarize-delete = حذف
summarize-local-first = استخدام { $model } أولًا
summarize-local-first-caption = سؤاله قبل نموذج النظام، حيث يوجد، بعد تنزيله.
summarize-arrivals = تلخيص البريد الجديد فور وصوله
summarize-arrivals-caption = تُلخَّص المحادثات الجديدة والمحادثات التي وصلتها رسالة جديدة في الخلفية، فتظهر ملخصاتها فور فتحها. فقط مع نموذج موجود بالفعل على هذا الجهاز.
summarize-digest = الملخص اليومي
summarize-digest-where = لكل وارد في «الملخص» ملخص يومي: ملخص لبريد اليوم، يُكتب في الأوقات التي تضبطها هناك ويُحفظ أسبوعًا. وفي ملخص «كل الحسابات» ملخص لكل وارد.
summarize-digest-yesterday = بريد الأمس
summarize-digest-today = بريد اليوم حتى الآن
summarize-digest-add = إضافة وقت
summarize-digest-remove = إزالة
summarize-digest-no-schedule = لم تُضبط أوقات: لا يُكتب ملخص لهذا الوارد.
summarize-digest-schedule = وقت كتابته
summarize-digest-every-inbox = (كل وارد)
summarize-digest-not-set-up = ملخص لبريد اليوم: ما يحتاج إليك، وسطر لكل محادثة في «الرئيسي» (مع VIP أولًا)، والمشتريات والفواتير والسفر، وعدد النشرات البريدية والعروض الترويجية الواردة. ويُستثنى البريد المنتظر في الفرز.
summarize-digest-set-up = إعداد
summarize-digest-first = يُكتب أول ملخص في الوقت التالي المضبوط.
summarize-digest-next = التالي: { $when }
summarize-digest-next-today = اليوم، { $time }
summarize-digest-next-tomorrow = غدًا، { $time }
summarize-digest-next-on = { $day }، { $time }
summarize-digest-named-today = اليوم
summarize-digest-named-yesterday = أمس
summarize-digest-up-to = حتى { $time }
summarize-digest-so-far = حتى الآن
summarize-digest-whole-day = اليوم كاملًا
summarize-digest-older = الملخص الأسبق
summarize-digest-newer = الملخص الأحدث
summarize-digest-customize = تخصيص
summarize-digest-includes = ما يتضمنه
summarize-digest-include-counts = مقدار البريد الآخر الوارد
summarize-digest-length = المحادثات في الرئيسي
summarize-digest-notify-title = الإشعارات
summarize-digest-notify = أعلمني عند كتابته
summarize-digest-stat-needs-you = { $count ->
    [one] واحدة تحتاج إليك
    [two] اثنتان تحتاجان إليك
    [few] { $count } تحتاج إليك
    [many] { $count } تحتاج إليك
   *[other] { $count } تحتاج إليك
}
summarize-digest-stat-primary = { $count ->
    [one] محادثة واحدة
    [two] محادثتان
    [few] { $count } محادثات
    [many] { $count } محادثة
   *[other] { $count } محادثة
}
summarize-digest-stat-other = { $count ->
    [one] رسالة أخرى واحدة
    [two] رسالتان أخريان
    [few] { $count } رسائل أخرى
    [many] { $count } رسالة أخرى
   *[other] { $count } رسالة أخرى
}
summarize-digest-open-inbox = فتح الوارد
summarize-digest-view-more = عرض المزيد…
summarize-digest-length-brief = موجز
summarize-digest-length-standard = عادي
summarize-digest-length-full = كامل
summarize-digest-all-inboxes = كل صناديق الوارد
summarize-digest-removed-inbox = وارد محذوف
summarize-digest-day-whole = { $date }
summarize-digest-day-so-far = { $date }، حتى الآن
summarize-digest-needs-you = يحتاج إليك
summarize-digest-primary = الرئيسي
summarize-digest-transactions = المشتريات والتسليمات
summarize-digest-finance = البنك والفواتير
summarize-digest-travel = السفر
summarize-digest-other = وأيضًا
summarize-digest-more = { $count ->
    [one] ومحادثة أخرى واحدة.
    [two] ومحادثتان أخريان.
    [few] و{ $count } محادثات أخرى.
    [many] و{ $count } محادثة أخرى.
   *[other] و{ $count } محادثة أخرى.
}
summarize-digest-vip = VIP
summarize-digest-needs-line = { $sender } يطلب: { $what }
summarize-digest-line-mail = { $sender }: { $subject }
summarize-digest-line-parcel = { $sender }: { $status } · { $parcel }
summarize-digest-line-receipt = { $merchant }: إيصال بقيمة { $amount }
summarize-digest-line-refund = { $merchant }: استرداد بقيمة { $amount }
summarize-digest-overview-empty = لم يصل جديد إلى واردك.
summarize-digest-overview-template = { $conversations ->
    [one] محادثة واحدة
    [two] محادثتان
    [few] { $conversations } محادثات
    [many] { $conversations } محادثة
   *[other] { $conversations } محادثة
} في الرئيسي، { $needs ->
    [0] لا شيء ينتظرك
    [one] واحدة تنتظرك
    [two] اثنتان تنتظرانك
    [few] { $needs } تنتظرك
    [many] { $needs } تنتظرك
   *[other] { $needs } تنتظرك
}، و{ $others ->
    [one] رسالة أخرى واحدة.
    [two] رسالتان أخريان.
    [few] { $others } رسائل أخرى.
    [many] { $others } رسالة أخرى.
   *[other] { $others } رسالة أخرى.
}
summarize-digest-no-inbox = ذلك الوارد لم يعد موجودًا هنا.
summarize-digest-busy = هذا الملخص قيد الكتابة بالفعل.
summarize-digest-none = لا ملخص بعد. يُكتب واحد في الأوقات أعلاه، أو الآن عبر «كتابة واحد الآن».
summarize-digest-none-unscheduled = لا ملخص بعد. أضف وقتًا أعلاه لكتابة ملخص كل يوم، أو اكتب واحدًا الآن عبر «كتابة واحد الآن».
summarize-digest-off = فعّل الملخصات من الإعدادات ← الذكاء الاصطناعي المحلي لكتابة ملخص كل يوم.
summarize-digest-build-now = كتابة واحد الآن
summarize-digest-rebuild = كتابته مرة أخرى
summarize-digest-writing = جارٍ كتابة الملخص…
summarize-digest-partial = بعض الأسطر قوالب: لم يتسع الوقت لكتابتها كلها. اكتبه مرة أخرى لإكمالها.
summarize-digest-memory-only = احتوى هذا الملخص على بريد مشفّر، لذا لم يُحفظ إلا ما دام Picacho يعمل. اكتبه مرة أخرى لرؤيته.
summarize-digest-encrypted = يحتوي على بريد مشفّر: محفوظ في الذاكرة فقط، وليس على القرص أبدًا.
summarize-digest-written-by = كُتبت الأسطر والنظرة العامة على هذا الجهاز بواسطة { $service }. يفتح كل سطر محادثته. قد تغفل الملخصات أمورًا أو تسيء قراءتها، وتكرر ما يدّعيه المرسل.
summarize-digest-templates = كُتب مما وجده Picacho بالفعل في بريدك. يفتح كل سطر محادثته.
summarize-digest-couldnt = تعذّرت كتابة الملخص: { $error }
summarize-deleted-model = حُذف { $model }
summarize-delete-sheet-note = تستمر الملخصات بنموذج النظام حيث يوجد؛ وإلا فتطلب تنزيل هذا النموذج مرة أخرى.
