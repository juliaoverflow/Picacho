# Picacho in Traditional Chinese: a community translation of locales/en/manage.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

## src/manage/applock.rs

manage-applock-a-passcode-needs-at-least-characters = 密碼至少需要 { $min_passcode } 個字元。

manage-applock-a-passcode-cant-begin-or-end = 密碼的開頭或結尾不可以是空格。

## src/manage/archive.rs

manage-archive-the-export-was-stopped = 匯出已停止。

manage-archive-mail-cant-be-imported-into-this = 無法將郵件匯入此信箱。請選擇收件匣、封存或您的其中一個資料夾。

manage-archive-the-import-was-stopped = 匯入已停止。

manage-archive-these-messages-are-already-in-this = 這些郵件已經在此帳號中。

manage-archive-message-belongs-to-another-account = 郵件屬於另一個帳號

manage-archive-mail-cant-be-moved-into-this = 無法將郵件移到此信箱。

manage-archive-exported = 已匯出 { $count } 封郵件

manage-archive-imported = 已匯入 { $count } 封郵件

manage-archive-moved-to = 已將 { $count } 封郵件移到 { $name }

manage-archive-and = { $notice }；{ $more }

manage-archive-skipped = { $count } 封郵件無法處理

manage-archive-marked-deleted = 檔案中標示為已刪除的 { $count } 封郵件已保留

# src/manage/automation/scopes.rs

manage-automation-too-many-settings = 對程式隱藏的資料夾太多，無法儲存。請改為對程式隱藏它們所在的資料夾。

## src/manage/avatar.rs

manage-avatar-this-image-could-not-be-read = 無法讀取此圖片。

## src/manage/backend.rs

manage-backend-the-server-didnt-allow-this-account = 伺服器不允許此帳號執行「{ $what }」：{ $why }

manage-backend-couldnt = 無法{ $what }

manage-backend-sign-in-to-proton-with-its = 請使用 Proton 自己的步驟登入。

manage-backend-choose-the-same-email-address-to = 請選擇相同的電子郵件地址，以重新連線此信箱。

manage-backend-enter-your-password-or-app-password = 請輸入您的密碼或應用程式密碼。

manage-backend-this-sign-in-can-no-longer = 此登入已無法再重試。請重新登入。

manage-backend-the-server-didnt-say-which-address = 伺服器沒有說明是哪個地址登入的。請輸入您的電子郵件地址後再試一次。

manage-backend-is-already-added = { $email } 已經新增過了。

manage-backend-sign-in-cancelled = 已取消登入。

manage-backend-microsoft-signed-you-in-but-outlooks = Microsoft 已讓您登入，但 Outlook 的郵件伺服器拒絕了 { $email }。Outlook.com 會對新帳號關閉 IMAP：請前往 outlook.live.com，開啟「設定」→「郵件」→「轉寄與 IMAP」，開啟 IMAP 並儲存，然後選擇「重試」。如果您使用與 Outlook 地址不同的地址登入 Microsoft，請將 Outlook 地址設為您的主要別名。IMAP 已關閉的公司或學校帳號，可以改用「使用 Microsoft Graph」來新增。

manage-backend-the-account-this-one-was-shared = 與此帳號共用登入資訊的帳號已不存在。請移除此帳號。

manage-backend-the-account-was-removed = 帳號已移除。

manage-backend-already-sends-as = { $email } 已經以 { $address } 的身分寄信。

manage-backend-enter-the-password-for-its-outgoing = 請輸入其寄件伺服器的密碼。

manage-backend-couldnt-sign-in-to = 無法登入 { $host }

manage-backend-remove-first-with-this-accounts-sign = 請先移除 { $accounts }：這些帳號與此帳號共用登入資訊。

manage-backend-this-account-has-no-saved-password = 此帳號沒有儲存的密碼。請使用密碼重新登入，以停止使用 Kerberos。

manage-backend-client-certificates-are-for-imap-pop3 = 用戶端憑證適用於 IMAP、POP3、JMAP 和 Exchange 帳號。

manage-backend-this-account-signs-in-as-sign = 此帳號以 { $owner } 的身分登入：請在該處重新登入。

manage-backend-this-accounts-mail-is-not-encrypted = 此帳號的郵件未加密。

manage-backend-this-message-is-encrypted-remove-this = 此郵件已加密。請移除此 Pinal 帳號後重新新增，讓 Picacho 取得您的加密金鑰。

manage-backend-the-server-omitted-requested-headers-cached = 伺服器漏掉了部分標頭；這裡的郵件已保留。請重新整理以重試。

manage-backend-the-server-reset-this-mailboxs-message = 伺服器重設了此信箱的郵件識別資訊。請重新整理此信箱。


manage-backend-duplicate-imap-header-response = 重複的 IMAP 標頭回應

manage-backend-this-message-isnt-from-this-pop3 = 此郵件不是來自這個 POP3 帳號。

manage-backend-this-message-is-no-longer-on = 此郵件已不在 POP3 伺服器上。

manage-backend-a-download-failed = 下載失敗。

manage-backend-the-original-message-is-not-available = 原始郵件無法離線使用。

manage-backend-message-no-longer-exists-on-the = 郵件已不在伺服器上

manage-backend-message-exceeds-the-download-limit = 郵件超過下載上限。

manage-backend-this-accounts-folders-arent-kept-on = 此帳號的資料夾未保存在伺服器上。

manage-backend-message-belongs-to-another-account = 郵件屬於另一個帳號

manage-backend-gmail-deletes-mail-for-good-only = Gmail 只會從垃圾桶和垃圾郵件中永久刪除郵件。請先將郵件移到垃圾桶。

manage-backend-only-trash-and-spam-can-be = 只能清空垃圾桶和垃圾郵件。

manage-backend-the-pop3-server-didnt-confirm-deleting = POP3 伺服器沒有確認已刪除下載的郵件；下次會再檢查一次。

manage-backend-the-folder-is-no-longer-on = 資料夾「{ $folder }」已不在伺服器上。

manage-backend-this-server-doesnt-allow-new-labels = 此伺服器不允許在「{ $folder }」中新增標籤。

manage-backend-could-not-download-messages-from-their = 無法從該信箱下載郵件。請先重新整理該信箱。

manage-backend-this-sender-offers-no-way-to = 此寄件人沒有提供取消訂閱的方式。

manage-backend-sends-only-as-its-aliases-settings = { $email } 只能以其別名寄信（設定 → 轉寄）。請在「寄件人」中選擇一個別名。

manage-backend-autocrypt-reset-not-an-address = 「{ $email }」不是電子郵件地址。

manage-backend-the-message-has-no-sender = 此郵件沒有寄件人。

manage-backend-the-server-didnt-say-where-it = 伺服器沒有說明郵件歸檔在哪裡。

manage-backend-the-server-didnt-keep-the-uploaded = 伺服器沒有保留上傳的草稿。

manage-backend-a-draft-on-the-server-is = 伺服器上的一份草稿是以此裝置沒有的憑證加密的。

manage-backend-a-draft-on-the-server-couldnt = 伺服器上的一份草稿無法解密。

manage-backend-a-draft-on-the-server-is-2 = 伺服器上的一份草稿是以此裝置沒有的金鑰加密的。

manage-backend-open-this-message-first = 請先開啟此郵件

manage-backend-attachment-not-found = 找不到附件

manage-attachments-couldnt-read = 無法讀取此附件的文字

manage-backend-the-folder-no-longer-exists-on = 資料夾「{ $name }」已不在伺服器上。

manage-backend-the-account-it-was-shared-with = 與其共用的帳號

manage-backend-make-folders = 建立資料夾

manage-backend-create = 建立「{ $label }」

manage-backend-rename-the-folder = 重新命名資料夾

manage-backend-rename = 重新命名「{ $label }」

manage-backend-delete-the-folder = 刪除資料夾

manage-backend-delete = 刪除「{ $label }」

manage-backend-delete-messages = 刪除郵件

manage-backend-put-messages = 放入郵件

manage-backend-move-messages-out = 移出郵件

manage-backend-change-labels = 變更標籤

manage-backend-change-messages = 變更郵件

manage-backend-remove-messages = 移除郵件

manage-backend-mark-messages-read = 將郵件標示為已讀

manage-backend-star-messages = 為郵件加上星號

manage-backend-a-copy-wasnt-saved-in-sent = 副本未儲存到寄件備份：{ $error }

manage-backend-a-copy-couldnt-be-saved-in = 暫時無法將副本儲存到寄件備份（{ $error }）；Picacho 會在下次檢查郵件時再試一次。

manage-backend-its-larger-than-the-server-keeps = 郵件大於伺服器可保存的大小（{ $kb } KB）

manage-backend-it-was-encrypted-to-keys-found = 此郵件是以自動找到的 { $addresses } 的金鑰加密的。請在「設定 → 加密」中，將其指紋與金鑰擁有者比對。

manage-backend-it-may-bounce-at = 此郵件可能會被 { $domains } 退回：已要求全程加密，但該網域沒有發布 MTA-STS 政策或 DANE 記錄，伺服器無從據此強制加密。

manage-backend-cant-request-delivery-receipts = { $host } 無法要求寄送回條，因此未要求回條。

## src/manage/background.rs

manage-background-its-account-was-removed = 其帳號已移除。

## src/manage/calendar_files.rs

manage-calendar-files-is-read-only = { $name } 為唯讀。

manage-calendar-files-too-large = { $path } 太大，不可能是行事曆。

manage-calendar-files-no-events = 在該檔案中找不到任何活動。

## src/manage/calendar.rs

manage-calendar-the-calendar-servers-password-is-missing = 缺少行事曆伺服器的密碼。請重新設定。

manage-calendar-no-calendar-server-is-set-up = 尚未設定行事曆伺服器。

manage-calendar-this-jmap-server-doesnt-say-which = 此 JMAP 伺服器沒有說明要以您的哪個地址寄送邀請，因此 Picacho 會繼續以電子郵件寄送邀請。

manage-calendar-this-calendar-server-doesnt-send-invitations = 此行事曆伺服器不會自行寄送邀請（不支援 calendar-auto-schedule），因此 Picacho 會繼續以電子郵件寄送邀請。

manage-calendar-only-jmap-accounts-keep-calendars-this = 只有 JMAP 帳號會以這種方式保存行事曆。

manage-calendar-the-account-your-calendars-come-from = 您的行事曆所屬的帳號已移除。請重新設定行事曆。

manage-calendar-not-a-jmap-calendar = 不是 JMAP 行事曆。

manage-calendar-give-the-calendar-a-name = 請為行事曆命名。

manage-calendar-set-up-a-calendar-server-in = 請先在「設定 → 行事曆」中設定行事曆伺服器。

manage-calendar-this-task-is-no-longer-on = 此工作已不在您的清單上。請重新讀取。

manage-calendar-give-the-task-a-name = 請為工作命名。

manage-calendar-none-of-your-calendars-can-take = 您的行事曆都無法新增工作。

manage-calendar-this-jmap-server-doesnt-keep-tasks = 此 JMAP 伺服器不保存工作。

manage-calendar-tasks = 工作

manage-calendar-add-someone-to-see-when-theyre = 新增對象，以查看對方何時有空。

manage-calendar-attach-files-to-events-on-a = 可在 CalDAV 行事曆的活動中附加檔案。

manage-calendar-this-event-is-no-longer-in = 此活動已不在您的行事曆中。請重新讀取。

manage-calendar-reminders-unreadable = 無法讀取你其他裝置共用的提醒。

manage-calendar-attachments-are-kept-on-caldav-calendars = 附件保存在 CalDAV 行事曆中。

manage-calendar-give-the-event-a-title = 請為活動命名。

manage-calendar-the-event-ends-before-it-starts = 活動的結束時間早於開始時間。

manage-calendar-none-of-your-calendars-can-take-2 = 您的行事曆都無法新增活動。

manage-calendar-this-message-has-no-invitation = 此郵件沒有邀請。

manage-calendar-this-event-was-cancelled = 此活動已取消。

manage-calendar-this-invitation-doesnt-say-who-to = 此邀請沒有說明要回覆給誰。

manage-calendar-this-message-has-no-answer-to = 此郵件沒有邀請的回覆。

manage-calendar-this-message-isnt-an-answer-to = 此郵件不是邀請的回覆。

manage-calendar-the-answer-doesnt-say-who-its = 此回覆沒有說明來自誰。

manage-calendar-this-answer-is-for-but-came = 此回覆是給 { $email } 的，但來自 { $from }；尚未套用。

