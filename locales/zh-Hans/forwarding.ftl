# Picacho in Simplified Chinese: a community translation of locales/en/forwarding.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

## 转发服务与别名

forwarding-description = 说明

forwarding-display-name = 显示名称

forwarding-the-name-recipients-see-like-jane = 收件人看到的名称，例如王小明

forwarding-unknown-contact = 未知的联系人

forwarding-last-written = 上次写信：{ $date }

forwarding-received = 已接收

forwarding-sent = 已发送

forwarding-d-total = { $what } { $recent }（{ $contact_recent_days } 天）· 共 { $total }{ $partial ->
        [yes] +
       *[no] {""}
    }

forwarding-cancel = 取消

forwarding-forwarding = 转发

forwarding-add-service = 添加服务

forwarding-add-a-service = 添加服务

forwarding-api-key = API 密钥

forwarding-proton-account = Proton 账号

forwarding-proton-pass-extra-password = Proton Pass 额外密码

forwarding-proton-password = Proton 密码

forwarding-sign-in-to-proton-pass-to-manage = Proton 已结束 Proton Pass 工作阶段。请重新登录 Proton Pass 以管理这些别名。

forwarding-proton-ended-the-pass-session-sign-in = Proton 将这些别名存放在 Proton Pass，而 Proton Pass 会自行登录。请使用此账号的 Proton 密码登录。

forwarding-sign-in = 登录…

forwarding-sign-in-to-proton-pass-again = 登录 Proton Pass…

forwarding-signed-in-to-proton-pass = 已登录 Proton Pass

forwarding-proton-pass-signs-in-on-its-own = Proton 存放这些别名的 Proton Pass 会自行登录：Proton 不让邮件登录访问它。只有 Pass 工作阶段会保存在系统钥匙圈中，密码不会。

forwarding-only-if-you-protect-proton-pass = 只有在你以额外密码保护 Proton Pass 时才需要。它会和 API 密钥一样保存在系统钥匙圈中。

forwarding-no-proton-account = 这里没有直接登录的 Proton 账号，或每个账号的别名都已列出。请先添加 Proton 账号（不要透过 Proton Mail Bridge）。

forwarding-open = 打开

forwarding-server = 服务器

forwarding-only-for-a-self-hosted-server = 仅适用于自行架设的服务器。留空则使用 { $default_server }。

forwarding-connecting = 正在连接…
forwarding-loading-proton-addresses = 正在加载你的 Proton 地址和别名…

forwarding-connect = 连接

forwarding-alias = { $count ->
        [one] { $count } 个别名
       *[other] { $count } 个别名
    }

forwarding-to = 发送至 { $email }

forwarding-to-any-mailbox = 发送至任何邮箱

forwarding-more = 更多

forwarding-remove-its-aliases-keep-working-picacho = 要移除 { $label } 吗？其别名仍会继续运作，但 Picacho 将不再管理它们。

forwarding-remove = 移除

forwarding-a-removed-mailbox = 已移除的邮箱

forwarding-any-mailbox = 任何邮箱

forwarding-where-the-aliases-mail-arrives-any = 别名邮件送达的位置。选择“任何邮箱”会在每个账号中寻找。

forwarding-send-as-an-alias-by-choosing = 在“发件人”中选择别名，即可以该别名发信。信件会从 { $mailbox } 发送，该邮箱必须是 { $label } 上已验证的邮箱。

forwarding-only-relays-replies-to-mail-it = { $label } 只会转送对其转发邮件的回复，无法以别名发送新邮件。

forwarding-forwards-to = 转发至

forwarding-new-alias = 添加别名

forwarding-no-mailbox-here-receives-its-aliases = 这里还没有邮箱接收它的别名，请在“转发至”中选择一个。

forwarding-cant-write-as-new-mail-and = { $aliases } 无法以{ $count ->
        [one] 自己
       *[other] 自己
    }的名义写信：新邮件和回复都会以别名发送，且在收到和发送的邮件中，原本显示其地址的地方都会显示所用的别名。

forwarding-send-only-as-aliases = 仅以别名发信

forwarding-no-aliases-yet = 还没有别名。

