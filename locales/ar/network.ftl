# Picacho in Arabic: a community translation of locales/en/network.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

sync-proxy-connection-failed = فشل الاتصال: { $error }
sync-proxy-auth-required = يطلب الوكيل اسم مستخدم وكلمة مرور
sync-proxy-auth-rejected = لم يقبل الوكيل اسم المستخدم وكلمة المرور
sync-proxy-refused = رفض الوكيل: { $reason }
sync-proxy-garbled = ردّ الوكيل ليس ردًا يفهمه Picacho
sync-proxy-unsendable = لا يمكن إرسال اسم الخادم أو بيانات الاعتماد إلى الوكيل
sync-proxy-closed-early = أغلق الوكيل الاتصال
sync-proxy-timed-out = انتهت المهلة
sync-proxy-proxy-unresolved = تعذّر حلّ اسم الوكيل
sync-proxy-unresolved = تعذّر حلّ { $host }
sync-proxy-inside = يؤدي { $host } إلى هذا الجهاز أو شبكته، وقد لا يصل إليهما هذا الاتصال
sync-proxy-could-not-connect = تعذّر الاتصال بـ { $host }:{ $port }: { $error }
sync-proxy-proxied-inside = لم يُطلب { $host } عبر الوكيل، وقد يصل إلى هذا الجهاز أو شبكته (راجع الإعدادات ← القراءة)
sync-proxy-through-failed = تعذّر الاتصال بـ { $host }:{ $port } عبر الوكيل { $proxy }: { $error }
sync-proxy-unsupported = يُتصل بالوكيل { $proxy } عبر TLS، ولا تستطيع اتصالات البريد استخدامه
sync-proxy-socks-general-failure = فشل عام
sync-proxy-socks-not-allowed = غير مسموح به بحسب قواعده
sync-proxy-socks-network-unreachable = الشبكة غير قابلة للوصول
sync-proxy-socks-host-unreachable = الخادم غير قابل للوصول
sync-proxy-socks-connection-refused = رفض الخادم الاتصال
sync-proxy-socks-ttl-expired = انتهت مهلة الاتصال في الطريق
sync-proxy-socks-command-not-supported = لا يدعم الاتصال
sync-proxy-socks-address-not-supported = لا يدعم هذا النوع من العناوين
sync-proxy-socks-code = الرد { $code }
sync-proxy-pac-bad-url = يجب أن يبدأ عنوان ملف PAC بـ http:// أو https:// أو file://.
sync-proxy-pac-too-large = ملف PAC أكبر من 1 ميغابايت.
sync-proxy-pac-unreadable = ملف PAC ليس JavaScript صالحًا: { $error }
sync-proxy-pac-no-function = ليس في ملف PAC الدالة FindProxyForURL.
sync-proxy-pac-too-slow = استغرق ملف PAC وقتًا طويلًا في الرد.
sync-proxy-pac-timed-out = لم يردّ ملف PAC في الوقت المناسب.
sync-proxy-pac-busy = ملف PAC مشغول بالرد على طلبات أخرى.
sync-proxy-pac-wedged = توقف ملف PAC عن الرد.
sync-proxy-pac-stopped = توقف عامل ملف PAC.
sync-proxy-pac-failed = تعذّر استخدام ملف PAC: { $error }
sync-proxy-problem-host = أدخل اسم خادم الوكيل أو عنوانه.
sync-proxy-problem-port = أدخل منفذ الوكيل (1–65535).
sync-proxy-problem-user = اسم المستخدم طويل جدًا، أو فيه أحرف لا يقبلها الوكيل (لا يقبل وكيل HTTP نقطتين رأسيتين).
sync-proxy-problem-password = كلمة المرور طويلة جدًا (255 بايتًا على الأكثر)، أو فيها فواصل أسطر.
sync-proxy-problem-tor-host = أدخل العنوان الذي يستمع إليه Tor، مثل 127.0.0.1.
sync-proxy-problem-tor-port = أدخل منفذ SOCKS الخاص بـ Tor: ‎9050، أو 9150 لمتصفح Tor.
sync-proxy-problem-pac-url = أدخل عنوان ملف PAC، بادئًا بـ http:// أو https:// أو file://.
sync-proxy-problem-bypass = قائمة الخوادم التي يُتصل بها مباشرة طويلة جدًا، أو فيها فواصل أسطر أو أحرف تحكم أخرى.
sync-proxy-test-through = تم الاتصال بـ { $server } عبر { $proxy }.
sync-proxy-test-direct = تم الاتصال بـ { $server } مباشرة (لا تستخدم هذه الإعدادات وكيلًا له).
sync-proxy-test-reached = تم الوصول إلى الوكيل في { $proxy }. أضف حسابًا لاختبار اتصال كامل عبره.
sync-proxy-test-unreachable = تعذّر الوصول إلى الوكيل في { $proxy }: { $error }
sync-proxy-test-pac-loaded = حُمّل ملف PAC. أضف حسابًا لاختبار اتصال كامل عبره.
sync-proxy-test-nothing = لا تستخدم هذه الإعدادات وكيلًا خاصًا بها.
network-proxy = الوكيل
network-explained = يمكن أن تمرّ اتصالات Picacho بخدمات الويب (وبخوادم البريد، ما لم توقف ذلك) عبر وكيل. أما الخوادم على هذا الجهاز، مثل Proton Mail Bridge، فيُتصل بها مباشرة دائمًا.
network-mode-system = النظام
network-mode-direct = بلا وكيل
network-mode-manual = يدوي
network-mode-tor = Tor
network-mode-pac = تلقائي (PAC)
network-system-web = تستخدم طلبات الويب وكيل النظام: { $proxy }.
network-system-web-none = لم يضبط النظام وكيلًا لطلبات الويب.
network-system-mail = تستخدم خوادم البريد الوكيل في ALL_PROXY: { $proxy }.
network-system-mail-none = يُتصل بخوادم البريد مباشرة: لم يُضبط ALL_PROXY، وهو الإعداد لكل البروتوكولات (أما HTTP_PROXY وHTTPS_PROXY فلطلبات الويب فقط).
network-direct-explained = يُتصل بكل خادم مباشرة، مهما قالت إعدادات وكيل النظام.
network-kind = النوع
network-host = الخادم
network-host-placeholder = proxy.example.com
network-port = المنفذ
network-user = اسم المستخدم
network-password = كلمة المرور
network-optional = اختياري
network-password-kept = كلمة المرور محفوظة؛ اترك هذا فارغًا للإبقاء عليها.
network-password-forgotten = ستُنسى كلمة المرور المحفوظة عند الحفظ.
network-forget-password = نسيان كلمة المرور
network-keep-password = الإبقاء على كلمة المرور
network-remote-dns = البحث عن الأسماء عبر الوكيل
network-remote-dns-caption = يجد الوكيل عنوان كل خادم، فلا يعرف DNS الخاص بهذا الجهاز الخوادم التي يتصل بها Picacho.
network-bypass = الاتصال مباشرة بـ
network-bypass-caption = الخوادم التي لا تمر عبر الوكيل، مفصولة بفواصل: أسماء (يشمل الاسم نطاقاته الفرعية)، أو عناوين أو نطاقات مثل 10.0.0.0/8، و<local> للأسماء التي لا نقطة فيها.
network-bypass-placeholder = intranet.example.com, 10.0.0.0/8, <local>
network-mail-too = الاستخدام لخوادم البريد
network-mail-too-caption = تتصل IMAP وPOP3 وSMTP وManageSieve عبر الوكيل أيضًا، وليس طلبات الويب فقط. يجب أن يسمح وكيل HTTP بـ CONNECT إلى منافذ البريد.
network-tor-explained = يجب أن يكون Tor قيد التشغيل على هذا الجهاز. يمر كل اتصال عبره، وكل خادم في دائرة خاصة به، ولا يمر شيء من حوله: إذا لم يكن Tor قيد التشغيل، فلن يتصل شيء.
network-tor-host = عنوان Tor
network-tor-port = منفذ SOCKS
network-tor-port-caption = 9050 لخدمة Tor، و9150 لمتصفح Tor.
network-tor-privacy = مع Tor، لا يبحث Picacho عن الأسماء بنفسه، لذا لا يتحقق من سجلات DKIM وSPF وDMARC للمرسلين ولا من سجلات DANE للخوادم.
network-pac-url = عنوان ملف PAC
network-pac-url-caption = ملف الضبط التلقائي للوكيل الذي تستخدمه شبكتك (غالبًا wpad.dat)، على عنوان http:// أو https:// أو file://. ويُجلب مباشرة دائمًا.
network-pac-credentials = للوكلاء التي يسمّيها ملف PAC والتي تسأل عمّن يتصل:
network-pac-last-error = فشل ملف PAC آخر مرة: { $error }. يتصل Picacho مباشرة حتى يعمل.
network-test = اختبار
network-testing = جارٍ الاختبار…
network-save = حفظ
network-saving = جارٍ الحفظ…
network-saved = حُفظت إعدادات الشبكة.
sync-proxy-kerberos-not-through-tor = لا يمكن لتسجيل الدخول عبر Kerberos أن يمر عبر Tor: فكيربيروس النظام يتصل بخوادم نطاقك بنفسه، مما سيتجاوز Tor. اختر إعدادًا آخر في الإعدادات ← الشبكة، أو سجّل الدخول بطريقة أخرى.
network-kerberos-tor = لا تتصل الحسابات التي تسجّل الدخول عبر Kerberos عبر Tor: فكيربيروس النظام سيتصل بخوادم نطاقك متجاوزًا إياه.
network-kerberos-direct = يسأل تسجيل الدخول عبر Kerberos خوادم نطاقك وفق إعداد كيربيروس النظام (krb5.conf، أو نطاق Windows)، وليس عبر هذا الوكيل؛ أما خوادم البريد نفسها فتمر عبره.
sync-proxy-pac-stopped-running = أُوقف ملف PAC: فقد عمل مدة طويلة جدًا أو استهلك ذاكرة كبيرة جدًا.
sync-proxy-pac-no-process = تعذّر بدء عملية لتشغيل ملف PAC: { $error }

