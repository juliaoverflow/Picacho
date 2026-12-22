# Picacho in Simplified Chinese: a community translation of locales/en/reader.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

reader-names-and-more = { $names }等另外 { $shown } 位
reader-message = 邮件
reader-messages-selected = 已选取 { $shown } 封邮件
reader-unread-from = { $shown } 封未读 · 来自 { $who }
reader-from = 来自 { $who }
reader-mark-as-read = 标示为已读
reader-mark-as-unread = 标示为未读
reader-unstar = 取消星标
reader-star = 加上星标
reader-archive = 归档
reader-move-to-inbox = 移到收件箱
reader-move-to-spam = 移到垃圾邮件
reader-move-to-trash = 移到垃圾箱
reader-move-to-folder = 移到文件夹…
reader-copy-to-folder = 复制到文件夹…
reader-clear-selection = 清除选取
reader-no-message-selected = 未选取邮件
reader-message-actions = 邮件操作
reader-back-to-messages = @返回邮件列表
reader-reply = 回复
reader-reply-all = @全部回复
reader-reply-all-2 = 全部回复
reader-reply-list = @回复给邮件列表
reader-reply-list-2 = 回复给邮件列表
reader-mailing-list = 邮件列表
reader-list-help = 说明
reader-list-subscribe = 订阅
reader-list-unsubscribe = 取消订阅
reader-list-post = 发文
reader-list-owner = 拥有者
reader-list-archive = 归档
reader-list-on-the-web = { $kind }（网页）
reader-list-by-email = { $kind }（电子邮件）
reader-view-in-archive = 在归档中查看
reader-forward = 转发
reader-open-in-new-window = @在新窗口中打开
reader-archive-message = @归档邮件
reader-snooze-until = @延后到…
reader-remind-me-if-no-reply = @若无回复则提醒我…
reader-mark-read-unread = @标示为已读／未读
reader-move-to-trash-2 = @移到垃圾箱
reader-delete-permanently = @永久删除…
reader-preview = 预览
reader-save = 保存
reader-failed = 失败
reader-delayed = 延迟
reader-delivered = 已送达
reader-relayed = 已转送
reader-expanded = 已展开
reader-transferred = 已转交
reader-opaque = 不明
reader-unknown = 未知
reader-delivery-report = 投递报告
reader-this-message-is-encrypted = 这封邮件已加密
reader-enter-your-pinal-password-to-read = 请输入你的 Pinal 密码，以在这部设备上读取加密邮件。重设密码后，请使用你先前的密码或复原密钥。
reader-password-or-recovery-key = 密码或复原密钥
reader-unlocking = 正在解锁…
reader-unlock = 解锁
reader-loading-message = 正在加载邮件…
reader-hide-details = 隐藏详细数据
reader-show-details = 显示详细数据
reader-message-details = 邮件详细数据
reader-checking-the-sender = 正在检查发件人…
reader-check-sender = 检查发件人
reader-looks-up-spf-dkim-and-dmarc = 查找 SPF、DKIM、DMARC 和品牌标志；发件人的 DNS 可以看到查找的时间。
reader-couldnt-check-the-sender-no-dns = 无法检查发件人（没有 DNS 回应）
reader-show-raw = 显示源代码
reader-light-email = 浅色邮件
reader-dark-email = 深色邮件
reader-formatted = 格式化
reader-show-the-senders-formatting = 显示发件人的格式
reader-plain-text = 纯文字
reader-show-the-plain-text-version = 显示纯文字版本
reader-remote-images-and-styles-load-from = 远程图片和样式会从发件人的服务器加载
reader-remote-images-are-blocked-so-senders = 远程图片已封锁，发件人无法得知你已打开这封邮件
reader-remote-images = 远程图片

reader-trackers-blocked = 已拦截 { $shown } 个会告诉发件人你何时打开此邮件的隐藏跟踪图片

reader-trackers-blocked-from = 已拦截 { $shown } 个会告诉发件人你何时打开此邮件的跟踪器：{ $providers }

reader-trackers-separator = { "、" }

reader-trackers-sites-you-blocked = 你拦截的网站

