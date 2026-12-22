# Picacho in Simplified Chinese: a community translation of locales/en/composer.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

composer-recipients = 收件人
composer-cc = 副本
composer-bcc = 密件副本
composer-where-replies-go = 回复地址
composer-subject = 主旨
composer-find-an-address = 寻找地址
composer-write-your-message = 撰写你的邮件…
composer-forward = 转发
composer-reply = 回复
composer-new-message = 新邮件
composer-pasted-image = 粘贴的图片.{ $extension }
composer-paste-without-formatting = 粘贴纯文字
composer-paste-with-formatting = 粘贴并保留格式
composer-choose-a-time-in-the-future = 请选择未来的时间。
composer-sends-only-as-its-aliases-choose = { $email } 只能以其别名发信。请在“发件人”中选择别名。
composer-add-at-least-one-recipient = 请至少添加一位收件人。
composer-reply-to = 回复地址：{ $e }
composer-send-unencrypted = 要不加密发送吗？
composer-send-without-the-quote = 不含引用内容发送
composer-keep-editing = 继续编辑
composer-this-message-has-no-subject = 这封邮件没有主旨。
composer-the-message-mentions-an-attachment-but = 邮件中提到附件，但没有附加任何文件。
composer-recipients-outside-organization = 有 { $count } 位收件人在你的组织之外：{ $names }。
composer-recipients-outside-organization-more = 有 { $count } 位收件人在你的组织之外：{ $names }，以及另外 { $more } 位。
composer-reply-goes-to-many = 这封回复会发送给 { $count } 个人。
composer-schedule-anyway = 仍要调度吗？
composer-send-anyway = 仍要发送吗？
composer-schedule = 调度
composer-send = 发送
composer-not-sent = { $when } 未发送：{ $send_error }
composer-scheduled-to-send-it-waits-in = 已排定于 { $when } 发送。在那之前，只要 Picacho 保持打开，邮件就会留在草稿中等待。
composer-dont-send-later = 不要稍后发送
composer-remind-me-if-no-reply = 若无回复则提醒我
composer-reminds-you-if-no-reply = { $days ->
        [1] 如果一天内没有人回复，Picacho 会提醒你。
        [7] 如果一周内没有人回复，Picacho 会提醒你。
        [14] 如果两周内没有人回复，Picacho 会提醒你。
       *[other] 如果 { $days } 天内没有人回复，Picacho 会提醒你。
    }