## إعدادات الشبكة الخاصة بحساب

network-applies-to = الإعدادات لـ
network-applies-to-profile = كل الحسابات (الملف الشخصي)
network-account-own = { $account } (إعداداته الخاصة)
network-account-explained = يمكن لـ { $account } أن يتصل بطريقته الخاصة بدلًا من طريقة الملف الشخصي: عبر Tor أو وكيل خاص به، أو مباشرة إلى خوادمه، بينما تحتفظ الحسابات الأخرى بإعدادات الملف الشخصي.
network-accounts-own = حسابات لها إعداداتها الخاصة: { $accounts }.
network-mode-profile = كالملف الشخصي
network-account-follows = يتبع { $account } إعدادات الملف الشخصي ({ $mode }).
network-account-everything = كل اتصالات هذا الحساب تسلك هذا الطريق: إلى خوادم بريده وطلبات الويب الخاصة به.
network-proton-push-tor = لا تصل إشعارات Proton Mail الفورية عبر Tor: فهي تصل عبر اتصال Firebase الخاص، الذي سيتجاوزه. يتحقق Picacho من البريد الجديد بدلًا من ذلك.
sync-proxy-proton-push-not-through-tor = لا يمكن أن تمر إشعارات Proton Mail الفورية عبر Tor: فهي تصل عبر اتصال Firebase الخاص، الذي سيتجاوز Tor. يتحقق Picacho من البريد الجديد بدلًا من ذلك.
sync-proxy-webview-cannot-follow = تريد Proton التحقق من أنك أنت، لكن لا يمكن عرض التحقق بإعدادات الشبكة هذه هنا: لا تستطيع نافذته استخدام وكيل يطلب كلمة مرور، ولا أي وكيل على هذا النظام. اختر إعدادًا آخر في الإعدادات ← الشبكة لتسجيل الدخول، ثم اختر هذا الإعداد مجددًا.
network-set-by-organization = تحدد مؤسستك كيفية اتصال Picacho، لذا لا يمكن تغيير هذه الإعدادات هنا.
network-organization-default = تقترح مؤسستك هذه الإعدادات؛ وحفظ إعداداتك يستبدلها.

