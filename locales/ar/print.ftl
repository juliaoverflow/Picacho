# Picacho in Arabic: a community translation of locales/en/print.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

print-preview-title = معاينة الطباعة
print-paper = الورق
print-paper-automatic = تلقائي
print-paper-letter = Letter
print-paper-legal = Legal
print-orientation = الاتجاه
print-portrait = طولي
print-landscape = عرضي
print-margins = الهوامش
print-margins-narrow = ضيقة
print-margins-normal = عادية
print-margins-wide = واسعة
print-scale = المقياس
print-headers = الترويسات
print-header-full = كاملة
print-header-compact = مختصرة
print-header-none = بلا
print-footer = التذييل
print-page-numbers = أرقام الصفحات
print-title-and-date = العنوان وتاريخ الطباعة
print-messages = الرسائل
print-each-on-a-new-page = بدء كل رسالة في صفحة جديدة
print-page-of = صفحة { $page } من { $count }
print-messages-title = { $count ->
        [one] رسالة واحدة
        [two] رسالتان
        [few] { $count } رسائل
        [many] { $count } رسالة
       *[other] { $count } رسالة
    }
print-message-count = { $count ->
        [one] رسالة واحدة
        [two] رسالتان
        [few] { $count } رسائل
        [many] { $count } رسالة
       *[other] { $count } رسالة
    }
print-summary = { $count ->
        [one] رسالة واحدة
        [two] رسالتان
        [few] { $count } رسائل
        [many] { $count } رسالة
       *[other] { $count } رسالة
    } · { $pages ->
        [one] صفحة واحدة
        [two] صفحتان
        [few] { $pages } صفحات
        [many] { $pages } صفحة
       *[other] { $pages } صفحة
    }
print-laying-out = جارٍ تنسيق الصفحات…
print-updating = جارٍ التحديث…
print-more-pages-not-shown = { $count ->
        [one] تُطبع صفحة إضافية واحدة لا تُعرض هنا
        [two] تُطبع صفحتان إضافيتان لا تُعرضان هنا
        [few] تُطبع { $count } صفحات إضافية لا تُعرض هنا
        [many] تُطبع { $count } صفحة إضافية لا تُعرض هنا
       *[other] تُطبع { $count } صفحة إضافية لا تُعرض هنا
    }
print-too-many-pages = صفحات كثيرة جدًا: يُستبعد ما لا يتسع في 5000 صفحة (أو 500 لرسالة واحدة)، وتذكر الصفحات ذلك.
print-nothing-to-print = لا شيء للطباعة.
print-save-as = الحفظ بصيغة
print-text = نص
print-print = طباعة…
print-save-as-html = حفظ بصيغة HTML…
print-save-as-text = حفظ كنص…
print-print-selected = طباعة الرسائل المحددة
print-select-messages-to-print = حدّد الرسائل المراد طباعتها أولًا.
print-only-the-first = { $count ->
        [one] تُطبع الرسالة الأولى فقط في المرة الواحدة.
        [two] تُطبع الرسالتان الأوليان فقط في المرة الواحدة.
        [few] تُطبع الرسائل الـ { $count } الأولى فقط في المرة الواحدة.
        [many] تُطبع الرسائل الـ { $count } الأولى فقط في المرة الواحدة.
       *[other] تُطبع الرسائل الـ { $count } الأولى فقط في المرة الواحدة.
    }
print-some-couldnt-be-read = { $count ->
        [one] تعذّر تنزيل رسالة واحدة كاملة: تُطبع معاينتها بدلًا من ذلك.
        [two] تعذّر تنزيل رسالتين كاملتين: تُطبع معاينتاهما بدلًا من ذلك.
        [few] تعذّر تنزيل { $count } رسائل كاملة: تُطبع معاينتها بدلًا من ذلك.
        [many] تعذّر تنزيل { $count } رسالة كاملة: تُطبع معاينتها بدلًا من ذلك.
       *[other] تعذّر تنزيل { $count } رسالة كاملة: تُطبع معاينتها بدلًا من ذلك.
    }
print-saving = جارٍ الحفظ…
print-saved-as-html = حُفظ بصيغة HTML
print-saved-as-text = حُفظ كنص
print-couldnt-save = تعذّر حفظ الملف: { $e }

print-conversation-title = { $subject } ({ $count ->
        [one] رسالة واحدة
        [two] رسالتان
        [few] { $count } رسائل
        [many] { $count } رسالة
       *[other] { $count } رسالة
    })

print-print-conversation = طباعة المحادثة…

print-save-conversation-as-pdf = حفظ المحادثة بصيغة PDF…

print-message-id = Message-ID

print-message-of = الرسالة { $number } من { $count }

print-only-the-preview = تعذّر تنزيل هذه الرسالة كاملة، لذا طُبعت معاينتها فقط.

print-date-span = { $first } – { $last }

print-people = الأشخاص: { $people }

print-people-and-more = الأشخاص: { $people } و{ $count ->
        [one] شخص آخر
        [two] شخصان آخران
        [few] { $count } أشخاص آخرين
        [many] { $count } شخصًا آخر
       *[other] { $count } شخص آخر
    }

print-printed-on = طُبع في { $date }

print-subject = الموضوع

print-page = الصفحة

print-contents = المحتويات

print-contents-page = البدء بصفحة محتويات

print-archival = PDF للأرشفة (PDF/A-2b) عند الحفظ

print-message-cut-short = تتجاوز هذه الرسالة أقصى عدد من الصفحات يُطبع لرسالة واحدة: أُسقط باقيها.

print-messages-left-out = { $count ->
        [one] لم تُطبع رسالة أخرى: تتوقف الطباعة الواحدة عند { $pages } صفحة.
        [two] لم تُطبع رسالتان أخريان: تتوقف الطباعة الواحدة عند { $pages } صفحة.
        [few] لم تُطبع { $count } رسائل أخرى: تتوقف الطباعة الواحدة عند { $pages } صفحة.
        [many] لم تُطبع { $count } رسالة أخرى: تتوقف الطباعة الواحدة عند { $pages } صفحة.
       *[other] لم تُطبع { $count } رسالة أخرى: تتوقف الطباعة الواحدة عند { $pages } صفحة.
    }

print-laying-out-messages = جارٍ تنسيق الرسالة { $done } من { $count }…

print-progress = جارٍ تجهيز الرسالة { $done } من { $count }…

print-saved-not-archival = حُفظ بصيغة PDF؛ تعذّر جعله للأرشفة (PDF/A)، فهو ملف PDF عادي.

print-finding-conversation = جارٍ البحث عن باقي المحادثة…

print-conversation-not-completed = تعذّر الوصول إلى الخادم: لا تُضمَّن إلا رسائل المحادثة الموجودة على هذا الجهاز.

print-saved-archival-outlined = حُفظ بصيغة PDF للأرشفة (PDF/A). رُسم بعض النص كأشكال فلا يمكن البحث فيه: لا يسمح خطه بتضمينه.
