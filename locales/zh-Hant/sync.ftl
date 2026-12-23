# Picacho in Traditional Chinese: a community translation of locales/en/sync.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

sync-auth-dns-isnt-available = DNS 無法使用
sync-auth-dns-didnt-answer-in-time = DNS 未能及時回應
sync-auth-s-mail-servers-dns-records-fail = { $domain } 的郵件伺服器 DNS 記錄未通過 DNSSEC 驗證
sync-auth-s-dane-records-fail-dnssec-validation = { $host } 的 DANE 記錄未通過 DNSSEC 驗證，因此寄給 { $domain } 的郵件無法安全送達
sync-auth-not-an-address = 不是地址
sync-caldav-the-calendar-server-didnt-list-your = 行事曆伺服器沒有列出你的工作。
sync-caldav-the-server-couldnt-say-when-free = 伺服器無法說明 { $people } 何時有空。
sync-caldav-the-servers-answer-couldnt-be-read = 無法讀取伺服器的回應。
sync-caldav-the-time-asked-about-ends-before = 查詢的時間在開始之前就結束了。
sync-caldav-this-calendar-takes-at-most-guests = 此行事曆每個活動最多接受 { $most } 位來賓。
sync-caldav-this-calendar-doesnt-take-events-at = 此行事曆不接受該日期的活動。
sync-caldav-this-calendar-takes-at-most-repeats = 此行事曆每個活動最多接受 { $most } 次重複。請為重複設定結束時間。
sync-caldav-the-event-has-no-identifier = 這個活動沒有識別碼。
sync-caldav-this-event-is-too-large-for = 這個活動對行事曆來說太大（最大 { $kilobytes } KB）。請縮短備註或移除來賓。
sync-caldav-give-the-calendar-a-name = 請為行事曆命名。
sync-caldav-save-the-event-before-attaching-files = 請先儲存活動，再附加檔案。
sync-caldav-this-calendar-server-cant-keep-attachments = 此行事曆伺服器無法保存附件。
sync-caldav-this-event-has-as-many-attachments = 這個活動的附件數量已達伺服器允許的上限（{ $most }）。
sync-caldav-this-attachment-isnt-kept-by-the = 此附件並未保存在行事曆伺服器上。
sync-caldav-this-event-has-no-resource-name = 這個活動沒有資源名稱。
sync-caldav-this-calendar-server-cant-show-one-event = 此行事曆伺服器無法在多個行事曆中顯示同一個活動。
sync-caldav-this-file-is-too-large-to-mb = 這個檔案太大，無法附加到此活動（最大 { $megabytes } MB）。
sync-caldav-this-file-is-too-large-to-kb = 這個檔案太大，無法附加到此活動（最大 { $kilobytes } KB）。
sync-carddav-write-something-to-look-for = 請輸入要尋找的內容。

sync-carddav-no-resource-name = 這個聯絡人在伺服器上沒有可用於移動的名稱。
sync-carddav-give-the-address-book-a-name = 請為通訊錄命名。
sync-carddav-no-address-book-on-the-server = 伺服器上沒有可新增聯絡人的通訊錄。
sync-carddav-this-contact-is-too-large-for = 這位聯絡人對通訊錄來說太大（最大 { $kilobytes } KB）。請使用較小的相片。
sync-dav-the-servers-answer-couldnt-be-read = 無法讀取伺服器的回應。
sync-dav-couldnt-reach = 無法連線到 { $host }
sync-dav-the-server-is-out-of-storage = 伺服器上你帳號的儲存空間已滿。請在那裡釋出一些空間後再試。
sync-dav-the-server-didnt-accept-the-user = 伺服器不接受該使用者名稱和密碼。
sync-dav-this-was-changed-on-the-server = 這在此期間已在伺服器上變更。請重新讀取後再試。
sync-dav-the-server-sent-picacho-to-an = 伺服器將 Picacho 導向未加密的地址。
sync-dav-the-server-sent-picacho-to-outside = 伺服器將 Picacho 導向其網域之外的 { $host }；若那是正確的，請改為輸入該地址。
sync-dav-the-server-redirected-too-many-times = 伺服器重新導向的次數過多。
sync-dav-this-server-doesnt-say-where-your = 此伺服器沒有說明你的集合放在哪裡。
sync-dav-this-server-cant-say-when-people = 此伺服器無法說明大家何時有空（沒有排程寄件匣）。
sync-dav-the-server-refused = 伺服器拒絕了 { $properties }。
sync-dav-the-server-didnt-say-the-saved = 伺服器沒有說明已儲存版本的 ETag。
sync-dav-the-server-didnt-accept-the-new = 伺服器不接受新的名稱或顏色。
sync-dav-this-server-has-no-scheduling-inbox = 此伺服器沒有排程收件匣。
sync-dav-the-server-has-no-room-for = 伺服器沒有空間存放此附件。
sync-dav-the-server-didnt-change-the-attachment = 伺服器沒有變更附件（{ $status }）。
sync-dav-a-copy-or-move-stays-on = 拷貝或移動只能在同一部伺服器內進行。
sync-dav-the-server-didnt-all-of-it = { $action ->
        [copy] 伺服器沒有拷貝全部內容。
       *[move] 伺服器沒有移動全部內容。
    }
sync-dav-the-server-didnt-say-the-locks = 伺服器沒有說明鎖定的權杖。
sync-dav-someone-else-is-editing-this-on = 有其他人正在伺服器上編輯這個項目。請等他們完成後再試。
sync-dav-the-servers-answer-is-too-large = 伺服器的回應太大。
sync-dav-the-servers-changes-came-without-a = 伺服器的變更沒有附上同步權杖。
sync-dav-enter-the-servers-address = 請輸入伺服器的地址。
sync-dav-the-servers-address-isnt-valid = 伺服器的地址無效。
sync-dav-the-servers-address-must-start-with = 伺服器的地址必須以 https:// 開頭。
sync-dav-this-server-doesnt-list-any-for = 此伺服器沒有列出你帳號的任何項目。
sync-dav-nothing-was-found-on-the-server = 在伺服器上找不到你帳號的任何內容。
sync-dav-the-server-no-longer-knows-what = 伺服器已不知道自上次同步以來有哪些變更。
sync-dav-the-server = 該伺服器
sync-dav-another-server = 另一部伺服器
sync-dav-this-file-is-larger-than-the = 這個檔案超過行事曆伺服器可接受的大小。
sync-dav-this-event-has-as-many-attachments = 這個活動的附件數量已達伺服器允許的上限。
sync-dav-that-attachment-is-no-longer-on = 該附件已不在活動上。請重新讀取。
sync-dav-that-occurrence-isnt-part-of-the = 該次重複不屬於此活動。
sync-dav-the-calendar-server-refused-the-attachment = 行事曆伺服器拒絕了該附件。
sync-dav-the-server-doesnt-allow-this-change = 伺服器不允許這項變更。
sync-dav-another-address = 另一個地址
sync-dav-the-server-has-no-such-item = 伺服器上沒有這個項目（404）。
sync-dav-the-server-answered = 伺服器回應 { $status }。
sync-dav-the-server-is-busy-seconds = 伺服器忙碌中；請在 { $seconds } 秒後再試。
sync-dav-the-server-is-busy-minutes = 伺服器忙碌中；請在 { $minutes } 分鐘後再試。
sync-dav-the-server-moved-this-to = 伺服器已將此項目移到 { $host }。
sync-dsn-status = { $action ->
        [failed] { $recipient } 無法送達。
        [delayed] { $recipient } 已延遲；伺服器仍在嘗試。
        [delivered] { $recipient } 已送達。
        [relayed] { $recipient } 已轉交給不回報送達狀況的伺服器。
        [expanded] { $recipient } 已送達，並已轉交給其他地址。
        [transferred] { $recipient } 已轉交給另一部會追蹤郵件的伺服器。
        [opaque] { $recipient } 不知是否已到達這部伺服器；它不會說明。
       *[other] { $recipient } 的狀態未知。
    }
sync-dsn-status-why = { $action ->
        [failed] { $recipient } 無法送達：{ $why }。
       *[delayed] { $recipient } 已延遲；伺服器仍在嘗試：{ $why }。
    }
sync-fido-proton-didnt-say-which-security-keys = Proton 沒有說明要使用哪些安全金鑰。
sync-fido-proton-sent-no-challenge = Proton 沒有傳送質詢。
sync-fido-proton-didnt-name-itself-for-the = Proton 沒有為此金鑰標明自己的身分。
sync-fido-proton-asked-for-a-security-key = Proton 為 { $rp_id } 要求安全金鑰，但那不是 Proton。
sync-fido-this-security-key-is-locked-after = 此安全金鑰因 PIN 輸入錯誤次數過多而鎖定。請拔下後重新插入，或將它重設。
sync-fido-the-security-key-wasnt-touched-in = 未在時間內觸碰安全金鑰。請再試一次。
sync-fido-using-the-security-key-was-cancelled = 已取消使用安全金鑰。
sync-fido-picacho-isnt-allowed-to-use-bluetooth = 不允許 Picacho 在這裡使用藍牙或 USB 安全金鑰。請在系統設定中允許，然後再試一次。
sync-fido-a-passkey-on-another-device-needs = 其他裝置上的密碼金鑰需要兩端都開啟藍牙，才能確認它在附近。請開啟藍牙（並在「設定 → 隱私權與安全性 → 藍牙」中允許 Picacho 使用），或使用安全金鑰。
sync-fido-a-passkey-on-a-phone-needs = 手機上的密碼金鑰需要這部電腦開啟藍牙，才能確認手機在附近。請開啟藍牙，或使用安全金鑰。
sync-fido-that-key-or-passkey-isnt-registered = 該金鑰或密碼金鑰未註冊到這個 Proton 帳號。請使用其他方式，或使用驗證器應用程式中的驗證碼。
sync-fido-the-connection-to-the-security-key = 與安全金鑰的連線已中斷。請讓它保持在原位直到完成，然後再試一次。
sync-fido-the-security-key-or-passkey-didnt = 安全金鑰或密碼金鑰無法使用（{ $error }）。
sync-fido-windows-hello-isnt-available-on-this = 此版本的 Windows 無法使用 Windows Hello。
sync-fido-that-security-key-couldnt-be-used = 無法使用該安全金鑰。請讓它保持在原位直到完成，或試試其他金鑰。
sync-fido-no-security-key-was-found-plug = 找不到安全金鑰。請插入一個後再試一次。
sync-fido-flatpak-cant-see-security-keys = 找不到安全金鑰：除非你讓這個 Flatpak 看見你的裝置，否則它看不到 USB 安全金鑰。請執行 `flatpak override --user --device=all tech.pinal.picacho`，重新啟動 Picacho，然後再試一次。
sync-fido-sign-in-cancelled = 已取消登入。
sync-fido-your-phone-didnt-connect-in-time = 你的手機未能及時連線。請在兩部裝置上都開啟藍牙後再試一次。
sync-fido-proton-named-itself-oddly-for-the = Proton 為此金鑰標明的身分不正常。
sync-fido-windows-hello-stopped-unexpectedly = Windows Hello 意外停止（{ $error }）。
sync-fido-that-security-key-couldnt-be-used-2 = 無法使用該安全金鑰。請讓它保持在原位直到完成，或試試其他金鑰。
sync-fido-use-a-security-key = 使用安全金鑰
sync-fido-use-a-passkey = 使用密碼金鑰
sync-fido-use-a-passkey-on-another-device = 使用其他裝置上的密碼金鑰
sync-fido-use-a-passkey-on-your-phone = 使用手機上的密碼金鑰
sync-fido-use-a-passkey-or-security-key = 使用密碼金鑰或安全金鑰
sync-fido-connecting-to-your-phone = 正在連線到你的手機…
sync-fido-confirm-the-sign-in-on-your = 請在手機上確認登入。
sync-fido-talking-to-your-phone = 正在與你的手機通訊…
sync-fido-that-pin-isnt-right-enter-your = PIN 不正確。請輸入你安全金鑰的 PIN。
sync-fido-this-security-key-has-a-pin = 此安全金鑰設有 PIN。請輸入 PIN 以使用該金鑰。
sync-fido-that-pin-isnt-the-right-length = PIN 的長度不正確。請輸入你安全金鑰的 PIN。
sync-fido-plug-in-your-security-key-or = 請插入你的安全金鑰，或開啟 NFC 並將它貼近手機…
sync-fido-plug-in-your-security-key = 請插入你的安全金鑰…
sync-fido-keep-holding-your-security-key = 請持續握住你的安全金鑰…
sync-fido-that-security-key-couldnt-be-used-3 = 無法使用該安全金鑰。
sync-fido-the-security-key-didnt-sign-in = 安全金鑰未能登入。
sync-forwarding-enter-the-servers-address-like-https = 請輸入伺服器的地址，例如 https://…
sync-forwarding-the-server-must-use-https = 伺服器必須使用 https://。
sync-forwarding-enter-an-api-key = 請輸入 API 金鑰。
sync-forwarding-the-api-key-has-a-line = API 金鑰中有換行。
sync-forwarding-could-not-reach = 無法連線到 { $label }
sync-forwarding-did-not-accept-the-api-key = { $label } 不接受此 API 金鑰。請檢查後再試一次。
sync-forwarding-answered = { $label } 回應 { $status }{ $detail }
sync-forwarding-sent-a-reply-picacho-cant-read = { $label } 傳來 Picacho 無法讀取的回應
sync-forwarding-firefox-relay-sent-an-unexpected-reply = Firefox Relay 傳來非預期的回應
sync-forwarding-simplelogin-wont-make-more-aliases-on = SimpleLogin 在此方案上不會再建立更多別名。
sync-forwarding-simplelogin-no-longer-offers-that-domain = SimpleLogin 已不再提供該網域。請選擇其他網域。
sync-forwarding-simplelogin-has-no-mailbox-to-forward = SimpleLogin 沒有可轉寄別名的信箱
sync-forwarding-the-new-alias-was-made-but = 新別名已建立，但回應中缺少其地址
sync-forwarding-answered-2 = { $label } 回應 { $status }
sync-forwarding-simplelogin-did-not-change-the-alias = SimpleLogin 沒有變更別名
sync-forwarding-only-simplelogin-has-reverse-aliases = 只有 SimpleLogin 有反向別名
sync-forwarding-listing-the-reverse-aliases-failed = 列出反向別名失敗
sync-forwarding-only-simplelogin-lists-an-aliass-activity = 只有 SimpleLogin 會列出別名的活動
sync-forwarding-reading-the-aliass-activity-failed = 讀取別名的活動失敗
sync-forwarding-only-simplelogin-contacts-can-be-blocked = 只有 SimpleLogin 的聯絡人可以封鎖
sync-forwarding-simplelogin-did-not-say-whether-the = SimpleLogin 沒有說明該聯絡人是否已封鎖
sync-forwarding-only-simplelogin-contacts-can-be-deleted = 只有 SimpleLogin 的聯絡人可以刪除
sync-forwarding-simplelogin-did-not-give-an-address = SimpleLogin 沒有提供該聯絡人的地址
sync-forwarding-firefox-relay-aliases-have-no-display = Firefox Relay 別名沒有顯示名稱
sync-forwarding-firefox-relay-aliases-cant-be-pinned = Firefox Relay 別名無法釘選
sync-forwarding-an-alias-needs-somewhere-to-forward = 別名需要有可轉寄的目的地。
sync-forwarding-firefox-relay-forwards-to-your-accounts = Firefox Relay 會轉寄到你帳號的地址
sync-forwarding-only-simplelogin-encrypts-forwarded-mail-per = 只有 SimpleLogin 會依別名加密轉寄的郵件
sync-forwarding-simplelogin-did-not-give-an-address-2 = SimpleLogin 沒有提供寫信給 { $contact } 的地址
sync-gss-kerberos-sign-in-failed-get-a = Kerberos 登入失敗：{ $detail }。請先取得你所屬領域的票證（kinit，或登入你的網域），然後再試一次。
sync-gss-this-computer-has-no-kerberos-gss = 這部電腦沒有 Kerberos（GSS-API）程式庫{ $detail }。請安裝系統的 Kerberos 套件（krb5 或 heimdal）。
sync-gss-the-kerberos-library-lacks = Kerberos 程式庫缺少 { $function }
sync-gss-the-kerberos-library-doesnt-name-host = Kerberos 程式庫沒有為主機型服務命名
sync-gss-the-kerberos-library-has-no-host = Kerberos 程式庫沒有主機型服務名稱類型。
sync-gss-the-kerberos-sign-in-was-already = Kerberos 登入已經完成。
sync-gss-the-servers-kerberos-answer-was-replayed = 伺服器的 Kerberos 回應是重播的或順序錯誤；未登入。
sync-gss-the-server-didnt-prove-it-is = 伺服器未能證明它是所聲稱的服務（沒有 Kerberos 雙向驗證）；未登入。
sync-gss-the-kerberos-sign-in-has-no = 此 Kerberos 登入沒有完整性保護；未登入。
sync-gss-the-kerberos-sign-in-isnt-complete = Kerberos 登入尚未完成。
sync-gss-the-servers-kerberos-message-couldnt-be = 無法讀取伺服器的 Kerberos 訊息：{ $error }
sync-gss-picacho-couldnt-sign-its-kerberos-answer = Picacho 無法簽署其 Kerberos 回應：{ $error }
sync-gss-the-servers-kerberos-message-couldnt-be-2 = 無法讀取伺服器的 Kerberos 訊息（SSPI { $status }）。
sync-gss-the-servers-kerberos-message-couldnt-be-3 = 無法讀取伺服器的 Kerberos 訊息。
sync-gss-picacho-couldnt-sign-its-kerberos-answer-2 = Picacho 無法簽署其 Kerberos 回應（SSPI { $status }）。
sync-gss-kerberos-sign-in-isnt-available-on = 手機和平板無法使用 Kerberos 登入。
sync-gss-windows-has-no-kerberos-credentials-for = Windows 沒有你的 Kerberos 憑證（SSPI { $status }）
sync-gss-sspi-refused = SSPI 拒絕（{ $status }）
sync-ical-this-invitation-has-no-identifier-to = 這個邀請沒有可回覆的識別碼。
sync-ical-this-invitation-doesnt-say-who-to = 這個邀請沒有說明要回覆給誰。
sync-ical-the-time-proposed-ends-before-it = 提議的時間在開始之前就結束了。
sync-ical-accepted = 已接受
sync-ical-tentatively-accepted = 暫時接受
sync-ical-declined = 已拒絕
sync-ical-invitation = 邀請
sync-ical-delegated = 已委派
sync-ical-completed = 已完成
sync-ical-in-progress = 進行中
sync-ical-failed = 失敗
sync-ical-join = 加入
sync-ical-join-meeting = 加入會議
sync-ical-join-service = 加入 { $service }
sync-ical-where = 地點
sync-ical-categories = 類別
sync-ical-privacy = 隱私權
sync-ical-confidential = 機密
sync-ical-private = 私人
sync-ical-min-before = { $how ->
        [email] 提前 { $minutes } 分鐘以電子郵件提醒
        [sound] 提前 { $minutes } 分鐘以音效提醒
       *[other] 提前 { $minutes } 分鐘提醒（其他方式）
    }