composer-remind-me-if-nobody-replies = 若无人回复则提醒我
composer-dont-remind-me = 不要提醒我
composer-rich-text = 格式化文字
composer-send-later = 稍后发送
composer-send-later-2 = 稍后发送
composer-no-templates-yet-write-a-message = 还没有范本。撰写一封你常寄的邮件，然后保存在这里。
composer-save-this-message-as-a-template = 将这封邮件保存为范本
composer-write-something-first-then-save-it = 请先写些内容，再保存为范本
composer-template = 范本
composer-attach = 附加
composer-save-draft = 保存草稿
composer-move-into-main-window = 移到主窗口
composer-restore = 还原
composer-minimize = 最小化
composer-exit-full-size = 结束全尺寸
composer-full-size = 全尺寸
composer-open-in-new-window = 在新窗口中打开
composer-pop-out-reply = 将回复弹出为独立窗口
composer-save-and-close = 保存并关闭
composer-new-alias-for = { $email } 的新 { $label } 别名
composer-removed-address = 已移除的地址
composer-this-address-was-removed-from-choose = 此地址已从 { $email } 移除。请选择其他地址。
composer-sent-through = 透过 { $host } 发送。
composer-sent-through-s-server = 透过 { $email } 的服务器发送。
composer-choose-an-alias = 选择别名
composer-sends-only-as-its-aliases-settings = { $email } 只能以其别名发信（设置 → 转发）。
composer-no-longer-exists-choose-another-address = { $send_as } 已不存在。请选择其他地址。
composer-sent-through-from-recipients-see = 透过 { $label } 以 { $email } 发送。收件人会看到 { $email2 }。
composer-from = 发件人
composer-accounts = 账号
composer-through = 透过 { $host }
composer-through-2 = 透过 { $email }
composer-aliases = { $label } 别名
composer-sends-through = 透过 { $email } 发送
composer-through-3 = { $note } · 透过 { $email }
composer-no-address-matches = 没有符合的地址。
composer-to = 收件人
composer-reply-to-2 = 回复地址
composer-bold = 粗体
composer-italic = 斜体
composer-underline = 底线
composer-strikethrough = 删除线
composer-code = 代码
composer-heading = 标题
composer-bulleted-list = 项目符号列表
composer-numbered-list = 编号列表
composer-quote = 引用
composer-link = 链接
composer-link-address = 链接地址
composer-remove-link = 移除链接
composer-aligned-left-center = 靠左对齐：改为置中
composer-centered-align-right = 置中：改为靠右对齐
composer-aligned-right-align-left = 靠右对齐：改为靠左对齐
composer-clear-formatting = 清除格式
composer-no-spelling-suggestions = 没有建议
composer-learn-spelling = 加入字典
composer-ignore-spelling = 忽略拼字
composer-spelling-language = 拼字检查语言：{ $language }
composer-spelling-automatic = 自动
composer-spelling-automatic-hint = 应用程序和系统的语言
composer-check-spelling-in = 检查这封邮件的拼字语言
composer-spelling-looking = 正在寻找字典…
composer-spelling-no-dictionaries = 未安装拼字字典
composer-spelling-missing = { $language }（这里没有字典）
composer-cut = 剪切
composer-copy = 复制
composer-paste = 粘贴
composer-select-all = 全选
composer-preview = 预览
composer-remove = 移除
composer-sending = 正在发送…
composer-draft-saved = 草稿已保存
composer-editing = 编辑中…
composer-send-later-3 = 稍后发送…
composer-attach-files-or-drop-them-here = 附加文件（或拖放到这里）
composer-templates = 范本
composer-templates-heading = 范本
composer-formatting-on-sent-with-bold-lists = 格式已打开：发送时会保留粗体、列表和链接
composer-plain-text-turn-formatting-on = 纯文字：打开格式
composer-signed-with-your-openpgp-key = 已使用你的 OpenPGP 密钥签署
composer-sign-with-your-openpgp-key = 使用你的 OpenPGP 密钥签署
composer-signed-with-your-s-mime-certificate = 已使用你的 S/MIME 凭证签署
composer-sign-with-your-s-mime-certificate = 使用你的 S/MIME 凭证签署
composer-normal-priority-mark-as-important = 一般优先级：标示为重要
composer-high-priority-mark-as-low-priority = 高优先级：标示为低优先级
composer-low-priority-back-to-normal = 低优先级：恢复为一般
composer-encrypted-to-each-recipients-openpgp-key = 已使用每位收件人的 OpenPGP 密钥加密
composer-encrypt-with-openpgp-picacho-looks-up = 使用 OpenPGP 加密（Picacho 会查找收件人的密钥）
composer-encrypted-to-each-recipients-s-mime = 已使用每位收件人的 S/MIME 凭证加密
composer-encrypt-with-s-mime-recipients-must = 使用 S/MIME 加密（收件人必须曾发送给你已签署的邮件）
composer-the-subject-is-encrypted-too-others = 主旨也已加密（其他人只会看到“...”）
composer-encrypt-the-subject-too = 同时加密主旨
composer-using-s-mime-switch-to-openpgp = 使用 S/MIME：切换为 OpenPGP
composer-using-openpgp-switch-to-s-mime = 使用 OpenPGP：切换为 S/MIME
composer-sent-as-inline-pgp = 以内嵌 PGP 发送（纯文字，适用于不支持 PGP/MIME 的应用程序）：切换为 PGP/MIME
composer-sent-as-pgp-mime = 以 PGP/MIME 发送：切换为仅供只能读取内嵌 PGP 的应用程序使用的内嵌 PGP
composer-discard-draft = 舍弃草稿
composer-new-message-2 = 新邮件
composer-slash-heading-1 = 标题 1
composer-slash-heading-1-detail = 大型章节标题
composer-slash-heading-2 = 标题 2
composer-slash-heading-2-detail = 章节标题
composer-slash-heading-3 = 标题 3
composer-slash-heading-3-detail = 较小的标题
composer-slash-bulleted-list = 项目符号列表
composer-slash-bulleted-list-detail = 带有项目符号的列表
composer-slash-numbered-list = 编号列表
composer-slash-numbered-list-detail = 带有编号的列表
composer-slash-quote = 引用
composer-slash-quote-detail = 以引用方式独立呈现的文字
composer-slash-code-block = 代码区块
composer-slash-code-block-detail = 以等宽字体呈现输入的文字
composer-slash-table = 表格
composer-slash-table-detail = 2 列 3 栏的表格
composer-slash-divider = 分隔线
composer-slash-divider-detail = 横跨邮件的一条线
composer-slash-emoji = 表情符号
composer-slash-emoji-detail = 选择表情符号
composer-slash-date = 今天的日期
composer-slash-date-detail = 以文字写出的日期
composer-slash-time = 时间
composer-slash-time-detail = 现在的时间
composer-slash-no-match = 没有符合的指令
composer-slash-template = 范本
composer-find = 寻找
composer-replace-with = 取代为
composer-replaced = 已取代 { $count } 个符合项目
composer-no-matches = 没有符合项目
composer-match-of = { $current } / { $count }
composer-previous-match = 上一个
composer-next-match = 下一个
composer-match-case = 区分大小写
composer-replace = 取代
composer-replace-all = 全部取代
composer-close-find = 关闭寻找
composer-find-and-replace = 寻找与取代
composer-find-an-emoji = 寻找表情符号
composer-recently-used = 最近使用
composer-no-emoji-found = 找不到表情符号
composer-insert-emoji = 插入表情符号
composer-text-style = 文字颜色、字体和大小
composer-automatic-color = 自动
composer-no-highlight = 无醒目提示
composer-default-font = 邮件的字体
composer-normal-size = 一般
composer-text-color = 文字颜色
composer-highlight = 醒目提示
composer-size = 大小
composer-font = 字体
composer-table = 表格
composer-insert-table = 插入表格
composer-table-size = { $rows } × { $columns } 表格
composer-insert-row-above = 在上方插入列
composer-insert-row-below = 在下方插入列
composer-insert-column-left = 在左侧插入栏
composer-insert-column-right = 在右侧插入栏
composer-widen-column = 加宽栏
composer-narrow-column = 缩窄栏
composer-equal-columns = 等宽栏
composer-delete-row = 删除列
composer-delete-column = 删除栏
composer-delete-table = 删除表格
composer-drag-column-edges = 拖曳栏与栏之间的边缘即可调整大小。
composer-pictures-size = 图片：{ $size }
composer-pictures-size-tip = 图片发送时的大小：较小的图片寄得较快，也较不占用大家的邮箱空间。按一下即可变更。
composer-too-large-encrypted = 这些附件可能太大而无法发送，而加密邮件无法以链接方式分享附件。
composer-too-large-shared = 太大而无法以邮件发送：最大的文件会以来自 { $host } 的链接发送。
composer-too-large-set-up-cloud = 这些附件可能太大而无法发送。请在“设置 → 撰写”中设置云存储空间，以链接方式分享。
composer-more = 更多
composer-mail-merge = 合并邮件
composer-mail-merge-2 = 合并邮件…
composer-close-mail-merge = 关闭合并邮件
composer-merge-explained = 将这封邮件发送给保存为 CSV 的试算表中的每个人。在主旨或内文中放入字段的预留位置，每封邮件就会带入该人的值。
composer-merge-choose = 选择 CSV 文件…
composer-merge-other-file = 其他文件…
composer-merge-file = { $file }：{ $count } 列
composer-merge-addresses-from = 地址所在的字段
composer-merge-next-column = 使用下一栏
composer-merge-placeholders = 预留位置（放在光标处）
composer-merge-preview = 第 { $current } 封，共 { $count } 封
composer-merge-to = 收件人：{ $to }
composer-merge-skipped = 有 { $count } 列没有电子邮件地址，已略过。
composer-merge-no-copies = 不会使用副本和密件副本：每封邮件只会发送给该列的地址。
composer-merge-no-addresses = 所选的字段中没有任何一列有电子邮件地址。
composer-merge-confirm = 要发送 { $count } 封个人化邮件吗？
composer-merge-send = 发送 { $count } 封邮件
composer-merge-sending = 正在发送第 { $current } 封，共 { $count } 封…
composer-snippets = 片段
composer-snippet = 片段
composer-save-selection-as-snippet = 将选取内容保存为片段
composer-select-text-for-a-snippet = 请先选取要保留为片段的文字。
composer-ask-for-read-receipt = 要求读取回条
composer-ask-for-delivery-receipt = 要求送达报告
composer-custom-headers = 自订标头
composer-custom-headers-add = 添加自订标头…
composer-custom-headers-edit = { $count ->
        [one] 自订标头 (1)…
       *[other] 自订标头 ({ $count })…
    }
