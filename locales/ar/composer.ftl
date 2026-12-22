# Picacho in Arabic: a community translation of locales/en/composer.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

composer-recipients = المستلمون
composer-cc = نسخة (Cc)
composer-bcc = نسخة مخفية (Bcc)
composer-where-replies-go = وجهة الردود
composer-subject = الموضوع
composer-find-an-address = ابحث عن عنوان
composer-write-your-message = اكتب رسالتك…
composer-forward = إعادة توجيه
composer-reply = رد
composer-new-message = رسالة جديدة
composer-pasted-image = صورة ملصوقة.{ $extension }
composer-paste-without-formatting = لصق دون تنسيق
composer-paste-with-formatting = لصق مع التنسيق
composer-choose-a-time-in-the-future = اختر وقتًا في المستقبل.
composer-sends-only-as-its-aliases-choose = لا يرسل { $email } إلا بأسمائه المستعارة. اختر اسمًا مستعارًا في «من».
composer-add-at-least-one-recipient = أضف مستلمًا واحدًا على الأقل.
composer-reply-to = Reply-To: { $e }
composer-send-unencrypted = هل تريد الإرسال دون تشفير؟
composer-send-without-the-quote = إرسال دون الاقتباس
composer-keep-editing = متابعة التحرير
composer-this-message-has-no-subject = ليس لهذه الرسالة موضوع.
composer-the-message-mentions-an-attachment-but = تذكر الرسالة مرفقًا، لكن لم يُرفق شيء.
composer-recipients-outside-organization = { $count ->
        [one] مستلم واحد خارج مؤسستك: { $names }.
        [two] مستلمان خارج مؤسستك: { $names }.
        [few] { $count } مستلمين خارج مؤسستك: { $names }.
        [many] { $count } مستلمًا خارج مؤسستك: { $names }.
       *[other] { $count } مستلم خارج مؤسستك: { $names }.
    }
composer-recipients-outside-organization-more = { $count ->
        [one] مستلم واحد خارج مؤسستك: { $names } و{ $more } آخرون.
        [two] مستلمان خارج مؤسستك: { $names } و{ $more } آخرون.
        [few] { $count } مستلمين خارج مؤسستك: { $names } و{ $more } آخرون.
        [many] { $count } مستلمًا خارج مؤسستك: { $names } و{ $more } آخرون.
       *[other] { $count } مستلم خارج مؤسستك: { $names } و{ $more } آخرون.
    }
composer-reply-goes-to-many = { $count ->
        [one] يذهب هذا الرد إلى شخص واحد.
        [two] يذهب هذا الرد إلى شخصين.
        [few] يذهب هذا الرد إلى { $count } أشخاص.
        [many] يذهب هذا الرد إلى { $count } شخصًا.
       *[other] يذهب هذا الرد إلى { $count } شخص.
    }
composer-schedule-anyway = هل تريد الجدولة على أي حال؟
composer-send-anyway = هل تريد الإرسال على أي حال؟
composer-schedule = جدولة
composer-send = إرسال
composer-not-sent = لم تُرسل { $when }: { $send_error }
composer-scheduled-to-send-it-waits-in = مجدولة للإرسال { $when }. وهي تنتظر في المسودات حتى ذلك الحين ما دام Picacho مفتوحًا.
composer-dont-send-later = عدم الإرسال لاحقًا
composer-remind-me-if-no-reply = ذكّرني إن لم يأتِ رد
composer-reminds-you-if-no-reply = { $days ->
        [1] إذا لم يرد أحد خلال يوم، سيذكّرك Picacho.
        [7] إذا لم يرد أحد خلال أسبوع، سيذكّرك Picacho.
        [14] إذا لم يرد أحد خلال أسبوعين، سيذكّرك Picacho.
       *[other] إذا لم يرد أحد خلال { $days } يومًا، سيذكّرك Picacho.
    }