sync-ical-min-after = { $how ->
        [email] 之後 { $minutes } 分鐘以電子郵件提醒
        [sound] 之後 { $minutes } 分鐘以音效提醒
       *[other] 之後 { $minutes } 分鐘提醒（其他方式）
    }
sync-ical-more-every-min = { $reminder }，之後每 { $minutes } 分鐘再提醒 { $repeat } 次
sync-ical-reminders = 提醒
sync-ical-all-day = { $date }，全天
sync-ical-every = { $unit ->
        [day] { $interval ->
            [1] 每天
           *[other] 每 { $interval } 天
        }
        [week] { $interval ->
            [1] 每週
           *[other] 每 { $interval } 週
        }
        [month] { $interval ->
            [1] 每月
           *[other] 每 { $interval } 個月
        }
       *[year] { $interval ->
            [1] 每年
           *[other] 每 { $interval } 年
        }
    }
sync-ical-month-name = { $month ->
        [1] 1月
        [2] 2月
        [3] 3月
        [4] 4月
        [5] 5月
        [6] 6月
        [7] 7月
        [8] 8月
        [9] 9月
        [10] 10月
        [11] 11月
       *[12] 12月
    }
sync-ical-in-months = 在 { $months }
sync-ical-on-the-nth-kind-of-day = 在{ $pos ->
        [-1] 最後一個
        [1] 第一個
        [2] 第二個
        [3] 第三個
        [4] 第四個
       *[other] 第 { $pos } 個
    }{ $kind ->
        [weekday] 平日
       *[weekend] 週末日
    }
sync-ical-weekday-name = { $day ->
        [0] 星期一
        [1] 星期二
        [2] 星期三
        [3] 星期四
        [4] 星期五
        [5] 星期六
       *[6] 星期日
    }
sync-ical-nth-weekday = { $pos ->
        [0] { $day }
        [-1] 最後一個{ $day }
        [1] 第一個{ $day }
        [2] 第二個{ $day }
        [3] 第三個{ $day }
        [4] 第四個{ $day }
       *[other] 第 { $pos } 個{ $day }
    }
sync-ical-month-day = { $kind ->
        [last] 最後一天
        [before-end] 月底前 { $before_end } 天
       *[day] { $day } 日
    }
sync-ical-on-days = 在 { $days }
sync-ical-times = { $count } 次
sync-ical-until = 直到 { $date }
sync-ical-repeat-detail = { $repeat } { $detail }
sync-ical-repeat-end = { $repeat }，{ $end }
sync-imap-imap-tls-handshake-failed = IMAP TLS 交握失敗：{ $error }
sync-imap-doesnt-offer-kerberos-sign-in-auth = { $host } 不提供 Kerberos 登入（AUTH=GSSAPI）。請關閉此帳號的 Kerberos 以使用密碼。
sync-imap-offers-no-sign-in-method-picacho = { $host } 沒有提供 Picacho 支援的登入方式。
sync-imap-imap-authentication-failed = IMAP 驗證失敗
sync-imap-session-cant-send-command = 無法將該命令傳送到伺服器。
sync-imap-session-idle-refused = 伺服器拒絕等待新郵件 (IDLE)。
sync-imap-session-cant-send-sign-in = 無法將登入名稱或密碼傳送到此伺服器。
sync-imap-session-sign-in-too-many-steps = 登入步驟過多。
sync-imap-the-server-refused-the-token = 伺服器拒絕了權杖（{ $reason }）
sync-imap-imap-server-rejected-connection = IMAP 伺服器拒絕連線
sync-imap-the-imap-server-refused-capability = IMAP 伺服器拒絕了 CAPABILITY
sync-imap-the-imap-servers-reply-is-too = IMAP 伺服器的回應太長
sync-imap-the-imap-server-closed-the-connection = IMAP 伺服器已關閉連線
sync-imap-is-no-longer-on-the-server = 「{ $name }」已不在伺服器上。
sync-imap-is-one-of-the-mailboxs-standard = 「{ $name }」是信箱的標準資料夾之一，無法刪除。
sync-imap-has-folders-inside-it-delete-those = 「{ $name }」內有資料夾。請先刪除那些資料夾。
sync-imap-enter-a-name-for-the-folder = 請輸入資料夾的名稱。
sync-imap-folder-names-cant-contain-line-breaks = 資料夾名稱不能包含換行或控制字元。
sync-imap-folder-names-cant-contain-or = 資料夾名稱不能包含 * 或 %。
sync-imap-folder-names-cant-contain = 資料夾名稱不能包含「{ $delimiter }」。
sync-imap-that-folder-name-is-too-long = 該資料夾名稱太長。
sync-imap-is-the-name-of-a-standard = 「{ $label }」是標準資料夾的名稱。請選擇其他名稱。
sync-imap-theres-already-a-folder-named-there = 那裡已有名為「{ $label }」的資料夾。
sync-imap-is-no-longer-on-the-server-2 = 「{ $folder }」已不在伺服器上。
sync-imap-folders-cant-be-made-inside = 無法在「{ $folder }」內建立資料夾。
sync-imap-the-server-doesnt-allow-folders-inside = 伺服器不允許在「{ $folder }」內建立資料夾。

sync-imap-is-one-of-the-mailboxs-standard-2 = 「{ $folder }」是信箱的標準資料夾之一，無法重新命名。

sync-imap-all-mail-is-not-a-folder = 「所有郵件」並不是伺服器上的資料夾。

sync-imap-the-server-has-no-folder = 伺服器沒有 { $label } 資料夾。

sync-imap-invalid-imap-starttls-response = 無效的 IMAP STARTTLS 回應

sync-imap-imap-starttls-was-rejected-credentials-were = IMAP STARTTLS 遭拒絕，未傳送你的密碼

sync-imap-unexpected-data-following-starttls = STARTTLS 之後出現非預期的資料

sync-imap-rights-are-written-as-letters-rfc = 權限以字母表示（RFC 4314 §2.1），例如「lrs」。

sync-imap-enter-a-name-for-the-label = 請輸入標籤名稱。

sync-imap-labels-on-this-server-cant-contain = 此伺服器上的標籤不可包含空格、重音字元或 ( ) {"{"} {"}"} % * " \ ]，請試試「{ $suggestion }」。

sync-imap-is-used-by-mail-apps-themselves = 「{ $label }」是郵件應用程式本身使用的名稱，請選擇其他名稱。

sync-imap-is-one-of-gmails-own-labels = 「{ $label }」是 Gmail 本身的標籤之一。

sync-imap-invalid-mailbox-name-from-the-server = 伺服器傳來無效的信箱名稱

sync-imap-the-server-did-not-supply-a = 伺服器未傳送有效的 UIDVALIDITY，這裡的郵件已保留。

sync-imap-invalid-imap-fetch = 無效的 IMAP FETCH

sync-imap-invalid-imap-response = 無效的 IMAP 回應

sync-imap-the-message-is-too-large-for = 郵件太大，此伺服器無法接受。

sync-imap-a-folder-with-that-name-already = 已有同名的資料夾。

sync-imap-that-folder-doesnt-exist-on-the = 該資料夾已不存在於伺服器上。

sync-imap-the-folder-doesnt-exist-on-the = 伺服器上沒有該資料夾，請先建立。

sync-imap-this-account-isnt-allowed-to-do = 此帳號無權在此執行該操作。

sync-imap-someone-or-something-else-is-using = 其他人或其他程式正在使用該資料夾，請稍後再試。

sync-imap-the-server-cant-do-that-its = 伺服器無法執行該操作（其規則不允許）。

sync-imap-that-goes-past-one-of-the = 該操作超出伺服器的限制之一。

sync-imap-some-of-those-messages-were-deleted = 其中部分郵件已在期間遭刪除。

sync-imap-the-server-says-that-folder-is = 伺服器表示該資料夾已損毀，請洽詢伺服器管理員。

sync-imap-the-server-failed-try-again-later = 伺服器發生錯誤，請稍後再試。

sync-imap-the-server-wants-an-encrypted-connection = 伺服器要求使用加密連線才能執行該操作。

sync-imap-the-server-asks-you-to-contact = 伺服器要求您聯絡其管理員。

sync-imap-delete-the-folders-inside-it-first = 請先刪除其中的資料夾。

sync-imap-that-folder-can-only-be-read = 該資料夾僅供讀取，無法變更。

sync-imap-this-folder-cant-keep-message-numbers = 此資料夾無法保留郵件編號，可能會整個重新讀取。

sync-imap-the-server-cant-search-for-text = 伺服器無法以該字母系統搜尋文字。

## src/sync/imap_ext.rs

sync-imap-ext-the-server-only-accepts-utf-8 = 伺服器僅接受 UTF-8 工作階段，並拒絕啟用。

sync-imap-ext-the-server-only-accepts-utf-8-2 = 伺服器僅接受 UTF-8 工作階段，但未啟用。

sync-imap-ext-invalid-imap-sequence-set = 無效的 IMAP 序列集

sync-imap-ext-invalid-imap-uid-0 = 無效的 IMAP UID 0

sync-imap-ext-the-servers-search-result-is-too = 伺服器的搜尋結果過大

sync-imap-ext-invalid-imap-search = 無效的 IMAP 搜尋

sync-imap-ext-invalid-imap-uid-in-search-response = 搜尋回應中含有無效的 IMAP UID

sync-imap-ext-invalid-imap-sort-response = 無效的 IMAP SORT 回應

sync-imap-ext-invalid-imap-thread-response = 無效的 IMAP THREAD 回應

sync-imap-ext-invalid-metadata-entry = 無效的 METADATA 項目

sync-imap-ext-the-server-didnt-describe-this-messages = 伺服器未說明此郵件的各個部分。

sync-imap-ext-invalid-imap-section = 無效的 IMAP 區段

sync-imap-ext-this-part-is-larger-than-picacho = 此部分大於 Picacho 可下載的上限（{ $megabytes } MB）。

sync-imap-ext-the-message-no-longer-exists-on = 郵件已不存在於伺服器上

sync-imap-ext-the-server-named-an-invalid-transfer = 伺服器指定了無效的傳輸編碼。

sync-imap-ext-this-connection-cant-send-text-with = 此連線無法將含重音字元的文字傳送至伺服器進行搜尋。
sync-imap-extra-this-connection-cant-send-this-note = 此連線無法將多行或含重音字元的筆記傳送至伺服器。

## src/sync/jmap.rs

sync-jmap-the-jmap-server-sent-picacho-on = JMAP 伺服器將 Picacho 轉向 { $target }，但該位址不是 https://，因此未跟隨。

sync-jmap-the-jmap-server-sent-picacho-on-2 = JMAP 伺服器將 Picacho 轉向 { $target }，請改為輸入該位址作為伺服器。

sync-jmap-jmap-failed = { $what ->
        [sign-in] JMAP 登入失敗
        [download] JMAP 下載失敗
        [upload] JMAP 上傳失敗
        [event-stream] JMAP 事件串流失敗
       *[request] JMAP 要求失敗
    }

sync-jmap-the-jmap-server-answered = JMAP 伺服器回應 { $status }：{ $detail }

sync-jmap-enter-your-password-or-api-token = 請輸入您的密碼或 API 權杖。

sync-jmap-your-sign-in-expired-reconnect-the = 您的登入已過期，請重新連線帳號。

sync-jmap-the-jmap-server-redirected-without-saying = JMAP 伺服器重新導向，但未說明目的地。

sync-jmap-the-jmap-server-didnt-accept-the = JMAP 伺服器不接受此登入。請檢查密碼，或在伺服器要求時改用 API 權杖。

sync-jmap-doesnt-offer-jmap-no-well-known = { $host } 不提供 JMAP（沒有 /.well-known/jmap）。

sync-jmap-couldnt-read-the-jmap-servers-session = 無法讀取 JMAP 伺服器的工作階段。

sync-jmap-the-jmap-servers-session-isnt-json = JMAP 伺服器的工作階段不是 Picacho 可讀取的 JSON。

sync-jmap-the-jmap-server-redirected-too-many = JMAP 伺服器重新導向的次數過多。

sync-jmap-this-jmap-server-doesnt-offer-mail = 此 JMAP 伺服器不提供郵件。

sync-jmap-this-jmap-account-has-no-mail = 此 JMAP 帳號沒有郵件。

sync-jmap-this-shared-mail-account-is-no = 此共用郵件帳號已不再與您共用。

sync-jmap-the-jmap-session-has-no = JMAP 工作階段中沒有 { $key }。

sync-jmap-the-jmap-sessions-isnt-an-address = JMAP 工作階段中的 { $key } 不是位址。

sync-jmap-the-jmap-servers-doesnt-use-https = JMAP 伺服器的 { $key } 未使用 https://。

sync-jmap-this-jmap-server-takes-only-method = 此 JMAP 伺服器一次僅接受 { $max_calls } 個方法呼叫。

sync-jmap-this-request-is-larger-than-the = 此要求大於 JMAP 伺服器可接受的大小（上限 { $max_request } 位元組）。

sync-jmap-the-jmap-server-no-longer-accepts = JMAP 伺服器已不再接受此登入。

sync-jmap-couldnt-read-the-jmap-servers-reply = 無法讀取 JMAP 伺服器的回覆。

sync-jmap-the-jmap-servers-reply-isnt-json = JMAP 伺服器的回覆不是 JSON。

sync-jmap-the-jmap-servers-reply-has-no = JMAP 伺服器的回覆中沒有方法回應。

sync-jmap-the-jmap-server-didnt-answer = JMAP 伺服器未回應 { $name }。

sync-jmap-the-jmap-servers-mailboxes-arent-in = JMAP 伺服器的信箱格式不是 Picacho 可讀取的格式。

sync-jmap-this-server-takes-folder-names-of = 此伺服器的資料夾名稱最多 { $max_size_mailbox_name } 位元組。

sync-jmap-this-server-makes-new-folders-only = 此伺服器只能在其他資料夾內建立新資料夾。

sync-jmap-you-may-not-make-folders-inside = 您不可在「{ $name }」內建立資料夾。

sync-jmap-this-server-takes-folders-only-deep = 此伺服器的資料夾最多只能有 { $most } 層。

sync-jmap-the-server-didnt-make-the-folder = 伺服器未建立資料夾：{ $error }

sync-jmap-the-server-didnt-say-which-folder = 伺服器未說明建立了哪個資料夾。

sync-jmap-you-may-not-the-folder = { $what ->
        [rename] 您不可重新命名資料夾「{ $name }」。
        [move] 您不可移動資料夾「{ $name }」。
       *[subscribe] 您不可訂閱資料夾「{ $name }」。
    }

sync-jmap-the-server-didnt-the-folder = { $what ->
        [rename] 伺服器未重新命名資料夾：{ $error }
        [move] 伺服器未移動資料夾：{ $error }
       *[subscribe] 伺服器未訂閱資料夾：{ $error }
    }

sync-jmap-you-may-not-delete-the-folder = 您不可刪除資料夾「{ $name }」。

sync-jmap-the-folder-still-has-mail-in = 資料夾中仍有郵件，請先移動或刪除其中的郵件。

sync-jmap-the-folder-has-folders-inside-it = 資料夾中仍有其他資料夾，請先刪除這些資料夾。

sync-jmap-the-server-didnt-delete-the-folder = 伺服器未刪除資料夾：{ $error }

sync-jmap-the-jmap-server-didnt-answer-the = JMAP 伺服器未回應查詢。

sync-jmap-the-jmap-servers-messages-arent-in = JMAP 伺服器的郵件格式不是 Picacho 可讀取的格式。

sync-jmap-you-may-not-put-messages-in = 您不可將郵件放入資料夾「{ $name }」。

sync-jmap-the-server-didnt-change = 伺服器未變更 { $count } 封郵件：{ $reasons }

sync-jmap-the-server-didnt-delete = 伺服器未刪除 { $count } 封郵件：{ $reasons }

sync-jmap-message-no-longer-exists-on-the = 郵件已不存在於伺服器上

sync-jmap-message-exceeds-the-download-limit = 郵件超過下載上限。

sync-jmap-jmap-download-failed = JMAP 下載失敗

sync-jmap-the-jmap-download-address-isnt-an = JMAP 下載位址不是有效的位址。

sync-jmap-the-jmap-server-redirected-the-download = JMAP 伺服器重新導向了下載，但未說明目的地。

sync-jmap-the-jmap-server-redirected-the-download-2 = JMAP 伺服器將下載重新導向至非 https:// 的位址。

