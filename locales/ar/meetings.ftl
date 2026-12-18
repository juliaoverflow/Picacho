meetings-answer-yes = نعم
meetings-answer-maybe = ربما
meetings-answer-no = لا
meetings-poll-subject = اختر وقتًا: { $title }
meetings-poll-intro = يبحث { $name } عن وقت لـ { $title }.
meetings-poll-where = المكان: { $place }
meetings-poll-times = أي هذه الأوقات يناسبك؟ ({ $zone })
meetings-poll-how = ردّ بـ نعم أو ربما أو لا بعد كل رقم، أو استخدم الروابط.
meetings-poll-only-this = هذا الوقت فقط يناسبني
meetings-poll-answer = أجب عن كل وقت
meetings-poll-form-intro = غيّر كل إجابة إلى نعم أو ربما أو لا، ثم أرسل.
meetings-polls = استطلاعات الاجتماعات
meetings-polls-about = اعثر على وقت مع أشخاص خارج تقويمك
meetings-polls-about-caption = اقترح بعض الأوقات بالبريد. يجيب الناس بالرد، وتُرسل الدعوة عند اكتمال الإجابات.
meetings-poll-new = استطلاع جديد
meetings-poll-check = تحقق من الإجابات
meetings-poll-checking = جارٍ التحقق…
meetings-poll-title = العنوان
meetings-poll-title-hint = اجتماع تخطيط
meetings-poll-people = اسأل
meetings-poll-people-hint = ana@example.com, bo@example.com
meetings-poll-place = المكان
meetings-poll-place-hint = غرفة أو رابط مكالمة فيديو
meetings-poll-from = أرسل من
meetings-poll-length = المدة
meetings-minutes = { $minutes } دقيقة
meetings-days =
    { $days ->
        [zero] { $days } يوم
        [one] يوم واحد
        [two] يومان
        [few] { $days } أيام
        [many] { $days } يومًا
       *[other] { $days } يوم
    }
meetings-poll-times-label = الأوقات المقترحة
meetings-poll-times-caption = أوقات فراغ ضمن ساعات عملك. اختر من 2 إلى { $most }.
meetings-poll-looking = جارٍ البحث عن أوقات فراغ…
meetings-poll-no-free-times = لا توجد أوقات فراغ في الأسبوعين القادمين.
meetings-poll-look-again = ابحث مجددًا
meetings-poll-open-for = مفتوح لمدة
meetings-poll-auto = أرسل الدعوة تلقائيًا
meetings-poll-auto-caption = عندما يجيب الجميع أو يُغلق الاستطلاع، يُرسل أفضل وقت كدعوة.
meetings-poll-send = أرسل الاستطلاع
meetings-poll-sent =
    { $count ->
        [zero] أُرسل الاستطلاع إلى { $count } شخص.
        [one] أُرسل الاستطلاع إلى شخص واحد.
        [two] أُرسل الاستطلاع إلى شخصين.
        [few] أُرسل الاستطلاع إلى { $count } أشخاص.
        [many] أُرسل الاستطلاع إلى { $count } شخصًا.
       *[other] أُرسل الاستطلاع إلى { $count } شخص.
    }
meetings-poll-state-open = أجاب { $answered } من { $asked } · يُغلق { $closes }
meetings-poll-state-ready = اكتملت الإجابات. اختر وقتًا.
meetings-poll-state-sending = جارٍ إرسال الدعوة…
meetings-poll-state-scheduled = أُرسلت الدعوة لـ { $time }
meetings-poll-state-no-time = لا يوجد وقت يناسب الجميع. اختر وقتًا على أي حال، أو أوقف الاستطلاع.
meetings-poll-state-cancelled = متوقف
meetings-poll-tally = نعم { $yes }، ربما { $maybe }، لا { $no }
meetings-poll-pick-hint = اختر وقتًا لإرسال دعوته الآن.
meetings-poll-pick = أرسل الدعوة
meetings-poll-pick-title = إرسال الدعوة؟
meetings-poll-pick-body =
    { $count ->
        [zero] تُرسل { $title } في { $time } إلى { $count } شخص سُئلوا.
        [one] تُرسل { $title } في { $time } إلى الشخص الذي سُئل.
        [two] تُرسل { $title } في { $time } إلى الشخصين اللذين سُئلا.
        [few] تُرسل { $title } في { $time } إلى { $count } أشخاص سُئلوا.
        [many] تُرسل { $title } في { $time } إلى { $count } شخصًا سُئلوا.
       *[other] تُرسل { $title } في { $time } إلى { $count } شخص سُئلوا.
    }
