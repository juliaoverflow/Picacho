# Picacho in Arabic: a community translation of locales/en/contacts.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

contacts-contacts = جهات الاتصال
contacts-in-your-address-book-the-composer = { $count ->
        [0] لا عناوين محفوظة.
        [one] عنوان واحد محفوظ.
        [two] عنوانان محفوظان.
        [few] { $count } عناوين محفوظة.
        [many] { $count } عنوانًا محفوظًا.
       *[other] { $count } عنوان محفوظ.
    }
contacts-contacts-server-carddav = خادم جهات الاتصال (CardDAV أو LDAP)
contacts-signed-in-as-read-read-again = { $how ->
        [account] { $user }، عبر حساب { $email } الخاص بك · قُرئ { $synced }
        [anonymous] دون تسجيل دخول · قُرئ { $synced }
        [kerberos] عبر Kerberos · قُرئ { $synced }
        [browser] سُجّل الدخول عبر المتصفح · قُرئ { $synced }
       *[password] { $user } · قُرئ { $synced }
    }
contacts-reading = جارٍ القراءة…
contacts-read-now = اقرأ الآن
contacts-disconnect = قطع الاتصال
contacts-new-address-book = دفتر عناوين جديد
contacts-make-address-book = إنشاء دفتر عناوين
contacts-read-and-edit-your-address-books = Fastmail أو iCloud أو Nextcloud أو Radicale أو خادم CardDAV آخر، أو دليل LDAP مثل Active Directory أو OpenLDAP.
contacts-server = الخادم
contacts-user-name = اسم المستخدم
contacts-password = كلمة المرور

contacts-client-id = معرّف العميل
contacts-connecting = جارٍ الاتصال…
contacts-connect = اتصال
contacts-files = الملفات
contacts-vcard-files = ملفات vCard وCSV وLDIF
contacts-files-hint = يقرأ الاستيراد ملفات vCard (2.1 و3.0 و4.0) وCSV (من Google أو Outlook أو Thunderbird) وLDIF.
contacts-import = استيراد…
contacts-export = تصدير…
contacts-export-csv = تصدير CSV…
contacts-export-ldif = تصدير LDIF…
contacts-remove-those-on-this-computer = إزالة الموجودة على هذا الجهاز
contacts-read-contacts = { $n ->
        [one] قُرئت جهة اتصال واحدة
        [two] قُرئت جهتا اتصال
        [few] قُرئت { $n } جهات اتصال
        [many] قُرئت { $n } جهة اتصال
       *[other] قُرئت { $n } جهة اتصال
    }
contacts-import-2 = استيراد
contacts-imported-contacts = { $n ->
        [one] استُوردت جهة اتصال واحدة
        [two] استُوردت جهتا اتصال
        [few] استُوردت { $n } جهات اتصال
        [many] استُوردت { $n } جهة اتصال
       *[other] استُوردت { $n } جهة اتصال
    }
contacts-contacts-vcf = Contacts.vcf
contacts-contacts-csv = Contacts.csv
contacts-contacts-ldif = Contacts.ldif
contacts-exported-contacts = { $n ->
        [one] صُدّرت جهة اتصال واحدة
        [two] صُدّرت جهتا اتصال
        [few] صُدّرت { $n } جهات اتصال
        [many] صُدّرت { $n } جهة اتصال
       *[other] صُدّرت { $n } جهة اتصال
    }
contacts-read-contacts-from = { $n ->
        [one] قُرئت جهة اتصال واحدة من { $email }
        [two] قُرئت جهتا اتصال من { $email }
        [few] قُرئت { $n } جهات اتصال من { $email }
        [many] قُرئت { $n } جهة اتصال من { $email }
       *[other] قُرئت { $n } جهة اتصال من { $email }
    }
