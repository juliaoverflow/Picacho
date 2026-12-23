# Picacho in Arabic: a community translation of locales/en/encryption.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

encryption-never = أبدًا
encryption-1-year = سنة واحدة
encryption-years = { $n ->
        [one] سنة واحدة
        [two] سنتان
        [few] { $n } سنوات
        [many] { $n } سنة
       *[other] { $n } سنة
    }
encryption-good = سليم
encryption-untrusted-no-trusted-authority-vouches-for = غير موثوق: لا توجد جهة موثوقة تزكّي الشهادة

encryption-weak-a-key-in-its-chain-is-too-short = ضعيف: أحد المفاتيح في سلسلة شهاداته أقصر من أن يُوثق به
encryption-unverified-the-message-doesnt-include-the = لم يُتحقق منه: الرسالة لا تتضمن الشهادة
encryption-revoked-the-certificate-was-withdrawn = مُبطَل: سُحبت الشهادة
encryption-bad-the-signature-doesnt-match = سيئ: التوقيع لا يطابق
encryption-expired = انتهت صلاحيته { $date }
encryption-expires = تنتهي صلاحيته { $date }
encryption-your-key = مفتاحك
encryption-public-key = مفتاح عام
encryption-revoked = مُبطَل
encryption-no-name = (بلا اسم)
encryption-revoked-2 = مُبطَل
encryption-your-key-2 = مفتاحك
encryption-found-automatically-checked-by-you = عُثر عليه تلقائيًا، وتحققتَ منه أنت
encryption-found-automatically-not-checked-compare-the = عُثر عليه تلقائيًا، ولم يُتحقق منه: قارن البصمة مع صاحبه
encryption-public-key-2 = مفتاح عام
encryption-remove-expiry = إزالة تاريخ الانتهاء
encryption-renew = تجديد…
encryption-show = إظهار
encryption-fingerprint = البصمة
encryption-check = تحقق…
encryption-remove = إزالة
encryption-no-keys-yet = لا مفاتيح بعد.
encryption-openpgp-keys = مفاتيح OpenPGP
encryption-import-keys = إضافة مفاتيح
encryption-new-and-renewed-keys-expire = تنتهي صلاحية المفاتيح الجديدة والمجددة:
encryption-import-keys-2 = استيراد المفاتيح…
encryption-create-a-key = إنشاء مفتاح
encryption-share-your-public-key = شارك مفتاحك العام
encryption-save-public-keys = حفظ المفاتيح العامة…
encryption-publish-on-keys-openpgp-org = النشر على keys.openpgp.org
encryption-export-for-wkd = التصدير لـ WKD…
encryption-publish-on-keyserver = النشر على خادم مفاتيح…
encryption-ask-for-encrypted-replies = طلب ردود مشفّرة ({ $email })
encryption-find-keys = البحث عن مفاتيح
encryption-looking = جارٍ البحث…
encryption-find-key = البحث عن مفتاح
encryption-import-certificates = استيراد الشهادات
encryption-your-own-p12-pfx-with-the = ‎.p12 أو .pfx (مع عبارة المرور أعلاه)، أو .pem أو .crt أو .cer.
encryption-import-certificates-2 = استيراد الشهادات…
encryption-signers = الموقّعون
encryption-certificates-in-this-message = الشهادات في هذه الرسالة
encryption-this-message-carries-certificates = { $count ->
        [one] تحمل هذه الرسالة شهادة واحدة
        [two] تحمل هذه الرسالة شهادتين
        [few] تحمل هذه الرسالة { $count } شهادات
        [many] تحمل هذه الرسالة { $count } شهادة
       *[other] تحمل هذه الرسالة { $count } شهادة
    }