sync-jmap-the-jmap-server-redirected-the-download-3 = JMAP 伺服器重新導向下載的次數過多。

sync-jmap-the-message-is-larger-than-the = 郵件大於伺服器可接受的大小。

sync-jmap-couldnt-read-the-jmap-servers-answer = 無法讀取 JMAP 伺服器對上傳的回應。

sync-jmap-the-jmap-uploads-reply-isnt-json = JMAP 上傳的回覆不是 JSON。

sync-jmap-the-jmap-server-didnt-say-where = JMAP 伺服器未說明上傳的檔案放在哪裡。

sync-jmap-this-server-keeps-a-message-in = 此伺服器最多讓一封郵件存在於 { $most } 個資料夾。

sync-jmap-the-attachments-are-larger-than-this = 附件大於此伺服器可寄送的大小（上限 { $megabytes } MB）。

sync-jmap-this-jmap-server-doesnt-send-mail = 此 JMAP 伺服器不寄送郵件。

sync-jmap-the-jmap-servers-identities-arent-in = JMAP 伺服器的身分格式不是 Picacho 可讀取的格式。

sync-jmap-this-jmap-server-cant-promise-this = 此 JMAP 伺服器無法保證這封郵件全程保持加密（未提供 REQUIRETLS），因此未寄出。若仍要寄出，請關閉「要求傳輸中加密」（設定 → 寄送）。

sync-jmap-this-jmap-server-cant-hold-a = 此 JMAP 伺服器無法將郵件保留那麼久再寄出。

sync-jmap-the-time-to-send-is-out = 寄送時間超出範圍。

sync-jmap-the-account-has-neither-a-drafts = 此帳號沒有可用來寄信的草稿或寄件備份資料夾。

sync-jmap-the-jmap-server-didnt-answer-the-2 = JMAP 伺服器未回應寄送要求。

sync-jmap-the-server-didnt-send-the-message = 伺服器未寄出郵件。

sync-jmap-the-server-didnt-send-the-message-2 = 伺服器未寄出郵件：{ $error }

sync-jmap-the-server-didnt-say-whether-it = 伺服器未說明是否已寄出郵件。

sync-jmap-the-server-kept-its-record-of = 伺服器保留了寄送記錄：{ $error }

sync-jmap-the-server-couldnt-take-the-message = 伺服器無法收回郵件：{ $error }

sync-jmap-the-server-didnt-change-the-sending = 伺服器未變更寄件位址：{ $error }

sync-jmap-the-server-doesnt-let-this-account = 伺服器不允許此帳號以 { $email } 的身分寄信。

sync-jmap-the-server-didnt-add-the-sending = 伺服器未新增寄件位址：{ $error }

sync-jmap-the-server-didnt-say-which-sending = 伺服器未說明新增了哪個寄件位址。

sync-jmap-the-server-didnt-remove-the-sending = 伺服器未移除寄件位址：{ $error }

sync-jmap-the-jmap-servers-reading-of-the = JMAP 伺服器對郵件的解析結果格式不是 Picacho 可讀取的格式。

sync-jmap-the-server-didnt-take-the-data = 伺服器未接受資料：{ $error }

sync-jmap-the-server-didnt-say-where-it = 伺服器未說明資料存放在哪裡。

sync-jmap-the-servers-data-isnt-base64 = 伺服器的資料不是 base64。

sync-jmap-the-servers-data-doesnt-match-its = 伺服器的資料與其雜湊值不符，資料在傳輸途中遭到更動。

sync-jmap-this-jmap-server-cant-send-read = 此 JMAP 伺服器無法寄送已讀回條。

sync-jmap-the-server-didnt-send-the-read = 伺服器未寄出已讀回條：{ $error }

sync-jmap-the-jmap-servers-away-reply-isnt = JMAP 伺服器的外出自動回覆格式不是 Picacho 可讀取的格式。

sync-jmap-this-jmap-server-doesnt-offer-an = 此 JMAP 伺服器不提供外出自動回覆。

sync-jmap-the-server-didnt-save-the-away = 伺服器未儲存外出自動回覆：{ $error }

sync-jmap-this-jmap-server-doesnt-push-changes = 此 JMAP 伺服器不推送變更。

sync-jmap-the-jmap-event-stream-answered = JMAP 事件串流回應 { $status }。

sync-jmap-the-jmap-event-stream-sent-more = JMAP 事件串流傳送的資料超過單一事件可容納的大小。

sync-jmap-this-jmap-server-doesnt-offer-server = 此 JMAP 伺服器不提供伺服器端篩選器（JMAP for Sieve Scripts）。

sync-jmap-the-jmap-servers-filter-scripts-arent = JMAP 伺服器的篩選器指令碼格式不是 Picacho 可讀取的格式。

sync-jmap-these-filters-are-larger-than-the = 這些篩選器大於伺服器可保存的大小（上限 { $most } 位元組），請移除部分規則。

sync-jmap-this-server-takes-filter-names-of = 此伺服器的篩選器名稱最多 { $most } 位元組。

sync-jmap-the-filter-server-rejected-the-filters = 篩選器伺服器拒絕了這些篩選器：{ $error }

sync-jmap-the-server-keeps-at-most-filter = 伺服器最多保存 { $most } 個篩選器指令碼，目前已達上限，請先移除一個。

sync-jmap-the-server-didnt-save-the-filters = 伺服器未儲存篩選器：{ $error }

sync-jmap-the-server-didnt-take-the-message = 伺服器未接受郵件：{ $error }

sync-jmap-the-server-didnt-say-where-the = 伺服器未說明郵件放在哪裡。

sync-jmap-the-jmap-server-didnt-answer-2 = JMAP 伺服器未回應 { $method }。

sync-jmap-another-server = 另一部伺服器

sync-jmap-couldnt-reach-the-jmap-server = 無法連上 JMAP 伺服器：{ $error }

sync-jmap-the-server-didnt-copy-message = 伺服器未拷貝郵件 { $id }：{ $error }

sync-jmap-the-jmap-event-stream-went-silent = JMAP 事件串流沒有回應。

sync-jmap-the-jmap-server-is-limiting-requests = JMAP 伺服器正在限制要求（{ $status }），背景同步將稍候再進行。

sync-jmap-the-jmap-server-refused-the-request = JMAP 伺服器拒絕了此要求

sync-jmap-the-jmap-server-refused-method = JMAP 伺服器拒絕了 { $method }

sync-jmap-this-account-is-shared-with-you = 此帳號以唯讀方式與您共用，因此無法變更（{ $method }）。

sync-jmap-the-jmap-server-cant-say-what = JMAP 伺服器無法說明有哪些變更（{ $method }），因此將重新讀取所有內容。

## src/sync/jscal.rs

sync-jscal-this-jmap-server-has-no-calendars = 此 JMAP 伺服器沒有行事曆。

sync-jscal-this-jmap-server-doesnt-keep-those = 此 JMAP 伺服器不保存這些內容。

sync-jscal-only-calendars-and-address-books-are = 只有行事曆、工作清單和通訊錄能以這種方式共用。

sync-jscal-the-server-didnt-share-it = 伺服器未共用：{ $error }

sync-jscal-this-jmap-server-has-no-directory = 此 JMAP 伺服器沒有人員目錄。

sync-jscal-this-jmap-server-doesnt-share = 此 JMAP 伺服器不共用行事曆、工作清單或通訊錄：它沒有人員目錄。

sync-jscal-not-an-id-the-server-gave = 這不是此伺服器提供的 ID。

sync-jscal-address-books-have-no-free-busy = 通訊錄可共用為唯讀，或可讀寫；空閒/忙碌狀態則屬於行事曆。

sync-jscal-the-server-no-longer-has-it = 伺服器已不再有此項目，請重新讀取您的行事曆或通訊錄。

sync-jscal-its-yours-already = 這已經是您的了，請與其他人共用。

sync-jscal-the-server-didnt-change-the-event = 伺服器未變更活動：{ $error }

sync-jscal-the-server-didnt-add-the-event = 伺服器未新增活動：{ $error }

sync-jscal-the-server-didnt-say-which-event = 伺服器未說明新增了哪個活動。

sync-jscal-the-server-didnt-remove-the-event = 伺服器未移除活動。

sync-jscal-the-server-didnt-make-the-calendar = 伺服器未建立行事曆：{ $error }

sync-jscal-no-calendar-id = 沒有行事曆 ID。

sync-jscal-this-jmap-server-has-no-contacts = 此 JMAP 伺服器沒有聯絡人。

sync-jscal-the-server-didnt-change-the-contact = 伺服器未變更聯絡人：{ $error }

sync-jscal-no-address-book-on-the-server = 伺服器上沒有可接受新聯絡人的通訊錄。

sync-jscal-the-server-didnt-add-the-contact = 伺服器未新增聯絡人：{ $error }

sync-jscal-no-contact-id = 沒有聯絡人 ID。

sync-jscal-this-contact-isnt-on-the-jmap = 此聯絡人不在 JMAP 伺服器上。

sync-jscal-the-server-didnt-remove-the-contact = 伺服器未移除聯絡人。

sync-jscal-the-server-didnt-make-the-address = 伺服器未建立通訊錄：{ $error }

sync-jscal-no-address-book-id = 沒有通訊錄 ID。

sync-jscal-your-calendar-server-cant-say-when = 您的行事曆伺服器無法說明其他人何時有空。

sync-jscal-the-server-didnt-rename-the-calendar = 伺服器未重新命名行事曆：{ $error }

sync-jscal-the-server-didnt-delete-the-calendar = 伺服器未刪除行事曆：{ $error }

sync-jscal-the-server-didnt-rename-the-address = 伺服器未重新命名通訊錄：{ $error }

sync-jscal-the-server-didnt-delete-the-address = 伺服器未刪除通訊錄：{ $error }

sync-jscal-this-jmap-server-doesnt-offer-calendars = 此 JMAP 伺服器不提供行事曆。

sync-jscal-this-jmap-server-doesnt-offer-contacts = 此 JMAP 伺服器不提供聯絡人。

sync-jscal-someone = 某人

sync-jscal-a-calendar = 一個行事曆

sync-jscal-stopped-sharing-with-you = { $who } 已停止與您共用 { $name }。

sync-jscal-shared-with-you = { $who } 與您共用了 { $name }。

sync-jscal-changed-what-you-may-do-with = { $who } 變更了您對 { $name } 的權限。

sync-jscal-an-event = 一個活動

sync-jscal-added = { $who } 新增了 { $title }。

sync-jscal-removed = { $who } 移除了 { $title }。

sync-jscal-changed = { $who } 變更了 { $title }。

sync-jscal-refused = 已拒絕

sync-jscal-this-jmap-server-has-no-tasks = 此 JMAP 伺服器沒有工作。

sync-jscal-the-server-didnt-make-the-task-list = 伺服器未建立工作清單：{ $error }
sync-jscal-the-server-didnt-rename-the-task-list = 伺服器未重新命名工作清單：{ $error }
sync-jscal-the-server-didnt-delete-the-task-list = 伺服器未刪除工作清單：{ $error }

sync-jscal-no-task-list-id = 沒有工作清單 ID。

sync-jscal-the-server-didnt-change-the-task = 伺服器未變更工作：{ $error }

sync-jscal-the-server-didnt-add-the-task = 伺服器未新增工作：{ $error }

sync-jscal-the-server-didnt-say-which-task = 伺服器未說明新增了哪個工作。

sync-jscal-the-server-didnt-remove-the-task = 伺服器未移除工作。

sync-jscal-you-may-not-make-task-lists = 此帳號不允許您建立工作清單。

sync-jscal-a-task = 一個工作

## src/sync/keys.rs

sync-keys-the-key-found-is-too-large = 找到的金鑰太大。

sync-keys-keys-openpgp-org-couldnt-be-reached = 無法連上 keys.openpgp.org。

sync-keys-keys-openpgp-org-answered = keys.openpgp.org 回應 { $status }。

sync-keys-enter-a-keyserver-address = 請輸入金鑰伺服器位址。

sync-keys-that-isnt-a-valid-keyserver-address = 這不是有效的金鑰伺服器位址。

sync-keys-keyservers-must-use-https-or-hkps = 金鑰伺服器必須使用 HTTPS（或 hkps://）。

sync-keys-keyserver-address-has-no-host = 金鑰伺服器位址沒有主機名稱。

sync-keys-couldnt-be-reached = 無法連上 { $host }。

sync-keys-answered = { $host } 回應 { $status }。

sync-keys-no-email-addresses-on-your-keys = 您的金鑰上沒有任何電子郵件位址可匯出至 WKD。

sync-keys-keys-openpgp-org-answered-2 = keys.openpgp.org 回應 { $status }：{ $why }

sync-keys-keys-openpgp-org-didnt-answer-as = keys.openpgp.org 的回應不符預期。

sync-keys-keys-openpgp-org-couldnt-send-the = keys.openpgp.org 無法寄出確認郵件（{ $status }）。

sync-keys-a-whole-fingerprint-is-needed-to = 查詢金鑰需要完整的指紋。

sync-keys-the-addresss-own-domain-wkd = 該位址自己的網域（WKD）

sync-keys-the-addresss-domains-dnssec-signed-dns = 該位址網域的 DNSSEC 簽署 DNS（OPENPGPKEY）

sync-keys-the-addresss-domains-dns-openpgpkey-unverified = 該位址網域的 DNS（OPENPGPKEY，未經驗證）

sync-keys-it-refused-the-key = 它拒絕了此金鑰

## src/sync/mime.rs

sync-mime-end-to-end-encryption = 端對端加密

sync-mime-encrypted-but-not-decrypted-here = 已加密，但未在此解密

sync-mime-standard-encryption-tls = 標準加密（TLS）

sync-mime-not-encrypted-in-transit = 傳輸中未加密

sync-mime-not-recorded = 未記錄

## src/sync/mime/strip.rs

sync-mime-attachment-deleted-note = 附件「{ $name }」（{ $size }，{ $kind }）已於 { $date } 從這封郵件中刪除。

sync-mime-attachment-detached-note = 附件「{ $name }」（{ $size }，{ $kind }）已於 { $date } 從這封郵件中分離，並儲存為：{ $path }

sync-mime-choose-attachments-to-remove = 請選擇要移除的附件。

sync-mime-the-attachment-is-no-longer-in = 此附件已不在這封郵件中，請重新開啟郵件。

sync-mime-only-attachments-can-be-removed = 只能移除郵件中的附件，無法移除郵件內文。

sync-mime-the-message-couldnt-be-rewritten = 無法在不含附件的情況下重寫郵件，郵件維持原狀。

sync-mime-still-holds-files = { $name } 中還有 { $files }。請一併移除，或保留此檔案。

sync-mime-formatted-version-differs = { $name } 在純文字版本和帶格式版本中不一致，因此無法移除。

sync-mime-line-endings-cant-be-kept = 移除會改動這封郵件中的另一個檔案，因此未移除任何內容。

sync-mime-saved-file-is-incomplete = 儲存的檔案會缺少部分內容，因此此檔案保留在郵件中。你仍可單獨儲存或刪除它。

## src/sync/models.rs

sync-models-couldnt-reach-the-model-download = 無法連上模型下載

sync-models-the-model-download-answered = 模型下載回應 { $status }

sync-models-the-model-download-is-larger-than = 模型下載大於預期

sync-models-the-model-download-was-interrupted = 模型下載已中斷

## src/sync/msg.rs

sync-msg-this-msg-file-couldnt-be-read = 無法讀取此 .msg 檔案。

sync-msg-this-msg-file-is-too-large = 此 .msg 檔案太大，無法開啟。

sync-msg-embedded-msg-files-are-nested-too = 內嵌的 .msg 檔案巢狀層數過深。

sync-msg-unexpected-end-of-msg-file = .msg 檔案意外結束

sync-msg-not-a-valid-outlook-msg-file = 不是有效的 Outlook .msg 檔案（缺少 OLE2 標頭）。

sync-msg-unsupported-msg-sector-size = 不支援的 .msg 磁區大小。

sync-msg-unsupported-msg-mini-sector-size = 不支援的 .msg 迷你磁區大小。

sync-msg-empty-msg-directory = 空的 .msg 目錄。

sync-msg-missing-msg-stream = 缺少 .msg 串流
sync-msg-this-msg-file-is-larger-than = 這個 .msg 檔案比它自己標示的大小還要大。

sync-msg-sector-overflow = 磁區溢位

sync-msg-truncated-msg-sector = .msg 磁區被截斷

sync-msg-mini-sector-overflow = 迷你磁區溢位

sync-msg-an-embedded-message-in-this-msg = 這個 .msg 檔案中的內嵌郵件會循環參照自己。

sync-msg-truncated-compressed-rtf = 壓縮的 RTF 被截斷

sync-msg-compressed-rtf-too-large = 壓縮的 RTF 太大

sync-msg-unsupported-compressed-rtf-magic = 不支援的壓縮 RTF 魔術碼

## MTA-STS

sync-mta-sts-the-policy-gives-twice = 政策中的 { $key } 出現了兩次

sync-mta-sts-unknown-policy-mode = 未知的政策模式 { $mode }

sync-mta-sts-max-age-isnt-a-number = max_age 不是數字

sync-mta-sts-not-an-stsv1-policy = 不是 STSv1 政策

sync-mta-sts-the-policy-has-no-mode = 政策中沒有模式

sync-mta-sts-the-policy-names-no-mail-servers = 政策中沒有指定任何郵件伺服器

sync-mta-sts-the-policy-has-no-max-age = 政策中沒有 max_age

sync-mta-sts-the-policys-max-age-is-too = 政策的 max_age 太大

sync-mta-sts-isnt-a-domain-name-that-can = { $domain } 不是可發布政策的網域名稱

sync-mta-sts-couldnt-fetch = 無法擷取 { $url }

sync-mta-sts-answered = { $url } 回應了 { $status }

sync-mta-sts-isnt-plain-text = { $url } 不是純文字

