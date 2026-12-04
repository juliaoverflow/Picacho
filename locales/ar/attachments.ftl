# Picacho in Arabic: a community translation of locales/en/attachments.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

attachments-attachments = المرفقات
attachments-browse-attachments = تصفح المرفقات
attachments-search = ابحث في الأسماء والمرسلين والمحتويات
attachments-all-accounts = كل الحسابات
attachments-every-mailbox = كل صندوق بريد
attachments-with-person = مع { $person }
attachments-all-kinds = الكل
attachments-kind-images = الصور
attachments-kind-pdfs = ملفات PDF
attachments-kind-documents = المستندات
attachments-kind-spreadsheets = جداول البيانات
attachments-kind-presentations = العروض التقديمية
attachments-kind-archives = الأرشيفات
attachments-kind-audio = الصوت
attachments-kind-video = الفيديو
attachments-kind-calendar = الدعوات والبطاقات
attachments-kind-emails = الرسائل
attachments-kind-other = أخرى
attachments-newest-first = الأحدث أولًا
attachments-oldest-first = الأقدم أولًا
attachments-largest-first = الأكبر أولًا
attachments-by-name = حسب الاسم
attachments-loading = جارٍ التحميل…
attachments-loading-preview = جارٍ تحميل المعاينة…
attachments-count = { $count ->
        [one] مرفق واحد · { $size }
        [two] مرفقان · { $size }
        [few] { $shown } مرفقات · { $size }
        [many] { $shown } مرفقًا · { $size }
       *[other] { $shown } مرفق · { $size }
    }
attachments-unlisted = { $count ->
        [one] لرسالة أخرى واحدة مرفقات ستُدرج بعد تنزيلها.
        [two] لرسالتين أخريين مرفقات ستُدرج بعد تنزيلهما.
        [few] لـ { $shown } رسائل أخرى مرفقات ستُدرج بعد تنزيلها.
        [many] لـ { $shown } رسالة أخرى مرفقات ستُدرج بعد تنزيلها.
       *[other] لـ { $shown } رسالة أخرى مرفقات ستُدرج بعد تنزيلها.
    }
attachments-none = لا مرفقات هنا
attachments-none-match = لا مرفقات مطابقة
attachments-pick = تحديد
attachments-pick-all = تحديد الكل
attachments-pick-none = مسح التحديد
attachments-picked = { $count ->
        [one] تم تحديد مرفق واحد
        [two] تم تحديد مرفقين
        [few] تم تحديد { $shown }
        [many] تم تحديد { $shown }
       *[other] تم تحديد { $shown }
    }
attachments-save-picked = حفظ في مجلد…
attachments-saving-short = جارٍ الحفظ…
attachments-save-here = حفظ هنا
attachments-delete-picked = حذف من الرسائل…
attachments-deleting-short = جارٍ الحذف…
attachments-delete-picked-title = { $count ->
        [one] هل تريد حذف المرفق من رسالته؟
        [two] هل تريد حذف المرفقين من رسالتيهما؟
        [few] هل تريد حذف { $shown } مرفقات من رسائلها؟
        [many] هل تريد حذف { $shown } مرفقًا من رسائلها؟
       *[other] هل تريد حذف { $shown } مرفق من رسائلها؟
    }
attachments-delete-picked-body = { $count ->
        [one] سيُزال { $size } نهائيًا من رسالة واحدة، من الخادم أيضًا، مع ترك ملاحظة قصيرة مكان كل مرفق. لا يمكن التراجع عن ذلك، لذا احفظ أولًا كل ما تريد الاحتفاظ به.
        [two] سيُزال { $size } نهائيًا من رسالتين، من الخادم أيضًا، مع ترك ملاحظة قصيرة مكان كل مرفق. لا يمكن التراجع عن ذلك، لذا احفظ أولًا كل ما تريد الاحتفاظ به.
        [few] سيُزال { $size } نهائيًا من { $shown } رسائل، من الخادم أيضًا، مع ترك ملاحظة قصيرة مكان كل مرفق. لا يمكن التراجع عن ذلك، لذا احفظ أولًا كل ما تريد الاحتفاظ به.
        [many] سيُزال { $size } نهائيًا من { $shown } رسالة، من الخادم أيضًا، مع ترك ملاحظة قصيرة مكان كل مرفق. لا يمكن التراجع عن ذلك، لذا احفظ أولًا كل ما تريد الاحتفاظ به.
       *[other] سيُزال { $size } نهائيًا من { $shown } رسالة، من الخادم أيضًا، مع ترك ملاحظة قصيرة مكان كل مرفق. لا يمكن التراجع عن ذلك، لذا احفظ أولًا كل ما تريد الاحتفاظ به.
    }
attachments-delete-picked-button = حذف
attachments-deleted-some = { $count ->
        [one] تعذّر حذف مرفقات رسالة واحدة. «{ $subject }»: { $e }
        [two] تعذّر حذف مرفقات رسالتين. «{ $subject }»: { $e }
        [few] تعذّر حذف مرفقات { $shown } رسائل. «{ $subject }»: { $e }
        [many] تعذّر حذف مرفقات { $shown } رسالة. «{ $subject }»: { $e }
       *[other] تعذّر حذف مرفقات { $shown } رسالة. «{ $subject }»: { $e }
    }
attachments-saving = { $count ->
        [one] جارٍ حفظ مرفق واحد…
        [two] جارٍ حفظ مرفقين…
        [few] جارٍ حفظ { $shown } مرفقات…
        [many] جارٍ حفظ { $shown } مرفقًا…
       *[other] جارٍ حفظ { $shown } مرفق…
    }
attachments-saved = { $count ->
        [one] حُفظ مرفق واحد
        [two] حُفظ مرفقان
        [few] حُفظت { $shown } مرفقات
        [many] حُفظ { $shown } مرفقًا
       *[other] حُفظ { $shown } مرفق
    }
attachments-saved-some = { $count ->
        [one] حُفظ { $saved } من مرفق واحد. تعذّر حفظ { $name }: { $e }
        [two] حُفظ { $saved } من مرفقين. تعذّر حفظ { $name }: { $e }
        [few] حُفظ { $saved } من { $shown } مرفقات. تعذّر حفظ { $name }: { $e }
        [many] حُفظ { $saved } من { $shown } مرفقًا. تعذّر حفظ { $name }: { $e }
       *[other] حُفظ { $saved } من { $shown } مرفق. تعذّر حفظ { $name }: { $e }
    }
attachments-show-message = إظهار الرسالة
attachments-preview = معاينة
attachments-close-preview = @إغلاق المعاينة
attachments-no-preview = لا معاينة لهذا النوع من الملفات