composer-remind-me-if-nobody-replies = ذكّرني إن لم يرد أحد
composer-dont-remind-me = عدم التذكير
composer-rich-text = نص منسّق
composer-send-later = إرسال لاحقًا
composer-send-later-2 = إرسال لاحقًا
composer-no-templates-yet-write-a-message = لا قوالب بعد. اكتب رسالة ترسلها كثيرًا، ثم احفظها هنا.
composer-save-this-message-as-a-template = حفظ هذه الرسالة كقالب
composer-write-something-first-then-save-it = اكتب شيئًا أولًا، ثم احفظه كقالب
composer-template = قالب
composer-attach = إرفاق
composer-save-draft = حفظ المسودة
composer-move-into-main-window = نقل إلى النافذة الرئيسية
composer-restore = استعادة
composer-minimize = تصغير
composer-exit-full-size = الخروج من الحجم الكامل
composer-full-size = الحجم الكامل
composer-open-in-new-window = فتح في نافذة جديدة
composer-pop-out-reply = إخراج الرد في نافذة
composer-save-and-close = حفظ وإغلاق
composer-new-alias-for = اسم { $label } مستعار جديد لـ { $email }
composer-removed-address = عنوان محذوف
composer-this-address-was-removed-from-choose = أُزيل هذا العنوان من { $email }. اختر عنوانًا آخر.
composer-sent-through = أُرسلت عبر { $host }.
composer-sent-through-s-server = أُرسلت عبر خادم { $email }.
composer-choose-an-alias = اختر اسمًا مستعارًا
composer-sends-only-as-its-aliases-settings = لا يرسل { $email } إلا بأسمائه المستعارة (الإعدادات ← إعادة التوجيه).
composer-no-longer-exists-choose-another-address = لم يعد { $send_as } موجودًا. اختر عنوانًا آخر.
composer-sent-through-from-recipients-see = أُرسلت عبر { $label } من { $email }. يرى المستلمون { $email2 }.
composer-from = من
composer-accounts = الحسابات
composer-through = عبر { $host }
composer-through-2 = عبر { $email }
composer-aliases = أسماء { $label } المستعارة
composer-sends-through = يرسل عبر { $email }
composer-through-3 = { $note } · عبر { $email }
composer-no-address-matches = لا عنوان يطابق.
composer-to = إلى
composer-reply-to-2 = Reply-To
composer-bold = غامق
composer-italic = مائل
composer-underline = تسطير
composer-strikethrough = يتوسطه خط
composer-code = شيفرة
composer-heading = عنوان
composer-bulleted-list = قائمة نقطية
composer-numbered-list = قائمة مرقمة
composer-quote = اقتباس
composer-link = رابط
composer-link-address = عنوان الرابط
composer-remove-link = إزالة الرابط
composer-aligned-left-center = محاذاة لليسار: توسيط
composer-centered-align-right = موسّط: محاذاة لليمين
composer-aligned-right-align-left = محاذاة لليمين: محاذاة لليسار
composer-clear-formatting = مسح التنسيق
composer-no-spelling-suggestions = لا اقتراحات
composer-learn-spelling = تعلّم الإملاء
composer-ignore-spelling = تجاهل الإملاء
composer-spelling-language = لغة التدقيق الإملائي: { $language }
composer-spelling-automatic = تلقائي
composer-spelling-automatic-hint = لغتا التطبيق والنظام
composer-check-spelling-in = التدقيق الإملائي لهذه الرسالة بـ
composer-spelling-looking = جارٍ البحث عن القواميس…
composer-spelling-no-dictionaries = لا توجد قواميس إملائية مثبّتة
composer-spelling-missing = { $language } (لا قاموس هنا)
composer-cut = قص
composer-copy = نسخ
composer-paste = لصق
composer-select-all = تحديد الكل
composer-preview = معاينة
composer-remove = إزالة
composer-sending = جارٍ الإرسال…
composer-draft-saved = حُفظت المسودة
composer-editing = جارٍ التحرير…
composer-send-later-3 = إرسال لاحقًا…
composer-attach-files-or-drop-them-here = أرفق ملفات (أو أفلتها هنا)
composer-templates = القوالب
composer-templates-heading = القوالب
composer-formatting-on-sent-with-bold-lists = التنسيق مفعّل: تُرسل بخط غامق وقوائم وروابط
composer-plain-text-turn-formatting-on = نص عادي: فعّل التنسيق
composer-signed-with-your-openpgp-key = موقّعة بمفتاح OpenPGP الخاص بك
composer-sign-with-your-openpgp-key = التوقيع بمفتاح OpenPGP الخاص بك
composer-signed-with-your-s-mime-certificate = موقّعة بشهادة S/MIME الخاصة بك
composer-sign-with-your-s-mime-certificate = التوقيع بشهادة S/MIME الخاصة بك
composer-normal-priority-mark-as-important = أولوية عادية: تعليم كمهمة
composer-high-priority-mark-as-low-priority = أولوية عالية: تعليم كمنخفضة الأولوية
composer-low-priority-back-to-normal = أولوية منخفضة: العودة إلى العادية
composer-encrypted-to-each-recipients-openpgp-key = مشفّرة بمفتاح OpenPGP لكل مستلم
composer-encrypt-with-openpgp-picacho-looks-up = التشفير باستخدام OpenPGP (يبحث Picacho عن مفاتيح المستلمين)
composer-encrypted-to-each-recipients-s-mime = مشفّرة بشهادة S/MIME لكل مستلم
composer-encrypt-with-s-mime-recipients-must = التشفير باستخدام S/MIME (يجب أن يكون المستلمون قد أرسلوا إليك بريدًا موقّعًا)
composer-the-subject-is-encrypted-too-others = الموضوع مشفّر أيضًا (يرى الآخرون «...»)
composer-encrypt-the-subject-too = تشفير الموضوع أيضًا
composer-using-s-mime-switch-to-openpgp = استخدام S/MIME: التبديل إلى OpenPGP
composer-using-openpgp-switch-to-s-mime = استخدام OpenPGP: التبديل إلى S/MIME
composer-sent-as-inline-pgp = تُرسل بصيغة PGP المضمّنة (نص عادي، للتطبيقات بلا PGP/MIME): التبديل إلى PGP/MIME
composer-sent-as-pgp-mime = تُرسل بصيغة PGP/MIME: التبديل إلى PGP المضمّنة للتطبيقات التي لا تقرأ غيرها
composer-discard-draft = تجاهل المسودة
composer-new-message-2 = رسالة جديدة
composer-slash-heading-1 = عنوان 1
composer-slash-heading-1-detail = عنوان قسم كبير
composer-slash-heading-2 = عنوان 2
composer-slash-heading-2-detail = عنوان قسم
composer-slash-heading-3 = عنوان 3
composer-slash-heading-3-detail = عنوان أصغر
composer-slash-bulleted-list = قائمة نقطية
composer-slash-bulleted-list-detail = قائمة ذات نقاط
composer-slash-numbered-list = قائمة مرقمة
composer-slash-numbered-list-detail = قائمة ذات أرقام
composer-slash-quote = اقتباس
composer-slash-quote-detail = نص مميّز بوصفه مقتبسًا
composer-slash-code-block = كتلة شيفرة
composer-slash-code-block-detail = نص بخط ثابت العرض، كما كُتب
composer-slash-table = جدول
composer-slash-table-detail = شبكة من صفين و3 أعمدة
composer-slash-divider = فاصل
composer-slash-divider-detail = خط عبر الرسالة
composer-slash-emoji = إيموجي
composer-slash-emoji-detail = اختر إيموجي
composer-slash-date = تاريخ اليوم
composer-slash-date-detail = التاريخ، مكتوبًا بالكامل
composer-slash-time = الوقت
composer-slash-time-detail = الوقت الآن
composer-slash-no-match = لا أوامر تطابق
composer-slash-template = قالب
composer-find = بحث
composer-replace-with = الاستبدال بـ
composer-replaced = { $count ->
        [one] استُبدلت نتيجة واحدة
        [two] استُبدلت نتيجتان
        [few] استُبدلت { $count } نتائج
        [many] استُبدلت { $count } نتيجة
       *[other] استُبدلت { $count } نتيجة
    }
