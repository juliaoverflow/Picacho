# Picacho in Simplified Chinese: a community translation of locales/en/manage.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

## src/manage/applock.rs

manage-applock-a-passcode-needs-at-least-characters = 密码至少需要 { $min_passcode } 个字符。

manage-applock-a-passcode-cant-begin-or-end = 密码的开头或结尾不可以是空格。

## src/manage/archive.rs

manage-archive-the-export-was-stopped = 导出已停止。

manage-archive-mail-cant-be-imported-into-this = 无法将邮件导入此邮箱。请选择收件箱、归档或您的其中一个文件夹。

manage-archive-the-import-was-stopped = 导入已停止。

manage-archive-these-messages-are-already-in-this = 这些邮件已经在此账号中。

manage-archive-message-belongs-to-another-account = 邮件属于另一个账号

manage-archive-mail-cant-be-moved-into-this = 无法将邮件移到此邮箱。

manage-archive-exported = 已导出 { $count } 封邮件

manage-archive-imported = 已导入 { $count } 封邮件

manage-archive-moved-to = 已将 { $count } 封邮件移到 { $name }

manage-archive-and = { $notice }；{ $more }

manage-archive-skipped = { $count } 封邮件无法处理

manage-archive-marked-deleted = 文件中标示为已删除的 { $count } 封邮件已保留

## src/manage/avatar.rs

manage-avatar-this-image-could-not-be-read = 无法读取此图片。

## src/manage/backend.rs

manage-backend-the-server-didnt-allow-this-account = 服务器不允许此账号运行“{ $what }”：{ $why }

manage-backend-couldnt = 无法{ $what }

manage-backend-sign-in-to-proton-with-its = 请使用 Proton 自己的步骤登录。

manage-backend-choose-the-same-email-address-to = 请选择相同的电子邮件地址，以重新连接此邮箱。

manage-backend-enter-your-password-or-app-password = 请输入您的密码或应用程序密码。

manage-backend-this-sign-in-can-no-longer = 此登录已无法再重试。请重新登录。

manage-backend-the-server-didnt-say-which-address = 服务器没有说明是哪个地址登录的。请输入您的电子邮件地址后再试一次。

manage-backend-is-already-added = { $email } 已经添加过了。

manage-backend-sign-in-cancelled = 已取消登录。

manage-backend-microsoft-signed-you-in-but-outlooks = Microsoft 已让您登录，但 Outlook 的邮件服务器拒绝了 { $email }。Outlook.com 会对新账号关闭 IMAP：请前往 outlook.live.com，打开“设置”→“邮件”→“转发与 IMAP”，打开 IMAP 并保存，然后选择“重试”。如果您使用与 Outlook 地址不同的地址登录 Microsoft，请将 Outlook 地址设为您的主要别名。IMAP 已关闭的公司或学校账号，可以改用“使用 Microsoft Graph”来添加。

manage-backend-the-account-this-one-was-shared = 与此账号共用登录信息的账号已不存在。请移除此账号。

manage-backend-the-account-was-removed = 账号已移除。

manage-backend-already-sends-as = { $email } 已经以 { $address } 的身份发信。

manage-backend-enter-the-password-for-its-outgoing = 请输入其发件服务器的密码。

manage-backend-couldnt-sign-in-to = 无法登录 { $host }

manage-backend-remove-first-with-this-accounts-sign = 请先移除 { $accounts }：这些账号与此账号共用登录信息。

manage-backend-this-account-has-no-saved-password = 此账号没有保存的密码。请使用密码重新登录，以停止使用 Kerberos。

manage-backend-client-certificates-are-for-imap-pop3 = 用户端凭证适用于 IMAP、POP3、JMAP 和 Exchange 账号。

manage-backend-this-account-signs-in-as-sign = 此账号以 { $owner } 的身份登录：请在该处重新登录。

manage-backend-this-accounts-mail-is-not-encrypted = 此账号的邮件未加密。

manage-backend-this-message-is-encrypted-remove-this = 此邮件已加密。请移除此 Pinal 账号后重新添加，让 Picacho 取得您的加密密钥。

manage-backend-the-server-omitted-requested-headers-cached = 服务器漏掉了部分标头；这里的邮件已保留。请刷新以重试。

manage-backend-the-server-reset-this-mailboxs-message = 服务器重设了此邮箱的邮件识别信息。请刷新此邮箱。


manage-backend-duplicate-imap-header-response = 重复的 IMAP 标头回应

manage-backend-this-message-isnt-from-this-pop3 = 此邮件不是来自这个 POP3 账号。

manage-backend-this-message-is-no-longer-on = 此邮件已不在 POP3 服务器上。

manage-backend-a-download-failed = 下载失败。

manage-backend-the-original-message-is-not-available = 原始邮件无法脱机使用。

manage-backend-message-no-longer-exists-on-the = 邮件已不在服务器上

manage-backend-message-exceeds-the-download-limit = 邮件超过下载上限。

manage-backend-this-accounts-folders-arent-kept-on = 此账号的文件夹未保存在服务器上。

manage-backend-message-belongs-to-another-account = 邮件属于另一个账号

manage-backend-gmail-deletes-mail-for-good-only = Gmail 只会从垃圾箱和垃圾邮件中永久删除邮件。请先将邮件移到垃圾箱。

manage-backend-only-trash-and-spam-can-be = 只能清空垃圾箱和垃圾邮件。

manage-backend-the-pop3-server-didnt-confirm-deleting = POP3 服务器没有确认已删除下载的邮件；下次会再检查一次。

manage-backend-the-folder-is-no-longer-on = 文件夹“{ $folder }”已不在服务器上。

manage-backend-this-server-doesnt-allow-new-labels = 此服务器不允许在“{ $folder }”中添加标签。

manage-backend-could-not-download-messages-from-their = 无法从该邮箱下载邮件。请先刷新该邮箱。

manage-backend-this-sender-offers-no-way-to = 此发件人没有提供取消订阅的方式。

manage-backend-sends-only-as-its-aliases-settings = { $email } 只能以其别名发信（设置 → 转发）。请在“发件人”中选择一个别名。

manage-backend-autocrypt-reset-not-an-address = “{ $email }”不是电子邮件地址。

manage-backend-the-message-has-no-sender = 此邮件没有发件人。

manage-backend-the-server-didnt-say-where-it = 服务器没有说明邮件归档在哪里。

manage-backend-the-server-didnt-keep-the-uploaded = 服务器没有保留上传的草稿。

manage-backend-a-draft-on-the-server-is = 服务器上的一份草稿是以此设备没有的凭证加密的。

manage-backend-a-draft-on-the-server-couldnt = 服务器上的一份草稿无法解密。

manage-backend-a-draft-on-the-server-is-2 = 服务器上的一份草稿是以此设备没有的密钥加密的。

manage-backend-open-this-message-first = 请先打开此邮件

manage-backend-attachment-not-found = 找不到附件

manage-attachments-couldnt-read = 无法读取此附件的文字

manage-backend-the-folder-no-longer-exists-on = 文件夹“{ $name }”已不在服务器上。

manage-backend-the-account-it-was-shared-with = 与其共用的账号

manage-backend-make-folders = 创建文件夹

manage-backend-create = 创建“{ $label }”

manage-backend-rename-the-folder = 重命名文件夹

manage-backend-rename = 重命名“{ $label }”

manage-backend-delete-the-folder = 删除文件夹

manage-backend-delete = 删除“{ $label }”

manage-backend-delete-messages = 删除邮件

manage-backend-put-messages = 放入邮件

manage-backend-move-messages-out = 移出邮件

manage-backend-change-labels = 变更标签

manage-backend-change-messages = 变更邮件

manage-backend-remove-messages = 移除邮件

manage-backend-mark-messages-read = 将邮件标示为已读

manage-backend-star-messages = 为邮件加上星标

manage-backend-a-copy-wasnt-saved-in-sent = 副本未保存到已发送：{ $error }

manage-backend-a-copy-couldnt-be-saved-in = 暂时无法将副本保存到已发送（{ $error }）；Picacho 会在下次检查邮件时再试一次。

manage-backend-its-larger-than-the-server-keeps = 邮件大于服务器可保存的大小（{ $kb } KB）

manage-backend-it-was-encrypted-to-keys-found = 此邮件是以自动找到的 { $addresses } 的密钥加密的。请在“设置 → 加密”中，将其指纹与密钥拥有者比对。

manage-backend-it-may-bounce-at = 此邮件可能会被 { $domains } 退回：已要求全程加密，但该域名没有发布 MTA-STS 政策或 DANE 记录，服务器无从据此强制加密。

manage-backend-cant-request-delivery-receipts = { $host } 无法要求发送回条，因此未要求回条。

## src/manage/background.rs

manage-background-its-account-was-removed = 其账号已移除。

## src/manage/calendar_files.rs

manage-calendar-files-is-read-only = { $name } 为唯读。

manage-calendar-files-too-large = { $path } 太大，不可能是日历。

manage-calendar-files-no-events = 在该文件中找不到任何活动。

## src/manage/calendar.rs

manage-calendar-the-calendar-servers-password-is-missing = 缺少日历服务器的密码。请重新设置。

manage-calendar-no-calendar-server-is-set-up = 尚未设置日历服务器。

manage-calendar-this-jmap-server-doesnt-say-which = 此 JMAP 服务器没有说明要以您的哪个地址发送邀请，因此 Picacho 会继续以电子邮件发送邀请。

manage-calendar-this-calendar-server-doesnt-send-invitations = 此日历服务器不会自行发送邀请（不支持 calendar-auto-schedule），因此 Picacho 会继续以电子邮件发送邀请。

manage-calendar-only-jmap-accounts-keep-calendars-this = 只有 JMAP 账号会以这种方式保存日历。

manage-calendar-the-account-your-calendars-come-from = 您的日历所属的账号已移除。请重新设置日历。

manage-calendar-not-a-jmap-calendar = 不是 JMAP 日历。

manage-calendar-give-the-calendar-a-name = 请为日历命名。

manage-calendar-set-up-a-calendar-server-in = 请先在“设置 → 日历”中设置日历服务器。

manage-calendar-this-task-is-no-longer-on = 此工作已不在您的列表上。请重新读取。

manage-calendar-give-the-task-a-name = 请为工作命名。

manage-calendar-none-of-your-calendars-can-take = 您的日历都无法添加工作。

manage-calendar-this-jmap-server-doesnt-keep-tasks = 此 JMAP 服务器不保存工作。

manage-calendar-tasks = 工作

manage-calendar-add-someone-to-see-when-theyre = 添加对象，以查看对方何时有空。

manage-calendar-attach-files-to-events-on-a = 可在 CalDAV 日历的活动中附加文件。

manage-calendar-this-event-is-no-longer-in = 此活动已不在您的日历中。请重新读取。

manage-calendar-reminders-unreadable = 无法读取你其他设备共享的提醒。

manage-calendar-attachments-are-kept-on-caldav-calendars = 附件保存在 CalDAV 日历中。

manage-calendar-give-the-event-a-title = 请为活动命名。

manage-calendar-the-event-ends-before-it-starts = 活动的结束时间早于开始时间。

manage-calendar-none-of-your-calendars-can-take-2 = 您的日历都无法添加活动。

manage-calendar-this-message-has-no-invitation = 此邮件没有邀请。

manage-calendar-this-event-was-cancelled = 此活动已取消。

manage-calendar-this-invitation-doesnt-say-who-to = 此邀请没有说明要回复给谁。

manage-calendar-this-message-has-no-answer-to = 此邮件没有邀请的回复。

manage-calendar-this-message-isnt-an-answer-to = 此邮件不是邀请的回复。

manage-calendar-the-answer-doesnt-say-who-its = 此回复没有说明来自谁。

manage-calendar-this-answer-is-for-but-came = 此回复是给 { $email } 的，但来自 { $from }；尚未套用。

manage-calendar-the-event-this-answers-isnt-in = 此回复所针对的活动不在您的日历中。

