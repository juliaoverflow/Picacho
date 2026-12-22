# Picacho in Simplified Chinese: a community translation of locales/en/contacts.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

contacts-contacts = 联系人

contacts-in-your-address-book-the-composer = { $count ->
        [0] 尚未保存任何地址。
       *[other] 已保存 { $count } 个地址。
    }

contacts-contacts-server-carddav = 联系人服务器（CardDAV 或 LDAP）

contacts-signed-in-as-read-read-again = { $how ->
        [account] { $user }，透过你的 { $email } 账号 · 上次读取：{ $synced }
        [anonymous] 未登录 · 上次读取：{ $synced }
        [kerberos] 使用 Kerberos · 上次读取：{ $synced }
        [browser] 通过浏览器登录 · 上次读取：{ $synced }
       *[password] { $user } · 上次读取：{ $synced }
    }

contacts-reading = 读取中…

contacts-read-now = 立即读取

contacts-disconnect = 中断连接

contacts-new-address-book = 添加通讯录

contacts-make-address-book = 创建通讯录

contacts-read-and-edit-your-address-books = Fastmail、iCloud、Nextcloud、Radicale 或其他 CardDAV 服务器，或是 Active Directory、OpenLDAP 等 LDAP 目录。

contacts-server = 服务器

contacts-user-name = 用户名

contacts-password = 密码

contacts-client-id = 客户端 ID

contacts-connecting = 连接中…

contacts-connect = 连接

contacts-files = 文件

contacts-vcard-files = vCard、CSV 和 LDIF 文件

contacts-files-hint = 导入功能可读取 vCard（2.1、3.0 和 4.0）、CSV（来自 Google、Outlook 或 Thunderbird）和 LDIF 文件。

contacts-import = 导入…

contacts-export = 导出…

contacts-export-csv = 导出 CSV…

contacts-export-ldif = 导出 LDIF…

contacts-remove-those-on-this-computer = 移除这部设备上的联系人

contacts-read-contacts = 已读取 { $n } 位联系人

contacts-import-2 = 导入

contacts-imported-contacts = 已导入 { $n } 位联系人

contacts-contacts-vcf = Contacts.vcf

contacts-contacts-csv = Contacts.csv

contacts-contacts-ldif = Contacts.ldif

contacts-exported-contacts = 已导出 { $n } 位联系人

contacts-read-contacts-from = 已从 { $email } 读取 { $n } 位联系人

contacts-the-server-has-no-one-else = 服务器上没有符合的其他人。

contacts-found-1-more-on-the-server = 在服务器上又找到 1 位

contacts-found-more-on-the-server = 在服务器上又找到 { $n } 位

contacts-write-the-new-name-in-the = 请先在字段中输入新名称。

contacts-renamed-the-address-book = 已将通讯录重命名为 { $name }

contacts-deleted-the-address-book = 已删除通讯录

contacts-made-the-address-book = 已创建通讯录 { $name }

contacts-saved = 已保存 { $name }

contacts-address-books = 通讯录

contacts-rename-or-delete-the-servers-address = 重命名或删除服务器上的通讯录。

contacts-show = 显示

contacts-new-contacts-go-here = { $name }（新联系人会存放于此）

contacts-rename = 重命名

contacts-delete = 删除

contacts-the-server-keeps-mb-of-yours = 已使用 { $used } MB，剩余 { $left } MB。

contacts-rename-uses-the-name-written-in = 重命名会使用上方字段中的名称。

contacts-new-contact = 添加联系人

contacts-edit-contact = 编辑联系人

contacts-new-contact-2 = 添加联系人

contacts-edit-contact-2 = 编辑联系人

contacts-name = 姓名

contacts-email-addresses = 电子邮件地址

contacts-phone-numbers = 电话号码

contacts-organization = 组织

contacts-note = 备注

contacts-postal-addresses = 邮寄地址

contacts-birthday = 生日

contacts-job-title = 职称

contacts-nicknames = 暱称

contacts-web-and-chat = 网站与聊天

contacts-anniversary = 纪念日

contacts-members-makes-it-a-group = 成员（会变成群组）

contacts-saved-to-your-contacts-server = 已保存至你的联系人服务器。

contacts-saved-on-this-computer = 已保存在这部设备上。

contacts-save = 保存

contacts-cancel = 取消

contacts-no-contacts-yet = 尚无联系人。

contacts-no-one-matches = 没有符合的人。

contacts-search-the-server = 搜索服务器

contacts-people = 人员

contacts-showing-200-of-type-to-narrow = 显示 { $total } 位中的 200 位。请输入文字缩小范围。

contacts-never = 从未

contacts-more-address-books = 更多通讯录

contacts-add-another-account = 在这些通讯录旁加入另一个账号的联系人：可以是邮件账号的服务供应商（沿用目前的登录状态），或是另一个联系人服务器。

contacts-add-address-books = 添加通讯录

contacts-address-book-removed = 已移除通讯录

contacts-remove = 移除