composer-custom-headers-summary = 自订标头：{ $names }
composer-custom-headers-placeholder = X-Header-Name: value
composer-custom-headers-caption = 每行一个，格式为“X-Name: value”。名称以“X-”开头。
composer-custom-headers-close = 关闭自订标头
composer-edit-html = 编辑 HTML
composer-html-source-back = 返回格式化编辑器
composer-html-source-notice = 正在编辑 HTML：会依你写的内容发送。返回格式化编辑器时，可能会简化它无法显示的内容，例如某些版面配置。
composer-autocrypt-tip-encrypt = Autocrypt 建议加密
composer-autocrypt-tip-discourage = Autocrypt 不建议加密：部分收件人可能无法读取加密邮件
composer-autocrypt-tip-disable = 部分收件人目前还没有已知的密钥
composer-autocrypt-suggests-encrypting = 你要写信的对象都能读取加密邮件，而且偏好加密邮件（Autocrypt）。
composer-autocrypt-suggests-encrypting-reply = 这是在回复加密邮件，而且你要写信的对象都能读取加密邮件：也要加密这封回复吗？
composer-autocrypt-encrypt = 加密
composer-autocrypt-not-now = 暂时不要
composer-autocrypt-discourages-encrypting = 部分收件人可能无法读取加密邮件：他们的密钥已过旧（他们发来的邮件已有一段时间没有附上密钥），或只来自其他人的邮件。
composer-autocrypt-no-key-yet = 部分收件人目前还没有已知的密钥；Picacho 会在发送时寻找，并告诉你谁没有密钥。
composer-autocrypt-discouraged-doubt = 部分收件人可能无法读取加密邮件：他们的密钥已过旧，或只来自其他人的邮件（Autocrypt）。