manage-calendar-isnt-a-guest-of-this-event = { $email } 不是此活动的宾客。

manage-calendar-this-message-proposes-no-time = 此邮件没有提议任何时间。

manage-calendar-this-proposal-is-for-but-came = 此提议是给 { $guest } 的，但来自 { $from }。

manage-calendar-this-proposal-isnt-from-a-guest = 此提议来自 { $from }，但对方不是活动的宾客；尚未套用。

manage-calendar-the-event-this-proposal-is-for = 此提议所针对的活动不在您的日历中。

manage-calendar-the-proposal-doesnt-say-who-its = 此提议没有说明来自谁。

manage-calendar-this-update-is-from-not-the = 此更新来自 { $from }，而不是活动的主办人 { $email }；尚未套用。

manage-calendar-sender-isnt-vouched-for = { $from } 的域名不为此邮件背书（DMARC：{ $result }），因此它可能来自任何人。您的日历未变更。

manage-calendar-this-event-is-already-in-your-calendar = 此活动已经在您的日历中。

manage-calendar-this-update-would-replace-your-own = 此更新针对的是您自己的活动，而不是您受邀参加的活动；尚未套用。

manage-calendar-this-update-is-older-than-the = 此更新比您日历中的活动还旧；尚未套用。

manage-calendar-this-message-asks-for-no-event = 此邮件没有要求任何活动。

manage-calendar-the-event-they-ask-about-isnt = 对方询问的活动不在您的日历中。

manage-calendar-isnt-a-guest-of-this-event-2 = { $from } 不是此活动的宾客。

manage-calendar-this-message-adds-nothing = 此邮件没有添加任何内容。

manage-calendar-the-event-this-adds-to-isnt = 此添加内容所属的活动不在您的日历中；请向主办人索取该活动。

manage-calendar-this-addition-isnt-from-the-events = 此添加内容不是来自活动的主办人；尚未套用。

manage-calendar-this-cancellation-isnt-from-the-events = 此取消通知不是来自活动的主办人；尚未套用。

manage-calendar-this-event-is-no-longer-in-2 = 此活动已不在您的日历中。
manage-calendar-edits-that-calendar-is-no-longer-here = 该日历已不存在。请重新读取您的日历。
manage-calendar-edits-that-calendar-cant-take-events = 该日历无法添加活动。
manage-calendar-edits-this-is-the-only-calendar = 这是此活动所在的唯一日历。请改为删除该活动。

manage-calendar-only-the-organizer-sends-the-invitations = 只有主办人可以发送邀请。

manage-calendar-only-the-organizer-can-send-this = 只有主办人可以发送此活动的邀请。

manage-calendar-this-event-has-no-guests-to = 此活动没有可邀请的宾客。

manage-calendar-isnt-a-valid-address = “{ $to }”不是有效的地址。

manage-calendar-the-answer-was-sent-but-the = 回复已发送，但日历未变更：{ $error }

manage-calendar-guest-answered = { $answer ->
        [accepted] { $who } 已接受 { $event }。
        [declined] { $who } 已拒绝 { $event }。
        [tentative] { $who } 可能会参加 { $event }。
       *[other] { $who } 已回复 { $event }。
    }

manage-calendar-invited-you = { $who } 邀请您参加 { $event }。

manage-calendar-someone-invited-you = 有人邀请您参加 { $event }。

manage-calendar-was-cancelled = { $event } 已取消。

## src/manage/composing.rs

manage-composing-later-today = 今天稍后

manage-composing-tomorrow-morning = 明天早上

manage-composing-tomorrow-afternoon = 明天下午

manage-composing-monday-morning = 周一早上

manage-composing-this-evening = 今晚

manage-composing-tomorrow = 明天

manage-composing-this-weekend = 本周末

manage-composing-next-week = 下周

manage-composing-today-at = 今天 { $time }

manage-composing-tomorrow-at = 明天 { $time }

manage-composing-at = { $day } { $time }

manage-composing-later = 稍后

## src/manage/custom_headers.rs

manage-custom-headers-name-missing = 自订标头在冒号前需要有名称。

manage-custom-headers-name-invalid = “{ $name }”不是标头名称：请使用字母、数字和连字号，且不可有空格。

manage-custom-headers-name-not-x = “{ $name }”不是自订标头：自订标头必须以“X-”开头。

manage-custom-headers-name-reserved = “{ $name }”是 Picacho 自行设置的标头。

manage-custom-headers-name-twice = “{ $name }”出现了不只一次。

manage-custom-headers-value-control = “{ $name }”的值不可包含换行或定位字符。

manage-custom-headers-value-too-long = “{ $name }”的值超过 { $limit } 个字符。

manage-custom-headers-too-many = 一封邮件最多只能有 { $limit } 个自订标头。

manage-custom-headers-line-without-colon = “{ $line }”的标头名称与值之间需要有冒号。

## src/manage/connection.rs

manage-connection-this-connection-cant-send-messages-that = 此连接无法以该方式发送邮件。

manage-connection-the-server-cant-authorize-urls-no = 服务器无法授权 URL（不支持 URLAUTH）。

manage-connection-this-build-cant-read-the-servers = 此版本无法读取服务器的 URL 授权。

manage-connection-the-server-didnt-authorize-the-url = 服务器没有授权该 URL。

manage-connection-the-server-has-no-folder-and = 服务器没有“{ $label }”文件夹，也没有创建。

manage-connection-this-account-doesnt-have-permission-to = 此账号没有在“{ $label }”中运行“{ $what }”的权限（服务器给予的权限为“{ $rights }”，缺少“{ $missing }”）。请洽询邮箱的拥有者或管理员。

manage-connection-can-only-be-read-on-the = “{ $folder }”在服务器上只能读取，因此 Picacho 无法在该处运行“{ $what }”。可能是其他邮件应用程序或服务器设置占用了它。

manage-connection-other-messages-in-this-folder-are = 此文件夹中的其他邮件已标示为待删除，而此服务器无法只移除其中一部分（不支持 UIDPLUS）。请先在其他邮件应用程序中移除这些邮件或取消标示。

manage-connection-cached-message-identity-is-invalid-refresh = 缓存的邮件识别信息无效。请刷新此邮箱。

manage-connection-the-server-reset-this-mailboxs-message = 服务器重设了此邮箱的邮件识别信息。请先刷新，再打开或变更此邮件。

manage-connection-the-mailbox-is-full-the-servers = 邮箱已满：服务器的保存空间配额已用完。请删除或归档邮件以腾出空间。

manage-connection-remove-messages = 移除邮件

manage-connection-message-from-your-mail-server = 来自您邮件服务器的消息

## src/manage/contacts.rs

manage-contacts-the-contacts-servers-password-is-missing = 缺少联系人服务器的密码。请重新设置。

manage-contacts-only-jmap-accounts-keep-contacts-this = 只有 JMAP 账号会以这种方式保存联系人。

manage-contacts-the-account-your-contacts-come-from = 您的联系人所属的账号已移除。请重新设置联系人。

manage-contacts-give-the-address-book-a-name = 请为通讯录命名。

manage-contacts-set-up-a-contacts-server-in = 请先在“设置 → 联系人”中设置联系人服务器。

manage-contacts-no-contacts-server-is-set-up = 尚未设置联系人服务器。

manage-contacts-this-servers-contacts-are-all-read = 此服务器的联系人已经全部读取。

manage-contacts-google-directory-workspace-only = 只有 Google Workspace 账号才有可搜索的通信目录；个人 Google 账号的联系人已经全部读取。

manage-contacts-not-a-jmap-address-book = 不是 JMAP 通讯录。

manage-contacts-give-the-contact-a-name-or = 请为联系人提供姓名或电子邮件地址。

manage-contacts-isnt-a-valid-email-address = “{ $email }”不是有效的电子邮件地址。

manage-contacts-is-too-large-to-be-an = { $path } 太大，不可能是通讯录。

manage-contacts-no-contacts-were-found-in-that = 在该文件中找不到任何联系人。

manage-contacts-merge-choose-two-or-more = 请选择两位以上的联系人来合并。

## src/manage/crl_files.rs

manage-crl-files-that-isnt-a-certificate-revocation-list = 这不是凭证撤销列表（.crl 或 .pem）。

manage-crl-files-theres-no-such-revocation-list = 没有这份撤销列表。

manage-crl-files-its-issuers-certificate-isnt-here = { $who }：这里没有其签发者的凭证

manage-crl-files-revoked-s-certificate-has-been-revoked = 已撤销：{ $who } 的凭证已被撤销。

manage-crl-files-revocation-couldnt-be-checked = 无法检查撤销状态（{ $reasons }）。

manage-crl-files-not-revoked-checked-with-the-certificates = 未撤销：已向凭证的签发者查验。

manage-crl-files-no-revocation-published = 未检查 { $who } 的撤销状态：凭证注明其签发者不公布撤销信息。

## src/manage/crypto.rs

manage-crypto-these-key-settings-are-not-allowed = 不允许这些密钥设置。

manage-crypto-the-password-slot-has-no-key = 密码字段没有密钥设置。

manage-crypto-bad-salt = 盐值无效。

manage-crypto-check-the-recovery-key-it-has = 请检查复原密钥。它由 56 个字母和数字组成。

manage-crypto-a-mail-key-could-not-be = 无法读取邮件密钥。

manage-crypto-a-mail-keys-public-half-could = 无法读取邮件密钥的公开部分。

manage-crypto-a-mail-key-does-not-match = 邮件密钥与其公开密钥不相符。

manage-crypto-this-message-is-too-large-to = 此邮件太大，无法打开。

manage-crypto-this-mail-is-encrypted-enter-your = 此邮件已加密。请输入您的 Pinal 密码，以在此设备上阅读。

manage-crypto-that-does-not-unlock-your-mail = 这无法解锁您的邮件。如果您最近变更过 Pinal 密码，请使用先前的密码或复原密钥。

## src/manage/dav_accounts.rs

manage-dav-accounts-the-mail-account-your-calendars-or = 您的日历或联系人所使用的邮件账号已移除。请在“设置”中选择另一个账号。

manage-dav-accounts-this-accounts-provider-doesnt-offer-calendars = 此账号的服务提供者不向其他应用程序提供日历。

manage-dav-accounts-this-accounts-provider-doesnt-offer-contacts = 此账号的服务提供者不向其他应用程序提供联系人。

manage-dav-accounts-this-accounts-address-has-no-domain = 此账号的地址没有域名，无法据此寻找服务器。

## src/manage/detach.rs: Delete and Detach Attachment

manage-detach-this-message-has-no-attachments = 此邮件没有附件。
manage-detach-inside-a-language-version = 邮件某一语言版本中的文件无法移除。

manage-detach-message-changed = 邮件已更改。请重新打开邮件，再次选择文件。

manage-detach-saved-copy-differs = 保存的副本与附件不一致。

manage-saving-file-appeared = 选择“{ $path }”时它还不存在，现在已存在。请选择其他名称。

manage-saving-file-changed = “{ $path }”在你选择替换后已更改。请选择其他名称。

manage-detach-the-copy-wasnt-kept-whole = 不含附件的副本未能完整保存，因此未移除任何内容。

manage-detach-the-copy-is-left-beside = 已添加不含附件的副本，但它不完整。原邮件保留；请自行删除该副本。

manage-detach-copy-differs = 服务器上的副本与发送的内容不一致。

manage-detach-copy-not-found = 在服务器上找不到不含附件的副本，因此保留原邮件。

manage-detach-service-wouldnt-keep-it-whole = { $service } 无法在不含附件的情况下完整保存这封邮件，因此无法移除附件。

manage-detach-move-it-out-of-trash = 请先将这封邮件移出废纸篓，再移除附件。

manage-detach-drafts-attachments-are-changed-in-the = 草稿的附件要在撰写窗口中变更。请打开草稿以移除附件。

manage-detach-this-message-is-too-large-to = 此邮件太大（超过 200 MB），Picacho 无法在不含附件的情况下重写。