manage-calendar-the-event-this-answers-isnt-in = 此回覆所針對的活動不在您的行事曆中。

manage-calendar-isnt-a-guest-of-this-event = { $email } 不是此活動的賓客。

manage-calendar-this-message-proposes-no-time = 此郵件沒有提議任何時間。

manage-calendar-this-proposal-is-for-but-came = 此提議是給 { $guest } 的，但來自 { $from }。

manage-calendar-this-proposal-isnt-from-a-guest = 此提議來自 { $from }，但對方不是活動的賓客；尚未套用。

manage-calendar-the-event-this-proposal-is-for = 此提議所針對的活動不在您的行事曆中。

manage-calendar-the-proposal-doesnt-say-who-its = 此提議沒有說明來自誰。

manage-calendar-this-update-is-from-not-the = 此更新來自 { $from }，而不是活動的主辦人 { $email }；尚未套用。

manage-calendar-sender-isnt-vouched-for = { $from } 的網域不為此郵件背書（DMARC：{ $result }），因此它可能來自任何人。您的行事曆未變更。

manage-calendar-this-event-is-already-in-your-calendar = 此活動已經在您的行事曆中。

manage-calendar-this-update-would-replace-your-own = 此更新針對的是您自己的活動，而不是您受邀參加的活動；尚未套用。

manage-calendar-this-update-is-older-than-the = 此更新比您行事曆中的活動還舊；尚未套用。

manage-calendar-this-message-asks-for-no-event = 此郵件沒有要求任何活動。

manage-calendar-the-event-they-ask-about-isnt = 對方詢問的活動不在您的行事曆中。

manage-calendar-isnt-a-guest-of-this-event-2 = { $from } 不是此活動的賓客。

manage-calendar-this-message-adds-nothing = 此郵件沒有新增任何內容。

manage-calendar-the-event-this-adds-to-isnt = 此新增內容所屬的活動不在您的行事曆中；請向主辦人索取該活動。

manage-calendar-this-addition-isnt-from-the-events = 此新增內容不是來自活動的主辦人；尚未套用。

manage-calendar-this-cancellation-isnt-from-the-events = 此取消通知不是來自活動的主辦人；尚未套用。

manage-calendar-this-event-is-no-longer-in-2 = 此活動已不在您的行事曆中。
manage-calendar-edits-that-calendar-is-no-longer-here = 該行事曆已不存在。請重新讀取您的行事曆。
manage-calendar-edits-that-calendar-cant-take-events = 該行事曆無法新增活動。
manage-calendar-edits-this-is-the-only-calendar = 這是此活動所在的唯一行事曆。請改為刪除該活動。

manage-calendar-only-the-organizer-sends-the-invitations = 只有主辦人可以寄送邀請。

manage-calendar-only-the-organizer-can-send-this = 只有主辦人可以寄送此活動的邀請。

manage-calendar-this-event-has-no-guests-to = 此活動沒有可邀請的賓客。

manage-calendar-isnt-a-valid-address = 「{ $to }」不是有效的地址。

manage-calendar-the-answer-was-sent-but-the = 回覆已寄出，但行事曆未變更：{ $error }

manage-calendar-guest-answered = { $answer ->
        [accepted] { $who } 已接受 { $event }。
        [declined] { $who } 已拒絕 { $event }。
        [tentative] { $who } 可能會參加 { $event }。
       *[other] { $who } 已回覆 { $event }。
    }

manage-calendar-invited-you = { $who } 邀請您參加 { $event }。

manage-calendar-someone-invited-you = 有人邀請您參加 { $event }。

manage-calendar-was-cancelled = { $event } 已取消。

# src/manage/compose_assist/mod.rs

manage-compose-assist-turn-on-first = 請先開啟寫作協助。

manage-compose-assist-unavailable = 這部裝置上沒有可協助以這個語言寫作的功能。

manage-compose-assist-download-first = 請先下載寫作模型（設定 → 本機 AI → 寫作協助）。

manage-compose-assist-nothing-written = 請先寫些內容，或選取要處理的文字。

manage-compose-assist-no-message = 沒有可建議回覆的郵件。

manage-compose-assist-too-long = 內容太長，無法一次處理。請選取其中一部分再試一次。

manage-compose-assist-empty = { $service } 沒有寫出可用的內容。

# src/manage/summarize/system.rs: writing help

manage-compose-assist-system-failed = { $service } 無法協助處理這段文字。

manage-compose-assist-system-refused = { $service } 拒絕協助處理這段文字。

manage-compose-assist-system-too-long = 這段文字對 { $service } 來說太長。請選取其中一部分再試一次。

## src/manage/composing.rs

manage-composing-later-today = 今天稍後

manage-composing-tomorrow-morning = 明天早上

manage-composing-tomorrow-afternoon = 明天下午

manage-composing-monday-morning = 週一早上

manage-composing-this-evening = 今晚

manage-composing-tomorrow = 明天

manage-composing-this-weekend = 本週末

manage-composing-next-week = 下週

manage-composing-today-at = 今天 { $time }

manage-composing-tomorrow-at = 明天 { $time }

manage-composing-at = { $day } { $time }

manage-composing-later = 稍後

## src/manage/custom_headers.rs

manage-custom-headers-name-missing = 自訂標頭在冒號前需要有名稱。

manage-custom-headers-name-invalid = 「{ $name }」不是標頭名稱：請使用字母、數字和連字號，且不可有空格。

manage-custom-headers-name-not-x = 「{ $name }」不是自訂標頭：自訂標頭必須以「X-」開頭。

manage-custom-headers-name-reserved = 「{ $name }」是 Picacho 自行設定的標頭。

manage-custom-headers-name-twice = 「{ $name }」出現了不只一次。

manage-custom-headers-value-control = 「{ $name }」的值不可包含換行或定位字元。

manage-custom-headers-value-too-long = 「{ $name }」的值超過 { $limit } 個字元。

manage-custom-headers-too-many = 一封郵件最多只能有 { $limit } 個自訂標頭。

manage-custom-headers-line-without-colon = 「{ $line }」的標頭名稱與值之間需要有冒號。

## src/manage/connection.rs

manage-connection-this-connection-cant-send-messages-that = 此連線無法以該方式寄送郵件。

manage-connection-the-server-cant-authorize-urls-no = 伺服器無法授權 URL（不支援 URLAUTH）。

manage-connection-this-build-cant-read-the-servers = 此版本無法讀取伺服器的 URL 授權。

manage-connection-the-server-didnt-authorize-the-url = 伺服器沒有授權該 URL。

manage-connection-the-server-has-no-folder-and = 伺服器沒有「{ $label }」資料夾，也沒有建立。

manage-connection-this-account-doesnt-have-permission-to = 此帳號沒有在「{ $label }」中執行「{ $what }」的權限（伺服器給予的權限為「{ $rights }」，缺少「{ $missing }」）。請洽詢信箱的擁有者或管理員。

manage-connection-can-only-be-read-on-the = 「{ $folder }」在伺服器上只能讀取，因此 Picacho 無法在該處執行「{ $what }」。可能是其他郵件應用程式或伺服器設定佔用了它。

manage-connection-other-messages-in-this-folder-are = 此資料夾中的其他郵件已標示為待刪除，而此伺服器無法只移除其中一部分（不支援 UIDPLUS）。請先在其他郵件應用程式中移除這些郵件或取消標示。

manage-connection-cached-message-identity-is-invalid-refresh = 快取的郵件識別資訊無效。請重新整理此信箱。

manage-connection-the-server-reset-this-mailboxs-message = 伺服器重設了此信箱的郵件識別資訊。請先重新整理，再開啟或變更此郵件。

manage-connection-the-mailbox-is-full-the-servers = 信箱已滿：伺服器的儲存空間配額已用完。請刪除或封存郵件以騰出空間。

manage-connection-remove-messages = 移除郵件

manage-connection-message-from-your-mail-server = 來自您郵件伺服器的訊息

## src/manage/contacts.rs

manage-contacts-the-contacts-servers-password-is-missing = 缺少聯絡人伺服器的密碼。請重新設定。

manage-contacts-only-jmap-accounts-keep-contacts-this = 只有 JMAP 帳號會以這種方式保存聯絡人。

manage-contacts-the-account-your-contacts-come-from = 您的聯絡人所屬的帳號已移除。請重新設定聯絡人。

manage-contacts-give-the-address-book-a-name = 請為通訊錄命名。

manage-contacts-set-up-a-contacts-server-in = 請先在「設定 → 聯絡人」中設定聯絡人伺服器。

manage-contacts-no-contacts-server-is-set-up = 尚未設定聯絡人伺服器。

manage-contacts-this-servers-contacts-are-all-read = 此伺服器的聯絡人已經全部讀取。

manage-contacts-google-directory-workspace-only = 只有 Google Workspace 帳號才有可搜尋的通訊目錄；個人 Google 帳號的聯絡人已經全部讀取。

manage-contacts-not-a-jmap-address-book = 不是 JMAP 通訊錄。

manage-contacts-give-the-contact-a-name-or = 請為聯絡人提供姓名或電子郵件地址。

manage-contacts-isnt-a-valid-email-address = 「{ $email }」不是有效的電子郵件地址。

manage-contacts-is-too-large-to-be-an = { $path } 太大，不可能是通訊錄。

manage-contacts-no-contacts-were-found-in-that = 在該檔案中找不到任何聯絡人。

manage-contacts-merge-choose-two-or-more = 請選擇兩位以上的聯絡人來合併。

## src/manage/crl_files.rs

manage-crl-files-that-isnt-a-certificate-revocation-list = 這不是憑證撤銷清單（.crl 或 .pem）。

manage-crl-files-theres-no-such-revocation-list = 沒有這份撤銷清單。

manage-crl-files-its-issuers-certificate-isnt-here = { $who }：這裡沒有其簽發者的憑證

manage-crl-files-revoked-s-certificate-has-been-revoked = 已撤銷：{ $who } 的憑證已被撤銷。

manage-crl-files-revocation-couldnt-be-checked = 無法檢查撤銷狀態（{ $reasons }）。

manage-crl-files-not-revoked-checked-with-the-certificates = 未撤銷：已向憑證的簽發者查驗。

manage-crl-files-no-revocation-published = 未檢查 { $who } 的撤銷狀態：憑證註明其簽發者不公布撤銷資訊。

## src/manage/crypto.rs

manage-crypto-these-key-settings-are-not-allowed = 不允許這些金鑰設定。

manage-crypto-the-password-slot-has-no-key = 密碼欄位沒有金鑰設定。

manage-crypto-bad-salt = 鹽值無效。

manage-crypto-check-the-recovery-key-it-has = 請檢查復原金鑰。它由 56 個字母和數字組成。

manage-crypto-a-mail-key-could-not-be = 無法讀取郵件金鑰。

manage-crypto-a-mail-keys-public-half-could = 無法讀取郵件金鑰的公開部分。

manage-crypto-a-mail-key-does-not-match = 郵件金鑰與其公開金鑰不相符。

manage-crypto-this-message-is-too-large-to = 此郵件太大，無法開啟。

manage-crypto-this-mail-is-encrypted-enter-your = 此郵件已加密。請輸入您的 Pinal 密碼，以在此裝置上閱讀。

manage-crypto-that-does-not-unlock-your-mail = 這無法解鎖您的郵件。如果您最近變更過 Pinal 密碼，請使用先前的密碼或復原金鑰。

## src/manage/dav_accounts.rs

manage-dav-accounts-the-mail-account-your-calendars-or = 您的行事曆或聯絡人所使用的郵件帳號已移除。請在「設定」中選擇另一個帳號。

manage-dav-accounts-this-accounts-provider-doesnt-offer-calendars = 此帳號的服務提供者不向其他應用程式提供行事曆。

manage-dav-accounts-this-accounts-provider-doesnt-offer-contacts = 此帳號的服務提供者不向其他應用程式提供聯絡人。

manage-dav-accounts-this-accounts-address-has-no-domain = 此帳號的地址沒有網域，無法據此尋找伺服器。

## src/manage/detach.rs: Delete and Detach Attachment

manage-detach-this-message-has-no-attachments = 此郵件沒有附件。
manage-detach-inside-a-language-version = 郵件某一語言版本中的檔案無法移除。

manage-detach-message-changed = 郵件已變更。請重新開啟郵件，再次選擇檔案。

manage-detach-saved-copy-differs = 儲存的副本與附件不一致。

