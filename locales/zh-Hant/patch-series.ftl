patch-series-title = 傳送修補程式

patch-series-palette = 傳送修補程式…

patch-series-palette-keywords = git send-email format-patch 修補程式 補丁 系列 封面信

patch-series-explained = 與 git send-email 一樣，每個修補程式會作為一封獨立的郵件傳送，附有編號，並歸入第一封郵件的對話。

patch-series-choose-files = 選擇修補程式檔案…

patch-series-choose-repository = 選擇儲存庫…

patch-series-choose-repository-first = 請先選擇一個儲存庫。

patch-series-range = 提交

patch-series-range-placeholder = origin/main.. 或 -3

patch-series-load = 載入

patch-series-reading = 正在讀取修補程式…

patch-series-from = 寄件者 { $address }

patch-series-to = 收件者

patch-series-to-placeholder = 地址，以逗號分隔

patch-series-cc = 副本

patch-series-cc-placeholder = 地址，以逗號分隔

patch-series-answer = 回覆「{ $subject }」

patch-series-answer-caption = 將系列歸入此郵件的對話，例如上一個版本的封面信。

patch-series-prefix = 前綴

patch-series-version = 版本

patch-series-cover = 封面信

patch-series-cover-caption = 最先傳送，介紹這個系列。

patch-series-cover-subject = 封面信主旨

patch-series-cover-placeholder = 這個系列做什麼，以及為什麼

patch-series-count = { $count } 個修補程式

patch-series-send =
    { $count ->
        [one] 傳送
       *[other] 傳送 { $count } 封郵件
    }

patch-series-sending = 正在傳送…

patch-series-sent = 已傳送 { $count } 封郵件。

patch-series-stopped =
    { $sent ->
        [0] 未傳送任何內容：{ $error }
       *[other] 已在 { $count } 封中的第 { $sent } 封後停止：{ $error }
    }

patch-series-no-account = 請新增一個用來傳送修補程式的帳號。

patch-series-nothing-to-send = 請先選擇要傳送的修補程式。

patch-series-add-recipient = 請在收件者中至少新增一個地址。

patch-series-version-invalid = 版本必須是從 1 開始的數字。

patch-series-cover-needs-subject = 請為封面信填寫主旨。

patch-series-not-a-patch = 這些不是 git format-patch 產生的修補程式。

patch-series-file-not-a-patch = { $name } 不是 git format-patch 產生的修補程式。

patch-series-not-utf8 = 修補程式不是 UTF-8 文字。

patch-series-file-not-utf8 = { $name } 不是 UTF-8 文字。

patch-series-cant-read = 無法讀取 { $name }。

patch-series-too-large = 修補程式太大，無法傳送。

patch-series-too-many = 一個系列最多可有 { $most } 個修補程式。

patch-series-range-invalid = 請以 Git 接受的方式輸入提交，例如 origin/main.. 或 -3。

patch-series-range-empty = 該範圍內沒有提交。

patch-series-not-a-repository = 無法開啟該資料夾。

patch-series-no-git = 未安裝 Git，或 Picacho 找不到它。

patch-series-git-failed = 無法執行 Git。

patch-series-git-too-long = Git 耗時太久，已停止。

patch-series-git-said = Git 無法寫出修補程式：{ $error }

patch-series-sending-soon = 正在傳送 { $count } 封郵件…

patch-series-canceled = 修補程式未傳送。

patch-series-send-rest =
    { $count ->
        [one] 傳送最後一封
       *[other] 傳送其餘 { $count } 封
    }

patch-series-partly-sent = { $count } 封中已傳送 { $sent } 封。傳送會依建立時的樣子繼續傳送其餘郵件，並歸入同一對話。

patch-series-sign = 為每個修補程式簽署

patch-series-sign-caption = 使用你的 OpenPGP 金鑰或 S/MIME 憑證簽署，簽章放在 git am 會略過的附件中。