reader-trackers-your-address = 带有你的电子邮件地址的图片
reader-view-headers = 查看标头
reader-view-html = 查看 HTML
reader-view-raw = 查看源代码
reader-couldnt-verify-the-signing-key-may = 无法验证（签署密钥可能已变更）
reader-with-domain = { $to_uppercase }，域名为 { $d }
reader-not-checked-use-check-sender-in = 尚未检查（请使用邮件详细数据中的“检查发件人”）
reader-not-recorded = 未记录
reader-message-id = 邮件 ID
reader-created-at = 创建时间
reader-from-2 = 发件人
reader-sent-by = 发送者
reader-to = 收件人
reader-subject = 主旨
reader-domain-asks-to-failures = { $verdict }（域名要求对失败的邮件采取 { $p } 处理）
reader-note = 备注
reader-only-the-start-of-the-message = 只有邮件的开头有签署；其后的文字可能是后来加上的。
reader-security = 安全性
reader-copy-to-clipboard = 复制到剪贴板
reader-download-raw = 下载源代码
reader-this-message-has-no-html-part = 这封邮件没有 HTML 部分，是纯文字。
reader-suggested-replies = 建议的回复
reader-suggested-by-local-ai-right-click = 由本机 AI 建议。按右键可停止建议。
reader-couldnt-verify-key-may-have-changed = { $name } 无法验证（密钥可能已变更）
reader-conversation-messages = 对话 · { $count } 封邮件
reader-to-2 = 收件人：{ $to }
reader-more-messages = 另外 { $hidden } 封邮件
reader-to-undisclosed-recipients = 收件人未公开
reader-to-cc = 收件人：{ $to } · 副本：{ $cc }
reader-cc-only = 收件人未公开 · 副本：{ $cc }
reader-this-message-has-no-text-body = 这封邮件没有文字内文。
reader-hide-quoted-text = 隐藏引用文字
reader-show-quoted-text = 显示引用文字
reader-show-mail-labeled = 显示标签为“{ $shown }”的邮件
reader-me = 我
reader-server-check = 服务器：
reader-the-server-verified-the-signature = 邮件服务器已验证 S/MIME 签章。
reader-the-server-found-the-signature-isnt-valid = 邮件服务器发现 S/MIME 签章无效。
reader-signed-the-server-hasnt-checked-it = 已使用 S/MIME 签署；邮件服务器尚未检查。
reader-the-server-couldnt-check-the-signature = 邮件服务器无法检查签章。
reader-tls-report = TLS 报告
reader-tls-report-from = 来自 { $organization } 的 TLS 报告，{ $start } 至 { $end }
reader-tls-report-no-policy = 无政策
reader-tls-report-sessions = { $successes } 个透过 TLS 送达，{ $failures } 个失败
reader-converted-by = { $known ->
        [both] { $by } 于 { $date } 将一个部分从 { $was } 转换为 { $now }。
        [date] { $by } 于 { $date } 转换了一个部分，原为 { $was }。
        [now] { $by } 将一个部分从 { $was } 转换为 { $now }。
       *[neither] { $by } 转换了一个部分，原为 { $was }。
    }
reader-converted-a-server = 某个服务器
reader-converted-another-form = 另一种形式
reader-remote-content-for-this-sender = 此发件人的远程内容

reader-thread-show-as-tree = 树状

reader-thread-show-by-date = 按日期

# The open message, where a conversation's tree lists it
reader-thread-reading = 正在阅读

# A hunk of a patch in a message, quoted alone in a reply to comment under it
reader-quote-hunk = 在回复中引用

reader-copy-hunk = 复制代码块

reader-hunk-copied = 已复制代码块

reader-hunk-too-large-to-copy = 代码块太大，无法放入 Android 剪贴板

reader-patch-more-lines = 补丁还有 { $count } 行

# Bidirectional control characters ("Trojan Source") in a patch
reader-patch-reordering = 此补丁含有 { $count } 个会重排文本顺序的字符，可能借此隐藏更改的实际内容。这些字符以代码形式显示。

reader-dmarc-report = DMARC 报告
reader-dmarc-report-from = { $organization } 发来的 { $domain } DMARC 报告，{ $start } 至 { $end }
reader-dmarc-report-totals = { $messages } 封邮件：{ $passed } 封通过 DMARC，{ $failed } 封未通过（{ $quarantined } 封被隔离，{ $rejected } 封被拒收）
reader-dmarc-report-policy = 域名对未通过邮件的策略：{ $policy }，适用于其中 { $percent }%
reader-dmarc-report-policy-all = 域名对未通过邮件的策略：{ $policy }
reader-dmarc-report-policy-testing = 域名对未通过邮件的策略：{ $policy }，处于测试模式
reader-dmarc-report-nonexistent = 不存在的子域名：{ $policy }
reader-report-domain = 域名
reader-report-policy = 策略
reader-report-successful = 成功
reader-report-failed = 失败
reader-report-failures = 失败详情
reader-report-failure = 失败原因
reader-report-receiving-server = 接收服务器
reader-report-sending-server = 发送服务器
reader-report-sessions = 会话
reader-report-messages = 邮件
reader-report-applied = 处理
reader-report-from-domain = 发件人域名
reader-report-pass = 通过
reader-report-fail = 未通过
reader-report-neutral = 中立
reader-report-delivered = 已投递
reader-report-quarantined = 已隔离
reader-report-rejected = 已拒收
reader-report-more = 另有 { $n } 项未显示

reader-feedback-report = 反馈报告

