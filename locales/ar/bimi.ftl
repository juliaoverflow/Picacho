# Picacho in Arabic: a community translation of locales/en/bimi.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

bimi-couldnt-fetch-the-certificate = تعذّر جلب شهادة العلامة
bimi-the-certificate-address-isnt-valid = عنوان شهادة العلامة غير صالح
bimi-the-certificate-isnt-served-over-https = شهادة العلامة لا تُقدَّم عبر HTTPS
bimi-the-certificate-is-too-large = شهادة العلامة كبيرة جدًا
bimi-the-certificate-cant-be-read = تتعذّر قراءة شهادة العلامة
bimi-the-certificate-isnt-vouched-for = لا توجد جهة توثيق علامات تضمن الشهادة ({ $error })
bimi-the-certificate-isnt-for-bimi = الشهادة ليست شهادة علامة
bimi-the-certificate-is-for-another-domain = شهادة العلامة لنطاق آخر
bimi-the-certificate-carries-no-logo = لا تحمل شهادة العلامة شعارًا
bimi-the-certificate-was-revoked = أُبطلت شهادة العلامة

bimi-the-certificate-isnt-valid = شهادة العلامة غير صالحة
bimi-the-logo-is-too-large = الشعار كبير جدًا
bimi-the-logo-cant-be-drawn = يتعذّر رسم الشعار
bimi-the-logo-isnt-svg-tiny-ps = يمتد الشعار إلى خارج نفسه، وهو ما لا يجوز في شعارات العلامات التجارية
bimi-verified-mark = الشعار الموثّق لـ { $holder } ({ $domain })، علامة تجارية مسجّلة
bimi-common-mark = الشعار الموثّق لـ { $holder } ({ $domain })، علامة قيد الاستخدام
bimi-no-logo-dmarc = لا شعار: النطاق لا يفرض DMARC، أو لم تجتزه هذه الرسالة
bimi-no-logo-published = لا شعار منشور
bimi-no-logo-self-asserted = لا يُعرض شعار: ليس لشعار النطاق شهادة علامة
bimi-no-logo-invalid = لا يُعرض شعار: { $why }
bimi-senders = المرسلون
bimi-check-senders-when-messages-open = التحقق من المرسلين عند فتح الرسائل
bimi-check-senders-caption = يتحقق من DKIM وSPF وDMARC ويعرض شعارات العلامات التجارية الموثّقة (BIMI) دون سؤال مسبق. تصل عمليات البحث إلى DNS الخاص بكل مرسل، وقد يعرف منها وقت فتحك لبريده.

sender-pictures-contacts = عرض صور جهات الاتصال

sender-pictures-contacts-caption = من دفاتر عناوينك، لمن لديه صورة.

sender-pictures-directory = عرض الصور من مؤسستك

sender-pictures-directory-caption = لزملائك، من Microsoft 365 أو Exchange أو Google Workspace أو دليل LDAP، وللأشخاص الذين راسلهم حسابك في Google.

sender-pictures-needs-permission = يحتاج { $account } إلى إذنك أولًا.

sender-pictures-allow = السماح

sender-pictures-not-this-account = لا تطلب هذا إلا حسابات Microsoft 365 وGoogle.

sender-pictures-gravatar = البحث عن الصور في Gravatar

sender-pictures-gravatar-caption = يرسل إلى Gravatar تجزئة لعنوان كل مُرسِل، فيمكنه معرفة من يراسلك.

sender-pictures-icons = عرض أيقونات المواقع

sender-pictures-icons-caption = تُعرض في مربع لأنها غير موثّقة.

sender-pictures-icons-through = جلب الأيقونات عبر

sender-pictures-through-duckduckgo = DuckDuckGo

sender-pictures-through-service = خدمتك الخاصة

sender-pictures-through-website = كل موقع

sender-pictures-through-duckduckgo-caption = لا ترى المواقع عنوانك. يرى DuckDuckGo النطاقات التي تراسلك.

sender-pictures-through-service-caption = عنوانها بصيغة https، مع {"{domain}"} مكان النطاق.

sender-pictures-through-website-caption = يمكن لكل موقع معرفة وقت وصول رسالته إليك.

sender-pictures-service-save = استخدام

sender-pictures-service-in-use = يُستخدم { $service }

sender-pictures-service-invalid = أدخل عنوان https يحتوي على {"{domain}"}.

sender-pictures-libravatar = البحث عن الصور في Libravatar

sender-pictures-libravatar-caption = يرسل إلى Libravatar، أو إلى نطاق المُرسِل إن كان يشغّل خدمته الخاصة، تجزئة لعنوان كل مُرسِل.

sender-pictures-refresh = تحديث صورة المُرسِل

sender-pictures-hide = إخفاء صورة المُرسِل

sender-pictures-show = إظهار صورة المُرسِل

sender-pictures-kept = صور المُرسِلين

sender-pictures-kept-caption = محفوظة على هذا الجهاز. المسح يعيد البحث عن كل مُرسِل.

sender-pictures-clear = مسح

sender-pictures-cleared = تم مسح صور المُرسِلين.

sender-pictures-verified-logo = شعار موثّق

sender-pictures-website-icon = أيقونة الموقع
