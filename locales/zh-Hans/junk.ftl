# Picacho in Simplified Chinese: a community translation of locales/en/junk.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

junk-section = 垃圾邮件
junk-filter-on-this-computer = 在这部设备上过滤垃圾邮件
junk-filter-on-this-computer-caption = 从你移入和移出垃圾邮件的邮件中学习，并将它确定是垃圾邮件的新邮件移到垃圾邮件。即使关闭也会持续学习。
junk-sensitivity = 灵敏度
junk-sensitivity-caption = 它要有多确定，才会将邮件判定为垃圾邮件。
junk-sensitivity-cautious = 保守
junk-sensitivity-balanced = 平衡
junk-sensitivity-aggressive = 积极
junk-spare-known = 绝不将认识的人发来的邮件判为垃圾邮件
junk-spare-known-caption = 通讯录中的人，以及你写过信的人。
junk-mark-read = 将垃圾邮件标示为已读
junk-reading-what-it-learned = 正在读取它学到的内容…
junk-taught = 目前已学习 { $spam } 封垃圾邮件和 { $ham } 封正常邮件。
junk-needs-more = 还需要再学习 { $spam } 封垃圾邮件和 { $ham } 封正常邮件后，才会开始判断。
junk-learning = 正在从这里的邮件学习…
junk-checking = 正在你的收件箱中寻找垃圾邮件…
junk-forgetting = 正在忘记它学到的内容…
junk-learn-from-mail-here = 从这里的邮件学习
junk-check-inboxes-now = 立即检查收件箱
junk-forget-what-it-learned = 忘记它学到的内容…
junk-forget-for-good = 永久忘记
junk-keep-it = 保留
junk-learn-caption = “从这里的邮件学习”会将每个账号的垃圾邮件视为垃圾邮件，并将收件箱中的已读邮件视为正常邮件。它学到的内容只会留在这部设备上，并以打乱的指纹而非文字保存。
junk-trained = { $total ->
    [0] 没有新的内容可学习：这里的邮件都已学习过。
   *[other] 已从 { $spam } 封垃圾邮件和 { $ham } 封正常邮件学习。
}
junk-couldnt-learn = 垃圾邮件过滤器无法学习：{ $e }
junk-swept = { $count ->
    [0] 在你的收件箱中没有找到垃圾邮件。
   *[other] 已将 { $shown } 封邮件移到垃圾邮件。
}
junk-couldnt-check = 无法在所有地方移动垃圾邮件：{ $e }
junk-forgotten = 垃圾邮件过滤器已忘记它学到的所有内容。
junk-couldnt-forget = 垃圾邮件过滤器无法忘记：{ $e }
junk-accounts = 垃圾邮件过滤器判断的账号
junk-server-headers = 服务器的垃圾邮件标头
junk-server-headers-caption = 运行垃圾邮件过滤器的邮件服务器（SpamAssassin、Rspamd、Microsoft 365）会将判断结果写入每封邮件。请只相信你确知有运行过滤器的服务器：任何人都可以写入这类标头。服务器表示不是垃圾邮件时，绝不会让邮件免于进入垃圾邮件。
junk-trust-server = 将其垃圾邮件过滤器判为垃圾邮件的邮件移到垃圾邮件
junk-score = 垃圾邮件分数起点
junk-score-caption = 你为 SpamAssassin、Rspamd 和其他分数设置的门槛。Microsoft 的垃圾邮件信赖等级则依其自身标准。
junk-score-servers-own = 服务器的判断
junk-score-at-least = { $score } 以上
junk-engine-spamassassin = SpamAssassin
junk-engine-rspamd = Rspamd
junk-engine-microsoft = Microsoft 365 和 Exchange
junk-engine-other = 其他垃圾邮件标记
junk-server-says-spam = 服务器上的 { $engine } 将这封邮件标示为垃圾邮件。
junk-server-says-spam-score = 服务器上的 { $engine } 将这封邮件标示为垃圾邮件（分数 { $score }）。
