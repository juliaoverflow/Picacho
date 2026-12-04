# Picacho in Arabic: a community translation of locales/en/retention.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

retention-archive-single = مجلد واحد
retention-archive-yearly = حسب السنة
retention-archive-monthly = حسب الشهر
retention-disposal-trash = نقل إلى سلة المهملات
retention-disposal-delete = حذف نهائي
retention-no-date = لا مجلد مؤرَّخ لهذه الرسالة.
retention-folder-not-made = لم ينشئ الخادم المجلد { $name }.
retention-not-for-this-mailbox = لا يمكن ضبط قواعد التنظيف لصندوق البريد هذا.
retention-archiving = الأرشفة
retention-file-archived-mail = تصنيف البريد المؤرشف
retention-file-archived-mail-caption = حسب السنة أو الشهر، في مجلدات داخل مجلد الأرشيف (Archive/2026/2026-11)، أو في «Archives» حيث لا يقبل مجلد الأرشيف مجلدات، مثل Gmail.
retention-on-closing = عند إغلاق Picacho
retention-on-closing-caption = يُفرَّغ عند إغلاق النافذة، وينتظر { $seconds } ثانية على الأكثر. وما لم يكتمل حينها ينتظر المرة التالية.
retention-empty-trash-of = إفراغ سلة مهملات { $account }
retention-empty-spam-of = إفراغ البريد العشوائي لـ { $account }
retention-cleanup = تنظيف المجلدات
retention-cleanup-caption = تزيل القواعد البريد القديم من مجلد كل بضع ساعات، بسؤال الخادم عنه كله، لا عن البريد الموجود هنا فقط. للمجلدات الأخرى، اختر «قاعدة التنظيف…» من قائمة المجلد في الشريط الجانبي.
retention-cleanup-rule = قاعدة التنظيف…
retention-rule-title = { $mailbox } · { $account }
retention-edit = تحرير
retention-remove = إزالة
retention-add-rule-for = إضافة قاعدة لـ { $account }
retention-clean-up-now = التنظيف الآن
retention-cleaning-up = جارٍ التنظيف…
retention-editing = قاعدة التنظيف لـ { $mailbox } · { $account }
retention-older-than = إزالة البريد الأقدم من
retention-keep-newest = الاحتفاظ بالأحدث فقط
retention-never = أبدًا
retention-keep-all = الكل
retention-days = { $count ->
    [one] يوم واحد
    [two] يومان
    [few] { $count } أيام
    [many] { $count } يومًا
   *[other] { $count } يوم
}
retention-years = { $count ->
    [one] سنة واحدة
    [two] سنتان
    [few] { $count } سنوات
    [many] { $count } سنة
   *[other] { $count } سنة
}
retention-removed-mail = البريد المُزال
retention-delete-caption = يُحذف نهائيًا على الخادم: ولا يمكن التراجع.
retention-deleted-for-good-here = البريد المُزال من هنا يُحذف نهائيًا.
retention-spare-starred = عدم إزالة البريد المميّز بنجمة أبدًا
retention-spare-unread = عدم إزالة البريد غير المقروء أبدًا
retention-removes-nothing = لا تزيل هذه القاعدة شيئًا: حفظها يزيل قاعدة المجلد.
retention-save = حفظ القاعدة
retention-cancel = إلغاء
retention-too-many-rules = يمكن أن يكون لديك حتى { $count } من قواعد التنظيف.
retention-summary-older = أقدم من { $days ->
    [one] يوم واحد
    [two] يومين
    [few] { $days } أيام
    [many] { $days } يومًا
   *[other] { $days } يوم
}
retention-summary-keep = تحتفظ بأحدث { $shown }
retention-summary-deleted = حذف نهائي
retention-summary-trashed = نقل إلى سلة المهملات
retention-summary-spares-starred = تستثني المميّز بنجمة
retention-summary-spares-unread = تستثني غير المقروء
retention-not-run-yet = لم تعمل بعد.
retention-last-run = آخر تشغيل { $when }: { $count ->
    [0] لا شيء للإزالة.
    [one] أُزيلت رسالة واحدة.
    [two] أُزيلت رسالتان.
    [few] أُزيلت { $shown } رسائل.
    [many] أُزيلت { $shown } رسالة.
   *[other] أُزيلت { $shown } رسالة.
}
retention-last-failed = آخر تشغيل { $when }: { $e }
retention-cleaned-up = { $count ->
    [0] لا شيء للتنظيف.
    [one] أُزيلت رسالة واحدة.
    [two] أُزيلت رسالتان.
    [few] أُزيلت { $shown } رسائل.
    [many] أُزيلت { $shown } رسالة.
   *[other] أُزيلت { $shown } رسالة.
}
retention-some-failed = { $count ->
    [one] تعذّر تشغيل قاعدة تنظيف. وتبيّن حالتها السبب.
    [two] تعذّر تشغيل قاعدتي تنظيف. وتبيّن حالتاهما السبب.
    [few] تعذّر تشغيل { $count } قواعد تنظيف. وتبيّن حالاتها السبب.
    [many] تعذّر تشغيل { $count } قاعدة تنظيف. وتبيّن حالاتها السبب.
   *[other] تعذّر تشغيل { $count } قاعدة تنظيف. وتبيّن حالاتها السبب.
}