meetings-poll-stop = أوقف
meetings-poll-stop-title = إيقاف هذا الاستطلاع؟
meetings-poll-stop-body = لن تُقرأ الإجابات على { $title } بعد الآن. لن يُبلَّغ أحد.
meetings-poll-forget = أزل
meetings-poll-sent-invitation = أُرسلت الدعوة.
meetings-poll-scheduled = أُرسلت دعوة { $title }.
meetings-poll-ready = اكتملت إجابات { $title }. اختر وقتًا.
meetings-poll-no-time = لا يوجد وقت يناسب الجميع في { $title }.
meetings-poll-not-sent = تعذّر إرسال دعوة { $title }: { $why }
meetings-poll-gone = لم يعد هذا الاستطلاع موجودًا.
meetings-poll-no-account = الحساب الذي يُرسل منه هذا الاستطلاع لم يعد موجودًا.
meetings-poll-needs-title = أعطِ الاستطلاع عنوانًا.
meetings-poll-bad-address = { $address } ليس عنوان بريد إلكتروني.
meetings-poll-needs-people = أضف شخصًا لتسأله.
meetings-poll-too-many-people = يمكن للاستطلاع أن يسأل { $most } شخصًا على الأكثر.
meetings-poll-needs-times = اختر وقتين على الأقل.
meetings-poll-too-many-times = يمكن للاستطلاع أن يقترح { $most } أوقات على الأكثر.
meetings-poll-already-sent = أُرسلت دعوة هذا الاستطلاع من قبل.
meetings-poll-being-sent = دعوة هذا الاستطلاع قيد الإرسال.
meetings-booking-links = روابط الحجز
meetings-booking-add = أضف صفحات حجز من
meetings-booking-add-caption = صفحات يحجز فيها الناس وقتًا معك بأنفسهم. شاركها من «إدراج الأوقات المتاحة» في المحرر.
meetings-booking-kept = رابطك الخاص
meetings-booking-calcom-about = أنشئ مفتاح API في Cal.com من Settings → Developer → API keys.
meetings-booking-nextcloud-about = مواعيد من تطبيق التقويم في Nextcloud. أنشئ كلمة مرور تطبيق من الإعدادات ← الأمان.
meetings-booking-proton-about = صفحات الحجز من Proton Calendar، عبر حسابك في Proton.
meetings-booking-kept-about = لا تملك تقويمات CalDAV وPinal صفحات حجز. احتفظ هنا بصفحة أنشأتها في مكان آخر لمشاركتها.
meetings-booking-api-key = مفتاح API
meetings-booking-calcom-server = خادم API (للاستضافة الذاتية فقط)
meetings-booking-app-password = كلمة مرور التطبيق
meetings-booking-proton-account = حساب Proton
meetings-booking-connect = أضف
meetings-booking-count =
    { $count ->
        [zero] { $count } صفحة
        [one] صفحة واحدة
        [two] صفحتان
        [few] { $count } صفحات
        [many] { $count } صفحة
       *[other] { $count } صفحة
    }