manage-detach-attachments-cant-be-removed-from-encrypted = 无法从已加密的邮件中移除附件：附件被封在加密内容中，若要取出，就必须让邮件保持解密状态。

manage-detach-choose-a-folder-for-several-attachments = 请选择一个文件夹，用来分离多个附件。

manage-detach-the-folder-isnt-there = 所选的文件夹已不存在。请选择另一个。

manage-detach-couldnt-save-nothing-was-removed = 无法保存“{ $name }”，因此未从邮件中移除任何内容。

manage-detach-remove-attachments = 移除附件

manage-detach-the-server-kept-the-original-message = 服务器保留了原始邮件，而不是不含附件的副本，因此未移除任何内容。

manage-detach-the-copy-without-attachments-was-added = 不含附件的副本已添加，但无法移除原始邮件：两者现在都在服务器上。请自行删除原始邮件。

manage-detach-this-message-isnt-from-this-account = 此邮件不是来自这个账号。请确认账号后重试。

## src/manage/extras.rs

manage-extras-the-sender-didnt-ask-for-a = 发件人没有要求读取回条。

manage-extras-the-read-receipts-address-isnt-valid = 读取回条的地址“{ $to }”无效。

manage-extras-message-belongs-to-another-account = 邮件属于另一个账号

manage-extras-this-account-has-no-domain = 此账号的地址没有域名。

manage-extras-this-message-is-too-large-to = 此邮件太大，无法整封转发。请以内嵌方式转发，并附上其附件。
manage-extras-this-message-couldnt-be-decrypted-to = 无法解密此邮件，因此无法将它当成新邮件来编辑。

manage-extras-this-mail-service-doesnt-offer-server = 此邮件服务不提供服务器筛选器（ManageSieve）。

manage-extras-this-server-runs-no-sieve-scripts = 此账号的筛选器不是 Sieve 脚本，因此无法手动编写。

manage-extras-only-imap-mailboxes-have-access-lists = 这里只有 IMAP 邮箱有访问列表。

manage-extras-this-server-doesnt-share-mailboxes-no = 此服务器不支持共用邮箱（不支持 ACL）。

## src/manage/mailbox_acl.rs

manage-mailbox-acl-name-someone = 请输入要共用对象的人员或群组名称。

manage-mailbox-acl-name-too-long = 该名称太长（最多 { $most } 个字符）。

manage-mailbox-acl-name-has-control-characters = 该名称含有无法发送给服务器的字符。

manage-mailbox-acl-not-a-server-folder = 此邮箱不是服务器上的文件夹，因此无法共用。

## src/manage/forwarding.rs

manage-forwarding-proton-aliases-use-the-accounts-sign-in = Proton 的别名（保存在 Proton Pass 的隐藏电子邮件别名）使用 Proton 账号本身的登录信息：不需要 API 密钥。

manage-forwarding-proton-address = Proton 地址
manage-forwarding-premium-address = 高级版地址

manage-forwarding-external-address = 外部地址

manage-forwarding-proton-aliases-need-a-proton-account = { $email } 并未直接登录 Proton，因此无法在此列出其 Proton 别名。

manage-forwarding-reading-the-aliass-activity-failed = 读取别名的活动失败

manage-forwarding-is-turned-off-at-turn-it = { $email } 在 { $label } 已关闭。请在“转发”设置中打开，或在“发件人”中选择其他地址。

manage-forwarding-is-not-an-email-address = { $alias } 不是电子邮件地址

manage-forwarding-is-not-an-email-address-2 = { $recipient } 不是电子邮件地址

manage-forwarding-mailboxes = 邮箱

manage-forwarding-recipients = 收件人

manage-forwarding-make-an-api-key-in-simplelogin = 请在 SimpleLogin 的“API Keys”中创建 API 密钥。

manage-forwarding-make-an-api-access-token-in = 请在 addy.io 的“Settings”→“API”中创建 API 访问权杖。

manage-forwarding-copy-the-api-key-from-the = 请从 Firefox Relay 设置页面底部复制 API 密钥。

manage-forwarding-your-domain = 你的域名

manage-forwarding-your-subdomain = 你的子域名

manage-forwarding-premium = 高级版

manage-forwarding-free = 免费版

manage-forwarding-random-words = 随机单字

manage-forwarding-random-characters = 随机字符

manage-forwarding-no-longer-exists-at = { $email } 在 { $service } 已不存在。

manage-forwarding-is-no-longer-an-alias-picacho = { $email } 已不再是 Picacho 可用来发信的别名。

## src/manage/jmap.rs

manage-jmap-this-account-has-no-folder = 此账号没有“{ $label }”文件夹。

manage-jmap-the-folder-no-longer-exists-on = 服务器上已不存在文件夹“{ $name }”。

manage-jmap-mail-cant-be-moved-to = 邮件无法移至“{ $label }”。

manage-jmap-only-jmap-accounts-are-shared-this = 只有 JMAP 账号能以这种方式共用。

manage-jmap-only-a-jmap-accounts-own-sign = 只有 JMAP 账号本身的登录才有与其共用的账号。

manage-jmap-this-shared-account-is-already-added = 已添加过这个共用账号。

manage-jmap-this-message-isnt-from-this-jmap = 这封邮件不是来自此 JMAP 账号。

manage-jmap-add-at-least-one-recipient = 请至少添加一位收件人。

manage-jmap-the-server-has-no-sending-identity = 服务器上没有 { $from } 的发件身份。请在你的邮件服务设置中添加。

manage-jmap-the-message-has-no-sender = 这封邮件没有发件人。

manage-jmap-the-message-went-to-its-other = 这封邮件已发送给其他收件人，但没有发送给 { $address }。

manage-jmap-only-jmap-servers-hold-messages-this = 只有 JMAP 服务器能以这种方式保存邮件。

manage-jmap-only-jmap-servers-keep-threads = 只有 JMAP 服务器会保存对话。

manage-jmap-only-jmap-servers-report-this = 只有 JMAP 服务器会回报这项信息。

manage-jmap-only-jmap-servers-keep-identities = 只有 JMAP 服务器会保存身份。

manage-jmap-this-message-has-no-conversation-on = 这封邮件在服务器上没有对话。

manage-jmap-only-jmap-accounts-copy-between-themselves = 只有 JMAP 账号之间能在服务器上互相复制。

manage-jmap-these-accounts-dont-share-a-sign = 这些账号不共用登录，因此服务器无法在它们之间复制。

manage-jmap-the-account-to-copy-from-isnt = 找不到要复制来源的账号。

manage-jmap-attachment-not-found = 找不到附件

manage-jmap-enter-a-folder-name-without = 请输入不含“/”的文件夹名称。

manage-jmap-only-jmap-folders-are-moved-this = 只有 JMAP 和 Tuta 文件夹能以这种方式移动。

manage-jmap-a-folder-cant-go-inside-itself = 文件夹无法移入它自己。

manage-jmap-you-may-not-make-folders-inside = 你不能在“{ $folder }”内置立文件夹。

manage-jmap-only-jmap-folders-are-subscribed-to = 只有 IMAP 和 JMAP 文件夹能以这种方式订阅。

manage-jmap-only-jmap-folders-are-listed-this = 只有 IMAP 和 JMAP 文件夹能以这种方式列出。

manage-jmap-this-jmap-server-has-no-server = 这个 JMAP 服务器没有服务器端筛选器，只有自动回复。

manage-jmap-this-jmap-server-doesnt-offer-server = 这个 JMAP 服务器不提供服务器端筛选器（JMAP for Sieve Scripts）。

## src/manage/large.rs

manage-large-invalid-download-folder = 下载文件夹无效

manage-large-this-message-is-larger-than-picacho = 这封邮件超过 Picacho 可完整下载的大小。

manage-large-message-no-longer-exists-on-the = 服务器上已不存在这封邮件

manage-large-this-attachment-is-larger-than-picacho = 这个附件超过 Picacho 可下载的大小（1 GB）。

manage-large-invalid-imap-section = IMAP 区段无效

manage-large-the-message-no-longer-exists-on = 服务器上已不存在这封邮件

manage-large-this-attachment-is-too-large = 这个附件太大。

manage-large-the-attachments-encoding-is-damaged = 附件的编码已损毁

## src/manage/local_ai/mod.rs

manage-local-ai-the-downloaded-model-isnt-the-published = 下载的模型与已发布的版本不符，因此未安装。

manage-local-ai-the-isnt-published-yet-and-isnt = { $model }尚未发布，且 { $path } 不存在，无法从该处安装（请使用 models/{ $id }/train.py 训练）

manage-local-ai-isnt-installed = { $label } 尚未安装。

manage-local-ai-the-model-has-no-threshold = 模型没有门槛值

manage-local-ai-couldnt-delete = 无法删除 { $path }

manage-local-ai-couldnt-delete-2 = 无法删除 { $dir }

manage-local-ai-the-model-wont-load = { $model }无法加载：该文件不是 Picacho 可运行的模型。请删除后重新下载。

## src/manage/local_ai/replies.rs

manage-local-ai-replies-the-reply-model-has-outputs-but = 回复模型有 { $classes } 个输出，但预期应有 { $count } 种回复

manage-local-ai-categories-the-model-has-outputs-but = 收件箱分类模型有 { $classes } 个输出，但预期应有 { $count } 个分类

## src/manage/local_ai/runtime.rs

manage-local-ai-runtime-couldnt-read = 无法读取 { $path }

manage-local-ai-runtime-not-a-picacho-model = 不是 Picacho 模型

manage-local-ai-runtime-the-models-dimensions-are-out-of = 模型的维度超出范围

manage-local-ai-runtime-the-model-file-is-incomplete = 模型文件不完整

manage-local-ai-runtime-the-model-has-invalid-weights = 模型的权重无效

manage-local-ai-runtime-not-a-picacho-tagger-model = 不是 Picacho 标记模型

## src/manage/model.rs

manage-model-enter-a-valid-email-address = 请输入有效的电子邮件地址。

manage-model-enter-a-name-without-line-breaks = 请输入不含换行的名称。

manage-model-enter-a-valid-reply-to-address = 请输入有效的 Reply-To 地址。

manage-model-enter-valid-automatic-cc-addresses = 请输入最多 20 个有效的自动副本地址，以逗号分隔。

manage-model-enter-valid-automatic-bcc-addresses = 请输入最多 20 个有效的自动密件副本地址，以逗号分隔。

manage-model-enter-a-valid-outgoing-server-hostname = 请输入有效的发件服务器主机名称。

manage-model-ports-must-be-between-1-and = 连接端口必须介于 1 到 65535 之间。

manage-model-enter-a-sign-in-name-without = 请输入不含换行的登录名称。

manage-model-enter-valid-incoming-and-smtp-server = 请输入有效的收件服务器与 SMTP 服务器主机名称。

manage-model-browser-sign-in-isnt-set-up = 此版本尚未为 { $label } 设置浏览器登录。

manage-model-oauth-is-available-for-pinal-mail = OAuth 适用于 Pinal Mail、Gmail、Outlook、JMAP 服务器，以及使用组织登录的 IMAP、POP3 和 Exchange 服务器。

manage-model-single-sign-on-needs-browser-sign = 单一登录需要使用浏览器登录。

manage-model-the-gmail-api-and-microsoft-graph = Gmail API 和 Microsoft Graph 仅适用于使用浏览器登录的 Gmail 和 Outlook 账号。

manage-model-single-sign-on-is-for-imap = 单一登录适用于 IMAP、POP3 和 Exchange Server 账号。

manage-model-enter-the-exchange-server-to-sign-in = 请输入要以组织身份登录的 Exchange 服务器：登录对象即为该服务器。

manage-model-choose-kerberos-or-single-sign-on = 请选择 Kerberos 或单一登录，不能两者并用。

manage-model-enter-the-sign-in-services-address = 请输入登录服务的地址（其签发者 URL）。

manage-model-the-sign-in-services-address-must = 登录服务的地址必须以 https:// 开头。

manage-model-the-sign-in-scopes-cant-contain = 登录范围不能包含换行。