sync-mta-sts-couldnt-read = 無法讀取 { $url }

sync-mta-sts-is-too-large = { $url } 太大

sync-mta-sts-isnt-a-domain-name = { $domain } 不是網域名稱

## OAuth

sync-oauth-the-servers-sign-in-keys-jwks = 伺服器的登入金鑰（jwks_uri）不是透過 https 提供。

sync-oauth-the-servers-sign-in-doesnt-support = 伺服器的登入不支援 Picacho 所需的 PKCE（S256）。

sync-oauth-the-servers-sign-in-settings-have = 伺服器的登入設定中沒有 https 授權端點。

sync-oauth-the-servers-sign-in-settings-have-2 = 伺服器的登入設定中沒有 https 權杖端點。

sync-oauth-doesnt-offer-browser-sign-in-for = { $host } 不提供郵件應用程式的瀏覽器登入{ $detail }。請改用密碼或 API 權杖。

sync-oauth-the-sign-in-services-address-isnt = 登入服務的位址無效。

sync-oauth-the-sign-in-services-address-must = 登入服務的位址必須以 https:// 開頭。

sync-oauth-its-sign-in-settings-are-for = 其登入設定是屬於 { $named }，而不是 { $issuer }

sync-oauth-isnt-a-sign-in-service-picacho = { $issuer } 不是 Picacho 可以使用的登入服務{ $detail }。請向貴組織確認位址。

sync-oauth-its-sign-in-settings-name-no = 其登入設定中沒有指定簽發者

sync-oauth-its-sign-in-settings-are-for-2 = 其登入設定是屬於 { $issuer }，而不是 { $origin }

sync-oauth-the-server-registered-picacho-without-a = 伺服器登錄了 Picacho，但沒有提供用戶端 ID。

sync-oauth-couldnt-reach-the-server-to-register = 無法連線到伺服器，因此無法為登入登錄 Picacho。

sync-oauth-the-server-didnt-register-picacho-for = 伺服器沒有為瀏覽器登入登錄 Picacho。

sync-oauth-tokens-are-only-given-up-over = 權杖只會透過 https 提供。

sync-oauth-unexpected-profile-picture-address = 非預期的大頭貼位址

sync-oauth-could-not-open-the-system-browser = 無法開啟系統瀏覽器

sync-oauth-sign-in-cancelled = 已取消登入。

sync-oauth-sign-in-timed-out-please-try = 登入逾時，請再試一次。

sync-oauth-the-sign-in-answered-for-another = 這次登入的回應來自另一部伺服器（{ $given }），未登入任何帳號。

sync-oauth-the-sign-ins-id-token-couldnt = 無法讀取這次登入的 ID 權杖。

sync-oauth-the-sign-ins-id-token-came = 這次登入的 ID 權杖來自另一部伺服器（{ $issuer }）。

sync-oauth-the-sign-ins-id-token-was = 這次登入的 ID 權杖是簽發給另一個應用程式的。

sync-oauth-the-sign-ins-id-token-doesnt = 這次登入的 ID 權杖沒有說明是簽發給哪個應用程式。

sync-oauth-the-sign-ins-id-token-has = 這次登入的 ID 權杖沒有到期時間。

sync-oauth-the-sign-ins-id-token-has-2 = 這次登入的 ID 權杖已過期，請檢查這部裝置的時鐘。

sync-oauth-the-sign-ins-id-token-doesnt-2 = 這次登入的 ID 權杖不屬於這次登入。

sync-oauth-the-sign-ins-id-token-names = 這次登入的 ID 權杖沒有指定帳號。

sync-oauth-only-google-accounts-are-asked-for = 只有 Google 帳號，以及使用 Microsoft Graph 的 Outlook 帳號，才會以這種方式要求更多存取權限。

sync-oauth-doesnt-let-mail-apps-sign-in = { $host } 不允許郵件應用程式在未事先登錄的情況下透過瀏覽器登入。請改用密碼或 API 權杖。

sync-oauth-your-organizations-sign-in-doesnt-let = 貴組織的登入不允許郵件應用程式自行登錄。請向管理員索取 Picacho 的用戶端 ID（使用 http://127.0.0.1 重新導向的公開用戶端），並在「伺服器設定」中輸入。

sync-oauth-the-sign-in-didnt-allow-everything = 這次登入沒有允許 Picacho 要求的全部權限（未授予 { $scopes }）。請重新登入並允許。

sync-oauth-could-not-reach-pinal-accounts-check = 無法連線到 Pinal Accounts，請檢查網路連線。

sync-oauth-pinal-accounts-is-not-answering-sign = Pinal Accounts 沒有回應登入要求。

sync-oauth-pinal-accounts-is-misconfigured = Pinal Accounts 設定有誤

sync-oauth-pinal-accounts-returned-an-unexpected-sign = Pinal Accounts 傳回了非預期的登入位址。

sync-oauth-pinal-accounts-answered-for-another-account = Pinal Accounts 的回應屬於另一個帳號。

sync-oauth-has-no-pinal-mail-address-pinal = { $account } 沒有 Pinal Mail 位址。Pinal Mail 僅適用於以 @{ $domain } 位址建立的帳號。

sync-oauth-pinal-did-not-let-picacho-stay = Pinal 未讓 Picacho 保持登入狀態，請再試一次。

sync-oauth-sign-in-failed-at-the-token = 登入在權杖步驟失敗（{ $status }：{ $code }{ $aadsts }），請再試一次。

sync-oauth-provider-did-not-return-an-access = 提供者沒有傳回存取權杖

sync-oauth-the-sign-in-issued-a-token = 這次登入簽發了{ $kind ->
        [untyped] 未指定類型的權杖
       *[other] { $kind } 權杖
    }，Picacho 無法使用；它需要 bearer 權杖。

sync-oauth-your-sign-in-expired-reconnect-the = 您的登入已過期，請重新連線帳號。

sync-oauth-no-issuer = 沒有簽發者

sync-oauth-sign-in-was-cancelled = 登入已取消。

sync-oauth-sign-in-was-declined = 登入遭拒：{ $error }

sync-oauth-sign-in-complete-you-can-return = 已登入，請回到 Picacho。

sync-oauth-sign-in-could-not-be-completed = 登入失敗，請回到 Picacho 再試一次。

sync-oauth-none-named = 未指定

sync-oauth-this-pinal-account = 這個 Pinal 帳號

## POP3

sync-pop-incomplete-or-oversized-pop3-status = POP3 狀態不完整或過大

sync-pop-invalid-pop3-status = 無效的 POP3 狀態

sync-pop-invalid-pop3-message-number = 無效的 POP3 郵件編號

sync-pop-invalid-pop3-command = 無效的 POP3 指令

sync-pop-the-server-refused-the-token = 伺服器拒絕了權杖（{ $reason }）

sync-pop-invalid-pop3-sign-in-reply = 無效的 POP3 登入回應

sync-pop-pop3-connection-closed-unexpectedly = POP3 連線意外中斷

sync-pop-incomplete-pop3-response-line = POP3 回應行不完整

sync-pop-pop3-response-exceeds-the-download-limit = POP3 回應超過下載上限

sync-pop-invalid-pop3-stat-reply = 無效的 POP3 STAT 回應

sync-pop-invalid-pop3-uidl-encoding = 無效的 POP3 UIDL 編碼

sync-pop-invalid-pop3-uidl = 無效的 POP3 UIDL

sync-pop-invalid-pop3-uidl-entry = 無效的 POP3 UIDL 項目

sync-pop-invalid-pop3-uidl-identity = 無效的 POP3 UIDL 識別碼

sync-pop-duplicate-pop3-uidl-identity-or-message = 重複的 POP3 UIDL 識別碼或郵件編號

sync-pop-doesnt-offer-encryption-stls-on-port = { $host } 在連接埠 { $port } 上不提供加密（STLS），Picacho 不會登入。請使用連接埠 995 並從一開始就使用 TLS。

sync-pop-the-pop3-server-refused-to-start = POP3 伺服器拒絕啟動加密（STLS），未傳送你的密碼

sync-pop-unexpected-data-from-the-pop3-server = 加密啟動前收到 POP3 伺服器傳來的非預期資料

sync-pop-pop3-tls-handshake-failed = POP3 TLS 交握失敗：{ $error }

sync-pop-doesnt-take-sign-in-tokens-sasl = { $host } 不接受登入權杖（SASL OAUTHBEARER 或 XOAUTH2）。請詢問貴組織，其 POP3 伺服器是否支援單一登入。

sync-pop-doesnt-offer-kerberos-sign-in-sasl = { $host } 不提供 Kerberos 登入（SASL GSSAPI）。請關閉此帳號的 Kerberos 以使用密碼。

sync-pop-offers-no-sign-in-method-picacho = { $host } 沒有提供 Picacho 支援的登入方式。

sync-pop-cant-take-a-sign-in-name = { $host } 無法接受包含非 ASCII 字元的登入名稱或密碼（POP3 UTF8 USER）。

sync-pop-the-pop3-mailbox-is-in-use = POP3 信箱正被另一個工作階段使用

sync-pop-the-pop3-server-limits-how-often-this = POP3 伺服器限制此帳號的登入頻率

sync-pop-the-pop3-server-has-a-temporary = POP3 伺服器發生暫時性問題

sync-pop-the-pop3-server-has-a-lasting = POP3 伺服器發生持續性問題

sync-pop-the-pop3-server-cant-handle-utf-8 = POP3 伺服器無法在此處理 UTF-8

sync-pop-pop3-server-rejected-the-request = POP3 伺服器拒絕了要求

## Proton

sync-proton-proton-ended-this-session-sign-in = Proton 已結束此工作階段。請重新登入以繼續使用此帳號。

sync-proton-this-build-has-no-pass-registration = 這份 Picacho 在建置時沒有 Proton Pass 登錄資訊（PICACHO_PROTON_PASS_APP_TOKEN）。

sync-proton-proton-wants-to-check-that-its = Proton 想確認是你本人，但驗證未通過。請再試一次以檢視驗證。

sync-proton-proton-didnt-accept-this-app-proton = Proton 不接受這個應用程式（{ $message }）。此帳號仍可使用 Proton Mail Bridge。

sync-proton-proton-refused-this-sign-in-start = Proton 在{ $step }拒絕了這次登入（{ $error }）。請從輸入密碼重新開始。

sync-proton-protons-check-was-closed-before-it = Proton 的驗證在完成前就被關閉了。請重新登入再試一次。

sync-proton-proton-wants-to-check-that-its-2 = Proton 想確認是您本人，這需要 Microsoft Edge WebView2。請從 go.microsoft.com/fwlink/p/?LinkId=2124703 安裝，然後重新登入。

sync-proton-couldnt-find-picacho-to-show-protons = 找不到 Picacho 視窗來顯示 Proton 的驗證

sync-proton-couldnt-open-a-window-for-protons = 無法為 Proton 的驗證開啟視窗

sync-proton-sign-in-cancelled = 已取消登入。

sync-proton-proton-wants-to-check-that-its-3 = Proton 想確認是您本人，但無法在此顯示其驗證。請使用 Proton Mail Bridge，或先在 account.proton.me 登入一次，然後再試一次。

sync-proton-proton-still-asks-to-check-that = 嘗試 { $checks } 次後，Proton 仍要求確認是您本人。請稍候一會兒，然後重新登入。

sync-proton-proton-didnt-accept-this-email-address = Proton 不接受這組電子郵件地址和密碼。

sync-proton-protons-sign-in-couldnt-be-verified = 無法驗證 Proton 的登入（{ $why }）。未傳送任何資料，請再試一次。

sync-proton-couldnt-sign-in-to-proton = 無法登入 Proton

sync-proton-enter-the-code-from-your-authenticator = 請輸入驗證器應用程式中的驗證碼。

sync-proton-proton-didnt-accept-that-code-enter = Proton 不接受該驗證碼。請輸入驗證器應用程式中目前的驗證碼。

sync-proton-proton-didnt-accept-that-security-key = Proton 不接受該安全金鑰或通行密鑰。請使用已登錄到此帳號的金鑰。

sync-proton-enter-the-mailbox-password = 請輸入信箱密碼。

sync-proton-sign-in-to-proton-again = 請重新登入 Proton。

sync-proton-this-accounts-keys-changed-at-proton = 此帳號的金鑰在 Proton 已變更（可能是更改了密碼？）。請重新登入。

sync-proton-this-message-is-no-longer-at = 這封郵件已不在 Proton 上。

sync-proton-the-keys-of-the-address-this = 這封郵件所寄送位址的金鑰已被鎖定或不存在。

sync-proton-that-attachment-is-no-longer-at = 該附件已不在 Proton 上。

sync-proton-proton-sent-an-attachment-key-that = Proton 傳來的附件金鑰無法讀取。

sync-proton-that-folder-no-longer-exists-at = 該資料夾已不存在於 Proton。

sync-proton-this-proton-account-has-no-address = 此 Proton 帳號沒有可用來寄信的位址。

sync-proton-the-message-couldnt-be-read-to = 無法讀取郵件，因此無法儲存到 Proton。

sync-proton-proton-didnt-say-whether-it-kept = Proton 沒有說明是否已保留這封郵件。

sync-proton-isnt-one-of-this-proton-accounts = { $from } 不是此 Proton 帳號的位址之一。

sync-proton-couldnt-reach-proton = 無法連線到 Proton：{ $why }

sync-proton-proton-said-http-code = Proton 在{ $step }拒絕了這次登入。Proton 表示：「{ $message }」（HTTP { $status }，代碼 { $code }）。請從輸入密碼重新開始。

sync-proton-http-code = Proton 在{ $step }拒絕了這次登入（HTTP { $status }，代碼 { $code }）。請從輸入密碼重新開始。

sync-proton-at-the-password = 輸入密碼時

sync-proton-at-the-authenticator-code = 輸入驗證碼時

sync-proton-at-the-security-key = 使用安全金鑰時

sync-proton-that-mailbox-password-didnt-unlock-this = 該信箱密碼無法解鎖此帳號的金鑰。

sync-proton-the-password-signed-in-but-didnt = 密碼已成功登入，但無法解鎖此帳號的金鑰。

sync-proton-while-unlocking-the-account = 解鎖帳號時

sync-proton-this-sign-in-has-ended = 這次登入已結束。請從輸入密碼重新開始。

## Proton 推送

sync-proton-push-this-copy-of-picacho-has-no = 這份 Picacho 沒有用於推送的 Firebase 專案。

sync-proton-push-couldnt-make-the-push-device-key = 無法建立推送裝置金鑰：{ $error }

sync-proton-push-couldnt-start-receiving-pushes = 無法開始接收推送：{ $error }

## 公用網路

sync-public-net-the-address-leads-to-a-local = 該位址指向本機網路。

sync-public-net-the-servers-answer-is-too-large = 伺服器的回應太大。

## SASL

sync-sasl-the-server-kept-asking-for-more = 伺服器在登入期間不斷要求更多資料。

sync-sasl-the-connections-channel-binding-isnt-known = 無法得知此連線的通道繫結。

sync-sasl-the-servers-kerberos-sign-in-didnt = 伺服器的 Kerberos 登入沒有提供其安全層。

sync-sasl-the-servers-kerberos-security-layer-offer = 伺服器的 Kerberos 安全層提議格式不正確。

sync-sasl-the-server-requires-a-kerberos-security = 伺服器要求使用 Picacho 不使用的 Kerberos 安全層（沒有安全層時它不提供任何選項）。

sync-sasl-the-servers-scram-reply-isnt-text = 伺服器的 SCRAM 回應不是文字。

sync-sasl-the-server-refused-the-sign-in = 伺服器拒絕了登入（{ $error }）。

sync-sasl-the-servers-scram-reply-has-no = 伺服器的 SCRAM 回應沒有簽章。

sync-sasl-the-servers-scram-signature-isnt-base64 = 伺服器的 SCRAM 簽章不是 base64。

sync-sasl-the-server-couldnt-prove-it-knows = 伺服器無法證明它知道您的密碼（SCRAM 簽章不符），未登入。

sync-sasl-the-server-sent-an-unexpected-challenge = 伺服器傳送了非預期的 { $name } 挑戰。

sync-sasl-the-server-didnt-prove-it-knows = 伺服器沒有證明它知道您的密碼（沒有 SCRAM 簽章），未登入。

sync-sasl-the-server-accepted-the-kerberos-sign = 伺服器在證明自己的身分之前就接受了 Kerberos 登入，未登入。

sync-sasl-the-server-accepted-before-the-sign-in-ended = 伺服器在登入尚未完成、也未證明自己身分的情況下就接受了登入，未登入。

sync-sasl-kerberos-made-a-malformed-first-token = Kerberos 產生了格式不正確的第一個權杖。

sync-sasl-the-servers-scram-challenge-isnt-text = 伺服器的 SCRAM 挑戰不是文字。

sync-sasl-the-server-refused-the-sign-in-2 = 伺服器拒絕了登入（{ $error }）。

sync-sasl-the-server-asked-for-a-scram = 伺服器要求使用 Picacho 不認得的 SCRAM 擴充功能。

sync-sasl-the-servers-scram-challenge-has-no = 伺服器的 SCRAM 挑戰沒有 nonce。

sync-sasl-the-servers-scram-nonce-doesnt-extend = 伺服器的 SCRAM nonce 不是 Picacho 的 nonce 的延伸，未登入。

sync-sasl-the-servers-scram-challenge-has-no-2 = 伺服器的 SCRAM 挑戰沒有 salt。

sync-sasl-the-servers-scram-salt-isnt-base64 = 伺服器的 SCRAM salt 不是 base64。

sync-sasl-the-servers-scram-challenge-has-no-3 = 伺服器的 SCRAM 挑戰沒有迭代次數。

sync-sasl-the-servers-scram-iteration-count-isnt = 伺服器的 SCRAM 迭代次數不是數字。