reader-feedback-report-kind = { $kind ->
        [abuse] 垃圾邮件举报
        [fraud] 欺诈举报
        [virus] 病毒报告
        [not-spam] 非垃圾邮件报告
        [auth-failure] 身份验证失败报告
        *[other] 反馈报告
    }

reader-feedback-report-says = { $kind ->
        [abuse] 有收件人将一封邮件标记为垃圾邮件。
        [fraud] 有收件人将一封邮件举报为欺诈或网络钓鱼。
        [virus] 有邮件被报告携带病毒。
        [not-spam] 有收件人将一封邮件标记为非垃圾邮件。
        [auth-failure] 一封邮件未通过发件人检查（DKIM、SPF 或 DMARC）。
        *[other] 邮件服务商发来了关于一封邮件的反馈。
    }

reader-feedback-detail = 项目

reader-feedback-value = 值

reader-feedback-from = 发件人

reader-feedback-to = 收件人

reader-feedback-subject = 主题

reader-feedback-sent = 发送时间

reader-feedback-message-id = 邮件 ID

reader-feedback-envelope-from = 信封发件人

reader-feedback-envelope-to = 信封收件人

reader-feedback-arrived = 接收时间

reader-feedback-failed-check = 未通过的检查
reader-feedback-check = { $check ->
        [adsp] 该域名声明会为所有邮件签名（ADSP）
        [bodyhash] DKIM：正文在签名后被更改
        [revoked] DKIM：密钥已被撤销
        [signature] DKIM：签名验证失败
        [spf] SPF
        [dmarc] DMARC
        *[other] 其他
    }
reader-feedback-unaligned = 未对齐
reader-feedback-dkim-signature = DKIM 签名
reader-feedback-requested = 报告请求方
reader-feedback-requested-by-signature = DKIM 签名（r=y）
reader-feedback-spf-record = SPF 记录
reader-feedback-delivery = 投递

reader-feedback-link = 链接

reader-feedback-auth-results = 身份验证结果

reader-feedback-incidents = 举报次数

reader-feedback-reported-by = 举报方

reader-feedback-reported-with = 举报软件

reader-keep-on-server = 保存到服务器

reader-tuta-sender-verified = Tuta 已验证发件人的密钥。

reader-tuta-sender-verified-by-you = Tuta 已验证发件人的密钥，你也验证过这个密钥。

reader-tuta-sender-failed = Tuta 无法验证发件人的密钥。

reader-tuta-sender-downgraded = 使用较旧的加密：发件人未经验证。

reader-smime-when-it-arrived = 收到时：{ $status }。

reader-smime-state-verified = 已验证

reader-smime-state-not-valid = 无效

reader-smime-state-not-checked = 未检查

reader-smime-checked-at = 检查于 { $date }。

proton-extras-deletes-itself = 此邮件将在 { $when } 为所有人自动删除。

proton-extras-keep = 保留

proton-extras-kept = 不会再自动删除。

proton-extras-scheduled = Proton 会在预定时间发送此邮件。

proton-extras-tuta-scheduled = Tuta 会在预定时间发送此邮件。

proton-extras-take-back = 撤回

proton-extras-taken-back = 已撤回到草稿箱。

proton-extras-eo-banner = 此邮件链接到一封设有密码的邮件。

proton-extras-eo-password = 密码

proton-extras-eo-open = 打开

proton-extras-eo-reply = 回复

proton-extras-eo-send-reply = 发送回复

proton-extras-eo-attach = 添加附件…

proton-extras-eo-remove-file = 移除 { $name }

proton-extras-eo-replied = 已通过 Proton 发送回复。

proton-extras-eo-replied-tuta = 已通过 Tuta 发送回复。

proton-extras-eo-password-first = 请先输入邮件的密码。

tuta-report-spam = 举报垃圾邮件

tuta-report-phishing = 举报钓鱼邮件

tuta-reported-spam = 已向 Tuta 举报为垃圾邮件。

tuta-reported-phishing = 已向 Tuta 举报为钓鱼邮件。

tuta-report-asked-title = { $count ->
        [one] 要向 Tuta 举报这封邮件为垃圾邮件吗？
       *[other] 要向 Tuta 举报这 { $count } 封邮件为垃圾邮件吗？
    }

tuta-report-asked-body = 这样 Tuta 就能读取这些邮件（且仅限这些邮件），以改进其垃圾邮件过滤器。

tuta-report-asked-report = 举报

reader-expired-on = 已于 { $date } 过期

reader-expired = 已过期

reader-reactions = 回应
reader-reacted = 回应：{ $emoji }
reader-reaction-chip = { $emoji }，{ $count } 个回应
reader-reaction-you = 你
reader-reaction-add = 添加回应
reader-reaction-more = 更多表情
reader-reaction-fewer = 收起表情
reader-reaction-failed = 回应未发送：{ $error }