manage-model-starttls-is-only-used-for-imap = STARTTLS 仅用于 IMAP 和 POP3。

manage-model-the-sign-in-name-cant-contain = 登录名称不能包含换行。

manage-model-kerberos-sign-in-is-for-imap = Kerberos 登录适用于 IMAP 和 POP3 账号。

manage-model-kerberos-sign-in-isnt-available-on = 手机和平板电脑无法使用 Kerberos 登录。

manage-model-basic-sign-in-is-for-exchange = 基本登录适用于以密码登录的 Exchange 账号。

manage-model-other = 其他

manage-model-api-token = API 权杖

manage-model-app-password = 应用程序密码

manage-model-app-password-2 = 应用程序密码

manage-model-app-specific-password = 应用程序专用密码

manage-model-bridge-password = Bridge 密码

manage-model-proton-password = Proton 密码

manage-model-password = 密码

manage-model-this-copy-of-picacho-was-built = 这份 Picacho 在建置时未包含 Google 登录，因此只能使用应用程序密码连接 Gmail。

manage-model-this-copy-of-picacho-was-built-2 = 这份 Picacho 在建置时未包含 Microsoft 登录，因此只能使用应用程序密码连接 Outlook。

manage-model-turn-on-2-step-verification-in = 请在你的 Google 账户中打开两步骤验证，然后创建应用程序密码并贴到这里。空格会被忽略。

manage-model-icloud-needs-an-app-specific-password = iCloud 需要使用在 Apple 账号中创建的应用程序专用密码。

manage-model-picacho-talks-to-fastmail-over-jmap = Picacho 透过 JMAP 与 Fastmail 连接。请创建具有邮件访问权限的 API 权杖（若要在此使用发信和筛选器，也需要这些权限），然后贴到这里。

manage-model-turn-on-imap-in-zoho-mail = 请在 Zoho Mail 设置中打开 IMAP，然后创建应用程序密码。

manage-model-open-proton-mail-bridge-choose-your = 打开 Proton Mail Bridge，选择你的账号并复制其邮箱密码。Bridge 必须保持运行，且其凭证必须受信任。

manage-model-picacho-signs-in-to-proton-directly = Picacho 会直接登录 Proton，不需要 Proton Mail Bridge。邮件会在这部设备上以你的密钥解密，密钥绝不会离开这部设备。

manage-model-turn-on-two-step-verification-in = 请在你的 Microsoft 账户中打开两步骤验证，然后创建应用程序密码并贴到这里。公司或学校账户必须经管理员允许才能使用。

manage-model-inbox = 收件箱

manage-model-starred = 已加星标

manage-model-sent = 已发送

manage-model-drafts = 草稿

manage-model-archive = 归档

manage-model-spam = 垃圾邮件

manage-model-trash = 垃圾箱

manage-model-folder = 文件夹

manage-model-all-mail = 所有邮件

## src/manage/openpgp.rs

manage-openpgp-the-openpgp-keyring-couldnt-be-read = 无法读取 OpenPGP 密钥圈。

manage-openpgp-paste-or-choose-an-armored-openpgp = 请粘贴或选择 ASCII 封装的 OpenPGP 密钥。

manage-openpgp-that-secret-key-couldnt-be-read = 无法读取该私密密钥。

manage-openpgp-that-keys-signatures-dont-check-out = 该密钥的签章验证未通过。

manage-openpgp-that-public-key-couldnt-be-read = 无法读取该公开密钥。

manage-openpgp-no-openpgp-keys-were-found-keys = 找不到 OpenPGP 密钥。密钥应以 -----BEGIN PGP PUBLIC KEY BLOCK----- 或 -----BEGIN PGP PRIVATE KEY BLOCK----- 开头。

manage-openpgp-no-usable-key-for-was-found = 找不到 { $email } 可用的密钥。

manage-openpgp-paste-the-whole-fingerprint = 请粘贴完整的指纹（{ $count } 个字符）；简短的密钥 ID 可能遭到伪造。

manage-openpgp-that-fingerprint-doesnt-match-this-key = 该指纹与此密钥不符。在查明原因之前请勿使用这把密钥：它可能不是对方的。

manage-openpgp-this-key-has-a-passphrase-enter = 这把密钥有密语。请输入密语以导入密钥。

manage-openpgp-the-passphrase-is-wrong = 密语不正确。

manage-openpgp-the-key-couldnt-be-unlocked = 无法解锁密钥。

manage-openpgp-a-subkey-couldnt-be-unlocked = 无法解锁子密钥。

manage-openpgp-theres-no-openpgp-key-of-yours = 没有你的 { $from } 可用的 OpenPGP 密钥。请在“设置 → 加密”中导入，或关闭“签章”。

manage-openpgp-v5-keys-dont-sign = 只有 GnuPG 能验证你的第 5 版密钥所作的签章。请关闭“签章”，或使用其他密钥。

manage-openpgp-v5-keys-arent-changed = Picacho 无法更改第 5 版密钥。请使用 GnuPG。

manage-openpgp-v5-keys-arent-published = 第 5 版密钥不会发布：除 GnuPG 外，很少有应用能读取。

manage-openpgp-key-version-unsupported = Picacho 无法读取第 { $version } 版密钥。

manage-openpgp-key-algorithm-unsupported = Picacho 无法使用此密钥：不支持 { $algorithm }。

manage-openpgp-your-key-doesnt-sign = 你的 OpenPGP 密钥 { $key } 不能用于签章。请在“设置 → 加密”中创建或导入另一个，或关闭“签章”。

manage-openpgp-theres-no-openpgp-key-for-import = 没有 { $addresses } 可用的 OpenPGP 密钥。请在“设置 → 加密”中导入对方的密钥，或关闭“加密”。

manage-openpgp-cant-be-encrypted = 无法加密：{ $reasons }。

manage-openpgp-your-key-cant-be-encrypted-to = 无法加密到你自己的 { $email } OpenPGP 密钥，因此你将无法阅读“已发送”中的副本。请在“设置 → 加密”中续期或创建另一个密钥，或关闭“加密”。

manage-openpgp-inline-pgp-sends-plain-text-only = 内嵌 PGP 只能发送纯文字。请关闭格式设置，或改用 PGP/MIME。

manage-openpgp-enter-the-address-the-key-is = 请输入此密钥所属的地址。

manage-openpgp-the-key-couldnt-be-made = 无法创建密钥。

manage-openpgp-this-isnt-an-autocrypt-setup-message = 这不是 Autocrypt 设置邮件。

manage-openpgp-enter-the-setup-codes-36-digits = 请输入设置码的 36 位数字。

manage-openpgp-the-setup-message-cant-be-read = 无法读取设置邮件。

manage-openpgp-that-setup-code-doesnt-open-it = 该设置码无法打开它。

manage-openpgp-warning-the-sender-inside-the-message = 警告：邮件内的发件人（{ $protected }）与显示的发件人（{ $outer }）不同，且没有任何签章可证明

manage-openpgp-not-signed = 未签章

manage-openpgp-files-not-signed = 警告：签章未涵盖这些文件，任何人都可能加入它们：{ $files }

manage-openpgp-files-not-encrypted = 警告：这些文件未与邮件一同加密，任何人都可能加入它们：{ $files }

manage-openpgp-an-unnamed-file = 未命名的文件

manage-openpgp-signed-by = 由 { $who } 签章

manage-openpgp-signed-by-who-isnt-the-sender = 由 { $who } 签章，但此人不是显示的发件人

manage-openpgp-signed-by-unconfirmed-key = 由 { $who } 签章，所用密钥只是随邮件而来，尚未经过验证

manage-openpgp-signed-by-a-key-you-havent = 已签章，所用密钥你尚未导入

manage-openpgp-the-signature-doesnt-match-the-message = 签章不符：邮件可能已被更改

## src/manage/openpgp/keys.rs

manage-openpgp-keys-the-revocation-couldnt-be-made = 无法创建撤销凭证。

manage-openpgp-keys-a-self-signature-on-the-key = 无法读取密钥上的自我签章。

manage-openpgp-keys-choose-a-time-between-a-second = 请选择介于密钥创建后一秒到 136 年之间的时间。

manage-openpgp-keys-the-key-couldnt-be-re-signed = 无法重新签署密钥。

manage-openpgp-keys-this-key-has-no-self-signature = 这把密钥没有可用来设置到期时间的自我签章。

manage-openpgp-keys-that-isnt-one-of-your-keys = 这不是你的密钥。

## src/manage/organize.rs

manage-organize-from = 发件人

manage-organize-to-or-cc = 收件人或副本

manage-organize-subject = 主旨

manage-organize-anywhere = 任何位置

manage-organize-mark-as-read = 标示为已读

manage-organize-star = 加上星标

manage-organize-archive = 归档

manage-organize-move-to-spam = 移至垃圾邮件

manage-organize-move-to-trash = 移至垃圾箱

manage-organize-move-to = 移至“{ $folder }”

manage-organize-label = 加上标签“{ $label }”

## src/manage/parcels/mod.rs

manage-parcels-order = 订单 { $order }

manage-parcels-ordered = 已下单

manage-parcels-shipped = 已出货

manage-parcels-in-transit = 运送中

manage-parcels-out-for-delivery = 配送中

manage-parcels-ready-for-pickup = 可取件

manage-parcels-delivered = 已送达

manage-parcels-delayed-or-a-problem = 延迟或发生问题

manage-parcels-returned = 已退回

manage-parcels-cancelled = 已取消

## src/manage/parcels/summary.rs

manage-parcels-summary-probably-delivered = 可能已送达

## src/manage/proton.rs

manage-proton-the-proton-account-its-aliases-come = 这些别名所属的 Proton 账号已不在 Picacho 中。

manage-proton-choose-one-of-the-accounts-folders = 请选择此账号的其中一个文件夹。

manage-proton-the-folder-no-longer-exists-at = Proton 上已不存在文件夹“{ $name }”。

manage-proton-enter-your-proton-password = 请输入你的 Proton 密码。

manage-proton-sign-in-cancelled = 登录已取消。

manage-proton-this-sign-in-has-ended-start = 这次登录已结束。请使用密码重新开始。

manage-proton-that-proton-account-doesnt-have-sign = 该 Proton 账号没有 { $email }。请登录它所属的账号。

manage-proton-is-already-added = 已添加过 { $email }。

manage-proton-this-message-isnt-from-proton = 这封邮件不是来自 Proton。

manage-proton-message-exceeds-the-download-limit = 邮件超过下载上限。

manage-proton-proton-doesnt-move-mail-to = Proton 不会将邮件移至“{ $label }”。

manage-proton-a-draft-at-proton-is-too = Proton 上有一份草稿太大，无法在此打开。

manage-proton-add-at-least-one-recipient = 请至少添加一位收件人。

## src/manage/remote_search.rs

manage-remote-search-pop3-servers-cant-search-only-mail = POP3 服务器无法搜索，只会搜索这部设备上的邮件。

manage-remote-search-drafts-are-searched-on-this-computer = 草稿会在这部设备上搜索。

manage-remote-search-type-something-to-search-for = 请输入要搜索的内容。

## src/manage/smime.rs

manage-smime-the-s-mime-certificates-couldnt-be = 无法读取 S/MIME 凭证。

manage-smime-that-isnt-a-pkcs-12-file = 这不是 PKCS#12 文件（.p12 或 .pfx）。

manage-smime-the-password-is-wrong-or-the = 密码不正确，或文件已损毁。

manage-smime-the-file-has-no-certificate = 文件中没有凭证。

manage-smime-the-file-has-no-private-key = 文件中没有私密密钥。

manage-smime-the-files-key-doesnt-belong-to = 文件中的密钥不属于其凭证。

manage-smime-the-certificate-names-no-email-address = 凭证中未指定电子邮件地址。

manage-smime-that-isnt-a-certificate-pem-crt = 这不是凭证（.pem、.crt 或 .cer）。

