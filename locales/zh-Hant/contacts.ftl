# Picacho in Traditional Chinese: a community translation of locales/en/contacts.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

contacts-contacts = 聯絡人

contacts-in-your-address-book-the-composer = { $count ->
        [0] 尚未儲存任何地址。
       *[other] 已儲存 { $count } 個地址。
    }

contacts-contacts-server-carddav = 聯絡人伺服器（CardDAV 或 LDAP）

contacts-signed-in-as-read-read-again = { $how ->
        [account] { $user }，透過你的 { $email } 帳號 · 上次讀取：{ $synced }
        [anonymous] 未登入 · 上次讀取：{ $synced }
        [kerberos] 使用 Kerberos · 上次讀取：{ $synced }
        [browser] 透過瀏覽器登入 · 上次讀取：{ $synced }
       *[password] { $user } · 上次讀取：{ $synced }
    }

contacts-reading = 讀取中…

contacts-read-now = 立即讀取

contacts-disconnect = 中斷連線

contacts-new-address-book = 新增通訊錄

contacts-make-address-book = 建立通訊錄

contacts-read-and-edit-your-address-books = Fastmail、iCloud、Nextcloud、Radicale 或其他 CardDAV 伺服器，或是 Active Directory、OpenLDAP 等 LDAP 目錄。

contacts-server = 伺服器

contacts-user-name = 使用者名稱

contacts-password = 密碼

contacts-client-id = 用戶端 ID

contacts-connecting = 連線中…

contacts-connect = 連線

contacts-files = 檔案

contacts-vcard-files = vCard、CSV 和 LDIF 檔案

contacts-files-hint = 匯入功能可讀取 vCard（2.1、3.0 和 4.0）、CSV（來自 Google、Outlook 或 Thunderbird）和 LDIF 檔案。

contacts-import = 匯入…

contacts-export = 匯出…

contacts-export-csv = 匯出 CSV…

contacts-export-ldif = 匯出 LDIF…

contacts-remove-those-on-this-computer = 移除這部裝置上的聯絡人

contacts-read-contacts = 已讀取 { $n } 位聯絡人

contacts-import-2 = 匯入

contacts-imported-contacts = 已匯入 { $n } 位聯絡人

contacts-contacts-vcf = Contacts.vcf

contacts-contacts-csv = Contacts.csv

contacts-contacts-ldif = Contacts.ldif

contacts-exported-contacts = 已匯出 { $n } 位聯絡人

contacts-read-contacts-from = 已從 { $email } 讀取 { $n } 位聯絡人

contacts-the-server-has-no-one-else = 伺服器上沒有符合的其他人。

contacts-found-1-more-on-the-server = 在伺服器上又找到 1 位

contacts-found-more-on-the-server = 在伺服器上又找到 { $n } 位

contacts-write-the-new-name-in-the = 請先在欄位中輸入新名稱。

contacts-renamed-the-address-book = 已將通訊錄重新命名為 { $name }

contacts-deleted-the-address-book = 已刪除通訊錄

contacts-made-the-address-book = 已建立通訊錄 { $name }

contacts-saved = 已儲存 { $name }

contacts-address-books = 通訊錄

contacts-rename-or-delete-the-servers-address = 重新命名或刪除伺服器上的通訊錄。

contacts-show = 顯示

contacts-new-contacts-go-here = { $name }（新聯絡人會存放於此）

contacts-rename = 重新命名

contacts-delete = 刪除

contacts-the-server-keeps-mb-of-yours = 已使用 { $used } MB，剩餘 { $left } MB。

contacts-rename-uses-the-name-written-in = 重新命名會使用上方欄位中的名稱。

contacts-new-contact = 新增聯絡人

contacts-edit-contact = 編輯聯絡人

contacts-new-contact-2 = 新增聯絡人

contacts-edit-contact-2 = 編輯聯絡人

contacts-name = 姓名

contacts-email-addresses = 電子郵件地址

contacts-phone-numbers = 電話號碼

contacts-organization = 組織

contacts-note = 備註

