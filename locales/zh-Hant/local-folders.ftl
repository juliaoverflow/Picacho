# Picacho in Traditional Chinese: a community translation of locales/en/local-folders.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

## 檢查名稱與位置

local-folders-enter-a-name = 請輸入資料夾名稱。
local-folders-name-too-long = 資料夾名稱最多只能有 { $max } 位元組。
local-folders-name-characters = 資料夾名稱不能包含 / \ : * ? " < > | 或控制字元。
local-folders-name-dots = 資料夾名稱不能以句點開頭或結尾。
local-folders-name-reserved = 「{ $name }」是這部裝置的保留名稱，請選擇其他名稱。
local-folders-too-deep = 資料夾最多只能巢狀 { $max } 層。
local-folders-folder-exists = 這裡已經有名為「{ $name }」的資料夾。
local-folders-folder-missing = 本機資料夾 { $path } 已不存在。
local-folders-cant-move-into-itself = 資料夾不能移到自己或自己的子資料夾中。
local-folders-already-there = 這些郵件已經在這個資料夾中。
local-folders-cant-remove-from-mailbox = 可以從這個信箱封存郵件，但無法從伺服器移除：其郵件保存在其他資料夾中。
local-folders-message-missing = 這封郵件已不在它的本機資料夾中。
local-folders-message-too-large = 這封郵件太大，無法開啟。
local-folders-couldnt-write = 無法寫入 { $path }。
local-folders-couldnt-delete = 無法刪除 { $path }。

## 資料夾的存放位置

local-folders-location-unavailable = 無法使用本機資料夾的位置 { $path }。請連接其磁碟，或選擇其他位置。
local-folders-location-not-absolute = 請使用完整路徑選擇資料夾。
local-folders-location-not-a-folder = 這不是資料夾。
local-folders-location-overlaps = 本機資料夾無法存放在那裡：請選擇 Picacho 資料以外的資料夾，且不能是整個磁碟。
local-folders-location-not-empty = 請選擇空資料夾，或只包含 Maildir 資料夾的資料夾：本機資料夾會把其中的每個資料夾都視為郵件。

## 由其他應用程式保持同步（mbsync、isync、offlineimap）

local-folders-synced = 由其他應用程式保持同步（mbsync、offlineimap）
local-folders-synced-on = 本機資料夾的檔案會維持純文字，供負責同步的應用程式使用，它所做的變更會即時顯示在這裡。
local-folders-synced-off = Picacho 的資料加密時，本機資料夾的檔案也會再次加密。
local-folders-synced-needs-location = 只有你選擇的位置才能由其他應用程式保持同步。
local-folders-layout-nested = 資料夾內含資料夾（mbsync「Verbatim」）
local-folders-layout-maildir-plus = Maildir++：收件匣在最上層，.Folder.Subfolder
local-folders-layout-flat = 扁平：Folder.Subfolder（offlineimap）
local-folders-name-dots-flat = 資料夾名稱在這裡不能含有句點：這個位置以句點分隔資料夾。
local-folders-inbox-is-the-root = 在 Maildir++ 位置中，收件匣就是該位置本身：其中沒有資料夾，也不能有其他資料夾名為 INBOX。
local-folders-synced-zero-access = 這封郵件本身的加密無法保留在由其他應用程式同步的資料夾中：它會以可讀取的形式送到該應用程式的伺服器。

## 頁面

local-folders-title = 本機資料夾
local-folders-more = 更多
local-folders-search = 搜尋寄件人、收件人與主旨
local-folders-folder-name = 資料夾名稱
local-folders-new-folder = 新增本機資料夾…
local-folders-new-folder-inside = 在內部新增資料夾…
local-folders-move-folder = 將資料夾移到…
local-folders-to-the-top = 移到最上層
local-folders-show-in-files = 在檔案管理員中顯示
local-folders-change-location = 變更位置…
local-folders-default-location = 保存在 Picacho 的資料資料夾中
local-folders-choose = 選擇
local-folders-location-set = 本機資料夾現在保存在 { $path }。
local-folders-none = 尚無本機資料夾。建立一個，即可將郵件保存在這部裝置上，不屬於任何帳號。
local-folders-intro = 請選擇資料夾。保存在這裡的郵件不屬於任何帳號：可從信箱的選單將其封存到這裡，或從帳號中將郵件拷貝到這裡。
local-folders-all-folders = 所有資料夾
local-folders-folder-actions = 資料夾操作
local-folders-message-actions = 郵件操作
local-folders-close-preview = 關閉預覽
local-folders-count = { $count ->
        [one] { $shown } 封郵件
       *[other] { $shown } 封郵件
    }
