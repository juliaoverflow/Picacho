# Picacho in Traditional Chinese: a community translation of locales/en/certificates.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

## 讀取憑證

trust-not-a-certificate = 這不是 Picacho 能讀取的憑證。
trust-no-certificates-in-file = 在這個檔案中找不到任何憑證（PEM、DER 或 PKCS#7）。
trust-too-many-in-file = 一個檔案最多只能包含 { $n } 張憑證。
trust-file-too-large = { $file } 太大，不可能是憑證檔案。
trust-not-an-authority = 「{ $name }」不是憑證機構。若要接受單一伺服器本身的憑證，請在下方檢查該伺服器，並信任其憑證。
trust-authority-expired = 「{ $name }」已過期，因此無法為任何對象背書。
trust-too-many-authorities = Picacho 最多信任 { $n } 個自己的憑證機構。
trust-too-many-exceptions = Picacho 最多保留 { $n } 個伺服器例外。
trust-invalid-host = 請輸入伺服器的名稱或 IP 位址。
trust-invalid-port = 請輸入 1 到 65535 之間的連接埠。

## 連線

trust-hint-settings = 若要信任它，請前往「設定 → 網路 → 憑證」
trust-exception-mismatch = { $host }:{ $port } 顯示的憑證與你先前為它信任的憑證不同（SHA-256 { $found }）。如果伺服器的憑證已更換，請在「設定 → 網路 → 憑證」中重新檢查。
trust-exception-unverifiable-with-client-certificate = 你的用戶端憑證只會傳送給事先通過驗證的伺服器，而 { $host } 的憑證是以例外方式信任，無法單獨驗證（已過期，或不是自行簽署）；因此未連線。請索取可通過驗證的憑證，或在「設定 → 網路 → 憑證」中新增簽發該憑證的機構。
trust-no-certificate = 伺服器未提供任何憑證。
trust-encrypted-hello-refused = { $host } 拒絕了隱藏其名稱的連線（Encrypted Client Hello）。
trust-certificate-changed = { $host } 在第二次連線時顯示了不同的憑證；請再試一次
trust-unknown-destination = Picacho 無法判斷這個連線是要連到哪個伺服器
trust-handshake-failed = 無法建立安全連線：{ $error }
trust-starttls-refused = 伺服器未啟動加密：{ $said }
trust-starttls-garbled = 伺服器在加密前的回應，Picacho 無法理解。
trust-data-before-tls = 伺服器在加密開始前傳送了非預期的資料。

## 伺服器的連線方式

trust-upgrade = 加密
trust-upgrade-none = TLS
trust-upgrade-imap = IMAP STARTTLS
trust-upgrade-pop = POP3 STLS
trust-upgrade-smtp = SMTP STARTTLS
trust-upgrade-sieve = Sieve STARTTLS
trust-upgrade-ldap = LDAP StartTLS

## 憑證的問題

trust-problem-expired = 憑證已過期。
trust-problem-not-yet-valid = 憑證尚未生效。
trust-problem-self-signed = 憑證由自己背書（自行簽署），沒有受信任的機構為它背書。
trust-problem-unknown-issuer = 憑證是由不受信任的機構所簽發，或伺服器沒有傳送中間的憑證機構。
trust-problem-name-mismatch = 憑證所屬的名稱與這個伺服器的名稱不符。
trust-problem-other = 憑證無法通過驗證：{ $error }

## 設定

trust-authorities = 憑證機構
trust-authorities-explained = Picacho 除了信任系統信任的機構之外，還會信任這裡的機構，例如貴公司自己的根憑證。每個機構可以信任用於伺服器連線、S/MIME 簽章，或兩者皆是。系統的信任存放區不會變更。
trust-no-authorities = 無：Picacho 信任系統所信任的憑證機構。
trust-add-authority = 新增憑證機構…
trust-authority-caption = 由 { $issuer } 簽發 · 有效期限至 { $until } · { $fingerprint }…
trust-for-connections = 連線
trust-for-smime = S/MIME
trust-show-details = 詳細資料
trust-hide-details = 隱藏詳細資料
trust-remove = 移除
trust-remove-authority-title = 要停止信任這個憑證機構嗎？
trust-remove-authority-body = 只由「{ $name }」背書的伺服器和 S/MIME 簽署者將不再受到信任。
trust-authorities-added =
    { $n ->
        [0] 這些憑證機構原本就已受到信任。
        [one] 已信任一個憑證機構。
       *[other] 已信任 { $n } 個憑證機構。
    }
trust-authority-added = 已將「{ $name }」信任為憑證機構。
trust-authority-removed = 已不再信任這個憑證機構。
trust-saved = 已儲存。
trust-saving = 正在儲存…

trust-exceptions = 伺服器例外
trust-exceptions-explained = 這些伺服器的憑證雖然無法通過驗證（例如自行簽署的憑證），Picacho 仍會接受。每個例外只適用於一個伺服器與連接埠，以及該確切的憑證：如果伺服器顯示另一張憑證，Picacho 會拒絕連線。
trust-no-exceptions = 無。
trust-exception-caption = { $name } · 有效期限至 { $until } · SHA-256 { $fingerprint }
trust-remove-exception-title = 要移除這個例外嗎？
trust-remove-exception-body = Picacho 將再次照常驗證 { $host }:{ $port } 的憑證。
trust-exception-added = Picacho 接受 { $host }:{ $port } 的這張憑證。
trust-exception-removed = 已移除這個例外。

trust-examine-title = 檢查伺服器的憑證
trust-recent-explained = 最近因憑證而被拒絕：
trust-examine-explained = 在信任之前，先查看伺服器顯示的是哪張憑證，以及為何不受信任。除了啟動加密所需的資料外，不會傳送任何內容給伺服器。
trust-host = 伺服器
trust-host-placeholder = mail.example.com
trust-port = 連接埠
trust-examine = 檢查
trust-examining = 正在連線…
trust-dismiss = 關閉
trust-close = 關閉
trust-accepted-verified = Picacho 信任這張憑證：它通過了驗證。
trust-accepted-exception = Picacho 接受這張憑證：你已為它建立例外。
trust-refused = Picacho 不信任這張憑證：{ $error }
trust-chain = 簽發路徑：{ $names }
trust-this-certificate = 為此伺服器信任這張憑證
trust-its-authority = 信任其憑證機構「{ $name }」
trust-before-trusting = 只信任伺服器管理員向你確認過 SHA-256 指紋的憑證。否則，網路上的某人可能正在冒充該伺服器，以竊取你的郵件和密碼。
trust-subject = 簽發給
trust-issuer = 簽發者
trust-names = 名稱
trust-valid = 有效期間
trust-valid-range = { $from } 至 { $until }
trust-serial = 序號
trust-and-more = ，另有 { $n } 個
trust-managed-connections = 你的組織已將其設為連線可信任
trust-managed-smime = 你的組織已將其設為 S/MIME 可信任
trust-managed-both = 你的組織已將其設為連線和 S/MIME 可信任

trust-dane-mismatch = { $host }:{ $port } 出示的憑證不在其 DANE 記錄中，未連線。

trust-dane-records-bogus = { $host }:{ $port } 的 DANE 記錄未通過 DNSSEC 驗證，未連線。
