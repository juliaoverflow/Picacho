# Picacho in Arabic: a community translation of locales/en/migration.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

manage-backup-exported = تم النسخ الاحتياطي لـ { $accounts ->
        [one] حساب واحد
        [two] حسابين
        [few] { $accounts } حسابات
        [many] { $accounts } حسابًا
       *[other] { $accounts } حساب
    } و{ $settings ->
        [one] إعداد واحد
        [two] إعدادين
        [few] { $settings } إعدادات
        [many] { $settings } إعدادًا
       *[other] { $settings } إعداد
    }.
manage-backup-imported = تمت استعادة { $accounts ->
        [one] حساب واحد
        [two] حسابين
        [few] { $accounts } حسابات
        [many] { $accounts } حسابًا
       *[other] { $accounts } حساب
    } و{ $settings ->
        [one] إعداد واحد
        [two] إعدادين
        [few] { $settings } إعدادات
        [many] { $settings } إعدادًا
       *[other] { $settings } إعداد
    }.
manage-backup-with-credentials = { $count ->
        [one] رافقتها كلمة مرور أو مفتاح واحد.
        [two] رافقتها كلمتا مرور أو مفتاحان.
        [few] رافقتها { $count } كلمات مرور ومفاتيح.
        [many] رافقتها { $count } كلمة مرور ومفتاحًا.
       *[other] رافقتها { $count } كلمة مرور ومفتاح.
    }
manage-backup-accounts-kept = { $count ->
        [one] كان حساب واحد موجودًا هنا بالفعل وتُرك كما هو.
        [two] كان حسابان موجودين هنا بالفعل وتُركا كما هما.
        [few] كانت { $count } حسابات موجودة هنا بالفعل وتُركت كما هي.
        [many] كان { $count } حسابًا موجودًا هنا بالفعل وتُركت كما هي.
       *[other] كان { $count } حساب موجودًا هنا بالفعل وتُركت كما هي.
    }
manage-backup-damaged = هذه النسخة الاحتياطية تالفة أو غير كاملة.
manage-backup-unsealed-credentials = تحتوي هذه النسخة الاحتياطية على كلمات مرور ومفاتيح دون عبارة مرور تحميها، وهو ما لا يكتبه Picacho أبدًا؛ لذا لم تُقرأ.
manage-backup-credentials-need-passphrase = النسخة الاحتياطية التي فيها كلمات مرور تحتاج إلى عبارة مرور.
manage-backup-passphrase-too-short = تحتاج عبارة المرور إلى { $min } أحرف على الأقل.
manage-backup-couldnt-seal = تعذّر تشفير النسخة الاحتياطية.
manage-backup-too-large = هذا الملف أكبر من أن يكون نسخة احتياطية من Picacho.
manage-backup-not-one = هذه ليست نسخة احتياطية من Picacho.
manage-backup-newer-version = أنشأ هذه النسخة الاحتياطية إصدار أحدث من Picacho ({ $version }). حدّث Picacho لاستعادتها.
manage-backup-needs-passphrase = هذه النسخة الاحتياطية مشفّرة. اكتب عبارة مرورها.
manage-backup-wrong-passphrase = عبارة المرور تلك لا تفتح هذه النسخة الاحتياطية.
manage-importers-files = ملفات البريد
manage-importers-ost-unsupported = تتعذّر قراءة الملفات غير المتصلة في Outlook (‎.ost). صدّر البريد إلى ملف PST من Outlook (ملف ‹ فتح وتصدير ‹ استيراد/تصدير)، ثم استورده.
manage-importers-nothing-found = لم يُعثر على بريد أو حسابات أو دفاتر عناوين أو تقويمات في { $path }.
manage-importers-no-folder = تعذّر إنشاء مجلد البريد المستورد على الخادم.
manage-importers-imported-mail = استُورد { $count ->
        [one] رسالة واحدة
        [two] رسالتان
        [few] { $count } رسائل
        [many] { $count } رسالة
       *[other] { $count } رسالة
    } من { $mailboxes ->
        [one] صندوق بريد واحد
        [two] صندوقي بريد
        [few] { $mailboxes } صناديق بريد
        [many] { $mailboxes } صندوق بريد
       *[other] { $mailboxes } صندوق بريد
    }.
manage-importers-skipped = { $count ->
        [one] استُبعدت رسالة واحدة.
        [two] استُبعدت رسالتان.
        [few] استُبعدت { $count } رسائل.
        [many] استُبعدت { $count } رسالة.
       *[other] استُبعدت { $count } رسالة.
    }
manage-importers-failed = تعذّر استيراد بعضها: { $error }
manage-importers-in-local-folders = هي في المجلدات المحلية، في «{ $folder }».
manage-importers-already = { $count ->
        [one] كانت رسالة واحدة موجودة بالفعل ولم تُستورد مرة أخرى.
        [two] كانت رسالتان موجودتين بالفعل ولم تُستوردا مرة أخرى.
        [few] كانت { $count } رسائل موجودة بالفعل ولم تُستورد مرة أخرى.
        [many] كانت { $count } رسالة موجودة بالفعل ولم تُستورد مرة أخرى.
       *[other] كانت { $count } رسالة موجودة بالفعل ولم تُستورد مرة أخرى.
    }