sync-sasl-the-server-asked-for-scram-iterations = 伺服器要求 { $iterations } 次 SCRAM 迭代，Picacho 最多允許 { $max_iterations } 次。

sync-sasl-the-password-has-a-character-scram = 密碼中有 SCRAM 登入無法使用的字元。

sync-sasl-the-servers-sign-in-challenge-isnt = 伺服器的登入挑戰不是 base64。

sync-sasl-it-needs = { $status }；需要：{ $scope }

## Sieve

sync-sieve-the-server-named-a-filter-script = 伺服器指定的篩選器指令碼名稱中含有換行。

sync-sieve-this-server-cant-run-another-script = 這部伺服器無法執行 Picacho 以外的其他指令碼。

sync-sieve-this-server-cant-send-vacation-replies = 這部伺服器無法傳送休假自動回覆。

sync-sieve-write-the-vacation-replys-message = 請撰寫休假自動回覆的內容。

sync-sieve-enter-dates-like-2026-12-24 = 請輸入如 2026-12-24 的日期。

sync-sieve-this-server-cant-limit-vacation-replies = 這部伺服器無法將休假自動回覆限定在特定日期。

sync-sieve-enter-the-time-zone-like-0100 = 請輸入如 +0100 的時區。

sync-sieve-this-server-cant-send-vacation-replies-2 = 這部伺服器無法以低於每日一次的頻率傳送休假自動回覆。

sync-sieve-enter-the-address-the-vacation-reply = 請輸入休假自動回覆的寄件位址。

sync-sieve-this-server-cant-keep-copies-of = 這部伺服器無法保留休假自動回覆的副本。

sync-sieve-each-filter-needs-something-to-look = 每個篩選器都需要指定要比對的內容。

sync-sieve-this-server-cant-match-patterns-in = 這部伺服器無法在篩選器中比對樣式。

sync-sieve-this-server-cant-filter-on = 這部伺服器無法依「{ $label }」（{ $ext }）篩選。

sync-sieve-enter-a-size-in-kilobytes-such = 請輸入以 KB 為單位的大小，例如 5000。

sync-sieve-name-the-header-the-filter-looks = 請指定篩選器要檢查的標頭。

sync-sieve-this-server-cant-file-mail-into = 這部伺服器無法將郵件歸入資料夾。

sync-sieve-isnt-a-folder-filters-can-use = 「{ $folder }」不是篩選器可用的資料夾。

sync-sieve-this-server-cant-mark-mail-read = 這部伺服器無法透過篩選器將郵件標示為已讀。

sync-sieve-this-server-cant-star-mail-from = 這部伺服器無法透過篩選器為郵件加上星號。

sync-sieve-enter-the-one-address-mail-is = 請輸入郵件要轉寄到的唯一位址。

sync-sieve-this-server-cant-send-a-copy = 這部伺服器無法在轉寄副本的同時保留原郵件。

sync-sieve-this-server-cant-refuse-mail-from = 這部伺服器無法透過篩選器拒收郵件。

sync-sieve-this-server-cant-label-mail-from = 這部伺服器無法透過篩選器為郵件加上標籤。

sync-sieve-the-filter-server-closed-the-connection = 篩選器伺服器已中斷連線。

sync-sieve-the-filter-servers-reply-is-too = 篩選器伺服器的回應太長。

sync-sieve-the-filter-server-sent-too-much = 篩選器伺服器傳送了過多資料。

sync-sieve-the-filter-server-refused-to = { $what ->
        [start-encryption] 篩選器伺服器拒絕啟動加密：{ $explain }
        [list-scripts] 篩選器伺服器拒絕列出篩選器指令碼：{ $explain }
        [read-filters] 篩選器伺服器拒絕讀取 Picacho 的篩選器：{ $explain }
        [turn-off] 篩選器伺服器拒絕關閉篩選器：{ $explain }
        [remove] 篩選器伺服器拒絕移除篩選器：{ $explain }
       *[turn-on] 篩選器伺服器拒絕開啟篩選器：{ $explain }
    }

sync-sieve-offers-no-filter-server-managesieve-on = { $host } 在連接埠 { $port } 上沒有提供篩選器伺服器（ManageSieve）

sync-sieve-the-filter-server-refused-the-connection = 篩選器伺服器拒絕了連線：{ $text }

sync-sieve-s-filter-server-doesnt-offer-encryption = { $host } 的篩選器伺服器不提供加密（STARTTLS），Picacho 不會登入。

sync-sieve-unexpected-data-from-the-filter-server = 加密啟動前收到篩選器伺服器傳來的非預期資料。

sync-sieve-tls-with-s-filter-server-failed = 與 { $host } 篩選器伺服器的 TLS 連線失敗：{ $error }

sync-sieve-the-filter-server-failed-after-starttls = 篩選器伺服器在 STARTTLS 之後失敗：{ $text }

sync-sieve-the-filter-server-offers-no-sign = 篩選器伺服器沒有提供 Picacho 支援的登入方式。

sync-sieve-the-filter-server-is-busy-try = 篩選器伺服器忙碌中，請稍後再試。

sync-sieve-the-filter-server-refused-the-sign = 篩選器伺服器拒絕了登入：{ $reply }

sync-sieve-the-filter-server-isnt-answering = 篩選器伺服器沒有回應：{ $explain }

sync-sieve-the-filter-server-sends-this-account = 篩選器伺服器將此帳號導向網域以外的 { $host }，Picacho 不會在該處登入。

sync-sieve-this-accounts-filters-are-kept-on = 此帳號的篩選器存放在 { $authority }，請將它設為篩選器伺服器。

sync-sieve-the-filter-server-didnt-say-what = 篩選器伺服器沒有說明其篩選器能做什麼。

sync-sieve-the-filter-server-cant-take-the = 篩選器伺服器無法接受這些篩選器：{ $explain }

sync-sieve-the-filter-server-rejected-the-filters = 篩選器伺服器拒絕了這些篩選器：{ $explain }

sync-sieve-the-filter-server-refused-to-save = 篩選器伺服器拒絕儲存這些篩選器：{ $explain }

sync-sieve-from = 寄件人

sync-sieve-to = 收件人

sync-sieve-to-or-cc = 收件人或副本

sync-sieve-cc = 副本

sync-sieve-bcc = 密件副本

sync-sieve-subject = 主旨

sync-sieve-mailing-list = 郵寄清單

sync-sieve-text = 文字

sync-sieve-larger-than-kb = 大於（KB）

sync-sieve-header = 標頭

sync-sieve-delivered-to = 投遞至

sync-sieve-contains = 包含

sync-sieve-is = 等於

sync-sieve-matches = 符合

sync-sieve-matches-the-pattern = 符合樣式

sync-sieve-address-book = 通訊錄

sync-sieve-this-server-cant-look-in-lists = 這部伺服器無法用此篩選器查找通訊錄或清單。

sync-sieve-isnt-a-list-filters-can-use = 「{ $list }」不是篩選器可用的清單。

sync-sieve-this-server-cant-notify = 這部伺服器無法透過篩選器傳送通知。

sync-sieve-this-server-cant-leave-out-failure-notices = 這部伺服器無法關閉篩選器轉送郵件的失敗通知。

sync-sieve-enter-the-address-notified = 請輸入要通知的唯一地址。

sync-sieve-the-account-has-no-room-for = 帳號已無空間容納更多篩選器

sync-sieve-the-server-is-busy-try-again = 伺服器忙碌中，請稍後再試

sync-sieve-the-script-doesnt-exist = 指令碼不存在

sync-sieve-a-script-by-that-name-already = 已有同名的指令碼

sync-sieve-the-script-is-in-use = 指令碼正在使用中

sync-sieve-the-accounts-filters-are-kept-on = 此帳號的篩選器存放在另一部伺服器（{ $server }）

sync-sieve-the-accounts-filters-are-kept-on-unnamed = 此帳號的篩選器存放在另一部伺服器（未指定名稱）

## Sieve 解析

sync-sieve-parse-a-comment-in-the-script-isnt = 指令碼中有註解未結束。

sync-sieve-parse-a-string-in-the-script-isnt = 指令碼中有字串未結束。

sync-sieve-parse-a-text-string-in-the-script = 指令碼中有 text: 字串未結束。

sync-sieve-parse-the-script-has-a-character-sieve = 指令碼中有 Sieve 不使用的字元：{ $character }

sync-sieve-parse-the-script-nests-too-deeply = 指令碼的巢狀層數過深。

sync-sieve-parse-line = 第 { $line } 行

sync-sieve-parse-require-comes-first = 「require」必須放在所有其他指令之前，且不能在任何區塊內。

sync-sieve-parse-require-names-extensions = 「require」接受指令碼所使用的擴充功能名稱，可以是一個字串或字串清單。

sync-sieve-parse-this-server-doesnt-have = 這部伺服器沒有「{ $extension }」擴充功能。

sync-sieve-parse-comes-only-after-an-if = 「{ $command }」只能緊接在「if」或「elsif」之後。

sync-sieve-parse-needs-a-test-and-a-block = 「{ $command }」的寫法不符合 Sieve 的規定：「if」和「elsif」需要一個測試和一個區塊，「else」只需要一個區塊。

sync-sieve-parse-takes-no-test = 「{ $command }」不接受測試：結尾是否漏了「;」？

sync-sieve-parse-needs-the-extension = 「{ $command }」需要在「require」中加入「{ $extension }」擴充功能。

sync-sieve-parse-ihave-names-extensions = 「ihave」接受擴充功能名稱，可以是一個字串或字串清單。

sync-sieve-parse-error-takes-a-message = 「error」只接受一則訊息。

sync-sieve-parse-environment-takes = 「environment」接受一個項目名稱，以及要與它比較的值。

sync-sieve-parse-convert-takes = 「convert」接受原類型、目標類型和參數清單。

sync-sieve-parse-argument-doesnt-fit = 「{ $command }」在這裡不能使用「{ $argument }」。

sync-sieve-parse-write-it-like = 「{ $argument }」請這樣寫：{ $example }

sync-sieve-parse-needs-a-time-limit = 「{ $argument }」還需要「:bytimerelative」或「:bytimeabsolute」。

sync-sieve-the-script-is-too-long = 指令碼太長：Picacho 最多上傳 { $kb } KB 的指令碼。

sync-sieve-the-script-has-a-control-character = 指令碼中有控制字元，Sieve 不允許。

sync-sieve-parse-the-script-has-something-where-a = 指令碼中本應是指令的位置出現了其他內容。

sync-sieve-parse-a-block-in-the-script-isnt = 指令碼中有區塊未結束。

sync-sieve-parse-a-command-in-the-script-doesnt = 指令碼中有指令沒有以 ; 或區塊結尾。

sync-sieve-parse-a-list-in-the-script-isnt = 指令碼中有清單的寫法不正確。

sync-sieve-parse-a-test-list-in-the-script = 指令碼中有測試清單的寫法不正確。

sync-sieve-parse-the-script-has-something-where-a-2 = 指令碼中本應是測試的位置出現了其他內容。

sync-sieve-parse-the-script-has-an-unmatched-closing = 指令碼中有未配對的右大括號。

## SMTP

sync-smtp-the-address-this-message-is-from = 這封郵件的寄件位址已從 { $email } 移除（設定 → 寄送）。請在「寄件人」中選擇其他位址。

sync-smtp-the-address-in-from-isnt-valid = 「寄件人」中的位址無效。

