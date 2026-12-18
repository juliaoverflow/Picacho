# Picacho in Arabic: a community translation of locales/en/cloud-settings.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

cloud-settings-explained = تُرفع المرفقات الأكبر مما يقبله خادم الصادر لديك إلى هنا وتُرسل كروابط بدلًا من ذلك: إلى Nextcloud، أو مجلد WebDAV، أو Google Drive أو OneDrive أو Proton Drive أو Tuta Drive الخاص بحساب بريد، أو Dropbox، أو حاوية متوافقة مع S3، أو iCloud Drive. لا تُشارَك الرسائل المشفّرة بهذه الطريقة أبدًا.
cloud-settings-kind = التخزين
cloud-settings-server-address = عنوان الخادم
cloud-settings-folder-address = عنوان المجلد
cloud-settings-user-name = اسم المستخدم
cloud-settings-app-password = كلمة مرور التطبيق
cloud-settings-password-kept = محفوظة في سلسلة المفاتيح؛ اكتب كلمة جديدة لتغييرها
cloud-settings-folder = المجلد
cloud-settings-folder-caption = مكان وضع الملفات، ولكل رسالة مجلد خاص بها
cloud-settings-public-address = العنوان العام
cloud-settings-public-address-caption = عنوان الويب الذي تُرى عنده ملفات المجلد، إن لم يكن عنوان WebDAV الخاص بها
cloud-settings-links-expire = تتوقف الروابط عن العمل بعد
cloud-settings-never = أبدًا
cloud-settings-days = { $days } يومًا
cloud-settings-in-use = تُشارَك الملفات الكبيرة من { $host }.
cloud-settings-not-set-up = غير مُعدّ: تُرسل المرفقات الكبيرة بالبريد.
cloud-settings-check = تحقق
cloud-settings-checking = جارٍ التحقق…
cloud-settings-connected = متصل.
cloud-settings-remove = إزالة
cloud-settings-save = حفظ
cloud-settings-saved = حُفظ التخزين السحابي
cloud-settings-needs-address-and-user = أدخل عنوان التخزين واسم المستخدم.
cloud-settings-account = الحساب
cloud-settings-account-caption = تخزينه الخاص، يُسجَّل الدخول إليه كما يُسجَّل الدخول إلى الحساب. لا يُمنح Picacho صلاحية الوصول إلا إلى الملفات التي يضعها هناك.
cloud-settings-no-google-account = أضف حساب Gmail مسجّلًا الدخول عبر Google لاستخدام Drive الخاص به.
cloud-settings-no-graph-account = أضف حساب Outlook يستخدم Microsoft Graph لاستخدام OneDrive الخاص به.
cloud-settings-choose-an-account = اختر الحساب الذي سيُستخدم تخزينه.
cloud-settings-connect = اتصال
cloud-settings-connecting = بانتظار تسجيل الدخول في المتصفح…
cloud-settings-in-use-elsewhere = { $host } مُعدّ على جهاز Apple: تُرسل المرفقات الكبيرة هنا بالبريد.
cloud-settings-needs-password = أدخل كلمة المرور أو المفتاح السري: المحفوظة كانت لـ Dropbox.
cloud-settings-needs-endpoint-and-key = أدخل نقطة نهاية التخزين ومعرّف مفتاح الوصول.
cloud-settings-endpoint = نقطة النهاية
cloud-settings-endpoint-caption = مثل s3.eu-west-1.amazonaws.com أو <account>.r2.cloudflarestorage.com أو s3.us-west-004.backblazeb2.com
cloud-settings-bucket = الحاوية
cloud-settings-region = المنطقة
cloud-settings-region-placeholder = تُستنتج من نقطة النهاية
cloud-settings-region-caption = اتركها فارغة لـ AWS وCloudflare R2؛ وإلا فكما تسمّيها الخدمة (us-east-1 إن لم يكن لها اسم)
cloud-settings-access-key = معرّف مفتاح الوصول
cloud-settings-secret-key = مفتاح الوصول السري
cloud-settings-s3-public-address-caption = المكان الذي تُرى فيه ملفات الحاوية علنًا (حاوية عامة أو CDN)، لروابط لا تنتهي؛ اتركه فارغًا للروابط الموقّعة
cloud-settings-s3-links-expire-caption = تعمل الروابط الموقّعة 7 أيام على الأكثر؛ ومع العنوان العام لا تنتهي.
cloud-settings-dropbox-caption = توضع الملفات في مجلد Picacho في Dropbox لديك، ولكل منها رابط يستطيع عرضه كل من يملكه.
cloud-settings-dropbox-connected = متصل بصفة { $account }. اتصل مرة أخرى لاستخدام حساب آخر.
cloud-settings-dropbox-not-connected = غير متصل: يفتح «اتصال» Dropbox في متصفحك.
cloud-settings-dropbox-not-registered = ليس في هذا الإصدار من Picacho مفتاح تطبيق Dropbox (الإعدادات ← المطوّر ← الضبط).
cloud-settings-dropbox-links-expire-caption = تحتاج الروابط المنتهية إلى خطة Dropbox مدفوعة؛ وإلا فلا تنتهي.
cloud-settings-icloud-explained = توضع الملفات في مجلد Picacho في iCloud Drive، وينشئ iCloud رابطًا يستطيع أي شخص تنزيل نسخة منه بعد رفعها. ويقرر iCloud مدة عمل الروابط.
cloud-settings-no-proton-account = أضف حساب Proton (مسجّلًا الدخول إلى Proton مباشرة، وليس عبر Bridge) لاستخدام Proton Drive الخاص به.
cloud-settings-proton-account-caption = Proton Drive الخاص به، عبر تسجيل دخول الحساب. تُشفَّر الملفات على هذا الجهاز قبل رفعها؛ وتحمل الروابط كلمة مرورها بعد الرمز #.
cloud-settings-not-allowed = { $host } مُعدّ، لكن مؤسستك لا تسمح به: تُرسل المرفقات الكبيرة بالبريد.
cloud-settings-turned-off-by-organization = لا تسمح مؤسستك بمشاركة المرفقات الكبيرة من التخزين السحابي.
cloud-settings-limited-by-organization = تسمح مؤسستك بوحدات التخزين المدرجة هنا فقط.

