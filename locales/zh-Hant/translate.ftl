# Picacho in Traditional Chinese: a community translation of locales/en/translate.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

manage-translate-not-agreed = 在您允許之前，Picacho 不會將郵件傳送給 { $service }。
manage-translate-unavailable = 這部裝置上沒有任何功能可以在這些語言之間翻譯。
manage-translate-incomplete = { $service } 沒有翻譯整封郵件。
manage-translate-couldnt-reach = 無法連線到 { $service }。
manage-translate-key-refused = { $service } 拒絕了其 API 金鑰。
manage-translate-key-needed = { $service } 需要 API 金鑰：請在「設定 → 開發人員」中設定 { $variable }。
manage-translate-quota = { $service } 的 API 金鑰目前已用完配額。
manage-translate-busy = { $service } 目前收到的要求過多。請稍後再試。
manage-translate-answered = { $service } 回應了錯誤 { $status }。
manage-translate-answered-with = { $service } 回應了錯誤 { $status }：{ $message }
manage-translate-system-failed = { $service } 無法翻譯這封郵件。
manage-translate-model-wont-load = 無法載入翻譯模型 { $model }。請將它刪除後重新下載。

translate-this-message-is-in = 這封郵件使用 { $language }。
translate-translate = 翻譯
translate-always-translate = 一律翻譯 { $language }
translate-never-translate = 永不翻譯 { $language }
translate-translating-from = 正在翻譯自 { $language }…
translate-allow = 允許 { $service }
translate-download-instead = 改為下載模型（{ $size }）
translate-sends-to = 翻譯這封 { $language } 郵件時，會將它傳送給 { $service }（{ $host }）。
translate-needs-download = 在這部裝置上翻譯 { $language } 需要其 Envoy Translate 模型（下載大小 { $size }）。
translate-download = 下載
translate-downloading = 正在下載 { $language } 翻譯模型… { $percent }%
translate-original-in = 顯示原文（{ $language }）。
translate-translated-from = 由 { $service } 從 { $language } 翻譯而來。
translate-show-translation = 顯示翻譯
translate-show-original = 顯示原文
translate-couldnt = 無法翻譯這封 { $language } 郵件：{ $error }
translate-try-again = 再試一次
translate-nothing-translates = 這封郵件使用 { $language }，但這部裝置上目前沒有任何功能可以翻譯它。
translate-nothing-translates-keys = 這封郵件使用 { $language }。Picacho 目前沒有適用的翻譯模型，也尚未設定翻譯服務：請在「設定 → 開發人員」（或 Picacho 的環境變數）中設定 { $variables } 來使用翻譯服務。

translate-translation = 翻譯
translate-translate-mail = 翻譯郵件
translate-translate-mail-caption = 對於以您不閱讀的語言寫成的郵件，提供翻譯。關閉此功能會刪除 Picacho 已下載的翻譯模型。
translate-into = 翻譯成
translate-into-system = 您的系統語言
translate-target-system = 系統語言（{ $language }）
translate-always-title = 一律翻譯
translate-always-caption = 以這些語言寫成的郵件，一開啟就會翻譯。
translate-never-title = 不提供翻譯
translate-never-caption = 除了 { $language } 之外，您還閱讀的語言。
translate-add = 新增
translate-services = 翻譯來源
translate-services-caption = 依此順序嘗試：第一個認得郵件語言的來源負責翻譯。加密郵件絕不會傳送到任何地方。
translate-pill-on-device = 在這部裝置上
translate-pill-sends = 將郵件傳送給 { $host }
translate-asks-first = 先詢問
translate-stop-allowing = 停止允許
translate-services-need-keys = 請在「設定 → 開發人員」（或 Picacho 的環境變數）中設定 { $variables }，以使用更多翻譯服務。
translate-models = Envoy Translate
translate-own-models = 優先使用
translate-own-models-caption = 在使用系統翻譯和服務之前，先以 Envoy Translate 在這部裝置上翻譯。
translate-models-caption = 每個下載的語言都能翻譯成 { $language }，大小約 80 MB。
translate-download-language = 下載語言
translate-language-size = { $language } · { $size }
translate-none-downloaded = 尚未下載任何語言。
translate-no-models-into = Envoy Translate 目前還不能翻譯成 { $language }。
translate-no-models-here = 這個版本的 Picacho 目前沒有可下載的 Envoy Translate 模型。
translate-model-downloading = 下載中… { $percent }%
translate-delete = 刪除
translate-models-credit = Picacho 自家的翻譯模型，在這部裝置上執行。以 Helsinki-NLP 的 OPUS-MT（Apache-2.0）和 HPLT 專案的（CC-BY-4.0）模型為基礎建置，並由 Picacho 轉換為 8 位元。
translate-local-ai-link = 本機 AI 設定
translate-mb = { $mb } MB

translate-local-ai-off = 已關閉。Envoy Translate（Picacho 自家的翻譯模型）會在這部裝置上翻譯郵件，並依語言下載。
translate-local-ai-none = 尚未下載任何 Envoy Translate 語言。
translate-local-ai-downloaded = 已下載 { $count } 種語言，{ $size } MB
translate-open-settings = 翻譯設定