encryption-imported-they-let-you-write-to = بعد استيرادها، تتيح لك مراسلة أصحابها بتشفير. لا يزكّي الاستيراد شيئًا: فيمكن لأي شخص إرسال شهادة، ولا يوثق بتوقيع منها إلا إذا أصدرتها جهة يثق بها نظامك.
encryption-import-certificates-3 = استيراد الشهادات
encryption-revocation-lists-crl = قوائم الإبطال (CRL)
encryption-lists-of-withdrawn-certificates-as-your = شهادات مسحوبة للتحقق من التوقيعات بمقارنتها بها (‎.crl أو .pem).
encryption-revocation-lists = قوائم الإبطال
encryption-revoked-3 = { $revoked } مُبطَلة
encryption-an-unnamed-issuer = جهة إصدار بلا اسم
encryption-add-revocation-lists = إضافة قوائم الإبطال…
encryption-save-revocation-certificate = حفظ شهادة الإبطال…
encryption-keep-it-somewhere-safe-away-from = احتفظ بها في مكان آمن، بعيدًا عن هذا الجهاز. استيرادها، هنا أو في أي تطبيق، يُبطل هذا المفتاح نهائيًا: استخدمها فقط إذا فُقد المفتاح أو قد يملكه شخص آخر.
encryption-autocrypt-setup-message = رسالة إعداد Autocrypt
encryption-your-encryption-key-from-another-mail = مفتاح تشفيرك، من تطبيق بريد آخر
encryption-type-the-setup-code-that-app = اكتب رمز الإعداد الذي عرضه ذلك التطبيق (36 رقمًا) لاستخدام المفتاح نفسه هنا.
encryption-import-key = استيراد المفتاح
encryption-import = استيراد
encryption-isnt-an-armored-key-file = { $path } ليس ملف مفتاح مدرَّعًا (armored).
encryption-imported-keys = { $n ->
        [one] استُورد مفتاح واحد
        [two] استُورد مفتاحان
        [few] استُوردت { $n } مفاتيح
        [many] استُورد { $n } مفتاحًا
       *[other] استُورد { $n } مفتاح
    }
encryption-your-key-from-the-other-app = مفتاحك من التطبيق الآخر جاهز للاستخدام
encryption-add-an-account-first-the-key = أضف حسابًا أولًا: فالمفتاح لعنوانه.
encryption-your-new-key-is-ready-save = مفتاحك الجديد جاهز. احفظ مفتاحك العام لمشاركته.
encryption-renewed-share-your-public-key-again = تم التجديد. شارك مفتاحك العام مرة أخرى ليرى الآخرون التاريخ الجديد.
encryption-the-fingerprints-match-the-key-is = البصمتان متطابقتان: تم التحقق من المفتاح
encryption-key-marked-as-checked = عُلّم المفتاح كمُتحقَّق منه
encryption-key-removed = أُزيل المفتاح
encryption-public-key-saved = حُفظ المفتاح العام
encryption-revocation-certificate-saved-keep-it-somewhere = حُفظت شهادة الإبطال. احتفظ بها في مكان آمن.
encryption-found-the-key-on-keys-openpgp = عُثر على المفتاح على keys.openpgp.org
encryption-enter-an-email-address-or-a = أدخل عنوان بريد إلكتروني أو بصمة مفتاح للبحث عنه.
encryption-no-key-was-found-for = لم يُعثر على مفتاح لـ { $email }.
encryption-found-the-key-for-on = عُثر على مفتاح { $email } على { $label }
encryption-found-another-key-for-on = عُثر على مفتاح مختلف لـ { $email } على { $label }. يحل محل المفتاح الذي كان لديك.
encryption-imported-certificates = { $n ->
        [one] استُوردت شهادة واحدة
        [two] استُوردت شهادتان
        [few] استُوردت { $n } شهادات
        [many] استُوردت { $n } شهادة
       *[other] استُوردت { $n } شهادة
    }
encryption-without-an-email-address-an-authoritys = { $skipped ->
        [one] استُبعدت شهادة واحدة بلا عنوان بريد إلكتروني (لجهة إصدار)
        [two] استُبعدت شهادتان بلا عنوان بريد إلكتروني (لجهة إصدار)
        [few] استُبعدت { $skipped } شهادات بلا عنوان بريد إلكتروني (لجهة إصدار)
        [many] استُبعدت { $skipped } شهادة بلا عنوان بريد إلكتروني (لجهة إصدار)
       *[other] استُبعدت { $skipped } شهادة بلا عنوان بريد إلكتروني (لجهة إصدار)
    }
encryption-imported-and-left-out = { $imported }؛ { $left_out }
encryption-add = إضافة
encryption-couldnt-be-added = تعذّرت إضافة { $path }.
encryption-added-revocation = { $n ->
        [one] أُضيفت قائمة إبطال واحدة
        [two] أُضيفت قائمتا إبطال
        [few] أُضيفت { $n } قوائم إبطال
        [many] أُضيفت { $n } قائمة إبطال
       *[other] أُضيفت { $n } قائمة إبطال
    }