manage-smime-theres-no-s-mime-certificate-of = 没有你的 { $from } 可用的 S/MIME 凭证。请在“设置 → 加密”中导入，或关闭“签章”。

manage-smime-theres-no-s-mime-certificate-for = 没有 { $addresses } 可用的 S/MIME 凭证。对方需要先发送给你已签章的邮件，或者你可以在“设置 → 加密”中导入对方的凭证。

manage-smime-the-message-couldnt-be-encrypted-with = 无法使用 S/MIME 加密这封邮件。

manage-smime-a-revocation-lists-path-cant-be = 无法读取撤销列表的路径：{ $file }

manage-smime-isnt-a-revocation-list-pem = { $file } 不是撤销列表（PEM）。

manage-smime-the-signers-certificate-names-no-address = 签署者的凭证中未指定地址。

manage-smime-not-signed = 未签章

manage-smime-signed-by-s-mime = 由 { $who } 签章（S/MIME）

manage-smime-signed-by-s-mime-with-a = 由 { $who } 签章（S/MIME），所用凭证没有任何受信任的机构担保

manage-smime-signed-by-s-mime-weak-key = 由 { $who } 签章（S/MIME），所用密钥太短，无法信任

manage-smime-signed-by-s-mime-on-behalf = 由 { $who } 签章（S/MIME），代表所显示的发件人发送

manage-smime-signed-by-s-mime-on-behalf-untrusted = 由 { $who } 签章（S/MIME），代表所显示的发件人发送，所用凭证没有任何受信任的机构担保

manage-smime-signed-by-s-mime-who-isnt = 由 { $who } 签章（S/MIME），但此人不是显示的发件人

manage-smime-signed-by-s-mime-whose-certificate = 由 { $who } 签章（S/MIME），但其凭证已被撤销

manage-smime-signed-with-s-mime-by-a = 已使用 S/MIME 签章，所用凭证未包含在邮件中，因此无法验证

manage-smime-the-s-mime-signature-doesnt-match = S/MIME 签章不符：邮件可能已被更改

manage-smime-an-unknown-signer = 未知的签署者

## src/manage/smime/revocation.rs

manage-smime-revocation-isnt-a-valid-address = { $url } 不是有效的地址。

manage-smime-revocation-revocation-is-fetched-over-http-only = 撤销信息只能透过 HTTP 取得，不能使用 { $scheme }。

manage-smime-revocation-names-no-server = { $url } 未指定服务器。

manage-smime-revocation-is-on-a-local-network = { $url } 位于局域网络中。

manage-smime-revocation-the-revocation-servers-answer-is-too = 撤销服务器的回应太大。

manage-smime-revocation-answered = { $url } 回应了 { $status }。

manage-smime-revocation-couldnt-fetch = 无法取得 { $url }。

manage-smime-revocation-couldnt-ask = 无法询问 { $url }。

manage-smime-revocation-the-revocation-servers-answer-isnt-a = 撤销服务器的回应不是撤销列表。

manage-smime-revocation-its-certificate-names-no-revocation-list = 其凭证未指定撤销列表。

manage-smime-revocation-its-revocation-list-hasnt-been-fetched = 尚未取得其撤销列表。

manage-smime-revocation-no-revocation-list-could-be-fetched = 无法取得任何撤销列表。

manage-smime-revocation-gave-a-list-its-issuer-didnt = { $url } 提供的列表不是由其签发者签署，或已过期。

## 签发者签署的撤销列表无法说明该凭证是否已撤销的原因。{ $why } 为下列其中一种原因。
manage-smime-revocation-list-doesnt-apply = { $url } 提供的列表未涵盖此凭证：{ $why }

manage-smime-revocation-list-unreadable = 无法读取

manage-smime-revocation-list-indirect = 它是代表另一个机构签发的

manage-smime-revocation-list-delta = 它只列出自另一份列表以来的变更

manage-smime-revocation-list-unsupported = 它有 Picacho 无法理解的限制

manage-smime-revocation-list-for-other-certificates = 它适用于其他凭证

manage-smime-revocation-list-only-some-reasons = { $url } 提供的列表只列出因部分原因而撤销的凭证，其中没有此凭证。

manage-smime-revocation-list-after-it-ended = { $url } 提供的列表晚于此凭证的到期时间，可能已不再列出它。

manage-smime-revocation-the-request-couldnt-be-made = 无法发出请求

manage-smime-revocation-the-answer-isnt-an-ocsp-response = 回应不是 OCSP 回应

manage-smime-revocation-the-responder-couldnt-answer = 回应端无法回答

manage-smime-revocation-the-answer-is-incomplete = 回应不完整

manage-smime-revocation-the-answer-isnt-signed-by-the = 回应并非由该凭证的签发者签署

manage-smime-revocation-the-answer-isnt-about-this-certificate = 回应与此凭证无关

manage-smime-revocation-the-answer-is-out-of-date = 回应已过期

manage-smime-revocation-answer-after-it-ended = 凭证已到期，回应未涵盖那么早的时间

manage-smime-revocation-the-responder-doesnt-know-this-certificate = 回应端不认得此凭证

## src/manage/follow_up.rs

manage-follow-up-in-a-day = 一天后

manage-follow-up-in-days = { $count } 天后

manage-follow-up-in-a-week = 一周后

manage-follow-up-in-two-weeks = 两周后

manage-follow-up-tomorrow = 明天

manage-follow-up-no-message-id = 这封邮件没有 Message-ID，因此无法辨识对它的回复。

manage-follow-up-another-account = 邮件属于另一个账号

manage-follow-up-choose-a-time-in-the-future = 请选择未来的时间。

manage-follow-up-already-replied = { $sender } 已回复。

manage-follow-up-not-noted = 未为它设置提醒：{ $error }

## src/manage/snooze.rs

manage-snooze-snoozing-needs-mail-kept-on-the = 延后邮件需要将邮件保留在服务器上。

manage-snooze-choose-a-time-in-the-future = 请选择未来的时间。

manage-snooze-choose-messages-to-snooze = 请选择要延后的邮件。

manage-snooze-message-belongs-to-another-account = 邮件属于另一个账号

manage-snooze-this-message-has-no-message-id = 这封邮件没有 Message-ID，因此无法再找到它以唤醒。

manage-snooze-proton-didnt-keep-the-new-folder = Proton 没有保留新文件夹。
manage-snooze-the-server-didnt-keep-the-new = 服务器没有保留新的文件夹。

manage-snooze-create-the-folder = 创建“{ $label }”文件夹

manage-snooze-move-snoozed-mail-back = 将已延后的邮件移回

manage-status-waiting-for-your-browser = 正在等待浏览器…

manage-status-signed-in-finishing-up = 已登录，正在完成…

manage-status-connecting-to-your-mailbox = 正在连接到邮箱…

manage-status-finish-protons-check-in-the-window = 请在打开的窗口中完成 Proton 的验证…

manage-status-cannot-access-saved-credentials = 无法读取已保存的登录信息

manage-status-sign-in-needs-attention = 登录需要处理

manage-status-proton-didnt-register-this-device-for = Proton 未登录这部设备的推播通知

manage-status-checking-mail = 正在检查邮件

manage-status-downloading-messages = 正在下载邮件

manage-status-opening-a-message = 正在打开邮件

manage-status-updating-messages = 正在更新邮件

manage-status-sending-mail = 正在发送邮件

manage-status-push-notifications = 推播通知

manage-status-this-mailbox-gets-no-new-mail = 在 Proton 接受这部设备之前，这个邮箱不会收到新邮件通知：打开推播通知时，检查邮件不会提示有新邮件。请选择“重试”，或关闭推播通知，让检查邮件时再次提示新邮件。

manage-status-your-draft-has-been-kept-check = 草稿已保留。请检查登录、收件人与发件服务器，然后再次发送。

manage-status-the-server-is-limiting-how-much = 服务器正在限制这个账号的下载量，就像 Gmail 在大量使用后那样。检查与下载会暂停并自动恢复；这里的邮件和打开邮件不受影响。

manage-status-allow-picacho-to-access-your-system = 请允许 Picacho 使用系统钥匙圈，然后选择“重试”。如果已保存的登录信息遗失，请重新登录。这个邮箱的检查已暂停。

manage-status-the-server-could-not-accept-your = 服务器拒绝了您的登录。请重新登录，或更新应用程序密码。这个邮箱的检查已暂停。

manage-status-check-your-connection-and-server-settings = 请检查网络连接与服务器设置，然后再试一次。这里的邮件仍可阅读，检查会依这个邮箱的调度继续。

manage-status-todays-background-download-allowance = 这个账号今天的背景下载额度已用完，将于 { $local } 恢复

manage-status-the-server-is-limiting-this-account = 服务器正在限制这个账号，背景同步将于 { $local } 恢复

manage-store-couldnt-copy-the-local-database = 无法复制本机数据库

manage-store-couldnt-replace-the-local-database = 无法取代本机数据库

manage-store-couldnt-open-the-local-database-again = 无法重新打开本机数据库

manage-sealed-files-couldnt-encrypt-a-file = 无法加密草稿的文件。

manage-sealed-files-an-encrypted-file-is-damaged = 草稿的加密文件已损毁，无法读取。

manage-sealed-files-this-file-is-encrypted-with-a-key = 这份草稿的文件是以本机数据库的密钥加密，而该密钥已不存在。

manage-sealed-files-some-files-couldnt-follow = { $count ->
        [one] 有 1 个草稿文件
       *[other] 有 { $count } 个草稿文件
    }无法依本机数据库的加密设置转换。Picacho 会保留所需的密钥并再次尝试。

manage-sealed-files-couldnt-keep-track = 无法记录草稿文件的转换进度

manage-store-the-server-did-not-supply-a = 服务器未提供有效的 UIDVALIDITY

manage-store-invalid-mailbox-snapshot = 无效的邮箱快照

manage-store-couldnt-compact-the-mail-cache = 无法压缩邮件缓存

manage-store-invalid-mailbox-update = 无效的邮箱更新

manage-store-couldnt-save-this-setting = 无法保存这项设置：{ $why }

manage-store-couldnt-save-this-setting-the-cache = 无法保存这项设置：缓存持续忙碌中

manage-store-a-saved-message-source-is-damaged = 已保存的邮件源文件已损毁

manage-store-a-saved-message-source-is-damaged-2 = 已保存的邮件源文件已损毁：解压缩后超过 { $limit } 字节

manage-store-cannot-access-the-system-keychain = 无法访问系统钥匙圈

manage-store-cannot-access-the-system-keychain-2 = 无法访问系统钥匙圈：{ $error }

manage-store-the-keychain-entry-is-missing-locked = 钥匙圈项目遗失、已锁定，或访问遭拒

manage-store-saved-credentials-could-not-be-read = 无法读取已保存的登录信息

manage-store-a-part-of-a-keychain-entry = 钥匙圈项目的一部分遗失

manage-store-the-keychain-entry-is-locked-or = 钥匙圈项目已锁定，或访问遭拒

manage-store-could-not-securely-save-to-the = 无法保存到系统钥匙圈

manage-store-could-not-remove-a-keychain-entry = 无法移除钥匙圈项目

manage-store-could-not-securely-save-credentials-to = 无法将登录信息保存到系统钥匙圈

manage-subscriptions-the-senders-request-to-unsubscribe-couldnt = 无法验证发件人的取消订阅要求。

manage-subscriptions-the-senders-unsubscribe-address-isnt-valid = 发件人的取消订阅地址无效。

manage-subscriptions-the-senders-unsubscribe-address-is-on = 发件人的取消订阅地址位于局域网络。

manage-subscriptions-the-senders-redirect-had-no-address = 发件人的重新导向没有地址。

manage-subscriptions-the-sender-redirected-the-request-to = 发件人将要求重新导向到非 HTTPS 的地址。

manage-subscriptions-the-sender-redirected-the-request-to-2 = 发件人将要求重新导向到局域网络上的地址。

manage-subscriptions-the-sender-refused-the-request = 发件人拒绝了要求（{ $status }）。