manage-importers-marked-deleted = { $count ->
        [one] أُبقيت رسالة واحدة معلَّمة كمحذوفة في التطبيق الآخر.
        [two] أُبقيت رسالتان معلَّمتان كمحذوفتين في التطبيق الآخر.
        [few] أُبقيت { $count } رسائل معلَّمة كمحذوفة في التطبيق الآخر.
        [many] أُبقيت { $count } رسالة معلَّمة كمحذوفة في التطبيق الآخر.
       *[other] أُبقيت { $count } رسالة معلَّمة كمحذوفة في التطبيق الآخر.
    }
manage-importers-personal-address-book = دفتر العناوين الشخصي
manage-importers-collected-addresses = العناوين المجمَّعة
manage-importers-apple-full-disk-access = تعذّرت قراءة مجلد Apple Mail. للاستيراد منه، اسمح لـ Picacho بـ «الوصول الكامل إلى القرص» في إعدادات النظام ‹ الخصوصية والأمان، ثم ابحث مرة أخرى.
manage-importers-on-my-mac = على جهاز Mac الخاص بي
manage-importers-apple-account = الحساب { $n }
manage-importers-apple-contacts = جهات الاتصال
manage-importers-pst-unreadable = تعذّرت قراءة هذا الملف كملف بيانات Outlook (PST): { $error }
manage-importers-pst-folder-gone = ذلك المجلد لم يعد في ملف بيانات Outlook.
manage-importers-archive-unreadable = تعذّرت قراءة هذا الأرشيف: { $error }
manage-importers-archive-encrypted = هذا الأرشيف مشفّر بكلمة مرور، ولا يستطيع Picacho فتحه. فُكّ ضغطه بكلمة المرور أولًا، ثم اختر المجلد الذي أنشأه.
manage-importers-archive-entry-gone = ذلك الملف لم يعد في الأرشيف.
manage-importers-archive-entry-too-large = ملف في الأرشيف أكبر من أن يُستورد.
manage-importers-olm-unreadable = تعذّرت قراءة هذا الملف كأرشيف Outlook لنظام Mac (‎.olm): { $error }
manage-importers-olm-on-my-computer = على حاسوبي
manage-importers-evolution-on-this-computer = على هذا الحاسوب
manage-importers-evolution-personal = شخصي
manage-importers-evolution-old-address-book = دفاتر عناوين Evolution من إصدار أقدم من 3.8، تتعذّر قراءة ملفاته. صدّرها كملفات vCard من Evolution (ملف ‹ حفظ دفتر العناوين بصيغة vCard)، ثم استوردها في جهات الاتصال.
manage-importers-kmail-local-folders = المجلدات المحلية
manage-importers-kmail-akonadi = يحتفظ KMail ببريد حسابات IMAP في قاعدة بيانات Akonadi، التي لا تُقرأ: يعود من الخادم بعد إعداد الحساب هنا.
manage-importers-takeout-gmail = Gmail
manage-importers-takeout-tasks = المهام
manage-importers-takeout-unreadable = تعذّرت قراءة صندوق بريد Google Takeout هذا: { $error }
manage-importers-thunderbird-calendar = التقويم
manage-importers-thunderbird-calendar-old = تقويم Thunderbird هذا من إصدار أقدم من Thunderbird 3، تتعذّر قراءة تقويماته. افتحه في Thunderbird أحدث أولًا، أو صدّره كملف ‎.ics واستورده في التقويم.
manage-importers-thunderbird-keys-unreadable = تعذّرت قراءة مفاتيح OpenPGP في Thunderbird.
manage-importers-thunderbird-primary-password = مفاتيح Thunderbird محمية بكلمة مروره الأساسية. اكتبها، ثم استورد المفاتيح مرة أخرى.
manage-importers-imported-calendars = استُورد { $events ->
        [one] حدث واحد
        [two] حدثان
        [few] { $events } أحداث
        [many] { $events } حدثًا
       *[other] { $events } حدث
    } و{ $tasks ->
        [one] مهمة واحدة
        [two] مهمتان
        [few] { $tasks } مهام
        [many] { $tasks } مهمة
       *[other] { $tasks } مهمة
    }.
manage-importers-calendar-already = { $count ->
        [one] كان عنصر واحد في التقويم بالفعل وتُرك كما هو.
        [two] كان عنصران في التقويم بالفعل وتُركا كما هما.
        [few] كانت { $count } عناصر في التقويم بالفعل وتُركت كما هي.
        [many] كان { $count } عنصرًا في التقويم بالفعل وتُركت كما هي.
       *[other] كان { $count } عنصر في التقويم بالفعل وتُركت كما هي.
    }
manage-importers-calendar-left-out = { $count ->
        [one] تعذّرت قراءة عنصر واحد واستُبعد.
        [two] تعذّرت قراءة عنصرين واستُبعدا.
        [few] تعذّرت قراءة { $count } عناصر واستُبعدت.
        [many] تعذّرت قراءة { $count } عنصرًا واستُبعدت.
       *[other] تعذّرت قراءة { $count } عنصر واستُبعدت.
    }
manage-importers-calendar-failed = { $count ->
        [one] لم يقبل التقويم عنصرًا واحدًا.
        [two] لم يقبل التقويم عنصرين.
        [few] لم يقبل التقويم { $count } عناصر.
        [many] لم يقبل التقويم { $count } عنصرًا.
       *[other] لم يقبل التقويم { $count } عنصر.
    }
manage-importers-imported-rules = { $count ->
        [one] أُضيفت قاعدة واحدة.
        [two] أُضيفت قاعدتان.
        [few] أُضيفت { $count } قواعد.
        [many] أُضيفت { $count } قاعدة.
       *[other] أُضيفت { $count } قاعدة.
    }