manage-saving-file-appeared = 選擇「{ $path }」時它還不存在，現在已存在。請選擇其他名稱。

manage-saving-file-changed = 「{ $path }」在你選擇取代後已變更。請選擇其他名稱。

manage-detach-the-copy-wasnt-kept-whole = 不含附件的副本未能完整儲存，因此未移除任何內容。

manage-detach-the-copy-is-left-beside = 已加入不含附件的副本，但它不完整。原郵件保留；請自行刪除該副本。

manage-detach-copy-differs = 伺服器上的副本與傳送的內容不一致。

manage-detach-copy-not-found = 在伺服器上找不到不含附件的副本，因此保留原郵件。

manage-detach-service-wouldnt-keep-it-whole = { $service } 無法在不含附件的情況下完整保存這封郵件，因此無法移除附件。

manage-detach-move-it-out-of-trash = 請先將這封郵件移出垃圾桶，再移除附件。

manage-detach-drafts-attachments-are-changed-in-the = 草稿的附件要在撰寫視窗中變更。請開啟草稿以移除附件。

manage-detach-this-message-is-too-large-to = 此郵件太大（超過 200 MB），Picacho 無法在不含附件的情況下重寫。

manage-detach-attachments-cant-be-removed-from-encrypted = 無法從已加密的郵件中移除附件：附件被封在加密內容中，若要取出，就必須讓郵件保持解密狀態。

manage-detach-choose-a-folder-for-several-attachments = 請選擇一個資料夾，用來分離多個附件。

manage-detach-the-folder-isnt-there = 所選的資料夾已不存在。請選擇另一個。

manage-detach-couldnt-save-nothing-was-removed = 無法儲存「{ $name }」，因此未從郵件中移除任何內容。

manage-detach-remove-attachments = 移除附件

manage-detach-the-server-kept-the-original-message = 伺服器保留了原始郵件，而不是不含附件的副本，因此未移除任何內容。

manage-detach-the-copy-without-attachments-was-added = 不含附件的副本已新增，但無法移除原始郵件：兩者現在都在伺服器上。請自行刪除原始郵件。

manage-detach-this-message-isnt-from-this-account = 此郵件不是來自這個帳號。請確認帳號後重試。

## src/manage/extras.rs

manage-extras-the-sender-didnt-ask-for-a = 寄件人沒有要求讀取回條。

manage-extras-the-read-receipts-address-isnt-valid = 讀取回條的地址「{ $to }」無效。

manage-extras-message-belongs-to-another-account = 郵件屬於另一個帳號

manage-extras-this-account-has-no-domain = 此帳號的地址沒有網域。

manage-extras-this-message-is-too-large-to = 此郵件太大，無法整封轉寄。請以內嵌方式轉寄，並附上其附件。
manage-extras-this-message-couldnt-be-decrypted-to = 無法解密此郵件，因此無法將它當成新郵件來編輯。

manage-extras-this-mail-service-doesnt-offer-server = 此郵件服務不提供伺服器篩選器（ManageSieve）。

manage-extras-this-server-runs-no-sieve-scripts = 此帳號的篩選器不是 Sieve 指令碼，因此無法手動編寫。

manage-extras-only-imap-mailboxes-have-access-lists = 這裡只有 IMAP 信箱有存取清單。

manage-extras-this-server-doesnt-share-mailboxes-no = 此伺服器不支援共用信箱（不支援 ACL）。

## src/manage/mailbox_acl.rs

manage-mailbox-acl-name-someone = 請輸入要共用對象的人員或群組名稱。

manage-mailbox-acl-name-too-long = 該名稱太長（最多 { $most } 個字元）。

manage-mailbox-acl-name-has-control-characters = 該名稱含有無法傳送給伺服器的字元。

manage-mailbox-acl-not-a-server-folder = 此信箱不是伺服器上的資料夾，因此無法共用。

## src/manage/forwarding.rs

manage-forwarding-proton-aliases-use-the-accounts-sign-in = Proton 的別名（儲存在 Proton Pass 的隱藏電子郵件別名）使用 Proton 帳號本身的登入資訊：不需要 API 金鑰。

manage-forwarding-proton-address = Proton 地址
manage-forwarding-premium-address = 進階版地址

manage-forwarding-external-address = 外部地址

manage-forwarding-proton-aliases-need-a-proton-account = { $email } 並未直接登入 Proton，因此無法在此列出其 Proton 別名。

manage-forwarding-reading-the-aliass-activity-failed = 讀取別名的活動失敗

manage-forwarding-is-turned-off-at-turn-it = { $email } 在 { $label } 已關閉。請在「轉寄」設定中開啟，或在「寄件人」中選擇其他地址。

manage-forwarding-is-not-an-email-address = { $alias } 不是電子郵件地址

manage-forwarding-is-not-an-email-address-2 = { $recipient } 不是電子郵件地址

manage-forwarding-mailboxes = 信箱

manage-forwarding-recipients = 收件人

manage-forwarding-make-an-api-key-in-simplelogin = 請在 SimpleLogin 的「API Keys」中建立 API 金鑰。

manage-forwarding-make-an-api-access-token-in = 請在 addy.io 的「Settings」→「API」中建立 API 存取權杖。

manage-forwarding-copy-the-api-key-from-the = 請從 Firefox Relay 設定頁面底部拷貝 API 金鑰。

manage-forwarding-your-domain = 你的網域

manage-forwarding-your-subdomain = 你的子網域

manage-forwarding-premium = 進階版

manage-forwarding-free = 免費版

manage-forwarding-random-words = 隨機單字

manage-forwarding-random-characters = 隨機字元

manage-forwarding-no-longer-exists-at = { $email } 在 { $service } 已不存在。

manage-forwarding-is-no-longer-an-alias-picacho = { $email } 已不再是 Picacho 可用來寄信的別名。

## src/manage/jmap.rs

manage-jmap-this-account-has-no-folder = 此帳號沒有「{ $label }」資料夾。

manage-jmap-the-folder-no-longer-exists-on = 伺服器上已不存在資料夾「{ $name }」。

manage-jmap-mail-cant-be-moved-to = 郵件無法移至「{ $label }」。

manage-jmap-only-jmap-accounts-are-shared-this = 只有 JMAP 帳號能以這種方式共用。

manage-jmap-only-a-jmap-accounts-own-sign = 只有 JMAP 帳號本身的登入才有與其共用的帳號。

manage-jmap-this-shared-account-is-already-added = 已新增過這個共用帳號。

manage-jmap-this-message-isnt-from-this-jmap = 這封郵件不是來自此 JMAP 帳號。

manage-jmap-add-at-least-one-recipient = 請至少新增一位收件人。

manage-jmap-the-server-has-no-sending-identity = 伺服器上沒有 { $from } 的寄件身分。請在你的郵件服務設定中新增。

manage-jmap-the-message-has-no-sender = 這封郵件沒有寄件人。

manage-jmap-the-message-went-to-its-other = 這封郵件已寄給其他收件人，但沒有寄給 { $address }。

manage-jmap-only-jmap-servers-hold-messages-this = 只有 JMAP 伺服器能以這種方式保存郵件。

manage-jmap-only-jmap-servers-keep-threads = 只有 JMAP 伺服器會保存對話。

manage-jmap-only-jmap-servers-report-this = 只有 JMAP 伺服器會回報這項資訊。

manage-jmap-only-jmap-servers-keep-identities = 只有 JMAP 伺服器會保存身分。

manage-jmap-this-message-has-no-conversation-on = 這封郵件在伺服器上沒有對話。

manage-jmap-only-jmap-accounts-copy-between-themselves = 只有 JMAP 帳號之間能在伺服器上互相拷貝。

manage-jmap-these-accounts-dont-share-a-sign = 這些帳號不共用登入，因此伺服器無法在它們之間拷貝。

manage-jmap-the-account-to-copy-from-isnt = 找不到要拷貝來源的帳號。

manage-jmap-attachment-not-found = 找不到附件

manage-jmap-enter-a-folder-name-without = 請輸入不含「/」的資料夾名稱。

manage-jmap-only-jmap-folders-are-moved-this = 只有 JMAP 和 Tuta 資料夾能以這種方式移動。

manage-jmap-a-folder-cant-go-inside-itself = 資料夾無法移入它自己。

manage-jmap-you-may-not-make-folders-inside = 你不能在「{ $folder }」內建立資料夾。

manage-jmap-only-jmap-folders-are-subscribed-to = 只有 IMAP 和 JMAP 資料夾能以這種方式訂閱。

manage-jmap-only-jmap-folders-are-listed-this = 只有 IMAP 和 JMAP 資料夾能以這種方式列出。

manage-jmap-this-jmap-server-has-no-server = 這個 JMAP 伺服器沒有伺服器端篩選器，只有自動回覆。

manage-jmap-this-jmap-server-doesnt-offer-server = 這個 JMAP 伺服器不提供伺服器端篩選器（JMAP for Sieve Scripts）。

## src/manage/large.rs

manage-large-invalid-download-folder = 下載資料夾無效

manage-large-this-message-is-larger-than-picacho = 這封郵件超過 Picacho 可完整下載的大小。

manage-large-message-no-longer-exists-on-the = 伺服器上已不存在這封郵件

manage-large-this-attachment-is-larger-than-picacho = 這個附件超過 Picacho 可下載的大小（1 GB）。

manage-large-invalid-imap-section = IMAP 區段無效

manage-large-the-message-no-longer-exists-on = 伺服器上已不存在這封郵件

manage-large-this-attachment-is-too-large = 這個附件太大。

manage-large-the-attachments-encoding-is-damaged = 附件的編碼已損毀

## src/manage/local_ai/mod.rs

manage-local-ai-the-downloaded-model-isnt-the-published = 下載的模型與已發布的版本不符，因此未安裝。

manage-local-ai-the-isnt-published-yet-and-isnt = { $model }尚未發布，且 { $path } 不存在，無法從該處安裝（請使用 models/{ $id }/train.py 訓練）

manage-local-ai-isnt-installed = { $label } 尚未安裝。

manage-local-ai-the-model-has-no-threshold = 模型沒有門檻值

manage-local-ai-couldnt-delete = 無法刪除 { $path }

manage-local-ai-couldnt-delete-2 = 無法刪除 { $dir }

manage-local-ai-the-model-wont-load = { $model }無法載入：該檔案不是 Picacho 可執行的模型。請刪除後重新下載。

## src/manage/local_ai/replies.rs

manage-local-ai-replies-the-reply-model-has-outputs-but = 回覆模型有 { $classes } 個輸出，但預期應有 { $count } 種回覆

manage-local-ai-categories-the-model-has-outputs-but = 收件匣分類模型有 { $classes } 個輸出，但預期應有 { $count } 個分類

## src/manage/local_ai/runtime.rs

manage-local-ai-runtime-couldnt-read = 無法讀取 { $path }

manage-local-ai-runtime-not-a-picacho-model = 不是 Picacho 模型

manage-local-ai-runtime-the-models-dimensions-are-out-of = 模型的維度超出範圍

manage-local-ai-runtime-the-model-file-is-incomplete = 模型檔案不完整

manage-local-ai-runtime-the-model-has-invalid-weights = 模型的權重無效

manage-local-ai-runtime-not-a-picacho-tagger-model = 不是 Picacho 標記模型

## src/manage/model.rs

manage-model-enter-a-valid-email-address = 請輸入有效的電子郵件地址。

manage-model-enter-a-name-without-line-breaks = 請輸入不含換行的名稱。

manage-model-enter-a-valid-reply-to-address = 請輸入有效的 Reply-To 地址。

manage-model-enter-valid-automatic-cc-addresses = 請輸入最多 20 個有效的自動副本地址，以逗號分隔。

manage-model-enter-valid-automatic-bcc-addresses = 請輸入最多 20 個有效的自動密件副本地址，以逗號分隔。

manage-model-enter-a-valid-outgoing-server-hostname = 請輸入有效的寄件伺服器主機名稱。

manage-model-ports-must-be-between-1-and = 連接埠必須介於 1 到 65535 之間。

manage-model-enter-a-sign-in-name-without = 請輸入不含換行的登入名稱。

manage-model-enter-valid-incoming-and-smtp-server = 請輸入有效的收件伺服器與 SMTP 伺服器主機名稱。

manage-model-browser-sign-in-isnt-set-up = 此版本尚未為 { $label } 設定瀏覽器登入。

manage-model-oauth-is-available-for-pinal-mail = OAuth 適用於 Pinal Mail、Gmail、Outlook、JMAP 伺服器，以及使用組織登入的 IMAP、POP3 和 Exchange 伺服器。