contacts-the-server-has-no-one-else = لا أحد آخر على الخادم بهذا الاسم.
contacts-found-1-more-on-the-server = عُثر على واحدة أخرى على الخادم
contacts-found-more-on-the-server = عُثر على { $n } أخرى على الخادم
contacts-write-the-new-name-in-the = اكتب الاسم الجديد في الحقل أولًا.
contacts-renamed-the-address-book = أُعيدت تسمية دفتر العناوين { $name }
contacts-deleted-the-address-book = حُذف دفتر العناوين
contacts-made-the-address-book = أُنشئ دفتر العناوين { $name }
contacts-saved = حُفظ { $name }
contacts-address-books = دفاتر العناوين
contacts-rename-or-delete-the-servers-address = إعادة تسمية دفاتر عناوين الخادم أو حذفها.
contacts-show = إظهار
contacts-new-contacts-go-here = { $name } (جهات الاتصال الجديدة تُحفظ هنا)
contacts-rename = إعادة تسمية
contacts-delete = حذف
contacts-the-server-keeps-mb-of-yours = المستخدم { $used } ميغابايت، والمتبقي { $left } ميغابايت.
contacts-rename-uses-the-name-written-in = تستخدم إعادة التسمية الاسم المكتوب في الحقل أعلاه.
contacts-new-contact = جهة اتصال جديدة
contacts-edit-contact = تحرير جهة الاتصال
contacts-new-contact-2 = جهة اتصال جديدة
contacts-edit-contact-2 = تحرير جهة الاتصال
contacts-name = الاسم
contacts-email-addresses = عناوين البريد الإلكتروني
contacts-phone-numbers = أرقام الهاتف
contacts-organization = المؤسسة
contacts-note = ملاحظة
contacts-postal-addresses = العناوين البريدية
contacts-birthday = تاريخ الميلاد
contacts-job-title = المسمى الوظيفي
contacts-nicknames = الألقاب
contacts-web-and-chat = الويب والمحادثة
contacts-anniversary = الذكرى السنوية
contacts-members-makes-it-a-group = الأعضاء (تجعلها مجموعة)
contacts-saved-to-your-contacts-server = حُفظت على خادم جهات الاتصال.
contacts-saved-on-this-computer = حُفظت على هذا الجهاز.
contacts-save = حفظ
contacts-cancel = إلغاء
contacts-no-contacts-yet = لا جهات اتصال بعد.
contacts-no-one-matches = لا أحد يطابق.
contacts-search-the-server = البحث في الخادم
contacts-people = الأشخاص
contacts-showing-200-of-type-to-narrow = عرض 200 من { $total }. اكتب لتضييق النتائج.
contacts-never = أبدًا
contacts-more-address-books = مزيد من دفاتر العناوين
contacts-add-another-account = أضف جهات اتصال حساب آخر بجانب هذه: مزوّد حساب بريد، مسجّل الدخول إليه كما هو، أو خادم جهات اتصال آخر.
contacts-add-address-books = إضافة دفاتر عناوين
contacts-address-book-removed = أُزيل دفتر العناوين
contacts-remove = إزالة
contacts-source-caption = { $kind ->
        [google] جهات اتصال Google · قُرئت { $synced }
        [proton] جهات اتصال Proton · قُرئت { $synced }
        [exchange] Exchange · قُرئ { $synced }
        [jmap] JMAP · قُرئ { $synced }
        [ldap] الدليل (LDAP) · قُرئ { $synced }
       *[carddav] CardDAV · قُرئ { $synced }
    }