manage-importers-rules-already = { $count ->
        [one] كانت واحدة موجودة بالفعل.
        [two] كانت اثنتان موجودتين بالفعل.
        [few] كانت { $count } موجودة بالفعل.
        [many] كانت { $count } موجودة بالفعل.
       *[other] كانت { $count } موجودة بالفعل.
    }
manage-importers-rules-waiting = { $count ->
        [one] واحدة لحساب لم يُعدّ بعد: أعدّه، ثم استورد عوامل التصفية مرة أخرى.
        [two] اثنتان لحسابين لم يُعدّا بعد: أعدّهما، ثم استورد عوامل التصفية مرة أخرى.
        [few] { $count } لحسابات لم تُعدّ بعد: أعدّها، ثم استورد عوامل التصفية مرة أخرى.
        [many] { $count } لحسابات لم تُعدّ بعد: أعدّها، ثم استورد عوامل التصفية مرة أخرى.
       *[other] { $count } لحسابات لم تُعدّ بعد: أعدّها، ثم استورد عوامل التصفية مرة أخرى.
    }
manage-importers-rules-left-out = { $count ->
        [one] عامل تصفية واحد يختبر أو يفعل ما لا تستطيعه القواعد، واستُبعد.
        [two] عاملا تصفية يختبران أو يفعلان ما لا تستطيعه القواعد، واستُبعدا.
        [few] { $count } عوامل تصفية تختبر أو تفعل ما لا تستطيعه القواعد، واستُبعدت.
        [many] { $count } عامل تصفية يختبر أو يفعل ما لا تستطيعه القواعد، واستُبعدت.
       *[other] { $count } عامل تصفية يختبر أو يفعل ما لا تستطيعه القواعد، واستُبعدت.
    }
manage-settings-sync-no-account = ذلك الحساب لم يعد في Picacho.
manage-settings-sync-account-cant = لا يمكن حفظ الإعدادات على خادم { $email }: اختر حسابًا ليس POP3.
manage-settings-sync-choose-account-first = اختر الحساب الذي تُزامَن الإعدادات عبره أولًا.
manage-settings-sync-needs-passphrase = الإعدادات المتزامنة مشفّرة. أدخل عبارة مرور المزامنة التي ضبطتها على حاسوبك الآخر لمزامنتها هنا.
manage-settings-sync-wrong-passphrase = الإعدادات المتزامنة مشفّرة بعبارة مرور أخرى: فقد تكون تغيّرت على حاسوب آخر. أدخلها هنا لمواصلة المزامنة.
manage-settings-sync-damaged = تعذّر فك تشفير الإعدادات المتزامنة على الخادم: فقد تغيّرت هناك. لم يُؤخذ شيء ولم يُكتب فوق شيء.
manage-settings-sync-passphrase-too-short = تحتاج عبارة مرور المزامنة إلى { $min } أحرف على الأقل.
manage-settings-sync-passphrase-too-long = عبارة مرور المزامنة تلك طويلة جدًا.
manage-settings-sync-couldnt-seal = تعذّر تشفير الإعدادات المتزامنة.
manage-shared-list-too-long = ما يحتفظ به Picacho على الخادم أطول من أن يُقرأ.
manage-shared-list-unreadable = تعذّرت قراءة ما يحتفظ به Picacho على الخادم؛ فقد يكون من إصدار أحدث من Picacho.
manage-shared-remove-old-notes = إزالة الملاحظات التي لم يعد يحتاج إليها
manage-maildir-bad-reference = تذكر رسالة محفوظة ملفًا خارج مجلد Maildir الخاص بـ Picacho.
manage-maildir-file-missing = ملف الرسالة { $path } مفقود.
manage-maildir-couldnt-write = تعذّرت كتابة ملف رسالة في { $path }.
manage-maildir-not-while-encrypted = يحتفظ تخزين Maildir بالرسائل كملفات مقروءة، لذا فهو غير متاح ما دامت قاعدة البيانات مشفّرة.
migration-profiles = الملفات الشخصية
migration-profiles-caption = يحتفظ كل ملف شخصي بحساباته وإعداداته وبريده على هذا الجهاز، ويُفتح كـ Picacho مستقل. ويمكن أيضًا بدء Picacho باسم ملف شخصي: picacho --profile Work.
migration-profile-name = اسم الملف الشخصي
migration-profile-made = أُنشئ الملف الشخصي «{ $name }».
migration-profile-opening = جارٍ فتح «{ $name }»…
migration-profile-is-this-one = هذا هو الملف الشخصي المفتوح الآن. افتح ملفًا شخصيًا آخر لإزالة هذا.
migration-this-profile = { $name } (هذا الملف)
migration-open = فتح
migration-save-name = حفظ الاسم
migration-add-existing = إضافة مجلد…
migration-cancel = إلغاء
migration-ask-caption = يعرض مدير الملفات الشخصية قبل فتح Picacho. وبدء Picacho بالخيار -P يعرضه مرة واحدة.
migration-backup = النسخ الاحتياطي
migration-backup-caption = تحتوي النسخة الاحتياطية على إعداداتك وقواعدك وتوقيعاتك وجهات اتصالك وتقويماتك المحفوظة هنا، وحساباتك، ليبدأ حاسوب أو ملف شخصي آخر من حيث توقف هذا. ولا يدخل البريد فيها: فهو يعود من خوادمك.
migration-passphrase = عبارة المرور
migration-passphrase-caption = تشفّر النسخة الاحتياطية. وهي لازمة لاستعادتها، فاحفظها جيدًا.
migration-include-credentials = تضمين كلمات المرور والمفاتيح
migration-include-credentials-caption = كلمات مرور حساباتك وعمليات تسجيل دخولها، ومفاتيح OpenPGP وS/MIME، وكلمات مرور التقويم ودفتر العناوين، فلا يحتاج شيء إلى تسجيل دخول مجددًا. تتطلب عبارة مرور.
migration-export = نسخ احتياطي…
migration-restore = استعادة…
migration-restore-from = استعادة { $name }
migration-restore-caption = تبقى الحسابات الموجودة هنا كما هي؛ وتحل إعدادات النسخة الاحتياطية محل هذه.
migration-restore-settings = الإعدادات والقواعد والقوائم
migration-restore-accounts = الحسابات
migration-restore-credentials = كلمات المرور والمفاتيح
migration-restore-now = استعادة
migration-working = جارٍ العمل…
migration-other-apps = الاستيراد من تطبيق آخر
migration-other-apps-caption = يجلب الحسابات والبريد المحفوظ على هذا الجهاز ودفاتر العناوين والتقويمات والمهام من Thunderbird وApple Mail وOutlook (ملفات PST) وOutlook لنظام Mac (أرشيفات ‎.olm) وEvolution وKMail، والبريد وجهات الاتصال والتقويمات والمهام من تنزيل Google Takeout، وعوامل تصفية Thunderbird وEvolution وKMail ومفاتيح OpenPGP في Thunderbird. ولا يتغيّر شيء في التطبيق الآخر.
migration-scan = البحث عن تطبيقات البريد
migration-looking = جارٍ البحث…
migration-choose = اختر مجلدًا أو ملفًا…
migration-nothing-found = لم يُعثر على ملفات شخصية لـ Thunderbird أو Apple Mail أو Outlook أو Evolution أو KMail. اختر بدلًا من ذلك مجلد ملف شخصي، أو ملف PST أو ‎.olm، أو تنزيل Google Takeout، أو ملفات بريد للاستيراد منها.
migration-set-up = إعداد…
migration-account-added = أُضيف
migration-mailboxes = صناديق البريد المحفوظة على هذا الجهاز
migration-mailboxes-caption = يذهب كل منها إلى المجلد الذي يحمل الاسم نفسه على الخادم (الوارد والمرسل والمهملات وما شابهها إلى مجلداتها)، والباقي داخل «Imported».
migration-mailboxes-local-caption = يذهب كل منها إلى مجلد بالاسم نفسه داخل «Imported» في المجلدات المحلية، ويُحفظ في الشجرة نفسها كما في التطبيق الآخر.
migration-messages = { $count ->
        [one] رسالة واحدة
        [two] رسالتان
        [few] { $count } رسائل
        [many] { $count } رسالة
       *[other] { $count } رسالة
    }
