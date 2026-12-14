# Picacho in Arabic: a community translation of locales/en/subscriptions.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

subscriptions-mark-all-as-read = تعليم الكل كمقروء
subscriptions-mark-all-as-unread = تعليم الكل كغير مقروء
subscriptions-move-all-to-inbox = نقل الكل إلى الوارد
subscriptions-archive-all = أرشفة الكل
subscriptions-move-all-to-spam = نقل الكل إلى البريد العشوائي
subscriptions-move-all-to-trash = نقل الكل إلى سلة المهملات
subscriptions-move-all-to-folder = نقل الكل إلى مجلد…
subscriptions-message = { $count ->
        [one] رسالة واحدة
        [two] رسالتان
        [few] { $shown } رسائل
        [many] { $shown } رسالة
       *[other] { $shown } رسالة
    }
subscriptions-marked-from-as-read = عُلّمت { $messages } من { $who } كمقروءة
subscriptions-marked-from-as-unread = عُلّمت { $messages } من { $who } كغير مقروءة
subscriptions-moved-from-to = نُقلت { $messages } من { $who } إلى { $to }
subscriptions-couldnt-change-s-mail = تعذّر تغيير بريد { $who }: { $e }
subscriptions-add-this-mailboxs-account-to-unsubscribe = أضف حساب صندوق البريد هذا لإلغاء الاشتراك.
subscriptions-checking-how-to-unsubscribe-from = جارٍ التحقق من طريقة إلغاء الاشتراك من { $who }…
subscriptions-couldnt-unsubscribe = تعذّر إلغاء الاشتراك: { $e }
subscriptions-email-to-unsubscribe = هل تريد مراسلة { $to } لإلغاء الاشتراك؟
subscriptions-a-message-saying-unsubscribe-with-the = ستُرسل رسالة تقول "unsubscribe"، بموضوع "{ $subject }"، من { $email } إلى { $to }.
subscriptions-send = إرسال
subscriptions-open-s-unsubscribe-page = هل تريد فتح صفحة إلغاء الاشتراك من { $who }؟
subscriptions-will-open-in-your-browser = سيُفتح { $url } في متصفحك.
subscriptions-open = فتح
subscriptions-the-senders-signature-doesnt-cover-this =
    {""}
    توقيع المرسل لا يغطي هذا الطلب، لذا قد لا يأتي من { $address }.
subscriptions-cancel = إلغاء
subscriptions-unsubscribed-from = أُلغي الاشتراك من { $who }
subscriptions-picacho-only-opens-web-and-email = لا يفتح Picacho إلا روابط الويب والبريد الإلكتروني.
subscriptions-finish-unsubscribing-from-on-the-page = أكمل إلغاء الاشتراك من { $who } في الصفحة التي فُتحت
subscriptions-unsubscribed = أُلغي الاشتراك
subscriptions-unsubscribing = جارٍ إلغاء الاشتراك…
subscriptions-unsubscribe = إلغاء الاشتراك
subscriptions-this-message-is-from-a-mailing = هذه الرسالة من قائمة بريدية أو اشتراك.
subscriptions-subscriptions = الاشتراكات
subscriptions-choose-a-subscription-to-see-its = اختر اشتراكًا لعرض بريده
subscriptions-subscribed = مشترك · { $shown }
subscriptions-unsubscribed-2 = أُلغي الاشتراك · { $shown }
subscriptions-senders-whose-mail-offers-to-unsubscribe = المرسلون الذين يتيح بريدهم إلغاء الاشتراك
subscriptions-sender-message-unread = { $senders ->
        [one] مرسل واحد
        [two] مرسلان
        [few] { $senders_shown } مرسلين
        [many] { $senders_shown } مرسلًا
       *[other] { $senders_shown } مرسل
    } · { $messages ->
        [one] رسالة واحدة
        [two] رسالتان
        [few] { $messages_shown } رسائل
        [many] { $messages_shown } رسالة
       *[other] { $messages_shown } رسالة
    } · { $unread } غير مقروءة
subscriptions-loading = جارٍ التحميل…
subscriptions-you-havent-unsubscribed-from-anything-yet = لم تلغِ الاشتراك من أي شيء بعد
subscriptions-no-subscriptions-found = لم يُعثر على اشتراكات
subscriptions-more-actions = @مزيد من الإجراءات
subscriptions-unread = { $count ->
        [one] { $shown } غير مقروءة
       *[other] { $shown } غير مقروءة
    }
subscriptions-message-2 = { $count ->
        [one] رسالة واحدة
        [two] رسالتان
        [few] { $shown } رسائل
        [many] { $shown } رسالة
       *[other] { $shown } رسالة
    }
subscriptions-selected = { $count ->
       *[other] { $shown } محددة
    }
subscriptions-mark-as-read = @تعليم كمقروءة
subscriptions-move-to-trash = @نقل إلى سلة المهملات
subscriptions-done = تم
subscriptions-back-to-subscriptions = @العودة إلى الاشتراكات
subscriptions-message-unread = { $address } · { $count ->
        [one] رسالة واحدة
        [two] رسالتان
        [few] { $shown } رسائل
        [many] { $shown } رسالة
       *[other] { $shown } رسالة
    } · { $unread } غير مقروءة
subscriptions-no-messages = لا رسائل
subscriptions-back-to-the-list = @العودة إلى القائمة
subscriptions-subscriptions-2 = الاشتراكات ‹ { $name }
subscriptions-last-email = آخر رسالة { $date }

# The stream of newsletters from the Inbox, read one article at a time
subscriptions-reading = القراءة

# Button over the subscriptions that opens Reading
subscriptions-read = اقرأ

subscriptions-read-newsletters = قراءة النشرات

subscriptions-back-to-reading = @العودة إلى القراءة

subscriptions-reading-archive = @أرشفة

subscriptions-reading-nothing = لا توجد نشرات في البريد الوارد

subscriptions-reading-no-subject = (بلا موضوع)

subscriptions-reading-articles = { $count ->
        [zero] لا مقالات
        [one] مقال واحد
        [two] مقالان
        [few] { $shown } مقالات
        [many] { $shown } مقالًا
       *[other] { $shown } مقال
    } · { $unread } غير مقروءة

# Switch in Reading and in Settings → Rules & Layout; off at first
subscriptions-reading-hide-inbox = إخفاء النشرات من البريد الوارد

subscriptions-reading-hide-inbox-caption = تظهر النشرات من المرسلين المشترك فيهم في القراءة فقط.
