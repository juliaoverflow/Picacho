# Picacho in Arabic: a community translation of locales/en/later.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

later-snoozing-needs-mail-kept-on-the = تتطلب الغفوة أن يكون البريد محفوظًا على الخادم (IMAP).
later-snooze-until = غفوة حتى
later-snoozed-messages-until = { $count ->
        [1] غفوة حتى { $when }
       *[other] أُغفيت { $count } رسائل حتى { $when }
    }
later-couldnt-snooze = تعذّرت الغفوة: { $e }
later-back-from-snooze = عادت من الغفوة: { $subject }
later-snoozed-messages-are-back-in-the = عادت { $count } رسائل غافية إلى الوارد
later-couldnt-bring-back-snoozed-mail = تعذّرت إعادة البريد الغافي: { $e }
later-unsnooze = إلغاء الغفوة
later-snooze-until-another-time = @غفوة حتى وقت آخر
later-snoozed-until-it-comes-back-to = غفوة حتى { $when }. ستعود إلى الوارد كرسالة غير مقروءة.
later-searching-on-the-server = جارٍ البحث في { $mailbox_label } على الخادم…
later-try-again = حاول مرة أخرى
later-the-newest-of-matches-on-the = { $count ->
        [one] أحدث { $newest } من أصل { $total } نتيجة مطابقة على الخادم
        [two] أحدث { $newest } من أصل { $total } نتيجتين مطابقتين على الخادم
        [few] أحدث { $newest } من أصل { $total } نتائج مطابقة على الخادم
        [many] أحدث { $newest } من أصل { $total } نتيجة مطابقة على الخادم
       *[other] أحدث { $newest } من أصل { $total } نتيجة مطابقة على الخادم
    }
later-no-matches-on-the-server = لا نتائج مطابقة على الخادم
later-matches-on-the-server = { $count ->
        [one] نتيجة مطابقة واحدة على الخادم
        [two] نتيجتان مطابقتان على الخادم
        [few] { $shown } نتائج مطابقة على الخادم
        [many] { $shown } نتيجة مطابقة على الخادم
       *[other] { $shown } نتيجة مطابقة على الخادم
    }
later-show-local-matches = إظهار النتائج المحلية
later-only-mail-on-this-computer-is = يُبحث في البريد الموجود على هذا الجهاز فقط.
later-search-gmail = البحث في Gmail · ↩
later-search-the-server = البحث في الخادم · ↩
later-show-all-mail = إظهار كل البريد
later-searches-on-the-server-look-in-an-accounts-folders = تبحث عمليات البحث المحفوظة على الخادم في مجلدات حساب واحد: افتح أحدها، أو «كل البريد» في الحساب، أولًا.
later-running-a-search-kept-on-the-server = جارٍ تشغيل «{ $name }» في { $mailbox_label } على الخادم…
later-a-search-kept-on-the-server-found-nothing = «{ $name }» على الخادم لا تجد شيئًا هنا
later-the-newest-a-search-kept-on-the-server-found = { $count ->
        [one] أحدث { $newest } من أصل { $total } رسالة تجدها «{ $name }» على الخادم
        [two] أحدث { $newest } من أصل { $total } رسالتين تجدهما «{ $name }» على الخادم
        [few] أحدث { $newest } من أصل { $total } رسائل تجدها «{ $name }» على الخادم
        [many] أحدث { $newest } من أصل { $total } رسالة تجدها «{ $name }» على الخادم
       *[other] أحدث { $newest } من أصل { $total } رسالة تجدها «{ $name }» على الخادم
    }
later-what-a-search-kept-on-the-server-found = { $count ->
        [one] رسالة واحدة تجدها «{ $name }» على الخادم
        [two] رسالتان تجدهما «{ $name }» على الخادم
        [few] { $shown } رسائل تجدها «{ $name }» على الخادم
        [many] { $shown } رسالة تجدها «{ $name }» على الخادم
       *[other] { $shown } رسالة تجدها «{ $name }» على الخادم
    }
later-dont-send = عدم الإرسال
later-send-receipt = إرسال الإيصال
later-asks-to-be-told-when-youve = يطلب { $sender } إعلامه عند قراءتك هذه الرسالة.
later-asks-that-be-told-when-youve = يطلب { $sender } إعلام { $receipt_to } عند قراءتك هذه الرسالة.
later-read-receipt-sent = أُرسل إيصال القراءة
later-the-read-receipt-wasnt-sent = لم يُرسل إيصال القراءة: { $e }
later-the-originals-attachments-couldnt-be-added = تعذّرت إضافة مرفقات الرسالة الأصلية: { $e }
