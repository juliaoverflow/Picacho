# Picacho in Simplified Chinese: a community translation of locales/en/translate.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

manage-translate-not-agreed = 在您允许之前，Picacho 不会将邮件发送给 { $service }。
manage-translate-unavailable = 这部设备上没有任何功能可以在这些语言之间翻译。
manage-translate-incomplete = { $service } 没有翻译整封邮件。
manage-translate-couldnt-reach = 无法连接到 { $service }。
manage-translate-key-refused = { $service } 拒绝了其 API 密钥。
manage-translate-key-needed = { $service } 需要 API 密钥：请在“设置 → 开发人员”中设置 { $variable }。
manage-translate-quota = { $service } 的 API 密钥目前已用完配额。
manage-translate-busy = { $service } 目前收到的要求过多。请稍后再试。
manage-translate-answered = { $service } 回应了错误 { $status }。
manage-translate-answered-with = { $service } 回应了错误 { $status }：{ $message }
manage-translate-system-failed = { $service } 无法翻译这封邮件。
manage-translate-model-wont-load = 无法加载翻译模型 { $model }。请将它删除后重新下载。

translate-this-message-is-in = 这封邮件使用 { $language }。
translate-translate = 翻译
translate-always-translate = 一律翻译 { $language }
translate-never-translate = 永不翻译 { $language }
translate-translating-from = 正在翻译自 { $language }…
translate-allow = 允许 { $service }
translate-download-instead = 改为下载模型（{ $size }）
translate-sends-to = 翻译这封 { $language } 邮件时，会将它发送给 { $service }（{ $host }）。
translate-needs-download = 在这部设备上翻译 { $language } 需要其 Envoy Translate 模型（下载大小 { $size }）。
translate-download = 下载
translate-downloading = 正在下载 { $language } 翻译模型… { $percent }%
translate-original-in = 显示原文（{ $language }）。
translate-translated-from = 由 { $service } 从 { $language } 翻译而来。
translate-show-translation = 显示翻译
translate-show-original = 显示原文
translate-couldnt = 无法翻译这封 { $language } 邮件：{ $error }
translate-try-again = 再试一次
translate-nothing-translates = 这封邮件使用 { $language }，但这部设备上目前没有任何功能可以翻译它。
translate-nothing-translates-keys = 这封邮件使用 { $language }。Picacho 目前没有适用的翻译模型，也尚未设置翻译服务：请在“设置 → 开发人员”（或 Picacho 的环境变量）中设置 { $variables } 来使用翻译服务。

translate-translation = 翻译
translate-translate-mail = 翻译邮件
translate-translate-mail-caption = 对于以您不阅读的语言写成的邮件，提供翻译。关闭此功能会删除 Picacho 已下载的翻译模型。
translate-into = 翻译成
translate-into-system = 您的系统语言
translate-target-system = 系统语言（{ $language }）
translate-always-title = 一律翻译
translate-always-caption = 以这些语言写成的邮件，一打开就会翻译。
translate-never-title = 不提供翻译
translate-never-caption = 除了 { $language } 之外，您还阅读的语言。
translate-add = 添加
translate-services = 翻译来源
translate-services-caption = 依此顺序尝试：第一个认得邮件语言的来源负责翻译。加密邮件绝不会发送到任何地方。
translate-pill-on-device = 在这部设备上
translate-pill-sends = 将邮件发送给 { $host }
translate-asks-first = 先询问
translate-stop-allowing = 停止允许
translate-services-need-keys = 请在“设置 → 开发人员”（或 Picacho 的环境变量）中设置 { $variables }，以使用更多翻译服务。
translate-models = Envoy Translate
translate-own-models = 优先使用
translate-own-models-caption = 在使用系统翻译和服务之前，先以 Envoy Translate 在这部设备上翻译。
translate-models-caption = 每个下载的语言都能翻译成 { $language }，大小约 80 MB。
translate-download-language = 下载语言
translate-language-size = { $language } · { $size }
translate-none-downloaded = 尚未下载任何语言。
translate-no-models-into = Envoy Translate 目前还不能翻译成 { $language }。
translate-no-models-here = 这个版本的 Picacho 目前没有可下载的 Envoy Translate 模型。
translate-model-downloading = 下载中… { $percent }%
translate-delete = 删除
translate-models-credit = Picacho 自家的翻译模型，在这部设备上运行。以 Helsinki-NLP 的 OPUS-MT（Apache-2.0）和 HPLT 项目的（CC-BY-4.0）模型为基础建置，并由 Picacho 转换为 8 比特。
translate-local-ai-link = 本机 AI 设置
translate-mb = { $mb } MB

translate-local-ai-off = 已关闭。Envoy Translate（Picacho 自家的翻译模型）会在这部设备上翻译邮件，并依语言下载。
translate-local-ai-none = 尚未下载任何 Envoy Translate 语言。
translate-local-ai-downloaded = 已下载 { $count } 种语言，{ $size } MB
translate-open-settings = 翻译设置