manage-subscriptions-the-sender-redirected-the-request-too = 发件人将要求重新导向的次数过多。

manage-summarize-turn-on-first = 请先打开摘要。

manage-summarize-stopped = 摘要已停止。

manage-summarize-unavailable = 这部设备上没有任何功能能以您的语言摘要邮件。

manage-summarize-download-first = 请先下载摘要模型（设置 → 本机 AI → 摘要）。

manage-summarize-empty = { $service } 没有为这封邮件写出任何内容。

manage-summarize-system-failed = { $service } 无法摘要这封邮件。

manage-summarize-system-refused = { $service } 拒绝摘要这封邮件。

manage-summarize-too-long = 这封邮件对 { $service } 而言太长。

manage-summarize-system-language = { $service } 不支持以您的语言撰写。

manage-summarize-system-unavailable = { $service } 尚未就绪，请稍后再试。

manage-summarize-system-busy = { $service } 忙碌中，请稍后再试。

manage-undo-only-moves-of-this-accounts-mail = 只有这个账号邮件的移动可以复原。

manage-undo-move-messages-back = 将邮件移回

manage-vault-couldnt-move-the-unreadable-database-aside = 无法移开无法读取的数据库

manage-vault-couldnt-read-the-local-database = 无法读取本机数据库

manage-vault-couldnt-read-which-keychain-entry-has = 无法读取哪个钥匙圈项目存有数据库密钥

manage-vault-picachos-local-database-is-encrypted-and = Picacho 的本机数据库已加密，而系统钥匙圈没有提供密钥。请解锁钥匙圈，或允许 Picacho 使用，然后再试一次。

manage-vault-couldnt-save-the-database-key-in = 无法将数据库密钥保存到系统钥匙圈

manage-vault-the-system-keychain-didnt-keep-the = 系统钥匙圈没有保留数据库密钥，因此数据库未加密。

manage-vault-picachos-local-database-is-encrypted-but = Picacho 的本机数据库已加密，但系统钥匙圈中没有它的密钥。如果钥匙圈已重设，或这个文件夹来自其他电脑或账号，就无法读取数据库。

manage-vault-picachos-local-database-couldnt-be-decrypted = 无法以系统钥匙圈中的密钥解密 Picacho 的本机数据库。

manage-watch-protons-events-failed = Proton 的事件失败

manage-watch-jmaps-events-failed = JMAP 的事件失败

manage-watch-idle-failed = IDLE 失败

manage-widgets-details-hidden = 详细数据已隐藏

manage-widgets-account-number = 账号 { $number }

manage-widgets-workspace-number = 工作区 { $number }

manage-widgets-event = 活动

manage-widgets-package = 包裹

manage-widgets-refund = 退款

manage-widgets-purchase = 购买

manage-widgets-trip = 行程

manage-widgets-no-title = （无标题）

manage-widgets-picacho-open-to-sign-in = Picacho — 打开以登录

manage-widgets-picacho-all-caught-up = Picacho — 已全部读完

manage-widgets-picacho-unread-messages = Picacho — { $count ->
        [one] { $count } 封未读邮件
       *[other] { $count } 封未读邮件
    }

manage-widgets-unknown = （未知）

manage-widgets-no-subject = （无主旨）

manage-widgets-upcoming = 即将到来：

manage-widgets-workspace = 工作区：{ $name }

manage-gmail-this-message-isnt-from-this-gmail = 这封邮件不是来自这个账号。

manage-gmail-gmail-doesnt-move-mail-to = 这里无法将邮件移到 { $label }。

manage-gmail-a-draft-at-gmail-is-too-large = 服务器上的草稿太大，无法在这里打开。

manage-connection-this-isnt-available-for-accounts = 使用 { $service } 自家 API 而非 IMAP 的 { $service } 账号无法使用此功能。

manage-api-filters-cant-do-this = { $service } 的筛选器无法运行此操作：{ $what }。

manage-calendar-exchange-always-sends-invitations = 对于有宾客的活动，Exchange 一律会自行发送邀请。

manage-calendar-not-an-exchange-calendar = 不是 Exchange 日历。

manage-calendar-only-accounts-that-use-microsoft = 只有使用 Microsoft Graph 的 Outlook 账号才会在这里保存 Exchange 日历。

manage-contacts-only-accounts-that-use-microsoft = 只有使用 Microsoft Graph 的 Outlook 账号才会在这里保存 Exchange 联系人。

manage-contacts-exchange-contacts-have-one-address-book = Exchange 联系人在这里保存于同一本通讯录。

manage-contacts-contacts = 联系人

manage-contacts-on-this-computer = 在这部设备上

manage-backend-it-went-as-inline-pgp = 这封邮件已以内嵌 PGP 发送，每个文件各自受到保护：Microsoft 365 无法整份接收这么大的已签章或已加密邮件。

manage-model-the-exchange-address-must-start-with = Exchange（EWS）地址必须以 https:// 开头。

manage-calendar-only-exchange-accounts = 只有 Exchange 账号才会以这种方式在这里保存日历与联系人。

manage-calendar-not-a-google-calendar = 那不是您的 Google 日历之一。

manage-calendar-not-a-proton-calendar = 那不是您的 Proton 日历之一。

manage-calendar-only-google-accounts = 只有以 Google 登录的 Google 账号才会以这种方式在这里保存日历与联系人。

manage-calendar-only-proton-accounts = 只有未透过 Bridge 登录的 Proton 账号才会以这种方式在这里保存日历与联系人。

manage-calendar-proton-calendar-doesnt-send-invitations = Proton 的服务器不会发送邀请：Picacho 会以日历的地址发送邀请电子邮件，就像 Proton 自己的应用程序一样。

manage-calendar-proton-keeps-the-series-answer = 你的 Proton 日历中没有这次重复；主办人收到的是你发送的回复。

manage-calendar-subscribed-calendars-are-read-only = 订阅的日历为唯读：其中的活动属于发布者。

manage-calendar-this-calendar-cant-say-when-people = 这个日历无法显示他人何时有空。

manage-calendar-this-calendar-is-no-longer-on = 这个日历已不存在，请重新读取您的日历。

manage-pim-sources-couldnt-read = 无法读取 { $source }

manage-organize-text = 文字

manage-organize-header = 标头

manage-organize-mailing-list = 邮件列表

manage-organize-size-kb = 大小（KB）

manage-organize-attachments = 附件

manage-organize-category = 类别

manage-organize-op-contains = 包含

manage-organize-op-is = 为

manage-organize-op-starts-with = 开头为

manage-organize-op-ends-with = 结尾为

manage-organize-op-matches-pattern = 符合模式

manage-organize-op-over = 大于

manage-organize-op-under = 小于

manage-organize-condition = { $field }{ $op }“{ $value }”

manage-organize-condition-not = 不是 { $field }{ $op }“{ $value }”

manage-organize-has-attachments = 有附件

manage-organize-has-no-attachments = 没有附件

manage-organize-and = 且

manage-organize-or = 或

manage-organize-rule = 当 { $conditions } → { $actions }

manage-organize-dont-notify = 不通知

manage-organize-each-condition-needs-a-value = 请输入条件要寻找的内容

manage-organize-name-the-header = 请输入条件要检查的标头名称，例如 X-Mailer

manage-organize-enter-a-size-in-kilobytes = 请输入以 KB 为单位的大小，例如 500

manage-organize-choose-a-category = 请选择类别

manage-organize-the-pattern-isnt-valid = 这个模式不是有效的规则表达式

manage-organize-name-the-folder-or-label = 请输入文件夹或标签的名称

manage-organize-add-a-condition = 请为规则加入条件

manage-organize-add-an-action = 请为规则加入动作

manage-organize-a-rule-moves-mail-once = 一条规则只能将邮件移到一个位置

manage-organize-forward-to = 转发给 { $to }

manage-organize-redirect-to = 重新导向给 { $to }

manage-organize-auto-reply = 以“{ $template }”回复

manage-organize-copy-to = 复制到“{ $folder }”

manage-organize-delete-forever = 永久删除

manage-organize-play-sound = 播放“{ $sound }”

manage-organize-run-command = 运行“{ $command }”

manage-organize-choose-a-template = 请选择用来回复的范本

manage-organize-commands-arent-run-here = 规则无法在这部设备上运行命令

manage-organize-the-command-isnt-valid = 命令不完整：请检查引号

manage-organize-type-valid-addresses = 请输入要发送的地址，以逗号分隔

manage-organize-too-many-addresses = 一条规则最多只能发送给 10 个地址

manage-organize-not-after-sending = 发送后，规则无法回复、使用垃圾邮件或不通知，也无法查看类别

manage-organize-rule-sent = 发送后，当 { $conditions } → { $actions }

manage-composing-image-size-actual = 实际大小

manage-composing-image-size-large = 大（2048 px）

manage-composing-image-size-medium = 中（1280 px）

manage-composing-image-size-small = 小（640 px）

manage-merge-too-many-rows = 试算表的列数超过 { $max }。

manage-merge-the-file-is-empty = 文件是空的。

manage-merge-no-rows-below-the-headings = 文件的标题列下方没有任何数据列。

manage-merge-too-large = 文件太大，无法进行合并邮件。

manage-outgoing-cloud-couldnt-share = 无法将 { $name } 以链接分享

manage-outgoing-cloud-full = 云存储空间已满。

manage-outgoing-cloud-no-link = 云存储空间没有提供文件的链接。

manage-outgoing-cloud-not-set-up = 尚未设置云存储空间。

manage-outgoing-cloud-server-answered = 云存储空间回应了错误 { $status }。

manage-outgoing-cloud-sign-in-failed = 云存储空间不接受这组用户名与密码。

manage-outgoing-cloud-the-address-isnt-valid = 云存储空间的地址无效。

manage-backend-shared-as-links = { $count ->
        [one] { $names } 已以链接分享。
       *[other] { $names } 已以链接分享。
    }

manage-outgoing-cloud-server-said = 云存储空间表示：{ $message }

manage-outgoing-cloud-sign-in-again = 保存空间不接受账号的登录：请在“设置 → 撰写 → 大型附件”中重新连接。

manage-outgoing-cloud-account-gone = 大型附件所要上传的保存空间所属账号已被移除。请在“设置 → 撰写”中选择其他账号。

manage-outgoing-cloud-not-this-account = 这个账号无法以那种方式分享文件。

manage-merge-interrupted = Picacho 在发送时停止了，这封邮件可能没有发送

manage-system-search-isnt-allowed = 当邮件隐藏于 Picacho 之外，或本机数据库已加密时，邮件无法送入系统搜索。

manage-system-search-stopped = 将邮件加入系统搜索的作业意外停止，稍后会再次尝试。

manage-system-search-no-subject = （无主旨）

manage-system-search-no-folder = 没有供 Windows Search 文件使用的文件夹。

manage-system-search-windows-search-off = 这部设备上的 Windows Search 未运行，因此暂时无法从中找到这些邮件。请打开 Windows Search 服务，或在“索引选项”中加入“{ $path }”。

manage-system-search-windows-search-denied = Windows Search 不允许 Picacho 加入它的文件夹。请在“索引选项”中加入“{ $path }”。

manage-system-search-windows-search-failed = Windows Search 无法加入 Picacho 的文件夹（{ $e }）。请在“索引选项”中加入“{ $path }”。

manage-system-search-couldnt-make-folder = 无法创建文件夹“{ $path }”

manage-system-search-couldnt-remove-folder = 无法移除文件夹“{ $path }”

manage-system-search-spotlight-unavailable = Picacho 在这里无法使用 Spotlight。请从应用程序套件打开 Picacho。

manage-system-search-spotlight-said = Spotlight 表示：{ $e }

manage-system-search-spotlight-didnt-answer = Spotlight 没有回应。

manage-system-search-android-said = Android 的搜索表示：{ $e }

manage-system-search-android-didnt-answer = Android 的搜索没有回应。

manage-system-search-android-full = { $count ->
        [one] Android 的搜索容不下 1 封邮件，最新的邮件会保留。
       *[other] Android 的搜索容不下 { $count } 封邮件，最新的邮件会保留。
    }

