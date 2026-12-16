# Picacho in Traditional Chinese: a community translation of locales/en/server-extras.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

server-extras-show = 顯示
server-extras-save = 儲存
server-extras-remove = 移除
server-extras-cancel = 取消
server-extras-edit = 編輯
server-extras-check = 檢查
server-extras-folder-notes = 資料夾備註
server-extras-folder-notes-caption = 伺服器為此帳號的資料夾保存的備註，可在此處或其他郵件應用程式中撰寫。
server-extras-no-folder-has-a-note = 沒有任何資料夾有備註。
server-extras-junk-filter = 移到垃圾郵件時使用的篩選器
server-extras-junk-filter-caption = 每當郵件被移到垃圾郵件時，伺服器上執行的篩選器（以名稱指定），例如用來訓練伺服器垃圾郵件過濾功能的篩選器。
server-extras-junk-filter-now = 每當郵件被移到垃圾郵件時，伺服器會執行「{ $script }」。
server-extras-filter-name = 篩選器名稱
server-extras-write-the-filters-name = 請先輸入篩選器的名稱。
server-extras-junk-filter-saved = 現在會對移到垃圾郵件的郵件執行此篩選器。
server-extras-junk-filter-removed = 現在不會對移到垃圾郵件的郵件執行任何篩選器。
server-extras-saved-searches-on-the-server = 伺服器上的已儲存搜尋
server-extras-saved-searches-caption = 保存在此帳號伺服器上的搜尋，其他郵件應用程式也找得到：將您的已儲存搜尋拷貝到那裡，並從郵件列表的篩選選單對資料夾執行搜尋。
server-extras-copy-to-server = 拷貝到伺服器
server-extras-copied-searches = 已將 { $n } 個搜尋拷貝到伺服器。
server-extras-mail-waiting-at-a-relay = 在中繼站等候的郵件
server-extras-relay-caption = 適用於自身郵件伺服器並非隨時連線的網域：其郵件會在此帳號的寄信伺服器上等候。請輸入網域，並以逗號分隔。
server-extras-relay-domains-now = 寄給 { $domains } 的郵件會在此帳號的寄信伺服器上等候。
server-extras-relay-domains-saved = 已儲存中繼網域。
server-extras-ask-to-send-it = 要求傳送
server-extras-take-it-now = 立即接收
server-extras-the-relay-is-sending-it = 中繼站正在轉送等候中的郵件。
server-extras-took-relayed-mail = { $n ->
        [0] 沒有等候中的郵件。
       *[other] 已將 { $n } 封郵件接收到收件匣。
    }
server-extras-add-note = 新增備註
server-extras-note = 備註
server-extras-the-server-kept-no-note = 伺服器未保存此備註。
server-extras-read-again = 重新讀取
server-extras-no-searches-are-kept-on-the-server = 此帳號的伺服器上尚未保存任何搜尋。
server-extras-kept-search-in-menu = 伺服器上：{ $name }
server-extras-shared-search-in-menu = 伺服器上的共用搜尋：{ $name }
server-extras-shared-with-everyone = 與所有人共用
server-extras-the-server-kept-the-search = 伺服器未移除此搜尋。
server-extras-search-removed-from-the-server = 已從伺服器移除「{ $name }」。

server-extras-domain-health-for = { $domain } 的網域狀態
server-extras-domain-health-caption = 檢查讓其他郵件伺服器信任你網域的郵件並安全地向其投遞的 DNS 記錄：SPF、DKIM、DMARC、MX、MTA-STS、DANE、TLS-RPT、BIMI 和你的 Web 金鑰目錄（WKD）。
server-extras-health-check = 檢查項目
server-extras-health-result = 結果
server-extras-health-details = 詳細資料
server-extras-health-good = 良好
server-extras-health-weak = 可以更強
server-extras-health-bad = 需要處理
server-extras-health-absent = 未設定
server-extras-health-unknown = 無法檢查

server-extras-links-to-your-mail = 指向你郵件的連結

server-extras-links-caption = 伺服器為讓其他伺服器讀取你的郵件而產生的連結，例如用於寄送大型附件。撤銷後，所有連結都會失效。

server-extras-revoke-links = 撤銷連結

server-extras-links-revoked = 已撤銷所有指向你郵件的連結。

server-extras-storage-limits = 儲存空間上限

server-extras-storage-limits-caption = 伺服器為此帳號保存的郵件量。請輸入新的上限（單位 MB），留空表示不限。

server-extras-no-storage-limits = 伺服器沒有為此帳號設定儲存空間上限。

server-extras-whole-account = 整個帳號

server-extras-storage-limit-now = { $used } / { $limit }

server-extras-no-storage-limit = 不限

server-extras-set-limit = 設定上限

server-extras-write-a-limit-in-mb = 請以整數形式輸入上限（單位 MB）。

server-extras-storage-limit-set = 儲存空間上限已變更。