contacts-postal-addresses = 郵寄地址

contacts-birthday = 生日

contacts-job-title = 職稱

contacts-nicknames = 暱稱

contacts-web-and-chat = 網站與聊天

contacts-anniversary = 紀念日

contacts-members-makes-it-a-group = 成員（會變成群組）

contacts-saved-to-your-contacts-server = 已儲存至你的聯絡人伺服器。

contacts-saved-on-this-computer = 已儲存在這部裝置上。

contacts-save = 儲存

contacts-cancel = 取消

contacts-no-contacts-yet = 尚無聯絡人。

contacts-no-one-matches = 沒有符合的人。

contacts-search-the-server = 搜尋伺服器

contacts-people = 人員

contacts-showing-200-of-type-to-narrow = 顯示 { $total } 位中的 200 位。請輸入文字縮小範圍。

contacts-never = 從未

contacts-more-address-books = 更多通訊錄

contacts-add-another-account = 在這些通訊錄旁加入另一個帳號的聯絡人：可以是郵件帳號的服務供應商（沿用目前的登入狀態），或是另一個聯絡人伺服器。

contacts-add-address-books = 新增通訊錄

contacts-address-book-removed = 已移除通訊錄

contacts-remove = 移除

contacts-source-caption = { $kind ->
        [google] Google 聯絡人 · 上次讀取：{ $synced }
        [proton] Proton 聯絡人 · 上次讀取：{ $synced }
        [exchange] Exchange · 上次讀取：{ $synced }
        [jmap] JMAP · 上次讀取：{ $synced }
        [ldap] 目錄（LDAP）· 上次讀取：{ $synced }
       *[carddav] CardDAV · 上次讀取：{ $synced }
    }

contacts-delete-address-book-title = 要刪除通訊錄嗎？

contacts-delete-address-book-body = 「{ $name }」及其中的所有聯絡人都會從伺服器刪除。此動作無法復原。

contacts-delete-contact-title = 要刪除聯絡人嗎？

contacts-delete-contact-body = 「{ $name }」會從你的聯絡人中刪除。此動作無法復原。

contacts-server-disconnected = 已中斷與聯絡人伺服器的連線

contacts-imported-removed = 已移除匯入的聯絡人

contacts-contact-deleted = 已刪除聯絡人

contacts-contacts-settings = 聯絡人設定

contacts-optional = 選填

contacts-pronouns = 代名詞

contacts-grammatical-gender = 語法性別

contacts-gender-placeholder = 陰性、陽性、中性、通性…（選填）

contacts-grammatical-gender-is-one-of = 語法性別可為：有生性（animate）、通性（common）、陰性（feminine）、無生性（inanimate）、陽性（masculine）或中性（neuter）。

contacts-language = 語言

contacts-language-placeholder = en、de-CH…（選填）

contacts-contact-uris = 聯絡方式

contacts-social-profiles = 社群檔案

contacts-birthplace = 出生地

contacts-place-of-death = 逝世地點

contacts-date-of-death = 逝世日期

contacts-address-book = 通訊錄

contacts-all-address-books = 全部

contacts-duplicates = 重複項目
contacts-duplicates-title = 重複的聯絡人
contacts-duplicates-hint = 在所有通訊錄中，依相同的電子郵件地址、電話號碼或全名，找出重複儲存的人。
contacts-find-duplicates = 尋找重複項目
contacts-no-duplicates = 沒有重複儲存的人。
contacts-duplicates-found = { $n ->
        [one] 有 1 人重複儲存，會合併到最先顯示的名片中。
       *[other] 有 { $n } 人重複儲存，每人都會合併到最先顯示的名片中。
    }
contacts-duplicates-close = 完成
contacts-merge = 合併
contacts-merge-all = 全部合併
contacts-merge-all-title = 要合併所有重複項目嗎？
contacts-merge-all-body = { $n ->
        [one] 1 人的名片會合併為一張，其餘名片會被刪除。
       *[other] { $n } 人的名片會各自合併為一張，其餘名片會被刪除。
    }