migration-size = { $size } ميغابايت
migration-toggle-all = تحديد الكل أو لا شيء
migration-into = إلى
migration-into-caption = مكان حفظ البريد المستورد: خادم حساب، أو المجلدات المحلية على هذا الجهاز، التي لا تنتمي إلى أي حساب.
migration-into-local-folders = المجلدات المحلية
migration-import-mail = استيراد البريد
migration-importing = جارٍ استيراد صندوق البريد { $at } من { $total }…
migration-stop = إيقاف
migration-choose-account = اختر حسابًا أو المجلدات المحلية لاستيراد البريد إليها.
migration-choose-mailboxes = اختر صندوق بريد واحدًا على الأقل للاستيراد.
migration-contacts = { $count ->
        [one] جهة اتصال واحدة
        [two] جهتا اتصال
        [few] { $count } جهات اتصال
        [many] { $count } جهة اتصال
       *[other] { $count } جهة اتصال
    }
migration-import-contacts = استيراد جهات الاتصال
migration-contacts-imported = { $count ->
        [one] استُوردت جهة اتصال واحدة.
        [two] استُوردت جهتا اتصال.
        [few] استُوردت { $count } جهات اتصال.
        [many] استُوردت { $count } جهة اتصال.
       *[other] استُوردت { $count } جهة اتصال.
    }
migration-calendars = { $events ->
        [one] حدث واحد
        [two] حدثان
        [few] { $events } أحداث
        [many] { $events } حدثًا
       *[other] { $events } حدث
    } و{ $tasks ->
        [one] مهمة واحدة
        [two] مهمتان
        [few] { $tasks } مهام
        [many] { $tasks } مهمة
       *[other] { $tasks } مهمة
    }
migration-where-new-ones-go = وجهة الجديدة
migration-events-into = الأحداث إلى
migration-events-into-caption = التقويم الذي تذهب إليه الأحداث. يُستبدل الحدث الموجود فيه بالفعل، لذا لا يضيف الاستيراد مرة أخرى شيئًا مرتين؛ ولا تُرسل دعوات لأحد.
migration-tasks-into = المهام إلى
migration-tasks-into-caption = قائمة المهام التي تذهب إليها المهام؛ وتذهب المنجزة إلى «المكتملة».
migration-import-calendars = استيراد التقويمات
migration-importing-calendar = جارٍ استيراد التقويم { $at } من { $total }…
migration-rules = { $count ->
        [one] عامل تصفية واحد كقاعدة
        [two] عاملا تصفية كقاعدتين
        [few] { $count } عوامل تصفية كقواعد
        [many] { $count } عامل تصفية كقواعد
       *[other] { $count } عامل تصفية كقواعد
    }