contacts-source-caption = { $kind ->
        [google] Google 联系人 · 上次读取：{ $synced }
        [proton] Proton 联系人 · 上次读取：{ $synced }
        [exchange] Exchange · 上次读取：{ $synced }
        [jmap] JMAP · 上次读取：{ $synced }
        [ldap] 目录（LDAP）· 上次读取：{ $synced }
       *[carddav] CardDAV · 上次读取：{ $synced }
    }

contacts-delete-address-book-title = 要删除通讯录吗？

contacts-delete-address-book-body = “{ $name }”及其中的所有联系人都会从服务器删除。此动作无法复原。

contacts-delete-contact-title = 要删除联系人吗？

contacts-delete-contact-body = “{ $name }”会从你的联系人中删除。此动作无法复原。

contacts-server-disconnected = 已中断与联系人服务器的连接

contacts-imported-removed = 已移除导入的联系人

contacts-contact-deleted = 已删除联系人

contacts-contacts-settings = 联系人设置

contacts-optional = 选填

contacts-pronouns = 代名词

contacts-grammatical-gender = 语法性别

contacts-gender-placeholder = 阴性、阳性、中性、通性…（选填）

contacts-grammatical-gender-is-one-of = 语法性别可为：有生性（animate）、通性（common）、阴性（feminine）、无生性（inanimate）、阳性（masculine）或中性（neuter）。

contacts-language = 语言

contacts-language-placeholder = en、de-CH…（选填）

contacts-contact-uris = 联系方式

contacts-social-profiles = 社区文件

contacts-birthplace = 出生地

contacts-place-of-death = 逝世地点

contacts-date-of-death = 逝世日期

contacts-address-book = 通讯录

contacts-all-address-books = 全部

contacts-duplicates = 重复项目
contacts-duplicates-title = 重复的联系人
contacts-duplicates-hint = 在所有通讯录中，依相同的电子邮件地址、电话号码或全名，找出重复保存的人。
contacts-find-duplicates = 寻找重复项目
contacts-no-duplicates = 没有重复保存的人。
contacts-duplicates-found = { $n ->
        [one] 有 1 人重复保存，会合并到最先显示的名片中。
       *[other] 有 { $n } 人重复保存，每人都会合并到最先显示的名片中。
    }
contacts-duplicates-close = 完成
contacts-merge = 合并
contacts-merge-all = 全部合并
contacts-merge-all-title = 要合并所有重复项目吗？
contacts-merge-all-body = { $n ->
        [one] 1 人的名片会合并为一张，其余名片会被删除。
       *[other] { $n } 人的名片会各自合并为一张，其余名片会被删除。
    }
contacts-merged = { $n ->
        [one] 已合并到 { $name }
       *[other] 已将 { $n } 张名片合并到 { $name }
    }
contacts-merged-all = { $n ->
        [one] 已合并 1 人的名片
       *[other] 已合并 { $n } 人的名片
    }

contacts-ldap-hint = 目录格式：ldaps://ldap.example.com/dc=example,dc=com（或使用 StartTLS 的 ldap://），或使用 ldap:///dc=example,dc=com 在 DNS 中寻找其服务器。可用 DN 或 user@domain 登录、使用 Kerberos 登录，或两者都不用，以未登录方式读取。

contacts-ldap-kept-offline = 保留在这部设备上的人员

contacts-ldap-kept-offline-hint = 目录中有地址的人员，供你输入时提供建议。其他人请以搜索寻找。

contacts-ldap-search-only = 仅搜索

contacts-ldap-people = { $n }

contacts-ldap-kerberos = 使用 Kerberos 登录

contacts-ldap-kerberos-hint = 适用于目录：使用这部设备的 Kerberos 票证（kinit 或 Windows 域名登录），而非密码。

contacts-ldap-live = 输入时实时查找

contacts-ldap-live-hint = 输入收件人时，除了保留在这部设备上的人员外，也向目录查找。

contacts-ldap-live-on = 输入时会向目录查找。

contacts-ldap-live-off = 输入时不再向目录查找。

contacts-ldap-signed-in-as = 已登录为 { $who }

contacts-ldap-signed-in-as-no-one = 目录将你视为匿名用户。

contacts-ldap-password = 目录密码

contacts-ldap-password-hint = 在目录中更改密码，所有使用它的地方都会受影响。

contacts-ldap-change-password = 更改密码

contacts-ldap-current-password = 当前密码

contacts-ldap-new-password = 新密码

contacts-ldap-new-password-again = 再次输入新密码

contacts-ldap-passwords-differ = 两次输入的新密码不一致。

contacts-ldap-password-changed = 密码已更改

contacts-ldap-password-not-saved = 密码已更改，但这部设备无法保存它。请记下来：退出 Picacho 后它就会忘记。{ $error }

contacts-ldap-password-not-saved-for = 无法为使用相同登录信息的 { $directory } 保存新密码。请记下来：退出 Picacho 后它就会忘记。{ $error }

contacts-ldap-password-chosen = 目录选择了另一个密码

contacts-ldap-password-chosen-hint = 这就是你现在的密码。它只在这里显示。

contacts-ldap-password-copy = 复制

contacts-ldap-password-done = 完成

