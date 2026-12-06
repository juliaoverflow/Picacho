# Picacho in Arabic: a community translation of locales/en/local-ai.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

local-ai-hide-code = إخفاء الرمز
local-ai-show-code = إظهار الرمز
local-ai-copy-code = نسخ الرمز
local-ai-this-messages-sign-in-code-is = رمز تسجيل الدخول في هذه الرسالة ظاهر.
local-ai-this-messages-sign-in-code-is-2 = رمز تسجيل الدخول في هذه الرسالة مخفي.
local-ai-code-copied = تم نسخ الرمز
local-ai-code-copied-cleared-after = { $minutes ->
        [one] تم نسخ الرمز. سيُمسح من الحافظة بعد دقيقة واحدة.
        [two] تم نسخ الرمز. سيُمسح من الحافظة بعد دقيقتين.
        [few] تم نسخ الرمز. سيُمسح من الحافظة بعد { $minutes } دقائق.
        [many] تم نسخ الرمز. سيُمسح من الحافظة بعد { $minutes } دقيقة.
       *[other] تم نسخ الرمز. سيُمسح من الحافظة بعد { $minutes } دقيقة.
    }
local-ai-code-not-copied = لا يبدو هذا رمز تسجيل دخول، لذا لم يُنسخ. أظهر الرمز لتنسخه بنفسك.
local-ai-the-code-model-isnt-ready = نموذج رموز تسجيل الدخول ليس جاهزًا بعد، لذا لا يمكن استخراج الرمز. أظهر الرمز لتنسخه بنفسك.
local-ai-picacho-forgot-which-replies-you-chose = نسي Picacho الردود التي اخترتها والتي رفضتها
local-ai-deleted-the = حُذف { $to_lowercase }
local-ai-try-again = حاول مرة أخرى
local-ai-local-ai = الذكاء الاصطناعي المحلي
local-ai-turning-this-off-deletes-every-model = يؤدي إيقاف هذا إلى حذف كل نموذج نزّله.
local-ai-features = الميزات
local-ai-hide-sign-in-codes = إخفاء رموز تسجيل الدخول
local-ai-find-two-factor-verification-and-sign = إظهار رموز تسجيل الدخول بصيغة { $b }{ $b }{ $b }{ $b }{ $b }{ $b } في المواضيع والإشعارات. حجم التنزيل { $size }.
local-ai-understand-typed-dates = فهم التواريخ المكتوبة
local-ai-type-when-to-snooze-a-message = غفوة الرسالة أو إرسالها لاحقًا بعبارات مثل «غدًا الساعة 6». حجم التنزيل { $size }.
local-ai-find-tracking-numbers = العثور على أرقام التتبع
local-ai-confirm-the-tracking-numbers-found-in = رصد أرقام التتبع بدقة أكبر. حجم التنزيل { $size }.
local-ai-suggest-replies = اقتراح الردود
local-ai-offer-a-few-short-replies-under = تقديم ردود قصيرة أسفل البريد الوارد. حجم التنزيل { $size }.
local-ai-picacho-remembers-which-suggested-replies-you = يتذكر Picacho الردود المقترحة التي تختارها.
local-ai-picacho-remembers-which-suggested-replies-you-2 = يتذكر Picacho الردود المقترحة التي تختارها، و{ $hidden } التي رفضتها.
local-ai-forget = نسيان
local-ai-models = النماذج
local-ai-on-this-computer = { $size } على هذا الجهاز.
local-ai-installing = جارٍ التثبيت…
local-ai-downloading-of = جارٍ التنزيل… { $percent }٪ من { $size }
local-ai-installed = مثبّت · { $size }
local-ai-not-installed-download = غير مثبّت · حجم التنزيل { $size }
local-ai-used-by = { $detail } · يستخدمه { $features }
local-ai-delete-model = @حذف النموذج
local-ai-delete-the = هل تريد حذف { $model } ({ $size })؟
local-ai-deleting-it-turns-off-these-features = { $count ->
        [one] يؤدي حذفه إلى إيقاف هذه الميزة:
        [two] يؤدي حذفه إلى إيقاف هاتين الميزتين:
        [few] يؤدي حذفه إلى إيقاف هذه الميزات:
        [many] يؤدي حذفه إلى إيقاف هذه الميزات:
       *[other] يؤدي حذفه إلى إيقاف هذه الميزات:
    }