sync-smtp-add-at-least-one-recipient = 請至少新增一位收件人。
sync-smtp-isnt-a-valid-address = 「{ $to }」不是有效的地址。
sync-smtp-enter-a-valid-reply-to-address = 請輸入有效的回覆地址。
sync-smtp-the-picture-cant-be-read = 無法讀取圖片 { $path }。
sync-smtp-attachments-are-too-large-to-send = 附件太大，無法以電子郵件寄出。請改以連結分享。
sync-smtp-the-attachment-cant-be-read = 無法讀取附件 { $path }。
sync-smtp-the-outgoing-server-closed-the-connection = 寄件伺服器已關閉連線。
sync-smtp-the-outgoing-server-sent-an-invalid = 寄件伺服器傳來無效的回應。
sync-smtp-invalid-smtp-command = 無效的 SMTP 指令
sync-smtp-offers-no-sign-in-method-picacho = { $host } 沒有提供 Picacho 支援的登入方式。
sync-smtp-offers-no-sign-in-method-it-offers = { $host } 沒有提供 Picacho 支援的登入方式（它提供 { $methods }）。
sync-smtp-no-reply-to-the-message = 對該郵件沒有回應
sync-smtp-tls-with-failed = 與 { $host } 的 TLS 連線失敗：{ $error }
sync-smtp-refused-the-connection = { $host } 拒絕連線：{ $explained }
sync-smtp-doesnt-offer-starttls-on-port-picacho = { $host } 在連接埠 { $port } 上不提供 STARTTLS；Picacho 只會透過加密連線寄信。如果此伺服器一開始就使用 TLS，請為它開啟「一開始就使用 TLS」。
sync-smtp-refused-starttls = { $host } 拒絕 STARTTLS：{ $explained }
sync-smtp-unexpected-data-from-before-encryption-started = 在加密開始前收到來自 { $host } 的非預期資料；沒有寄出任何內容。
sync-smtp-the-message-went-to-its-other = 郵件已寄給其他收件人，但未寄給 { $address }。
sync-smtp-this-message-is-with-its-attachments = 這封郵件連同附件共 { $size }；{ $host } 最多接受 { $limit }。請移除附件，或改以連結分享。
sync-smtp-cant-promise-this-message-stays-encrypted = { $host } 無法保證這封郵件全程保持加密（它不提供 REQUIRETLS），因此未寄出。請關閉「要求傳輸加密」（設定 → { $email } → 寄送）以仍然寄出。
sync-smtp-cant-send-to-or-from-addresses = { $host } 無法寄給或使用帶有重音符號或非拉丁字母的地址（沒有 SMTPUTF8）。
sync-smtp-the-message-went-to-some-recipients = 郵件只寄給了部分收件人。
sync-smtp-refused-to-start-another-message = { $host } 拒絕開始另一封郵件：{ $explained }
sync-smtp-the-server-refused-the-recipient = 伺服器拒絕收件人 { $to }。
sync-smtp-the-message-went-to-some-recipients-2 = 郵件已寄給部分收件人，但伺服器拒絕了 { $to }。
sync-smtp-took-none-of-this-messages-recipients = { $host } 沒有接受這封郵件的任何收件人（太多）。
sync-smtp-isnt-a-valid-address-2 = 「{ $address }」不是有效的地址。
sync-smtp-cant-promise-this-message-stays-encrypted-2 = { $host } 無法保證這封郵件全程保持加密（沒有 REQUIRETLS），因此未寄出。
sync-smtp-this-message-is-accepts-up-to = 這封郵件為 { $size }；{ $host } 最多接受 { $limit }。
sync-smtp-cant-send-to-this-address-no = { $host } 無法寄給此地址（沒有 SMTPUTF8）。
sync-smtp-cant-take-this-messages-8-bit = { $host } 無法接受這封郵件的 8 位元內容（沒有 8BITMIME）。
sync-smtp-isnt-a-valid-address-3 = 「{ $address }」不是有效的地址。
sync-smtp-the-server-refused-to-send-from = 伺服器拒絕以 { $address } 寄信：{ $explained }
sync-smtp-the-server-refused-the-recipient-2 = 伺服器拒絕收件人 { $address }：{ $explained }
sync-smtp-enter-valid-recipient-email-addresses-separated = 請輸入有效的收件人電子郵件地址，以逗號分隔
sync-smtp-the-outgoing-server-cant-hold-this = 寄件伺服器無法保留這封郵件直到預定時間。
sync-smtp-mb = { $megabytes } MB
sync-smtp-that-mailbox-doesnt-exist = 該信箱不存在
sync-smtp-that-domain-doesnt-exist-or-takes = 該網域不存在，或不接收郵件
sync-smtp-that-address-isnt-valid = 該地址無效
sync-smtp-that-person-has-moved-and-no = 該人已搬離，不再在那裡收信
sync-smtp-the-server-wont-send-from-this = 伺服器不會以此地址寄信
sync-smtp-that-domain-takes-no-mail-null = 該網域不接收郵件（null MX）
sync-smtp-that-mailbox-isnt-taking-mail-now = 該信箱目前不接收郵件
sync-smtp-that-mailbox-is-full = 該信箱已滿
sync-smtp-the-message-is-too-large = 郵件太大
sync-smtp-the-servers-storage-is-full = 伺服器的儲存空間已滿
sync-smtp-the-recipients-server-couldnt-be-reached = 無法連線到收件人的伺服器
sync-smtp-the-recipients-domain-couldnt-be-routed = 無法將郵件遞送到收件人的網域
sync-smtp-too-many-recipients-for-one-message = 一封郵件的收件人太多
sync-smtp-the-server-cant-take-this-messages = 伺服器無法接受這封郵件的格式
sync-smtp-the-server-refused-this-by-its = 伺服器依其政策拒絕了這項請求
sync-smtp-the-sign-in-wasnt-accepted = 登入未被接受
sync-smtp-this-account-is-disabled = 此帳號已停用
sync-smtp-spf-says-this-server-may-not = SPF 指出這部伺服器不得代表此地址寄信
sync-smtp-the-message-failed-the-receiving-servers = 這封郵件未通過接收伺服器的寄件人檢查
sync-smtp-the-server-cant-keep-the-message = 伺服器無法讓郵件全程保持加密
sync-smtp-the-server-cant-take-this-now = 伺服器目前無法接受，之後可能可以
sync-smtp-the-outgoing-server-refused-ehlo = 寄件伺服器拒絕 EHLO：{ $explained }
sync-smtp-refused-the-sign-in-with = { $host } 拒絕以 { $name } 登入：{ $why }
sync-smtp-the-server-refused-the-message = 伺服器拒絕了這封郵件：{ $explained }
sync-smtp-the-server-couldnt-fetch-the-message = 伺服器無法取得要寄出的郵件：{ $explained }
sync-smtp-smtp-delivery-failed-your-draft-has = SMTP 寄送失敗。你的草稿已保留；請檢查伺服器和帳號設定。
sync-smtp-the-server-refused-to-send-from-2 = 伺服器拒絕以 { $from } 寄信：{ $explained }
sync-smtp-encrypted-mail-with-bcc-cant-be = 含有密件副本的加密郵件無法透過 { $service } 寄出，否則會洩漏誰收到密件副本。請分別寄給他們，或關閉加密。
sync-stream-mail-server-response-exceeds-the-32 = 郵件伺服器的回應超過 32 MB 的工作階段指令上限
sync-stream-compressed-imap-stream = 壓縮的 IMAP 串流：{ $error }
sync-stream-the-server-ended-compression = 伺服器結束了壓縮
sync-websocket-the-jmap-server-agreed-to-more = JMAP 伺服器同意了多個 WebSocket 擴充功能。
sync-websocket-the-jmap-server-turned-on-a = JMAP 伺服器開啟了未被要求的 WebSocket 擴充功能。
sync-websocket-the-jmap-server-asked-for-a = JMAP 伺服器要求的壓縮視窗比 Picacho 使用的小。
sync-websocket-the-jmap-server-agreed-to-websocket = JMAP 伺服器同意 WebSocket 壓縮，但使用了 Picacho 不認得的設定。
sync-websocket-the-jmap-server-agreed-to-websocket-2 = JMAP 伺服器同意 WebSocket 壓縮，但缺少被要求的內容。
sync-websocket-the-jmap-server-sent-a-websocket = JMAP 伺服器傳來無法解壓縮的 WebSocket 訊息。
sync-websocket-the-jmap-server-sent-too-large = JMAP 伺服器傳來的 WebSocket 訊息太大。
sync-websocket-the-websocket-address-isnt-valid = WebSocket 地址無效。
sync-websocket-the-websocket-address-doesnt-use-wss = WebSocket 地址未使用 wss://。
sync-websocket-the-websocket-address-has-no-host = WebSocket 地址沒有主機。
sync-websocket-tls-with-failed = 與 { $host } 的 TLS 連線失敗：{ $error }
sync-websocket-the-jmap-servers-websocket-address-isnt = JMAP 伺服器的 WebSocket 地址無效。
sync-websocket-the-jmap-server-no-longer-accepts = JMAP 伺服器已不再接受此登入。
sync-websocket-the-jmap-server-didnt-open-the = JMAP 伺服器沒有開啟 WebSocket：{ $reply }
sync-websocket-the-jmap-servers-websocket-answer-is = JMAP 伺服器的 WebSocket 回應太長。
sync-websocket-the-jmap-servers-answer-didnt-upgrade = JMAP 伺服器的回應沒有升級為 WebSocket。
sync-websocket-the-jmap-servers-websocket-answer-doesnt = JMAP 伺服器的 WebSocket 回應與請求不符。
sync-websocket-the-jmap-server-didnt-agree-to = JMAP 伺服器不同意透過 WebSocket 使用 JMAP。
sync-websocket-the-jmap-server-sent-a-websocket-2 = JMAP 伺服器傳來設定了保留位元的 WebSocket 框架。
sync-websocket-the-jmap-server-sent-a-masked = JMAP 伺服器傳來經過遮罩的 WebSocket 框架。
sync-websocket-the-jmap-server-sent-an-invalid = JMAP 伺服器傳來無效的 WebSocket 控制框架。
sync-websocket-the-jmap-server-sent-a-websocket-3 = JMAP 伺服器傳來沒有對應訊息的 WebSocket 接續框架。
sync-websocket-the-jmap-server-started-a-websocket = JMAP 伺服器在一則 WebSocket 訊息中開始了另一則。
sync-websocket-the-jmap-server-sent-a-binary = JMAP 伺服器傳來二進位的 WebSocket 訊息。
sync-websocket-the-jmap-server-sent-text-that = JMAP 伺服器傳來不是 UTF-8 的文字。
sync-websocket-the-jmap-server-sent-an-unknown = JMAP 伺服器傳來未知的 WebSocket 框架。
sync-wire-mail-server-response-exceeds-the-32 = 郵件伺服器的回應超過 32 MB 的工作階段指令上限
sync-wire-mail-server-command-timed-out = 郵件伺服器指令逾時
sync-rest-it-no-longer-exists-at-the = 它在伺服器上已不存在。
sync-rest-your-sign-in-expired-reconnect-the = 你的登入已過期。請在「設定」中重新連接帳號。
sync-rest-the-server-pointed-elsewhere = { $service } 指向了其他地方；請求未送出。
sync-rest-couldnt-reach = 無法連線到 { $service }。請檢查你的網路連線。
sync-rest-didnt-accept-the-sign-in = { $service } 不接受此登入：{ $message }
sync-rest-is-limiting-requests = { $service } 正在限制請求（{ $status }）；Picacho 稍後會再試。
sync-rest-answered = { $service } 回應 { $status }：{ $message }
sync-rest-the-answer-was-too-large = 伺服器的回應太大。
sync-gmail-gmail-left-a-request-unanswered = Gmail 有部分請求沒有回應。請再試一次。
sync-gmail-gmail-sent-no-source = Gmail 沒有傳送郵件的原始內容。
sync-gmail-gmail-answered-a-batch-in-a = Gmail 以 Picacho 無法讀取的格式回應。
sync-graph-signed-or-encrypted-mail-this-large = 這麼大的已簽署或加密郵件無法完整透過 Microsoft 365 寄出：請關閉格式（之後會以內嵌 PGP 寄出）、分開寄送檔案，或關閉簽署和加密。
sync-graph-microsoft-gave-nowhere-to-upload = Microsoft 365 沒有提供上傳附件的位置。
sync-graph-the-message-is-too-large-to = 這封郵件太大，無法一次完整儲存到 Microsoft 365。
sync-ews-couldnt-reach-the-exchange-server = 無法連線到位於 { $url } 的 Exchange 伺服器。請檢查你的網路連線。
sync-ews-exchange-didnt-accept-the-sign-in = Exchange 不接受此登入。請檢查使用者名稱（DOMAIN\name 或 name@domain）和密碼。
sync-ews-this-server-accepts-only-basic-sign-in = 這部 Exchange 伺服器只接受基本登入，這會直接傳送你的密碼，而不是密碼的證明。如果你信任此伺服器，請開啟「允許基本登入」後再試一次。
sync-ews-basic-sign-in-is-only-sent-over-https = 基本登入會直接傳送你的密碼，因此 Picacho 只會透過 HTTPS 用於帳號自己的 Exchange 伺服器。
sync-ews-exchange-wont-hold-the-stream-open = Exchange（或途中的某個環節）一直立刻結束等待新郵件；因此改為每半分鐘檢查一次收件匣。
sync-ews-exchange-answered = Exchange 回應 { $status }：{ $message }
sync-activesync-folders-changed = 伺服器上的資料夾已變更。請再試一次。
sync-activesync-device-not-allowed = Exchange 不允許 Picacho 同步此信箱。你的組織可能需要允許此裝置。
sync-activesync-wipe-requested = 你的組織要求清除此裝置。Picacho 沒有這麼做，並已停止同步此帳號。
sync-activesync-policy-refused = 你的組織要求裝置密碼或加密，而 Picacho 不會強制執行。
# $status: a number the server answered with
sync-activesync-answered = Exchange ActiveSync 回應狀態 { $status }。
sync-activesync-not-offered = 此伺服器不提供 Exchange ActiveSync。
sync-feed-isnt-a-calendar-address = { $url } 不是行事曆的地址：行事曆地址以 webcal://、https:// 或 http:// 開頭。
sync-feed-couldnt-reach = 無法連線到 { $host }
sync-feed-answered = { $host } 回應 { $status }
sync-feed-is-too-large = { $host } 上的行事曆太大，無法訂閱。
sync-feed-isnt-a-calendar = { $host } 傳來的內容不是行事曆。
sync-feed-proton-booking-page = 這是 Proton 行事曆的預約頁面，用於在瀏覽器中預約時間，而不是可訂閱的行事曆。Proton 行事曆的公開連結以 calendar.ics 結尾。
sync-google-youre-not-a-guest-of-this-event = Google 沒有將你列為此活動的來賓。
sync-google-photo-too-large = 這位聯絡人的相片太大，無法傳送給 Google。請使用較小的相片。
sync-google-photo-unreadable = 這位聯絡人的相片不是 Picacho 能讀取的圖片，因此不會傳送給 Google。
sync-proton-pim-proton-answered = Proton 回應 { $status }（代碼 { $code }）：{ $message }
sync-proton-pim-this-contact-couldnt-be-read-whole = 這位 Proton 聯絡人有一部分無法在這裡讀取或驗證，因此不會在這裡變更：儲存會遺失那一部分。請在 Proton Mail 中編輯。
sync-proton-pim-proton-didnt-take-the-contact = Proton 沒有接受該聯絡人：{ $message }
sync-proton-pim-proton-didnt-take-the-event = Proton 沒有接受該活動：{ $message }
sync-proton-pim-this-calendars-keys-couldnt-be = 無法解鎖此行事曆的金鑰。
sync-proton-pim-this-proton-calendar-is-read-only = 這個 Proton 行事曆是唯讀的。
sync-proton-pim-proton-didnt-delete-the-contact = Proton 沒有刪除該聯絡人。
sync-proton-calendar-not-a-proton-id = Proton 回應了 Picacho 不接受的識別碼。
sync-proton-calendar-name-too-long = Proton 行事曆的名稱最多 { $most } 個字元。
sync-proton-calendar-no-address-for-a-calendar = 這個 Proton 帳號沒有可擁有行事曆的地址。
sync-proton-calendar-not-an-address = Proton 不接受 { $email } 作為來賓的地址。
sync-proton-calendar-too-many-guests = Proton 行事曆的活動最多有 { $most } 位來賓。
sync-proton-calendar-uid-unusable = 這個活動的識別碼無法保存在 Proton 行事曆中。
sync-proton-calendar-not-an-answer = Proton 行事曆接受「接受」、「可能」和「拒絕」作為回覆。
sync-proton-calendar-not-a-guest = Proton 行事曆沒有將你列為此活動的來賓。
sync-proton-aliases-this-sign-in-has-no-pass-access = Proton 沒有讓 Picacho 的登入存取 Proton Pass（Proton 保存別名的地方）（缺少：{ $missing }）。
sync-proton-aliases-pass-has-an-extra-password = Proton 拒絕此工作階段使用 Proton Pass（代碼 9108）：它需要帳號的 Pass 額外密碼（請在「設定 → 轉寄」中隨 Proton 帳號輸入），若沒有，則需要 Proton 允許其存取 Pass 的註冊。
sync-proton-aliases-the-pass-extra-password-is-wrong = Proton 不接受 Proton Pass 的額外密碼。
sync-proton-aliases-pass-is-locked = 此工作階段的 Proton Pass 已以 PIN 鎖定。請在 Proton Pass 中解鎖，然後再試一次。
sync-proton-aliases-this-registration-has-no-pass-access = Proton 沒有讓 Picacho 用於 Proton Pass 的工作階段（{ $app }）存取 Pass，而帳號也沒有可取得存取權的 Pass 額外密碼。其權限範圍：{ $scopes }。
sync-proton-aliases-sign-in-to-proton-pass = 請登入 Proton Pass 以管理這些別名。
sync-proton-aliases-proton-ended-the-pass-session = Proton 已結束 Proton Pass 工作階段。請重新登入 Proton Pass 以管理這些別名。
sync-proton-aliases-addresses-dont-have-that = { $email } 是帳號自己的 Proton 地址之一，沒有這項功能；只有 Proton Pass 的別名才有。
sync-proton-aliases-proton-doesnt-let-this-account-delete-addresses = Proton 不允許此帳號刪除地址。請改為將它關閉。
sync-proton-aliases-not-a-proton-alias = { $email } 不是此 Proton 帳號的別名。
sync-proton-aliases-not-a-proton-contact = 該聯絡人不是 Proton 別名的聯絡人。
sync-proton-aliases-not-a-proton-mailbox = 這不是 Proton 的別名信箱之一。
sync-proton-aliases-a-pass-key-wouldnt-open = 無法用此帳號的金鑰開啟 Proton Pass 金鑰。
sync-proton-aliases-proton-wont-make-more-aliases = Proton 在此方案上不會再建立更多別名。
sync-proton-aliases-proton-no-longer-offers-that-domain = Proton 已不再提供該網域。請選擇其他網域。
sync-proton-aliases-proton-has-no-mailbox-to-forward = Proton 沒有可轉寄別名的信箱。
sync-proton-aliases-the-new-alias-was-made-but = 新別名已建立，但無法讀取 Proton 的回應。請重新整理以查看。
sync-proton-aliases-proton-didnt-give-a-reverse-alias = Proton 沒有提供寫信給 { $contact } 的地址。
sync-sieve-smaller-than-kb = 小於（KB）
sync-sieve-has-attachments = 有附件
sync-dav-the-server-didnt-add-it = 伺服器沒有新增它。
sync-dav-the-server-didnt-say-where-it = 伺服器沒有說明它把它放在哪裡。
sync-dav-that-name-cant-be-used = 該名稱無法使用。
sync-dav-the-server-didnt-change-the-binding = 伺服器沒有移動或連結它。
sync-dav-that-would-put-a-collection-inside = 這樣會把集合放進它自己裡面。
sync-dav-something-already-has-that-name = 那裡已有東西使用該名稱。
sync-dav-acl-that-conflicts-with-access-the = 這與伺服器固定保留的存取權限衝突。
sync-dav-acl-the-server-only-takes-simpler = 伺服器只接受比這更簡單的共用方式。
sync-dav-acl-the-server-doesnt-offer-that = 伺服器不提供這種存取權限。
sync-dav-acl-the-server-doesnt-know-that = 伺服器不認識該人。
sync-dav-acl-the-server-requires-an-entry = 伺服器要求保留一項它自己的存取權限。
sync-dav-acl-the-server-didnt-change-who = 伺服器沒有變更誰有存取權限。
sync-jcal-the-data-is-malformed = 行事曆或聯絡人資料格式不正確。
sync-tzdist-the-answer-is-too-large = 時區服務的回應太大。
sync-tzdist-the-address-isnt-valid = 時區服務的地址無效。
sync-tzdist-the-address-must-start-with-https = 時區服務的地址必須以 https:// 開頭。
sync-tzdist-the-service-pointed-elsewhere = 時區服務指向了另一個網站。
sync-tzdist-couldnt-reach-the-time-zone-service = 無法連線到時區服務。
sync-tzdist-the-service-doesnt-have-that-zone = 時區服務沒有該時區。
sync-tzdist-the-service-answered = 時區服務回應 { $status }。
sync-tzdist-the-services-answer-couldnt-be-read = 無法讀取時區服務的回應。
sync-tzdist-the-service-doesnt-offer-time-zones = 時區服務不提供時區。
sync-caldav-share-type-a-name-or-address = 請輸入名稱或地址。
sync-caldav-share-the-server-didnt-keep-your-hours = 行事曆伺服器沒有保存你的工作時間。
sync-ical-participants = 參與者
sync-ical-places = 地點
sync-ical-resources = 資源
sync-ical-links = 連結
sync-ical-about = 關於
sync-ical-in-the-calendar = { $calendar ->
    [hebrew] 依希伯來曆
    [chinese] 依農曆
    [dangi] 依韓國曆
    [ethiopic] 依衣索比亞曆
    [ethioaa] 依衣索比亞曆
    [coptic] 依科普特曆
    [persian] 依波斯曆
    [indian] 依印度國曆
    [buddhist] 依佛曆
    [japanese] 依日本曆
    [roc] 依民國曆
    [julian] 依儒略曆
    [islamic] 依伊斯蘭曆
    [islamic-civil] 依伊斯蘭曆
    [islamic-tbla] 依伊斯蘭曆
    [islamic-rgsa] 依伊斯蘭曆
    [islamic-umalqura] 依伊斯蘭曆（烏姆庫拉）
   *[other] 依 { $calendar } 曆
}
sync-caldav-this-calendar-cant-repeat-events-in = 此行事曆無法依{ $calendar }曆重複活動。
sync-webpush-the-push-message-is-malformed = 伺服器傳來的推播訊息格式不正確。
sync-webpush-the-push-message-couldnt-be-decrypted = 無法解密伺服器傳來的推播訊息。
sync-jmap-push-the-push-address-isnt-valid = 推播地址不是有效的 https:// 地址。
sync-jmap-push-the-server-refused-the-subscription = JMAP 伺服器拒絕了推播訂閱：{ $reason }
sync-imap-extra-that-filter-name-cant-be-used = 該名稱無法使用。
sync-imap-extra-the-server-didnt-sign-out = IMAP 伺服器沒有登出。
sync-imap-extra-the-server-wont-run-scripts-for = 伺服器不會對此資料夾執行篩選器。
sync-imap-this-accounts-mail-is-on = 這個帳號的郵件在 { $host } 上。請將收信伺服器改為它。
sync-imap-that-folder-is-kept-on-another = 該資料夾保存在另一部伺服器上。
sync-smtp-thats-not-a-domain-name = 這不是網域名稱。
sync-smtp-the-server-cant-start-delivering-queued = 無法要求 { $host } 投遞等待中的郵件（沒有 ETRN）。
sync-smtp-the-server-refused-to-deliver-queued = 伺服器拒絕投遞等待中的郵件：{ $explained }
sync-smtp-odmr-doesnt-relay-mail-on-demand = { $host } 不提供依需求轉送郵件（沒有 ATRN）。
sync-smtp-odmr-the-relay-refused = 轉送伺服器拒絕交出郵件：{ $explained }
sync-smtp-odmr-the-relay-closed-the-connection = 轉送伺服器已關閉連線。
sync-smtp-odmr-a-relayed-message-is-too-large = 轉送的郵件太大。
sync-smtp-odmr-the-relay-sent-too-many-messages = 轉送伺服器一次傳來太多郵件。
sync-ical-related-to = 相關項目
sync-ical-related = { $kind } { $target }
sync-ical-related-with-gap = { $kind } { $target }（{ $minutes } 分鐘）
sync-ical-groups = 群組
sync-ical-data = 資料
sync-smtp-mtqp-not-a-tracking-server = 伺服器沒有以郵件追蹤伺服器的身分回應。
sync-smtp-mtqp-the-server-closed-the-connection = 追蹤伺服器已關閉連線。
sync-smtp-mtqp-the-answer-is-too-long = 追蹤伺服器的回應太長。
sync-smtp-mtqp-refused = { $host } 拒絕追蹤郵件：{ $explained }
sync-smtp-mtqp-wouldnt-say = { $host } 不願說明郵件的後續狀況：{ $explained }
sync-smtp-mtqp-data-before-encryption = { $host } 在加密開始前就傳送了資料。
sync-smtp-mtqp-couldnt-find = 找不到追蹤伺服器 { $host }。
sync-smtp-mtqp-couldnt-connect = 無法連線到追蹤伺服器 { $host }：{ $error }
sync-smtp-mtqp-not-tracked = 這封郵件寄出時沒有啟用追蹤。
sync-ldap-the-directory-sent-an-answer = 目錄傳來無法讀取的回應。
sync-ldap-an-answer-from-the-directory-was-too-large = 目錄的回應太大，無法讀取。
sync-ldap-isnt-a-search-filter = 「{ $filter }」不是搜尋篩選條件，正確的例如 (objectClass=person)。
sync-ldap-isnt-an-ldap-address = 「{ $url }」不是目錄地址，正確的例如 ldaps://ldap.example.com/dc=example,dc=com。
sync-ldap-the-address-asks-for-an-extension = 目錄地址要求使用擴充功能 { $name }，Picacho 不支援。
sync-ldap-the-directory-didnt-accept-the-user = 目錄不接受該使用者名稱或密碼。
sync-ldap-the-directory-wants-a-stronger-sign = 目錄要求比此連線上的密碼更強的登入方式。
sync-ldap-the-directory-has-no-entry = 目錄中沒有項目 { $base }。請檢查其地址中的基底 DN。
sync-ldap-the-directory-doesnt-let-this-user = 目錄不允許此使用者讀取其中的人員。
sync-ldap-the-directory-sent-picacho-to-another = 目錄將 Picacho 轉介到另一部伺服器（{ $to }）。請改用該伺服器的地址。
sync-ldap-the-directory-is-busy-or-unavailable = 目錄忙碌中或無法使用：{ $message }
sync-ldap-the-directory-answered = 目錄回應錯誤 { $code }：{ $message }
sync-ldap-the-directory-closed-the-connection = 目錄已關閉連線。{ $message }
sync-ldap-couldnt-connect-securely-to-the-directory = 無法安全地連線到目錄：{ $error }
sync-ldap-a-client-certificate-needs-tls = 使用用戶端憑證登入需要加密連線：ldaps:// 地址，或提供 StartTLS 的目錄。
sync-ldap-the-directory-doesnt-offer-starttls = 目錄不提供 StartTLS，因此其連線無法加密。若有 ldaps:// 地址，請使用它。{ $message }
sync-ldap-sign-in-with-both-a-user-and = 請同時提供使用者（DN，或 Active Directory 的 user@domain）和密碼，或兩者都不填，以不登入的方式讀取目錄。
sync-ldap-the-directory-didnt-say-where-its = 目錄沒有說明其人員在哪裡。請在其地址中加入基底 DN，例如 ldaps://ldap.example.com/dc=example,dc=com。
sync-ldap-type-part-of-a-name-or-address = 請輸入名稱或地址的一部分，以搜尋目錄。
sync-ldap-no-directory-server-was-found = 找不到目錄伺服器。
sync-ldap-name-the-directorys-server-or-its = 請指定目錄的伺服器（ldaps://ldap.example.com），或提供含其網域的基底 DN（ldap:///dc=example,dc=com），或以 user@domain 登入以便找到它。
sync-ldap-the-current-password-is-wrong = 目前的密碼不正確。
sync-ldap-the-directory-refused-the-new-password = { $said ->
        [nothing] 目錄拒絕了新密碼。
       *[why] 目錄拒絕了新密碼： { $message }
    }
