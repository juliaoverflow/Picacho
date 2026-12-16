# Picacho in Arabic: a community translation of locales/en/storage.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

storage-title = التخزين

storage-caption = ما يشغله بريدك على خوادمه وعلى هذا الجهاز، وما ينبغي تنظيفه أولًا. «إزالة» تُخرج المرفقات من الرسالة، على خادمها أيضًا، وتترك ملاحظة قصيرة مكان كل مرفق؛ و«فصل» يحفظها في ملف أولًا.

storage-refresh = تحديث

storage-measuring = جارٍ القياس…

storage-measured = قيس في { $when }

storage-couldnt-measure = تعذّر قياس التخزين: { $e }

storage-mailboxes = صناديق البريد

storage-account-here = عدد الرسائل هنا: { $shown }، { $size }

storage-account-attachments = { $size } في رسائل ذات مرفقات

storage-deleted-storage = منها { $size } بريد محذوف ما زال الخادم يحتفظ به.

storage-server-folders = على الخادم: { $folders }

storage-show-for = عرض القوائم لـ

storage-all-accounts = كل الحسابات

storage-on-this-device = على هذا الجهاز

storage-device-total = يشغل Picacho ‏{ $size } على هذا الجهاز

storage-database = قاعدة بيانات البريد

storage-database-caption = القوائم والنصوص والإعدادات، منها { $size } من الرسائل المنزّلة.

storage-database-free = منها { $size } مساحة فارغة يمكن إعادتها.

storage-database-free-on-quit = منها { $size } مساحة فارغة تُعاد عند إغلاق Picacho.

storage-give-back = إعادة المساحة الفارغة

storage-giving-back = جارٍ الإعادة…

storage-space-given-back = صغرت قاعدة بيانات البريد بمقدار { $size }.

storage-nothing-to-give-back = لم تكن هناك مساحة فارغة لإعادتها بعد. تُعاد عند إغلاق Picacho.

storage-maildir = تخزين Maildir

storage-maildir-caption = الرسائل المنزّلة محفوظة كملفات، كما يحفظها تخزين Maildir في النسخ الاحتياطي والمزامنة.

storage-local-folders-caption = بريد محفوظ على هذا الجهاز بمعزل عن أي حساب.

storage-models-caption = نماذج لرموز تسجيل الدخول والتواريخ والفئات والملخصات.

storage-translation-models = نماذج الترجمة

storage-translation-models-caption = لغات Envoy Translate، لترجمة البريد على هذا الجهاز.

storage-opened = المرفقات المفتوحة

storage-opened-caption = نسخ صُنعت لفتح المرفقات في تطبيقات أخرى، وتُصنع من جديد عند الحاجة.

storage-clear = مسح

storage-clearing = جارٍ المسح…

storage-opened-cleared = مُسح { $size } من نسخ المرفقات المفتوحة.

storage-partials = تنزيلات غير مكتملة

storage-partials-caption = أجزاء من رسائل كبيرة ما زالت قيد التنزيل. تُزال بعد أسبوع من توقفها.

storage-manage = إدارة

storage-open = فتح

storage-at-least = { $size } على الأقل

storage-top-senders = أكبر المرسلين

storage-senders-caption = من يشغل بريده أكبر مساحة، كما تقيسها الخوادم.

storage-unknown-sender = بلا مرسل

storage-messages = عدد الرسائل: { $shown }

storage-show-mail = عرض البريد

storage-largest-messages = أكبر الرسائل

storage-largest-attachments = أكبر المرفقات

storage-strip-caption = «إزالة» و«فصل» تسألان أولًا. تُعاد كتابة الرسالة دون مرفقاتها وتُعاد إلى مكانها بعلاماتها وتاريخها قبل حذف الأصلية.

storage-largest-local = الأكبر في المجلدات المحلية

storage-nothing-here = لا شيء هنا بعد.

storage-strip = إزالة

storage-detach = فصل…

storage-local-detach-body = ستُحفظ { $names } في المكان الذي تختاره بعد ذلك، ثم تُزال من ملف هذه الرسالة. ستذكر ملاحظة في الرسالة مكان حفظ كل منها. لا يمكن التراجع عن ذلك. إن كانت الرسالة موقّعة، يُزال توقيعها أيضًا.

storage-local-delete-body = ستُزال { $names } نهائيًا من ملف هذه الرسالة، مع ترك ملاحظة قصيرة مكان كل منها. لا يمكن التراجع عن ذلك، فاحفظ أولًا ما تريد الاحتفاظ به. إن كانت الرسالة موقّعة، يُزال توقيعها أيضًا.

storage-local-changed = تغيّر ملف الرسالة أثناء إزالة مرفقاتها، لذا لم يُزل شيء. حاول مرة أخرى.

storage-deleted-messages = { $count ->
        [zero] لا توجد رسائل على الخادم معلَّمة كمحذوفة.
        [one] رسالة واحدة ({ $shown }) على الخادم معلَّمة كمحذوفة.
        [two] رسالتان ({ $shown }) على الخادم معلَّمتان كمحذوفتين.
        [few] { $shown } رسائل على الخادم معلَّمة كمحذوفة.
        [many] { $shown } رسالة على الخادم معلَّمة كمحذوفة.
       *[other] { $shown } رسالة على الخادم معلَّمة كمحذوفة.
    }