migration-import-rules = استيراد عوامل التصفية
migration-keys = مفاتيح OpenPGP: { $own ->
        [one] واحد لك
        [two] اثنان لك
        [few] { $own } لك
        [many] { $own } لك
       *[other] { $own } لك
    } و{ $others ->
        [one] واحد لأشخاص آخرين
        [two] اثنان لأشخاص آخرين
        [few] { $others } لأشخاص آخرين
        [many] { $others } لأشخاص آخرين
       *[other] { $others } لأشخاص آخرين
    }
migration-keys-caption = مفاتيحك ومفاتيح الأشخاص الذين تكتب إليهم. المفاتيح التي قبلها Thunderbird موثوقة؛ والأخرى تُحفظ كغير متحقَّق منها.
migration-keys-caption-protected = تُفتح مفاتيحك بعبارة المرور التي يحتفظ بها Thunderbird لها. إذا طلب Thunderbird كلمة مرور أساسية، أو كان لمفتاح عبارة مرور خاصة به، فاكتبها هنا.
migration-key-password = كلمة المرور الأساسية أو عبارة المرور
migration-import-keys = استيراد المفاتيح
migration-keys-imported = استُورد { $own ->
        [one] مفتاح واحد لك
        [two] مفتاحان لك
        [few] { $own } مفاتيح لك
        [many] { $own } مفتاحًا لك
       *[other] { $own } مفتاح لك
    } و{ $others ->
        [one] مفتاح واحد لأشخاص آخرين
        [two] مفتاحان لأشخاص آخرين
        [few] { $others } مفاتيح لأشخاص آخرين
        [many] { $others } مفتاحًا لأشخاص آخرين
       *[other] { $others } مفتاح لأشخاص آخرين
    }.
migration-keys-undecided = { $count ->
        [one] لم يقبل Thunderbird مفتاحًا واحدًا بعد ويُحفظ كغير متحقَّق منه.
        [two] لم يقبل Thunderbird مفتاحين بعد ويُحفظان كغير متحقَّق منهما.
        [few] لم يقبل Thunderbird { $count } مفاتيح بعد وتُحفظ كغير متحقَّق منها.
        [many] لم يقبل Thunderbird { $count } مفتاحًا بعد وتُحفظ كغير متحقَّق منها.
       *[other] لم يقبل Thunderbird { $count } مفتاح بعد وتُحفظ كغير متحقَّق منها.
    }
migration-keys-rejected = { $count ->
        [one] استُبعد مفتاح واحد رفضه Thunderbird.
        [two] استُبعد مفتاحان رفضهما Thunderbird.
        [few] استُبعدت { $count } مفاتيح رفضها Thunderbird.
        [many] استُبعد { $count } مفتاحًا رفضها Thunderbird.
       *[other] استُبعد { $count } مفتاح رفضها Thunderbird.
    }
migration-keys-need-primary-password = { $count ->
        [one] يحتاج مفتاح واحد لك إلى كلمة المرور الأساسية لـ Thunderbird: اكتبها، ثم استورد مرة أخرى.
        [two] يحتاج مفتاحان لك إلى كلمة المرور الأساسية لـ Thunderbird: اكتبها، ثم استورد مرة أخرى.
        [few] تحتاج { $count } مفاتيح لك إلى كلمة المرور الأساسية لـ Thunderbird: اكتبها، ثم استورد مرة أخرى.
        [many] تحتاج { $count } مفتاحًا لك إلى كلمة المرور الأساسية لـ Thunderbird: اكتبها، ثم استورد مرة أخرى.
       *[other] تحتاج { $count } مفتاح لك إلى كلمة المرور الأساسية لـ Thunderbird: اكتبها، ثم استورد مرة أخرى.
    }
migration-keys-locked = { $count ->
        [one] لمفتاح واحد لك عبارة مرور خاصة به: اكتبها، ثم استورد مرة أخرى.
        [two] لمفتاحين لك عبارتا مرور خاصتان بهما: اكتبهما واحدة تلو الأخرى، مع الاستيراد مرة أخرى بعد كل واحدة.
        [few] لـ { $count } مفاتيح لك عبارات مرور خاصة بها: اكتبها واحدة تلو الأخرى، مع الاستيراد مرة أخرى بعد كل واحدة.
        [many] لـ { $count } مفتاحًا لك عبارات مرور خاصة بها: اكتبها واحدة تلو الأخرى، مع الاستيراد مرة أخرى بعد كل واحدة.
       *[other] لـ { $count } مفتاح لك عبارات مرور خاصة بها: اكتبها واحدة تلو الأخرى، مع الاستيراد مرة أخرى بعد كل واحدة.
    }
migration-keys-unreadable = { $count ->
        [one] تعذّرت قراءة مفتاح واحد.
        [two] تعذّرت قراءة مفتاحين.
        [few] تعذّرت قراءة { $count } مفاتيح.
        [many] تعذّرت قراءة { $count } مفتاحًا.
       *[other] تعذّرت قراءة { $count } مفتاح.
    }