sync-ldap-the-directory-doesnt-let-you-change = 目錄不允許你變更此密碼。
sync-ldap-changing-the-password-needs-encryption = 只能透過加密連線變更密碼。
sync-ldap-the-directory-doesnt-change-passwords = 目錄不提供變更密碼的功能。
sync-ldap-the-directory-didnt-say-whether-the-password = 目錄沒有說明密碼是否已變更。如果舊密碼不能用了，請使用新密碼。
sync-ldap-write-a-new-password = 請輸入新密碼。
sync-google-share-not-someone-to-share-with = 這不是可以共用的對象：請輸入對方的地址。
sync-google-share-its-yours-already = 這已經是你的了；請與其他人共用。
sync-google-share-anyone = 任何人（公開）
sync-google-share-everyone-at = { $domain } 的所有人
sync-google-share-contacts-arent-delegated = Google 不允許此帳號委派其聯絡人：Google Workspace 只允許其管理員許可的帳號這樣做，其他 Google 帳號則不行。
sync-graph-share-exchange-doesnt-allow-that-access = Exchange 不允許他們有該存取權限。
sync-graph-share-your-organization = 你的組織
sync-graph-share-its-yours-already = 這已經是你的了；請與其他人共用。
sync-graph-share-not-an-address = 請輸入要共用對象的地址。
sync-ews-share-only-calendars-have-free-busy = 只有行事曆可以共用為空閒/忙碌；請共用為讀取，或讀取和寫入。
sync-ews-share-no-such-folder = Exchange 找不到該資料夾。
sync-ews-share-this-folder-isnt-shared = 這裡只能共用行事曆和聯絡人資料夾。
sync-ews-share-too-many-entries = 這個資料夾已與超過 { $most } 個人和群組共用；請在 Outlook 中變更其共用設定。
sync-ews-share-an-entry-names-no-one = Exchange 列出了與此資料夾共用的某個對象，卻沒有說明是誰，因此不會在這裡變更其共用設定；請在 Outlook 中變更。
sync-ews-share-everyone-in-your-organization = 你組織中的所有人
sync-ews-share-people-outside-your-organization = 你組織以外的人
sync-ews-share-its-yours-already = 這已經是你的了；請與其他人共用。
sync-ews-share-not-an-address = 請輸入要共用對象的地址。
sync-oauth-dropbox-port-busy = 另一個應用程式正在使用連接埠 { $port }，而 Dropbox 會將登入結果傳回這裡。請關閉它後再試一次。
sync-oauth-dropbox-not-registered = 這個版本的 Picacho 沒有 Dropbox 應用程式金鑰（設定 → 開發人員 → 設定檔中的 PICACHO_DROPBOX_APP_KEY）。
sync-proton-drive-no-access = Proton 沒有讓 Picacho 登入所用的工作階段（{ $app }）存取 Proton Drive。其權限範圍：{ $scopes }。

# src/sync/fido_secret.rs: security keys' hmac-secret.

fido-secret-this-security-key-isnt-set-up = 此安全金鑰未為此設定。請使用其他金鑰，或在「設定 → 隱私」中設定此金鑰。

fido-secret-this-security-key-has-no-hmac-secret = 此安全金鑰無法為 Picacho 保存機密（缺少 FIDO2 的 hmac-secret 擴充功能）。大多數 FIDO2 金鑰都有；較舊的僅支援 U2F 的金鑰沒有。

fido-secret-this-security-key-no-longer-verifies = 此安全金鑰設定時使用了 PIN，但現在沒有 PIN（是否已重設？）。請重新為它設定 PIN，或使用其他金鑰。

fido-secret-the-security-key-didnt-answer = 安全金鑰沒有回應。請再試一次。

sync-smtp-the-plus-address-tag-isnt-valid = 「{ $tag }」不能作為加號地址標籤：請使用字母、數字、「-」、「_」或「.」，最多 40 個，且地址本身不含「+」。

sync-dav-server-collections-made-elsewhere = 行事曆、任務清單、筆記本和通訊錄需在 Picacho 或其帳號中建立。
sync-dav-server-collections-deleted-elsewhere = 行事曆、任務清單、筆記本和通訊錄需在 Picacho 或其帳號中刪除。
sync-dav-server-read-only = 此集合對此 App 為唯讀。
sync-dav-server-utf8 = 項目須以 UTF-8 文字傳送。
sync-dav-server-wrong-kind = 這不是此集合類型的項目。
sync-dav-server-report-of-collection = 報告須向行事曆或通訊錄要求。
sync-dav-server-report-not-offered = 不提供該報告。
sync-dav-server-this-device-only = 只有這部裝置上的 App 可以連線。
sync-dav-server-no-web-pages = 網頁不能連線。
sync-dav-server-sign-in = 請使用 Picacho 為此 App 提供的使用者名稱和 App 密碼登入。
sync-dav-server-too-large = 太大，無法接收。
sync-dav-server-wrong-password = 這不是 Picacho 提供的 App 密碼，或已被撤銷。
sync-dav-server-not-answered = 無法回應此要求。

sync-tuta-tuta-ended-this-session-sign-in = Tuta 已結束此工作階段。請重新登入。
sync-tuta-couldnt-reach-tuta = 無法連線至 Tuta：{ $why }
sync-tuta-tuta-doesnt-accept-this-version = Tuta 不接受此版本的 Picacho。請更新 Picacho。
sync-tuta-tuta-says-this-account-cant = Tuta 表示此帳號目前無法使用。
sync-tuta-tuta-didnt-accept-that-email = Tuta 不接受該電子郵件地址與密碼。
sync-tuta-this-sign-in-has-ended = 此登入已結束。請重新開始。
sync-tuta-enter-the-code-from-your = 輸入驗證器 App 中的代碼。
sync-tuta-tuta-didnt-accept-that-code = Tuta 不接受該代碼。請輸入目前的代碼。
sync-tuta-this-tuta-account-has-no = 此 Tuta 帳號沒有信箱。
sync-tuta-that-folder-no-longer-exists = 該資料夾在 Tuta 上已不存在。
sync-tuta-that-attachment-is-no-longer = 該附件在 Tuta 上已不存在。
sync-tuta-the-message-couldnt-be-read = 無法讀取該郵件。
sync-tuta-isnt-one-of-this-tuta = { $from } 不是此 Tuta 帳號的地址。
sync-tuta-these-addresses-dont-exist = 以下地址不存在：{ $addresses }
sync-tuta-this-message-is-no-longer = 此郵件在 Tuta 上已不存在。

sync-proton-unavailable = 此 Picacho 副本沒有 Proton 應用程式註冊，因此 Proton Mail 只能透過 Proton Mail Bridge 連線。可在「設定 → 開發者」中新增。
sync-tuta-unavailable = 此 Picacho 副本沒有 Tuta 用戶端版本，因此無法新增 Tuta Mail。可在「設定 → 開發者」中設定。

sync-tuta-the-contact-couldnt-be-read = 無法讀取該聯絡人。
sync-tuta-that-calendar-no-longer-exists = 該行事曆在 Tuta 上已不存在。
sync-tuta-the-event-couldnt-be-read = 無法讀取該活動。

sync-tuta-only-shares-with-tuta-users = { $address } 不是 Tuta 地址。Tuta 只與 Tuta 使用者共用行事曆。

sync-fido-use-a-security-key-here = 請在這裡使用安全金鑰。

sync-ical-travel-time = 路程時間

sync-ical-travel-minutes = { $minutes } 分鐘

sync-ical-location-reminders = 地點提醒

sync-ical-on-arriving = 抵達 { $places } 時

sync-ical-on-leaving = 離開 { $places } 時

sync-ical-on-connecting = 連接到車輛時

sync-ical-on-disconnecting = 離開車輛時

sync-ical-reminder = 提醒

sync-ical-formatted-notes = 有格式的備註

sync-ical-not-a-description = 該地址沒有可顯示的說明。

sync-imap-preauth-before-starttls = IMAP 伺服器略過了 STARTTLS（PREAUTH），因此 Picacho 關閉了未加密的連線

sync-imap-context-no-result = IMAP 伺服器沒有回傳其持續更新的搜尋的結果

sync-imap-context-invalid-update = 無效的 IMAP 搜尋更新

sync-jmap-this-server-cant-sort-mail-so = 此伺服器無法依此方式排序郵件。

sync-jmap-this-folder-is-no-longer-on = 此資料夾已不在伺服器上。

sync-jmap-this-jmap-server-doesnt-share-folders = 此 JMAP 伺服器不共用資料夾：它沒有通訊錄。

sync-jmap-the-server-didnt-share-the-folder = 伺服器未共用該資料夾：{ $error }

sync-jmap-this-jmap-server-takes-no-uploads = 此 JMAP 伺服器不接受上傳。

sync-jmap-this-jmap-server-offers-no-downloads = 此 JMAP 伺服器不提供下載。

sync-jmap-this-jmap-server-keeps-no-files = 此 JMAP 伺服器不保存檔案。

sync-jmap-the-server-didnt-keep-the-file = 伺服器未保存該檔案：{ $error }

sync-jmap-the-server-has-no-place-for-files = 伺服器上沒有 Picacho 可以存放檔案的資料夾。

sync-jmap-the-file-is-too-large-to-attach = 檔案太大，無法附加。

sync-jmap-this-jmap-server-doesnt-snooze = 此 JMAP 伺服器自身不支援延後郵件。

sync-jmap-the-server-didnt-snooze = 伺服器未延後該郵件：{ $error }

sync-jmap-it-changed-on-the-server-meanwhile = 它在此期間已在伺服器上變更。請重新查看後再試一次。

sync-jscal-task-lists-have-no-free-busy = 工作清單以唯讀或讀寫方式共用；空閒/忙碌是行事曆才有的選項。

sync-jscal-enter-an-email-address = 請輸入電子郵件地址。

sync-jscal-the-server-didnt-add-the-invitation-address = 伺服器未新增該地址：{ $error }

sync-jscal-the-server-didnt-change-the-invitation-address = 伺服器未變更該地址：{ $error }

sync-jscal-the-server-didnt-remove-the-invitation-address = 伺服器未移除該地址：{ $error }

sync-jscal-a-shared-calendar-cant-be-the-default = 與你共用的行事曆不能成為你在伺服器上的預設行事曆。

sync-jscal-the-server-didnt-keep-the-default = 伺服器未保留該預設設定：{ $error }

sync-oauth-dav-the-servers-sign-in-settings-must-be-https = 伺服器的登入設定必須透過 https 讀取。

sync-oauth-dav-the-servers-sign-in-settings-are-for-another = 伺服器的登入設定屬於另一台伺服器。

sync-oauth-dav-the-server-doesnt-take-tokens-picacho-sends = 伺服器不接受 Picacho 傳送的登入權杖的形式。

sync-oauth-dav-doesnt-offer-browser-sign-in = { $host } 不支援透過瀏覽器登入。請改用密碼。

sync-oauth-dav-doesnt-let-apps-register = 伺服器的登入服務不允許應用程式註冊。請輸入其管理員為 Picacho 提供的用戶端 ID，或使用密碼。

sync-oauth-dav-sign-in-to-the-server-again = 你的登入已過期。請重新登入伺服器。

sync-proton-kt-data-old = 此版本的 Key Transparency 資料來自 { $date }，太舊，無法用於核對。請更新 Picacho。

sync-proton-kt-recipient-failed = { $count ->
    [one] 未寄出：Key Transparency 無法驗證 Proton 給出的 { $address } 的金鑰（{ $why }）。
   *[other] 未寄出：Key Transparency 無法驗證 Proton 給出的 { $address } 等另外 { $count } 位收件者的金鑰（{ $why }）。
}

sync-proton-pin-mismatch = { $host } 回應的憑證不是 Proton 的，因此 Picacho 未連線。此網路上可能有裝置在讀取你的連線。（{ $why }）

sync-sasl-no-sign-in-can-act-as = { $host } 沒有可以代為 { $name } 操作的登入方式。

sync-proton-calendar-not-a-repeat = 此活動在該時間不會重複。

sync-proton-share-not-an-address = { $address } 不是電子郵件地址。

sync-proton-share-purpose-too-long = 標籤最多 { $most } 個字元。

sync-proton-share-only-your-own = 只有你自己的 Proton 行事曆可以共用或建立連結。

sync-proton-share-not-with-yourself = 這是你自己的地址之一。

sync-proton-share-too-many = 一個 Proton 行事曆最多可與 { $most } 人共用。

sync-proton-share-not-a-proton-user = { $address } 不是 Proton 使用者。Proton 行事曆只能與 Proton 使用者共用。

sync-proton-share-too-many-links = 一個 Proton 行事曆最多可有 { $most } 個連結。

sync-proton-share-invitation-gone = 這個邀請已不存在。

sync-proton-share-not-your-address = 這個行事曆共用給了不屬於此帳號的地址。

sync-proton-share-not-verified = 邀請的簽章與為 { $from } 固定的金鑰不符，因此未接受。

sync-proton-meet-not-made = Proton Meet 未建立會議。

sync-proton-busy-bad-range = 所查詢的時間段在開始之前就結束了。

sync-proton-group-needs-a-name = 請為群組命名。

sync-proton-group-name-too-long = 群組名稱最多 { $most } 個字元。

sync-proton-group-not-a-contact = Proton 將群組與聯絡人分開保存。請為該群組新增一個聯絡人。