contacts-merged = { $n ->
        [one] 已合併到 { $name }
       *[other] 已將 { $n } 張名片合併到 { $name }
    }
contacts-merged-all = { $n ->
        [one] 已合併 1 人的名片
       *[other] 已合併 { $n } 人的名片
    }

contacts-ldap-hint = 目錄格式：ldaps://ldap.example.com/dc=example,dc=com（或使用 StartTLS 的 ldap://），或使用 ldap:///dc=example,dc=com 在 DNS 中尋找其伺服器。可用 DN 或 user@domain 登入、使用 Kerberos 登入，或兩者都不用，以未登入方式讀取。

contacts-ldap-kept-offline = 保留在這部裝置上的人員

contacts-ldap-kept-offline-hint = 目錄中有地址的人員，供你輸入時提供建議。其他人請以搜尋尋找。

contacts-ldap-search-only = 僅搜尋

contacts-ldap-people = { $n }

contacts-ldap-kerberos = 使用 Kerberos 登入

contacts-ldap-kerberos-hint = 適用於目錄：使用這部裝置的 Kerberos 票證（kinit 或 Windows 網域登入），而非密碼。

contacts-ldap-live = 輸入時即時查詢

contacts-ldap-live-hint = 輸入收件人時，除了保留在這部裝置上的人員外，也向目錄查詢。

contacts-ldap-live-on = 輸入時會向目錄查詢。

contacts-ldap-live-off = 輸入時不再向目錄查詢。

contacts-ldap-signed-in-as = 已登入為 { $who }

contacts-ldap-signed-in-as-no-one = 目錄將你視為匿名使用者。

contacts-ldap-password = 目錄密碼

contacts-ldap-password-hint = 在目錄中變更密碼，所有使用它的地方都會受影響。

contacts-ldap-change-password = 變更密碼

contacts-ldap-current-password = 目前的密碼

contacts-ldap-new-password = 新密碼

contacts-ldap-new-password-again = 再次輸入新密碼

contacts-ldap-passwords-differ = 兩次輸入的新密碼不一致。

contacts-ldap-password-changed = 密碼已變更

contacts-ldap-password-not-saved = 密碼已變更，但這部裝置無法儲存它。請記下來：結束 Picacho 後它就會忘記。{ $error }

contacts-ldap-password-not-saved-for = 無法為使用相同登入資訊的 { $directory } 儲存新密碼。請記下來：結束 Picacho 後它就會忘記。{ $error }

contacts-ldap-password-chosen = 目錄選擇了另一個密碼

contacts-ldap-password-chosen-hint = 這就是你現在的密碼。它只在這裡顯示。

contacts-ldap-password-copy = 複製

contacts-ldap-password-done = 完成

crm-people = 聯絡人
crm-companies = 公司
crm-keep-in-touch = 保持聯絡
crm-keep-in-touch-due = 保持聯絡 · { $count } 位待聯絡
crm-cadence-7 = 每週
crm-cadence-14 = 每 2 週
crm-cadence-30 = 每月
crm-cadence-90 = 每 3 個月
crm-cadence-180 = 每 6 個月
crm-cadence-365 = 每年
crm-cadence-other = { $days ->
       *[other] 每 { $days } 天
    }
crm-off = 關閉
crm-never-written = 尚未寄過郵件
crm-last-written = { $days ->
        [0] 今天寄過郵件
        [1] 昨天寄過郵件
       *[other] { $days } 天前寄過郵件
    }
crm-due-today = 今天到期
crm-overdue = { $days ->
       *[other] 已逾期 { $days } 天
    }
crm-due-in = { $days ->
       *[other] { $days } 天後到期
    }
crm-snooze = 延後一週
crm-done = 標示為已聯絡
crm-stop = 不再保持聯絡
crm-keep-in-touch-empty = 還沒有人。請在聯絡人中選擇聯絡頻率。
crm-no-companies = 還沒有公司。輸入網域即可開啟。
crm-open-domain = 開啟 { $domain }
crm-people-count = { $count ->
       *[other] { $count } 人
    }