manage-system-search-from-on = { $from } · { $date }

manage-system-search-no-session-bus = 桌面的搜索无法连到 Picacho：{ $e }

manage-connection-this-folder-is-kept-on = 这个文件夹保存在另一部服务器（{ $host }）上。
manage-jmap-push-no-such-account = 没有可供推播使用的这个 JMAP 账号。

manage-unified-push-description = Picacho 的新邮件
manage-extras-this-server-keeps-no-folder-notes = 这部服务器不保存文件夹备注。
manage-extras-this-server-doesnt-run-filters-for = 这部服务器不对文件夹运行筛选器。
manage-extras-this-server-cant-keep-searches = 这部服务器无法保存搜索。
manage-extras-this-server-cant-send-decoded-parts = 这部服务器无法依地址发送已解码的部分。
manage-extras-relayed-mail-goes-to-an-imap = 转送的邮件会送到 IMAP 账号的收件箱。
manage-calendar-only-caldav-servers-keep-working-hours = 只有 CalDAV 日历服务器才会在这里保存工作时间。
manage-calendar-this-calendar-isnt-shared-from-here = 这个日历无法从这里分享：只有您自己的 CalDAV、JMAP、Google、Microsoft 365 与 Exchange 日历可以。
manage-calendar-not-someone-to-share-with = 那不是可分享的对象。
manage-contacts-these-address-books-arent-shared-from-here = 这些通讯录无法从这里分享：只有 CardDAV、JMAP、Exchange 与 Google Workspace 的通讯录可以。
manage-contacts-microsoft-365-doesnt-share-address-books = Microsoft 365 不允许应用程序分享通讯录，请在 Outlook 中分享。
manage-pim-sharing-thats-too-long-to-search-for = 内容太长，无法搜索。
manage-pim-sharing-google-delegates-contacts-whole = Google 只以读取与写入的方式分享联系人：委派者可读取并变更全部联系人。
manage-pim-sharing-not-an-exchange-address-book = 那不是这个邮箱的通讯录之一。

manage-contacts-a-directory-is-read-only = 目录为唯读：无法在这里创建、重命名或删除其中的通讯录。

manage-contacts-directory = 目录

manage-contacts-no-directory-is-set-up = 尚未为这些联系人设置目录。

manage-redirect-type-valid-addresses = 请输入要重新导向的地址，以逗号分隔

manage-redirect-isnt-a-valid-address = “{ $address }”不是有效的地址

manage-redirect-too-many-addresses = 一封邮件最多只能重新导向到 { $count } 个地址

manage-redirect-not-a-message = 无法读取这封邮件的源文件，因此无法重新导向

manage-redirect-cant-redirect-a-draft = 草稿无法重新导向：请打开后直接发送

manage-offline-the-folder-got-new-mail = { $folder } 在脱机删除后收到了邮件，因此未删除

manage-offline-too-many-changes-are-waiting = 有太多脱机所做的变更正在等待连接：请先连接以发出这些变更

manage-offline-making-the-folder = 正在创建文件夹 { $folder }

manage-offline-renaming-the-folder = 正在将文件夹 { $folder } 重命名为 { $name }

manage-offline-moving-the-folder = 正在移动文件夹 { $folder }

manage-offline-subscribing-to-the-folder = { $subscribed ->
        [yes] 正在订阅文件夹 { $folder }
       *[other] 正在取消订阅文件夹 { $folder }
    }

manage-offline-deleting-the-folder = 正在删除文件夹 { $folder }

manage-offline-deleting-messages = { $count ->
        [one] 正在永久删除 1 封邮件
       *[other] 正在永久删除 { $count } 封邮件
    }

manage-offline-saving-the-filters = 正在保存筛选器

manage-offline-saving = { $kind ->
        [task] 正在保存工作 { $title }
        [event] 正在保存活动 { $title }
       *[other] 正在保存联系人 { $title }
    }

manage-offline-deleting = { $kind ->
        [task] 正在删除工作 { $title }
        [event] 正在删除活动 { $title }
       *[other] 正在删除联系人 { $title }
    }

manage-offline-couldnt = { $what }（脱机运行）失败：{ $error }

manage-offline-a-change-made-offline-wasnt-made = 脱机所做的变更未能完成

manage-offline-this-change-isnt-for-this-account = 无法在这里进行这项变更

manage-offline-the-server-is-another-now = 这项变更是针对另一部服务器进行的，而非目前设置的服务器

manage-cloud-file-changed = 文件在上传期间发生了变更。

manage-cloud-clock-wrong = 由于这部设备的时钟不正确，保存空间拒绝了要求。

manage-cloud-too-many-requests = 保存空间收到的要求过多，请几分钟后再试。

manage-cloud-s3-needs-bucket = 请输入保存贮体的名称。

manage-cloud-s3-bucket-isnt-valid = 保存贮体的名称无效。

manage-cloud-s3-region-isnt-valid = 区域无效：区域由字母、数字与连字号组成，例如 eu-west-1。

manage-cloud-s3-key-refused = 保存空间不接受这组访问密钥 ID 与私密访问密钥。

manage-cloud-s3-access-denied = 这组访问密钥不允许将文件放入此保存贮体。

manage-cloud-s3-no-bucket = 那里没有名为 { $bucket } 的保存贮体。

manage-cloud-s3-wrong-region = 保存贮体位于另一个区域：请在“设置 → 撰写”中设置它的区域。

manage-cloud-s3-wrong-region-named = 保存贮体位于 { $region } 区域：请在“设置 → 撰写”中设置。

manage-cloud-s3-no-upload = 保存空间不接受大型文件的上传。

manage-cloud-dropbox-no-token = Dropbox 没有授予 Picacho 访问权。

manage-cloud-dropbox-connect-again = Dropbox 已不再授予 Picacho 访问权：请在“设置 → 撰写 → 大型附件”中重新连接。

manage-cloud-icloud-only-on-apple = iCloud Drive 只能在 Mac、iPhone 或 iPad 上使用。

manage-cloud-icloud-not-available-ios = iCloud Drive 无法使用：请登录 iCloud，并在“设置”中打开 iCloud Drive。

manage-cloud-icloud-not-entitled = 这个版本的 Picacho 未使用其 iCloud 容器签署，因此无法使用 iCloud Drive。

manage-cloud-icloud-not-available = iCloud Drive 无法使用：请登录 iCloud，并在“系统设置”中打开 iCloud Drive。

manage-cloud-icloud-upload-failed = iCloud 无法上传文件：{ $reason }

manage-cloud-icloud-upload-slow = iCloud 上传文件的时间过长。

manage-cloud-icloud-no-link = iCloud 没有创建文件的链接：{ $reason }

manage-cloud-proton-drive-upload-failed = Proton Drive 没有接受这个文件

# src/manage/vault_keys.rs: the database key wrapped by security keys.

manage-vault-keys-the-local-database-is-locked-with = Picacho 的本机数据库已用安全密钥锁定。请插入为其设置的密钥并触碰它。

manage-vault-keys-the-keychain-kept-its-copy = 系统钥匙圈仍保留着数据库密钥的副本，因此它尚未仅由安全密钥保护。请重试。

manage-vault-keys-the-file-is-damaged = 由你的安全密钥保护的数据库密钥文件（mail.sqlite3.securitykeys）已损坏。

manage-vault-keys-at-most = 最多可以设置 { $most } 个安全密钥。

manage-vault-keys-already-set-up = 此安全密钥已经设置。

manage-vault-keys-couldnt-wrap = 无法用安全密钥加密数据库密钥。

manage-vault-keys-didnt-unwrap = 此安全密钥给出的机密与设置时不同（是否已重置，或添加或移除了 PIN？）。请使用为 Picacho 设置的其他密钥。

manage-vault-keys-couldnt-read = 无法读取哪些安全密钥保存着数据库密钥。

manage-vault-keys-couldnt-save = 无法保存由安全密钥保护的数据库密钥。

manage-vault-keys-couldnt-remove = 无法移除由你的安全密钥保护的数据库密钥。

manage-vault-keys-encrypt-first = 请先加密本机数据库。

manage-vault-keys-changed-meanwhile = 设置此密钥期间，安全密钥发生了变化。请重试。

manage-automation-too-many-settings = 对程序保留的文件夹太多，无法保存。请改为对程序保留其所在的上层文件夹。

manage-compose-assist-turn-on-first = 请先打开写作协助。

manage-compose-assist-unavailable = 这部设备上没有可协助以此语言写作的功能。

manage-compose-assist-download-first = 请先下载写作模型（设置 → 本机 AI → 写作协助）。

manage-compose-assist-nothing-written = 请先写点内容，或选取要处理的文字。

manage-compose-assist-no-message = 没有可建议回复的邮件。

manage-compose-assist-too-long = 内容太长，无法一次处理。请选取其中一部分再试一次。

manage-compose-assist-empty = { $service } 没有写出可用的内容。

manage-compose-assist-system-failed = { $service } 无法处理这段文字。

manage-compose-assist-system-refused = { $service } 拒绝处理这段文字。

manage-compose-assist-system-too-long = 这段文字对 { $service } 来说太长。请选取其中一部分再试一次。

manage-organize-run-extension = 发送到扩展“{ $extension }”

manage-organize-choose-an-extension = 请选择要发送到的扩展

manage-outgoing-cloud-not-allowed = 你的组织不允许使用这个云端存储。

manage-delegation-send-as-denied = { $account } 不能以 { $mailbox } 的身份发送。请向其管理员申请该邮箱的“Send As”权限；如果获得的是代表发送的权限，请在设置中为它选择“代表发送”。

manage-delegation-on-behalf-denied = { $account } 不能代表 { $mailbox } 发送。请向其管理员申请该邮箱的“Send on Behalf”权限；如果获得的是以其身份发送的权限，请在设置中为它选择“以其身份发送”。

manage-delegation-send-as-caption = 共享邮箱 · 通过 { $email } 以其身份发送

manage-delegation-on-behalf-caption = 委派 · { $name } 代表它

manage-delegation-on-behalf-line = { $name } 代表 { $mailbox }

manage-headless-drafts-couldnt-attach = 无法将“{ $name }”附加到草稿。

manage-compose-assist-strayed = { $service } 写出的内容与要求不符。请重试。

manage-delegation-copy-not-allowed = 这封邮件的副本在你自己的已发送邮件中：Microsoft 尚未允许 Picacho 在 { $mailbox } 的已发送邮件中保存副本。请在设置中重新保存该地址以允许。

manage-delegation-copy-unreachable = 这封邮件的副本在你自己的已发送邮件中：你的账户无法打开 { $mailbox } 的已发送邮件。其管理员可以授予你访问该邮箱的权限。
manage-activesync-not-offered = Exchange ActiveSync 无法执行此操作。
manage-activesync-cant-hold = Exchange ActiveSync 无法保留邮件稍后发送。

manage-delegation-copy-access-declined = Microsoft 没有授予 Picacho 从共享邮箱发送的权限，因此无法将它们的副本保存在各自的已发送邮件中。

manage-delegation-no-shared-list = 只有 Exchange 账户才能列出你可以打开的共享邮箱。

manage-subaddress-refused = 发件服务器拒绝从加号地址 { $address } 发送。

manage-calendar-proton-first-list = 任务
manage-calendar-proton-tasks-waiting = 在这里更改的任务尚未写入 Proton Drive。请在能连接后重试。
manage-calendar-proton-tasks-turned-off = 请先在“设置 → 日历”中为此 Proton 账户开启“任务”。
manage-calendar-proton-task-too-large = 任务太大，无法保存在 Proton Drive 中。

