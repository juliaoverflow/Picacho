# Picacho in Traditional Chinese: a translation of locales/en/ask.ftl (see that file for each message's comments).

ask-turn-on-first = 請先在「設定」→「本機 AI」中開啟「問問收件匣」。

ask-type-a-question = 請輸入問題。

ask-no-model = 這裡還沒有可以回答的模型。請設定模型伺服器，或在「摘要」中下載 Qwen3。

ask-empty-answer = { $model } 沒有給出回答。

ask-server-bad-address = 這不是伺服器位址。請使用含主機名稱的 http:// 或 https://，例如 http://127.0.0.1:11434。

ask-server-off = 你的組織不允許把郵件傳送到模型伺服器。

ask-server-internet = 該伺服器在網際網路上。只能使用本裝置或你自己網路中的伺服器。

ask-server-not-this-computer = 這裡只能使用本裝置上的模型伺服器。

ask-server-unresolved = 找不到該伺服器的名稱。

ask-server-unreachable = 無法連線到模型伺服器。

ask-server-answered = 模型伺服器回應了 { $status }。

ask-server-unreadable = 無法讀取模型伺服器的回應。

ask-server-choose-a-model = 請選擇一個模型。

ask-server-bad-key = 無法使用該金鑰。

ask-server-kind-other = 其他伺服器

ask-policy-sets-no-model-servers = 郵件從不傳送到模型伺服器。

ask-policy-sets-model-servers-here = 只能使用本裝置上的模型伺服器。

ask-policy-invalid-model-servers = 原則中的 { $key } 無效，因此不會傳送任何內容到模型伺服器。

ask-inbox-ask-your-inbox = 問問收件匣

ask-inbox-palette-keywords = 問題 回答 AI 搜尋 郵件

ask-inbox-placeholder = 詢問郵件相關問題，例如「我的車險什麼時候續保？」

ask-inbox-ask = 提問

ask-inbox-stop = 停止

ask-inbox-caption = 回答來自本裝置上的郵件、附件、行程和筆記，每項資訊都附有來源連結。

ask-inbox-searching = 正在查找你的郵件…

ask-inbox-writing = { $model } 正在撰寫回答…

ask-inbox-writing-plain = 正在撰寫回答…

ask-inbox-nothing-found = 本裝置上沒有相符的內容。請換個說法試試。

ask-inbox-uncited = 這個回答沒有引用任何來源。依賴之前請先查證。

ask-inbox-sources = 來源

ask-inbox-page = 第 { $page } 頁

ask-inbox-answered-by = 由 { $model } 根據本裝置上的 { $count } 項內容回答。

ask-inbox-check = 郵件可能試圖誤導模型。重要內容請在來源中查證。

ask-inbox-withheld = 有 { $count } 項加密內容沒有交給模型伺服器。

ask-inbox-switch-caption = 根據本裝置上的郵件、附件、行程和筆記回答問題，並連結到每個回答的來源。

ask-inbox-who = 提出問題

ask-inbox-who-caption = 若已設定模型伺服器，就由它回答；否則由 Apple 的模型、Gemini Nano 或本裝置上的 Qwen3 回答。也可在指令面板中使用。

ask-inbox-open = 開啟「問問收件匣」

ask-inbox-use-a-server = 使用模型伺服器

ask-inbox-server-caption = Ollama、llama.cpp、LM Studio 或其他相容 OpenAI API 的伺服器，位於本裝置或你自己的網路中。加密郵件只會交給本裝置上的伺服器。

ask-inbox-server-caption-here = Ollama、llama.cpp、LM Studio 或其他相容 OpenAI API 的伺服器，位於本裝置上。

ask-inbox-server-kind = 伺服器

ask-inbox-address = 位址

ask-inbox-address-caption = 留空則使用該伺服器在本裝置上的慣用位址。若伺服器在你的網路或 tailnet 中，請填寫它在那裡的位址，例如 http://192.168.1.20:11434。

ask-inbox-model = 模型

ask-inbox-find-models = 尋找模型

ask-inbox-no-models = 伺服器沒有列出任何模型。

ask-inbox-key = 金鑰

ask-inbox-key-caption = 僅在伺服器要求時填寫。儲存在系統鑰匙圈中。

ask-inbox-key-kept = 系統鑰匙圈中已儲存一個金鑰。輸入新的即可取代。

ask-inbox-key-placeholder = 金鑰

ask-inbox-forget-key = 忘記金鑰

ask-inbox-context = 上下文

ask-inbox-context-caption = 模型一次讀取的量。只要伺服器支援，越大找到的越多。

ask-inbox-context-k = { $size }K

ask-inbox-save = 儲存

ask-inbox-saving = 正在儲存…

ask-inbox-server-saved = 已儲存。

ask-server-service-name = 你的模型伺服器

ask-server-private = 加密郵件不會傳送到其他電腦上的模型伺服器，而本裝置上沒有可以為其產生摘要的模型。

ask-inbox-server-summaries = 用於摘要

ask-inbox-server-summaries-caption = 新郵件到達時會傳送到伺服器產生摘要。加密郵件只傳送到本裝置上的伺服器。

ask-inbox-server-writing = 用於寫作協助

ask-inbox-server-writing-caption = 你請求協助時，草稿和你回覆的郵件會傳送到伺服器。加密郵件只傳送到本裝置上的伺服器。
