# Picacho in Arabic: a community translation of locales/en/junk.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

junk-section = البريد غير الهام
junk-filter-on-this-computer = تصفية البريد غير الهام على هذا الجهاز
junk-filter-on-this-computer-caption = يتعلم من البريد الذي تنقله إلى البريد العشوائي ومنه، وينقل إليه البريد الجديد الذي يتأكد أنه غير هام. ويتعلم حتى وهو متوقف.
junk-sensitivity = الحساسية
junk-sensitivity-caption = مدى تأكده قبل أن يعدّ بريدًا ما غير هام.
junk-sensitivity-cautious = حذر
junk-sensitivity-balanced = متوازن
junk-sensitivity-aggressive = صارم
junk-spare-known = عدم عدّ بريد من تعرفهم غير هام أبدًا
junk-spare-known-caption = الأشخاص في دفتر عناوينك والأشخاص الذين راسلتهم.
junk-mark-read = تعليم البريد غير الهام كمقروء
junk-reading-what-it-learned = جارٍ قراءة ما تعلمه…
junk-taught = تعلّم حتى الآن من { $spam } غير هامة و{ $ham } جيدة.
junk-needs-more = يبدأ الحكم بعد أن يتعلم من { $spam } أخرى غير هامة و{ $ham } أخرى جيدة.
junk-learning = جارٍ التعلم من البريد هنا…
junk-checking = جارٍ البحث عن البريد غير الهام في صناديق الوارد…
junk-forgetting = جارٍ نسيان ما تعلمه…
junk-learn-from-mail-here = التعلم من البريد هنا
junk-check-inboxes-now = فحص صناديق الوارد الآن
junk-forget-what-it-learned = نسيان ما تعلمه…
junk-forget-for-good = النسيان نهائيًا
junk-keep-it = الاحتفاظ به
junk-learn-caption = يعدّ «التعلم من البريد هنا» البريد العشوائي لكل حساب غير هام، والبريد المقروء في واردها جيدًا. وما يتعلمه يبقى على هذا الجهاز، محفوظًا كبصمات مشوّشة وليس ككلمات.
junk-trained = { $total ->
    [0] لا جديد للتعلم منه: تُعلّم من البريد هنا بالفعل.
   *[other] تُعلّم من { $spam } رسائل غير هامة و{ $ham } رسائل جيدة.
}
junk-couldnt-learn = تعذّر على مرشّح البريد غير الهام التعلم: { $e }
junk-swept = { $count ->
    [0] لم يُعثر على بريد غير هام في صناديق الوارد.
    [one] نُقلت رسالة واحدة إلى البريد العشوائي.
   *[other] نُقلت { $shown } رسائل إلى البريد العشوائي.
}
junk-couldnt-check = تعذّر نقل البريد غير الهام في كل مكان: { $e }
junk-forgotten = نسي مرشّح البريد غير الهام كل ما تعلمه.
junk-couldnt-forget = تعذّر على مرشّح البريد غير الهام النسيان: { $e }
junk-accounts = الحسابات التي يحكم عليها مرشّح البريد غير الهام
junk-server-headers = ترويسات البريد العشوائي من الخوادم
junk-server-headers-caption = تكتب خوادم البريد التي تشغّل مرشّح بريد عشوائي (SpamAssassin وRspamd وMicrosoft 365) حكمها في كل رسالة. صدّقها فقط من الخوادم التي تعرف أنها تشغّل مرشّحًا: فيمكن لأي شخص كتابة هذه الترويسات. والخادم الذي يقول إن بريدًا ليس عشوائيًا لا يُبقيه خارج البريد العشوائي أبدًا.
junk-trust-server = نقل البريد الذي يعدّه مرشّحه عشوائيًا إلى البريد العشوائي
junk-score = غير هام ابتداءً من درجة
junk-score-caption = عتبتك الخاصة لدرجات SpamAssassin وRspamd وغيرها. أما مستوى ثقة Microsoft في البريد العشوائي فيتبع عتبته الخاصة.
junk-score-servers-own = حكم الخادم
junk-score-at-least = { $score } فأكثر
junk-engine-spamassassin = SpamAssassin
junk-engine-rspamd = Rspamd
junk-engine-microsoft = Microsoft 365 وExchange
junk-engine-other = علامات بريد عشوائي أخرى
junk-server-says-spam = وسم { $engine } على الخادم هذه الرسالة بأنها بريد عشوائي.
junk-server-says-spam-score = وسم { $engine } على الخادم هذه الرسالة بأنها بريد عشوائي (الدرجة { $score }).
