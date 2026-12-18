# Picacho in Simplified Chinese: a community translation of locales/en/cloud-settings.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

cloud-settings-explained = 对你的发件服务器来说过大的附件会上传到这里，并改以链接发送：可上传到 Nextcloud、WebDAV 文件夹、邮件账号的 Google Drive、OneDrive、Proton Drive 或 Tuta Drive、Dropbox、兼容 S3 的保存贮体，或 iCloud Drive。加密邮件绝不会以这种方式分享。
cloud-settings-kind = 保存空间
cloud-settings-server-address = 服务器地址
cloud-settings-folder-address = 文件夹地址
cloud-settings-user-name = 用户名
cloud-settings-app-password = 应用程序专用密码
cloud-settings-password-kept = 已保存在钥匙圈中；输入新密码即可变更
cloud-settings-folder = 文件夹
cloud-settings-folder-caption = 文件存放的位置，每封邮件的文件各放在自己的文件夹中
cloud-settings-public-address = 公开地址
cloud-settings-public-address-caption = 他人查看文件夹中文件所用的网址（若与其 WebDAV 地址不同）
cloud-settings-links-expire = 链接失效时间
cloud-settings-never = 永不
cloud-settings-days = { $days } 天
cloud-settings-in-use = 大型文件会从 { $host } 分享。
cloud-settings-not-set-up = 尚未设置：大型附件会以邮件发送。
cloud-settings-check = 检查
cloud-settings-checking = 检查中…
cloud-settings-connected = 已连接。
cloud-settings-remove = 移除
cloud-settings-save = 保存
cloud-settings-saved = 云存储空间已保存
cloud-settings-needs-address-and-user = 请输入保存空间的地址和你的用户名。
cloud-settings-account = 账号
cloud-settings-account-caption = 使用账号本身的保存空间，并以账号的登录方式登录。Picacho 只会取得它所放置的文件的访问权。
cloud-settings-no-google-account = 请添加以 Google 登录的 Gmail 账号，以使用其云硬盘。
cloud-settings-no-graph-account = 请添加使用 Microsoft Graph 的 Outlook 账号，以使用其 OneDrive。
cloud-settings-choose-an-account = 请选择要使用其保存空间的账号。
cloud-settings-connect = 连接
cloud-settings-connecting = 正在等待你在浏览器中登录…
cloud-settings-in-use-elsewhere = { $host } 已在 Apple 设备上设置：这里的大型附件会以邮件发送。
cloud-settings-needs-password = 请输入密码或秘密密钥：先前保存的是 Dropbox 的。
cloud-settings-needs-endpoint-and-key = 请输入保存空间的端点和你的访问密钥 ID。
cloud-settings-endpoint = 端点
cloud-settings-endpoint-caption = 例如 s3.eu-west-1.amazonaws.com、<account>.r2.cloudflarestorage.com 或 s3.us-west-004.backblazeb2.com
cloud-settings-bucket = 保存贮体
cloud-settings-region = 区域
cloud-settings-region-placeholder = 由端点判断
cloud-settings-region-caption = AWS 和 Cloudflare R2 请留空；其他则依服务所述填写（若没有则填 us-east-1）
cloud-settings-access-key = 访问密钥 ID
cloud-settings-secret-key = 秘密访问密钥
cloud-settings-s3-public-address-caption = 保存贮体中的文件公开可见的网址（公开保存贮体或 CDN），用于不会失效的链接；签署链接请留空
cloud-settings-s3-links-expire-caption = 签署链接最多有效 7 天；有公开地址时则不会失效。
cloud-settings-dropbox-caption = 文件会放在你 Dropbox 中 Picacho 的文件夹内，每个文件都有一个链接，任何取得链接的人都可以查看。
cloud-settings-dropbox-connected = 已以 { $account } 连接。再次连接即可使用其他账号。
cloud-settings-dropbox-not-connected = 尚未连接：“连接”会在你的浏览器中打开 Dropbox。
cloud-settings-dropbox-not-registered = 这个版本的 Picacho 没有 Dropbox 应用程序密钥（设置 → 开发人员 → 设置档）。
cloud-settings-dropbox-links-expire-caption = 会失效的链接需要付费的 Dropbox 方案；否则链接不会失效。
cloud-settings-icloud-explained = 文件会放在 iCloud Drive 中 Picacho 的文件夹内，上传完成后，iCloud 会产生一个链接，任何人都可以从中下载副本。链接的有效期限由 iCloud 决定。
cloud-settings-no-proton-account = 请添加 Proton 账号（直接登录 Proton，而非透过 Bridge），以使用其 Proton Drive。
cloud-settings-proton-account-caption = 使用账号本身的 Proton Drive，并透过账号的登录。文件会先在这部设备上加密再上传；链接的密码接在 # 之后。
cloud-settings-not-allowed = 已设置 { $host }，但你的组织不允许使用它：大型附件会通过邮件发送。
cloud-settings-turned-off-by-organization = 你的组织不允许通过云端存储共享大型附件。
cloud-settings-limited-by-organization = 你的组织只允许使用此处列出的存储服务。

cloud-settings-no-tuta-account = 请添加 Tuta 账号，以使用其 Tuta Drive。

cloud-settings-tuta-account-caption = 使用账号登录的专属 Tuta Drive。文件上传前会在此设备上加密；链接的密钥位于 # 之后。

cloud-settings-link-password-on = 链接需要密码

cloud-settings-link-password-on-caption = 请通过其他方式把密码告诉收件人。关闭后，任何拿到链接的人都能打开文件。

cloud-settings-link-password = 链接密码

cloud-settings-needs-link-password = 请输入链接的密码。

cloud-settings-links = 已发送的链接

cloud-settings-links-caption = 复制、更改或停用你从 Tuta Drive 发送的文件链接。

cloud-settings-links-show = 显示

cloud-settings-links-refresh = 刷新

cloud-settings-links-loading = 正在加载…

cloud-settings-links-none = 还没有发送过链接。

cloud-settings-links-more = 另有 { $count } 个较早的链接未显示。

cloud-settings-link-sent = 发送于 { $date }

cloud-settings-link-ends = { $date } 失效

cloud-settings-link-no-end = 永不失效

cloud-settings-link-protected = 需要密码

cloud-settings-link-copy = 复制链接

cloud-settings-link-copied = 已复制链接

cloud-settings-link-new-end = 失效时间

cloud-settings-link-add-password = 添加密码

cloud-settings-link-remove-password = 移除密码

cloud-settings-link-password-title = 要更改链接吗？

cloud-settings-link-password-body = { $name } 会得到新链接，旧链接将失效。Picacho 会复制新链接，供你发送。

cloud-settings-link-new-copied = 已复制新链接。旧链接已失效。

cloud-settings-link-changed = 已更改链接

cloud-settings-link-stop = 停止分享

cloud-settings-link-stop-title = 要停止分享 { $name } 吗？

cloud-settings-link-stop-body = 链接将失效。文件仍保留在 Tuta Drive 中。

cloud-settings-link-stopped = 已停用链接