contacts-delete-address-book-title = هل تريد حذف دفتر العناوين؟
contacts-delete-address-book-body = ستُحذف «{ $name }» وكل جهة اتصال فيها من الخادم. لا يمكن التراجع عن ذلك.
contacts-delete-contact-title = هل تريد حذف جهة الاتصال؟
contacts-delete-contact-body = ستُحذف «{ $name }» من جهات اتصالك. لا يمكن التراجع عن ذلك.
contacts-server-disconnected = قُطع الاتصال بخادم جهات الاتصال
contacts-imported-removed = أُزيلت جهات الاتصال المستوردة
contacts-contact-deleted = حُذفت جهة الاتصال
contacts-contacts-settings = إعدادات جهات الاتصال
contacts-optional = اختياري
contacts-pronouns = الضمائر
contacts-grammatical-gender = الجنس النحوي
contacts-gender-placeholder = مؤنث، مذكر، محايد، مشترك… (اختياري)
contacts-grammatical-gender-is-one-of = الجنس النحوي هو أحد: animate أو common أو feminine أو inanimate أو masculine أو neuter.
contacts-language = اللغة
contacts-language-placeholder = ar، en، de-CH… (اختياري)
contacts-contact-uris = نماذج الاتصال
contacts-social-profiles = الملفات الاجتماعية
contacts-birthplace = مكان الميلاد
contacts-place-of-death = مكان الوفاة
contacts-date-of-death = تاريخ الوفاة
contacts-address-book = دفتر العناوين
contacts-all-address-books = الكل
contacts-duplicates = المكررات
contacts-duplicates-title = جهات الاتصال المكررة
contacts-duplicates-hint = يعثر على الأشخاص المحفوظين أكثر من مرة، بعنوان بريد إلكتروني أو رقم هاتف أو اسم كامل مشترك، في كل دفتر عناوين.
contacts-find-duplicates = البحث عن المكررات
contacts-no-duplicates = لا أحد محفوظ مرتين.
contacts-duplicates-found = { $n ->
        [one] شخص واحد محفوظ أكثر من مرة. تُدمج بطاقاته في البطاقة المعروضة أولًا.
        [two] شخصان محفوظان أكثر من مرة. تُدمج بطاقات كل منهما في البطاقة المعروضة أولًا.
        [few] { $n } أشخاص محفوظون أكثر من مرة. تُدمج بطاقات كل منهم في البطاقة المعروضة أولًا.
        [many] { $n } شخصًا محفوظون أكثر من مرة. تُدمج بطاقات كل منهم في البطاقة المعروضة أولًا.
       *[other] { $n } شخص محفوظون أكثر من مرة. تُدمج بطاقات كل منهم في البطاقة المعروضة أولًا.
    }
contacts-duplicates-close = تم
contacts-merge = دمج
contacts-merge-all = دمج الكل
contacts-merge-all-title = هل تريد دمج كل المكررات؟
contacts-merge-all-body = { $n ->
        [one] ستصبح بطاقات شخص واحد بطاقة واحدة، وتُحذف الأخرى.
        [two] ستصبح بطاقات كل من الشخصين بطاقة واحدة، وتُحذف الأخرى.
        [few] ستصبح بطاقات كل من الأشخاص الـ { $n } بطاقة واحدة، وتُحذف الأخرى.
        [many] ستصبح بطاقات كل من الأشخاص الـ { $n } بطاقة واحدة، وتُحذف الأخرى.
       *[other] ستصبح بطاقات كل من الأشخاص الـ { $n } بطاقة واحدة، وتُحذف الأخرى.
    }
contacts-merged = { $n ->
        [one] دُمجت في { $name }
        [two] دُمجت بطاقتان في { $name }
        [few] دُمجت { $n } بطاقات في { $name }
        [many] دُمجت { $n } بطاقة في { $name }
       *[other] دُمجت { $n } بطاقة في { $name }
    }
contacts-merged-all = { $n ->
        [one] دُمجت بطاقات شخص واحد
        [two] دُمجت بطاقات شخصين
        [few] دُمجت بطاقات { $n } أشخاص
        [many] دُمجت بطاقات { $n } شخصًا
       *[other] دُمجت بطاقات { $n } شخص
    }
