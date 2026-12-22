# Picacho in Arabic: a community translation of locales/en/certificates.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

trust-not-a-certificate = هذه ليست شهادة يستطيع Picacho قراءتها.
trust-no-certificates-in-file = لم يُعثر على شهادات في هذا الملف (PEM أو DER أو PKCS#7).
trust-too-many-in-file = يمكن أن يحتوي الملف على { $n } شهادات على الأكثر.
trust-file-too-large = { $file } أكبر من أن يكون ملف شهادات.
trust-not-an-authority = «{ $name }» ليست جهة إصدار شهادات. لقبول شهادة خادم بعينه، افحص الخادم أدناه وثق بشهادته.
trust-authority-expired = انتهت صلاحية «{ $name }»، لذا لا تستطيع التزكية لأي شيء.
trust-too-many-authorities = يثق Picacho بـ { $n } جهات إصدار خاصة به على الأكثر.
trust-too-many-exceptions = يحتفظ Picacho بـ { $n } استثناءات خوادم على الأكثر.
trust-invalid-host = أدخل اسم الخادم أو عنوان IP الخاص به.
trust-invalid-port = أدخل منفذًا بين 1 و65535.
trust-hint-settings = للوثوق بها، راجع الإعدادات ← الشبكة ← الشهادات
trust-exception-mismatch = عرض { $host }:{ $port } شهادة مختلفة عن التي وثقت بها له (SHA-256 { $found }). إذا استُبدلت شهادة الخادم، فافحصها مرة أخرى من الإعدادات ← الشبكة ← الشهادات.
trust-exception-unverifiable-with-client-certificate = لا تذهب شهادة العميل لديك إلا إلى خادم جرى التحقق منه أولًا، وشهادة { $host }، الموثوق بها باستثناء، لا يمكن التحقق منها بمفردها (فهي منتهية الصلاحية أو ليست موقّعة ذاتيًا)؛ لم يتم الاتصال. اطلب شهادة يمكن التحقق منها، أو أضف الجهة التي أصدرتها من الإعدادات ← الشبكة ← الشهادات.
trust-no-certificate = لم يعرض الخادم أي شهادة.
trust-encrypted-hello-refused = رفض { $host } الاتصال الذي يخفي اسمه (Encrypted Client Hello).
trust-certificate-changed = عرض { $host } شهادة مختلفة في اتصال ثانٍ؛ حاول مرة أخرى
trust-unknown-destination = تعذّر على Picacho معرفة الخادم الذي يتصل به هذا الاتصال
trust-handshake-failed = تعذّر إعداد الاتصال الآمن: { $error }
trust-starttls-refused = لم يبدأ الخادم التشفير: { $said }
trust-starttls-garbled = ردّ الخادم قبل التشفير ليس ردًا يفهمه Picacho.
trust-data-before-tls = أرسل الخادم بيانات غير متوقعة قبل بدء التشفير.
trust-upgrade = التشفير
trust-upgrade-none = TLS
trust-upgrade-imap = IMAP STARTTLS
trust-upgrade-pop = POP3 STLS
trust-upgrade-smtp = SMTP STARTTLS
trust-upgrade-sieve = Sieve STARTTLS
trust-upgrade-ldap = LDAP StartTLS
trust-problem-expired = انتهت صلاحية الشهادة.
trust-problem-not-yet-valid = الشهادة غير صالحة بعد.
trust-problem-self-signed = تزكّي الشهادة نفسها (موقّعة ذاتيًا)؛ ولا تزكّيها أي جهة موثوقة.
trust-problem-unknown-issuer = أصدرت الشهادة جهة غير موثوقة، أو لم يرسل الخادم الجهات الوسيطة.
trust-problem-name-mismatch = الشهادة لأسماء غير اسم هذا الخادم.
trust-problem-other = تعذّر التحقق من الشهادة: { $error }
trust-authorities = جهات إصدار الشهادات
trust-authorities-explained = جهات يثق بها Picacho إضافة إلى جهات النظام، مثل الجذر الخاص بشركتك. يمكن الوثوق بكل منها للاتصالات بالخوادم، أو لتوقيعات S/MIME، أو لكليهما. ولا يتغيّر مخزن الثقة في النظام.
trust-no-authorities = لا شيء: يثق Picacho بالجهات التي يثق بها النظام.
trust-add-authority = إضافة جهة إصدار…
trust-authority-caption = أصدرتها { $issuer } · حتى { $until } · { $fingerprint }…
trust-for-connections = الاتصالات
trust-for-smime = S/MIME
trust-show-details = التفاصيل
trust-hide-details = إخفاء التفاصيل
trust-remove = إزالة
trust-remove-authority-title = هل تريد التوقف عن الوثوق بهذه الجهة؟
trust-remove-authority-body = لن يُوثق بعد الآن بالخوادم وموقّعي S/MIME الذين تزكيهم «{ $name }» وحدها.
trust-authorities-added =
    { $n ->
        [0] كانت هذه الجهات موثوقًا بها بالفعل.
        [one] وُثق بجهة واحدة.
        [two] وُثق بجهتين.
        [few] وُثق بـ { $n } جهات.
        [many] وُثق بـ { $n } جهة.
       *[other] وُثق بـ { $n } جهة.
    }
trust-authority-added = وُثق بـ «{ $name }» كجهة إصدار.
trust-authority-removed = لم يعد موثوقًا بالجهة.
trust-saved = تم الحفظ.
trust-saving = جارٍ الحفظ…
trust-exceptions = استثناءات الخوادم
trust-exceptions-explained = خوادم يقبل Picacho شهادتها مع أنه لا يمكن التحقق منها، مثل شهادة موقّعة ذاتيًا. كل استثناء لخادم ومنفذ واحد ولتلك الشهادة بعينها: إذا عرض الخادم شهادة أخرى، يرفض Picacho الاتصال.
trust-no-exceptions = لا شيء.
trust-exception-caption = { $name } · حتى { $until } · SHA-256 { $fingerprint }
trust-remove-exception-title = هل تريد إزالة هذا الاستثناء؟
trust-remove-exception-body = سيتحقق Picacho من شهادة { $host }:{ $port } كالمعتاد مرة أخرى.
trust-exception-added = يقبل Picacho هذه الشهادة لـ { $host }:{ $port }.
trust-exception-removed = أُزيل الاستثناء.
trust-examine-title = فحص شهادة خادم
trust-recent-explained = رُفضت مؤخرًا بسبب شهاداتها:
trust-examine-explained = اطّلع على الشهادة التي يعرضها الخادم وسبب عدم الوثوق بها، قبل الوثوق بها. لا يُرسل إلى الخادم إلا ما يتطلبه بدء التشفير.
trust-host = الخادم
trust-host-placeholder = mail.example.com
trust-port = المنفذ
trust-examine = فحص
trust-examining = جارٍ الاتصال…
trust-dismiss = تجاهل
trust-close = إغلاق
trust-accepted-verified = يثق Picacho بهذه الشهادة: فقد تم التحقق منها.
trust-accepted-exception = يقبل Picacho هذه الشهادة: فقد أجريت لها استثناءً.
trust-refused = لا يثق Picacho بهذه الشهادة: { $error }
trust-chain = صدرت عبر: { $names }
trust-this-certificate = الوثوق بهذه الشهادة لهذا الخادم
trust-its-authority = الوثوق بجهتها، «{ $name }»
trust-before-trusting = لا تثق إلا بشهادة أكّد لك مسؤول الخادم بصمتها SHA-256. وإلا فقد ينتحل شخص ما على الشبكة صفة الخادم لقراءة بريدك وكلمة مرورك.
trust-subject = صدرت لـ
trust-issuer = صدرت عن
trust-names = الأسماء
trust-valid = صالحة
trust-valid-range = من { $from } إلى { $until }
trust-serial = الرقم التسلسلي
trust-and-more = ، و{ $n } أخرى
trust-managed-connections = موثوق بها من مؤسستك للاتصالات
trust-managed-smime = موثوق بها من مؤسستك لـ S/MIME
trust-managed-both = موثوق بها من مؤسستك للاتصالات و S/MIME

trust-dane-mismatch = عرض { $host }:{ $port } شهادة لا تذكرها سجلات DANE الخاصة به؛ لم يتم الاتصال.

trust-dane-records-bogus = فشلت سجلات DANE الخاصة بـ { $host }:{ $port } في فحوصات DNSSEC؛ لم يتم الاتصال.