forwarding-no-alias-matches = 没有符合的别名。

forwarding-of-aliases = 第 { $first }–{ $end } 个，共 { $count } 个别名

forwarding-first = « 第一页

forwarding-previous = ‹ 上一页

forwarding-page-of = 第 { $page } 页，共 { $pages } 页 · { $label }

forwarding-next = 下一页 ›

forwarding-last = 最后一页 »

forwarding-a-prefix = { $to_lowercase } 前置字符串

forwarding-a-random-prefix = 随机前置字符串

forwarding-creates = 将创建 { $prefix }{ $suffix }

forwarding-creates-with = 将以 { $suffix } 创建 { $random }

forwarding-creates-with-this-domain-only-takes = 将以 { $suffix } 创建 { $random }。此域名仅接受随机别名。

forwarding-loading-domains = 正在加载域名…

forwarding-default-domain = 默认域名

forwarding-wont-make-more-aliases-on-this = { $label } 在此方案下无法创建更多别名。

forwarding-couldnt-list-domains-new-aliases-use = 无法列出域名：{ $e }。新别名将使用默认域名。

forwarding-try-again = 重试

forwarding-new-alias-2 = 添加别名

forwarding-forwards-to-2 = 转发至 { $email }

forwarding-random-prefix = 随机前置字符串

forwarding-creating = 正在创建…

forwarding-create = 创建

forwarding-forward-mail-sent-to-this-alias = 转发发送到此别名的邮件

forwarding-off = 关闭

forwarding-own-account = 独立账号

forwarding-save = 保存

forwarding-delete-mail-sent-to-it-will = 要删除 { $email } 吗？发送到它的邮件将被拒收。

forwarding-delete = 删除

forwarding-reverse-aliases = 反向别名

forwarding-refresh = 刷新

forwarding-writing-to-one-of-these-from = 从你的邮箱写信给其中任一个，会以该别名发送。它们在此处已部分隐藏；请复制后再使用。

forwarding-loading = 正在加载…

forwarding-adding = 正在添加…

forwarding-add = 添加

forwarding-delete-the-contact-its-reverse-alias = 要删除联系人 { $title } 吗？其反向别名将失效。

forwarding-none-yet-simplelogin-makes-one-for = 目前没有。{ $label } 会为每位写信到此别名、或你从此别名写信给的对象创建一个；若要写信给新对象，请在上方添加。

forwarding-no-contact-matches = 没有符合的联系人。

forwarding-of-contacts = 第 { $first }–{ $end } 位，共 { $total_shown } 位联系人

forwarding-blocked = 已封锁

forwarding-copy-reverse-alias = 复制反向别名

forwarding-copy-reverse-alias-2 = 复制反向别名

forwarding-unblock-contact = 解除封锁联系人

forwarding-block-contact = 封锁联系人

forwarding-delete-contact = 删除联系人…

forwarding-contact-deleted = 联系人已删除

forwarding-enter-the-address-you-want-to = 请输入你要写信的地址。

forwarding-reverse-alias-for-ready-copied = { $contact } 的反向别名已准备好 · 已复制

forwarding-default-recipient = 默认收件人

forwarding-an-alias-needs-at-least-one = 别名至少需要一个邮箱。

forwarding-refresh-aliases = 刷新别名

forwarding-remove-service = 移除服务…

forwarding-copy-address = 复制地址

forwarding-add-description = 添加说明…

forwarding-edit-description = 编辑说明…

forwarding-set-display-name = 设置显示名称…

forwarding-edit-display-name = 编辑显示名称…

forwarding-unpin = 取消钉选

forwarding-pin = 钉选

forwarding-encrypt-with-pgp = 以 PGP 加密

forwarding-hide-reverse-aliases = 隐藏反向别名

forwarding-show-reverse-aliases = 显示反向别名

forwarding-show-in-its-mailbox = 显示在其邮箱中

forwarding-show-as-its-own-account = 显示为独立账号

forwarding-delete-alias = 删除别名…

forwarding-delete-address = 删除地址…

forwarding-the-mailbox-you-write-from = 你写信所用的邮箱
