# Picacho in Simplified Chinese: a community translation of locales/en/redirect.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

redirect-title = 改发邮件
redirect-menu = 改发…
redirect-send = 改发
redirect-to-placeholder = 收件人：地址，以逗号分隔
redirect-explained = 邮件会维持原样发出：发件人仍是 { $sender }，主旨、文字和附件都不变。新收件人可以看出是你改发的，回复会发送给 { $sender }。
redirect-service-cant = { $service } 无法原样改发邮件，因此这封邮件会以附件的形式，放在你发送的新邮件中。
redirect-stays-encrypted = 这封邮件是加密给你的：若原样改发，新收件人将无法读取。
redirect-account-gone = 这封邮件的账号已不在 Picacho 中。
redirect-redirecting = { $count ->
        [1] 正在改发送给 { $to }
       *[other] 正在改发送给 { $count } 个地址：{ $to }
    }
redirect-sent = { $count ->
        [1] 已改发送给 { $to }
       *[other] 已改发送给 { $count } 个地址：{ $to }
    }
redirect-sent-as-attachment = { $count ->
        [1] 已以附件发送给 { $to }
       *[other] 已以附件发送给 { $count } 个地址：{ $to }
    }
redirect-canceled = 已取消改发
redirect-failed = 无法改发：{ $error }

redirect-sent-encrypted = { $count ->
        [1] 按照收件人规则的要求，已作为加密邮件的附件发送给 { $to }
       *[other] 按照收件人规则的要求，已作为加密邮件的附件发送给 { $count } 个地址：{ $to }
    }
