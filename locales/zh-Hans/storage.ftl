# Picacho in Simplified Chinese: a community translation of locales/en/storage.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

storage-title = 存储空间

storage-caption = 你的邮件在服务器和这台设备上占用的空间，以及应先清理的内容。“移除”会把附件从邮件中取出（服务器上也一样），在每个附件的位置留下一条简短说明；“分离”会先把它们保存为文件。

storage-refresh = 刷新

storage-measuring = 正在测量…

storage-measured = 测量于 { $when }

storage-couldnt-measure = 无法测量存储空间：{ $e }

storage-mailboxes = 邮箱

storage-account-here = 此处有 { $shown } 封邮件，{ $size }

storage-account-attachments = 带附件的邮件占 { $size }

storage-deleted-storage = 其中 { $size } 是服务器仍保留的已删除邮件。

storage-server-folders = 服务器上：{ $folders }

storage-show-for = 显示列表的范围

storage-all-accounts = 所有账户

storage-on-this-device = 这台设备上

storage-device-total = Picacho 在这台设备上占用 { $size }

storage-database = 邮件数据库

storage-database-caption = 列表、正文和设置，其中已下载的邮件占 { $size }。

storage-database-free = 其中 { $size } 是可以归还的空闲空间。

storage-database-free-on-quit = 其中 { $size } 是空闲空间，会在 Picacho 退出时归还。

storage-give-back = 归还空闲空间

storage-giving-back = 正在归还…

storage-space-given-back = 邮件数据库缩小了 { $size }。

storage-nothing-to-give-back = 暂时没有可归还的空闲空间。Picacho 退出时会归还。

storage-maildir = Maildir 存储

storage-maildir-caption = 以文件形式保存的已下载邮件，即“备份与同步”中的 Maildir 存储。

storage-local-folders-caption = 保存在这台设备上、不属于任何账户的邮件。

storage-models-caption = 用于登录验证码、日期、分类和摘要的模型。

storage-translation-models = 翻译模型

storage-translation-models-caption = Envoy Translate 的语言，用于在这台设备上翻译邮件。

storage-opened = 已打开的附件

storage-opened-caption = 为在其他应用中打开附件而制作的副本，需要时会重新制作。

storage-clear = 清除

storage-clearing = 正在清除…

storage-opened-cleared = 已清除 { $size } 的已打开附件副本。

storage-partials = 未完成的下载

storage-partials-caption = 仍在下载的大邮件的部分内容。停止一周后会被删除。

storage-manage = 管理

storage-open = 打开

storage-at-least = 至少 { $size }

storage-top-senders = 占用最多的发件人

storage-senders-caption = 按服务器的测量，谁的邮件占用空间最多。

storage-unknown-sender = 无发件人

storage-messages = { $shown } 封邮件

storage-show-mail = 显示邮件

storage-largest-messages = 最大的邮件

storage-largest-attachments = 最大的附件

storage-strip-caption = “移除”和“分离”会先询问。邮件会在去掉附件后重写，并带着原有的标记和日期放回原处，然后才删除原邮件。

storage-largest-local = 本地文件夹中最大的邮件

storage-nothing-here = 这里还没有内容。

storage-strip = 移除

storage-detach = 分离…

storage-local-detach-body = { $names } 会先保存到你接下来选择的位置，然后从这封邮件的文件中移除。邮件中的说明会注明每个附件的保存位置。此操作无法撤销。如果邮件带有签名，签名也会被移除。

storage-local-delete-body = { $names } 会从这封邮件的文件中永久移除，并在每个附件的位置留下一条简短说明。此操作无法撤销，请先保存想保留的内容。如果邮件带有签名，签名也会被移除。

storage-local-changed = 移除附件期间邮件文件发生了变化，因此没有移除任何内容。请重试。

storage-deleted-messages = { $count ->
       *[other] 服务器上有 { $shown } 封邮件被标记为已删除。
    }
