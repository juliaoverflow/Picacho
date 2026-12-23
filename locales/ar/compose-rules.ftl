# Picacho in Arabic: a community translation of locales/en/compose-rules.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

compose-rules-method-any = OpenPGP أو S/MIME

compose-rules-applies-internal = داخل المؤسسة

compose-rules-applies-external = خارج المؤسسة

compose-rules-applies-everyone = الجميع

compose-rules-and-more = { $names } و{ $more } غيرهم

compose-rules-no-own-openpgp-key = ليس لديك مفتاح OpenPGP خاص بك (الإعدادات ← التشفير)

compose-rules-key-missing = لا يوجد هنا مفتاح OpenPGP لـ { $address }

compose-rules-key-expired-on = انتهت صلاحية مفتاح OpenPGP الخاص بـ { $address } في { $date }

compose-rules-key-expired = انتهت صلاحية مفتاح OpenPGP الخاص بـ { $address }

compose-rules-key-revoked = أُبطل مفتاح OpenPGP الخاص بـ { $address }

compose-rules-key-unsupported = يستخدم مفتاح OpenPGP الخاص بـ { $address } تشفيرًا لا يدعمه Picacho

compose-rules-key-not-for-encryption = لا يمكن التشفير إلى مفتاح OpenPGP الخاص بـ { $address }

compose-rules-certificate-missing = لا توجد هنا شهادة S/MIME لـ { $address }

compose-rules-certificate-expired-on = انتهت صلاحية شهادة S/MIME الخاصة بـ { $address } في { $date }

compose-rules-certificate-expired = انتهت صلاحية شهادة S/MIME الخاصة بـ { $address }

compose-rules-certificate-revoked = أُبطلت شهادة S/MIME الخاصة بـ { $address }

compose-rules-key-expires-before-sending = تنتهي صلاحية مفتاح OpenPGP الخاص بـ { $address } في { $date }، قبل إرسال هذه الرسالة: لن تُرسل ما لم يُجدَّد المفتاح قبل ذلك.

compose-rules-certificate-expires-before-sending = تنتهي صلاحية شهادة S/MIME الخاصة بـ { $address } في { $date }، قبل إرسال هذه الرسالة: لن تُرسل ما لم تُجدَّد الشهادة قبل ذلك.

compose-rules-blocked = لم تُرسل: القاعدة «{ $rule }» تشترط التشفير لـ { $who }، لكن { $reasons }. لم يُرسل أي شيء دون تشفير.

compose-rules-blocked-conflict = القاعدة «{ $openpgp_rule }» تشترط OpenPGP لـ { $openpgp_address } والقاعدة «{ $smime_rule }» تشترط S/MIME لـ { $smime_address }: لا يمكن أن تكون رسالة واحدة الاثنين معًا. أرسل إليهم رسائل منفصلة.

composer-rules-encryption-required = يبقى التشفير مفعّلًا: القاعدة «{ $rule }» تشترطه لـ { $who }.

composer-rules-kind-required = القاعدة «{ $rule }» تشترط التشفير بـ { $kind }.

composer-rules-plain-doubt = القاعدة «{ $rule }» تطلب نصًا عاديًا لهؤلاء المستلمين، لكن الرسالة منسّقة.

composer-rules-looking-up-keys = جارٍ البحث عن مفاتيح OpenPGP للمستلمين…

composer-rules-cant-encrypt = القاعدة «{ $rule }» تشترط التشفير لـ { $who }، لكن { $reasons }. لا يمكن إرسالها حتى ذلك الحين.

composer-rules-encrypted = مشفّرة بـ { $kind }، كما تشترط القاعدة «{ $rule }» لـ { $who }.

composer-rules-encrypted-preferred = مشفّرة، كما تفضّل القاعدة «{ $rule }».

composer-rules-prefers-encryption = القاعدة «{ $rule }» تفضّل التشفير، لكن ليس لكل مستلم مفتاح أو شهادة هنا.

composer-rules-formatted = منسّق (القاعدة «{ $rule }»)

composer-rules-plain = نص عادي (القاعدة «{ $rule }»)

composer-rules-signature = توقيع من القاعدة «{ $rule }»

composer-rules-no-signature = بلا توقيع (القاعدة «{ $rule }»)

recipient-rules-title = قواعد المستلمين