local-folders-picked = { $count ->
        [one] 已選取 { $shown } 封
       *[other] 已選取 { $shown } 封
    }
local-folders-none-match = 沒有符合搜尋條件的郵件。
local-folders-folder-empty = 這個資料夾是空的。
local-folders-unknown-sender = 未知寄件人
local-folders-from = 寄件人
local-folders-to = 收件人
local-folders-cc = 副本
local-folders-date = 日期
local-folders-move = 移到…
local-folders-restore = 移到帳號…
local-folders-stop = 停止
local-folders-stopped = 已在處理完其餘項目前停止
local-folders-busy = 請等待此項作業完成：{ $job }
local-folders-save-file = 另存為檔案…
local-folders-saved-file = 已儲存 { $path }

## 選單

local-folders-copy-to-local = { $count ->
        [one] 拷貝到本機資料夾…
       *[other] 拷貝到本機資料夾…
    }
local-folders-move-to-local = { $count ->
        [one] 移到本機資料夾…
       *[other] 移到本機資料夾…
    }
local-folders-move-to-folder = { $count ->
        [one] 移到資料夾…
       *[other] 將所選項目移到資料夾…
    }
local-folders-copy-to-folder = { $count ->
        [one] 拷貝到資料夾…
       *[other] 將所選項目拷貝到資料夾…
    }
local-folders-copy-to-account = { $count ->
        [one] 拷貝到帳號…
       *[other] 將所選項目拷貝到帳號…
    }
local-folders-move-to-account = { $count ->
        [one] 移到帳號…
       *[other] 將所選項目移到帳號…
    }
local-folders-archive-mailbox = 封存到本機資料夾…
local-folders-new-named = 新增資料夾 { $folder }

## 對話方塊

local-folders-new-folder-title = 新增本機資料夾
local-folders-rename-title = 重新命名本機資料夾
local-folders-create = 建立
local-folders-new-at-top = 本機資料夾最上層的一個資料夾。
local-folders-new-inside = { $folder } 內部的一個資料夾。
local-folders-new-for-messages = { $count ->
        [one] 為這封郵件建立的資料夾，位於本機資料夾最上層。
       *[other] 為這 { $shown } 封郵件建立的資料夾，位於本機資料夾最上層。
    }
local-folders-rename-caption = { $folder } 的新名稱。
local-folders-delete-folder-body = { $count ->
        [one] { $folder }、其 { $shown } 封郵件與內部的資料夾，都會從這部裝置上永久刪除。
       *[other] { $folder }、其 { $shown } 封郵件與內部的資料夾，都會從這部裝置上永久刪除。
    }
local-folders-delete-body = { $count ->
        [one] 這封郵件會從這部裝置上永久刪除。除非你曾拷貝過，否則其他地方都不會保留。
       *[other] 這 { $shown } 封郵件會從這部裝置上永久刪除。除非你曾拷貝過，否則其他地方都不會保留。
    }
local-folders-move-title = 移到本機資料夾
local-folders-move-body = { $count ->
        [one] 這封郵件會先儲存在這部裝置的 { $folder } 中，然後從其伺服器刪除（Gmail 則是移到垃圾桶）。
       *[other] 這 { $shown } 封郵件會先儲存在這部裝置的 { $folder } 中，然後從其伺服器刪除（Gmail 則是移到垃圾桶）。
    }
local-folders-move-confirm = 移動
local-folders-archive-title = 封存到本機資料夾
local-folders-archive-intro = 將 { $account } 的 { $mailbox } 儲存在這部裝置上，每封郵件都維持送達時的原樣，存放在不屬於任何帳號的本機資料夾中。
local-folders-into = 存入
local-folders-which = 郵件
local-folders-all-mail = 全部
local-folders-older-than = { $days ->
        [30] 超過一個月
        [90] 超過 3 個月
        [365] 超過一年
        [730] 超過 2 年
       *[other] 超過 { $days } 天
    }
local-folders-remove-from-server = 從伺服器移除
local-folders-remove-caption = 每封郵件儲存到這裡後，就會從伺服器刪除（Gmail 則是移到垃圾桶）。已在該資料夾中的郵件視為已儲存。
local-folders-archive-whole = 會先在伺服器上列出整個信箱，因此尚未下載到這部裝置的郵件也會一併封存。
local-folders-archive = 封存
local-folders-archive-and-remove = 封存並移除