crm-people = 联系人
crm-companies = 公司
crm-keep-in-touch = 保持联系
crm-keep-in-touch-due = 保持联系 · { $count } 位待联系
crm-cadence-7 = 每周
crm-cadence-14 = 每 2 周
crm-cadence-30 = 每月
crm-cadence-90 = 每 3 个月
crm-cadence-180 = 每 6 个月
crm-cadence-365 = 每年
crm-cadence-other = { $days ->
       *[other] 每 { $days } 天
    }
crm-off = 关闭
crm-never-written = 尚未发过邮件
crm-last-written = { $days ->
        [0] 今天发过邮件
        [1] 昨天发过邮件
       *[other] { $days } 天前发过邮件
    }
crm-due-today = 今天到期
crm-overdue = { $days ->
       *[other] 已逾期 { $days } 天
    }
crm-due-in = { $days ->
       *[other] { $days } 天后到期
    }
crm-snooze = 推迟一周
crm-done = 标记为已联系
crm-stop = 不再保持联系
crm-keep-in-touch-empty = 还没有人。请在联系人中选择联系频率。
crm-no-companies = 还没有公司。输入域名即可打开。
crm-open-domain = 打开 { $domain }
crm-people-count = { $count ->
       *[other] { $count } 人
    }
crm-everyone-at = { $domain } 的所有人
crm-all-companies = 所有公司
crm-conversations = 会话
crm-meetings = 会议
crm-company-no-people = 还没有人
crm-company-no-mail = 没有往来邮件
crm-company-no-attachments = 没有共享的附件
crm-company-no-meetings = 没有与他们的会议

contacts-export-vcard21 = 导出 vCard 2.1…

contacts-labels-hint = 在行首加标签来归类：work: …、home: …、cell: …，首选的用 pref: …

contacts-alt-names = 其他语言的名称

contacts-alt-name-placeholder = sv: Ana Ek

contacts-alt-name-invalid = 请在名称前写上语言代码，例如 sv: { $text }

contacts-role = 角色

contacts-sex = 性别

contacts-sex-placeholder = M、F、O、N 或 U；再加其自述（可选）

contacts-categories = 标签

contacts-category-placeholder = 标签

contacts-langs = 使用的语言

contacts-language-invalid = { $text } 不是语言代码，例如 en 或 de-CH。

contacts-tz = 时区

contacts-tz-placeholder = Europe/Stockholm 或 +01:00（可选）

contacts-geo = 位置

contacts-geo-placeholder = 59.33, 18.07（可选）

contacts-geo-invalid = 请按“纬度, 经度”的格式输入位置。

contacts-keys = 密钥和证书

contacts-key-placeholder = 密钥所在位置：https://…

contacts-key-openpgp = OpenPGP 密钥 { $id }

contacts-key-smime = S/MIME 证书 { $id }

contacts-key-other = 密钥

contacts-key-invalid = { $text } 既不是保存在这里的密钥，也不是地址。

contacts-cal-uris = 日历

contacts-fb-urls = 空闲和忙碌时间

contacts-cal-adr-uris = 邀请的发送位置

contacts-address-placeholder = https://…

contacts-invitations-placeholder = name@example.com

contacts-address-invalid = { $text } 不是地址。

contacts-expertise = 专长

contacts-expertise-placeholder = expert: 化学（beginner、average 或 expert）

contacts-hobbies = 爱好

contacts-hobby-placeholder = high: 帆船（high、medium 或 low）

contacts-interests = 兴趣

contacts-interest-placeholder = medium: 爵士乐（high、medium 或 low）

contacts-directories = 目录

contacts-logo = 标志

contacts-sound = 声音

contacts-media-placeholder = 其地址：https://…

contacts-embedded-image = 名片中保存的图片，{ $size } KB

contacts-embedded-sound = 名片中保存的声音，{ $size } KB

contacts-media-invalid = { $text } 既不是保存在这里的内容，也不是地址。

contacts-pgp = 通过 Proton 加密

contacts-pgp-encrypt = 加密发给对方的邮件

contacts-pgp-sign = 为发给对方的邮件签名

contacts-pgp-scheme = 格式

contacts-pgp-default = Proton 默认

contacts-pgp-always = 始终

contacts-pgp-never = 从不

contacts-pgp-mime = PGP/MIME

contacts-pgp-inline = 内联

contacts-pgp-pinned = 已为对方固定了一个公钥。

contacts-pgp-pins = 加密时会固定 Picacho 所持有的对方公钥。

contacts-pgp-for = 设置对象

contacts-pgp-all = 所有地址

contacts-pgp-mime-type = 发送格式

contacts-pgp-mime-type-caption = 用于发给对方但未签名也未加密的邮件。

contacts-pgp-plain = 纯文本

contacts-pgp-html = HTML

contacts-tuta-shares-lists = Tuta 与其他 Tuta 用户共享的是联系人列表，而不是你的联系人。

contacts-tuta-list-invitations = 与你共享的联系人列表

contacts-tuta-list-accepted = 已添加联系人列表。

contacts-write-the-servers-address = 请先输入服务器地址。

contacts-sign-in-with-browser = 通过浏览器登录