composer-no-matches = لا نتائج مطابقة
composer-match-of = { $current } من { $count }
composer-previous-match = السابق
composer-next-match = التالي
composer-match-case = مطابقة حالة الأحرف
composer-replace = استبدال
composer-replace-all = استبدال الكل
composer-close-find = إغلاق البحث
composer-find-and-replace = بحث واستبدال
composer-find-an-emoji = ابحث عن إيموجي
composer-recently-used = المستخدمة مؤخرًا
composer-no-emoji-found = لم يُعثر على إيموجي
composer-insert-emoji = إدراج إيموجي
composer-text-style = لون النص والخط والحجم
composer-automatic-color = تلقائي
composer-no-highlight = بلا تمييز
composer-default-font = خط الرسالة
composer-normal-size = عادي
composer-text-color = لون النص
composer-highlight = تمييز
composer-size = الحجم
composer-font = الخط
composer-table = جدول
composer-insert-table = إدراج جدول
composer-table-size = جدول { $rows } × { $columns }
composer-insert-row-above = إدراج صف أعلاه
composer-insert-row-below = إدراج صف أسفله
composer-insert-column-left = إدراج عمود إلى اليسار
composer-insert-column-right = إدراج عمود إلى اليمين
composer-widen-column = توسيع العمود
composer-narrow-column = تضييق العمود
composer-equal-columns = أعمدة متساوية العرض
composer-delete-row = حذف الصف
composer-delete-column = حذف العمود
composer-delete-table = حذف الجدول
composer-drag-column-edges = اسحب الحواف بين الأعمدة لتغيير حجمها.
composer-pictures-size = الصور: { $size }
composer-pictures-size-tip = حجم إرسال الصور: الأصغر أسرع وتشغل مساحة أقل من صندوق بريد الجميع. انقر للتغيير.
composer-too-large-encrypted = قد تكون هذه المرفقات أكبر من أن تُرسل، ولا تستطيع الرسالة المشفّرة مشاركتها كروابط.
composer-too-large-shared = أكبر من أن تُرسل بالبريد: تذهب أكبر الملفات كروابط من { $host }.
composer-too-large-set-up-cloud = قد تكون هذه المرفقات أكبر من أن تُرسل. أعدّ التخزين السحابي في الإعدادات ← الكتابة لمشاركتها كروابط.
composer-more = المزيد
composer-mail-merge = دمج البريد
composer-mail-merge-2 = دمج البريد…
composer-close-mail-merge = إغلاق دمج البريد
composer-merge-explained = أرسل هذه الرسالة إلى كل شخص في جدول بيانات محفوظ بصيغة CSV. ضع العنصر النائب لعمود في الموضوع أو النص، فتحصل كل رسالة على قيمة ذلك الشخص.
composer-merge-choose = اختر ملف CSV…
composer-merge-other-file = ملف آخر…
composer-merge-file = { $file }: { $count ->
        [one] صف واحد
        [two] صفان
        [few] { $count } صفوف
        [many] { $count } صفًا
       *[other] { $count } صف
    }