crm-everyone-at = { $domain } 的所有人
crm-all-companies = 所有公司
crm-conversations = 對話
crm-meetings = 會議
crm-company-no-people = 還沒有人
crm-company-no-mail = 沒有往來郵件
crm-company-no-attachments = 沒有共用的附件
crm-company-no-meetings = 沒有與他們的會議

contacts-export-vcard21 = 匯出 vCard 2.1…

contacts-labels-hint = 在行首加標籤來歸類：work: …、home: …、cell: …，首選的用 pref: …

contacts-alt-names = 其他語言的名稱

contacts-alt-name-placeholder = sv: Ana Ek

contacts-alt-name-invalid = 請在名稱前寫上語言代碼，例如 sv: { $text }

contacts-role = 角色

contacts-sex = 性別

contacts-sex-placeholder = M、F、O、N 或 U；再加其自述（選填）

contacts-categories = 標籤

contacts-category-placeholder = 標籤

contacts-langs = 使用的語言

contacts-language-invalid = { $text } 不是語言代碼，例如 en 或 de-CH。

contacts-tz = 時區

contacts-tz-placeholder = Europe/Stockholm 或 +01:00（選填）

contacts-geo = 位置

contacts-geo-placeholder = 59.33, 18.07（選填）

contacts-geo-invalid = 請按「緯度, 經度」的格式輸入位置。

contacts-keys = 金鑰和憑證

contacts-key-placeholder = 金鑰所在位置：https://…

contacts-key-openpgp = OpenPGP 金鑰 { $id }

contacts-key-smime = S/MIME 憑證 { $id }

contacts-key-other = 金鑰

contacts-key-invalid = { $text } 既不是儲存在這裡的金鑰，也不是地址。

contacts-cal-uris = 行事曆

contacts-fb-urls = 空閒和忙碌時間

contacts-cal-adr-uris = 邀請的寄送位置

contacts-address-placeholder = https://…

contacts-invitations-placeholder = name@example.com

contacts-address-invalid = { $text } 不是地址。

contacts-expertise = 專長

contacts-expertise-placeholder = expert: 化學（beginner、average 或 expert）

contacts-hobbies = 嗜好

contacts-hobby-placeholder = high: 帆船（high、medium 或 low）

contacts-interests = 興趣

contacts-interest-placeholder = medium: 爵士樂（high、medium 或 low）

contacts-directories = 目錄

contacts-logo = 標誌

contacts-sound = 聲音

contacts-media-placeholder = 其地址：https://…

contacts-embedded-image = 名片中儲存的圖片，{ $size } KB

contacts-embedded-sound = 名片中儲存的聲音，{ $size } KB

contacts-media-invalid = { $text } 既不是儲存在這裡的內容，也不是地址。

contacts-pgp = 透過 Proton 加密

contacts-pgp-encrypt = 加密寄給對方的郵件

contacts-pgp-sign = 為寄給對方的郵件簽署

contacts-pgp-scheme = 格式

contacts-pgp-default = Proton 預設

contacts-pgp-always = 一律

contacts-pgp-never = 永不

contacts-pgp-mime = PGP/MIME

contacts-pgp-inline = 內嵌

contacts-pgp-pinned = 已為對方固定了一個公開金鑰。

contacts-pgp-pins = 加密時會固定 Picacho 所持有的對方公開金鑰。

contacts-pgp-for = 設定對象

contacts-pgp-all = 所有地址

contacts-pgp-mime-type = 寄送格式

contacts-pgp-mime-type-caption = 用於寄給對方但未簽署也未加密的郵件。

contacts-pgp-plain = 純文字

contacts-pgp-html = HTML

contacts-tuta-shares-lists = Tuta 與其他 Tuta 使用者共用的是聯絡人清單，而不是你的聯絡人。

contacts-tuta-list-invitations = 與你共用的聯絡人清單

contacts-tuta-list-accepted = 已新增聯絡人清單。

contacts-write-the-servers-address = 請先輸入伺服器地址。

contacts-sign-in-with-browser = 透過瀏覽器登入