migration-settings-sync = مزامنة الإعدادات
migration-sync-caption = تُبقي إعدادات Picacho متطابقة على كل حواسيبك، عبر أحد حساباتك: تُحفظ بسرية على خادمه، حيث لا يقرؤها إلا Picacho الخاص بك.
migration-sync-through = مزامنة الإعدادات عبر
migration-sync-through-caption = اختر الحساب نفسه على كل حاسوب.
migration-sync-off-choice = متوقفة
migration-sync-appearance = المظهر
migration-sync-appearance-caption = فاتح أو داكن، والسمة ولون التمييز، والحركة والتباين، وأشرطة الأدوات وحجم النص.
migration-sync-reading = القراءة والخصوصية
migration-sync-reading-caption = اللغة، والترتيب، وتنظيف الروابط والتحذيرات، وشعارات المرسلين، والمواقع الموثوقة، وإعدادات القراءة الافتراضية وخيارات الطباعة.
migration-sync-organizing = القواعد والتحكم في الوارد
migration-sync-organizing-caption = القواعد، والمرسلون المحظورون، وعمليات البحث المحفوظة، وVIP، والفرز، وفئات الوارد، وتذكيرات البقاء على تواصل.
migration-sync-last = آخر مزامنة { $when }
migration-sync-not-yet = لم تُزامَن بعد
migration-sync-now = المزامنة الآن
migration-sync-on = مزامنة الإعدادات قيد التشغيل.
migration-sync-off = مزامنة الإعدادات متوقفة.
migration-synced = تمت مزامنة الإعدادات.
migration-sync-encryption = التشفير
migration-sync-encryption-off-caption = اضبط عبارة مرور لتشفير الإعدادات المتزامنة على هذا الحاسوب قبل وصولها إلى الخادم. عندها يمكن أيضًا مزامنة مساحات العمل وقواعد تنظيف المجلدات وما تعلمه الذكاء الاصطناعي المحلي ومرشّح البريد غير الهام. استخدم عبارة المرور نفسها على كل حاسوب: فلا يمكن استرجاعها.
migration-sync-encryption-on-caption = الإعدادات المتزامنة مشفّرة بعبارة مرورك على هذا الحاسوب: فلا يحتفظ الخادم إلا بما لا يستطيع قراءته. استخدم عبارة المرور نفسها على كل حاسوب.
migration-sync-passphrase = عبارة مرور المزامنة
migration-sync-encrypt = تشفير
migration-sync-change-passphrase = تغيير عبارة المرور
migration-sync-turn-off-encryption = إيقاف التشفير
migration-sync-encrypted = مزامنة الإعدادات مشفّرة.
migration-sync-passphrase-changed = تغيّرت عبارة مرور المزامنة. أدخل الجديدة على حواسيبك الأخرى.
migration-sync-unencrypted = لم تعد مزامنة الإعدادات مشفّرة على هذا الحاسوب.
migration-sync-workspaces = مساحات العمل
migration-sync-workspaces-caption = مساحات العمل وحساباتها (بالعنوان) وتقويماتها وإشعاراتها وجداولها.
migration-sync-cleanup = قواعد التنظيف
migration-sync-cleanup-caption = قواعد تنظيف المجلدات، وإفراغ المهملات والبريد العشوائي عند الإغلاق، والأرشفة حسب التاريخ.
migration-sync-local-ai = تعلّم الذكاء الاصطناعي المحلي
migration-sync-local-ai-caption = كيف فرزتَ البريد إلى فئات الوارد، والردود المقترحة التي اخترتها أو رفضتها.
migration-sync-junk = مرشّح البريد غير الهام
migration-sync-junk-caption = إعدادات مرشّح البريد غير الهام، والبريد الذي علّمته كغير هام أو غير ذلك: يتعلم كل حاسوب من نسخته الخاصة.
migration-sync-notebooks = الدفاتر
migration-sync-notebooks-caption = الدفاتر على هذا الحاسوب وملاحظاتها، الأحدث أولًا، بقدر ما يتسع (2 ميغابايت مضغوطة). أما الدفاتر على خوادم CalDAV فلها خادمها.
migration-sync-notebooks-left-out = { $count ->
        [one] الدفاتر على هذا الحاسوب وملاحظاتها. ملاحظة أقدم واحدة لا تتسع (2 ميغابايت مضغوطة) وتبقى على هذا الحاسوب.
        [two] الدفاتر على هذا الحاسوب وملاحظاتها. ملاحظتان أقدم لا تتسعان (2 ميغابايت مضغوطة) وتبقيان على هذا الحاسوب.
        [few] الدفاتر على هذا الحاسوب وملاحظاتها. { $count } ملاحظات أقدم لا تتسع (2 ميغابايت مضغوطة) وتبقى على هذا الحاسوب.
        [many] الدفاتر على هذا الحاسوب وملاحظاتها. { $count } ملاحظة أقدم لا تتسع (2 ميغابايت مضغوطة) وتبقى على هذا الحاسوب.
       *[other] الدفاتر على هذا الحاسوب وملاحظاتها. { $count } ملاحظة أقدم لا تتسع (2 ميغابايت مضغوطة) وتبقى على هذا الحاسوب.
    }
