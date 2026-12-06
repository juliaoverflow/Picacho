# Picacho in Traditional Chinese: a community translation of locales/en/local-ai.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

local-ai-hide-code = 隱藏驗證碼
local-ai-show-code = 顯示驗證碼
local-ai-copy-code = 拷貝驗證碼
local-ai-this-messages-sign-in-code-is = 這封郵件的登入驗證碼已顯示。
local-ai-this-messages-sign-in-code-is-2 = 這封郵件的登入驗證碼已隱藏。
local-ai-code-copied = 驗證碼已拷貝
local-ai-code-copied-cleared-after = 驗證碼已拷貝。{ $minutes } 分鐘後會從剪貼簿清除。
local-ai-code-not-copied = 這看起來不像登入驗證碼，因此未拷貝。請顯示驗證碼後自行拷貝。
local-ai-the-code-model-isnt-ready = 登入驗證碼模型尚未就緒，因此無法找出驗證碼。請顯示驗證碼後自行拷貝。
local-ai-picacho-forgot-which-replies-you-chose = Picacho 已忘記你選用和拒絕的回覆
local-ai-deleted-the = 已刪除{ $to_lowercase }
local-ai-try-again = 再試一次
local-ai-local-ai = 本機 AI
local-ai-turning-this-off-deletes-every-model = 關閉此功能會刪除它下載的所有模型。
local-ai-features = 功能
local-ai-hide-sign-in-codes = 隱藏登入驗證碼
local-ai-find-two-factor-verification-and-sign = 在主旨和通知中，將登入驗證碼顯示為 { $b }{ $b }{ $b }{ $b }{ $b }{ $b }。需下載 { $size }。
local-ai-understand-typed-dates = 理解輸入的日期
local-ai-type-when-to-snooze-a-message = 可用「明天 6 點」之類的詞語延後郵件或稍後寄出。需下載 { $size }。
local-ai-find-tracking-numbers = 找出追蹤編號
local-ai-confirm-the-tracking-numbers-found-in = 更準確地找出追蹤編號。需下載 { $size }。
local-ai-suggest-replies = 建議回覆
local-ai-offer-a-few-short-replies-under = 在收到的郵件下方提供幾個簡短的回覆。需下載 { $size }。
local-ai-picacho-remembers-which-suggested-replies-you = Picacho 會記住你選用的建議回覆。
local-ai-picacho-remembers-which-suggested-replies-you-2 = Picacho 會記住你選用的建議回覆，以及你拒絕的 { $hidden } 個。
local-ai-forget = 忘記
local-ai-models = 模型
local-ai-on-this-computer = 這部裝置上有 { $size }。
local-ai-installing = 正在安裝…
local-ai-downloading-of = 正在下載… { $percent }%，共 { $size }
local-ai-installed = 已安裝 · { $size }
local-ai-not-installed-download = 未安裝 · 需下載 { $size }
local-ai-used-by = { $detail } · 用於{ $features }
local-ai-delete-model = @刪除模型
local-ai-delete-the = 要刪除 { $model }（{ $size }）嗎？
local-ai-deleting-it-turns-off-these-features = 刪除後會關閉以下功能：
local-ai-turning-the-feature-on-again-downloads = 再次開啟此功能時會重新下載模型。
local-ai-cancel = 取消
local-ai-delete = 刪除
local-ai-delete-model-2 = 刪除模型
local-ai-mb = { $mb } MB
local-ai-sort-the-inbox = 分類收件匣
local-ai-sort-the-inbox-caption = 規則無法確定時，由 { $size } 的模型閱讀每封郵件的寄件人、主旨和預覽，以選擇其收件匣類別，並從你移動的郵件中學習
local-ai-semantic-search = 依語意搜尋
local-ai-semantic-search-caption = { $size } 的模型會找出與你搜尋內容相關的郵件，而不只是含有那些字詞的郵件：搜尋「去年秋天的航班確認」，就能找到航空公司在十月寄來的訂位通知。每封郵件的主旨和文字只會在背景讀取一次
local-ai-semantic-ready =
    { $count ->
        [one] { $shown } 封郵件可依語意搜尋。
       *[other] 全部 { $shown } 封郵件都可依語意搜尋。
    }
local-ai-semantic-indexing = 正在讀取郵件以供語意搜尋：{ $done } / { $shown }…
local-ai-picacho-learned-from-messages-you-moved = Picacho 已從你移到其他類別的 { $count } 封郵件中學習。
local-ai-picacho-forgot-how-you-sorted = Picacho 已忘記從你移動的郵件中學到的內容。
local-ai-translation = 翻譯
local-ai-ocr-text-in-pictures = 圖片中的文字
local-ai-ocr-read-text-in-pictures = 讀取圖片和掃描檔中的文字
local-ai-ocr-read-text-in-pictures-caption = 圖片附件和掃描的 PDF 會由這部裝置上的 Tesseract 讀取，讓搜尋能找到其中的字詞。不會下載任何內容，也不會有任何資料離開這部裝置；已在這裡的郵件會在背景讀取。
local-ai-ocr-looking = 正在尋找 Tesseract…
local-ai-ocr-found = Tesseract { $version }，讀取 { $languages }。
local-ai-ocr-not-found = 尚未安裝 Tesseract。請使用套件管理員（tesseract-ocr）、Homebrew（brew install tesseract）或其 Windows 安裝程式安裝，然後重新啟動 Picacho，或在 { $variable } 中指定程式。

## 設定 → 本機 AI → 寫作協助（src/display/compose_assist.rs）

local-ai-writing-help = 寫作協助
local-ai-writing-help-me-write = 協助我寫作
local-ai-writing-help-me-write-caption = 在撰寫視窗中建議回覆、把筆記寫成完整郵件、調整草稿的語氣並校對。在這部裝置上執行：你寫的內容不會傳送到任何地方，也不會被保留。在你要求之前不會執行任何動作。
local-ai-writing-who = 由誰協助
local-ai-writing-checking = 正在檢查這部裝置有什麼可用…
local-ai-writing-ready = { $service } 可協助以{ $language }寫作。
local-ai-writing-plan-download = 請在下方下載 { $model }，以取得{ $language }寫作協助。
local-ai-writing-unavailable = 這部裝置上沒有可協助以{ $language }寫作的功能。
local-ai-writing-replies-on-open = 開始回覆時建議回覆內容
local-ai-writing-replies-on-open-caption = 當你回覆郵件但還沒寫任何內容時，建議幾個簡短的回覆。每次建議都會在這部裝置上執行模型。
