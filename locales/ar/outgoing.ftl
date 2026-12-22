# Picacho in Arabic: a community translation of locales/en/outgoing.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

outgoing-wrote = في { $date }، كتب { $name }:

outgoing-forwarded-message = ---------- رسالة مُعاد توجيهها ----------

outgoing-forward-header =
    من: { $name } <{ $address }>
    التاريخ: { $date }
    الموضوع: { $subject }
    إلى: { $to }

outgoing-forward-cc = نسخة: { $cc }

outgoing-rule-attached = الرسالة الأصلية مرفقة.

outgoing-invitation = دعوة: { $event }

outgoing-cancelled = أُلغي: { $event }

outgoing-was-cancelled = أُلغي { $event }.

outgoing-invites-you = يدعوك { $name } إلى { $event }.

outgoing-the-event-as-it-is-now = الحدث كما هو الآن.

outgoing-proposes = يقترح { $name } وقتًا آخر لـ { $event }:

outgoing-read = مقروءة: { $subject }

outgoing-your-message-was-displayed = عُرضت رسالتك «{ $subject }».

outgoing-your-message-to-was-displayed-on = عُرضت رسالتك إلى { $address } في { $date }.

outgoing-receipt-subject = الموضوع: { $subject }

outgoing-this-only-says-the-message-was = يفيد هذا فقط بأن الرسالة عُرضت؛ ولا يضمن أنها قُرئت أو فُهمت.

outgoing-cloud-shared-as-links = ملفات مُشارَكة كروابط:

outgoing-redirect-attached = الرسالة المُعاد توجيهها مرفقة.

outgoing-available-times = هذه أوقات تناسبني ({ $zone }):

outgoing-task-answer = { $status ->
        [accepted] قبل { $who } المهمة { $task }.
        [declined] رفض { $who } المهمة { $task }.
        [tentative] قد يتولى { $who } المهمة { $task }.
        [failed] تعذّر على { $who } إنجاز المهمة { $task }.
       *[other] ردّ { $who } بشأن المهمة { $task }.
    }

outgoing-task-untitled = مهمة بلا عنوان

outgoing-free-busy-subject = أوقات الفراغ والانشغال لدى { $who }

outgoing-free-busy-answer = الأوقات التي يكون فيها { $who } مشغولًا، كما طُلب.

outgoing-poll-votes = الأصوات: { $poll }

outgoing-voted-in-poll = صوّت { $name } في الاستطلاع { $poll }.

outgoing-poll-decided = حُسم الاستطلاع { $poll }: { $when }.
