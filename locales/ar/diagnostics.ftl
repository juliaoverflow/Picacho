# Picacho in Arabic: a community translation of locales/en/diagnostics.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

diagnostics-title = تشخيص المزامنة
diagnostics-intro = كيف جرت اتصالات Picacho بخوادم كل حساب: ما تقول الخوادم إنها تدعمه (ووثائق RFC التي تعرّفه)، وكيف أُمّنت الاتصالات، وكيف جرت المزامنات الأخيرة.
diagnostics-no-accounts = أضف حسابًا لترى تشخيصه.
diagnostics-loading = جارٍ التحميل…
diagnostics-refresh = تحديث
diagnostics-copy-summary = نسخ الملخص
diagnostics-summary-copied = نُسخ الملخص دون كلمات مرور أو رموز مميزة أو عناوينك
diagnostics-overview = نظرة عامة
diagnostics-provider = المزوّد
diagnostics-sign-in = تسجيل الدخول
diagnostics-sign-in-password = كلمة المرور
diagnostics-sign-in-oauth = تسجيل الدخول في المتصفح (OAuth)
diagnostics-sign-in-kerberos = Kerberos
diagnostics-sign-in-certificate = شهادة العميل
diagnostics-sign-in-app-password = كلمة مرور التطبيق
diagnostics-last-success = آخر مزامنة ناجحة
diagnostics-never = أبدًا
diagnostics-last-error = آخر خطأ
diagnostics-none = لا شيء
diagnostics-runs = المزامنات والإرسالات الأخيرة
diagnostics-failures = فشلت
diagnostics-failing-now = إخفاقات متتالية
diagnostics-median = مدة المزامنة المعتادة
diagnostics-slowest = أبطأ مزامنة
diagnostics-servers = الخوادم
diagnostics-role-incoming = البريد الوارد
diagnostics-role-outgoing = البريد الصادر
diagnostics-role-api = واجهة برمجة البريد
diagnostics-role-identity = البريد الصادر لـ { $address }
diagnostics-role-other = اتُّصل به أيضًا
diagnostics-security-tls = TLS
diagnostics-security-starttls = STARTTLS
diagnostics-last-connection = آخر اتصال
diagnostics-not-connected-yet = لم يُرصد أي اتصال بعد. سيُسجَّل في المرة القادمة التي يتصل فيها Picacho.
diagnostics-handshake-failed = فشلت مصافحة TLS: { $error }
diagnostics-verified = الشهادة موثّقة
diagnostics-by-exception = مقبولة باستثناء للشهادة
diagnostics-client-certificate = قُدّمت شهادة العميل الخاصة بك
diagnostics-seen = رُصد في { $when }
diagnostics-certificate = الشهادة
diagnostics-issued-by = صادرة عن { $issuer }
diagnostics-valid-until = صالحة حتى { $date }
diagnostics-expired = انتهت صلاحيتها في { $date }
diagnostics-capabilities = الإمكانات
diagnostics-not-heard-yet = لم تُعرف بعد. ستُسجَّل في المرة القادمة التي يسجّل فيها Picacho الدخول.
diagnostics-sasl = طرق تسجيل الدخول المعروضة
diagnostics-detail-greeting = التحية
diagnostics-detail-before-sign-in = قبل تسجيل الدخول فقط
diagnostics-detail-software = برنامج الخادم
diagnostics-detail-push = الإشعارات الفورية
diagnostics-recent-syncs = المزامنات الأخيرة
diagnostics-no-runs = لم تُسجَّل أي مزامنة بعد.
diagnostics-run-sync = مزامنة
diagnostics-run-send = إرسال
diagnostics-run-ok = تمّ
diagnostics-run-retried = جُرّبت مرتين
diagnostics-checks = فحوص الأمان
diagnostics-checks-caption = يتصل بكل خادم ليفحص TLS الخاص به وشهادته، ويسأل DNS عن سجلات DANE الخاصة به وعن سجلات MX وMTA-STS وTLS-RPT لنطاق بريدك. لا يُرسَل إلا ما يلزم لذلك: لا كلمة مرور ولا بريد.
diagnostics-run-checks = إجراء الفحوص
diagnostics-checking = جارٍ الفحص…
diagnostics-checked-at = فُحص في { $when }
diagnostics-refused = مرفوض: { $error }
diagnostics-problems = المشكلات
diagnostics-chain = الشهادات التي عرضها الخادم
diagnostics-dnssec-secure = موقّع بـ DNSSEC
diagnostics-dnssec-insecure = غير موقّع بـ DNSSEC
diagnostics-dnssec-bogus = فشل التحقق من DNSSEC
diagnostics-dane-none = لا توجد سجلات TLSA
diagnostics-dane-unsigned = توجد سجلات TLSA لكنها غير موقّعة بـ DNSSEC، فلا يُعتدّ بها
diagnostics-dane-bogus = سجلات TLSA لا تجتاز التحقق من DNSSEC
diagnostics-dane-matched = تطابق شهادة الخادم ({ $record })
diagnostics-dane-mismatch = لا يطابق أي سجل TLSA شهادة الخادم
diagnostics-dane-unusable = لا يوجد بين سجلات TLSA نوع يعرّفه DANE
diagnostics-dane-not-compared = تعذّر رؤية شهادة الخادم للمقارنة بها
diagnostics-domain = نطاق البريد { $domain }
diagnostics-domain-caption = كيف تسلّمك الخوادم الأخرى البريد.
diagnostics-mx = خوادم البريد (MX)
diagnostics-mx-none = لا توجد سجلات MX
diagnostics-mta-sts-none = لا توجد سياسة MTA-STS منشورة
diagnostics-mta-sts-no-policy = سجل MTA-STS منشور، لكن تعذّر العثور على سياسته
diagnostics-mta-sts-enforce = مفروضة
diagnostics-mta-sts-testing = للاختبار فقط
diagnostics-mta-sts-off = معطّلة
diagnostics-mta-sts-covers-all = تذكر السياسة كل مضيفي MX
diagnostics-mta-sts-uncovered = لا تذكر السياسة مضيفي MX هؤلاء: { $hosts }
diagnostics-tls-rpt-none = لا يطلب تقارير TLS
diagnostics-mx-dane-usable = محمي بـ DANE
diagnostics-mx-dane-none = لا توجد سجلات DANE صالحة للاستخدام
diagnostics-rejections = شهادات رُفضت مؤخرًا
diagnostics-export-title = حزمة التشخيص
diagnostics-export-caption = ملف ZIP لإرفاقه ببلاغ عن خلل: ما تعرضه هذه الصفحة لكل حساب، والفحوص التي أجريتها، ورسائل سجل Picacho نفسه. تُستبعد كلمات المرور والرموز المميزة وعناوينك وأسماؤك وأسماء مجلداتك وكل البريد.
diagnostics-export = تصدير حزمة التشخيص المنقّحة
diagnostics-exported = حُفظت حزمة التشخيص
diagnostics-clear-title = مسح التشخيص المسجّل
diagnostics-clear-caption = ينسى المزامنات المسجّلة لكل حساب وما عُرف عن خوادمه. تُسجَّل المزامنات من الآن فصاعدًا من جديد.
diagnostics-clear-body = تُنسى المزامنات المسجّلة لكل حساب وأخطاؤها وما عُرف عن خوادمه. لا يتغيّر بريدك ولا إعداداتك.
diagnostics-clear = مسح
diagnostics-cleared = مُسح التشخيص المسجّل

