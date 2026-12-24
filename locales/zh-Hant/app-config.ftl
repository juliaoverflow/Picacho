# Picacho in Traditional Chinese: a community translation of locales/en/app-config.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

developer-title = 開發者
app-config-title = 設定值
app-config-explained = 登入註冊資訊、伺服器和服務金鑰，通常在建置 Picacho 時從 .env 編譯進去。每個欄位一開始是建置時的值，或 Picacho 讀取的環境值；你在此儲存的值會取而代之，按「使用預設值」即可還原。
app-config-applies = 新的登入和請求會立即使用已儲存的值。已新增的帳號會繼續使用登入時的註冊資訊，直到重新登入為止。
app-config-secrets = 在此儲存的內容保存在系統鑰匙圈中，而非 Picacho 的資料庫，也不會包含在備份中。

## 在 Picacho 以外變更

app-config-outside-notice = 開發者設定值在 Picacho 以外被變更。在「設定 → 開發者」檢閱之前不會使用。
app-config-outside-warning = 鑰匙圈中的開發者設定值在 Picacho 以外被變更。在你選擇之前，Picacho 會使用預設值。只有在這些值是你自己變更的情況下才使用它們：它們決定登入、權杖和郵件的傳送位置。
app-config-outside-removed = 已儲存的設定值已從鑰匙圈中移除。
app-config-outside-empty = （空白）
app-config-outside-accept = 使用這些值
app-config-outside-discard = 捨棄

## 群組

app-config-group-google = Google
app-config-group-microsoft = Microsoft
app-config-group-fastmail = Fastmail
app-config-group-dropbox = Dropbox（大型附件）
app-config-group-pinal = Pinal
app-config-group-push-relay = 推播中繼（自行架設）
app-config-group-proton = Proton Mail
app-config-group-proton-push = Proton 推播通知
app-config-group-proton-pass = Proton Pass
app-config-group-firebase = Firebase（Proton 推播）
app-config-group-translation = 翻譯服務
app-config-group-local-ai = 本機 AI 模型

## 值

app-config-google-client-id = OAuth 用戶端 ID
app-config-google-client-secret = OAuth 用戶端密鑰
app-config-microsoft-client-id = Entra 應用程式（用戶端）ID
app-config-fastmail-client-id = OAuth 用戶端 ID
app-config-dropbox-app-key = 應用程式金鑰
app-config-pinal-accounts = Pinal Accounts 伺服器
app-config-pinal-client-id = OAuth 用戶端 ID
app-config-pinal-mail-domains = 郵件網域（以逗號分隔）
app-config-pinal-imap = IMAP 伺服器（主機:連接埠）
app-config-pinal-smtp = SMTP 伺服器（主機:連接埠）
app-config-pinal-mail-api = 零存取郵件的郵件 API（地址）
app-config-push-relay = 即時通知的推播中繼（地址）
app-config-proton-app-token = 應用程式名稱權杖
app-config-proton-app-version = 應用程式版本
app-config-proton-app-platform = 平台覆寫
app-config-proton-push-app-token = 應用程式名稱權杖
app-config-proton-push-app-version = 應用程式版本
app-config-proton-push-app-platform = 平台
app-config-proton-pass-app-token = 應用程式名稱權杖
app-config-proton-pass-app-version = 應用程式版本
app-config-proton-pass-app-platform = 平台
app-config-fcm-api-key = Web API 金鑰
app-config-fcm-app-id = Android 應用程式 ID
app-config-fcm-project-id = 專案 ID
app-config-fcm-sender-id = 寄件者 ID（專案編號）
app-config-fcm-package = Android 套件名稱
app-config-fcm-cert-sha1 = 簽署憑證 SHA-1
app-config-fcm-vapid-key = Web 推播 VAPID 金鑰
app-config-deepl-api-key = DeepL API 金鑰
app-config-libretranslate-api-key = LibreTranslate API 金鑰（自架且未設定金鑰的伺服器不需要）
app-config-libretranslate-url = LibreTranslate 伺服器
app-config-models-url = 模型下載來源（以已發布的檔案檢查）
app-config-local-models = 未發布模型的資料夾