cloud-settings-no-tuta-account = أضف حساب Tuta لاستخدام Tuta Drive الخاص به.

cloud-settings-tuta-account-caption = Tuta Drive الخاص بالحساب، عبر تسجيل دخوله. تُشفَّر الملفات على هذا الجهاز قبل رفعها؛ وتحمل الروابط مفتاحها بعد علامة #.

cloud-settings-link-password-on = تتطلب الروابط كلمة مرور

cloud-settings-link-password-on-caption = أبلغ المستلمين بكلمة المرور بطريقة أخرى. عند الإيقاف: يمكن لأي شخص لديه الرابط فتح ملفه.

cloud-settings-link-password = كلمة مرور الرابط

cloud-settings-needs-link-password = اكتب كلمة مرور للروابط.

cloud-settings-links = الروابط المرسلة

cloud-settings-links-caption = انسخ روابط الملفات التي أرسلتها من Tuta Drive أو غيّرها أو أنهِها.

cloud-settings-links-show = عرض

cloud-settings-links-refresh = تحديث

cloud-settings-links-loading = جارٍ التحميل…

cloud-settings-links-none = لم تُرسل أي روابط بعد.

cloud-settings-links-more = { $count ->
        [zero] لا روابط أقدم مخفية.
        [one] رابط أقدم واحد غير معروض.
        [two] رابطان أقدم غير معروضين.
        [few] { $count } روابط أقدم غير معروضة.
        [many] { $count } رابطًا أقدم غير معروض.
       *[other] { $count } رابط أقدم غير معروض.
    }

cloud-settings-link-sent = أُرسل في { $date }

cloud-settings-link-ends = ينتهي في { $date }

cloud-settings-link-no-end = لا ينتهي

cloud-settings-link-protected = يحتاج إلى كلمة المرور

cloud-settings-link-copy = نسخ الرابط

cloud-settings-link-copied = نُسخ الرابط

cloud-settings-link-new-end = يتوقف عن العمل بعد

cloud-settings-link-add-password = إضافة كلمة مرور

cloud-settings-link-remove-password = إزالة كلمة المرور

cloud-settings-link-password-title = تغيير الرابط؟

cloud-settings-link-password-body = يحصل { $name } على رابط جديد ويتوقف الرابط القديم عن العمل. ينسخ Picacho الرابط الجديد لترسله.

cloud-settings-link-new-copied = نُسخ الرابط الجديد. لم يعد الرابط القديم يعمل.

cloud-settings-link-changed = تغيّر الرابط

cloud-settings-link-stop = إيقاف المشاركة

cloud-settings-link-stop-title = إيقاف مشاركة { $name }؟

cloud-settings-link-stop-body = يتوقف الرابط عن العمل. يبقى الملف في Tuta Drive.

cloud-settings-link-stopped = انتهى الرابط
