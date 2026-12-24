# Picacho in Simplified Chinese: a community translation of locales/en/zero-access.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

## 密封数据

zero-access-cant-be-opened = 无法用这部设备上的密钥打开：内容已被更动，或是以其他密钥密封。
zero-access-not-an-encrypted-file = 这不是 Pinal 加密文件。
zero-access-unknown-key-version = 这是以 Pinal Mail 密钥版本 { $version } 密封的，但这部设备未取得该版本。请重新登录 Pinal Mail 以取得。
zero-access-not-a-sealed-message = 这不是 Pinal Mail 的密封邮件。
zero-access-not-a-sealed-object = 这不是 Pinal 的密封日历项目或联系人。
zero-access-index-too-large = 密封邮件的索引大小超出任何邮件可能的范围。

## 密钥授权

zero-access-grant-signature-invalid = Pinal Accounts 的密钥授权并未由你账号的身份密钥签章。
zero-access-grant-malformed = Pinal Accounts 的密钥授权格式不正确（{ $field }）。
zero-access-grant-unsupported = Pinal Accounts 传来的密钥授权，这个版本的 Picacho 无法读取。请更新 Picacho。
zero-access-grant-for-another-sign-in = Pinal Accounts 传来的密钥授权是为另一次登录所创建。
zero-access-grant-for-another-account = Pinal Accounts 传来的密钥授权属于另一个账号。
zero-access-identity-key-changed = 你的 Pinal 账号的身份密钥与这部设备所知的不同，因此未接受其密钥。如果你在 Pinal Accounts 重设了账号的密钥，请从 Picacho 移除此账号后重新加入。
zero-access-grant-unknown-mode = Pinal Accounts 表示邮件处于 Picacho 不认得的模式（{ $mode }）。请更新 Picacho。
zero-access-grant-key-mismatch = Pinal Accounts 密钥授权中的某个密钥，与你账号公开的密钥不符。
zero-access-couldnt-reach-pinal-accounts = 无法连接到 Pinal Accounts 取得你的邮件密钥。请检查网络连接后重新登录。
zero-access-grant-refused = Pinal Accounts 未将你的邮件密钥提供给这次登录。请重新登录。
zero-access-pinal-accounts-answered = 向 Pinal Accounts 索取你的邮件密钥时，对方回应 { $status }。

## Pinal Mail 的 API

zero-access-not-zero-access = 这个 Pinal Mail 账号已不再采用零访问。请重新登录，以透过 IMAP 读取。
zero-access-start-over = Pinal Mail 已不知道这份列表上次读到哪里，因此会从头重新读取。
zero-access-changed-elsewhere = 这期间已在其他地方被更动。内容会重新读取；如果仍需要，请再做一次更动。
zero-access-not-sealed-yet = Pinal Mail 仍在密封打开零访问之前保存的内容。请稍后再试。
zero-access-unexpected-answer = Pinal Mail 传来了 Picacho 未预期的回应。
zero-access-answer-too-large = Pinal Mail 的回应大小超出任何回应可能的范围。
zero-access-couldnt-reach-pinal-mail = 无法连接到 Pinal Mail。请检查网络连接。
zero-access-sign-in-again-for-access = 这次登录不允许该操作。请重新登录 Pinal Mail，并允许访问日历与联系人。
zero-access-add-a-recipient = 请至少加入一位收件人。

## 登录

zero-access-confirmation-code = Pinal 会显示代码 { $code }。只有在代码相同时才允许。
zero-access-calendar-access-refused = Pinal 未允许这次登录访问你的日历与联系人。
zero-access-no-keys = 这部设备没有你的 Pinal Mail 密钥。请重新登录 Pinal Mail 以取得。
zero-access-keys-rotated = 你的 Pinal Mail 密钥已变更。请重新登录 Pinal Mail 以取得新的密钥。

## 邮件

zero-access-no-such-mailbox = Pinal Mail 没有名为 { $name } 的邮箱。
zero-access-not-from-this-account = 这封邮件不是来自这个 Pinal Mail 账号。
zero-access-not-listed-yet = 这封邮件尚未从 Pinal Mail 列出。请先检查新邮件，然后再试一次。
zero-access-message-too-large = 这封邮件超出 Picacho 可打开的大小。
zero-access-label-not-allowed = Pinal Mail 无法保留标签“{ $label }”：请使用字母、数字和标点符号，且不含空格或引号。
zero-access-folder-name-not-allowed = 文件夹名称不可为空白，也不可包含“/”。
zero-access-unopenable-subject = （无法用这部设备上的密钥打开这封邮件）

