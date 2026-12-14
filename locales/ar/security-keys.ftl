# Picacho in Arabic: a community translation of locales/en/security-keys.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

security-keys-no-reader = لا يوجد قارئ بطاقات ذكية أو مفتاح أمان متصل.
security-keys-no-pcsc-service = خدمة البطاقات الذكية لا تعمل (pcscd على Linux).
security-keys-no-card-in-reader = لا توجد بطاقة في القارئ.
security-keys-pcsc-error = ردّت خدمة البطاقات الذكية بالرمز { $code }.
security-keys-no-pcsc-library = خدمة البطاقات الذكية غير مثبّتة ({ $error }). على Linux، ثبّت pcsc-lite وشغّل pcscd؛ وفي Flatpak يحتاج Picacho إلى صلاحية الوصول إليها.
security-keys-not-on-this-device = مفاتيح الأمان عبر USB غير متاحة على هذا الجهاز.
security-keys-no-pinpad = القارئات التي لها لوحة PIN خاصة بها غير مدعومة.
security-keys-insert-the-card = وصّل مفتاح الأمان { $ident }.
security-keys-insert-the-token = وصّل مفتاح الأمان أو أدخل البطاقة الذكية.
security-keys-enter-the-pin = أدخل رقم PIN لمفتاح الأمان.
security-keys-wrong-pin = { $tries ->
        [0] رقم PIN خاطئ، وقد حظره المفتاح. ألغِ حظره باستخدام PUK أو PIN المسؤول.
        [one] رقم PIN خاطئ. تبقّت محاولة واحدة قبل أن يحظره المفتاح.
        [two] رقم PIN خاطئ. تبقّت محاولتان قبل أن يحظره المفتاح.
        [few] رقم PIN خاطئ. تبقّت { $tries } محاولات قبل أن يحظره المفتاح.
        [many] رقم PIN خاطئ. تبقّت { $tries } محاولة قبل أن يحظره المفتاح.
       *[other] رقم PIN خاطئ. تبقّت { $tries } محاولة قبل أن يحظره المفتاح.
    }
security-keys-the-card-refused-the-pin = رفض مفتاح الأمان رقم PIN. افتح قفله مرة أخرى.
security-keys-the-token-refused-the-pin = رقم PIN خاطئ. تُحتسب كل محاولة خاطئة نحو حظره.
security-keys-the-pin-is-blocked = رقم PIN محظور. ألغِ حظره بأدوات المفتاح نفسه.
security-keys-unlock-to-use = افتح قفل مفتاح الأمان { $name } لاستخدامه.
security-keys-the-card-doesnt-sign = ليس في مفتاح الأمان هذا مفتاح توقيع.
security-keys-the-card-holds-another-key = يحتوي مفتاح الأمان على مفتاح غير الذي أُضيف. أزله وأضفه مرة أخرى.
security-keys-the-certificate-isnt-the-cards = هذه الشهادة ليست للمفاتيح الموجودة على مفتاح الأمان هذا.
security-keys-no-module-there = لا توجد وحدة PKCS#11 في { $path }.
security-keys-module-wont-load = تعذّر تحميل وحدة PKCS#11: { $error }
security-keys-no-identity-on-the-token = لا يحتوي مفتاح الأمان على شهادة S/MIME لعنوان بريد إلكتروني مع مفتاحها الخاص.
security-keys-the-key-isnt-on-the-token = لم يعد المفتاح الخاص موجودًا على مفتاح الأمان.
security-keys-paste-the-certificate = تعذّر على Picacho العثور على شهادة هذا المفتاح (مفتاحه العام) هنا، أو عند عنوان URL الخاص بالمفتاح، أو على keys.openpgp.org. استوردها عبر «استيراد المفاتيح» (مُصدَّرة من GnuPG أو تطبيق مفتاحك)، ثم أضف مفتاح الأمان مرة أخرى.
security-keys-no-longer-added = مفتاح الأمان هذا لم يعد مضافًا.
security-keys-title = مفاتيح الأمان
security-keys-none-yet = لا مفاتيح أمان بعد. تُوقّع مفاتيحك على YubiKey أو Nitrokey أو بطاقة ذكية وتفكّ التشفير هناك، ولا تغادرها أبدًا.
security-keys-pin = PIN
security-keys-pin-caption = رقم PIN لمفتاح الأمان، لفتح قفله أو إضافته. يُحفظ في الذاكرة فقط، حتى يبقى دون استخدام 30 دقيقة أو يُقفل Picacho؛ وتُحتسب أرقام PIN الخاطئة نحو حظر المفتاح.
security-keys-pin-placeholder = PIN
security-keys-openpgp-cards = بطاقات OpenPGP
security-keys-openpgp-cards-caption = YubiKey وNitrokey وGnuk وبطاقات OpenPGP الأخرى، عبر خدمة البطاقات الذكية. تُوجد شهادة مفتاحك هنا، أو عند عنوان URL الخاص بالبطاقة، أو على keys.openpgp.org.
security-keys-find-cards = البحث عن مفاتيح الأمان
security-keys-looking = جارٍ البحث…
security-keys-no-new-cards = لا توجد بطاقة OpenPGP متصلة لم تُضف بعد.
security-keys-card-facts = { $ident } · { $tries ->
        [one] تبقّت محاولة PIN واحدة
        [two] تبقّت محاولتا PIN
        [few] تبقّت { $tries } محاولات PIN
        [many] تبقّت { $tries } محاولة PIN
       *[other] تبقّت { $tries } محاولة PIN
    }
