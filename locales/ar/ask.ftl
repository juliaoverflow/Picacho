# Picacho in Arabic: a translation of locales/en/ask.ftl (see that file for each message's comments).

ask-turn-on-first = فعّل أولًا «اسأل بريدك» من الإعدادات ← الذكاء الاصطناعي المحلي.

ask-type-a-question = اكتب سؤالًا.

ask-no-model = لا يوجد بعد نموذج يمكنه الإجابة هنا. أعدّ خادم نماذج، أو نزّل Qwen3 من الملخصات.

ask-empty-answer = لم يقدّم { $model } أي إجابة.

ask-server-bad-address = هذا ليس عنوان خادم. استخدم http:// أو https:// مع اسم المضيف، مثل http://127.0.0.1:11434.

ask-server-off = لا تسمح مؤسستك بإرسال البريد إلى خوادم النماذج.

ask-server-internet = هذا الخادم على الإنترنت. لا يمكن استخدام إلا الخوادم الموجودة على هذا الجهاز أو على شبكتك الخاصة.

ask-server-not-this-computer = لا يمكن هنا استخدام إلا خادم نماذج على هذا الجهاز.

ask-server-unresolved = تعذّر العثور على اسم هذا الخادم.

ask-server-unreachable = تعذّر الوصول إلى خادم النماذج.

ask-server-answered = ردّ خادم النماذج بالرمز { $status }.

ask-server-unreadable = تعذّرت قراءة ردّ خادم النماذج.

ask-server-choose-a-model = اختر نموذجًا.

ask-server-bad-key = لا يمكن استخدام هذا المفتاح.

ask-server-kind-other = خادم آخر

ask-policy-sets-no-model-servers = لا يُرسل البريد أبدًا إلى خوادم النماذج.

ask-policy-sets-model-servers-here = لا يمكن استخدام إلا خوادم النماذج الموجودة على هذا الجهاز.

ask-policy-invalid-model-servers = إعداد السياسة { $key } غير صالح، لذا لا يُرسل شيء إلى خوادم النماذج.

ask-inbox-ask-your-inbox = اسأل بريدك

ask-inbox-palette-keywords = سؤال إجابة ذكاء اصطناعي بحث بريد

ask-inbox-placeholder = اسأل عن بريدك، مثل «متى يتجدد تأمين سيارتي؟»

ask-inbox-ask = اسأل

ask-inbox-stop = إيقاف

ask-inbox-caption = تأتي الإجابات من البريد والمرفقات والأحداث والملاحظات على هذا الجهاز، مع رابط إلى مصدر كل معلومة.

ask-inbox-searching = جارٍ البحث في بريدك…

ask-inbox-writing = { $model } يكتب الإجابة…

ask-inbox-writing-plain = جارٍ كتابة الإجابة…

ask-inbox-nothing-found = لا شيء على هذا الجهاز يطابق. جرّب كلمات أخرى.

ask-inbox-uncited = لا تستشهد هذه الإجابة بأي مصدر. تحقّق منها قبل الاعتماد عليها.

ask-inbox-sources = المصادر

ask-inbox-page = الصفحة { $page }

ask-inbox-answered-by = { $count ->
    [one] أجاب { $model } من عنصر واحد على هذا الجهاز.
    [two] أجاب { $model } من عنصرين على هذا الجهاز.
    [few] أجاب { $model } من { $count } عناصر على هذا الجهاز.
    [many] أجاب { $model } من { $count } عنصرًا على هذا الجهاز.
   *[other] أجاب { $model } من { $count } عنصر على هذا الجهاز.
}

ask-inbox-check = قد يحاول البريد تضليل النموذج. تحقّق مما يهمّ في المصادر.

ask-inbox-withheld = { $count ->
    [one] استُبعد عنصر مشفّر واحد عن خادم النماذج.
    [two] استُبعد عنصران مشفّران عن خادم النماذج.
    [few] استُبعدت { $count } عناصر مشفّرة عن خادم النماذج.
    [many] استُبعد { $count } عنصرًا مشفّرًا عن خادم النماذج.
   *[other] استُبعد { $count } عنصر مشفّر عن خادم النماذج.
}

ask-inbox-switch-caption = يجيب عن الأسئلة من البريد والمرفقات والأحداث والملاحظات على هذا الجهاز، مع روابط إلى مصدر كل إجابة.

ask-inbox-who = اطرح سؤالًا

ask-inbox-who-caption = يجيب خادم النماذج إن أُعدّ واحد، وإلا فنموذج Apple أو Gemini Nano أو Qwen3 إن كان على هذا الجهاز. متاح أيضًا في لوحة الأوامر.

ask-inbox-open = افتح «اسأل بريدك»

ask-inbox-use-a-server = استخدام خادم نماذج

ask-inbox-server-caption = Ollama أو llama.cpp أو LM Studio أو خادم آخر بواجهة متوافقة مع OpenAI، على هذا الجهاز أو على شبكتك الخاصة. لا يذهب البريد المشفّر إلا إلى خادم على هذا الجهاز.

ask-inbox-server-caption-here = Ollama أو llama.cpp أو LM Studio أو خادم آخر بواجهة متوافقة مع OpenAI، على هذا الجهاز.

ask-inbox-server-kind = الخادم

ask-inbox-address = العنوان

ask-inbox-address-caption = اتركه فارغًا لاستخدام عنوان الخادم المعتاد على هذا الجهاز. لخادم على شبكتك أو tailnet: عنوانه هناك، مثل http://192.168.1.20:11434.

ask-inbox-model = النموذج

ask-inbox-find-models = البحث عن النماذج

ask-inbox-no-models = لا يعرض الخادم أي نموذج.

ask-inbox-key = المفتاح

ask-inbox-key-caption = فقط إن طلبه الخادم. يُحفظ في سلسلة مفاتيح النظام.

ask-inbox-key-kept = هناك مفتاح محفوظ في سلسلة مفاتيح النظام. اكتب مفتاحًا آخر لاستبداله.

ask-inbox-key-placeholder = المفتاح

ask-inbox-forget-key = نسيان المفتاح

ask-inbox-context = السياق

ask-inbox-context-caption = مقدار ما يقرؤه النموذج دفعة واحدة. الأكبر يجد أكثر، إن كان الخادم مُعدًّا لذلك.

ask-inbox-context-k = { $size }K

ask-inbox-save = حفظ

ask-inbox-saving = جارٍ الحفظ…

ask-inbox-server-saved = تم الحفظ.

ask-server-service-name = خادم النماذج الخاص بك

ask-server-private = لا يُرسل البريد المشفّر إلى خادم نماذج على حاسوب آخر، ولا شيء على هذا الجهاز يلخّصه.

ask-inbox-server-summaries = استخدامه للملخصات

ask-inbox-server-summaries-caption = يُرسل البريد الجديد إلى الخادم لتلخيصه عند وصوله. البريد المشفّر إلى خادم على هذا الجهاز فقط.

ask-inbox-server-writing = استخدامه للمساعدة في الكتابة

ask-inbox-server-writing-caption = تُرسل مسودتك والرسالة التي تردّ عليها إلى الخادم عندما تطلب المساعدة. البريد المشفّر إلى خادم على هذا الجهاز فقط.