## 進度與結果

local-folders-copying = { $count ->
        [one] 正在將 { $shown } 封郵件拷貝到 { $place }…
       *[other] 正在將 { $shown } 封郵件拷貝到 { $place }…
    }
local-folders-moving = { $count ->
        [one] 正在將 { $shown } 封郵件移到 { $place }…
       *[other] 正在將 { $shown } 封郵件移到 { $place }…
    }
local-folders-archiving = 正在封存到 { $place }…
local-folders-archiving-removing = 正在封存到 { $place }，並從伺服器移除…
local-folders-importing = 正在匯入到 { $place }…
local-folders-restoring = { $count ->
        [one] 正在將 { $shown } 封郵件移到 { $place }…
       *[other] 正在將 { $shown } 封郵件移到 { $place }…
    }
local-folders-copied-to = { $count ->
        [one] 已將 { $shown } 封郵件拷貝到 { $place }
       *[other] 已將 { $shown } 封郵件拷貝到 { $place }
    }
local-folders-moved-to = { $count ->
        [one] 已將 { $shown } 封郵件移到 { $place }
       *[other] 已將 { $shown } 封郵件移到 { $place }
    }
local-folders-restored-to = { $count ->
        [one] 已將 { $shown } 封郵件加入 { $place }
       *[other] 已將 { $shown } 封郵件加入 { $place }
    }
local-folders-imported-into = { $count ->
        [one] 已將 { $shown } 封郵件匯入到 { $place }
       *[other] 已將 { $shown } 封郵件匯入到 { $place }
    }
local-folders-exported = { $count ->
        [one] 已匯出 { $shown } 封郵件
       *[other] 已匯出 { $shown } 封郵件
    }
local-folders-already-kept = { $count ->
        [one] 其中 { $shown } 封原本就在那裡
       *[other] 其中 { $shown } 封原本就在那裡
    }
local-folders-deleted = { $count ->
        [one] 已刪除 { $shown } 封郵件
       *[other] 已刪除 { $shown } 封郵件
    }
local-folders-deleted-folder = { $count ->
        [one] 已刪除 { $folder } 與 { $shown } 封郵件
       *[other] 已刪除 { $folder } 與 { $shown } 封郵件
    }

## 加密

local-folders-key-missing = 本機資料夾的金鑰不在這部裝置的鑰匙圈中，因此無法開啟其加密郵件。
local-folders-key-not-saved = 無法將本機資料夾的金鑰保存在鑰匙圈中，因此沒有加密任何內容。
local-folders-other-key = 這封郵件是在另一部裝置或設定檔上加密的，使用的金鑰不在這裡。
local-folders-converting = 正在將本機資料夾轉為採用資料庫的加密…
local-folders-converted = 本機資料夾現在採用資料庫的加密。

## 垃圾桶

local-folders-trash-stays = 本機資料夾的垃圾桶無法重新命名、移動或刪除；請改為清空它。
local-folders-empty-trash-body = 本機資料夾垃圾桶中的所有內容都會從這部裝置上永久刪除。
local-folders-emptied = { $count ->
        [one] 已清空垃圾桶：已刪除 { $shown } 封郵件
       *[other] 已清空垃圾桶：已刪除 { $shown } 封郵件
    }
local-folders-to-trash-menu = { $count ->
        [one] 移到垃圾桶
       *[other] 將所選項目移到垃圾桶
    }
local-folders-to-trash = { $count ->
        [one] 已將 { $shown } 封郵件移到垃圾桶
       *[other] 已將 { $shown } 封郵件移到垃圾桶
    }
local-folders-folder-to-trash-menu = 將資料夾移到垃圾桶
local-folders-delete-folder-for-good = 永久刪除資料夾…
local-folders-folder-to-trash = { $count ->
        [one] 已將 { $folder } 與其 { $shown } 封郵件移到垃圾桶
       *[other] 已將 { $folder } 與其 { $shown } 封郵件移到垃圾桶
    }

## 從伺服器封存

local-folders-unlisted = { $count ->
        [one] 伺服器上有 { $shown } 封郵件無法列出，已留在原處
       *[other] 伺服器上有 { $shown } 封郵件無法列出，已留在原處
    }
local-folders-offline = 無法連線到伺服器，因此只封存了這部裝置上的郵件

## 預覽

local-folders-show-html = 顯示格式
local-folders-plain-text = 純文字
local-folders-load-remote = 載入遠端內容
local-folders-save-attachment = 儲存 { $name }