app-config-local-fonts = 未發布的表情符號字型資料夾

## 各個值的來源

app-config-source-default = { $variable } · 預設值
app-config-source-default-none = { $variable } · 未設定
app-config-source-fallback = { $variable } · 未設定，因此{ $fallback }
app-config-source-settings = { $variable } · 在此設定
app-config-source-off = { $variable } · 已在此關閉
app-config-use-default = 使用預設值

## 儲存

app-config-save = 儲存
app-config-saving = 正在儲存…
app-config-saved = 設定值已儲存
app-config-unchanged = 沒有變更
app-config-invalid-text = 不能包含換行或其他控制字元。
app-config-invalid-url = 不是 http 或 https 地址。
app-config-invalid-dropbox-app-key = 不是 Dropbox 應用程式金鑰（應為字母和數字）。
app-config-invalid-server = 不是主機和連接埠，例如 mail.example.com:993。
app-config-invalid-push-relay = 不是主機後面沒有其他內容的 https 地址（僅此裝置可用 http）。

app-config-invalid-libretranslate-url = 不是 https 地址（僅這部裝置可用 http），或包含使用者名稱、密碼、查詢字串或片段。
app-config-unknown = 不是「設定」可設定的值。

## 開發者：診斷

developer-diagnostics-title = 診斷
developer-diagnostics = 診斷摘要
developer-diagnostics-caption = Picacho 的版本、建置和平台，以及每個設定值的來源，不含值、地址或資料夾：可貼到錯誤回報中。
developer-copy-diagnostics = 拷貝
developer-diagnostics-copied = 診斷資訊已拷貝
developer-logs = 記錄
developer-logs-caption = 視窗和背景程序寫入的最後幾行。只有在 Picacho 不是從終端機啟動時才會保留記錄。
developer-refresh-logs = 重新整理
developer-open-folder = 開啟
developer-log-none = 目前沒有記錄。
developer-log-empty = 記錄是空的。
developer-couldnt-open-folder = 無法開啟資料夾：{ $error }

## 開發者：資料位置

developer-locations-title = 資料位置
developer-location-data = 資料（帳號、郵件快取、資料庫）
developer-location-settings = 設定（settings.json、快速鍵、主題）
developer-location-state = 視窗狀態（state.json）
developer-location-cache = 快取（可安全刪除）
developer-location-models = 本機 AI 模型
developer-location-logs = 記錄
developer-location-profiles = 其他設定檔
developer-location-keychain = 鑰匙圈服務
developer-location-keychain-caption = 密碼、權杖和開發者設定值以此名稱保存在系統鑰匙圈中。

## 開發者：手機版面預覽

developer-preview-title = 手機版面預覽
developer-preview = 顯示手機版面
developer-preview-caption-set = 已在此選擇。下次啟動 Picacho 時生效。
developer-preview-caption-env-on = 預設為開啟（PICACHO_MOBILE）。下次啟動 Picacho 時生效。
developer-preview-caption-env-off = 預設為關閉（PICACHO_MOBILE）。下次啟動 Picacho 時生效。
developer-preview-top = 上方留白（點）
developer-preview-bottom = 下方留白（點）
developer-preview-inset-caption = 留空：{ $points }，即預設值。
developer-preview-saved = 已儲存。下次啟動 Picacho 時生效。
developer-preview-bad-inset = 上方和下方的留白都必須是 0 到 200 之間的點數。

## 開發者：子分頁

developer-tab-general = 一般
developer-tab-logs = 記錄
developer-logs-title = 記錄

app-config-group-tuta = Tuta Mail
app-config-tuta-client-version = 用戶端版本
app-config-tuta-client-name = 用戶端名稱
app-config-tuta-platform = 平台覆寫
app-config-tuta-api = API 伺服器
app-config-tuta-mail-namespace = 郵件命名空間
app-config-tuta-system-sender = 系統寄件者
app-config-invalid-mail-namespace = 不全是小寫字母。
app-config-invalid-address = 不是電子郵件地址。
app-config-invalid-tuta-platform = 不是 linux、macos、windows、android、ios 或 web。
