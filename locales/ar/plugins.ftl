# Picacho in Arabic: a translation of locales/en/plugins.ftl
# (see that file for each message's comments).

plugins-title = الإضافات
plugins-intro = تضيف الإضافات تبويبًا بجانب الرسالة، وشارات إلى الرسائل، وأزرارًا إلى نافذة الكتابة. تعمل كل إضافة معزولة عن ملفاتك وتطبيقاتك، ولا تحصل إلا على ما تطلبه أدناه.
plugins-none = لا توجد إضافات بعد. ثبّت إضافة من ملف zip الخاص بها، أو ضع مجلدها في { $path }.
plugins-none-phone = لا توجد إضافات بعد. ثبّت إضافة من ملف zip الخاص بها.
plugins-install = تثبيت إضافة…
plugins-show-folder = إظهار المجلد
plugins-installed = تم تثبيت { $name }. اسمح بها أدناه لاستخدامها.
plugins-problems = غير مثبّتة
plugins-cant-read = { $id }: { $why }
plugins-adds = تضيف { $slots }.
plugins-adds-panel = تبويبًا بجانب الرسائل
plugins-adds-badges = شارات على الرسائل
plugins-adds-buttons = { $count ->
        [zero] لا أزرار في نافذة الكتابة
        [one] زرًا في نافذة الكتابة
        [two] زرّين في نافذة الكتابة
        [few] { $count } أزرار في نافذة الكتابة
        [many] { $count } زرًا في نافذة الكتابة
       *[other] { $count } زر في نافذة الكتابة
    }
plugins-newer-manifest = صُنعت لإصدار أحدث من Picacho (إصدار البيان { $version }).
plugins-needs-newer-picacho = تحتاج إلى Picacho { $version } أو أحدث.
plugins-adds-rules = { $count ->
        [zero] لا إجراءات للقواعد
        [one] إجراءً للقواعد
        [two] إجراءين للقواعد
        [few] { $count } إجراءات للقواعد
        [many] { $count } إجراءً للقواعد
       *[other] { $count } إجراء للقواعد
    }
plugins-optional = اختياري
plugins-ask-title = السماح بالمزيد لـ { $name }؟
plugins-ask-body = تطلب: { $asks }.
plugins-ask-allow = سماح
plugins-version = الإصدار { $version }.
plugins-by = من { $author }.
plugins-version-by = الإصدار { $version }، من { $author }.
plugins-changed = حُدّثت أو تطلب المزيد منذ أن سمحت بها. اسمح بها مجددًا لاستخدامها.
plugins-permissions = الأذونات
plugins-asks-nothing = لا شيء غير ما تضيفه.
plugins-sees-envelope = رؤية مُرسِل الرسائل ومستلميها ومواضيعها وتواريخها
plugins-reads-text = قراءة نص الرسالة التي تفتحها
plugins-reads-draft = قراءة ما تكتبه عند الضغط على أزرارها
plugins-writes-mark = تعليم الرسائل كمقروءة أو غير مقروءة
plugins-writes-star = تمييز الرسائل بنجمة
plugins-writes-label = إضافة تسميات إلى الرسائل
plugins-writes-note = الإضافة إلى ملاحظات الرسائل
plugins-writes-compose = الكتابة في الرسالة التي تنشئها
plugins-connects-to = الاتصال بـ { $hosts }
plugins-accounts = الحسابات التي تراها
plugins-settings = الإعدادات
plugins-edit-settings = تعديل الإعدادات
plugins-save = حفظ
plugins-cancel = إلغاء
plugins-settings-saved = حُفظت الإعدادات.
plugins-secret-saved = محفوظ
plugins-not-set = غير محدد
plugins-setting-too-long = هذا الإعداد طويل جدًا.
plugins-remove = إزالة
plugins-remove-title = إزالة { $name }؟
plugins-remove-body = ستُحذف أيضًا إعداداتها وما حفظته على هذا الجهاز.
plugins-panel-empty = لا شيء لعرضه لهذه الرسالة.
plugins-try-again = إعادة المحاولة
plugins-turned-off = أوقفت مؤسستك الإضافات.
plugins-not-installed = لا توجد إضافة { $id } مثبّتة.
plugins-not-allowed = { $name } غير مسموح بها على هذا الجهاز.
plugins-not-for-account = { $name } غير مسموح لها برؤية بريد هذا الحساب.
plugins-changed-while-read = تغيّرت { $name } أثناء قراءتها. حاول مجددًا.
plugins-bad-answer = ردّت { $name } بشيء لا يستطيع Picacho استخدامه.
plugins-too-much-work = استغرقت { $name } وقتًا طويلًا فأُوقفت.
plugins-failed = توقفت { $name } بسبب خطأ.
plugins-not-a-package = هذه ليست حزمة إضافة. تحتاج إلى plugin.json و plugin.wasm.
plugins-package-too-large = هذه الإضافة كبيرة جدًا.
plugins-bad-manifest = لا يمكن استخدام ملف plugin.json الخاص بها: { $why }
plugins-bad-module = لا يمكن تشغيل ملف plugin.wasm الخاص بها: { $why }