## 日历与联系人

zero-access-only-zero-access-accounts = 只有采用零访问的 Pinal Mail 账号才会保存密封的日历与联系人。
zero-access-not-a-pinal-collection = 这不是 Pinal Mail 的密封日历或通讯录。
zero-access-object-too-large = 这个项目太大，Pinal Mail 无法处理。
zero-access-object-without-uid = 这个项目没有识别码（UID）。
zero-access-app-passwords-need-open-mode = Pinal Mail 未接受这组应用程序密码。应用程序密码仅适用于开放模式，需在 Pinal 的“隐私权”分页中打开。
zero-access-not-an-app-password = 这不是 Pinal 应用程序密码。请在 Pinal 的“隐私权”分页中创建：格式类似 abcd2345-efgh6789-…

## 设置

zero-access-title = 零访问邮件
zero-access-off = 零访问存储已关闭
zero-access-off-about = 在你的 Pinal 账户中为 Pinal Mail 开启，然后在此重新登录。
zero-access-mode-private = 私密模式：Pinal 的服务器无法读取你的邮件、日历或联系人；只有 Pinal 自家的应用程序搭配你的密钥才能读取。
zero-access-mode-open = 开放模式：一般邮件应用程序也能以应用程序密码登录，此时 Pinal 的服务器会替它们将你的密钥保留在内存中。
zero-access-read-sealed = Picacho 以密封状态读取，并在这部设备上打开；搜索也在本机运行。
zero-access-read-with-app-password = Picacho 与其他邮件应用程序一样，使用应用程序密码透过 IMAP 读取。
zero-access-privacy-tab = 隐私权设置
zero-access-app-password = 改用应用程序密码
zero-access-app-password-about = 在开放模式下，与其他邮件应用程序一样，透过 IMAP 和 SMTP 读取这个邮箱，而不是在这里打开。请在 Pinal 的“隐私权”分页中创建应用程序密码。
zero-access-use-app-password = 使用应用程序密码
zero-access-open-here-instead = 改为在这部设备上打开邮件
zero-access-open-here-instead-about = 请重新登录 Pinal，以便在这部设备上用你的密钥读取这个邮箱的密封内容，如同私密模式。

zero-access-sealed-name = （无法打开名称）
zero-access-someone-elses-collection = 这是其他人与你分享的。只有所有者可以更改或分享。
zero-access-shared-to-read = 这是与你分享供读取的，不能更改。
zero-access-shares-to-read-or-write = Pinal Mail 的分享权限为读取，或读取与写入。
zero-access-their-key = 对方的密钥：{ $fingerprint }。它应与对方设置中显示的一致。
zero-access-their-key-changed = 对方的密钥已变为 { $fingerprint }。请与对方核对，然后重新选择其访问权限。
zero-access-shared-by = 由 { $address } 分享
zero-access-leave-book-title = 退出通讯录？
zero-access-leave-book-body = “{ $name }”将从你的通讯录中移除。它仍归所有者所有，对方可以再次与你分享。
zero-access-left-book = 已退出通讯录。
zero-access-key = 你的密钥
zero-access-key-about = 与你分享日历或通讯录的人可以将它与自己看到的密钥核对。
zero-access-seal-names = 隐藏日历和通讯录名称
zero-access-seal-names-about = 在这部设备上密封名称和颜色，使 Pinal 的服务器无法读取。关闭后，已密封的名称仍保持密封。
zero-access-names-sealed = 名称已密封。
zero-access-names-readable = 新名称不会密封。
zero-access-publish-busy = 显示我的忙碌时间
zero-access-publish-busy-about = 寻找会面时间的人会看到你何时忙碌，但看不到在忙什么。Pinal 的服务器可以读取这些时间。
zero-access-busy-published = 你的忙碌时间已显示。
zero-access-busy-withdrawn = 你的忙碌时间不再显示。