migration-storage = التخزين
migration-maildir = الاحتفاظ بالبريد المنزَّل كملفات Maildir
migration-maildir-caption = تُحفظ كل رسالة كملف في مجلد Maildir، تقرؤه أدوات mutt وnotmuch والنسخ الاحتياطي، بدلًا من حفظها داخل قاعدة بيانات Picacho. ويعمل بحث Picacho وقوائمه كما هي.
migration-maildir-on = يُحتفظ بالبريد المنزَّل الآن كملفات Maildir.
migration-maildir-off = يُحتفظ بالبريد المنزَّل الآن في قاعدة البيانات.
migration-maildir-moving-out = جارٍ نقل { $count ->
        [one] رسالة واحدة
        [two] رسالتين
        [few] { $count } رسائل
        [many] { $count } رسالة
       *[other] { $count } رسالة
    } إلى ملفات Maildir…
migration-maildir-moving-in = جارٍ نقل { $count ->
        [one] رسالة واحدة
        [two] رسالتين
        [few] { $count } رسائل
        [many] { $count } رسالة
       *[other] { $count } رسالة
    } مرة أخرى إلى قاعدة البيانات…
migration-maildir-kept = { $count ->
        [one] رسالة واحدة محفوظة كملف Maildir.
        [two] رسالتان محفوظتان كملفي Maildir.
        [few] { $count } رسائل محفوظة كملفات Maildir.
        [many] { $count } رسالة محفوظة كملفات Maildir.
       *[other] { $count } رسالة محفوظة كملفات Maildir.
    }
migration-maildir-in-database = يُحتفظ بالبريد المنزَّل في قاعدة بيانات Picacho.
migration-show-folder = إظهار المجلد
migration-restore-or-import = استعادة نسخة احتياطية أو الاستيراد من تطبيق آخر

manage-archive-folder-name = أرشيف Picacho
manage-archive-calendar = التقويم
manage-archive-untitled-note = ملاحظة بلا عنوان
manage-archive-readme = أنشأ Picacho هذا الأرشيف. البريد في «Mail»، مجلد لكل حساب، وكل مجلد بريد ملف mbox (ومجلداته الفرعية في مجلد بالاسم نفسه بجانبه)، ويمكن لـ Thunderbird وApple Mail وmutt وPicacho استيراده. ويحتوي «Local Folders» على البريد المحفوظ على ذلك الحاسوب، بالطريقة نفسها. التقويمات والمهام ملفات iCalendar (‎.ics)، وجهات الاتصال ملفات vCard (‎.vcf)، والملاحظات ملفات يوميات iCalendar وملفات Markdown. يستعيد «settings.picacho-backup» الإعدادات والحسابات من الإعدادات ← النسخ الاحتياطي والمزامنة. ويبيّن «manifest.json» ما الموجود وأين.
manage-archive-made = أُرشف { $messages ->
        [one] رسالة واحدة
        [two] رسالتان
        [few] { $messages } رسائل
        [many] { $messages } رسالة
       *[other] { $messages } رسالة
    } في { $mailboxes ->
        [one] صندوق بريد واحد
        [two] صندوقي بريد
        [few] { $mailboxes } صناديق بريد
        [many] { $mailboxes } صندوق بريد
       *[other] { $mailboxes } صندوق بريد
    }، و{ $events ->
        [one] حدث أو مهمة واحدة
        [two] حدثان ومهمتان
        [few] { $events } أحداث ومهام
        [many] { $events } حدثًا ومهمة
       *[other] { $events } حدث ومهمة
    }، و{ $contacts ->
        [one] جهة اتصال واحدة
        [two] جهتا اتصال
        [few] { $contacts } جهات اتصال
        [many] { $contacts } جهة اتصال
       *[other] { $contacts } جهة اتصال
    } و{ $notes ->
        [one] ملاحظة واحدة
        [two] ملاحظتان
        [few] { $notes } ملاحظات
        [many] { $notes } ملاحظة
       *[other] { $notes } ملاحظة
    }.
manage-archive-left-out = { $count ->
        [one] تعذّرت قراءة رسالة واحدة واستُبعدت.
        [two] تعذّرت قراءة رسالتين واستُبعدتا.
        [few] تعذّرت قراءة { $count } رسائل واستُبعدت.
        [many] تعذّرت قراءة { $count } رسالة واستُبعدت.
       *[other] تعذّرت قراءة { $count } رسالة واستُبعدت.
    }
manage-archive-not-listed = { $count ->
        [one] تعذّر على الخادم سرد رسالة واحدة، وهي ليست في الأرشيف.
        [two] تعذّر على الخوادم سرد رسالتين، وهما ليستا في الأرشيف.
        [few] تعذّر على الخوادم سرد { $count } رسائل، وهي ليست في الأرشيف.
        [many] تعذّر على الخوادم سرد { $count } رسالة، وهي ليست في الأرشيف.
       *[other] تعذّر على الخوادم سرد { $count } رسالة، وهي ليست في الأرشيف.
    }
manage-archive-offline = { $count ->
        [one] تعذّر الوصول إلى خادم حساب واحد: أُرشف البريد الموجود على هذا الحاسوب.
        [two] تعذّر الوصول إلى خادمي حسابين: أُرشف البريد الموجود على هذا الحاسوب.
        [few] تعذّر الوصول إلى خوادم { $count } حسابات: أُرشف البريد الموجود على هذا الحاسوب.
        [many] تعذّر الوصول إلى خوادم { $count } حسابًا: أُرشف البريد الموجود على هذا الحاسوب.
       *[other] تعذّر الوصول إلى خوادم { $count } حساب: أُرشف البريد الموجود على هذا الحاسوب.
    }
