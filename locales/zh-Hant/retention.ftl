# Picacho in Traditional Chinese: a community translation of locales/en/retention.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

retention-archive-single = 單一資料夾
retention-archive-yearly = 依年份
retention-archive-monthly = 依月份
retention-disposal-trash = 移到垃圾桶
retention-disposal-delete = 永久刪除
retention-no-date = 這封郵件沒有對應日期的資料夾。
retention-folder-not-made = 伺服器沒有建立資料夾 { $name }。
retention-not-for-this-mailbox = 無法為這個信箱設定清理規則。
retention-archiving = 封存
retention-file-archived-mail = 歸檔已封存的郵件
retention-file-archived-mail-caption = 依年份或月份，歸檔到封存資料夾內的資料夾（Archive/2026/2026-11），若封存資料夾不能包含資料夾（例如 Gmail），則歸檔到 Archives 中。
retention-on-closing = Picacho 關閉時
retention-on-closing-caption = 在視窗關閉時清空，最多等待 { $seconds } 秒。到時尚未完成的部分會留待下次。
retention-empty-trash-of = 清空 { $account } 的垃圾桶
retention-empty-spam-of = 清空 { $account } 的垃圾郵件
retention-cleanup = 資料夾清理
retention-cleanup-caption = 規則會每隔幾小時移除資料夾中的舊郵件，並向伺服器詢問所有郵件，而不只是這裡的郵件。其他資料夾請在側邊欄中資料夾的選單裡選擇「清理規則…」。
retention-cleanup-rule = 清理規則…
retention-rule-title = { $mailbox } · { $account }
retention-edit = 編輯
retention-remove = 移除
retention-add-rule-for = 為 { $account } 新增規則
retention-clean-up-now = 立即清理
retention-cleaning-up = 清理中…
retention-editing = { $mailbox } · { $account } 的清理規則
retention-older-than = 移除早於此時間的郵件
retention-keep-newest = 只保留最新的
retention-never = 永不
retention-keep-all = 全部
retention-days = { $count } 天
retention-years = { $count } 年
retention-removed-mail = 移除的郵件
retention-delete-caption = 會在伺服器上永久刪除：無法復原。
retention-deleted-for-good-here = 從這裡移除的郵件會被永久刪除。
retention-spare-starred = 絕不移除已加星號的郵件
retention-spare-unread = 絕不移除未讀的郵件
retention-removes-nothing = 這個規則不會移除任何內容：儲存後會移除該資料夾的規則。
retention-save = 儲存規則
retention-cancel = 取消
retention-too-many-rules = 最多可以有 { $count } 條清理規則。
retention-summary-older = 早於 { $days } 天
retention-summary-keep = 保留最新的 { $shown }
retention-summary-deleted = 永久刪除
retention-summary-trashed = 移到垃圾桶
retention-summary-spares-starred = 保留已加星號的
retention-summary-spares-unread = 保留未讀的
retention-not-run-yet = 尚未執行。
retention-last-run = 上次執行於 { $when }：{ $count ->
    [0] 沒有需要移除的郵件。
   *[other] 已移除 { $shown } 封郵件。
}
retention-last-failed = 上次執行於 { $when }：{ $e }
retention-cleaned-up = { $count ->
    [0] 沒有需要清理的內容。
   *[other] 已移除 { $shown } 封郵件。
}
retention-some-failed = { $count } 條清理規則無法執行。其狀態會說明原因。