meetings-booking-new = صفحة جديدة
meetings-booking-remove = أزل
meetings-booking-remove-title = إزالة هذه الخدمة؟
meetings-booking-remove-body = تبقى { $service } وصفحاتها كما هي. ينسى Picacho بيانات الدخول.
meetings-booking-title = العنوان
meetings-booking-title-hint = مكالمة تعارف
meetings-booking-address = العنوان الإلكتروني
meetings-booking-make = أضف صفحة
meetings-booking-hidden = مخفية
meetings-booking-no-link = لا رابط هنا
meetings-booking-copy = انسخ الرابط
meetings-booking-open = افتح
meetings-booking-hide = أخفِ
meetings-booking-show = أظهر
meetings-booking-delete-title = حذف هذه الصفحة؟
meetings-booking-delete-body = تُحذف { $title } من خدمتها. تبقى الأوقات المحجوزة.
meetings-booking-insert = أدرج { $title }
meetings-booking-untitled = صفحة حجز
meetings-booking-bad-link = أدخل عنوان الصفحة بدءًا بـ https://.
meetings-booking-service-gone = لم تعد هذه الخدمة مُعدّة.
meetings-booking-sign-in-again = مفتاحها أو كلمة مرورها غير موجود في سلسلة المفاتيح. أزلها وأضفها مجددًا.
meetings-booking-too-many-services = يمكنك إضافة { $most } خدمة على الأكثر.
meetings-booking-too-many-links = يمكنك الاحتفاظ بـ { $most } رابطًا على الأكثر.
meetings-booking-needs-proton = اختر حساب Proton مسجّلًا الدخول هنا.
meetings-booking-needs-title = أعطِ الصفحة عنوانًا.
meetings-booking-cant-hide = لا تستطيع هذه الخدمة إخفاء صفحة.
sync-booking-bad-server = أدخل عنوان الخادم، مثل https://cloud.example.com.
sync-booking-https-only = يجب أن يستخدم الخادم HTTPS.
sync-booking-unreachable = تعذّر الوصول إلى { $service }.
sync-booking-refused-sign-in = لم تقبل { $service } المفتاح أو كلمة المرور.
sync-booking-answered = ردّت { $service } بـ { $status }{ $detail }.
sync-booking-unreadable = أرسلت { $service } ردًا لا يستطيع Picacho قراءته.
sync-booking-needs-key = أدخل مفتاح API.
sync-booking-needs-password = أدخل اسم المستخدم وكلمة مرور التطبيق.
sync-booking-bad-page = هذه ليست صفحة من هذه الخدمة.
sync-proton-booking-no-calendar = أنشئ أولًا تقويمًا خاصًا بك في Proton Calendar.
meetings-booking-no-hours = لا تترك ساعات عملك وقتًا لهذه الصفحة.

meetings-booking-edit = تحرير

meetings-booking-notes = ملاحظات

meetings-booking-notes-hint = موضوع الاجتماع

meetings-booking-place = المكان

meetings-booking-place-hint = أين تلتقيان

meetings-booking-calendar = تُضاف الحجوزات إلى

meetings-booking-calendar-caption = التقويم الذي تُضاف إليه الحجوزات الجديدة.

meetings-booking-save = حفظ الصفحة

meetings-booking-changed = تم تغيير الصفحة.

meetings-booking-with-meet = Proton Meet

meetings-booking-notice = الحجز قبل

meetings-booking-notice-caption = أقرب موعد قبل الوقت يمكن فيه الحجز.

meetings-booking-notice-none = في أي وقت

meetings-booking-notice-two-hours = قبل ساعتين

meetings-booking-notice-next-day = من اليوم التالي

meetings-booking-notice-two-days = قبل يومين

meetings-booking-busy-from = وقت الانشغال من

meetings-booking-busy-from-caption = تمنع الأحداث في هذه التقاويم الحجز. يُحتسب تقويم الصفحة نفسها دائمًا.

meetings-booking-reading-calendars = جارٍ قراءة تقاويمك…

meetings-booking-meet = إضافة رابط Proton Meet

meetings-booking-meet-caption = ينشئ Proton اجتماع فيديو لكل حجز.

meetings-booking-cant-change = لا يمكن تغيير صفحات هذه الخدمة من هنا.

meetings-booking-page-gone = لم تعد هذه الصفحة موجودة. أعد قراءة الصفحات.

sync-proton-booking-bad-notice = اختر أقرب موعد يمكن فيه الحجز.

sync-proton-booking-not-your-calendar = اختر تقاويم من حساب Proton هذا.

sync-proton-booking-too-many-calendars = اختر { $most } تقاويم كحد أقصى.

sync-proton-booking-page-gone = لم تعد هذه الصفحة موجودة لدى Proton. أعد قراءة الصفحات.

sync-proton-booking-cant-open = لا يمكن فتح رابط هذه الصفحة هنا، لذا لا يمكن تغييرها هنا.

meetings-no-poll-in-message = لا يحتوي هذا البريد على استطلاع.

meetings-poll-was-cancelled = أُلغي هذا الاستطلاع.

meetings-poll-is-closed = انتهى التصويت في هذا الاستطلاع.

meetings-vote-first = اختر أولًا نعم أو ربما أو لا لوقت ما.

meetings-poll-other-mode = يطلب هذا الاستطلاع نوع تصويت لا يستطيع Picacho إرساله.
