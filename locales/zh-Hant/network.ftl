# Picacho in Traditional Chinese: a community translation of locales/en/network.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

## 透過代理伺服器連線

sync-proxy-connection-failed = 連線失敗：{ $error }
sync-proxy-auth-required = 代理伺服器要求使用者名稱和密碼
sync-proxy-auth-rejected = 代理伺服器不接受這組使用者名稱和密碼
sync-proxy-refused = 代理伺服器拒絕了連線：{ $reason }
sync-proxy-garbled = Picacho 無法理解代理伺服器的回應
sync-proxy-unsendable = 無法將伺服器的名稱或認證資料傳送給代理伺服器
sync-proxy-closed-early = 代理伺服器關閉了連線
sync-proxy-timed-out = 逾時
sync-proxy-proxy-unresolved = 無法解析代理伺服器的名稱
sync-proxy-unresolved = 無法解析 { $host }
sync-proxy-inside = { $host } 會連到這部裝置或其網路，而這個連線不得連到那裡
sync-proxy-could-not-connect = 無法連線到 { $host }:{ $port }：{ $error }
sync-proxy-proxied-inside = 未透過代理伺服器連線到 { $host }，因為它可能連到這部裝置或其網路（請見設定 → 閱讀）
sync-proxy-through-failed = 無法透過代理伺服器 { $proxy } 連線到 { $host }:{ $port }：{ $error }
sync-proxy-unsupported = 代理伺服器 { $proxy } 是透過 TLS 連線，而郵件連線無法使用這種方式

## SOCKS 回應（RFC 1928）

sync-proxy-socks-general-failure = 一般失敗
sync-proxy-socks-not-allowed = 依其規則不允許
sync-proxy-socks-network-unreachable = 網路無法連線
sync-proxy-socks-host-unreachable = 伺服器無法連線
sync-proxy-socks-connection-refused = 伺服器拒絕了連線
sync-proxy-socks-ttl-expired = 連線在途中逾期
sync-proxy-socks-command-not-supported = 不支援連線
sync-proxy-socks-address-not-supported = 不支援這種位址
sync-proxy-socks-code = 回應 { $code }

## 代理伺服器自動設定（PAC）檔案

sync-proxy-pac-bad-url = PAC 檔案的位址必須以 http://、https:// 或 file:// 開頭。
sync-proxy-pac-too-large = PAC 檔案超過 1 MB。
sync-proxy-pac-unreadable = PAC 檔案不是有效的 JavaScript：{ $error }
sync-proxy-pac-no-function = PAC 檔案沒有 FindProxyForURL 函式。
sync-proxy-pac-too-slow = PAC 檔案回應的時間太久。
sync-proxy-pac-timed-out = PAC 檔案未能及時回應。
sync-proxy-pac-busy = PAC 檔案正忙於回應其他要求。
sync-proxy-pac-wedged = PAC 檔案已停止回應。
sync-proxy-pac-stopped = PAC 檔案的工作程序已停止。
sync-proxy-pac-failed = 無法使用 PAC 檔案：{ $error }

## 設定的檢查

sync-proxy-problem-host = 請輸入代理伺服器的伺服器名稱或位址。
sync-proxy-problem-port = 請輸入代理伺服器的連接埠（1–65535）。
sync-proxy-problem-user = 使用者名稱太長，或含有代理伺服器無法接受的字元（HTTP 代理伺服器的使用者名稱不能含有冒號）。
sync-proxy-problem-password = 密碼太長（最多 255 位元組），或含有換行。
sync-proxy-problem-tor-host = 請輸入 Tor 監聽的位址，例如 127.0.0.1。
sync-proxy-problem-tor-port = 請輸入 Tor 的 SOCKS 連接埠：9050，Tor Browser 則是 9150。
sync-proxy-problem-pac-url = 請輸入 PAC 檔案的位址，以 http://、https:// 或 file:// 開頭。
sync-proxy-problem-bypass = 要直接連線的伺服器清單太長，或含有換行或其他控制字元。

## 設定的測試