manage-model-single-sign-on-needs-browser-sign = 單一登入需要使用瀏覽器登入。

manage-model-the-gmail-api-and-microsoft-graph = Gmail API 和 Microsoft Graph 僅適用於使用瀏覽器登入的 Gmail 和 Outlook 帳號。

manage-model-single-sign-on-is-for-imap = 單一登入適用於 IMAP、POP3 和 Exchange Server 帳號。

manage-model-enter-the-exchange-server-to-sign-in = 請輸入要以組織身分登入的 Exchange 伺服器：登入對象即為該伺服器。

manage-model-choose-kerberos-or-single-sign-on = 請選擇 Kerberos 或單一登入，不能兩者並用。

manage-model-enter-the-sign-in-services-address = 請輸入登入服務的地址（其簽發者 URL）。

manage-model-the-sign-in-services-address-must = 登入服務的地址必須以 https:// 開頭。

manage-model-the-sign-in-scopes-cant-contain = 登入範圍不能包含換行。

manage-model-starttls-is-only-used-for-imap = STARTTLS 僅用於 IMAP 和 POP3。

manage-model-the-sign-in-name-cant-contain = 登入名稱不能包含換行。

manage-model-kerberos-sign-in-is-for-imap = Kerberos 登入適用於 IMAP 和 POP3 帳號。

manage-model-kerberos-sign-in-isnt-available-on = 手機和平板電腦無法使用 Kerberos 登入。

manage-model-basic-sign-in-is-for-exchange = 基本登入適用於以密碼登入的 Exchange 帳號。

manage-model-other = 其他

manage-model-api-token = API 權杖

manage-model-app-password = 應用程式密碼

manage-model-app-password-2 = 應用程式密碼

manage-model-app-specific-password = 應用程式專用密碼

manage-model-bridge-password = Bridge 密碼

manage-model-proton-password = Proton 密碼

manage-model-password = 密碼

manage-model-this-copy-of-picacho-was-built = 這份 Picacho 在建置時未包含 Google 登入，因此只能使用應用程式密碼連接 Gmail。

manage-model-this-copy-of-picacho-was-built-2 = 這份 Picacho 在建置時未包含 Microsoft 登入，因此只能使用應用程式密碼連接 Outlook。

manage-model-turn-on-2-step-verification-in = 請在你的 Google 帳戶中開啟兩步驟驗證，然後建立應用程式密碼並貼到這裡。空格會被忽略。

manage-model-icloud-needs-an-app-specific-password = iCloud 需要使用在 Apple 帳號中建立的應用程式專用密碼。

manage-model-picacho-talks-to-fastmail-over-jmap = Picacho 透過 JMAP 與 Fastmail 連線。請建立具有郵件存取權限的 API 權杖（若要在此使用寄信和篩選器，也需要這些權限），然後貼到這裡。

manage-model-turn-on-imap-in-zoho-mail = 請在 Zoho Mail 設定中開啟 IMAP，然後建立應用程式密碼。

manage-model-open-proton-mail-bridge-choose-your = 開啟 Proton Mail Bridge，選擇你的帳號並拷貝其信箱密碼。Bridge 必須保持執行，且其憑證必須受信任。

manage-model-picacho-signs-in-to-proton-directly = Picacho 會直接登入 Proton，不需要 Proton Mail Bridge。郵件會在這部裝置上以你的金鑰解密，金鑰絕不會離開這部裝置。

manage-model-turn-on-two-step-verification-in = 請在你的 Microsoft 帳戶中開啟兩步驟驗證，然後建立應用程式密碼並貼到這裡。公司或學校帳戶必須經管理員允許才能使用。

manage-model-inbox = 收件匣

manage-model-starred = 已加星號

manage-model-sent = 寄件備份

manage-model-drafts = 草稿

manage-model-archive = 封存

manage-model-spam = 垃圾郵件

manage-model-trash = 垃圾桶

manage-model-folder = 資料夾

manage-model-all-mail = 所有郵件

## src/manage/openpgp.rs

manage-openpgp-the-openpgp-keyring-couldnt-be-read = 無法讀取 OpenPGP 金鑰圈。

manage-openpgp-paste-or-choose-an-armored-openpgp = 請貼上或選擇 ASCII 封裝的 OpenPGP 金鑰。

manage-openpgp-that-secret-key-couldnt-be-read = 無法讀取該私密金鑰。

manage-openpgp-that-keys-signatures-dont-check-out = 該金鑰的簽章驗證未通過。

manage-openpgp-that-public-key-couldnt-be-read = 無法讀取該公開金鑰。

manage-openpgp-no-openpgp-keys-were-found-keys = 找不到 OpenPGP 金鑰。金鑰應以 -----BEGIN PGP PUBLIC KEY BLOCK----- 或 -----BEGIN PGP PRIVATE KEY BLOCK----- 開頭。

manage-openpgp-no-usable-key-for-was-found = 找不到 { $email } 可用的金鑰。

manage-openpgp-paste-the-whole-fingerprint = 請貼上完整的指紋（{ $count } 個字元）；簡短的金鑰 ID 可能遭到偽造。

manage-openpgp-that-fingerprint-doesnt-match-this-key = 該指紋與此金鑰不符。在查明原因之前請勿使用這把金鑰：它可能不是對方的。

manage-openpgp-this-key-has-a-passphrase-enter = 這把金鑰有密語。請輸入密語以匯入金鑰。

manage-openpgp-the-passphrase-is-wrong = 密語不正確。

manage-openpgp-the-key-couldnt-be-unlocked = 無法解鎖金鑰。

manage-openpgp-a-subkey-couldnt-be-unlocked = 無法解鎖子金鑰。

manage-openpgp-theres-no-openpgp-key-of-yours = 沒有你的 { $from } 可用的 OpenPGP 金鑰。請在「設定 → 加密」中匯入，或關閉「簽章」。

manage-openpgp-v5-keys-dont-sign = 只有 GnuPG 能驗證你的第 5 版金鑰所作的簽章。請關閉「簽章」，或使用其他金鑰。

manage-openpgp-v5-keys-arent-changed = Picacho 無法更改第 5 版金鑰。請使用 GnuPG。

manage-openpgp-v5-keys-arent-published = 第 5 版金鑰不會發布：除 GnuPG 外，很少有應用程式能讀取。

manage-openpgp-key-version-unsupported = Picacho 無法讀取第 { $version } 版金鑰。

manage-openpgp-key-algorithm-unsupported = Picacho 無法使用此金鑰：不支援 { $algorithm }。

manage-openpgp-your-key-doesnt-sign = 你的 OpenPGP 金鑰 { $key } 不能用於簽章。請在「設定 → 加密」中建立或匯入另一個，或關閉「簽章」。

manage-openpgp-theres-no-openpgp-key-for-import = 沒有 { $addresses } 可用的 OpenPGP 金鑰。請在「設定 → 加密」中匯入對方的金鑰，或關閉「加密」。

manage-openpgp-cant-be-encrypted = 無法加密：{ $reasons }。

manage-openpgp-your-key-cant-be-encrypted-to = 無法加密至你自己的 { $email } OpenPGP 金鑰，因此你將無法閱讀「已寄出」中的副本。請在「設定 → 加密」中續期或建立另一個金鑰，或關閉「加密」。

manage-openpgp-inline-pgp-sends-plain-text-only = 內嵌 PGP 只能寄送純文字。請關閉格式設定，或改用 PGP/MIME。

manage-openpgp-enter-the-address-the-key-is = 請輸入此金鑰所屬的地址。

manage-openpgp-the-key-couldnt-be-made = 無法建立金鑰。

manage-openpgp-this-isnt-an-autocrypt-setup-message = 這不是 Autocrypt 設定郵件。

manage-openpgp-enter-the-setup-codes-36-digits = 請輸入設定碼的 36 位數字。

manage-openpgp-the-setup-message-cant-be-read = 無法讀取設定郵件。

manage-openpgp-that-setup-code-doesnt-open-it = 該設定碼無法開啟它。

manage-openpgp-warning-the-sender-inside-the-message = 警告：郵件內的寄件人（{ $protected }）與顯示的寄件人（{ $outer }）不同，且沒有任何簽章可證明

manage-openpgp-not-signed = 未簽章

manage-openpgp-files-not-signed = 警告：簽章未涵蓋這些檔案，任何人都可能加入它們：{ $files }

manage-openpgp-files-not-encrypted = 警告：這些檔案未與郵件一同加密，任何人都可能加入它們：{ $files }

manage-openpgp-an-unnamed-file = 未命名的檔案

manage-openpgp-signed-by = 由 { $who } 簽章

manage-openpgp-signed-by-who-isnt-the-sender = 由 { $who } 簽章，但此人不是顯示的寄件人

manage-openpgp-signed-by-unconfirmed-key = 由 { $who } 簽章，所用金鑰只是隨郵件而來，尚未經過驗證

manage-openpgp-signed-by-a-key-you-havent = 已簽章，所用金鑰你尚未匯入

manage-openpgp-the-signature-doesnt-match-the-message = 簽章不符：郵件可能已被更改

## src/manage/openpgp/keys.rs

manage-openpgp-keys-the-revocation-couldnt-be-made = 無法建立撤銷憑證。

manage-openpgp-keys-a-self-signature-on-the-key = 無法讀取金鑰上的自我簽章。

manage-openpgp-keys-choose-a-time-between-a-second = 請選擇介於金鑰建立後一秒到 136 年之間的時間。

manage-openpgp-keys-the-key-couldnt-be-re-signed = 無法重新簽署金鑰。

manage-openpgp-keys-this-key-has-no-self-signature = 這把金鑰沒有可用來設定到期時間的自我簽章。

manage-openpgp-keys-that-isnt-one-of-your-keys = 這不是你的金鑰。

## src/manage/organize.rs

manage-organize-from = 寄件人

manage-organize-to-or-cc = 收件人或副本

manage-organize-subject = 主旨

manage-organize-anywhere = 任何位置

manage-organize-mark-as-read = 標示為已讀

manage-organize-star = 加上星號

manage-organize-archive = 封存

manage-organize-move-to-spam = 移至垃圾郵件

manage-organize-move-to-trash = 移至垃圾桶

manage-organize-move-to = 移至「{ $folder }」

manage-organize-label = 加上標籤「{ $label }」

## src/manage/parcels/mod.rs

manage-parcels-order = 訂單 { $order }

manage-parcels-ordered = 已下單

manage-parcels-shipped = 已出貨

manage-parcels-in-transit = 運送中

manage-parcels-out-for-delivery = 配送中

manage-parcels-ready-for-pickup = 可取件

manage-parcels-delivered = 已送達

manage-parcels-delayed-or-a-problem = 延遲或發生問題

manage-parcels-returned = 已退回

manage-parcels-cancelled = 已取消

## src/manage/parcels/summary.rs

manage-parcels-summary-probably-delivered = 可能已送達

## src/manage/proton.rs

manage-proton-the-proton-account-its-aliases-come = 這些別名所屬的 Proton 帳號已不在 Picacho 中。

manage-proton-choose-one-of-the-accounts-folders = 請選擇此帳號的其中一個資料夾。

manage-proton-the-folder-no-longer-exists-at = Proton 上已不存在資料夾「{ $name }」。

manage-proton-enter-your-proton-password = 請輸入你的 Proton 密碼。

manage-proton-sign-in-cancelled = 登入已取消。

manage-proton-this-sign-in-has-ended-start = 這次登入已結束。請使用密碼重新開始。

manage-proton-that-proton-account-doesnt-have-sign = 該 Proton 帳號沒有 { $email }。請登入它所屬的帳號。

manage-proton-is-already-added = 已新增過 { $email }。

manage-proton-this-message-isnt-from-proton = 這封郵件不是來自 Proton。

manage-proton-message-exceeds-the-download-limit = 郵件超過下載上限。

manage-proton-proton-doesnt-move-mail-to = Proton 不會將郵件移至「{ $label }」。

manage-proton-a-draft-at-proton-is-too = Proton 上有一份草稿太大，無法在此開啟。

manage-proton-add-at-least-one-recipient = 請至少新增一位收件人。

## src/manage/remote_search.rs

manage-remote-search-pop3-servers-cant-search-only-mail = POP3 伺服器無法搜尋，只會搜尋這部裝置上的郵件。

manage-remote-search-drafts-are-searched-on-this-computer = 草稿會在這部裝置上搜尋。