manage-dav-server-policy = 你的组织不允许应用连接到 Picacho。
manage-dav-server-security-keys = 数据库只能用安全密钥打开时不可用。
manage-dav-server-port = 请选择 1024 到 65535 之间的端口。
manage-dav-server-no-such-collection = 未提供该日历或通讯录。
manage-dav-server-app-name = 请为应用命名（一行，最多 64 个字符）。
manage-dav-server-off = 请先开启允许应用连接。
manage-dav-server-too-many-apps = Picacho 最多为 32 个应用提供密码。请先撤销一个。
manage-dav-server-wrong-kind = 此集合不接受这种项目。
manage-dav-server-read-only = 此应用只能读取。
manage-dav-server-uid-elsewhere = 已有一个使用此 UID 的项目，但名称不同。
manage-dav-server-locked = Picacho 已锁定。解锁后应用才能连接。
manage-dav-server-port-taken = 应用无法连接：无法使用该端口（{ $error }）。请在下方选择其他端口。
manage-dav-server-no-such-app = 该应用已被撤销。
manage-dav-server-not-made = 创建后找不到新的日历或通讯录。
manage-android-bridge-off = 请先开启在这部手机的应用中显示。
manage-android-bridge-wrong-app = 该应用无法显示此集合。
manage-android-bridge-on-this-phone = 在这部手机上
manage-android-bridge-policy = 你的组织不允许此操作。
manage-ios-bridge-off = 请先开启在这台 iPhone 的应用中显示。
manage-ios-bridge-unavailable = iOS 目前不允许此操作。
manage-pim-move-wrong-kind = 请选择同类的集合。
manage-pim-move-read-only = 该集合为只读。

manage-model-tuta-password = Tuta 密码
manage-model-picacho-signs-in-to-tuta = Picacho 直接登录 Tuta。邮件在此设备上解密。
manage-backend-sign-in-to-tuta-with-its = 请按 Tuta 自己的步骤登录。
manage-tuta-the-folder-no-longer-exists-at = 文件夹“{ $name }”在 Tuta 上已不存在。
manage-tuta-enter-your-tuta-password = 输入你的 Tuta 密码。
manage-tuta-that-tuta-account-doesnt-have = 该 Tuta 账户没有 { $email }。请登录该地址所属的账户。
manage-tuta-this-message-isnt-from-tuta = 此邮件不是来自 Tuta。

manage-reply-file-unreadable = 无法读取 { $name }。
manage-tuta-tuta-doesnt-move-mail-to = Tuta 不会将邮件移到{ $label }。
manage-tuta-a-draft-at-tuta-is-too = Tuta 上有一份草稿太大，无法在此打开。

manage-calendar-tuta-doesnt-send-invitations = Tuta 的服务器不发送邀请：Picacho 会从你的 Tuta 地址发送。
manage-calendar-not-a-tuta-calendar = 那不是 Tuta 日历。
manage-contacts-only-tuta-accounts = 只有 Tuta 账户能以这种方式在此保留日历和联系人。

manage-calendar-tuta-shares-to-read-or-change = Tuta 共享日历可供查看或编辑，不能只共享忙闲。
manage-mail-move-stopped = 已停止。
manage-mail-move-already-running = 此迁移已在进行中。
manage-mail-move-account-gone = 此迁移涉及的一个账户已被删除。
manage-mail-move-source-unsupported = 无法从这种类型的账户迁移邮件。
manage-mail-move-destination-keeps-nothing = 此账户将邮件保存在本设备上，而不是服务器上。
manage-mail-move-originals-stay = { $service } 可能会遗漏邮件的部分内容，因此无法移除原邮件。请改为复制邮件。
manage-mail-move-no-folders = 请至少选择一个文件夹。
manage-mail-move-under-way = 从此账户的迁移尚未完成。请先继续或忘记它。
manage-mail-move-nothing-kept = 没有可继续的迁移。
manage-mail-move-filters-unsupported = 其中一个账户没有服务器过滤器。
manage-mail-move-filters-by-hand = 新账户的过滤器是手写的脚本。请自行在那里添加这些规则。
manage-mail-move-filters-other-app = 新账户正在运行其他应用的过滤器。请先在它的过滤器设置中接管。
manage-mail-move-filters-failed = 过滤器：{ $error }

manage-backend-subscribe = 更改“{ $label }”的订阅

manage-calendar-only-a-jmap-calendar-server = 只有 JMAP 日历服务器会保存邀请用的地址。

manage-calendar-edits-this-is-the-only-place-its-in = 这是它唯一所在的位置。请改为删除它。

manage-calendar-edits-that-address-book-is-no-longer-here = 该通讯录已不在这里。请重新读取你的联系人。

manage-calendar-edits-that-calendar-cant-take-tasks = 该日历不能放工作。

manage-calendar-edits-this-contact-is-no-longer-here = 此联系人已不在这里。

manage-calendar-edits-this-note-is-no-longer-here = 此备注已不在这里。

manage-calendar-edits-this-server-cant-show-one-contact = 此服务器无法在多个通讯录中显示同一个联系人。

manage-calendar-edits-this-cant-be-copied-here = 保存到其服务器之前，无法复制。

manage-imip-no-task = 此邮件中没有工作。

manage-imip-task-cancelled = 此工作已取消。

manage-imip-task-not-in-list = 此工作不在你的工作列表中。
manage-imip-task-not-yours = 你不是此工作的组织者。

manage-imip-answer-sent-task-not-changed = 回复已发送，但工作列表未更改：{ $error }

manage-imip-no-note = 此邮件中没有备注。

manage-imip-note-cancelled = 此备注已撤回。

manage-imip-note-not-kept = 此备注不在你的备注中。

manage-imip-no-free-busy = 此邮件没有请求空闲和忙碌时间。

manage-imip-free-busy-not-from-asker = 此请求来自 { $from }，而不是 { $email }，因此未发送任何时间。

manage-calendar-tuta-was-updated = { $event } 已由其组织者更新。

manage-detach-tuta-copy-not-filed-yet = Tuta 仍在添加不含附件的副本，因此保留了原件。副本出现后请删除原件。

manage-mailbox-acl-jmap-shares-with-people = 此服务器只能把文件夹共享给其通讯录中的人，不能共享给所有人，也不能通过收回权限来设置。

manage-mailbox-acl-no-one-by-that-name = 服务器通讯录中没有名为“{ $name }”的人。

manage-mailbox-acl-more-than-one-by-that-name = 有多个人叫“{ $name }”。请输入对方的地址。

manage-model-the-act-as-name-cant-contain = 代为操作的名称过长，或包含控制字符。

manage-contacts-tuta-list-unnamed = 未命名的列表

manage-contacts-tuta-shares-lists = Tuta 共享的是联系人列表，而不是你的联系人。请改为共享联系人列表。

manage-backend-links-need-password = 这些链接需要你的 Tuta Drive 链接密码。请通过其他方式发给收件人。

manage-extras-this-server-cant-convert = 此服务器无法转换附件。

manage-extras-not-an-imap-link = 这不是指向 IMAP 服务器上某个部分的链接。

manage-extras-this-server-cant-revoke-links = 此服务器无法撤销指向你邮件的链接。

manage-extras-this-server-doesnt-let-limits-be-set = 此服务器不允许设置存储限额。

manage-extras-relayed-mail-waits = { $count ->
       *[other] 有 { $count } 封中继邮件保存在这里，直到收件箱取走
    }

manage-cloud-tuta-link-password-missing = Tuta Drive 链接需要密码，但没有保存任何密码。请在“设置 → 撰写 → 大型附件”中重新设置。

manage-cloud-tuta-links-not-tuta-drive = 大型附件不会从 Tuta Drive 分享。

manage-calendar-drive-tasks-only = Drive 中的工作仅适用于 Proton 或 Tuta 账号的日历。

manage-calendar-tuta-tasks-waiting = 在这里对工作所做的更改尚未同步到 Tuta Drive。待其可连接后请重试。

manage-calendar-tuta-tasks-turned-off = 请先在“设置 → 日历”中为此 Tuta 账号开启工作。

manage-calendar-tuta-task-too-large = 此工作太大，无法保存到 Tuta Drive。

manage-dav-server-full = Picacho 不再为应用保留更多此类项目。请先移除一些。

manage-dav-server-no-color = 通讯录没有颜色。

manage-dav-server-no-calendars = 此应用看不到任何日历。

manage-dav-server-no-such-item = 该项目已不存在。

manage-dav-server-cant-bind = 该项目不能同时放入此集合。

manage-dav-server-sharing-off = 此应用不能共享集合。请在“设置 → 已连接的应用”中开启应用间共享。

manage-tuta-filters-not = 不匹配的条件

manage-tuta-filters-long-value = 超过 1,000 个字符的值

manage-tuta-filters-header = 没有名称的标头

manage-calendar-tuta-birthdays = 生日

manage-calendar-birthdays-read-only = 生日来自你的联系人。请在联系人中更改。

manage-calendar-proton-shares-to-read-or-change = Proton 共享日历的权限是查看或更改，没有仅限空闲/忙碌的选项。

manage-calendar-proton-invited = { $email }（已邀请）

manage-calendar-tuta-invited = { $email }（已邀请）

manage-calendar-tuta-invitation-gone = 该邀请已不在 Tuta。

manage-calendar-proton-declined = { $email }（已拒绝）

manage-calendar-no-public-links = 只有你自己的 Proton 日历才有公开链接。

manage-jmap-only-imap-accounts-move-to-jmap = 只有 IMAP 账号可以切换到 JMAP。

manage-jmap-kerberos-accounts-stay-on-imap = 使用 Kerberos 登录的账号会继续使用 IMAP。

manage-jmap-changes-made-offline-wait-for-the-imap-server = 离线时所做的更改仍在等待发送到 IMAP 服务器。发送完成后请重试。

manage-jmap-the-imap-server-names-no-jmap-server = IMAP 服务器没有给出此邮箱的 JMAP 服务器。

manage-jmap-the-jmap-server-is-elsewhere = 它给出的 JMAP 服务器 { $host } 不在 IMAP 服务器的域名下，因此不会向其发送你的密码。如果信任它，请将其添加为 JMAP 账号。

manage-proton-extras-proton-only = 此功能仅适用于不通过 Bridge 登录的 Proton 账号。

manage-proton-extras-no-premium = 你的 Proton 套餐不含用于地址的短域名。

manage-proton-extras-not-eo = 这不是指向设有密码的 Proton 邮件的链接。

manage-proton-extras-label-name = 请输入不含“/”的标签名称。

manage-proton-extras-proton-place = 这是 Proton 自带的文件夹，无法重命名或删除。

manage-tuta-not-tuta = 此功能仅适用于 Tuta 账号。

manage-tuta-domain-lookup-failed = Tuta 无法查询 { $domain }。请稍后重试。

manage-tuta-domain-not-found = Tuta 找不到域名 { $domain }。

manage-tuta-domain-taken = { $domain } 已在另一个 Tuta 账号中使用。

manage-tuta-domain-verify = 请把这条 TXT 记录添加到 { $domain }，然后再次添加：{ $record }

manage-proton-kt-audit-failed-title = Key Transparency 发现你的密钥有问题

manage-calendar-delegates-are-a-caldav-servers = 代理人在 CalDAV 服务器上设置。

manage-calendar-too-many-delegators = 请先减少所显示的人员日历数量。

manage-calendar-delegated-calendar-isnt-yours = 此日历属于将你指定为代理人的人，只有对方才能更改。

manage-calendar-only-caldav-calendars-are-ordered = 只有 CalDAV 日历可以移动。

manage-calendar-this-calendar-isnt-there-anymore = 这个日历已不存在。

manage-calendar-dav-shared-with-you = { $who } 与你共享了“{ $name }”。请在“设置 → 日历”中接受。

manage-calendar-this-calendar-keeps-no-default-reminders = 此日历的服务器不保存默认提醒。

manage-memos-the-server-didnt-keep-the-note = 服务器未保存该备注。

manage-expiry-end-of-today = 今天结束时

manage-expiry-end-of-tomorrow = 明天结束时

manage-expiry-end-of-the-week = 本周结束时

manage-expiry-in-a-week = 一周后

manage-expiry-in-a-month = 一个月后
manage-reactions-not-an-emoji = 回应只能是一个表情符号
