# Picacho in Simplified Chinese: a community translation of locales/en/app-config.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

developer-title = 开发者
app-config-title = 设置值
app-config-explained = 登录注册信息、服务器和服务密钥，通常在建置 Picacho 时从 .env 编译进去。每个字段一开始是建置时的值，或 Picacho 读取的环境值；你在此保存的值会取而代之，按“使用默认值”即可还原。
app-config-applies = 新的登录和请求会立即使用已保存的值。已添加的账号会继续使用登录时的注册信息，直到重新登录为止。
app-config-secrets = 在此保存的内容保存在系统钥匙圈中，而非 Picacho 的数据库，也不会包含在备份中。

## 在 Picacho 以外变更

app-config-outside-notice = 开发者设置值在 Picacho 以外被变更。在“设置 → 开发者”检阅之前不会使用。
app-config-outside-warning = 钥匙圈中的开发者设置值在 Picacho 以外被变更。在你选择之前，Picacho 会使用默认值。只有在这些值是你自己变更的情况下才使用它们：它们决定登录、权杖和邮件的发送位置。
app-config-outside-removed = 已保存的设置值已从钥匙圈中移除。
app-config-outside-empty = （空白）
app-config-outside-accept = 使用这些值
app-config-outside-discard = 舍弃

## 群组

app-config-group-google = Google
app-config-group-microsoft = Microsoft
app-config-group-fastmail = Fastmail
app-config-group-dropbox = Dropbox（大型附件）
app-config-group-pinal = Pinal
app-config-group-push-relay = 推播中继（自行架设）
app-config-group-proton = Proton Mail
app-config-group-proton-push = Proton 推播通知
app-config-group-proton-pass = Proton Pass
app-config-group-firebase = Firebase（Proton 推播）
app-config-group-translation = 翻译服务
app-config-group-local-ai = 本机 AI 模型

## 值

app-config-google-client-id = OAuth 用户端 ID
app-config-google-client-secret = OAuth 用户端密钥
app-config-microsoft-client-id = Entra 应用程序（用户端）ID
app-config-fastmail-client-id = OAuth 用户端 ID
app-config-dropbox-app-key = 应用程序密钥
app-config-pinal-accounts = Pinal Accounts 服务器
app-config-pinal-client-id = OAuth 用户端 ID
app-config-pinal-mail-domains = 邮件域名（以逗号分隔）
app-config-pinal-imap = IMAP 服务器（主机:连接端口）
app-config-pinal-smtp = SMTP 服务器（主机:连接端口）
app-config-pinal-mail-api = 零访问邮件的邮件 API（地址）
app-config-push-relay = 实时通知的推播中继（地址）
app-config-proton-app-token = 应用程序名称权杖
app-config-proton-app-version = 应用程序版本
app-config-proton-app-platform = 平台覆写
app-config-proton-push-app-token = 应用程序名称权杖
app-config-proton-push-app-version = 应用程序版本
app-config-proton-push-app-platform = 平台
app-config-proton-pass-app-token = 应用程序名称权杖
app-config-proton-pass-app-version = 应用程序版本
app-config-proton-pass-app-platform = 平台
app-config-fcm-api-key = Web API 密钥
app-config-fcm-app-id = Android 应用程序 ID
app-config-fcm-project-id = 项目 ID
app-config-fcm-sender-id = 发件人 ID（项目编号）
app-config-fcm-package = Android 套件名称
app-config-fcm-cert-sha1 = 签署凭证 SHA-1
app-config-fcm-vapid-key = Web 推播 VAPID 密钥
app-config-deepl-api-key = DeepL API 密钥
app-config-libretranslate-api-key = LibreTranslate API 密钥（自架且未设置密钥的服务器不需要）
app-config-libretranslate-url = LibreTranslate 服务器
app-config-models-url = 模型下载来源（以已发布的文件检查）
app-config-local-models = 未发布模型的文件夹