contacts-ldap-hint = لدليل: ldaps://ldap.example.com/dc=example,dc=com (أو ldap://، الذي يستخدم StartTLS)، أو ldap:///dc=example,dc=com للعثور على خوادمه في DNS. سجّل الدخول بـ DN أو user@domain، أو بـ Kerberos، أو بدونهما لقراءته دون تسجيل دخول.
contacts-ldap-kept-offline = الأشخاص المحفوظون على هذا الجهاز
contacts-ldap-kept-offline-hint = أشخاص الدليل الذين لهم عنوان، للاقتراحات أثناء الكتابة. ابحث فيه عن أي شخص آخر.
contacts-ldap-search-only = بحث فقط
contacts-ldap-people = { $n }
contacts-ldap-kerberos = تسجيل الدخول بـ Kerberos
contacts-ldap-kerberos-hint = لدليل: يستخدم تذكرة Kerberos الخاصة بهذا الجهاز (kinit، أو تسجيل دخول نطاق Windows) بدلًا من كلمة مرور.
contacts-ldap-live = البحث أثناء الكتابة
contacts-ldap-live-hint = سؤال الدليل عن الأشخاص أثناء كتابة المستلمين، إلى جانب المحفوظين على هذا الجهاز.
contacts-ldap-live-on = يُسأل الدليل أثناء الكتابة.
contacts-ldap-live-off = لم يعد الدليل يُسأل أثناء الكتابة.
contacts-ldap-signed-in-as = تم تسجيل الدخول باسم { $who }
contacts-ldap-signed-in-as-no-one = يعاملك الدليل كمستخدم مجهول.
contacts-ldap-password = كلمة مرور الدليل
contacts-ldap-password-hint = يغيّرها في الدليل، لكل ما يستخدمها.
contacts-ldap-change-password = تغيير كلمة المرور
contacts-ldap-current-password = كلمة المرور الحالية
contacts-ldap-new-password = كلمة المرور الجديدة
contacts-ldap-new-password-again = كلمة المرور الجديدة مرة أخرى
contacts-ldap-passwords-differ = كلمتا المرور الجديدتان غير متطابقتين.
contacts-ldap-password-changed = تم تغيير كلمة المرور
contacts-ldap-password-not-saved = تغيّرت كلمة المرور، لكن تعذّر على هذا الجهاز حفظها. دوّنها: ينساها Picacho عند الخروج. { $error }
contacts-ldap-password-not-saved-for = تعذّر حفظ كلمة المرور الجديدة لـ { $directory }، الذي يستخدم تسجيل الدخول نفسه. دوّنها: ينساها Picacho عند الخروج. { $error }
contacts-ldap-password-chosen = اختار الدليل كلمة مرور أخرى
contacts-ldap-password-chosen-hint = هذه كلمة مرورك الآن. لا تظهر إلا هنا.
contacts-ldap-password-copy = نسخ
contacts-ldap-password-done = تم

crm-people = الأشخاص
crm-companies = الشركات
crm-keep-in-touch = البقاء على تواصل
crm-keep-in-touch-due = البقاء على تواصل · { $count } مستحق
crm-cadence-7 = أسبوعيًا
crm-cadence-14 = كل أسبوعين
crm-cadence-30 = شهريًا
crm-cadence-90 = كل 3 أشهر
crm-cadence-180 = كل 6 أشهر
crm-cadence-365 = سنويًا
crm-cadence-other = { $days ->
        [one] يوميًا
       *[other] كل { $days } يوم
    }
crm-off = إيقاف
crm-never-written = لا رسائل منك بعد
crm-last-written = { $days ->
        [0] آخر رسالة اليوم
        [1] آخر رسالة أمس
       *[other] آخر رسالة قبل { $days } يوم
    }
crm-due-today = مستحق اليوم
crm-overdue = { $days ->
        [one] متأخر يومًا واحدًا
       *[other] متأخر { $days } يوم
    }
crm-due-in = { $days ->
        [one] مستحق بعد يوم واحد
       *[other] مستحق بعد { $days } يوم
    }
crm-snooze = تأجيل أسبوعًا
crm-done = وضع علامة: تم التواصل
crm-stop = إيقاف البقاء على تواصل
crm-keep-in-touch-empty = لا أحد بعد. اختر من جهة اتصال عدد مرات التواصل.
crm-no-companies = لا شركات بعد. اكتب نطاقًا لفتح إحداها.
crm-open-domain = فتح { $domain }
crm-people-count = { $count ->
        [one] شخص واحد
       *[other] { $count } شخص
    }
crm-everyone-at = الجميع في { $domain }
crm-all-companies = كل الشركات
crm-conversations = المحادثات
crm-meetings = الاجتماعات
crm-company-no-people = لا أحد بعد
crm-company-no-mail = لا رسائل معهم
crm-company-no-attachments = لا مرفقات مشتركة
crm-company-no-meetings = لا اجتماعات معهم

contacts-export-vcard21 = تصدير vCard 2.1…

