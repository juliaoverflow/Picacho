# Picacho in Traditional Chinese: a community translation of locales/en/diagnostics.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

diagnostics-title = 同步診斷
diagnostics-intro = Picacho 與每個帳號的伺服器之間的連線情況：伺服器聲明支援的功能（以及定義這些功能的 RFC）、連線如何受到保護，以及最近的同步結果。
diagnostics-no-accounts = 新增帳號後即可查看其診斷。
diagnostics-loading = 正在載入…
diagnostics-refresh = 重新整理
diagnostics-copy-summary = 拷貝摘要
diagnostics-summary-copied = 已拷貝摘要，不含密碼、權杖或你的地址
diagnostics-overview = 概覽
diagnostics-provider = 服務商
diagnostics-sign-in = 登入
diagnostics-sign-in-password = 密碼
diagnostics-sign-in-oauth = 在瀏覽器中登入（OAuth）
diagnostics-sign-in-kerberos = Kerberos
diagnostics-sign-in-certificate = 用戶端憑證
diagnostics-sign-in-app-password = App 專用密碼
diagnostics-last-success = 上次成功同步
diagnostics-never = 從未
diagnostics-last-error = 上次錯誤
diagnostics-none = 無
diagnostics-runs = 最近的同步和傳送
diagnostics-failures = 失敗
diagnostics-failing-now = 連續失敗
diagnostics-median = 一般同步時間
diagnostics-slowest = 最慢的同步
diagnostics-servers = 伺服器
diagnostics-role-incoming = 收件
diagnostics-role-outgoing = 寄件
diagnostics-role-api = 郵件 API
diagnostics-role-identity = { $address } 的寄件
diagnostics-role-other = 也連線過
diagnostics-security-tls = TLS
diagnostics-security-starttls = STARTTLS
diagnostics-last-connection = 上次連線
diagnostics-not-connected-yet = 尚未記錄到連線。Picacho 下次連線時會記錄。
diagnostics-handshake-failed = TLS 交握失敗：{ $error }
diagnostics-verified = 憑證已驗證
diagnostics-by-exception = 已透過憑證例外接受
diagnostics-client-certificate = 已出示你的用戶端憑證
diagnostics-seen = 記錄於 { $when }
diagnostics-certificate = 憑證
diagnostics-issued-by = 簽發者：{ $issuer }
diagnostics-valid-until = 有效期至 { $date }
diagnostics-expired = 已於 { $date } 過期
diagnostics-capabilities = 功能
diagnostics-not-heard-yet = 尚不清楚。Picacho 下次登入時會記錄。
diagnostics-sasl = 提供的登入方式
diagnostics-detail-greeting = 問候語
diagnostics-detail-before-sign-in = 僅登入前
diagnostics-detail-software = 伺服器軟體
diagnostics-detail-push = 推播
diagnostics-recent-syncs = 最近的同步
diagnostics-no-runs = 尚無同步記錄。
diagnostics-run-sync = 同步
diagnostics-run-send = 傳送
diagnostics-run-ok = 完成
diagnostics-run-retried = 嘗試了兩次
diagnostics-checks = 安全檢查
diagnostics-checks-caption = 連線到每台伺服器以查看其 TLS 和憑證，並向 DNS 查詢其 DANE 記錄，以及你電子郵件網域的 MX、MTA-STS 和 TLS-RPT 記錄。除此所需外不傳送任何內容：不傳送密碼，也不傳送郵件。
diagnostics-run-checks = 執行檢查
diagnostics-checking = 正在檢查…
diagnostics-checked-at = 檢查於 { $when }
diagnostics-refused = 已拒絕：{ $error }
diagnostics-problems = 問題
diagnostics-chain = 伺服器出示的憑證
diagnostics-dnssec-secure = 已用 DNSSEC 簽署
diagnostics-dnssec-insecure = 未用 DNSSEC 簽署
diagnostics-dnssec-bogus = DNSSEC 驗證失敗
diagnostics-dane-none = 沒有 TLSA 記錄
diagnostics-dane-unsigned = 有 TLSA 記錄，但未用 DNSSEC 簽署，因此無效
diagnostics-dane-bogus = TLSA 記錄未通過 DNSSEC 驗證
diagnostics-dane-matched = 與伺服器的憑證相符（{ $record }）
diagnostics-dane-mismatch = 沒有 TLSA 記錄與伺服器的憑證相符
diagnostics-dane-unusable = 沒有任何 TLSA 記錄屬於 DANE 定義的類型
diagnostics-dane-not-compared = 無法查看伺服器的憑證以進行比較
diagnostics-domain = 電子郵件網域 { $domain }
diagnostics-domain-caption = 其他伺服器如何將郵件投遞給你。
diagnostics-mx = 郵件伺服器（MX）
diagnostics-mx-none = 沒有 MX 記錄
diagnostics-mta-sts-none = 未發布 MTA-STS 政策
diagnostics-mta-sts-no-policy = 已發布 MTA-STS 記錄，但找不到其政策
diagnostics-mta-sts-enforce = 強制執行
diagnostics-mta-sts-testing = 僅測試
diagnostics-mta-sts-off = 已關閉
diagnostics-mta-sts-covers-all = 政策列出了所有 MX 主機
diagnostics-mta-sts-uncovered = 政策未列出這些 MX 主機：{ $hosts }
diagnostics-tls-rpt-none = 不要求 TLS 報告
diagnostics-mx-dane-usable = 受 DANE 保護
diagnostics-mx-dane-none = 沒有可用的 DANE 記錄
diagnostics-rejections = 最近拒絕的憑證
diagnostics-export-title = 診斷套件
diagnostics-export-caption = 用於附在錯誤回報中的 ZIP 檔：本頁為每個帳號顯示的內容、你執行的檢查，以及 Picacho 自己的記錄訊息。不包含密碼、權杖、你的地址和姓名、檔案夾名稱以及任何郵件。
diagnostics-export = 匯出已去識別化的診斷套件
diagnostics-exported = 已儲存診斷套件
diagnostics-clear-title = 清除已記錄的診斷
diagnostics-clear-caption = 忘記每個帳號已記錄的同步以及得知的伺服器資訊。之後的同步會重新記錄。
diagnostics-clear-body = 每個帳號已記錄的同步、錯誤以及得知的伺服器資訊都會被忘記。你的郵件和設定不會改變。
diagnostics-clear = 清除
diagnostics-cleared = 已清除記錄的診斷

