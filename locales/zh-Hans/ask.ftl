# Picacho in Simplified Chinese: a translation of locales/en/ask.ftl (see that file for each message's comments).

ask-turn-on-first = 请先在“设置”→“本地 AI”中打开“问问收件箱”。

ask-type-a-question = 请输入问题。

ask-no-model = 这里还没有可以回答的模型。请设置模型服务器，或在“摘要”中下载 Qwen3。

ask-empty-answer = { $model } 没有给出回答。

ask-server-bad-address = 这不是服务器地址。请使用带主机名的 http:// 或 https://，例如 http://127.0.0.1:11434。

ask-server-off = 你的组织不允许把邮件发送到模型服务器。

ask-server-internet = 该服务器在互联网上。只能使用本设备或你自己网络中的服务器。

ask-server-not-this-computer = 这里只能使用本设备上的模型服务器。

ask-server-unresolved = 找不到该服务器的名称。

ask-server-unreachable = 无法连接模型服务器。

ask-server-answered = 模型服务器返回了 { $status }。

ask-server-unreadable = 无法读取模型服务器的回复。

ask-server-choose-a-model = 请选择一个模型。

ask-server-bad-key = 无法使用该密钥。

ask-server-kind-other = 其他服务器

ask-policy-sets-no-model-servers = 邮件从不发送到模型服务器。

ask-policy-sets-model-servers-here = 只能使用本设备上的模型服务器。

ask-policy-invalid-model-servers = 策略中的 { $key } 无效，因此不会向模型服务器发送任何内容。

ask-inbox-ask-your-inbox = 问问收件箱

ask-inbox-palette-keywords = 问题 回答 AI 搜索 邮件

ask-inbox-placeholder = 询问邮件相关问题，例如“我的车险什么时候续保？”

ask-inbox-ask = 提问

ask-inbox-stop = 停止

ask-inbox-caption = 回答来自本设备上的邮件、附件、日程和笔记，每条信息都附有来源链接。

ask-inbox-searching = 正在查找你的邮件…

ask-inbox-writing = { $model } 正在撰写回答…

ask-inbox-writing-plain = 正在撰写回答…

ask-inbox-nothing-found = 本设备上没有匹配的内容。请换个说法试试。

ask-inbox-uncited = 这个回答没有引用任何来源。依赖之前请先核实。

ask-inbox-sources = 来源

ask-inbox-page = 第 { $page } 页

ask-inbox-answered-by = 由 { $model } 根据本设备上的 { $count } 项内容回答。

ask-inbox-check = 邮件可能试图误导模型。重要内容请在来源中核实。

ask-inbox-withheld = 有 { $count } 项加密内容没有交给模型服务器。

ask-inbox-switch-caption = 根据本设备上的邮件、附件、日程和笔记回答问题，并链接到每个回答的来源。

ask-inbox-who = 提出问题

ask-inbox-who-caption = 如果设置了模型服务器，就由它回答；否则由 Apple 的模型、Gemini Nano 或本设备上的 Qwen3 回答。也可在命令面板中使用。

ask-inbox-open = 打开“问问收件箱”

ask-inbox-use-a-server = 使用模型服务器

ask-inbox-server-caption = Ollama、llama.cpp、LM Studio 或其他兼容 OpenAI API 的服务器，位于本设备或你自己的网络中。加密邮件只会交给本设备上的服务器。

ask-inbox-server-caption-here = Ollama、llama.cpp、LM Studio 或其他兼容 OpenAI API 的服务器，位于本设备上。

ask-inbox-server-kind = 服务器

ask-inbox-address = 地址

ask-inbox-address-caption = 留空则使用该服务器在本设备上的常用地址。若服务器在你的网络或 tailnet 中，请填写它在那里的地址，例如 http://192.168.1.20:11434。

ask-inbox-model = 模型

ask-inbox-find-models = 查找模型

ask-inbox-no-models = 服务器没有列出任何模型。

ask-inbox-key = 密钥

ask-inbox-key-caption = 仅在服务器要求时填写。保存在系统钥匙串中。

ask-inbox-key-kept = 系统钥匙串中已保存一个密钥。输入新的即可替换。

ask-inbox-key-placeholder = 密钥

ask-inbox-forget-key = 忘记密钥

ask-inbox-context = 上下文

ask-inbox-context-caption = 模型一次读取的量。只要服务器支持，越大找到的越多。

ask-inbox-context-k = { $size }K

ask-inbox-save = 保存

ask-inbox-saving = 正在保存…

ask-inbox-server-saved = 已保存。

ask-server-service-name = 你的模型服务器

ask-server-private = 加密邮件不会发送到其他电脑上的模型服务器，而本设备上没有可以为其生成摘要的模型。

ask-inbox-server-summaries = 用于摘要

ask-inbox-server-summaries-caption = 新邮件到达时会发送到服务器生成摘要。加密邮件只发送到本设备上的服务器。

ask-inbox-server-writing = 用于写作帮助

ask-inbox-server-writing-caption = 你请求帮助时，草稿和你回复的邮件会发送到服务器。加密邮件只发送到本设备上的服务器。