manage-archive-not-sealed-archive = هذا ليس أرشيف Picacho مشفّرًا.
manage-archive-damaged = هذا الأرشيف تالف أو غير كامل.
manage-archive-newer-version = أنشأ هذا الأرشيف إصدار أحدث من Picacho ({ $version }). حدّث Picacho لفتحه.
manage-archive-needs-passphrase = اكتب عبارة مرور الأرشيف في «عبارة المرور» أولًا.
manage-archive-wrong-passphrase = عبارة المرور تلك لا تفتح هذا الأرشيف.
manage-backup-schedule-off = متوقف
manage-backup-schedule-daily = يوميًا
manage-backup-schedule-weekly = أسبوعيًا
manage-backup-schedule-settings = الإعدادات والحسابات
manage-backup-schedule-everything = كل شيء
manage-backup-schedule-needs-passphrase = النسخ الاحتياطية المجدولة مشفّرة: احفظ لها عبارة مرور أولًا.
manage-backup-schedule-choose-folder = اختر مجلدًا للنسخ الاحتياطية.
manage-backup-schedule-folder-unwritable = تتعذّر الكتابة إلى مجلد النسخ الاحتياطية.
manage-backup-schedule-no-cloud = لم يُعدّ أي تخزين سحابي. أعدّ واحدًا في الإعدادات ← الكتابة ← المرفقات الكبيرة.
manage-backup-schedule-cloud-unsupported = لا يمكن استخدام هذا التخزين السحابي على هذا الجهاز.
migration-archive = الأرشيف الكامل
migration-archive-caption = كل شيء في ملف ZIP واحد: بريد كل حساباتك في كل مجلد، محفوظًا في شجرته، مع المرفقات والمجلدات المحلية والتقويمات والمهام وجهات الاتصال والملاحظات والإعدادات. يُنزَّل البريد الذي لم يُنزَّل بعد من أجله، ويُحرَّر مجددًا بعد كتابته. وبعبارة مرور يكون الأرشيف مشفّرًا، ويُفتح هنا مرة أخرى إلى ملف ZIP.
migration-archive-export = تصدير الأرشيف…
migration-archive-open = فتح أرشيف مشفّر…
migration-archive-opened = فُتح الأرشيف إلى ملف ZIP.
migration-archiving = جارٍ أرشفة صندوق البريد { $at } من { $total }…
migration-schedule = النسخ الاحتياطية المجدولة
migration-schedule-caption = يُجري Picacho النسخ الاحتياطي من تلقاء نفسه، مشفّرًا بعبارة المرور المحفوظة هنا، ما دام مفتوحًا أو يعمل في الخلفية، ويحتفظ بأحدث النسخ.
migration-schedule-how-often = عدد المرات
migration-schedule-what = ماذا
migration-schedule-settings-caption = الإعدادات والقواعد والتوقيعات وجهات الاتصال والتقويمات المحفوظة هنا، والحسابات: صغيرة وسريعة.
migration-schedule-everything-caption = أرشيف كامل: كل البريد والتقويمات وجهات الاتصال والملاحظات والإعدادات. وقد يكون كبيرًا ويستغرق وقتًا.
migration-schedule-where = أين
migration-schedule-folder = مجلد
migration-schedule-cloud = تخزين سحابي
migration-schedule-no-folder = لم يُختر مجلد بعد.
migration-schedule-device-folder = في الملفات ‹ على جهاز iPhone الخاص بي ‹ Picacho ‹ Backups.
migration-schedule-choose-folder = اختر مجلدًا…
migration-schedule-cloud-caption = في مجلد «Backups» في { $place }.
migration-schedule-cloud-none = أعدّ تخزينًا سحابيًا في الإعدادات ← الكتابة ← المرفقات الكبيرة أولًا.
migration-schedule-keep = الاحتفاظ
migration-schedule-keep-caption = عدد النسخ الاحتياطية المحتفَظ بها؛ وتُحذف الأقدم.
migration-schedule-keep-all = الكل
migration-schedule-credentials-caption = كلمات مرور حساباتك وعمليات تسجيل دخولها، ومفاتيحك، في كل نسخة احتياطية.
migration-schedule-passphrase = عبارة مرور النسخ الاحتياطي
migration-schedule-passphrase-kept = عبارة مرور محفوظة في سلسلة مفاتيح هذا الحاسوب. تتطلبها استعادة نسخة احتياطية، فاحفظها في مكان آمن أيضًا.
migration-schedule-passphrase-needed = النسخ الاحتياطية المجدولة مشفّرة دائمًا. احفظ عبارة المرور التي تُشفَّر بها؛ فاستعادة واحدة تتطلبها.
migration-schedule-save-passphrase = حفظ عبارة المرور
migration-schedule-change-passphrase = تغيير عبارة المرور
migration-schedule-forget-passphrase = نسيان عبارة المرور
migration-schedule-passphrase-saved = حُفظت عبارة المرور للنسخ الاحتياطية المجدولة.
migration-schedule-now = نسخ احتياطي الآن
migration-schedule-making = جارٍ النسخ الاحتياطي…
migration-schedule-never = لم تُجرَ نسخة احتياطية بعد.
migration-schedule-last = آخر نسخة احتياطية { $when }، إلى { $place }.
migration-schedule-failed = تعذّرت النسخة الاحتياطية بتاريخ { $when }: { $error }
migration-schedule-made = أُجري النسخ الاحتياطي باسم { $name }، إلى { $place }.
migration-schedule-already-running = نسخة احتياطية قيد الإجراء بالفعل.
migration-schedule-stopped = أُوقفت النسخة الاحتياطية.
