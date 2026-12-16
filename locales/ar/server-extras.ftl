# Picacho in Arabic: a community translation of locales/en/server-extras.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

server-extras-show = إظهار
server-extras-save = حفظ
server-extras-remove = إزالة
server-extras-cancel = إلغاء
server-extras-edit = تحرير
server-extras-check = تحقق
server-extras-folder-notes = ملاحظات المجلدات
server-extras-folder-notes-caption = ملاحظات يحتفظ بها الخادم عن مجلدات هذا الحساب، تُكتب هنا أو في تطبيقات بريد أخرى.
server-extras-no-folder-has-a-note = لا ملاحظة لأي مجلد.
server-extras-junk-filter = عامل تصفية للبريد المنقول إلى غير الهام
server-extras-junk-filter-caption = عامل تصفية على الخادم (باسمه) يُشغَّل كلما نُقل بريد إلى غير الهام، مثل عامل تصفية يُعلّم مرشّح البريد العشوائي في الخادم.
server-extras-junk-filter-now = يشغّل الخادم «{ $script }» كلما نُقل بريد إلى غير الهام.
server-extras-filter-name = اسم عامل التصفية
server-extras-write-the-filters-name = اكتب اسم عامل التصفية أولًا.
server-extras-junk-filter-saved = يعمل عامل التصفية الآن على البريد المنقول إلى غير الهام.
server-extras-junk-filter-removed = لا يعمل أي عامل تصفية الآن على البريد المنقول إلى غير الهام.
server-extras-saved-searches-on-the-server = عمليات البحث المحفوظة على الخادم
server-extras-saved-searches-caption = عمليات بحث محفوظة على خادم هذا الحساب، حيث تجدها تطبيقات البريد الأخرى أيضًا: انسخ عمليات بحثك المحفوظة إليه، وشغّل إحداها على مجلد من قائمة التصفية في قائمة الرسائل.
server-extras-copy-to-server = نسخ إلى الخادم
server-extras-copied-searches = { $n ->
        [one] نُسخت عملية بحث واحدة إلى الخادم.
        [two] نُسخت عمليتا بحث إلى الخادم.
        [few] نُسخت { $n } عمليات بحث إلى الخادم.
        [many] نُسخت { $n } عملية بحث إلى الخادم.
       *[other] نُسخت { $n } عملية بحث إلى الخادم.
    }
server-extras-mail-waiting-at-a-relay = بريد ينتظر عند مرحِّل
server-extras-relay-caption = لنطاق لا يكون خادم بريده متصلًا دائمًا: ينتظر بريده عند خادم الصادر لهذا الحساب. اكتب النطاقات، مفصولة بفواصل.
server-extras-relay-domains-now = ينتظر البريد الموجّه إلى { $domains } عند خادم الصادر لهذا الحساب.
server-extras-relay-domains-saved = حُفظت نطاقات المرحِّل.
server-extras-ask-to-send-it = اطلب إرساله
server-extras-take-it-now = استلمه الآن
server-extras-the-relay-is-sending-it = يرسل المرحِّل البريد المنتظر.
server-extras-took-relayed-mail = { $n ->
        [0] لم يكن هناك بريد ينتظر.
        [one] استُلمت رسالة واحدة إلى الوارد.
        [two] استُلمت رسالتان إلى الوارد.
        [few] استُلمت { $n } رسائل إلى الوارد.
        [many] استُلمت { $n } رسالة إلى الوارد.
       *[other] استُلمت { $n } رسالة إلى الوارد.
    }
server-extras-add-note = إضافة ملاحظة
server-extras-note = ملاحظة
server-extras-the-server-kept-no-note = لم يحتفظ الخادم بالملاحظة.
server-extras-read-again = إعادة القراءة
server-extras-no-searches-are-kept-on-the-server = لا توجد عمليات بحث محفوظة على خادم هذا الحساب بعد.
server-extras-kept-search-in-menu = على الخادم: { $name }
server-extras-shared-search-in-menu = مشترك على الخادم: { $name }
server-extras-shared-with-everyone = مشترك مع الجميع
server-extras-the-server-kept-the-search = لم يزل الخادم عملية البحث.
server-extras-search-removed-from-the-server = أُزيلت «{ $name }» من الخادم.

server-extras-domain-health-for = حالة النطاق { $domain }
server-extras-domain-health-caption = يفحص سجلات DNS التي تتيح لخوادم البريد الأخرى الوثوق ببريد نطاقك وتسليمه إليه بأمان: SPF وDKIM وDMARC وMX وMTA-STS وDANE وTLS-RPT وBIMI ودليل مفاتيح الويب (WKD).
server-extras-health-check = الفحص
server-extras-health-result = النتيجة
server-extras-health-details = التفاصيل
server-extras-health-good = جيد
server-extras-health-weak = يمكن تقويته
server-extras-health-bad = يحتاج إلى انتباه
server-extras-health-absent = غير مُعَدّ
server-extras-health-unknown = تعذّر الفحص

server-extras-links-to-your-mail = روابط إلى بريدك

server-extras-links-caption = روابط أنشأها الخادم لتتمكن خوادم أخرى من قراءة رسائلك، مثل إرسال مرفقات كبيرة. إلغاؤها يوقف جميعها.

server-extras-revoke-links = إلغاء الروابط

server-extras-links-revoked = أُلغيت كل الروابط إلى بريدك.

server-extras-storage-limits = حدود التخزين

server-extras-storage-limits-caption = مقدار البريد الذي يحتفظ به الخادم لهذا الحساب. اكتب حدًا جديدًا بالميغابايت، أو اتركه فارغًا لعدم وجود حد.

server-extras-no-storage-limits = لا توجد حدود تخزين لهذا الحساب على الخادم.

server-extras-whole-account = الحساب كاملًا

server-extras-storage-limit-now = { $used } من { $limit }

server-extras-no-storage-limit = بلا حد

server-extras-set-limit = ضبط الحد

server-extras-write-a-limit-in-mb = اكتب الحد كعدد صحيح بالميغابايت.

server-extras-storage-limit-set = تم تغيير حد التخزين.
