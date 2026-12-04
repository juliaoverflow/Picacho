# Picacho in Traditional Chinese: a community translation of locales/en/later.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

later-snoozing-needs-mail-kept-on-the = 延後郵件需要將郵件保留在伺服器上（IMAP）。
later-snooze-until = 延後到
later-snoozed-messages-until = { $count ->
        [1] 已延後到 { $when }
       *[other] 已將 { $count } 封郵件延後到 { $when }
    }
later-couldnt-snooze = 無法延後：{ $e }
later-back-from-snooze = 延後結束：{ $subject }
later-snoozed-messages-are-back-in-the = { $count } 封已延後的郵件已回到收件匣
later-couldnt-bring-back-snoozed-mail = 無法帶回已延後的郵件：{ $e }
later-unsnooze = 取消延後
later-snooze-until-another-time = @延後到其他時間
later-snoozed-until-it-comes-back-to = 已延後到 { $when }。屆時會以未讀狀態回到收件匣。
later-searching-on-the-server = 正在伺服器上搜尋 { $mailbox_label }…
later-try-again = 再試一次
later-the-newest-of-matches-on-the = { $count ->
       *[other] 伺服器上共有 { $total } 筆符合項目，顯示最新的 { $newest } 筆
    }
later-no-matches-on-the-server = 伺服器上沒有符合的項目
later-matches-on-the-server = { $count ->
       *[other] 伺服器上有 { $shown } 筆符合項目
    }
later-show-local-matches = 顯示本機符合項目
later-only-mail-on-this-computer-is = 只會搜尋這部裝置上的郵件。
later-search-gmail = 搜尋 Gmail · ↩
later-search-the-server = 搜尋伺服器 · ↩
later-show-all-mail = 顯示所有郵件
later-searches-on-the-server-look-in-an-accounts-folders = 儲存在伺服器上的搜尋會在單一帳號的資料夾中尋找：請先開啟其中一個資料夾，或該帳號的「所有郵件」。
later-running-a-search-kept-on-the-server = 正在伺服器上的 { $mailbox_label } 中執行「{ $name }」…
later-a-search-kept-on-the-server-found-nothing = 伺服器上的「{ $name }」在此找不到任何郵件
later-the-newest-a-search-kept-on-the-server-found = { $count ->
       *[other] 伺服器上的「{ $name }」共找到 { $total } 封郵件，顯示最新的 { $newest } 封
    }
later-what-a-search-kept-on-the-server-found = { $count ->
       *[other] 伺服器上的「{ $name }」找到 { $shown } 封郵件
    }
later-dont-send = 不要傳送
later-send-receipt = 傳送回條
later-asks-to-be-told-when-youve = { $sender } 要求在您讀過這封郵件時通知對方。
later-asks-that-be-told-when-youve = { $sender } 要求在您讀過這封郵件時通知 { $receipt_to }。
later-read-receipt-sent = 已傳送已讀回條
later-the-read-receipt-wasnt-sent = 未能傳送已讀回條：{ $e }
later-the-originals-attachments-couldnt-be-added = 無法加入原始郵件的附件：{ $e }