contacts-labels-hint = ابدأ السطر بوسم لتصنيفه: work: …، home: …، cell: …، وpref: … للذي يُستخدم أولًا.

contacts-alt-names = الاسم بلغات أخرى

contacts-alt-name-placeholder = sv: Ana Ek

contacts-alt-name-invalid = اكتب رمز اللغة قبل الاسم، كما في sv: { $text }

contacts-role = الدور

contacts-sex = الجنس

contacts-sex-placeholder = M أو F أو O أو N أو U؛ ثم كلماتهم (اختياري)

contacts-categories = الوسوم

contacts-category-placeholder = وسم

contacts-langs = اللغات التي يتحدثها

contacts-language-invalid = { $text } ليس رمز لغة، مثل en أو de-CH.

contacts-tz = المنطقة الزمنية

contacts-tz-placeholder = Europe/Stockholm أو +01:00 (اختياري)

contacts-geo = الموقع

contacts-geo-placeholder = 59.33, 18.07 (اختياري)

contacts-geo-invalid = اكتب الموقع بصيغة خط العرض، خط الطول.

contacts-keys = المفاتيح والشهادات

contacts-key-placeholder = مكان مفتاحهم: https://…

contacts-key-openpgp = مفتاح OpenPGP { $id }

contacts-key-smime = شهادة S/MIME { $id }

contacts-key-other = مفتاح

contacts-key-invalid = { $text } ليس مفتاحًا محفوظًا هنا ولا عنوانًا.

contacts-cal-uris = التقاويم

contacts-fb-urls = أوقات الفراغ والانشغال

contacts-cal-adr-uris = وجهة الدعوات

contacts-address-placeholder = https://…

contacts-invitations-placeholder = name@example.com

contacts-address-invalid = { $text } ليس عنوانًا.

contacts-expertise = الخبرات

contacts-expertise-placeholder = expert: الكيمياء (beginner أو average أو expert)

contacts-hobbies = الهوايات

contacts-hobby-placeholder = high: الإبحار (high أو medium أو low)

contacts-interests = الاهتمامات

contacts-interest-placeholder = medium: الجاز (high أو medium أو low)

contacts-directories = الأدلة

contacts-logo = الشعار

contacts-sound = الصوت

contacts-media-placeholder = عنوانه: https://…

contacts-embedded-image = صورة محفوظة في البطاقة، { $size } KB

contacts-embedded-sound = صوت محفوظ في البطاقة، { $size } KB

contacts-media-invalid = { $text } غير محفوظ هنا وليس عنوانًا.

contacts-pgp = التشفير عبر Proton

contacts-pgp-encrypt = تشفير البريد المرسل إليهم

contacts-pgp-sign = توقيع البريد المرسل إليهم

contacts-pgp-scheme = الصيغة

contacts-pgp-default = الإعداد الافتراضي في Proton

contacts-pgp-always = دائمًا

contacts-pgp-never = أبدًا

contacts-pgp-mime = PGP/MIME

contacts-pgp-inline = مضمّن

contacts-pgp-pinned = هناك مفتاح عام مثبّت لهم.

contacts-pgp-pins = يؤدي التشفير إلى تثبيت المفتاح العام الذي لدى Picacho لهم.

contacts-pgp-for = الإعدادات لـ

contacts-pgp-all = كل العناوين

contacts-pgp-mime-type = الإرسال بتنسيق

contacts-pgp-mime-type-caption = يُستخدم حين لا يكون البريد المرسل إليهم موقّعًا ولا مشفّرًا.

contacts-pgp-plain = نص عادي

contacts-pgp-html = HTML

contacts-tuta-shares-lists = يشارك Tuta قوائم جهات الاتصال مع مستخدمي Tuta الآخرين، لا جهات اتصالك.

contacts-tuta-list-invitations = قوائم جهات الاتصال المشاركة معك

contacts-tuta-list-accepted = أُضيفت قائمة جهات الاتصال.

contacts-write-the-servers-address = اكتب عنوان الخادم أولًا.

contacts-sign-in-with-browser = تسجيل الدخول عبر المتصفح
