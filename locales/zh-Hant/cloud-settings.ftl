# Picacho in Traditional Chinese: a community translation of locales/en/cloud-settings.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

cloud-settings-explained = 對你的寄件伺服器來說過大的附件會上傳到這裡，並改以連結寄出：可上傳到 Nextcloud、WebDAV 資料夾、郵件帳號的 Google Drive、OneDrive、Proton Drive 或 Tuta Drive、Dropbox、相容 S3 的儲存貯體，或 iCloud Drive。加密郵件絕不會以這種方式分享。
cloud-settings-kind = 儲存空間
cloud-settings-server-address = 伺服器地址
cloud-settings-folder-address = 資料夾地址
cloud-settings-user-name = 使用者名稱
cloud-settings-app-password = 應用程式專用密碼
cloud-settings-password-kept = 已保存在鑰匙圈中；輸入新密碼即可變更
cloud-settings-folder = 資料夾
cloud-settings-folder-caption = 檔案存放的位置，每封郵件的檔案各放在自己的資料夾中
cloud-settings-public-address = 公開地址
cloud-settings-public-address-caption = 他人查看資料夾中檔案所用的網址（若與其 WebDAV 地址不同）
cloud-settings-links-expire = 連結失效時間
cloud-settings-never = 永不
cloud-settings-days = { $days } 天
cloud-settings-in-use = 大型檔案會從 { $host } 分享。
cloud-settings-not-set-up = 尚未設定：大型附件會以郵件寄出。
cloud-settings-check = 檢查
cloud-settings-checking = 檢查中…
cloud-settings-connected = 已連線。
cloud-settings-remove = 移除
cloud-settings-save = 儲存
cloud-settings-saved = 雲端儲存空間已儲存
cloud-settings-needs-address-and-user = 請輸入儲存空間的地址和你的使用者名稱。
cloud-settings-account = 帳號
cloud-settings-account-caption = 使用帳號本身的儲存空間，並以帳號的登入方式登入。Picacho 只會取得它所放置的檔案的存取權。
cloud-settings-no-google-account = 請新增以 Google 登入的 Gmail 帳號，以使用其雲端硬碟。
cloud-settings-no-graph-account = 請新增使用 Microsoft Graph 的 Outlook 帳號，以使用其 OneDrive。
cloud-settings-choose-an-account = 請選擇要使用其儲存空間的帳號。
cloud-settings-connect = 連線
cloud-settings-connecting = 正在等待你在瀏覽器中登入…
cloud-settings-in-use-elsewhere = { $host } 已在 Apple 裝置上設定：這裡的大型附件會以郵件寄出。
cloud-settings-needs-password = 請輸入密碼或祕密金鑰：先前保存的是 Dropbox 的。
cloud-settings-needs-endpoint-and-key = 請輸入儲存空間的端點和你的存取金鑰 ID。
cloud-settings-endpoint = 端點
cloud-settings-endpoint-caption = 例如 s3.eu-west-1.amazonaws.com、<account>.r2.cloudflarestorage.com 或 s3.us-west-004.backblazeb2.com
cloud-settings-bucket = 儲存貯體
cloud-settings-region = 區域
cloud-settings-region-placeholder = 由端點判斷
cloud-settings-region-caption = AWS 和 Cloudflare R2 請留空；其他則依服務所述填寫（若沒有則填 us-east-1）
cloud-settings-access-key = 存取金鑰 ID
cloud-settings-secret-key = 祕密存取金鑰
cloud-settings-s3-public-address-caption = 儲存貯體中的檔案公開可見的網址（公開儲存貯體或 CDN），用於不會失效的連結；簽署連結請留空
cloud-settings-s3-links-expire-caption = 簽署連結最多有效 7 天；有公開地址時則不會失效。
cloud-settings-dropbox-caption = 檔案會放在你 Dropbox 中 Picacho 的資料夾內，每個檔案都有一個連結，任何取得連結的人都可以檢視。
cloud-settings-dropbox-connected = 已以 { $account } 連線。再次連線即可使用其他帳號。
cloud-settings-dropbox-not-connected = 尚未連線：「連線」會在你的瀏覽器中開啟 Dropbox。
cloud-settings-dropbox-not-registered = 這個版本的 Picacho 沒有 Dropbox 應用程式金鑰（設定 → 開發人員 → 設定檔）。
cloud-settings-dropbox-links-expire-caption = 會失效的連結需要付費的 Dropbox 方案；否則連結不會失效。
cloud-settings-icloud-explained = 檔案會放在 iCloud Drive 中 Picacho 的資料夾內，上傳完成後，iCloud 會產生一個連結，任何人都可以從中下載副本。連結的有效期限由 iCloud 決定。
cloud-settings-no-proton-account = 請新增 Proton 帳號（直接登入 Proton，而非透過 Bridge），以使用其 Proton Drive。
cloud-settings-proton-account-caption = 使用帳號本身的 Proton Drive，並透過帳號的登入。檔案會先在這部裝置上加密再上傳；連結的密碼接在 # 之後。
cloud-settings-not-allowed = 已設定 { $host }，但你的組織不允許使用：大型附件會以郵件寄出。
cloud-settings-turned-off-by-organization = 你的組織不允許從雲端儲存空間分享大型附件。
cloud-settings-limited-by-organization = 你的組織只允許使用此處列出的儲存空間。

cloud-settings-no-tuta-account = 請新增 Tuta 帳號，以使用其 Tuta Drive。

cloud-settings-tuta-account-caption = 使用帳號登入的專屬 Tuta Drive。檔案上傳前會在此裝置上加密；連結的金鑰位於 # 之後。

cloud-settings-link-password-on = 連結需要密碼

cloud-settings-link-password-on-caption = 請透過其他方式把密碼告訴收件者。關閉後，任何拿到連結的人都能開啟檔案。

cloud-settings-link-password = 連結密碼

cloud-settings-needs-link-password = 請輸入連結的密碼。

cloud-settings-links = 已寄出的連結

cloud-settings-links-caption = 複製、變更或停用你從 Tuta Drive 寄出的檔案連結。

cloud-settings-links-show = 顯示

cloud-settings-links-refresh = 重新整理

cloud-settings-links-loading = 正在載入…

cloud-settings-links-none = 還沒有寄出過連結。

cloud-settings-links-more = 另有 { $count } 個較早的連結未顯示。

cloud-settings-link-sent = 寄出於 { $date }

cloud-settings-link-ends = { $date } 失效

cloud-settings-link-no-end = 永不失效

cloud-settings-link-protected = 需要密碼

cloud-settings-link-copy = 複製連結

cloud-settings-link-copied = 已複製連結

cloud-settings-link-new-end = 失效時間

cloud-settings-link-add-password = 新增密碼

cloud-settings-link-remove-password = 移除密碼

cloud-settings-link-password-title = 要變更連結嗎？

cloud-settings-link-password-body = { $name } 會得到新連結，舊連結將失效。Picacho 會複製新連結，供你寄出。

cloud-settings-link-new-copied = 已複製新連結。舊連結已失效。

cloud-settings-link-changed = 已變更連結

cloud-settings-link-stop = 停止分享

cloud-settings-link-stop-title = 要停止分享 { $name } 嗎？

cloud-settings-link-stop-body = 連結將失效。檔案仍保留在 Tuta Drive 中。

cloud-settings-link-stopped = 已停用連結
