# Picacho in Arabic: a community translation of locales/en/compose.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

compose-that-email-link-isnt-valid = رابط البريد الإلكتروني هذا غير صالح.
compose-no-list-to-reply-to = هذه الرسالة ليست من قائمة بريدية تقبل الردود بالبريد الإلكتروني.
compose-this-scheduled-message-is-being-sent = هذه الرسالة المجدولة قيد الإرسال الآن.
compose-new-message = رسالة جديدة
compose-connect-an-account-before-sending-your = اربط حسابًا قبل الإرسال. مسودتك محفوظة.
compose-message-sent = أُرسلت الرسالة
compose-message-sent-waiting = أُرسلت الرسالة. وهي في «بانتظار الرد» حتى يرد أحد.
compose-message-sent-2 = أُرسلت الرسالة. { $notes }
compose-scheduled-to-send = مجدولة للإرسال { $when }.
compose-handed-to-the-server-which-sends = سُلّمت إلى الخادم الذي سيرسلها { $when }، حتى مع إغلاق Picacho.
compose-the-server-couldnt-take-it-picacho = تعذّر على الخادم استلامها ({ $e })؛ وسيرسلها Picacho { $when }.
compose-its-account-was-removed = أُزيل حسابها.
compose-scheduled-message-sent = أُرسلت الرسالة المجدولة. { $notes }
compose-a-scheduled-message-wasnt-sent-its = لم تُرسل رسالة مجدولة: { $error } وهي في المسودات.
compose-from-was-reset-to = { $gone } أُعيد ضبط «من» إلى { $from }.
compose-sending-messages = { $count ->
        [one] جارٍ إرسال رسالة واحدة…
        [two] جارٍ إرسال رسالتين…
        [few] جارٍ إرسال { $count } رسائل…
        [many] جارٍ إرسال { $count } رسالة…
       *[other] جارٍ إرسال { $count } رسالة…
    }
compose-sending = جارٍ الإرسال…
compose-undo = تراجع
compose-merge-sent = { $count ->
        [one] أُرسلت رسالة واحدة
        [two] أُرسلت رسالتان
        [few] أُرسلت { $count } رسائل
        [many] أُرسلت { $count } رسالة
       *[other] أُرسلت { $count } رسالة
    }
compose-merge-some-failed = أُرسلت { $sent } من { $count }. لم تُرسل: { $failed }
compose-merge-already-sending = هناك دمج بريد قيد الإرسال بالفعل؛ ويمكن إرسال هذا بعد انتهائه.
compose-merge-resuming = { $count ->
        [one] جارٍ إرسال آخر رسالة من دمج البريد، وقد بقيت عند توقف Picacho
        [two] جارٍ إرسال رسالتي دمج البريد اللتين بقيتا عند توقف Picacho
        [few] جارٍ إرسال { $count } رسائل من دمج البريد بقيت عند توقف Picacho
        [many] جارٍ إرسال { $count } رسالة من دمج البريد بقيت عند توقف Picacho
       *[other] جارٍ إرسال { $count } رسالة من دمج البريد بقيت عند توقف Picacho
    }
compose-saved-to-drafts = حُفظت في المسودات
compose-this-message-cant-be-edited-as-new = حساب هذه الرسالة غير مُعدّ هنا، لذا لا يمكن تحريرها كرسالة جديدة.
compose-the-message-couldnt-be-opened-as-new = تعذّر فتح الرسالة كرسالة جديدة: { $e }

compose-plus-tag-refused = { $error } عاد المرسل إلى { $from }: أرسل مجددًا للإرسال منه. الردود من { $from } تُرسل الآن منه بدلًا من عناوينه بعلامة +، إلى أن يُرسل أحدها بنجاح.
