# Picacho in Traditional Chinese: a community translation of locales/en/storage.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

storage-title = 儲存空間

storage-caption = 你的郵件在伺服器和這部裝置上佔用的空間，以及應先清理的內容。「移除」會把附件從郵件中取出（伺服器上也一樣），在每個附件的位置留下一則簡短說明；「分離」會先把它們儲存為檔案。

storage-refresh = 重新整理

storage-measuring = 正在測量…

storage-measured = 測量於 { $when }

storage-couldnt-measure = 無法測量儲存空間：{ $e }

storage-mailboxes = 信箱

storage-account-here = 此處有 { $shown } 封郵件，{ $size }

storage-account-attachments = 含附件的郵件佔 { $size }

storage-deleted-storage = 其中 { $size } 是伺服器仍保留的已刪除郵件。

storage-server-folders = 伺服器上：{ $folders }

storage-show-for = 顯示清單的範圍

storage-all-accounts = 所有帳號

storage-on-this-device = 這部裝置上

storage-device-total = Picacho 在這部裝置上佔用 { $size }

storage-database = 郵件資料庫

storage-database-caption = 清單、內文和設定，其中已下載的郵件佔 { $size }。

storage-database-free = 其中 { $size } 是可以歸還的可用空間。

storage-database-free-on-quit = 其中 { $size } 是可用空間，會在 Picacho 結束時歸還。

storage-give-back = 歸還可用空間

storage-giving-back = 正在歸還…

storage-space-given-back = 郵件資料庫縮小了 { $size }。

storage-nothing-to-give-back = 目前還沒有可歸還的可用空間。Picacho 結束時會歸還。

storage-maildir = Maildir 儲存

storage-maildir-caption = 以檔案形式保存的已下載郵件，即「備份與同步」中的 Maildir 儲存。

storage-local-folders-caption = 保存在這部裝置上、不屬於任何帳號的郵件。

storage-models-caption = 用於登入驗證碼、日期、分類和摘要的模型。

storage-translation-models = 翻譯模型

storage-translation-models-caption = Envoy Translate 的語言，用於在這部裝置上翻譯郵件。

storage-opened = 已開啟的附件

storage-opened-caption = 為在其他 App 中開啟附件而製作的副本，需要時會重新製作。

storage-clear = 清除

storage-clearing = 正在清除…

storage-opened-cleared = 已清除 { $size } 的已開啟附件副本。

storage-partials = 未完成的下載

storage-partials-caption = 仍在下載的大型郵件的部分內容。停止一週後會被刪除。

storage-manage = 管理

storage-open = 開啟

storage-at-least = 至少 { $size }

storage-top-senders = 佔用最多的寄件者

storage-senders-caption = 依伺服器的測量，誰的郵件佔用空間最多。

storage-unknown-sender = 無寄件者

storage-messages = { $shown } 封郵件

storage-show-mail = 顯示郵件

storage-largest-messages = 最大的郵件

storage-largest-attachments = 最大的附件

storage-strip-caption = 「移除」和「分離」會先詢問。郵件會在去掉附件後重寫，並帶著原有的標記和日期放回原處，然後才刪除原郵件。

storage-largest-local = 本機資料夾中最大的郵件

storage-nothing-here = 這裡還沒有內容。

storage-strip = 移除

storage-detach = 分離…

storage-local-detach-body = { $names } 會先儲存到你接下來選擇的位置，然後從這封郵件的檔案中移除。郵件中的說明會註明每個附件的儲存位置。此操作無法復原。如果郵件帶有簽章，簽章也會被移除。

storage-local-delete-body = { $names } 會從這封郵件的檔案中永久移除，並在每個附件的位置留下一則簡短說明。此操作無法復原，請先儲存想保留的內容。如果郵件帶有簽章，簽章也會被移除。

storage-local-changed = 移除附件期間郵件檔案有所變更，因此沒有移除任何內容。請再試一次。

storage-deleted-messages = { $count ->
       *[other] 伺服器上有 { $shown } 封郵件被標記為已刪除。
    }
