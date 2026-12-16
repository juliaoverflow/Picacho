# Picacho in Arabic: a community translation of locales/en/preview.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

preview-view = عرض
preview-pages = الصفحات
preview-text = النص
preview-table = جدول
preview-source = المصدر
preview-zoom-out = تصغير
preview-zoom-in = تكبير
preview-fit = ملاءمة العرض
preview-wrap = التفاف الأسطر
preview-summary-pdf = { $pages ->
        [one] PDF · صفحة واحدة
        [two] PDF · صفحتان
        [few] PDF · { $pages } صفحات
        [many] PDF · { $pages } صفحة
       *[other] PDF · { $pages } صفحة
    }
preview-summary-table = { $rows ->
        [one] صف واحد
        [two] صفّان
        [few] { $rows } صفوف
        [many] { $rows } صفًا
       *[other] { $rows } صف
    } × { $columns ->
        [one] عمود واحد
        [two] عمودان
        [few] { $columns } أعمدة
        [many] { $columns } عمودًا
       *[other] { $columns } عمود
    }
preview-summary-text = { $encoding } · { $lines ->
        [one] سطر واحد
        [two] سطران
        [few] { $lines } أسطر
        [many] { $lines } سطرًا
       *[other] { $lines } سطر
    }
preview-summary-document = نص مقروء من المستند (دون تنسيقه)
preview-pdf-no-pages = { $error } يُعرض نصه بدلًا منها.
preview-more-pages = { $count ->
        [one] لا تُعرض صفحة إضافية واحدة.
        [two] لا تُعرض صفحتان إضافيتان.
        [few] لا تُعرض { $count } صفحات إضافية.
        [many] لا تُعرض { $count } صفحة إضافية.
       *[other] لا تُعرض { $count } صفحة إضافية.
    }
preview-truncated = هذا الملف طويل: لا تُعرض إلا بدايته.
preview-bidi = { $count ->
        [one] يحتوي هذا النص على حرف يغيّر ترتيب عرض النص. يُعرض برمزه (مثل ⟨U+202E⟩) حتى لا يتمكن من تمويه النص.
        [two] يحتوي هذا النص على حرفين يغيّران ترتيب عرض النص. يُعرضان برمزيهما (مثل ⟨U+202E⟩) حتى لا يتمكنا من تمويه النص.
        [few] يحتوي هذا النص على { $count } حروف تغيّر ترتيب عرض النص. تُعرض برموزها (مثل ⟨U+202E⟩) حتى لا تتمكن من تمويه النص.
        [many] يحتوي هذا النص على { $count } حرفًا تغيّر ترتيب عرض النص. تُعرض برموزها (مثل ⟨U+202E⟩) حتى لا تتمكن من تمويه النص.
       *[other] يحتوي هذا النص على { $count } حرف تغيّر ترتيب عرض النص. تُعرض برموزها (مثل ⟨U+202E⟩) حتى لا تتمكن من تمويه النص.
    }
preview-loading = جارٍ فتح { $name }…
preview-pdf-text-loading = جارٍ قراءة نص ملف PDF…
preview-page-of = الصفحة { $page } من { $count }
preview-read-only = معاينة للقراءة فقط: لا يُشغَّل أي شيء في هذا الملف، ولا يُحمَّل أي شيء يرتبط به.
preview-copy-text = نسخ النص
preview-copied = نُسخ النص إلى الحافظة.
preview-open-elsewhere = فتح في تطبيق آخر
preview-file-too-large = هذا الملف أكبر من أن تمكن معاينته. افتحه في تطبيق آخر أو احفظه.
preview-not-text = هذا الملف ليس نصًا، لذا لا يمكن عرضه كنص.
preview-no-text = تعذّرت قراءة أي نص من هذا الملف.
preview-pdf-invalid = هذا ليس ملف PDF يستطيع Picacho قراءته، أو أنه تالف.
preview-pdf-encrypted = ملف PDF هذا محمي بكلمة مرور، لذا لا يمكن عرض صفحاته.
preview-pdf-no-such-page = هذه الصفحة ليست في ملف PDF.
preview-pdf-page-size-invalid = حجم هذه الصفحة غير صالح.
preview-pdf-page-unreadable = تعذّر رسم هذه الصفحة.
preview-pdf-too-slow = استغرق رسم هذه الصفحة وقتًا طويلًا، فأُوقف.
preview-pdf-renderer-stopped = تعذّر رسم صفحات ملف PDF: توقف الرسم، ربما لأن الملف يحتاج إلى ذاكرة كبيرة جدًا.

preview-document = المستند
preview-summary-word = { $blocks ->
        [one] مستند · فقرة واحدة
        [two] مستند · فقرتان
        [few] مستند · { $blocks } فقرات
        [many] مستند · { $blocks } فقرة
       *[other] مستند · { $blocks } فقرة
    }
preview-summary-sheets = { $sheets ->
        [one] ورقة واحدة
        [two] ورقتان
        [few] { $sheets } أوراق
        [many] { $sheets } ورقة
       *[other] { $sheets } ورقة
    }
preview-sheet-number = الورقة { $n }
preview-pdf-encrypted-ask = ملف PDF هذا محمي بكلمة مرور. اكتبها لعرض صفحاته ونصه.
preview-pdf-password = كلمة المرور
preview-pdf-unlock = فتح
preview-pdf-wrong-password = كلمة المرور هذه لا تفتح ملف PDF هذا.
preview-pdf-password-kept = تُستخدم كلمة المرور لفتح ملف PDF هذا هنا فقط، وتُنسى عند إغلاق المعاينة.
preview-pdf-unsupported-encryption = ملف PDF هذا مشفّر بطريقة لا يستطيع Picacho قراءتها.
preview-pdf-text-progress = جارٍ قراءة نص ملف PDF: الصفحة { $page } من { $count }…
preview-pdf-no-text = لا يحتوي ملف PDF هذا على نص يمكن قراءته: قد تكون صفحاته صورًا (مسحًا ضوئيًا).

preview-server-couldnt-convert = تعذّر على خادم البريد تحويل هذا الملف للمعاينة.
