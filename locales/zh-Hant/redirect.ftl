# Picacho in Traditional Chinese: a community translation of locales/en/redirect.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

redirect-title = 改寄郵件
redirect-menu = 改寄…
redirect-send = 改寄
redirect-to-placeholder = 收件人：地址，以逗號分隔
redirect-explained = 郵件會維持原樣送出：寄件人仍是 { $sender }，主旨、文字和附件都不變。新收件人可以看出是你改寄的，回覆會寄給 { $sender }。
redirect-service-cant = { $service } 無法原樣改寄郵件，因此這封郵件會以附件的形式，放在你寄出的新郵件中。
redirect-stays-encrypted = 這封郵件是加密給你的：若原樣改寄，新收件人將無法讀取。
redirect-account-gone = 這封郵件的帳號已不在 Picacho 中。
redirect-redirecting = { $count ->
        [1] 正在改寄給 { $to }
       *[other] 正在改寄給 { $count } 個地址：{ $to }
    }
redirect-sent = { $count ->
        [1] 已改寄給 { $to }
       *[other] 已改寄給 { $count } 個地址：{ $to }
    }
redirect-sent-as-attachment = { $count ->
        [1] 已以附件寄給 { $to }
       *[other] 已以附件寄給 { $count } 個地址：{ $to }
    }
redirect-canceled = 已取消改寄
redirect-failed = 無法改寄：{ $error }

redirect-sent-encrypted = { $count ->
        [1] 依照收件人規則的要求，已作為加密郵件的附件寄給 { $to }
       *[other] 依照收件人規則的要求，已作為加密郵件的附件寄給 { $count } 個地址：{ $to }
    }