encryption-revocation-list-removed = أُزيلت قائمة الإبطال
encryption-certificate-removed = أُزيلت الشهادة
encryption-fingerprint-of = بصمة { $who }
encryption-your-fingerprint = بصمتك
encryption-check-2 = التحقق من { $who }
encryption-read-it-out-to-people-who = اقرأها على الأشخاص الذين يكتبون إليك بتشفير، أو دعهم يمسحون الرمز، ليعرفوا أن المفتاح الذي لديهم هو مفتاحك.
encryption-ask-them-for-their-fingerprint-in = اطلب منهم بصمتهم (وجهًا لوجه، أو في مكالمة، أو في أي مكان غير هذا البريد) وقارنها. وإذا لصقوها لك، فالصقها أدناه.
encryption-fingerprint-2 = البصمة { $fingerprint }
encryption-qr-code-of-this-keys-fingerprint = رمز QR لبصمة هذا المفتاح
encryption-compare = مقارنة
encryption-they-match-compared-in-person = متطابقتان (قورنتا وجهًا لوجه)
encryption-no-certificates-yet = لا شهادات بعد.
encryption-expires-2 = { $who }، { $own ->
        [yes] شهادتك
       *[no] الشهادة
    }، تنتهي صلاحيتها { $expires }
encryption-issued-by-expires = { $kind } · أصدرتها { $issuer } · تنتهي صلاحيتها { $expires }
encryption-s-mime-certificates = شهادات S/MIME
encryption-standard-v4 = قياسي (v4)
encryption-modern-v6 = حديث (v6)

encryption-post-quantum-keys-are-readable-by = قليلة هي تطبيقات البريد التي تستطيع قراءة مفاتيح ما بعد الكم حتى الآن.

encryption-post-quantum = ما بعد الكم
encryption-cant-encrypt-to-it = لا يمكن التشفير إليه: { $algorithm }
encryption-key-type = نوع المفتاح:
encryption-modern-keys-arent-yet-readable-by = لا تستطيع تطبيقات بريد كثيرة قراءة المفاتيح الحديثة بعد.
encryption-out-of-date-since-add-a = قديمة منذ { $d }: أضف أحدث منها
encryption-next-update = التحديث التالي { $d }
encryption-your-certificate-2 = شهادتك
encryption-certificate = شهادة
encryption-an-unnamed-issuer-2 = جهة إصدار بلا اسم
encryption-you-already-have-a-key-for = لديك بالفعل مفتاح لـ { $email }.
encryption-no-key-with-that-fingerprint-was = لم يُعثر على مفتاح بتلك البصمة.
encryption-the-key-found-couldnt-be-read = تعذّرت قراءة المفتاح الذي عُثر عليه.
encryption-you-already-have-a-key-for-2 = لديك بالفعل مفتاح لـ { $email } استوردته بنفسك.
encryption-found-key-isnt-the-checked-one = المفتاح الذي عُثر عليه لـ { $email } ليس المفتاح الذي لديك وقد جرى التحقق منه. إن تغيّر مفتاحهم فأزل القديم أولًا.
encryption-found-key-is-no-use = لا يمكن التشفير إلى المفتاح الذي عُثر عليه لـ { $email }، لذا يبقى المفتاح الذي لديك.
encryption-found-key-is-gnupgs = قليل من التطبيقات غير GnuPG يقرأ المفتاح الذي عُثر عليه لـ { $email }، لذا يبقى المفتاح الذي لديك.
encryption-from-autocrypt = من Autocrypt
encryption-reset-autocrypt = إعادة ضبط Autocrypt
encryption-reset-autocrypt-for = إعادة ضبط Autocrypt لشخص ما
encryption-reset-autocrypt-caption = ينسى ما أخبرت به ترويسات Autocrypt في بريده Picacho: هل يفضّل البريد المشفّر، ومفتاحًا لم يعطه إلا Autocrypt. أما المفاتيح التي استوردتها أو عُثر عليها في نطاقه أو على خادم مفاتيح أو تحققتَ منها فتبقى. وتبدأ رسالته التالية من جديد.
encryption-enter-an-email-address-to-reset = أدخل عنوان البريد الإلكتروني الذي تريد إعادة ضبط حالة Autocrypt له.
encryption-autocrypt-reset = أُعيد ضبط Autocrypt لـ { $email }
encryption-autocrypt-nothing-to-reset = لم يتعلم Autocrypt شيئًا عن { $email }