composer-available-times = 插入空闲时间…
composer-available-title = 插入空闲时间
composer-available-close = 关闭空闲时间
composer-available-explained = 根据日历，在光标处写入你工作时间内的空闲时间。
composer-available-length = 会议时长
composer-available-minutes = { $minutes } 分钟
composer-available-within = 时间范围
composer-available-days = { $days } 天
composer-available-also-in = 同时显示此时区的时间
composer-available-zone-hint = 对方的城市或时区（可选）
composer-available-looking = 正在查看你的日历…
composer-available-none = 这段时间内的工作时间没有空闲。
composer-available-no-calendar = 请连接日历以提供你的空闲时间。
composer-available-insert = 插入
composer-slash-available = 空闲时间
composer-slash-available-detail = 日历中的空闲时间

# Plus addressing (you+tag@domain) in From.
composer-plus-tag = +标签
composer-plus-tag-make = 从为收件人创建的 +标签 地址发送
composer-plus-tag-another = 创建另一个标签
composer-plus-tag-remove = 从不含标签的地址发送
composer-plus-tag-placeholder = 标签
composer-plus-tag-invalid = “{ $tag }”不能作为标签：请使用字母、数字、“-”、“_”或“.”，最多 40 个。
composer-assist = 写作协助
composer-assist-menu-caption = 作用于你选取的内容，或你写的全部内容。
composer-assist-replies = 建议回复
composer-assist-expand = 扩写
composer-assist-professional = 改得更专业
composer-assist-friendly = 改得更友善
composer-assist-concise = 改得更简洁
composer-assist-proofread = 校对
composer-assist-slash-detail = 写作协助，在这部设备上运行
composer-assist-working = 正在这部设备上写作…
composer-assist-stop = 停止
composer-assist-close = 关闭
composer-assist-try-again = 再试一次
composer-assist-replace = 替换
composer-assist-open-settings = 打开设置
composer-assist-unchanged = 无需修正。
composer-assist-ready = 建议已就绪。
composer-assist-replies-ready = 已建议 { $count } 条回复。
composer-assist-changes = 共 { $count } 处更改
composer-assist-written-by = 由 { $service } 撰写。发送前请检查：它可能会出错。
composer-assist-on-device = 在这部设备上运行。不会发送或保存任何内容。
composer-assist-not-in-html = 写作协助适用于邮件的文字，不适用于手写的 HTML。
composer-assist-select-text = 这一部分包含图片、表格或线条。请选取要处理的文字。
composer-assist-changed = 文字在撰写此建议后已更改。请再试一次。