composer-merge-addresses-from = العناوين من العمود
composer-merge-next-column = استخدام العمود التالي
composer-merge-placeholders = العناصر النائبة (توضع عند المؤشر)
composer-merge-preview = الرسالة { $current } من { $count }
composer-merge-to = إلى: { $to }
composer-merge-skipped = { $count ->
        [one] صف واحد بلا عنوان بريد إلكتروني ويُتخطّى.
        [two] صفان بلا عنوان بريد إلكتروني ويُتخطّيان.
        [few] { $count } صفوف بلا عنوان بريد إلكتروني وتُتخطّى.
        [many] { $count } صفًا بلا عنوان بريد إلكتروني وتُتخطّى.
       *[other] { $count } صف بلا عنوان بريد إلكتروني وتُتخطّى.
    }
composer-merge-no-copies = لا يُستخدم Cc وBcc: تذهب كل رسالة إلى عنوان صفها فقط.
composer-merge-no-addresses = لا صف فيه عنوان بريد إلكتروني في العمود المختار.
composer-merge-confirm = { $count ->
        [one] هل تريد إرسال رسالة مخصّصة واحدة؟
        [two] هل تريد إرسال رسالتين مخصّصتين؟
        [few] هل تريد إرسال { $count } رسائل مخصّصة؟
        [many] هل تريد إرسال { $count } رسالة مخصّصة؟
       *[other] هل تريد إرسال { $count } رسالة مخصّصة؟
    }
composer-merge-send = { $count ->
        [one] إرسال رسالة واحدة
        [two] إرسال رسالتين
        [few] إرسال { $count } رسائل
        [many] إرسال { $count } رسالة
       *[other] إرسال { $count } رسالة
    }
composer-merge-sending = جارٍ إرسال { $current } من { $count }…
composer-snippets = المقتطفات
composer-snippet = مقتطف
composer-save-selection-as-snippet = حفظ التحديد كمقتطف
composer-select-text-for-a-snippet = حدّد النص المراد الاحتفاظ به كمقتطف أولًا.
composer-ask-for-read-receipt = طلب إيصال قراءة
composer-ask-for-delivery-receipt = طلب تقارير التسليم
composer-custom-headers = ترويسات مخصّصة
composer-custom-headers-add = إضافة ترويسات مخصّصة…
composer-custom-headers-edit = { $count ->
        [one] ترويسات مخصّصة (1)…
       *[other] ترويسات مخصّصة ({ $count })…
    }