manage-remote-search-type-something-to-search-for = 請輸入要搜尋的內容。

## src/manage/smime.rs

manage-smime-the-s-mime-certificates-couldnt-be = 無法讀取 S/MIME 憑證。

manage-smime-that-isnt-a-pkcs-12-file = 這不是 PKCS#12 檔案（.p12 或 .pfx）。

manage-smime-the-password-is-wrong-or-the = 密碼不正確，或檔案已損毀。

manage-smime-the-file-has-no-certificate = 檔案中沒有憑證。

manage-smime-the-file-has-no-private-key = 檔案中沒有私密金鑰。

manage-smime-the-files-key-doesnt-belong-to = 檔案中的金鑰不屬於其憑證。

manage-smime-the-certificate-names-no-email-address = 憑證中未指定電子郵件地址。

manage-smime-that-isnt-a-certificate-pem-crt = 這不是憑證（.pem、.crt 或 .cer）。

manage-smime-theres-no-s-mime-certificate-of = 沒有你的 { $from } 可用的 S/MIME 憑證。請在「設定 → 加密」中匯入，或關閉「簽章」。

manage-smime-theres-no-s-mime-certificate-for = 沒有 { $addresses } 可用的 S/MIME 憑證。對方需要先寄給你已簽章的郵件，或者你可以在「設定 → 加密」中匯入對方的憑證。

manage-smime-the-message-couldnt-be-encrypted-with = 無法使用 S/MIME 加密這封郵件。

manage-smime-a-revocation-lists-path-cant-be = 無法讀取撤銷清單的路徑：{ $file }

manage-smime-isnt-a-revocation-list-pem = { $file } 不是撤銷清單（PEM）。

manage-smime-the-signers-certificate-names-no-address = 簽署者的憑證中未指定地址。

manage-smime-not-signed = 未簽章

manage-smime-signed-by-s-mime = 由 { $who } 簽章（S/MIME）

manage-smime-signed-by-s-mime-with-a = 由 { $who } 簽章（S/MIME），所用憑證沒有任何受信任的機構擔保

manage-smime-signed-by-s-mime-weak-key = 由 { $who } 簽章（S/MIME），所用金鑰太短，無法信任

manage-smime-signed-by-s-mime-on-behalf = 由 { $who } 簽章（S/MIME），代表所顯示的寄件者寄出

manage-smime-signed-by-s-mime-on-behalf-untrusted = 由 { $who } 簽章（S/MIME），代表所顯示的寄件者寄出，所用憑證沒有任何受信任的機構擔保

manage-smime-signed-by-s-mime-who-isnt = 由 { $who } 簽章（S/MIME），但此人不是顯示的寄件人

manage-smime-signed-by-s-mime-whose-certificate = 由 { $who } 簽章（S/MIME），但其憑證已被撤銷

manage-smime-signed-with-s-mime-by-a = 已使用 S/MIME 簽章，所用憑證未包含在郵件中，因此無法驗證

manage-smime-the-s-mime-signature-doesnt-match = S/MIME 簽章不符：郵件可能已被更改

manage-smime-an-unknown-signer = 未知的簽署者

## src/manage/smime/revocation.rs

manage-smime-revocation-isnt-a-valid-address = { $url } 不是有效的地址。

manage-smime-revocation-revocation-is-fetched-over-http-only = 撤銷資訊只能透過 HTTP 取得，不能使用 { $scheme }。

manage-smime-revocation-names-no-server = { $url } 未指定伺服器。

manage-smime-revocation-is-on-a-local-network = { $url } 位於區域網路中。

manage-smime-revocation-the-revocation-servers-answer-is-too = 撤銷伺服器的回應太大。

manage-smime-revocation-answered = { $url } 回應了 { $status }。

manage-smime-revocation-couldnt-fetch = 無法取得 { $url }。

manage-smime-revocation-couldnt-ask = 無法詢問 { $url }。

manage-smime-revocation-the-revocation-servers-answer-isnt-a = 撤銷伺服器的回應不是撤銷清單。

manage-smime-revocation-its-certificate-names-no-revocation-list = 其憑證未指定撤銷清單。

manage-smime-revocation-its-revocation-list-hasnt-been-fetched = 尚未取得其撤銷清單。

manage-smime-revocation-no-revocation-list-could-be-fetched = 無法取得任何撤銷清單。

manage-smime-revocation-gave-a-list-its-issuer-didnt = { $url } 提供的清單不是由其簽發者簽署，或已過期。

## 簽發者簽署的撤銷清單無法說明該憑證是否已撤銷的原因。{ $why } 為下列其中一種原因。
manage-smime-revocation-list-doesnt-apply = { $url } 提供的清單未涵蓋此憑證：{ $why }

manage-smime-revocation-list-unreadable = 無法讀取

manage-smime-revocation-list-indirect = 它是代表另一個機構簽發的

manage-smime-revocation-list-delta = 它只列出自另一份清單以來的變更

manage-smime-revocation-list-unsupported = 它有 Picacho 無法理解的限制

manage-smime-revocation-list-for-other-certificates = 它適用於其他憑證

manage-smime-revocation-list-only-some-reasons = { $url } 提供的清單只列出因部分原因而撤銷的憑證，其中沒有此憑證。

manage-smime-revocation-list-after-it-ended = { $url } 提供的清單晚於此憑證的到期時間，可能已不再列出它。

manage-smime-revocation-the-request-couldnt-be-made = 無法發出請求

manage-smime-revocation-the-answer-isnt-an-ocsp-response = 回應不是 OCSP 回應

manage-smime-revocation-the-responder-couldnt-answer = 回應端無法回答

manage-smime-revocation-the-answer-is-incomplete = 回應不完整

manage-smime-revocation-the-answer-isnt-signed-by-the = 回應並非由該憑證的簽發者簽署

manage-smime-revocation-the-answer-isnt-about-this-certificate = 回應與此憑證無關

manage-smime-revocation-the-answer-is-out-of-date = 回應已過期

manage-smime-revocation-answer-after-it-ended = 憑證已到期，回應未涵蓋那麼早的時間

manage-smime-revocation-the-responder-doesnt-know-this-certificate = 回應端不認得此憑證

## src/manage/follow_up.rs

manage-follow-up-in-a-day = 一天後

manage-follow-up-in-days = { $count } 天後

manage-follow-up-in-a-week = 一週後

manage-follow-up-in-two-weeks = 兩週後

manage-follow-up-tomorrow = 明天

manage-follow-up-no-message-id = 這封郵件沒有 Message-ID，因此無法辨識對它的回覆。

manage-follow-up-another-account = 郵件屬於另一個帳號

manage-follow-up-choose-a-time-in-the-future = 請選擇未來的時間。

manage-follow-up-already-replied = { $sender } 已回覆。

manage-follow-up-not-noted = 未為它設定提醒：{ $error }

## src/manage/snooze.rs

manage-snooze-snoozing-needs-mail-kept-on-the = 延後郵件需要將郵件保留在伺服器上。

manage-snooze-choose-a-time-in-the-future = 請選擇未來的時間。

manage-snooze-choose-messages-to-snooze = 請選擇要延後的郵件。

manage-snooze-message-belongs-to-another-account = 郵件屬於另一個帳號

manage-snooze-this-message-has-no-message-id = 這封郵件沒有 Message-ID，因此無法再找到它以喚醒。

manage-snooze-proton-didnt-keep-the-new-folder = Proton 沒有保留新資料夾。
manage-snooze-the-server-didnt-keep-the-new = 伺服器沒有保留新的資料夾。

manage-snooze-create-the-folder = 建立「{ $label }」資料夾

manage-snooze-move-snoozed-mail-back = 將已延後的郵件移回

manage-status-waiting-for-your-browser = 正在等待瀏覽器…

manage-status-signed-in-finishing-up = 已登入，正在完成…

manage-status-connecting-to-your-mailbox = 正在連線到信箱…

manage-status-finish-protons-check-in-the-window = 請在開啟的視窗中完成 Proton 的驗證…

manage-status-cannot-access-saved-credentials = 無法讀取已儲存的登入資訊

manage-status-sign-in-needs-attention = 登入需要處理

manage-status-proton-didnt-register-this-device-for = Proton 未登錄這部裝置的推播通知

manage-status-checking-mail = 正在檢查郵件

manage-status-downloading-messages = 正在下載郵件

manage-status-opening-a-message = 正在開啟郵件

manage-status-updating-messages = 正在更新郵件

manage-status-sending-mail = 正在寄送郵件

manage-status-push-notifications = 推播通知

manage-status-this-mailbox-gets-no-new-mail = 在 Proton 接受這部裝置之前，這個信箱不會收到新郵件通知：開啟推播通知時，檢查郵件不會提示有新郵件。請選擇「重試」，或關閉推播通知，讓檢查郵件時再次提示新郵件。

manage-status-your-draft-has-been-kept-check = 草稿已保留。請檢查登入、收件人與寄件伺服器，然後再次寄送。

manage-status-the-server-is-limiting-how-much = 伺服器正在限制這個帳號的下載量，就像 Gmail 在大量使用後那樣。檢查與下載會暫停並自動恢復；這裡的郵件和開啟郵件不受影響。

manage-status-allow-picacho-to-access-your-system = 請允許 Picacho 使用系統鑰匙圈，然後選擇「重試」。如果已儲存的登入資訊遺失，請重新登入。這個信箱的檢查已暫停。

manage-status-the-server-could-not-accept-your = 伺服器拒絕了您的登入。請重新登入，或更新應用程式密碼。這個信箱的檢查已暫停。

manage-status-check-your-connection-and-server-settings = 請檢查網路連線與伺服器設定，然後再試一次。這裡的郵件仍可閱讀，檢查會依這個信箱的排程繼續。

manage-status-todays-background-download-allowance = 這個帳號今天的背景下載額度已用完，將於 { $local } 恢復

manage-status-the-server-is-limiting-this-account = 伺服器正在限制這個帳號，背景同步將於 { $local } 恢復

manage-store-couldnt-copy-the-local-database = 無法拷貝本機資料庫

manage-store-couldnt-replace-the-local-database = 無法取代本機資料庫

manage-store-couldnt-open-the-local-database-again = 無法重新開啟本機資料庫

manage-sealed-files-couldnt-encrypt-a-file = 無法加密草稿的檔案。

manage-sealed-files-an-encrypted-file-is-damaged = 草稿的加密檔案已損毀，無法讀取。

manage-sealed-files-this-file-is-encrypted-with-a-key = 這份草稿的檔案是以本機資料庫的金鑰加密，而該金鑰已不存在。

manage-sealed-files-some-files-couldnt-follow = { $count ->
        [one] 有 1 個草稿檔案
       *[other] 有 { $count } 個草稿檔案
    }無法依本機資料庫的加密設定轉換。Picacho 會保留所需的金鑰並再次嘗試。

manage-sealed-files-couldnt-keep-track = 無法記錄草稿檔案的轉換進度

manage-store-the-server-did-not-supply-a = 伺服器未提供有效的 UIDVALIDITY

manage-store-invalid-mailbox-snapshot = 無效的信箱快照

manage-store-couldnt-compact-the-mail-cache = 無法壓縮郵件快取

manage-store-invalid-mailbox-update = 無效的信箱更新

manage-store-couldnt-save-this-setting = 無法儲存這項設定：{ $why }

manage-store-couldnt-save-this-setting-the-cache = 無法儲存這項設定：快取持續忙碌中

manage-store-a-saved-message-source-is-damaged = 已儲存的郵件原始檔已損毀

manage-store-a-saved-message-source-is-damaged-2 = 已儲存的郵件原始檔已損毀：解壓縮後超過 { $limit } 位元組

manage-store-cannot-access-the-system-keychain = 無法存取系統鑰匙圈

manage-store-cannot-access-the-system-keychain-2 = 無法存取系統鑰匙圈：{ $error }

manage-store-the-keychain-entry-is-missing-locked = 鑰匙圈項目遺失、已鎖定，或存取遭拒

manage-store-saved-credentials-could-not-be-read = 無法讀取已儲存的登入資訊

manage-store-a-part-of-a-keychain-entry = 鑰匙圈項目的一部分遺失

manage-store-the-keychain-entry-is-locked-or = 鑰匙圈項目已鎖定，或存取遭拒

manage-store-could-not-securely-save-to-the = 無法儲存到系統鑰匙圈

manage-store-could-not-remove-a-keychain-entry = 無法移除鑰匙圈項目

manage-store-could-not-securely-save-credentials-to = 無法將登入資訊儲存到系統鑰匙圈