composer-plus-tag-refused-before = 此地址的服务器之前曾拒绝其加号地址

composer-tuta-templates = Tuta 模板

composer-tuta-knowledge-base = 知识库

composer-tuta-keys-changed = { $count ->
       *[other] { $addresses } 的密钥已更改。接受之前，Tuta 不会发送。
    }

composer-tuta-keys-accept = 接受新密钥

composer-tuta-keys-accepting = 正在接受…

composer-proton-options = 密码和有效期

composer-proton-password = 面向 Proton 以外收件人的密码

composer-proton-hint = 密码提示

composer-proton-password-caption = Proton 无法为其加密的收件人，需用此密码在 Proton 网站上阅读。请通过其他方式告诉他们密码。

composer-proton-expires = 在以下时间后为所有人删除

composer-proton-expires-never = 从不

composer-proton-expires-hour = 1 小时

composer-proton-expires-day = 1 天

composer-proton-expires-week = 1 周

composer-proton-expires-four-weeks = 4 周

composer-proton-summary-both = 已设密码，发送后自动删除

composer-proton-summary-password = 面向 Proton 以外的收件人设有密码

composer-proton-summary-expires = 发送后为所有人自动删除

composer-tuta-options = 面向 Tuta 以外收件人的密码

composer-tuta-password = 面向 Tuta 以外收件人的密码

composer-tuta-password-caption = 没有 Tuta 的收件人需用此密码在 Tuta 网站上阅读。请通过其他方式告诉他们密码。

composer-tuta-summary-password = 面向 Tuta 以外的收件人设有密码

composer-server-files-title = 从服务器文件添加附件

composer-server-files-reading = 正在读取服务器的文件…

composer-server-files-none = 服务器上还没有文件。

composer-server-files-attach = 附加 { $name }

composer-set-expiry-date = 设置过期日期…

composer-change-expiry-date = 更改过期日期…

composer-expiry-date = 过期日期

composer-expiry-date-2 = 过期日期

composer-set-expiry = 设置

composer-expires-on = 过期时间：{ $when }

composer-change-expiry = 更改

composer-remove-expiry = 移除