composer-custom-headers-summary = ترويسات مخصّصة: { $names }
composer-custom-headers-placeholder = X-Header-Name: value
composer-custom-headers-caption = واحدة في كل سطر، بصيغة «X-Name: value». تبدأ الأسماء بـ «X-».
composer-custom-headers-close = إغلاق الترويسات المخصّصة
composer-edit-html = تحرير HTML
composer-html-source-back = العودة إلى المحرر المنسّق
composer-html-source-notice = تحرير HTML: يُرسل كما كُتب. وقد تُبسِّط العودة إلى المحرر المنسّق ما لا يستطيع عرضه، مثل بعض التخطيطات.
composer-autocrypt-tip-encrypt = يقترح Autocrypt التشفير
composer-autocrypt-tip-discourage = لا يشجّع Autocrypt عليه: قد لا يقرأ بعض المستلمين البريد المشفّر
composer-autocrypt-tip-disable = لا يُعرف مفتاح بعد لبعض المستلمين
composer-autocrypt-suggests-encrypting = كل من تكتب إليهم يستطيعون قراءة البريد المشفّر ويفضّلونه (Autocrypt).
composer-autocrypt-suggests-encrypting-reply = هذا ردّ على بريد مشفّر، وكل من تكتب إليهم يستطيعون قراءة البريد المشفّر: هل تريد تشفير الرد أيضًا؟
composer-autocrypt-encrypt = تشفير

composer-autocrypt-not-now = ليس الآن
composer-autocrypt-discourages-encrypting = قد لا يستطيع بعض المستلمين قراءة البريد المشفّر: مفتاحهم قديم (جاء بريدهم بدونه منذ فترة) أو جاء من رسالة شخص آخر فقط.
composer-autocrypt-no-key-yet = لا يُعرف مفتاح بعد لبعض المستلمين؛ ويبحث عنهم Picacho عند الإرسال، ويذكر من ليس لديه مفتاح.
composer-autocrypt-discouraged-doubt = قد لا يستطيع بعض المستلمين قراءة البريد المشفّر: مفتاحهم قديم أو جاء من رسالة شخص آخر فقط (Autocrypt).

composer-available-times = إدراج الأوقات المتاحة…
composer-available-title = إدراج الأوقات المتاحة
composer-available-close = إغلاق الأوقات المتاحة
composer-available-explained = أوقات فراغك ضمن ساعات عملك، من التقويم، تُكتب حيث يوجد المؤشر.
composer-available-length = مدة الاجتماع
composer-available-minutes = { $minutes } د
composer-available-within = خلال
composer-available-days = { $days ->
        [one] يوم واحد
        [two] يومين
        [few] { $days } أيام
        [many] { $days } يومًا
       *[other] { $days } يوم
    }
composer-available-also-in = عرض الأوقات أيضًا بتوقيت
composer-available-zone-hint = مدينة الطرف الآخر أو منطقته (اختياري)
composer-available-looking = جارٍ الاطلاع على تقويمك…
composer-available-none = لا يوجد وقت فراغ ضمن ساعات عملك في تلك الفترة.
composer-available-no-calendar = صِل تقويمًا لعرض أوقات فراغك.
composer-available-insert = إدراج
composer-slash-available = الأوقات المتاحة
composer-slash-available-detail = أوقات فراغك من التقويم

# Plus addressing (you+tag@domain) in From.
composer-plus-tag = +وسم
composer-plus-tag-make = الإرسال من عنوان +وسم مُنشأ للمستلم
composer-plus-tag-another = إنشاء وسم آخر
composer-plus-tag-remove = الإرسال من العنوان بلا وسم
composer-plus-tag-placeholder = وسم
composer-plus-tag-invalid = لا يمكن أن يكون «{ $tag }» وسمًا: استخدم الحروف والأرقام و«-» و«_» و«.» حتى 40.
composer-assist = المساعدة في الكتابة
composer-assist-menu-caption = تعمل على ما حدّدته، أو على كل ما كتبته.
composer-assist-replies = اقتراح ردود
composer-assist-expand = اكتبه كاملًا
composer-assist-professional = اجعله احترافيًا
composer-assist-friendly = اجعله ودودًا
composer-assist-concise = اجعله موجزًا
composer-assist-proofread = تدقيق لغوي
composer-assist-slash-detail = المساعدة في الكتابة، على هذا الجهاز
composer-assist-working = جارٍ الكتابة على هذا الجهاز…
composer-assist-stop = إيقاف
composer-assist-close = إغلاق
composer-assist-try-again = حاول مرة أخرى
composer-assist-replace = استبدال
composer-assist-open-settings = فتح الإعدادات
composer-assist-unchanged = لا حاجة إلى تصحيحات.
composer-assist-ready = الاقتراح جاهز.
composer-assist-replies-ready = { $count ->
        [one] اقتُرح رد واحد.
        [two] اقتُرح ردان.
        [few] اقتُرحت { $count } ردود.
        [many] اقتُرح { $count } ردًّا.
       *[other] اقتُرح { $count } رد.
    }