manage-subscriptions-the-senders-request-to-unsubscribe-couldnt = 無法驗證寄件人的取消訂閱要求。

manage-subscriptions-the-senders-unsubscribe-address-isnt-valid = 寄件人的取消訂閱位址無效。

manage-subscriptions-the-senders-unsubscribe-address-is-on = 寄件人的取消訂閱位址位於區域網路。

manage-subscriptions-the-senders-redirect-had-no-address = 寄件人的重新導向沒有位址。

manage-subscriptions-the-sender-redirected-the-request-to = 寄件人將要求重新導向到非 HTTPS 的位址。

manage-subscriptions-the-sender-redirected-the-request-to-2 = 寄件人將要求重新導向到區域網路上的位址。

manage-subscriptions-the-sender-refused-the-request = 寄件人拒絕了要求（{ $status }）。

manage-subscriptions-the-sender-redirected-the-request-too = 寄件人將要求重新導向的次數過多。

manage-summarize-turn-on-first = 請先開啟摘要。

manage-summarize-stopped = 摘要已停止。

manage-summarize-unavailable = 這部裝置上沒有任何功能能以您的語言摘要郵件。

manage-summarize-download-first = 請先下載摘要模型（設定 → 本機 AI → 摘要）。

manage-summarize-empty = { $service } 沒有為這封郵件寫出任何內容。

manage-summarize-system-failed = { $service } 無法摘要這封郵件。

manage-summarize-system-refused = { $service } 拒絕摘要這封郵件。

manage-summarize-too-long = 這封郵件對 { $service } 而言太長。

manage-summarize-system-language = { $service } 不支援以您的語言撰寫。

manage-summarize-system-unavailable = { $service } 尚未就緒，請稍後再試。

manage-summarize-system-busy = { $service } 忙碌中，請稍後再試。

manage-undo-only-moves-of-this-accounts-mail = 只有這個帳號郵件的移動可以復原。

manage-undo-move-messages-back = 將郵件移回

manage-vault-couldnt-move-the-unreadable-database-aside = 無法移開無法讀取的資料庫

manage-vault-couldnt-read-the-local-database = 無法讀取本機資料庫

manage-vault-couldnt-read-which-keychain-entry-has = 無法讀取哪個鑰匙圈項目存有資料庫金鑰

manage-vault-picachos-local-database-is-encrypted-and = Picacho 的本機資料庫已加密，而系統鑰匙圈沒有提供金鑰。請解鎖鑰匙圈，或允許 Picacho 使用，然後再試一次。

manage-vault-couldnt-save-the-database-key-in = 無法將資料庫金鑰儲存到系統鑰匙圈

manage-vault-the-system-keychain-didnt-keep-the = 系統鑰匙圈沒有保留資料庫金鑰，因此資料庫未加密。

manage-vault-picachos-local-database-is-encrypted-but = Picacho 的本機資料庫已加密，但系統鑰匙圈中沒有它的金鑰。如果鑰匙圈已重設，或這個資料夾來自其他電腦或帳號，就無法讀取資料庫。

manage-vault-picachos-local-database-couldnt-be-decrypted = 無法以系統鑰匙圈中的金鑰解密 Picacho 的本機資料庫。

manage-watch-protons-events-failed = Proton 的事件失敗

manage-watch-jmaps-events-failed = JMAP 的事件失敗

manage-watch-idle-failed = IDLE 失敗

manage-widgets-details-hidden = 詳細資料已隱藏

manage-widgets-account-number = 帳號 { $number }

manage-widgets-workspace-number = 工作區 { $number }

manage-widgets-event = 活動

manage-widgets-package = 包裹

manage-widgets-refund = 退款

manage-widgets-purchase = 購買

manage-widgets-trip = 行程

manage-widgets-no-title = （無標題）

manage-widgets-picacho-open-to-sign-in = Picacho — 開啟以登入

manage-widgets-picacho-all-caught-up = Picacho — 已全部讀完

manage-widgets-picacho-unread-messages = Picacho — { $count ->
        [one] { $count } 封未讀郵件
       *[other] { $count } 封未讀郵件
    }

manage-widgets-unknown = （未知）

manage-widgets-no-subject = （無主旨）

manage-widgets-upcoming = 即將到來：

manage-widgets-workspace = 工作區：{ $name }

manage-gmail-this-message-isnt-from-this-gmail = 這封郵件不是來自這個帳號。

manage-gmail-gmail-doesnt-move-mail-to = 這裡無法將郵件移到 { $label }。

manage-gmail-a-draft-at-gmail-is-too-large = 伺服器上的草稿太大，無法在這裡開啟。

manage-connection-this-isnt-available-for-accounts = 使用 { $service } 自家 API 而非 IMAP 的 { $service } 帳號無法使用此功能。

manage-api-filters-cant-do-this = { $service } 的篩選器無法執行此操作：{ $what }。

manage-calendar-exchange-always-sends-invitations = 對於有賓客的活動，Exchange 一律會自行寄送邀請。

manage-calendar-not-an-exchange-calendar = 不是 Exchange 行事曆。

manage-calendar-only-accounts-that-use-microsoft = 只有使用 Microsoft Graph 的 Outlook 帳號才會在這裡保存 Exchange 行事曆。

manage-contacts-only-accounts-that-use-microsoft = 只有使用 Microsoft Graph 的 Outlook 帳號才會在這裡保存 Exchange 聯絡人。

manage-contacts-exchange-contacts-have-one-address-book = Exchange 聯絡人在這裡保存於同一本通訊錄。

manage-contacts-contacts = 聯絡人

manage-contacts-on-this-computer = 在這部裝置上

manage-backend-it-went-as-inline-pgp = 這封郵件已以內嵌 PGP 寄出，每個檔案各自受到保護：Microsoft 365 無法整份接收這麼大的已簽章或已加密郵件。

manage-model-the-exchange-address-must-start-with = Exchange（EWS）位址必須以 https:// 開頭。

manage-calendar-only-exchange-accounts = 只有 Exchange 帳號才會以這種方式在這裡保存行事曆與聯絡人。

manage-calendar-not-a-google-calendar = 那不是您的 Google 行事曆之一。

manage-calendar-not-a-proton-calendar = 那不是您的 Proton 行事曆之一。

manage-calendar-only-google-accounts = 只有以 Google 登入的 Google 帳號才會以這種方式在這裡保存行事曆與聯絡人。

manage-calendar-only-proton-accounts = 只有未透過 Bridge 登入的 Proton 帳號才會以這種方式在這裡保存行事曆與聯絡人。

manage-calendar-proton-calendar-doesnt-send-invitations = Proton 的伺服器不會寄送邀請：Picacho 會以行事曆的位址寄出邀請電子郵件，就像 Proton 自己的應用程式一樣。

manage-calendar-proton-keeps-the-series-answer = 你的 Proton 行事曆中沒有這次重複；主辦人收到的是你寄出的回覆。

manage-calendar-subscribed-calendars-are-read-only = 訂閱的行事曆為唯讀：其中的活動屬於發布者。

manage-calendar-this-calendar-cant-say-when-people = 這個行事曆無法顯示他人何時有空。

manage-calendar-this-calendar-is-no-longer-on = 這個行事曆已不存在，請重新讀取您的行事曆。

manage-pim-sources-couldnt-read = 無法讀取 { $source }

manage-organize-text = 文字

manage-organize-header = 標頭

manage-organize-mailing-list = 郵寄清單

manage-organize-size-kb = 大小（KB）

manage-organize-attachments = 附件

manage-organize-category = 類別

manage-organize-op-contains = 包含

manage-organize-op-is = 為

manage-organize-op-starts-with = 開頭為

manage-organize-op-ends-with = 結尾為

manage-organize-op-matches-pattern = 符合模式

manage-organize-op-over = 大於

manage-organize-op-under = 小於

manage-organize-condition = { $field }{ $op }「{ $value }」

manage-organize-condition-not = 不是 { $field }{ $op }「{ $value }」

manage-organize-has-attachments = 有附件

manage-organize-has-no-attachments = 沒有附件

manage-organize-and = 且

manage-organize-or = 或

manage-organize-rule = 當 { $conditions } → { $actions }

manage-organize-dont-notify = 不通知

manage-organize-each-condition-needs-a-value = 請輸入條件要尋找的內容

manage-organize-name-the-header = 請輸入條件要檢查的標頭名稱，例如 X-Mailer

manage-organize-enter-a-size-in-kilobytes = 請輸入以 KB 為單位的大小，例如 500

manage-organize-choose-a-category = 請選擇類別

manage-organize-the-pattern-isnt-valid = 這個模式不是有效的規則運算式

manage-organize-name-the-folder-or-label = 請輸入資料夾或標籤的名稱

manage-organize-add-a-condition = 請為規則加入條件

manage-organize-add-an-action = 請為規則加入動作

manage-organize-a-rule-moves-mail-once = 一條規則只能將郵件移到一個位置

manage-organize-forward-to = 轉寄給 { $to }

manage-organize-redirect-to = 重新導向給 { $to }

manage-organize-auto-reply = 以「{ $template }」回覆

manage-organize-copy-to = 拷貝到「{ $folder }」

manage-organize-delete-forever = 永久刪除

manage-organize-play-sound = 播放「{ $sound }」

manage-organize-run-command = 執行「{ $command }」

manage-organize-choose-a-template = 請選擇用來回覆的範本

manage-organize-commands-arent-run-here = 規則無法在這部裝置上執行命令

manage-organize-the-command-isnt-valid = 命令不完整：請檢查引號

manage-organize-run-extension = 傳送給擴充功能「{ $extension }」

manage-organize-choose-an-extension = 請選擇要傳送給哪個擴充功能

manage-organize-type-valid-addresses = 請輸入要寄送的位址，以逗號分隔

manage-organize-too-many-addresses = 一條規則最多只能寄送給 10 個位址

manage-organize-not-after-sending = 寄出後，規則無法回覆、使用垃圾郵件或不通知，也無法檢視類別

manage-organize-rule-sent = 寄出後，當 { $conditions } → { $actions }

manage-composing-image-size-actual = 實際大小

manage-composing-image-size-large = 大（2048 px）

manage-composing-image-size-medium = 中（1280 px）

manage-composing-image-size-small = 小（640 px）

manage-merge-too-many-rows = 試算表的列數超過 { $max }。

manage-merge-the-file-is-empty = 檔案是空的。

manage-merge-no-rows-below-the-headings = 檔案的標題列下方沒有任何資料列。

manage-merge-too-large = 檔案太大，無法進行合併郵件。

manage-outgoing-cloud-couldnt-share = 無法將 { $name } 以連結分享

manage-outgoing-cloud-full = 雲端儲存空間已滿。

manage-outgoing-cloud-no-link = 雲端儲存空間沒有提供檔案的連結。

manage-outgoing-cloud-not-set-up = 尚未設定雲端儲存空間。

manage-outgoing-cloud-server-answered = 雲端儲存空間回應了錯誤 { $status }。

manage-outgoing-cloud-sign-in-failed = 雲端儲存空間不接受這組使用者名稱與密碼。

manage-outgoing-cloud-the-address-isnt-valid = 雲端儲存空間的位址無效。

manage-backend-shared-as-links = { $count ->
        [one] { $names } 已以連結分享。
       *[other] { $names } 已以連結分享。
    }

manage-outgoing-cloud-server-said = 雲端儲存空間表示：{ $message }

manage-outgoing-cloud-sign-in-again = 儲存空間不接受帳號的登入：請在「設定 → 撰寫 → 大型附件」中重新連線。

manage-outgoing-cloud-account-gone = 大型附件所要上傳的儲存空間所屬帳號已被移除。請在「設定 → 撰寫」中選擇其他帳號。

manage-outgoing-cloud-not-this-account = 這個帳號無法以那種方式分享檔案。

manage-merge-interrupted = Picacho 在寄送時停止了，這封郵件可能沒有寄出

manage-system-search-isnt-allowed = 當郵件隱藏於 Picacho 之外，或本機資料庫已加密時，郵件無法送入系統搜尋。

manage-system-search-stopped = 將郵件加入系統搜尋的作業意外停止，稍後會再次嘗試。

manage-system-search-no-subject = （無主旨）

manage-system-search-no-folder = 沒有供 Windows Search 檔案使用的資料夾。

manage-system-search-windows-search-off = 這部裝置上的 Windows Search 未執行，因此暫時無法從中找到這些郵件。請開啟 Windows Search 服務，或在「索引選項」中加入「{ $path }」。