recipient-rules-explained = اختر التنسيق أو التوقيع أو التشفير لأشخاص أو نطاقات أو مرسلين بعينهم. لكل مستلم تحسم أول قاعدة تحدد شيئًا؛ والرسالة إلى عدة أشخاص تتبعها كلها: نص عادي إن طلبته أي قاعدة، ومشفّرة إن اشترطته أي قاعدة.

recipient-rules-add = إضافة قاعدة

recipient-rules-new-rule = قاعدة جديدة

recipient-rules-edit-rule = تعديل القاعدة

recipient-rules-name-placeholder = الاسم (اختياري)، مثل قوائم النواة

recipient-rules-patterns-placeholder = العناوين والنطاقات، مثل lists.kernel.org, legal@example.com

recipient-rules-patterns-caption = يشمل النطاق نطاقاته الفرعية أيضًا. افصل بينها بفواصل أو مسافات.

recipient-rules-organization-caption = الداخل يعني نطاقات المؤسسة (الإرسال، أعلاه)، أو نطاق عنوانك إن لم يُحدَّد أي منها.

recipient-rules-everyone-caption = مع اختيار مرسل واحد أدناه، يمنح هذا صندوق البريد ذاك إعداداته الافتراضية الخاصة.

recipient-rules-applies-to = تنطبق على

recipient-rules-applies-listed = هذه العناوين والنطاقات

recipient-rules-from = من

recipient-rules-every-sender = كل صندوق بريد

recipient-rules-removed-account = حساب مُزال

recipient-rules-as-usual = كالمعتاد

recipient-rules-format-plain = نص عادي

recipient-rules-format-formatted = منسّق

recipient-rules-signature-none = بلا توقيع

recipient-rules-signature-own = هذا التوقيع

recipient-rules-signature-placeholder = التوقيع، بـ Markdown أو HTML

recipient-rules-encryption = التشفير

recipient-rules-encryption-prefer = عند الإمكان

recipient-rules-encryption-require = دائمًا

recipient-rules-encryption-prefer-caption = تُشفَّر متى وُجد هنا مفتاح أو شهادة لكل مستلم؛ وإلا تُرسل كالمعتاد.

recipient-rules-encryption-require-caption = لا تُرسل دون تشفير أبدًا: ما دام مفتاح أحد المستلمين مفقودًا أو منتهي الصلاحية أو مُبطلًا، لا يمكن إرسال الرسالة.

recipient-rules-method = النوع

recipient-rules-cancel = إلغاء

recipient-rules-save = حفظ القاعدة

recipient-rules-saved = حُفظت القاعدة «{ $name }»

recipient-rules-edit = @تعديل القاعدة

recipient-rules-remove = @إزالة القاعدة

recipient-rules-move-up = @نقل لأعلى

recipient-rules-move-down = @نقل لأسفل

recipient-rules-turned-on = القاعدة مفعّلة

recipient-rules-too-many = يمكن أن يكون هناك { $most } قاعدة على الأكثر

recipient-rules-not-addresses = هذه ليست عناوين ولا نطاقات: { $words }

recipient-rules-needs-recipients = أضف عنوانًا أو نطاقًا واحدًا على الأقل

recipient-rules-needs-signature = اكتب التوقيع الذي تمنحه هذه القاعدة

recipient-rules-does-nothing = اختر تنسيقًا أو توقيعًا أو تشفيرًا لهذه القاعدة

recipient-rules-effect-prefers = مشفّرة بـ { $kind } عند الإمكان

recipient-rules-effect-requires = مشفّرة دائمًا بـ { $kind }

recipient-rules-effect-from = من { $sender }

compose-rules-revocation-unchecked = تعذّر التحقق من شهادة S/MIME الخاصة بـ { $address } في قائمة إبطال جهة إصدارها ({ $why })

composer-rules-revocation-checked-when-sent = يُتحقق من شهادة S/MIME الخاصة بـ { $address } في قائمة إبطال جهة إصدارها عند الإرسال: لن تُرسل الرسالة إن تعذّر ذلك.

composer-rules-revocation-unknown = لا توجد هنا بعد قائمة إبطال تشمل شهادة S/MIME الخاصة بـ { $address } ({ $why }): تُجلب قائمة جهة إصدارها عند الإرسال.

recipient-rules-check-revocation = فقط عند إمكان التحقق من الإبطال

recipient-rules-check-revocation-caption = مع S/MIME: لا تُرسل إلا بعد أن تؤكد قائمة الإبطال الحالية لجهة الإصدار أن شهادة كل مستلم غير مُبطلة.

recipient-rules-effect-revocation = مع التحقق من الإبطال