sync-proxy-test-through = 已透過 { $proxy } 連線到 { $server }。
sync-proxy-test-direct = 已直接連線到 { $server }（這些設定不會對它使用代理伺服器）。
sync-proxy-test-reached = 已連上 { $proxy } 的代理伺服器。請新增帳號，以測試透過它的完整連線。
sync-proxy-test-unreachable = 無法連上 { $proxy } 的代理伺服器：{ $error }
sync-proxy-test-pac-loaded = 已載入 PAC 檔案。請新增帳號，以測試透過它的完整連線。
sync-proxy-test-nothing = 這些設定沒有使用自己的代理伺服器。

## 設定 → 網路

network-proxy = 代理伺服器
network-explained = Picacho 對網路服務的連線，以及（除非你關閉）對郵件伺服器的連線，都可以透過代理伺服器。這部裝置上的伺服器（例如 Proton Mail Bridge）一律直接連線。
network-mode-system = 系統
network-mode-direct = 不使用代理伺服器
network-mode-manual = 手動
network-mode-tor = Tor
network-mode-pac = 自動（PAC）
network-system-web = 網頁要求使用系統的代理伺服器：{ $proxy }。
network-system-web-none = 系統沒有為網頁要求設定代理伺服器。
network-system-mail = 郵件伺服器使用 ALL_PROXY 中的代理伺服器：{ $proxy }。
network-system-mail-none = 郵件伺服器直接連線：未設定適用所有通訊協定的 ALL_PROXY（HTTP_PROXY 和 HTTPS_PROXY 僅用於網頁要求）。
network-direct-explained = 無論系統的代理伺服器設定為何，每個伺服器都直接連線。
network-kind = 類型
network-host = 伺服器
network-host-placeholder = proxy.example.com
network-port = 連接埠
network-user = 使用者名稱
network-password = 密碼
network-optional = 選填
network-password-kept = 已儲存密碼；留空即可保留。
network-password-forgotten = 儲存時會清除已儲存的密碼。
network-forget-password = 清除密碼
network-keep-password = 保留密碼
network-remote-dns = 透過代理伺服器查詢名稱
network-remote-dns-caption = 由代理伺服器尋找每個伺服器的位址，因此這部裝置的 DNS 不會得知 Picacho 連線到哪些伺服器。
network-bypass = 直接連線到
network-bypass-caption = 不經過代理伺服器的伺服器，以逗號分隔：名稱（名稱也涵蓋其子網域）、位址或範圍（例如 10.0.0.0/8），以及代表不含點的名稱的 <local>。
network-bypass-placeholder = intranet.example.com, 10.0.0.0/8, <local>
network-mail-too = 用於郵件伺服器
network-mail-too-caption = IMAP、POP3、SMTP 和 ManageSieve 也會透過代理伺服器連線，而不只是網頁要求。HTTP 代理伺服器必須允許對郵件連接埠使用 CONNECT。
network-tor-explained = Tor 必須在這部裝置上執行。每個連線都會經過它，每個伺服器各走獨立的線路，而且不會繞過它：如果 Tor 沒有執行，就無法連線。
network-tor-host = Tor 的位址
network-tor-port = SOCKS 連接埠
network-tor-port-caption = Tor 服務為 9050，Tor Browser 為 9150。
network-tor-privacy = 使用 Tor 時，Picacho 不會自行查詢名稱，因此不會檢查寄件人的 DKIM、SPF 和 DMARC 記錄，也不會檢查伺服器的 DANE 記錄。
network-pac-url = PAC 檔案位址
network-pac-url-caption = 你的網路所使用的代理伺服器自動設定檔（通常是 wpad.dat），位址為 http://、https:// 或 file://。一律直接擷取。
network-pac-credentials = 對於 PAC 檔案指定、且會詢問連線者身分的代理伺服器：
network-pac-last-error = PAC 檔案上次失敗：{ $error }。在它恢復正常前，Picacho 會直接連線。
network-test = 測試
network-testing = 正在測試…
network-save = 儲存
network-saving = 正在儲存…
network-saved = 已儲存網路設定。