manage-system-search-windows-search-denied = Windows Search 不允許 Picacho 加入它的資料夾。請在「索引選項」中加入「{ $path }」。

manage-system-search-windows-search-failed = Windows Search 無法加入 Picacho 的資料夾（{ $e }）。請在「索引選項」中加入「{ $path }」。

manage-system-search-couldnt-make-folder = 無法建立資料夾「{ $path }」

manage-system-search-couldnt-remove-folder = 無法移除資料夾「{ $path }」

manage-system-search-spotlight-unavailable = Picacho 在這裡無法使用 Spotlight。請從應用程式套件開啟 Picacho。

manage-system-search-spotlight-said = Spotlight 表示：{ $e }

manage-system-search-spotlight-didnt-answer = Spotlight 沒有回應。

manage-system-search-android-said = Android 的搜尋表示：{ $e }

manage-system-search-android-didnt-answer = Android 的搜尋沒有回應。

manage-system-search-android-full = { $count ->
        [one] Android 的搜尋容不下 1 封郵件，最新的郵件會保留。
       *[other] Android 的搜尋容不下 { $count } 封郵件，最新的郵件會保留。
    }

manage-system-search-from-on = { $from } · { $date }

manage-system-search-no-session-bus = 桌面的搜尋無法連到 Picacho：{ $e }

manage-connection-this-folder-is-kept-on = 這個資料夾保存在另一部伺服器（{ $host }）上。
manage-jmap-push-no-such-account = 沒有可供推播使用的這個 JMAP 帳號。

manage-unified-push-description = Picacho 的新郵件
manage-extras-this-server-keeps-no-folder-notes = 這部伺服器不保存資料夾備註。
manage-extras-this-server-doesnt-run-filters-for = 這部伺服器不對資料夾執行篩選器。
manage-extras-this-server-cant-keep-searches = 這部伺服器無法保存搜尋。
manage-extras-this-server-cant-send-decoded-parts = 這部伺服器無法依位址傳送已解碼的部分。
manage-extras-relayed-mail-goes-to-an-imap = 轉送的郵件會送到 IMAP 帳號的收件匣。
manage-calendar-only-caldav-servers-keep-working-hours = 只有 CalDAV 行事曆伺服器才會在這裡保存工作時間。
manage-calendar-this-calendar-isnt-shared-from-here = 這個行事曆無法從這裡分享：只有您自己的 CalDAV、JMAP、Google、Microsoft 365 與 Exchange 行事曆可以。
manage-calendar-not-someone-to-share-with = 那不是可分享的對象。
manage-contacts-these-address-books-arent-shared-from-here = 這些通訊錄無法從這裡分享：只有 CardDAV、JMAP、Exchange 與 Google Workspace 的通訊錄可以。
manage-contacts-microsoft-365-doesnt-share-address-books = Microsoft 365 不允許應用程式分享通訊錄，請在 Outlook 中分享。
manage-pim-sharing-thats-too-long-to-search-for = 內容太長，無法搜尋。
manage-pim-sharing-google-delegates-contacts-whole = Google 只以讀取與寫入的方式分享聯絡人：委派者可讀取並變更全部聯絡人。
manage-pim-sharing-not-an-exchange-address-book = 那不是這個信箱的通訊錄之一。

manage-contacts-a-directory-is-read-only = 目錄為唯讀：無法在這裡建立、重新命名或刪除其中的通訊錄。

manage-contacts-directory = 目錄

manage-contacts-no-directory-is-set-up = 尚未為這些聯絡人設定目錄。

manage-redirect-type-valid-addresses = 請輸入要重新導向的位址，以逗號分隔

manage-redirect-isnt-a-valid-address = 「{ $address }」不是有效的位址

manage-redirect-too-many-addresses = 一封郵件最多只能重新導向到 { $count } 個位址

manage-redirect-not-a-message = 無法讀取這封郵件的原始檔，因此無法重新導向

manage-redirect-cant-redirect-a-draft = 草稿無法重新導向：請開啟後直接寄出

manage-offline-the-folder-got-new-mail = { $folder } 在離線刪除後收到了郵件，因此未刪除

manage-offline-too-many-changes-are-waiting = 有太多離線所做的變更正在等待連線：請先連線以送出這些變更

manage-offline-making-the-folder = 正在建立資料夾 { $folder }

manage-offline-renaming-the-folder = 正在將資料夾 { $folder } 重新命名為 { $name }

manage-offline-moving-the-folder = 正在移動資料夾 { $folder }

manage-offline-subscribing-to-the-folder = { $subscribed ->
        [yes] 正在訂閱資料夾 { $folder }
       *[other] 正在取消訂閱資料夾 { $folder }
    }

manage-offline-deleting-the-folder = 正在刪除資料夾 { $folder }

manage-offline-deleting-messages = { $count ->
        [one] 正在永久刪除 1 封郵件
       *[other] 正在永久刪除 { $count } 封郵件
    }

manage-offline-saving-the-filters = 正在儲存篩選器

manage-offline-saving = { $kind ->
        [task] 正在儲存工作 { $title }
        [event] 正在儲存活動 { $title }
       *[other] 正在儲存聯絡人 { $title }
    }

manage-offline-deleting = { $kind ->
        [task] 正在刪除工作 { $title }
        [event] 正在刪除活動 { $title }
       *[other] 正在刪除聯絡人 { $title }
    }

manage-offline-couldnt = { $what }（離線執行）失敗：{ $error }

manage-offline-a-change-made-offline-wasnt-made = 離線所做的變更未能完成

manage-offline-this-change-isnt-for-this-account = 無法在這裡進行這項變更

manage-offline-the-server-is-another-now = 這項變更是針對另一部伺服器進行的，而非目前設定的伺服器

manage-cloud-file-changed = 檔案在上傳期間發生了變更。

manage-cloud-clock-wrong = 由於這部裝置的時鐘不正確，儲存空間拒絕了要求。

manage-cloud-too-many-requests = 儲存空間收到的要求過多，請幾分鐘後再試。

manage-cloud-s3-needs-bucket = 請輸入儲存貯體的名稱。

manage-cloud-s3-bucket-isnt-valid = 儲存貯體的名稱無效。

manage-cloud-s3-region-isnt-valid = 區域無效：區域由字母、數字與連字號組成，例如 eu-west-1。

manage-cloud-s3-key-refused = 儲存空間不接受這組存取金鑰 ID 與私密存取金鑰。

manage-cloud-s3-access-denied = 這組存取金鑰不允許將檔案放入此儲存貯體。

manage-cloud-s3-no-bucket = 那裡沒有名為 { $bucket } 的儲存貯體。

manage-cloud-s3-wrong-region = 儲存貯體位於另一個區域：請在「設定 → 撰寫」中設定它的區域。

manage-cloud-s3-wrong-region-named = 儲存貯體位於 { $region } 區域：請在「設定 → 撰寫」中設定。

manage-cloud-s3-no-upload = 儲存空間不接受大型檔案的上傳。

manage-cloud-dropbox-no-token = Dropbox 沒有授予 Picacho 存取權。

manage-cloud-dropbox-connect-again = Dropbox 已不再授予 Picacho 存取權：請在「設定 → 撰寫 → 大型附件」中重新連線。

manage-cloud-icloud-only-on-apple = iCloud Drive 只能在 Mac、iPhone 或 iPad 上使用。

manage-cloud-icloud-not-available-ios = iCloud Drive 無法使用：請登入 iCloud，並在「設定」中開啟 iCloud Drive。

manage-cloud-icloud-not-entitled = 這個版本的 Picacho 未使用其 iCloud 容器簽署，因此無法使用 iCloud Drive。

manage-cloud-icloud-not-available = iCloud Drive 無法使用：請登入 iCloud，並在「系統設定」中開啟 iCloud Drive。

manage-cloud-icloud-upload-failed = iCloud 無法上傳檔案：{ $reason }

manage-cloud-icloud-upload-slow = iCloud 上傳檔案的時間過長。

manage-cloud-icloud-no-link = iCloud 沒有建立檔案的連結：{ $reason }

manage-cloud-proton-drive-upload-failed = Proton Drive 沒有接受這個檔案

# src/manage/vault_keys.rs: the database key wrapped by security keys.

manage-vault-keys-the-local-database-is-locked-with = Picacho 的本機資料庫已用安全金鑰鎖定。請插入為其設定的金鑰並觸碰它。

manage-vault-keys-the-keychain-kept-its-copy = 系統鑰匙圈仍保留著資料庫金鑰的副本，因此它尚未僅由安全金鑰保護。請再試一次。

manage-vault-keys-the-file-is-damaged = 由你的安全金鑰保護的資料庫金鑰檔案（mail.sqlite3.securitykeys）已損毀。

manage-vault-keys-at-most = 最多可以設定 { $most } 個安全金鑰。

manage-vault-keys-already-set-up = 此安全金鑰已經設定。

manage-vault-keys-couldnt-wrap = 無法用安全金鑰加密資料庫金鑰。

manage-vault-keys-didnt-unwrap = 此安全金鑰給出的機密與設定時不同（是否已重設，或新增或移除了 PIN？）。請使用為 Picacho 設定的其他金鑰。

manage-vault-keys-couldnt-read = 無法讀取哪些安全金鑰保存著資料庫金鑰。

manage-vault-keys-couldnt-save = 無法儲存由安全金鑰保護的資料庫金鑰。

manage-vault-keys-couldnt-remove = 無法移除由你的安全金鑰保護的資料庫金鑰。

manage-vault-keys-encrypt-first = 請先加密本機資料庫。

manage-vault-keys-changed-meanwhile = 設定此金鑰期間，安全金鑰發生了變化。請再試一次。

manage-outgoing-cloud-not-allowed = 你的組織不允許使用這個雲端儲存空間。

manage-delegation-send-as-denied = { $account } 不能以 { $mailbox } 的身分寄信。請向其管理員索取該信箱的「以其身分寄出」權限，或者如果取得的是「代為寄出」權限，請在設定中改選「代為寄出」。

manage-delegation-on-behalf-denied = { $account } 不能代表 { $mailbox } 寄信。請向其管理員索取該信箱的「代為寄出」權限，或者如果取得的是「以其身分寄出」權限，請在設定中改選「以其身分寄出」。

manage-delegation-send-as-caption = 共用信箱 · 透過 { $email } 以其身分寄出

manage-delegation-on-behalf-caption = 已委派 · { $name } 代表它

manage-delegation-on-behalf-line = { $name } 代表 { $mailbox }

manage-headless-drafts-couldnt-attach = 無法將「{ $name }」附加到草稿。

manage-compose-assist-strayed = { $service } 寫出的內容與要求不符。請再試一次。

manage-delegation-copy-not-allowed = 這封郵件的副本在你自己的寄件備份中：Microsoft 尚未允許 Picacho 在 { $mailbox } 的寄件備份中保留副本。請在設定中重新儲存該地址以允許。

manage-delegation-copy-unreachable = 這封郵件的副本在你自己的寄件備份中：你的帳號無法開啟 { $mailbox } 的寄件備份。其管理員可以授予你存取該信箱的權限。
manage-activesync-not-offered = Exchange ActiveSync 無法執行此操作。
manage-activesync-cant-hold = Exchange ActiveSync 無法保留郵件稍後寄出。

manage-delegation-copy-access-declined = Microsoft 沒有授予 Picacho 從共用信箱寄出的權限，因此無法將它們的副本保留在各自的寄件備份中。

manage-delegation-no-shared-list = 只有 Exchange 帳號才能列出你可以開啟的共用信箱。

manage-subaddress-refused = 寄件伺服器拒絕從加號地址 { $address } 傳送。

manage-calendar-proton-first-list = 任務
manage-calendar-proton-tasks-waiting = 在這裡變更的任務尚未寫入 Proton Drive。請在能連線後再試一次。
manage-calendar-proton-tasks-turned-off = 請先在「設定 → 行事曆」中為此 Proton 帳號開啟「任務」。
manage-calendar-proton-task-too-large = 任務太大，無法保存在 Proton Drive 中。