app-config-local-fonts = 未发布的表情符号字体文件夹

## 各个值的来源

app-config-source-default = { $variable } · 默认值
app-config-source-default-none = { $variable } · 未设置
app-config-source-fallback = { $variable } · 未设置，因此{ $fallback }
app-config-source-settings = { $variable } · 在此设置
app-config-source-off = { $variable } · 已在此关闭
app-config-use-default = 使用默认值

## 保存

app-config-save = 保存
app-config-saving = 正在保存…
app-config-saved = 设置值已保存
app-config-unchanged = 没有变更
app-config-invalid-text = 不能包含换行或其他控制字符。
app-config-invalid-url = 不是 http 或 https 地址。
app-config-invalid-dropbox-app-key = 不是 Dropbox 应用程序密钥（应为字母和数字）。
app-config-invalid-server = 不是主机和连接端口，例如 mail.example.com:993。
app-config-invalid-push-relay = 不是主机后面没有其他内容的 https 地址（仅此设备可用 http）。

app-config-invalid-libretranslate-url = 不是 https 地址（仅这部设备可用 http），或包含用户名、密码、查找字符串或片段。
app-config-unknown = 不是“设置”可设置的值。

## 开发者：诊断

developer-diagnostics-title = 诊断
developer-diagnostics = 诊断摘要
developer-diagnostics-caption = Picacho 的版本、建置和平台，以及每个设置值的来源，不含值、地址或文件夹：可贴到错误回报中。
developer-copy-diagnostics = 复制
developer-diagnostics-copied = 诊断信息已复制
developer-logs = 记录
developer-logs-caption = 窗口和背景进程写入的最后几行。只有在 Picacho 不是从终端机启动时才会保留记录。
developer-refresh-logs = 刷新
developer-open-folder = 打开
developer-log-none = 目前没有记录。
developer-log-empty = 记录是空的。
developer-couldnt-open-folder = 无法打开文件夹：{ $error }

## 开发者：数据位置

developer-locations-title = 数据位置
developer-location-data = 数据（账号、邮件缓存、数据库）
developer-location-settings = 设置（settings.json、快速键、主题）
developer-location-state = 窗口状态（state.json）
developer-location-cache = 缓存（可安全删除）
developer-location-models = 本机 AI 模型
developer-location-logs = 记录
developer-location-profiles = 其他设置档
developer-location-keychain = 钥匙圈服务
developer-location-keychain-caption = 密码、权杖和开发者设置值以此名称保存在系统钥匙圈中。

## 开发者：手机版面预览

developer-preview-title = 手机版面预览
developer-preview = 显示手机版面
developer-preview-caption-set = 已在此选择。下次启动 Picacho 时生效。
developer-preview-caption-env-on = 默认为打开（PICACHO_MOBILE）。下次启动 Picacho 时生效。
developer-preview-caption-env-off = 默认为关闭（PICACHO_MOBILE）。下次启动 Picacho 时生效。
developer-preview-top = 上方留白（点）
developer-preview-bottom = 下方留白（点）
developer-preview-inset-caption = 留空：{ $points }，即默认值。
developer-preview-saved = 已保存。下次启动 Picacho 时生效。
developer-preview-bad-inset = 上方和下方的留白都必须是 0 到 200 之间的点数。

## 开发者：子分页

developer-tab-general = 一般
developer-tab-logs = 记录
developer-logs-title = 记录

app-config-group-tuta = Tuta Mail
app-config-tuta-client-version = 客户端版本
app-config-tuta-client-name = 客户端名称
app-config-tuta-platform = 平台覆盖
app-config-tuta-api = API 服务器
app-config-tuta-mail-namespace = 邮件命名空间
app-config-tuta-system-sender = 系统发件人
app-config-invalid-mail-namespace = 不全是小写字母。
app-config-invalid-address = 不是电子邮件地址。
app-config-invalid-tuta-platform = 不是 linux、macos、windows、android、ios 或 web。