diagnostics-health-mx-null = 不接收郵件（空 MX）
diagnostics-health-spf-none = 沒有 SPF 記錄：收件方無法判斷哪些伺服器可以代表此網域寄信
diagnostics-health-spf-lookups-ok = DNS 查詢：{ $n } 次（收件方最多追蹤 10 次）
diagnostics-health-spf-lookups = DNS 查詢：{ $n } 次；收件方只追蹤 10 次，其餘判為失敗
diagnostics-health-spf-neutral-all = 以「?all」結尾：其他伺服器的郵件為中立，而非失敗
diagnostics-health-spf-several = 有多筆 SPF 記錄：收件方會將其全部判為失敗
diagnostics-health-spf-ptr = 使用了「ptr」，收件方被要求不要依賴它
diagnostics-health-spf-no-all = 結尾沒有「-all」或「~all」：其他伺服器的郵件為中立
diagnostics-health-spf-pass-all = 「+all」會讓任何伺服器通過
diagnostics-health-spf-missing-include = 包含了 { $domain }，但它沒有發布 SPF 記錄
diagnostics-health-spf-unknown = 收件方無法讀取「{ $term }」
diagnostics-health-dkim-none = 找不到 DKIM 金鑰（已嘗試選擇器：{ $n } 個，來自你的郵件、其 DMARC 報告和常用選擇器）
diagnostics-health-dkim-broken = { $selector }：無法讀取金鑰
diagnostics-health-dkim-revoked = { $selector }：已撤銷（空金鑰）
diagnostics-health-dkim-testing = { $selector }：測試中（t=y），其簽章視為未簽署
diagnostics-health-dkim-short = { $selector }：{ $bits } 位元 RSA 強度不足；請使用 2048 位元
diagnostics-health-dkim-key = { $selector }：{ $kind }，{ $bits } 位元
diagnostics-health-dkim-reports = 簽章失敗的報告寄至 { $to }（占失敗簽章的 { $percent }%）
diagnostics-health-dkim-reports-no-address = _report._domainkey 記錄未指明地址（ra=），因此不會寄送報告
diagnostics-health-dkim-reports-unusable = _report._domainkey 記錄無法讀取或有多筆，因此不會寄送報告
diagnostics-health-dmarc-none = 沒有 DMARC 政策：收件方自行決定如何處理未通過的郵件
diagnostics-health-dmarc-invalid = DMARC 記錄沒有指定有效政策（p=）
diagnostics-health-dmarc-policy = 對 { $percent }% 未通過的郵件採用「{ $policy }」政策，發布於 { $at }
diagnostics-health-dmarc-policy-at = 採用「{ $policy }」政策，發布於 { $at }
diagnostics-health-dmarc-testing = 處於測試模式（t=y）：接收方會採用低一級的政策
diagnostics-health-dmarc-pct = pct={ $percent } 已不再屬於 DMARC：請用 t=y 測試政策
diagnostics-health-dmarc-monitor = 「p=none」僅做監測：報告無誤後請提升為 quarantine 或 reject
diagnostics-health-dmarc-no-reports = 未要求彙總報告（rua）
diagnostics-health-dmarc-reports = 彙總報告寄至 { $to }
diagnostics-health-dmarc-unauthorized = { $to } 未同意接收此網域的報告，因此收件方不會寄給它
diagnostics-health-tls-rpt = 報告寄至 { $to }
diagnostics-health-bimi-none = 沒有 BIMI 記錄
diagnostics-health-bimi-not-eligible = 只有 DMARC 政策對 100% 郵件採用 quarantine 或 reject 時才會顯示標誌
diagnostics-health-bimi-location = 標誌位址必須是指向 SVG 檔案的 HTTPS 連結
diagnostics-health-bimi-no-certificate = 沒有商標憑證（a=）：沒有它，Gmail 和 Apple Mail 不會顯示標誌
diagnostics-health-bimi-verified = { $holder } 的驗證商標憑證（VMC），有效期限至 { $until }
diagnostics-health-bimi-common = { $holder } 的一般商標憑證（CMC），有效期限至 { $until }
diagnostics-health-bimi-certificate-failed = 商標憑證驗證未通過：{ $error }
diagnostics-health-wkd-advanced = 進階方式
diagnostics-health-wkd-direct = 直接方式
diagnostics-health-wkd-key = 為 { $email } 提供金鑰 { $fingerprint }（{ $method }）
diagnostics-health-wkd-no-key = 已設定 Web 金鑰目錄（{ $method }），但沒有為 { $email } 提供可用的金鑰
diagnostics-health-wkd-none = 沒有 Web 金鑰目錄：聯絡人無法透過你的網域找到你的 OpenPGP 金鑰
diagnostics-health-dnsbl-listed = { $subject } 在 { $list } 上：使用它的收件伺服器會拒收其郵件或將其歸為垃圾郵件
diagnostics-health-dnsbl-clear = 不在 { $lists } 上
diagnostics-health-dnsbl-checked = 已檢查：{ $subjects }
diagnostics-health-dnsbl-unusable = { $lists } 未透過你的 DNS 伺服器正確回應，因此未檢查
diagnostics-health-dnsbl-nothing = 沒有可檢查的公開位址
diagnostics-tab = 同步診斷
diagnostics-record = 記錄同步診斷
diagnostics-record-caption-off = 關閉：不記錄有關你的伺服器、連線或同步的任何資訊。開啟後，可以查看之後伺服器支援的功能、連線如何受到保護以及同步結果，並匯出用於錯誤回報的診斷套件。
diagnostics-record-caption-on = 開啟：Picacho 會記錄其連線和同步的情況，僅儲存在這台電腦上（從不同步）。關閉後會忘記所有記錄。
diagnostics-pim = 行事曆和聯絡人
diagnostics-pinned = 憑證已驗證且與釘選值相符
diagnostics-run-drafts = 草稿
diagnostics-run-calendar = 行事曆
diagnostics-run-contacts = 聯絡人
diagnostics-dns-reason =
    { $code ->
        [0] 其他錯誤
        [1] 不支援的 DNSSEC 金鑰類型
        [2] 不支援的 DNSSEC 摘要類型
        [3] 過期的回應
        [4] 回應已被政策取代
        [5] 無法檢查 DNSSEC
        [6] DNSSEC 驗證失敗
        [7] DNSSEC 簽章已過期
        [8] DNSSEC 簽章尚未生效
        [9] 缺少 DNSSEC 金鑰
        [10] 缺少 DNSSEC 簽章
        [11] DNSSEC 金鑰不適用於區域
        [12] 缺少 DNSSEC 證明
        [13] 已記錄的錯誤
        [14] 伺服器尚未就緒
        [15] 遭伺服器營運者封鎖
        [16] 因外部命令遭封鎖
        [17] 遭你要求的過濾器封鎖
        [18] 不允許查詢此伺服器
        [19] 名稱不存在的過期回應
        [20] 伺服器不負責此網域
        [21] 不支援的查詢
        [22] 無法連線到網域的名稱伺服器
        [23] 網路錯誤
        [24] 網域的資料無法使用
        [25] DNSSEC 簽章在生效前就過期
        [26] 查詢過早
        [27] 不支援的 NSEC3 疊代次數
        [28] 無法遵循所要求的政策
        [29] 由伺服器產生的回應
        [30] 無效的記錄類型
        [31] 查詢過多
        [32] 配額已用完
        [33] 此網域已關閉 DNSSEC
        [34] 此網域需要較新的 DNS
        [35] 遭另一部 DNS 伺服器封鎖
       *[other] 不明原因
    }
diagnostics-dns-says = DNS 伺服器的說明：{ $reason }（代碼 { $code }）
diagnostics-dns-says-more = DNS 伺服器的說明：{ $reason }（代碼 { $code }），「{ $text }」

diagnostics-health-caa-none = 沒有 CAA「issuemail」記錄：任何憑證機構都可以為其地址簽發 S/MIME 憑證

# $issuers: certificate authorities, by domain; $at: the domain whose record it is
diagnostics-health-caa-issuers = 根據 { $at }，只有 { $issuers } 可以為其地址簽發 S/MIME 憑證

diagnostics-health-caa-nobody = 根據 { $at }，任何憑證機構都不能為其地址簽發 S/MIME 憑證
