# Picacho in Arabic: a community translation of locales/en/redirect.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

redirect-title = إعادة توجيه الرسالة
redirect-menu = إعادة توجيه…
redirect-send = إعادة توجيه
redirect-to-placeholder = إلى: العناوين، مفصولة بفواصل
redirect-explained = تمضي الرسالة كما هي: من { $sender }، وتبقى مادتها ونصها ومرفقاتها دون تغيير. يمكن لمستلميها الجدد أن يروا أنك أعدت توجيهها، وتذهب الردود إلى { $sender }.
redirect-service-cant = لا تستطيع خدمة { $service } إعادة توجيه الرسائل كما هي، لذا تُرسل هذه الرسالة كمرفق في رسالة جديدة منك.
redirect-stays-encrypted = هذه الرسالة مشفّرة لك: إذا أُعيد توجيهها كما هي، فلن يتمكن مستلموها الجدد من قراءتها.
redirect-account-gone = حساب هذه الرسالة لم يعد موجودًا في Picacho.
redirect-redirecting = { $count ->
        [1] جارٍ إعادة التوجيه إلى { $to }
       *[other] جارٍ إعادة التوجيه إلى { $count } عناوين: { $to }
    }
redirect-sent = { $count ->
        [1] أُعيد توجيهها إلى { $to }
       *[other] أُعيد توجيهها إلى { $count } عناوين: { $to }
    }
redirect-sent-as-attachment = { $count ->
        [1] أُرسلت إلى { $to } كمرفق
       *[other] أُرسلت إلى { $count } عناوين كمرفق: { $to }
    }
redirect-canceled = أُلغيت إعادة التوجيه
redirect-failed = تعذّرت إعادة التوجيه: { $error }

redirect-sent-encrypted = { $count ->
        [1] أُرسلت إلى { $to } مرفقة برسالة مشفّرة، كما تشترط قاعدة مستلمين
       *[other] أُرسلت إلى { $count } عنوانًا مرفقة برسالة مشفّرة، كما تشترط قاعدة مستلمين: { $to }
    }