security-keys-add = إضافة
security-keys-added = أُضيف { $name }
security-keys-pkcs11 = رموز PKCS#11 (S/MIME)
security-keys-pkcs11-caption = تصل وحدة PKCS#11، مثل وحدة OpenSC أو ykcs11 من Yubico، إلى شهادات S/MIME على بطاقة ذكية أو PIV في YubiKey.
security-keys-pkcs11-found = تصل وحدة PKCS#11، مثل وحدة OpenSC أو ykcs11 من Yubico، إلى شهادات S/MIME على بطاقة ذكية أو PIV في YubiKey. الموجود هنا: { $modules }
security-keys-module-placeholder = مسار وحدة PKCS#11
security-keys-add-from-token = إضافة الشهادات
security-keys-certificates-added = { $count ->
        [one] أُضيفت شهادة واحدة
        [two] أُضيفت شهادتان
        [few] أُضيفت { $count } شهادات
        [many] أُضيفت { $count } شهادة
       *[other] أُضيفت { $count } شهادة
    }
security-keys-kind-openpgp = بطاقة OpenPGP
security-keys-kind-smime = رمز S/MIME
security-keys-locked = مقفل
security-keys-unlocked = مفتوح
security-keys-unlock = فتح القفل
security-keys-unlock-named = فتح قفل { $name }
security-keys-lock = قفل
security-keys-remove = إزالة
security-keys-message-needs-key = هذه الرسالة مشفّرة لمفتاح الأمان لديك. أدخل رقم PIN الخاص به لقراءتها.
security-keys-on-key = على { $name }
security-keys-piv-pin-length = رقم PIV PIN من 6 إلى 8 أحرف. لم يُرسل، لذا لم تُستهلك أي محاولة.
security-keys-piv-card-refused = رفضت بطاقة PIV العملية ({ $code }).
security-keys-piv-unsupported-key = مفتاح بطاقة PIV من نوع لا يستطيع S/MIME استخدامه هنا (RSA من 1024 إلى 4096 بت، أو EC P-256 أو P-384).
security-keys-piv-yubikey = YubiKey { $serial }
security-keys-piv-card = بطاقة PIV { $serial }

security-keys-already-added = شهادات مفاتيح الأمان المتصلة مضافة بالفعل. لإضافة مفتاح آخر، صِله بالجهاز.

security-keys-no-answer = توقف مفتاح الأمان عن الاستجابة.

security-keys-connection-lost = انقطع الاتصال بمفتاح الأمان. صِله مرة أخرى.

security-keys-reader-error = أبلغ قارئ البطاقات عن خطأ ({ $code }).

security-keys-reader-unsupported = قارئ البطاقات هذا غير مدعوم. مفاتيح الأمان مثل YubiKey وNitrokey مدعومة.

security-keys-busy = مفتاح الأمان مشغول. حاول مرة أخرى.

security-keys-cancelled = أُلغي.

security-keys-hold-to-device = قرّب مفتاح الأمان من أعلى جهاز iPhone.

security-keys-none-found = لم يُعثر على مفتاح أمان. قرّبه من الهاتف أو صِله، ثم حاول مرة أخرى.

security-keys-none-found-nfc-off = لم يُعثر على مفتاح أمان. صِله، أو شغّل NFC وقرّبه من الهاتف.

security-keys-waiting-hold = ضع مفتاح الأمان مسطحًا على ظهر الهاتف، أو صِله.

security-keys-waiting-plug-in = صِل مفتاح الأمان.

security-keys-cancel = إلغاء

security-keys-openpgp-cards-caption-phone = YubiKey وNitrokey وبطاقات OpenPGP الأخرى، موصولة أو مقرّبة من الهاتف. يُبحث عن شهادة مفتاحك هنا، أو في عنوان URL الخاص بالبطاقة، أو على keys.openpgp.org.

security-keys-piv = شهادات S/MIME (PIV)

security-keys-piv-caption-phone = شهادات S/MIME على PIV في YubiKey أو على بطاقة PIV أخرى، موصولة أو مقرّبة من الهاتف.

security-keys-read-with-key = القراءة بمفتاح الأمان

security-keys-message-needs-tap = هذه الرسالة مشفّرة لمفتاح الأمان الخاص بك. صِله أو قرّبه من الهاتف لقراءتها.