sync-proxy-kerberos-not-through-tor = Kerberos 登入無法透過 Tor：系統的 Kerberos 會自行聯絡你的領域伺服器，而這會繞過 Tor。請在設定 → 網路中選擇其他設定，或以其他方式登入。
network-kerberos-tor = 以 Kerberos 登入的帳號不會透過 Tor 連線：系統的 Kerberos 會繞過 Tor 聯絡你的領域伺服器。
network-kerberos-direct = Kerberos 登入會依系統的 Kerberos 設定（krb5.conf，或 Windows 網域）詢問你的領域伺服器，而不是透過這個代理伺服器；郵件伺服器本身仍會透過它。
sync-proxy-pac-stopped-running = PAC 檔案已被停止：它執行太久或使用太多記憶體。
sync-proxy-pac-no-process = 無法啟動執行 PAC 檔案的處理程序：{ $error }

## 帳號自己的網路設定

network-applies-to = 設定對象
network-applies-to-profile = 所有帳號（設定檔）
network-account-own = { $account }（自己的設定）
network-account-explained = { $account } 可以不依設定檔，而用自己的方式連線：透過 Tor 或自己的代理伺服器，或直接連線到它的伺服器，其他帳號則繼續使用設定檔的設定。
network-accounts-own = 有自己設定的帳號：{ $accounts }。
network-mode-profile = 跟隨設定檔
network-account-follows = { $account } 使用設定檔的設定（{ $mode }）。
network-account-everything = 這個帳號的所有連線都走這條路：連線到郵件伺服器以及網頁請求。
network-proton-push-tor = Proton Mail 的推播通知不會透過 Tor 送達：它們經由 Firebase 自己的連線送達，會繞過 Tor。Picacho 會改為檢查新郵件。
sync-proxy-proton-push-not-through-tor = Proton Mail 的推播通知無法透過 Tor：它們經由 Firebase 自己的連線送達，會繞過 Tor。Picacho 會改為檢查新郵件。
sync-proxy-webview-cannot-follow = Proton 想確認是你本人，但在這裡無法用這些網路設定顯示它的驗證：它的視窗不能使用要求密碼的代理伺服器，在這個系統上也不能使用任何代理伺服器。請在設定 → 網路中選擇其他設定來登入，然後再改回這個設定。
network-set-by-organization = Picacho 的連線方式由你的組織設定，因此無法在此變更這些設定。
network-organization-default = 你的組織建議了這些設定；儲存你自己的設定會取代它們。

network-doh-explained = 透過加密服務查詢伺服器名稱，讓你的網路看不到 Picacho 連線到哪些伺服器。

network-doh-service = 服務

network-doh-off = 關閉（系統 DNS）

network-doh-custom = 自訂

network-doh-address = 位址

network-doh-address-caption = 服務的 https 位址，例如 https://dns.example/dns-query。

network-doh-tor = 開啟 Tor 時，由 Tor 查詢名稱。

network-encrypted-dns = 加密 DNS

network-dns-protocol = 通訊協定

network-dns-over-https = DNS over HTTPS

network-dns-over-tls = DNS over TLS

network-dot-address-caption = 服務名稱，連接埠不是 853 時附上連接埠，如 dns.example 或 dns.example:853。

network-dns-over-quic = DNS over QUIC

network-doh-network = 我的網路的 DNS 伺服器

network-doh-network-caption = 網路的 DNS 伺服器支援時加密，否則與「關閉」時一樣查詢。

network-dns-now-checking = 正在檢查你的網路支援什麼…

network-dns-now-encrypted = 目前已加密：由你的網路的 DNS 伺服器（{ $resolver }）透過 { $protocol } 查詢。

network-dns-now-not-offered = 目前未加密：你的網路的 DNS 伺服器沒有提供 Picacho 可用的加密連線。

network-dns-now-unverified = 目前未加密：你的網路的 DNS 伺服器提供加密，但 Picacho 無法確認該伺服器確實屬於它。

network-dns-now-local = 目前 Picacho 未加密：由這台電腦上的 DNS 伺服器回應，Picacho 無法判斷它是否加密。
