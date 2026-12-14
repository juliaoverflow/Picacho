patch-series-title = إرسال الرقع

patch-series-palette = إرسال الرقع…

patch-series-palette-keywords = git send-email format-patch رقعة سلسلة رسالة تقديم

patch-series-explained = تُرسل كل رقعة في رسالة خاصة بها، مرقّمة وضمن سلسلة الأولى، كما يرسلها git send-email.

patch-series-choose-files = اختيار ملفات الرقع…

patch-series-choose-repository = اختيار مستودع…

patch-series-choose-repository-first = اختر مستودعًا أولًا.

patch-series-range = الإيداعات

patch-series-range-placeholder = origin/main.. أو ‎-3

patch-series-load = تحميل

patch-series-reading = جارٍ قراءة الرقع…

patch-series-from = من { $address }

patch-series-to = إلى

patch-series-to-placeholder = العناوين، مفصولة بفواصل

patch-series-cc = نسخة

patch-series-cc-placeholder = العناوين، مفصولة بفواصل

patch-series-answer = ردًا على «{ $subject }»

patch-series-answer-caption = يضع السلسلة ضمن سلسلة هذه الرسالة، مثل رسالة التقديم للإصدار السابق.

patch-series-prefix = البادئة

patch-series-version = الإصدار

patch-series-cover = رسالة التقديم

patch-series-cover-caption = تُرسل أولًا وتعرّف بالسلسلة.

patch-series-cover-subject = موضوع رسالة التقديم

patch-series-cover-placeholder = ما الذي تفعله السلسلة، ولماذا

patch-series-count =
    { $count ->
        [zero] لا رقع
        [one] رقعة واحدة
        [two] رقعتان
        [few] { $count } رقع
        [many] { $count } رقعة
       *[other] { $count } رقعة
    }

patch-series-send =
    { $count ->
        [one] إرسال
        [two] إرسال رسالتين
        [few] إرسال { $count } رسائل
        [many] إرسال { $count } رسالة
       *[other] إرسال { $count } رسالة
    }

patch-series-sending = جارٍ الإرسال…

patch-series-sent =
    { $count ->
        [one] أُرسلت الرقعة.
        [two] أُرسلت رسالتان.
        [few] أُرسلت { $count } رسائل.
        [many] أُرسلت { $count } رسالة.
       *[other] أُرسلت { $count } رسالة.
    }

patch-series-stopped =
    { $sent ->
        [0] لم يُرسل شيء: { $error }
       *[other] توقف بعد { $sent } من { $count }: { $error }
    }

patch-series-no-account = أضف حسابًا لإرسال الرقع منه.

patch-series-nothing-to-send = اختر الرقع المراد إرسالها أولًا.

patch-series-add-recipient = أضف عنوانًا واحدًا على الأقل في «إلى».

patch-series-version-invalid = يجب أن يكون الإصدار رقمًا من 1 فما فوق.

patch-series-cover-needs-subject = أعطِ رسالة التقديم موضوعًا.

patch-series-not-a-patch = هذه ليست رقعًا من git format-patch.

patch-series-file-not-a-patch = { $name } ليس رقعة من git format-patch.

patch-series-not-utf8 = الرقع ليست نصًا بترميز UTF-8.

patch-series-file-not-utf8 = { $name } ليس نصًا بترميز UTF-8.

patch-series-cant-read = تتعذر قراءة { $name }.

patch-series-too-large = الرقع أكبر من أن تُرسل.

patch-series-too-many = يمكن أن تضم السلسلة { $most } رقعة على الأكثر.

patch-series-range-invalid = اكتب الإيداعات كما يقبلها Git، مثل origin/main.. أو ‎-3.

patch-series-range-empty = لا توجد إيداعات في هذا النطاق.

patch-series-not-a-repository = يتعذر فتح هذا المجلد.

patch-series-no-git = Git غير مثبّت، أو لا يجده Picacho.

patch-series-git-failed = تعذّر تشغيل Git.

patch-series-git-too-long = استغرق Git وقتًا طويلًا فأُوقف.

patch-series-git-said = تعذّر على Git كتابة الرقع: { $error }

patch-series-sending-soon =
    { $count ->
        [one] جارٍ إرسال الرقعة…
        [two] جارٍ إرسال رسالتين…
        [few] جارٍ إرسال { $count } رسائل…
        [many] جارٍ إرسال { $count } رسالة…
       *[other] جارٍ إرسال { $count } رسالة…
    }

patch-series-canceled = لم تُرسل الرقع.

patch-series-send-rest =
    { $count ->
        [one] إرسال الأخيرة
        [two] إرسال الرسالتين الباقيتين
        [few] إرسال الـ { $count } الباقية
        [many] إرسال الـ { $count } الباقية
       *[other] إرسال الـ { $count } الباقية
    }

patch-series-partly-sent = أُرسلت { $sent } من { $count }. يواصل «إرسال» بالباقي كما أُعدّ، ضمن السلسلة نفسها.

patch-series-sign = توقيع كل رقعة

patch-series-sign-caption = يُوقَّع بمفتاح OpenPGP أو شهادة S/MIME الخاصة بك، في مرفق يتجاوزه git am.