diagnostics-health-mx-null = لا يستقبل بريدًا (MX فارغ)
diagnostics-health-spf-none = لا يوجد سجل SPF: لا يستطيع المستقبِلون معرفة الخوادم المسموح لها بالإرسال باسم هذا النطاق
diagnostics-health-spf-lookups-ok = استعلامات DNS: { $n } من 10 يتتبّعها المستقبِلون
diagnostics-health-spf-lookups = استعلامات DNS: { $n }؛ يتتبّع المستقبِلون 10 ويعدّون الباقي فشلًا
diagnostics-health-spf-neutral-all = ينتهي بـ «?all»: بريد الخوادم الأخرى محايد لا فاشل
diagnostics-health-spf-several = أكثر من سجل SPF: يعدّها المستقبِلون جميعًا فاشلة
diagnostics-health-spf-ptr = يستخدم «ptr» الذي يُطلب من المستقبِلين عدم الاعتماد عليه
diagnostics-health-spf-no-all = لا ينتهي بـ «-all» أو «~all»: بريد الخوادم الأخرى محايد
diagnostics-health-spf-pass-all = «+all» يُجيز أي خادم
diagnostics-health-spf-missing-include = النطاق { $domain } مُضمَّن لكنه لا ينشر سجل SPF
diagnostics-health-spf-unknown = لا يستطيع المستقبِلون قراءة «{ $term }»
diagnostics-health-dkim-none = لم يُعثر على مفتاح DKIM (المحدِّدات المُجرَّبة: { $n }، من بريدك وتقارير DMARC الخاصة به والمحدِّدات الشائعة)
diagnostics-health-dkim-broken = { $selector }: تتعذّر قراءة المفتاح
diagnostics-health-dkim-revoked = { $selector }: مُلغى (مفتاح فارغ)
diagnostics-health-dkim-testing = { $selector }: قيد الاختبار (t=y)، فتُعدّ تواقيعه كأنها غير موجودة
diagnostics-health-dkim-short = { $selector }: مفتاح RSA بطول { $bits } بت ضعيف؛ استخدم 2048
diagnostics-health-dkim-key = { $selector }: { $kind }، { $bits } بت
diagnostics-health-dkim-reports = تُرسَل تقارير التواقيع الفاشلة إلى { $to } ({ $percent }% من التواقيع الفاشلة)
diagnostics-health-dkim-reports-no-address = لا يذكر سجل _report._domainkey أي عنوان (ra=)، لذا لا تُرسَل تقارير
diagnostics-health-dkim-reports-unusable = تتعذّر قراءة سجل _report._domainkey أو توجد عدة سجلات، لذا لا تُرسَل تقارير
diagnostics-health-dmarc-none = لا توجد سياسة DMARC: يقرّر المستقبِلون وحدهم ما يفعلونه بالبريد الفاشل
diagnostics-health-dmarc-invalid = لا يحدّد سجل DMARC سياسة صالحة (p=)
diagnostics-health-dmarc-policy = السياسة «{ $policy }» على { $percent }% من البريد الفاشل، منشورة في { $at }
diagnostics-health-dmarc-policy-at = السياسة «{ $policy }»، منشورة في { $at }
diagnostics-health-dmarc-testing = في وضع الاختبار (t=y): يطبّق المستقبِلون سياسة أخف بدرجة
diagnostics-health-dmarc-pct = لم يعد pct={ $percent } جزءًا من DMARC: استخدم t=y لاختبار سياسة
diagnostics-health-dmarc-monitor = «p=none» للمراقبة فقط: ارفعها إلى quarantine أو reject حين تبدو التقارير سليمة
diagnostics-health-dmarc-no-reports = لا يطلب تقارير مجمّعة (rua)
diagnostics-health-dmarc-reports = تُرسَل التقارير المجمّعة إلى { $to }
diagnostics-health-dmarc-unauthorized = لم يوافق { $to } على استلام تقارير هذا النطاق، فلا يرسل إليه المستقبِلون شيئًا
diagnostics-health-tls-rpt = تُرسَل التقارير إلى { $to }
diagnostics-health-bimi-none = لا يوجد سجل BIMI
diagnostics-health-bimi-not-eligible = لا تظهر الشعارات إلا مع سياسة DMARC بقيمة quarantine أو reject على 100% من البريد
diagnostics-health-bimi-location = يجب أن يكون عنوان الشعار رابط HTTPS إلى ملف SVG
diagnostics-health-bimi-no-certificate = لا توجد شهادة علامة (a=): لا يعرض Gmail وApple Mail الشعار من دونها
diagnostics-health-bimi-verified = شهادة علامة موثّقة (VMC) لـ { $holder }، صالحة حتى { $until }
diagnostics-health-bimi-common = شهادة علامة عامة (CMC) لـ { $holder }، صالحة حتى { $until }
diagnostics-health-bimi-certificate-failed = شهادة العلامة غير صالحة: { $error }
diagnostics-health-wkd-advanced = الطريقة المتقدمة
diagnostics-health-wkd-direct = الطريقة المباشرة
diagnostics-health-wkd-key = يقدّم المفتاح { $fingerprint } لـ { $email } ({ $method })
diagnostics-health-wkd-no-key = دليل مفاتيح الويب مُعَدّ ({ $method }) لكنه لا يقدّم مفتاحًا صالحًا لـ { $email }
diagnostics-health-wkd-none = لا يوجد دليل مفاتيح ويب: لا يستطيع مراسلوك العثور على مفتاح OpenPGP الخاص بك من نطاقك
diagnostics-health-dnsbl-listed = { $subject } مُدرج في { $list }: الخوادم التي تستخدمها ترفض بريده أو تعدّه مزعجًا
diagnostics-health-dnsbl-clear = غير مُدرج في { $lists }
diagnostics-health-dnsbl-checked = تم فحص: { $subjects }
diagnostics-health-dnsbl-unusable = لم تُجب { $lists } بشكل صحيح عبر خادم DNS لديك، فلم تُفحص
diagnostics-health-dnsbl-nothing = لا توجد عناوين عامة لفحصها
diagnostics-tab = تشخيص المزامنة
diagnostics-record = تسجيل تشخيص المزامنة
diagnostics-record-caption-off = معطّل: لا يُسجَّل شيء عن خوادمك أو اتصالاتك أو مزامناتك. فعّله لترى من الآن فصاعدًا ما تدعمه خوادمك وكيف أُمّنت الاتصالات وكيف جرت المزامنات، ولتصدّر حزمة لبلاغ عن خلل.
diagnostics-record-caption-on = مفعّل: يسجّل Picacho كيف تجري اتصالاته ومزامناته، على هذا الحاسوب فقط (لا يُزامَن أبدًا). يؤدي تعطيله إلى نسيان كل ما سُجّل.
diagnostics-pim = التقويمات وجهات الاتصال
diagnostics-pinned = الشهادة موثّقة ومطابقة للتثبيت
diagnostics-run-drafts = المسودات
diagnostics-run-calendar = التقويم
diagnostics-run-contacts = جهات الاتصال
diagnostics-dns-reason =
    { $code ->
        [0] خطأ آخر
        [1] نوع مفتاح DNSSEC غير مدعوم
        [2] نوع ملخّص DNSSEC غير مدعوم
        [3] إجابة قديمة
        [4] إجابة استبدلتها سياسة
        [5] تعذّر فحص DNSSEC
        [6] فشل التحقق من DNSSEC
        [7] انتهت صلاحية توقيع DNSSEC
        [8] توقيع DNSSEC غير صالح بعد
        [9] مفتاح DNSSEC مفقود
        [10] توقيعات DNSSEC مفقودة
        [11] مفتاح DNSSEC غير مخصص للمناطق
        [12] إثبات DNSSEC مفقود
        [13] خطأ محفوظ
        [14] الخادم غير جاهز
        [15] حظره مشغّل الخادم
        [16] محظور بأمر خارجي
        [17] حظره مرشّح طلبته أنت
        [18] غير مسموح بسؤال هذا الخادم
        [19] إجابة قديمة بأن الاسم غير موجود
        [20] الخادم غير مسؤول عن النطاق
        [21] سؤال غير مدعوم
        [22] تعذّر الوصول إلى خوادم أسماء النطاق
        [23] خطأ في الشبكة
        [24] بيانات النطاق غير صالحة للاستخدام
        [25] ينتهي توقيع DNSSEC قبل أن يبدأ
        [26] سؤال مبكر جدًا
        [27] عدد تكرارات NSEC3 غير مدعوم
        [28] تعذّر اتباع السياسة المطلوبة
        [29] إجابة أنشأها الخادم
        [30] نوع سجل غير صالح
        [31] أسئلة كثيرة جدًا
        [32] نفدت الحصة
        [33] أُوقف DNSSEC لهذا النطاق
        [34] يحتاج النطاق إلى نوع أحدث من DNS
        [35] حظره خادم DNS آخر
       *[other] سبب غير معروف
    }
diagnostics-dns-says = يقول خادم DNS: { $reason } (الرمز { $code })
diagnostics-dns-says-more = يقول خادم DNS: { $reason } (الرمز { $code })، «{ $text }»

diagnostics-health-caa-none = لا يوجد سجل CAA من نوع «issuemail»: يمكن لأي مرجع إصدار شهادات S/MIME لعناوينه

# $issuers: certificate authorities, by domain; $at: the domain whose record it is
diagnostics-health-caa-issuers = وفقًا لـ { $at }، لا يمكن إلا لـ { $issuers } إصدار شهادات S/MIME لعناوينه

diagnostics-health-caa-nobody = وفقًا لـ { $at }، لا يمكن لأي مرجع إصدار شهادات S/MIME لعناوينه
