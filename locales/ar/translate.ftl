# Picacho in Arabic: a community translation of locales/en/translate.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

manage-translate-not-agreed = لن يرسل Picacho بريدًا إلى { $service } حتى تسمح بذلك.
manage-translate-unavailable = لا شيء على هذا الجهاز يترجم بين هاتين اللغتين.
manage-translate-incomplete = لم يترجم { $service } الرسالة كلها.
manage-translate-couldnt-reach = تعذّر الوصول إلى { $service }.
manage-translate-key-refused = رفض { $service } مفتاح API الخاص به.
manage-translate-key-needed = يطلب { $service } مفتاح API: اضبط { $variable } في الإعدادات ← المطوّر.
manage-translate-quota = استنفد مفتاح API الخاص بـ { $service } حصته حاليًا.
manage-translate-busy = يتلقى { $service } طلبات كثيرة جدًا الآن. حاول مرة أخرى لاحقًا.
manage-translate-answered = ردّ { $service } بالخطأ { $status }.
manage-translate-answered-with = ردّ { $service } بالخطأ { $status }: { $message }
manage-translate-system-failed = تعذّر على { $service } ترجمة الرسالة.
manage-translate-model-wont-load = لا يُحمَّل نموذج الترجمة { $model }. احذفه ونزّله مرة أخرى.
translate-this-message-is-in = هذه الرسالة بـ{ $language }.
translate-translate = ترجمة
translate-always-translate = ترجمة { $language } دائمًا
translate-never-translate = عدم ترجمة { $language } أبدًا
translate-translating-from = جارٍ الترجمة من { $language }…
translate-allow = السماح لـ { $service }
translate-download-instead = تنزيل نموذج بدلًا من ذلك ({ $size })
translate-sends-to = ترجمة هذه الرسالة بـ{ $language } تُرسلها إلى { $service } ({ $host }).
translate-needs-download = تتطلب الترجمة من { $language } على هذا الجهاز نموذج Envoy Translate الخاص بها (حجم التنزيل { $size }).
translate-download = تنزيل
translate-downloading = جارٍ تنزيل نموذج ترجمة { $language }… { $percent }٪
translate-original-in = عرض الأصل، بـ{ $language }.
translate-translated-from = تُرجمت من { $language } بواسطة { $service }.
translate-show-translation = إظهار الترجمة
translate-show-original = إظهار الأصل
translate-couldnt = تعذّرت ترجمة هذه الرسالة بـ{ $language }: { $error }
translate-try-again = حاول مرة أخرى
translate-nothing-translates = هذه الرسالة بـ{ $language }، ولا شيء على هذا الجهاز يترجمها بعد.
translate-nothing-translates-keys = هذه الرسالة بـ{ $language }. ليس لدى Picacho نموذج ترجمة لها بعد، ولا خدمة ترجمة مُعدّة: اضبط { $variables } في الإعدادات ← المطوّر (أو في بيئة Picacho) لاستخدام واحدة.
translate-translation = الترجمة
translate-translate-mail = ترجمة البريد
translate-translate-mail-caption = عرض ترجمة الرسائل المكتوبة بلغات لا تقرؤها. يؤدي إيقاف هذا إلى حذف نماذج الترجمة التي نزّلها Picacho.
translate-into = الترجمة إلى
translate-into-system = لغة نظامك
translate-target-system = لغة النظام ({ $language })
translate-always-title = الترجمة دائمًا
translate-always-caption = تُترجم الرسائل بهذه اللغات فور فتحها.
translate-never-title = عدم عرض الترجمة
translate-never-caption = اللغات التي تقرؤها إلى جانب { $language }.
translate-add = إضافة
translate-services = من يترجم
translate-services-caption = تُجرَّب بهذا الترتيب: أول خدمة تعرف لغة الرسالة تترجمها. ولا يُرسَل البريد المشفّر إلى أي مكان أبدًا.
translate-pill-on-device = على هذا الجهاز
translate-pill-sends = يرسل البريد إلى { $host }
translate-asks-first = يسأل أولًا
translate-stop-allowing = إيقاف السماح
translate-services-need-keys = اضبط { $variables } في الإعدادات ← المطوّر (أو في بيئة Picacho) للترجمة بخدمات أكثر.
translate-models = Envoy Translate
translate-own-models = استخدامها أولًا
translate-own-models-caption = الترجمة على هذا الجهاز باستخدام Envoy Translate قبل ترجمة النظام والخدمات.
translate-models-caption = كل لغة تُنزَّل تترجم إلى { $language }، بنحو 80 ميغابايت.
translate-download-language = تنزيل لغة
translate-language-size = { $language } · { $size }
translate-none-downloaded = لم تُنزَّل لغات بعد.
translate-no-models-into = لا يترجم Envoy Translate إلى { $language } بعد.
translate-no-models-here = ليس في هذا الإصدار من Picacho نماذج Envoy Translate لتنزيلها بعد.
translate-model-downloading = جارٍ التنزيل… { $percent }٪
translate-delete = حذف
translate-models-credit = نماذج الترجمة الخاصة بـ Picacho، على هذا الجهاز. مبنية على نماذج OPUS-MT من Helsinki-NLP (Apache-2.0) ونماذج مشروع HPLT (CC-BY-4.0)، حوّلها Picacho إلى 8 بتات.
translate-local-ai-link = إعدادات الذكاء الاصطناعي المحلي
translate-mb = { $mb } ميغابايت
translate-local-ai-off = متوقف. يترجم Envoy Translate، نماذج الترجمة الخاصة بـ Picacho، البريد على هذا الجهاز، وتُنزَّل لكل لغة.
translate-local-ai-none = لم تُنزَّل لغات Envoy Translate.
translate-local-ai-downloaded = { $count ->
    [one] نُزّلت لغة واحدة، { $size } ميغابايت
    [two] نُزّلت لغتان، { $size } ميغابايت
    [few] نُزّلت { $count } لغات، { $size } ميغابايت
    [many] نُزّلت { $count } لغة، { $size } ميغابايت
   *[other] نُزّلت { $count } لغة، { $size } ميغابايت
}
translate-open-settings = إعدادات الترجمة