composer-assist-changes = { $count ->
        [one] تغيير واحد
        [two] تغييران
        [few] { $count } تغييرات
        [many] { $count } تغييرًا
       *[other] { $count } تغيير
    }
composer-assist-written-by = كتبه { $service }. راجعه قبل إرساله: فقد يخطئ.
composer-assist-on-device = يعمل على هذا الجهاز. لا يُرسل شيء إلى أي مكان ولا يُحتفظ بشيء.
composer-assist-not-in-html = تعمل المساعدة في الكتابة على نص الرسالة، لا على HTML المكتوب يدويًا.
composer-assist-select-text = يحتوي هذا الجزء على صور أو جداول أو خطوط. حدّد النص المراد العمل عليه.
composer-assist-changed = تغيّر النص منذ كتابة هذا. حاول مرة أخرى.

composer-plus-tag-refused-before = سبق أن رفض خادم هذا العنوان عناوينه بعلامة +

composer-tuta-templates = قوالب Tuta

composer-tuta-knowledge-base = قاعدة المعرفة

composer-tuta-keys-changed = { $count ->
        [zero] لم تتغير أي مفاتيح لـ { $addresses }.
        [one] تغيّر مفتاح { $addresses }. لن يرسل Tuta قبل أن تقبله.
        [two] تغيّر مفتاحا { $addresses }. لن يرسل Tuta قبل أن تقبلهما.
        [few] تغيّرت مفاتيح { $addresses }. لن يرسل Tuta قبل أن تقبلها.
        [many] تغيّرت مفاتيح { $addresses }. لن يرسل Tuta قبل أن تقبلها.
       *[other] تغيّرت مفاتيح { $addresses }. لن يرسل Tuta قبل أن تقبلها.
    }

composer-tuta-keys-accept = قبول المفاتيح الجديدة

composer-tuta-keys-accepting = جارٍ القبول…

composer-proton-options = كلمة المرور وانتهاء الصلاحية

composer-proton-password = كلمة مرور للمستلمين خارج Proton

composer-proton-hint = تلميح كلمة المرور

composer-proton-password-caption = يقرأ المستلمون الذين لا يستطيع Proton التشفير لهم الرسالة على موقع Proton بهذه الكلمة. أبلغهم بكلمة المرور بطريقة أخرى.

composer-proton-expires = الحذف لدى الجميع بعد

composer-proton-expires-never = أبدًا

composer-proton-expires-hour = ساعة واحدة

composer-proton-expires-day = يوم واحد

composer-proton-expires-week = أسبوع واحد

composer-proton-expires-four-weeks = 4 أسابيع

composer-proton-summary-both = محمية بكلمة مرور وتُحذف تلقائيًا بعد الإرسال

composer-proton-summary-password = محمية بكلمة مرور للمستلمين خارج Proton

composer-proton-summary-expires = تُحذف تلقائيًا لدى الجميع بعد الإرسال

composer-tuta-options = كلمة مرور للمستلمين خارج Tuta

composer-tuta-password = كلمة مرور للمستلمين خارج Tuta

composer-tuta-password-caption = يقرأ المستلمون الذين ليس لديهم Tuta الرسالة على موقع Tuta بهذه الكلمة. أبلغهم بكلمة المرور بطريقة أخرى.

composer-tuta-summary-password = محمية بكلمة مرور للمستلمين خارج Tuta

composer-server-files-title = إرفاق من ملفات الخادم

composer-server-files-reading = جارٍ قراءة ملفات الخادم…

composer-server-files-none = لا يحفظ الخادم أي ملفات بعد.

composer-server-files-attach = إرفاق { $name }

composer-set-expiry-date = تعيين تاريخ الانتهاء…

composer-change-expiry-date = تغيير تاريخ الانتهاء…

composer-expiry-date = تاريخ الانتهاء

composer-expiry-date-2 = تاريخ الانتهاء

composer-set-expiry = تعيين

composer-expires-on = ينتهي { $when }

composer-change-expiry = تغيير

composer-remove-expiry = إزالة