local-ai-turning-the-feature-on-again-downloads = يؤدي تشغيل الميزة مجددًا إلى تنزيل النموذج مرة أخرى.
local-ai-cancel = إلغاء
local-ai-delete = حذف
local-ai-delete-model-2 = حذف النموذج
local-ai-mb = { $mb } ميغابايت
local-ai-sort-the-inbox = فرز الوارد
local-ai-sort-the-inbox-caption = يقرأ نموذج بحجم { $size } مرسل كل رسالة وموضوعها ومعاينتها لاختيار فئة وارد الرسالة حيث لا تكون القواعد متأكدة، ويتعلم من البريد الذي تنقله
local-ai-picacho-learned-from-messages-you-moved = { $count ->
        [one] تعلّم Picacho من رسالة واحدة نقلتها إلى فئة أخرى.
        [two] تعلّم Picacho من رسالتين نقلتهما إلى فئة أخرى.
        [few] تعلّم Picacho من { $count } رسائل نقلتها إلى فئة أخرى.
        [many] تعلّم Picacho من { $count } رسالة نقلتها إلى فئة أخرى.
       *[other] تعلّم Picacho من { $count } رسالة نقلتها إلى فئة أخرى.
    }
local-ai-picacho-forgot-how-you-sorted = نسي Picacho ما تعلمه من البريد الذي نقلته.
local-ai-translation = الترجمة
local-ai-ocr-text-in-pictures = النص في الصور
local-ai-ocr-read-text-in-pictures = قراءة النص في الصور والمسوحات
local-ai-ocr-read-text-in-pictures-caption = تقرأ Tesseract على هذا الجهاز المرفقات التي هي صور وملفات PDF التي هي مسوحات ضوئية، حتى يجد البحث كلماتها. لا يُنزَّل شيء ولا يغادر شيء الجهاز؛ ويُقرأ البريد الموجود هنا في الخلفية.
local-ai-ocr-looking = جارٍ البحث عن Tesseract…
local-ai-ocr-found = Tesseract { $version }، يقرأ { $languages }.
local-ai-ocr-not-found = Tesseract غير مثبّت. ثبّته بمدير الحزم لديك (tesseract-ocr)، أو Homebrew (brew install tesseract)، أو مثبّته لنظام Windows، ثم أعد تشغيل Picacho، أو سمِّ البرنامج في { $variable }.
local-ai-semantic-search = البحث بالمعنى
local-ai-semantic-search-caption = يجد نموذج بحجم { $size } البريد المتعلق بما تبحث عنه، لا البريد الذي يحتوي على كلماته فقط: فعبارة «تأكيد رحلة جوية من الخريف الماضي» تجد حجز شركة الطيران في أكتوبر. يُقرأ موضوع كل رسالة ونصها مرة واحدة، في الخلفية.
local-ai-semantic-ready = { $count ->
        [one] يمكن العثور على رسالة واحدة بالمعنى.
        [two] يمكن العثور على الرسالتين بالمعنى.
        [few] يمكن العثور على جميع الرسائل، وعددها { $shown }، بالمعنى.
        [many] يمكن العثور على جميع الرسائل، وعددها { $shown }، بالمعنى.
       *[other] يمكن العثور على جميع الرسائل، وعددها { $shown }، بالمعنى.
    }
local-ai-semantic-indexing = { $count ->
        [one] جارٍ قراءة الرسائل للبحث بالمعنى: { $done } من { $shown }…
        [two] جارٍ قراءة الرسائل للبحث بالمعنى: { $done } من { $shown }…
        [few] جارٍ قراءة الرسائل للبحث بالمعنى: { $done } من { $shown }…
        [many] جارٍ قراءة الرسائل للبحث بالمعنى: { $done } من { $shown }…
       *[other] جارٍ قراءة الرسائل للبحث بالمعنى: { $done } من { $shown }…
    }
local-ai-writing-help = المساعدة في الكتابة
local-ai-writing-help-me-write = ساعدني في الكتابة
local-ai-writing-help-me-write-caption = في نافذة الكتابة، يقترح ردودًا، ويحوّل الملاحظات إلى رسالة كاملة، ويغيّر نبرة المسودة ويدققها لغويًا. يعمل على هذا الجهاز: لا يُرسل ما تكتبه إلى أي مكان ولا يُحتفظ به. ولا يعمل شيء حتى تطلب ذلك.
local-ai-writing-who = من يساعد
local-ai-writing-checking = جارٍ فحص ما على هذا الجهاز…
local-ai-writing-ready = يساعد { $service } في الكتابة بـ{ $language }.
local-ai-writing-plan-download = نزّل { $model } أدناه للحصول على مساعدة في الكتابة بـ{ $language }.
local-ai-writing-unavailable = لا شيء على هذا الجهاز يساعد في الكتابة بـ{ $language }.
local-ai-writing-replies-on-open = اقتراح ردود عند البدء بالرد
local-ai-writing-replies-on-open-caption = عندما ترد على رسالة ولم تكتب شيئًا بعد، يُقترح بضعة ردود قصيرة. ويشغّل كل اقتراح النموذج على هذا الجهاز.