sync-proton-group-gone = Proton 上已沒有此群組。請重新讀取你的聯絡人。

sync-proton-group-exists = 已有名為 { $name } 的群組。

sync-proton-group-only-proton-contacts = Proton 群組中只能包含你的 Proton 聯絡人。

sync-proton-group-not-changed = Proton 未變更該群組：{ $message }

sync-ical-numbered-month = { $leap ->
    [yes] 閏 { $month } 月
   *[no] { $month } 月
}

sync-ical-skip = { $skip ->
    [backward] （日期不存在時提前）
   *[forward] （日期不存在時順延）
}

sync-dav-server-not-kept = 此處不保存屬性。

sync-dav-server-gone = 該項目已不存在。

sync-dav-server-not-bound = 此處不能把項目放入多個集合。

sync-dav-server-sharing-off = 應用程式不能共用集合。請在 Picacho 的設定中開啟。

sync-dav-server-no-free-busy = 此處不回應空閒和忙碌時間的查詢。

sync-dav-server-no-attachments = 此處不為項目保存檔案。

sync-dav-server-items-only = 只有項目可以複製、移動和綁定。行事曆和通訊錄保持原位。

sync-tuta-no-security-key-picacho-can-use = 此帳號的安全金鑰都無法在這裡使用。請改為在另一台裝置上核准登入。

sync-tuta-tuta-didnt-accept-that-security-key = Tuta 不接受該安全金鑰。

sync-tuta-not-approved-in-time = 登入未在限定時間內獲准。請重試。

sync-tuta-the-sign-in-was-declined = 登入已被拒絕或已結束。請重新開始。

sync-tuta-shared-folder-fixed = 共用信箱自帶的資料夾無法重新命名或刪除。

sync-tuta-too-many-rules = Tuta 最多保留 { $most } 條收件匣規則。

sync-tuta-cant-leave-own-calendar = 這個行事曆是你自己的。請改為刪除它。

sync-tuta-list-not-an-address = { $address } 不是電子郵件地址。

sync-tuta-list-too-long = 一個聯絡人清單最多可包含 { $most } 個地址。

sync-tuta-list-name-it = 請為聯絡人清單命名。

sync-tuta-list-gone = 該聯絡人清單已不存在。

sync-tuta-list-read-only = 此聯絡人清單以唯讀方式與你共用。

sync-tuta-template-name-it = 請為其設定標題。

sync-tuta-template-too-long = 內容太長，無法儲存到 Tuta。

sync-tuta-template-tag = 快速鍵不能含空格，最多 64 個字元。

sync-tuta-template-language = 請使用 en 或 de 之類的語言代碼，每個只能用一次。

sync-tuta-template-write-it = 請先輸入文字。

sync-tuta-template-gone = 它在 Tuta 上已不存在。

sync-tuta-template-group-gone = 該範本群組已不存在。

sync-tuta-template-read-only = 此範本群組以唯讀方式與你共用。

sync-tuta-template-not-yours-to-share = 只有擁有者或其允許的人才能共用這個範本群組。

sync-proton-address-invalid = 這不是有效的地址。

sync-proton-already-sent = Proton 已寄出此郵件。

sync-proton-color-invalid = 請選擇類似 #3366ff 的顏色。

sync-proton-domain-invalid = 這不是有效的網域名稱。

sync-proton-eo-too-large = 這封設有密碼的郵件太大，無法在這裡開啟。

sync-proton-eo-unreadable = 無法讀取這封設有密碼的郵件。

sync-proton-expiration-too-soon = 請選擇至少 15 分鐘之後的到期時間。

sync-proton-hint-too-long = 密碼提示請少於 { $most } 個字元。

sync-proton-import-host-invalid = 這不是有效的伺服器名稱。

sync-proton-import-refused = Proton 沒有開始匯入。

sync-proton-no-such-recipient = { $address } 不存在。

sync-proton-password-too-short = 請使用至少 { $least } 個字元的密碼。

sync-proton-reply-too-long = 自動回覆太長。

sync-proton-schedule-in-the-past = 請選擇未來的時間。

sync-proton-signature-too-long = 簽名太長。

sync-proton-undo-too-late = 已來不及復原：郵件已寄出。

sync-proton-wrong-password = 密碼錯誤。

sync-proton-eo-reply-empty = 請先撰寫回覆。

sync-proton-eo-reply-too-long = 回覆太長。

sync-proton-eo-too-many-replies = Proton 不再接受對這封郵件的回覆。

sync-proton-sieve-problem = 第 { $line } 行，第 { $column } 欄：{ $message }

sync-proton-security-needs-password = Proton 需要你的密碼才能執行此操作。請在密碼欄中輸入後重試。

sync-proton-security-wrong-password = Proton 不接受該密碼。

sync-proton-security-needs-code = Proton 需要驗證器應用程式中的驗證碼才能執行此操作。請在密碼旁輸入後重試。

sync-proton-security-no-such-level = 這不是登入記錄的設定項。

sync-proton-security-not-this-session = 這是 Picacho 自己的工作階段。移除該帳號即可結束它。

sync-proton-security-no-such-session = 該工作階段已不存在。

sync-proton-security-no-such-address = 該地址已不屬於此帳號。

sync-proton-security-key-not-usable = Picacho 無法使用該金鑰。請先在 Proton 設定中解鎖它。

sync-proton-security-compromised-not-primary = 標記為已洩露的金鑰不能作為主金鑰。

sync-proton-security-primary-stays = 主金鑰不能被標記或刪除。請先將另一個金鑰設為主金鑰。

sync-proton-security-not-a-private-key = 請貼上 ASCII 封裝格式的 OpenPGP 私密金鑰。

sync-proton-security-key-passphrase-wrong = 該通關密語無法解鎖此金鑰。

sync-proton-security-key-unreadable = 無法讀取該金鑰：{ $why }

sync-proton-security-encryption-fixed = Proton 不允許變更此地址的加密設定。

sync-proton-aliases-pass-has-no-pgp = Proton Pass 別名沒有 PGP 設定：其郵件以加密形式保存在你的 Proton 信箱中。

sync-proton-drive-no-such-item = 該項目已不在 Proton Drive 中。

sync-proton-drive-bad-name = 該名稱不能在 Proton Drive 中使用。

sync-proton-drive-not-a-file = 只能上傳檔案。

sync-proton-drive-download-failed = 下載失敗。

sync-proton-drive-damaged = 檔案在傳輸中損毀，因此未儲存。

sync-proton-pass-vault = 保險庫

sync-proton-pass-username = 使用者名稱

sync-proton-pass-email = 電子郵件

sync-proton-pass-password = 密碼

sync-proton-pass-passkeys = 密碼金鑰

sync-proton-pass-cardholder = 持卡人

sync-proton-pass-card-number = 卡號

sync-proton-pass-expires = 有效期限

sync-proton-pass-security-code = 安全碼

sync-proton-pass-pin = PIN

sync-proton-pass-full-name = 全名

sync-proton-pass-phone = 電話

sync-proton-pass-birthdate = 出生日期

sync-proton-pass-organization = 組織

sync-proton-pass-address = 地址

sync-proton-pass-postal-code = 郵遞區號

sync-proton-pass-city = 城市

sync-proton-pass-region = 州/省或地區

sync-proton-pass-country = 國家/地區

sync-proton-pass-company = 公司

sync-proton-pass-job-title = 職稱

sync-proton-pass-website = 網站

sync-proton-pass-social-security = 社會安全號碼

sync-proton-pass-passport = 護照號碼

sync-proton-pass-license = 駕照號碼

sync-proton-pass-public-key = 公開金鑰

sync-proton-pass-private-key = 私密金鑰

sync-proton-pass-network = 網路

sync-proton-pass-alias = 別名

sync-proton-pass-too-long = 太長，無法儲存。

sync-proton-pass-needs-title = 請設定標題。

sync-proton-pass-no-such-item = 該項目已不在 Proton Pass 中。

sync-proton-pass-change-in-pass = 請在 Proton Pass 中變更這類項目。

sync-tuta-bad-calendar-address = 這不是 Picacho 能讀取的行事曆地址。

sync-tuta-calendar-name-too-long = 請縮短行事曆的名稱。

sync-tuta-too-many-reminders = 一個行事曆最多保留 10 則預設提醒。

sync-tuta-not-a-domain = { $domain } 不是網域名稱。

sync-tuta-not-an-alias = { $local } 不能作為地址的開頭。請使用字母、數字、點、連字號和底線。

sync-tuta-alias-not-available = { $address } 無法使用。

sync-tuta-no-more-aliases = 你的 Tuta 方案沒有更多別名額度了。

sync-tuta-primary-stays = 主要地址無法關閉。

sync-tuta-name-too-long = 請使用更短的名稱。

sync-tuta-name-the-signature = 請為簽名命名。

sync-tuta-signature-too-long = 該簽名太長。

sync-tuta-choose-a-signature = 請選擇新郵件的簽名。

sync-tuta-bad-reminder = Tuta 以開始前的整數分鐘保存提醒。

sync-tuta-password-too-short = 請使用至少 { $least } 個字元的密碼。

sync-tuta-password-too-long = 該密碼太長。

sync-tuta-recipient-keys-changed = 未寄出任何內容。這些收件者的金鑰在你檢查後發生了變化：{ $addresses }

sync-tuta-message-too-large = 此郵件對 Tuta 來說太大。

sync-tuta-too-many-failed-sends = 傳送失敗次數過多。請稍後重試。

sync-tuta-no-passwords-from-shared = 共用信箱無法寄送設有密碼的郵件。請移除密碼，或改用你自己的地址寄送。

sync-tuta-too-late-to-take-back = 已來不及收回：Tuta 已寄出。

sync-tuta-wrong-external-password = Tuta 不接受該密碼。

sync-tuta-link-outdated = 此連結已過期。請開啟你收到的最新連結。

sync-tuta-not-a-protected-link = 這不是指向設有密碼的 Tuta 郵件的連結。

sync-tuta-reply-empty = 請先撰寫回覆。

sync-tuta-reply-too-long = 回覆太長。

sync-reply-too-many-files = 一封回覆最多附帶 { $most } 個檔案。

sync-reply-files-too-large = 一封回覆的檔案總共最多 { $most } MB。

sync-tuta-cant-reply-from-here = 無法從這封郵件所在的 Tuta 信箱回覆它。

sync-tuta-drive-none = 此 Tuta 帳號沒有 Tuta Drive。

sync-tuta-drive-unreadable = 無法解密 Tuta Drive 的資料夾。

sync-tuta-drive-link-gone = 那個檔案已不再從 Tuta Drive 分享。

sync-tuta-drive-link-password-empty = 請輸入連結的密碼。

sync-tuta-drive-link-password-invalid = 請使用更短的連結密碼，不要包含定位字元或換行。

sync-proton-kt-key-failed = Key Transparency 無法驗證 Proton 給出的 { $address } 的金鑰（{ $why }）。

sync-proton-drive-cant-move-there = 項目只能移到同一雲端硬碟中的其他資料夾。

sync-proton-pass-totp = 一次性驗證碼密鑰

sync-proton-pass-bad-date = 請按 YYYY-MM-DD 的格式輸入日期。

sync-proton-pass-bad-totp = 這既不是一次性驗證碼密鑰，也不是 otpauth:// 地址。

sync-proton-pass-file-too-large = 該檔案太大，無法在這裡下載。

sync-tuta-label-name = 請輸入不含「/」的標籤名稱。

sync-tuta-not-a-label = 這是資料夾，不是標籤。

sync-tuta-label-exists = 已有名為 { $name } 的標籤。

sync-tuta-other-mailbox = 資料夾只能在其所在信箱內移動。

sync-tuta-folder-holds-no-folders = 該資料夾不能包含其他資料夾。

sync-tuta-unsubscribe-link = 該取消訂閱連結不是安全的網頁連結。

sync-tuta-too-many-reported = 請一次檢舉較少的郵件。

sync-tuta-this-session = 那是 Picacho 自己的工作階段。移除該帳號即可結束它。

sync-tuta-wrong-password = 密碼錯誤。

sync-tuta-code-doesnt-match = 驗證碼不符。請檢查應用程式中的金鑰後重試。

sync-tuta-identity-key-not-made = Tuta 沒有保留新的身分金鑰。請重試。

sync-tuta-not-an-address = 請輸入一個電子郵件地址。

sync-tuta-fingerprint-changed = 你比對期間金鑰發生了變化。請重新查找。

sync-tuta-no-identity-key = Tuta 沒有 { $address } 的身分金鑰。

sync-caldav-journal-not-repeating = 此備註不會重複。

sync-dav-sharing-the-server-didnt-share-it = 伺服器未變更共用對象。

sync-dav-sharing-invitation-gone = 該邀請已不在伺服器上。

sync-dav-sharing-the-server-didnt-take-the-answer = 伺服器未接受你的回覆。

sync-dav-sharing-invited = { $name }（已邀請）

sync-dav-sharing-declined = { $name }（已拒絕）

sync-dav-sharing-unknown = { $name }（伺服器不認識）

sync-dav-sharing-free-busy-isnt-shared-here = 此伺服器共用行事曆的權限是讀取或變更，沒有僅限空閒/忙碌的選項。

sync-dav-push-the-push-couldnt-be-read = 無法讀取行事曆伺服器的推送。

sync-dav-push-the-server-didnt-subscribe = 伺服器未訂閱推送。

sync-caldav-proxy-the-server-has-no-delegates = 此行事曆伺服器沒有代理人功能。

sync-caldav-proxy-not-your-own-delegate = 你不能成為自己的代理人。

sync-caldav-proxy-the-server-didnt-change-it = 伺服器未變更你的代理人。

sync-dav-edit-that-collection-has-it-already = 它已在那裡。

sync-fido-the-key-made-an-odd-credential = 無法讀取金鑰的回應。請換一個金鑰。

sync-fido-the-key-made-a-credential-for-another-site = 金鑰回應的是另一個網站。

sync-fido-the-key-cant-make-the-kind-of = Tuta 需要 P-256 金鑰，但這個金鑰建立的是另一種類型。

sync-tuta-new-key-not-asked-for = Tuta 並未要求新金鑰。

sync-tuta-new-key-removed = 金鑰無法登入，因此未保留：{ $why }

sync-tuta-new-key-not-removed = 金鑰無法登入，也無法再次移除。請在「兩步驟登入」中移除它。{ $why }

sync-dav-out-of-time = 沒有足夠時間讀完伺服器。

sync-dns-address-invalid = 這不是 DNS over HTTPS 位址。

sync-dns-address-not-https = 位址必須以 https:// 開頭。

sync-dns-not-found = 找不到該名稱。

sync-dns-address-not-tls = 請輸入服務名稱（如 dns.example）或 tls:// 位址。

sync-dns-tls-address-invalid = 這不是 DNS over TLS 位址。

sync-dns-address-not-quic = 請輸入服務名稱（如 dns.example）或 quic:// 位址。

sync-dns-quic-address-invalid = 這不是 DNS over QUIC 位址。

sync-dns-quic-port-refused = DNS over QUIC 不能使用連接埠 53。

sync-dns-service-without-quic = 此服務不提供 DNS over QUIC。

sync-dns-encrypted-unavailable = 無法使用加密 DNS 服務。

sync-dns-encrypted-timed-out = 加密 DNS 服務未及時回應。
sync-dns-service-records-unavailable = 加密 DNS 服務無法查詢如何連線至 { $host }。

sync-oauth-signed-request-needs-key = 此登入只接受簽署的要求。請用應用程式的私密金鑰代替用戶端密碼。

sync-oauth-exchange-not-an-access-token = 登入伺服器沒有為此伺服器核發存取權杖。

sync-oauth-key-kind-unsupported = Picacho 支援 2048 位元以上的 RSA 金鑰，以及 P-256、Ed25519 和 Ed448 金鑰。

sync-oauth-key-alg-not-taken = 登入服務不接受 { $alg } 金鑰。請向管理員索取 RSA 或 P-256 金鑰。

sync-oauth-token-bound-to-another-certificate = 登入服務將其權杖綁定到另一個憑證。

sync-oauth-key-unreadable = 檔案中沒有 Picacho 能讀取的私密金鑰。不支援受密碼短語保護的金鑰。

sync-oauth-pushed-request-refused = 登入服務未接受登入要求。

sync-oauth-service-account-unreadable = 這不是服務帳戶金鑰檔案。

sync-oauth-service-account-google-only = 服務帳戶金鑰僅適用於 Google 帳戶。

sync-oauth-service-account-needs-address = 輸入服務帳戶代表的位址。

sync-oauth-device-unreadable = 登入服務傳送的代碼 Picacho 無法使用。

sync-oauth-device-expired = 代碼已過期，請重試。

sync-oauth-device-not-offered = 此帳戶無法在其他裝置上登入。

sync-oauth-step-up-sign-in-again = 伺服器要求更近期或更強的登入驗證。請重新登入。

sync-oauth-step-up-still-refused = 伺服器仍不接受此登入。請向其管理員詢問所需條件。

sync-oauth-step-up-unmet = 登入服務無法依伺服器的要求讓你登入。請聯絡你的管理員。

sync-sieve-this-server-cant-add-invitations = 這部伺服器無法透過篩選器將邀請加入行事曆。

sync-sieve-only-one-filter-can-add = 只能有一個篩選器將邀請加入行事曆。

sync-sieve-a-filter-that-refuses-mail = 篩選器無法同時拒收郵件並將邀請加入行事曆。

sync-sieve-enter-the-time-mail-comes-back = 請輸入郵件返回的時間，例如 08:00。

sync-sieve-this-server-cant-snooze = 此伺服器無法透過篩選器延後郵件。

sync-sieve-a-filter-cant-refuse-and-snooze = 一個篩選器不能既拒收郵件又延後。

sync-sieve-parse-snooze-takes-times = 「snooze」需要一個時間清單。