network-doh-explained = ابحث عن أسماء الخوادم عبر خدمة مشفّرة، فلا ترى شبكتك الخوادم التي يتصل بها Picacho.

network-doh-service = الخدمة

network-doh-off = إيقاف (DNS النظام)

network-doh-custom = مخصص

network-doh-address = العنوان

network-doh-address-caption = عنوان https للخدمة، مثل https://dns.example/dns-query.

network-doh-tor = عند تشغيل Tor، يبحث Tor عن الأسماء بدلًا من ذلك.

network-encrypted-dns = DNS مشفّر

network-dns-protocol = البروتوكول

network-dns-over-https = DNS عبر HTTPS

network-dns-over-tls = DNS عبر TLS

network-dot-address-caption = اسم الخدمة، مع المنفذ إن لم يكن 853، مثل dns.example أو dns.example:853.

network-dns-over-quic = DNS عبر QUIC

network-doh-network = خادم DNS لشبكتي

network-doh-network-caption = مشفّر إن كان خادم DNS لشبكتك يتيح ذلك، وإلا فالبحث كما في وضع الإيقاف.

network-dns-now-checking = جارٍ التحقق مما تتيحه شبكتك…

network-dns-now-encrypted = مشفّر الآن، باستخدام { $protocol }، عبر خادم DNS لشبكتك ({ $resolver }).

network-dns-now-not-offered = غير مشفّر الآن: لا يتيح خادم DNS لشبكتك اتصالًا مشفّرًا يستطيع Picacho استخدامه.

network-dns-now-unverified = غير مشفّر الآن: يتيح خادم DNS لشبكتك التشفير، لكن تعذّر على Picacho التأكد من أن الخادم تابع له.

network-dns-now-local = لا يشفّره Picacho الآن: يجيب خادم DNS على هذا الكمبيوتر، ولا يستطيع Picacho معرفة ما إذا كان يشفّر.