manage-dav-server-policy = 你的組織不允許 App 連線到 Picacho。
manage-dav-server-security-keys = 資料庫只能用安全金鑰開啟時無法使用。
manage-dav-server-port = 請選擇 1024 到 65535 之間的連接埠。
manage-dav-server-no-such-collection = 未提供該行事曆或通訊錄。
manage-dav-server-app-name = 請為 App 命名（一行，最多 64 個字元）。
manage-dav-server-off = 請先開啟允許 App 連線。
manage-dav-server-too-many-apps = Picacho 最多為 32 個 App 提供密碼。請先撤銷一個。
manage-dav-server-wrong-kind = 此集合不接受這種項目。
manage-dav-server-read-only = 此 App 只能讀取。
manage-dav-server-uid-elsewhere = 已有一個使用此 UID 的項目，但名稱不同。
manage-dav-server-locked = Picacho 已鎖定。解鎖後 App 才能連線。
manage-dav-server-port-taken = App 無法連線：無法使用該連接埠（{ $error }）。請在下方選擇其他連接埠。
manage-dav-server-no-such-app = 該 App 已被撤銷。
manage-dav-server-not-made = 建立後找不到新的行事曆或通訊錄。
manage-android-bridge-off = 請先開啟在這支手機的 App 中顯示。
manage-android-bridge-wrong-app = 該 App 無法顯示此集合。
manage-android-bridge-on-this-phone = 在這支手機上
manage-android-bridge-policy = 你的組織不允許此操作。
manage-ios-bridge-off = 請先開啟在這支 iPhone 的 App 中顯示。
manage-ios-bridge-unavailable = iOS 目前不允許此操作。
manage-pim-move-wrong-kind = 請選擇同類的集合。
manage-pim-move-read-only = 該集合為唯讀。

manage-model-tuta-password = Tuta 密碼
manage-model-picacho-signs-in-to-tuta = Picacho 直接登入 Tuta。郵件在此裝置上解密。
manage-backend-sign-in-to-tuta-with-its = 請依照 Tuta 自己的步驟登入。
manage-tuta-the-folder-no-longer-exists-at = 資料夾「{ $name }」在 Tuta 上已不存在。
manage-tuta-enter-your-tuta-password = 輸入你的 Tuta 密碼。
manage-tuta-that-tuta-account-doesnt-have = 該 Tuta 帳號沒有 { $email }。請登入該地址所屬的帳號。
manage-tuta-this-message-isnt-from-tuta = 此郵件不是來自 Tuta。

manage-reply-file-unreadable = 無法讀取 { $name }。
manage-tuta-tuta-doesnt-move-mail-to = Tuta 不會將郵件移至{ $label }。
manage-tuta-a-draft-at-tuta-is-too = Tuta 上有一份草稿太大，無法在此開啟。

manage-calendar-tuta-doesnt-send-invitations = Tuta 的伺服器不會傳送邀請：Picacho 會從你的 Tuta 地址傳送。
manage-calendar-not-a-tuta-calendar = 那不是 Tuta 行事曆。
manage-contacts-only-tuta-accounts = 只有 Tuta 帳號能以這種方式在此保留行事曆與聯絡人。

manage-calendar-tuta-shares-to-read-or-change = Tuta 共用行事曆可供檢視或編輯，不能只共用空閒狀態。
manage-mail-move-stopped = 已停止。
manage-mail-move-already-running = 此搬移已在進行中。
manage-mail-move-account-gone = 此搬移涉及的一個帳號已被移除。
manage-mail-move-source-unsupported = 無法從這種類型的帳號搬移郵件。
manage-mail-move-destination-keeps-nothing = 此帳號將郵件保存在本裝置上，而非伺服器上。
manage-mail-move-originals-stay = { $service } 可能會遺漏郵件的部分內容，因此無法移除原郵件。請改為複製郵件。
manage-mail-move-no-folders = 請至少選擇一個資料夾。
manage-mail-move-under-way = 從此帳號的搬移尚未完成。請先繼續或忘記它。
manage-mail-move-nothing-kept = 沒有可繼續的搬移。
manage-mail-move-filters-unsupported = 其中一個帳號沒有伺服器篩選器。
manage-mail-move-filters-by-hand = 新帳號的篩選器是手寫的指令碼。請自行在那裡加入這些規則。
manage-mail-move-filters-other-app = 新帳號正在執行其他 App 的篩選器。請先在它的篩選器設定中接管。
manage-mail-move-filters-failed = 篩選器：{ $error }

manage-backend-subscribe = 變更「{ $label }」的訂閱

manage-calendar-only-a-jmap-calendar-server = 只有 JMAP 行事曆伺服器會儲存邀請用的地址。

manage-calendar-edits-this-is-the-only-place-its-in = 這是它唯一所在的位置。請改為刪除它。

manage-calendar-edits-that-address-book-is-no-longer-here = 該通訊錄已不在這裡。請重新讀取你的聯絡人。

manage-calendar-edits-that-calendar-cant-take-tasks = 該行事曆不能放工作。

manage-calendar-edits-this-contact-is-no-longer-here = 此聯絡人已不在這裡。

manage-calendar-edits-this-note-is-no-longer-here = 此備註已不在這裡。

manage-calendar-edits-this-server-cant-show-one-contact = 此伺服器無法在多個通訊錄中顯示同一個聯絡人。

manage-calendar-edits-this-cant-be-copied-here = 儲存到其伺服器之前，無法複製。

manage-imip-no-task = 此郵件中沒有工作。

manage-imip-task-cancelled = 此工作已取消。

manage-imip-task-not-in-list = 此工作不在你的工作清單中。
manage-imip-task-not-yours = 你不是此工作的召集人。

manage-imip-answer-sent-task-not-changed = 回覆已寄出，但工作清單未變更：{ $error }

manage-imip-no-note = 此郵件中沒有備註。

manage-imip-note-cancelled = 此備註已撤回。

manage-imip-note-not-kept = 此備註不在你的備註中。

manage-imip-no-free-busy = 此郵件沒有請求空閒和忙碌時間。

manage-imip-free-busy-not-from-asker = 此請求來自 { $from }，而不是 { $email }，因此未寄出任何時間。

manage-calendar-tuta-was-updated = { $event } 已由其主辦人更新。

manage-detach-tuta-copy-not-filed-yet = Tuta 仍在新增不含附件的副本，因此保留了原件。副本出現後請刪除原件。

manage-mailbox-acl-jmap-shares-with-people = 此伺服器只能把資料夾共用給其通訊錄中的人，不能共用給所有人，也不能透過收回權限來設定。

manage-mailbox-acl-no-one-by-that-name = 伺服器通訊錄中沒有名為「{ $name }」的人。

manage-mailbox-acl-more-than-one-by-that-name = 有多個人叫「{ $name }」。請輸入對方的地址。

manage-model-the-act-as-name-cant-contain = 代為操作的名稱過長，或包含控制字元。

manage-contacts-tuta-list-unnamed = 未命名的清單

manage-contacts-tuta-shares-lists = Tuta 共用的是聯絡人清單，而不是你的聯絡人。請改為共用聯絡人清單。

manage-backend-links-need-password = 這些連結需要你的 Tuta Drive 連結密碼。請透過其他方式寄給收件者。

manage-extras-this-server-cant-convert = 此伺服器無法轉換附件。

manage-extras-not-an-imap-link = 這不是指向 IMAP 伺服器上某個部分的連結。

manage-extras-this-server-cant-revoke-links = 此伺服器無法撤銷指向你郵件的連結。

manage-extras-this-server-doesnt-let-limits-be-set = 此伺服器不允許設定儲存空間上限。

manage-extras-relayed-mail-waits = { $count ->
       *[other] 有 { $count } 封中繼郵件保存在這裡，直到收件匣取走
    }

manage-cloud-tuta-link-password-missing = Tuta Drive 連結需要密碼，但沒有儲存任何密碼。請在「設定 → 撰寫 → 大型附件」中重新設定。

manage-cloud-tuta-links-not-tuta-drive = 大型附件不會從 Tuta Drive 分享。

manage-calendar-drive-tasks-only = Drive 中的工作僅適用於 Proton 或 Tuta 帳號的行事曆。

manage-calendar-tuta-tasks-waiting = 在這裡對工作所做的變更尚未同步到 Tuta Drive。待其可連線後請重試。

manage-calendar-tuta-tasks-turned-off = 請先在「設定 → 行事曆」中為此 Tuta 帳號開啟工作。

manage-calendar-tuta-task-too-large = 此工作太大，無法儲存到 Tuta Drive。

manage-dav-server-full = Picacho 不再為應用程式保留更多此類項目。請先移除一些。

manage-dav-server-no-color = 通訊錄沒有顏色。

manage-dav-server-no-calendars = 此應用程式看不到任何行事曆。

manage-dav-server-no-such-item = 該項目已不存在。

manage-dav-server-cant-bind = 該項目不能同時放入此集合。

manage-dav-server-sharing-off = 此應用程式不能共用集合。請在「設定 → 已連線的 App」中開啟應用程式間的共用。

manage-tuta-filters-not = 不符合的條件

manage-tuta-filters-long-value = 超過 1,000 個字元的值

manage-tuta-filters-header = 沒有名稱的標頭

manage-calendar-tuta-birthdays = 生日

manage-calendar-birthdays-read-only = 生日來自你的聯絡人。請在聯絡人中變更。

manage-calendar-proton-shares-to-read-or-change = Proton 共用行事曆的權限是檢視或變更，沒有僅限空閒/忙碌的選項。

manage-calendar-proton-invited = { $email }（已邀請）

manage-calendar-tuta-invited = { $email }（已邀請）

manage-calendar-tuta-invitation-gone = 該邀請已不在 Tuta。

manage-calendar-proton-declined = { $email }（已拒絕）

manage-calendar-no-public-links = 只有你自己的 Proton 行事曆才有公開連結。

manage-jmap-only-imap-accounts-move-to-jmap = 只有 IMAP 帳號可以切換到 JMAP。

manage-jmap-kerberos-accounts-stay-on-imap = 使用 Kerberos 登入的帳號會繼續使用 IMAP。

manage-jmap-changes-made-offline-wait-for-the-imap-server = 離線時所做的變更仍在等待傳送到 IMAP 伺服器。傳送完成後請重試。

manage-jmap-the-imap-server-names-no-jmap-server = IMAP 伺服器沒有給出此信箱的 JMAP 伺服器。

manage-jmap-the-jmap-server-is-elsewhere = 它給出的 JMAP 伺服器 { $host } 不在 IMAP 伺服器的網域下，因此不會向其傳送你的密碼。如果信任它，請將其新增為 JMAP 帳號。

manage-proton-extras-proton-only = 此功能僅適用於不透過 Bridge 登入的 Proton 帳號。

manage-proton-extras-no-premium = 你的 Proton 方案不含用於地址的短網域。

manage-proton-extras-not-eo = 這不是指向設有密碼的 Proton 郵件的連結。

manage-proton-extras-label-name = 請輸入不含「/」的標籤名稱。

manage-proton-extras-proton-place = 這是 Proton 內建的資料夾，無法重新命名或刪除。

manage-tuta-not-tuta = 此功能僅適用於 Tuta 帳號。

manage-tuta-domain-lookup-failed = Tuta 無法查詢 { $domain }。請稍後重試。

manage-tuta-domain-not-found = Tuta 找不到網域 { $domain }。

manage-tuta-domain-taken = { $domain } 已在另一個 Tuta 帳號中使用。

manage-tuta-domain-verify = 請把這筆 TXT 記錄新增到 { $domain }，然後再次新增：{ $record }

manage-proton-kt-audit-failed-title = Key Transparency 發現你的金鑰有問題

manage-calendar-delegates-are-a-caldav-servers = 代理人在 CalDAV 伺服器上設定。

manage-calendar-too-many-delegators = 請先減少所顯示的人員行事曆數量。

manage-calendar-delegated-calendar-isnt-yours = 此行事曆屬於將你指定為代理人的人，只有對方才能變更。

manage-calendar-only-caldav-calendars-are-ordered = 只有 CalDAV 行事曆可以移動。

manage-calendar-this-calendar-isnt-there-anymore = 這個行事曆已不存在。

manage-calendar-dav-shared-with-you = { $who } 與你共用了「{ $name }」。請在「設定 → 行事曆」中接受。

manage-calendar-this-calendar-keeps-no-default-reminders = 此行事曆的伺服器不儲存預設提醒。

manage-memos-the-server-didnt-keep-the-note = 伺服器未保存該備註。

manage-expiry-end-of-today = 今天結束時

manage-expiry-end-of-tomorrow = 明天結束時

manage-expiry-end-of-the-week = 本週結束時

manage-expiry-in-a-week = 一週後

manage-expiry-in-a-month = 一個月後
manage-reactions-not-an-emoji = 回應只能是一個表情符號
