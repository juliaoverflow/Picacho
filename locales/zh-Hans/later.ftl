# Picacho in Simplified Chinese: a community translation of locales/en/later.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

later-snoozing-needs-mail-kept-on-the = 延后邮件需要将邮件保留在服务器上（IMAP）。
later-snooze-until = 延后到
later-snoozed-messages-until = { $count ->
        [1] 已延后到 { $when }
       *[other] 已将 { $count } 封邮件延后到 { $when }
    }
later-couldnt-snooze = 无法延后：{ $e }
later-back-from-snooze = 延后结束：{ $subject }
later-snoozed-messages-are-back-in-the = { $count } 封已延后的邮件已回到收件箱
later-couldnt-bring-back-snoozed-mail = 无法带回已延后的邮件：{ $e }
later-unsnooze = 取消延后
later-snooze-until-another-time = @延后到其他时间
later-snoozed-until-it-comes-back-to = 已延后到 { $when }。届时会以未读状态回到收件箱。
later-searching-on-the-server = 正在服务器上搜索 { $mailbox_label }…
later-try-again = 再试一次
later-the-newest-of-matches-on-the = { $count ->
       *[other] 服务器上共有 { $total } 笔符合项目，显示最新的 { $newest } 笔
    }
later-no-matches-on-the-server = 服务器上没有符合的项目
later-matches-on-the-server = { $count ->
       *[other] 服务器上有 { $shown } 笔符合项目
    }
later-show-local-matches = 显示本机符合项目
later-only-mail-on-this-computer-is = 只会搜索这部设备上的邮件。
later-search-gmail = 搜索 Gmail · ↩
later-search-the-server = 搜索服务器 · ↩
later-show-all-mail = 显示所有邮件
later-searches-on-the-server-look-in-an-accounts-folders = 保存在服务器上的搜索会在单一账号的文件夹中寻找：请先打开其中一个文件夹，或该账号的“所有邮件”。
later-running-a-search-kept-on-the-server = 正在服务器上的 { $mailbox_label } 中运行“{ $name }”…
later-a-search-kept-on-the-server-found-nothing = 服务器上的“{ $name }”在此找不到任何邮件
later-the-newest-a-search-kept-on-the-server-found = { $count ->
       *[other] 服务器上的“{ $name }”共找到 { $total } 封邮件，显示最新的 { $newest } 封
    }
later-what-a-search-kept-on-the-server-found = { $count ->
       *[other] 服务器上的“{ $name }”找到 { $shown } 封邮件
    }
later-dont-send = 不要发送
later-send-receipt = 发送回条
later-asks-to-be-told-when-youve = { $sender } 要求在您读过这封邮件时通知对方。
later-asks-that-be-told-when-youve = { $sender } 要求在您读过这封邮件时通知 { $receipt_to }。
later-read-receipt-sent = 已发送已读回条
later-the-read-receipt-wasnt-sent = 未能发送已读回条：{ $e }
later-the-originals-attachments-couldnt-be-added = 无法加入原始邮件的附件：{ $e }
