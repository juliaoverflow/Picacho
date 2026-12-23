# Picacho in Traditional Chinese: a community translation of locales/en/platform.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

android-keys-security-keys-cant-be-used-on = 這支手機無法使用安全金鑰。
android-keys-sign-in-cancelled = 已取消登入。
android-keys-picacho-wasnt-allowed-to-use-the = 不允許 Picacho 使用安全金鑰。請重新插入，並允許 Picacho 使用它。
android-keys-passkeys-cant-be-used-on-this = 這支手機無法使用密碼金鑰。
android-keys-using-a-passkey-was-cancelled = 已取消使用密碼金鑰。
android-keys-open-picacho-to-use-a-passkey = 請開啟 Picacho 以使用密碼金鑰。
android-keys-no-passkey-for-this-proton-account = 找不到此 Proton 帳號的密碼金鑰。請改用其他方式，或使用驗證器應用程式中的驗證碼。
android-keys-passkeys-need-android-14-or-later = 這裡的密碼金鑰需要 Android 14 或更新版本。請使用安全金鑰，或驗證器應用程式中的驗證碼。
android-keys-your-password-manager-didnt-let-picacho = 你的密碼管理員不允許 Picacho 使用你的 Proton 密碼金鑰：它只允許已知的瀏覽器要求其他網站的密碼金鑰。請使用安全金鑰，或驗證器應用程式中的驗證碼。
android-keys-the-passkey-didnt-work = 密碼金鑰無法使用。
android-keys-the-passkey-didnt-work-2 = 密碼金鑰無法使用（{ $detail }）。
android-keys-the-passkeys-answer-couldnt-be-read = 無法讀取密碼金鑰的回應。
android-keys-the-passkeys-answer-was-incomplete = 密碼金鑰的回應不完整。
android-saving-isnt-available-yet = 尚無法儲存
android-couldnt-save-the-file = 無法儲存檔案
android-saved-file-couldnt-be-checked = 無法重新讀取已儲存的檔案進行檢查。
android-could-not-open-the-browser = 無法開啟瀏覽器
android-proton-wants-to-check-that-its = Proton 想確認是你本人，但無法顯示其驗證畫面。
android-sign-in-cancelled = 已取消登入。
android-unlock-picacho = 解鎖 Picacho
android-use-passcode = 使用密碼
android-the-fingerprint-or-face-prompt-couldnt = 無法顯示指紋或臉部辨識提示。
android-this-phones-android-is-too-old = 這支手機的 Android 版本太舊，無法使用指紋或臉部解鎖。
ios-keys-this-device-cant-read-security-keys = 這部裝置無法讀取安全金鑰：它沒有 NFC。請在其他裝置上使用密碼金鑰，或使用驗證器應用程式中的驗證碼。
ios-keys-that-isnt-a-security-key = 這不是安全金鑰。請將你的安全金鑰靠近 iPhone 的頂端。
ios-keys-hold-your-security-key-still = 請將安全金鑰靠近 iPhone 頂端並保持不動。
ios-keys-sign-in-cancelled = 已取消登入。
ios-keys-no-security-key-was-found-hold = 找不到安全金鑰。請將它平貼在 iPhone 的頂端，然後再試一次。
ios-keys-using-the-security-key-was-cancelled = 已取消使用安全金鑰。
ios-proton-wants-to-check-that-its = Proton 想確認是你本人，但無法顯示其驗證畫面。
ios-verify-that-its-you = 確認是你本人
ios-sign-in-cancelled = 已取消登入。
main-cannot-find-the-application-data-directory = 找不到應用程式資料目錄
main-picacho-is-already-running-but-isnt = Picacho 已在執行，但沒有回應。請結束它，然後重新開啟 Picacho。
main-no-such-profile = 沒有名為「{ $name }」的設定檔。現有的設定檔有：{ $profiles }。

cli-see-help = 執行「picacho help」可查看各個指令及其可用的參數。
cli-unknown-option = 這裡沒有「{ $option }」這個選項。
cli-needs-value = 「{ $option }」後面需要一個值。
cli-not-a-number = 「{ $value }」不是「{ $option }」可接受的數字。
cli-search-needs-words = 請說明要搜尋什麼。
cli-unexpected = 「{ $command }」不接受「{ $argument }」。
cli-body-unreadable = 無法讀取郵件內文：{ $error }
cli-body-too-long = 郵件內文超過了 Picacho 可接受的長度。
cli-not-a-file = 「{ $path }」不是可以加入為附件的檔案。
cli-no-answer = Picacho 沒有及時回應。
cli-other-version = 正在執行的 Picacho 無法理解這個要求。請結束它，然後重新開啟 Picacho。
cli-bad-request = Picacho 無法讀取這個要求：{ $detail }
cli-busy = Picacho 正在處理其他要求。請稍後再試。
cli-unavailable = Picacho 現在無法執行這個動作。
cli-locked = Picacho 已鎖定。請解鎖後再試。
cli-scope = 設定 → 隱私權 → 這部電腦上的程式 不允許程式執行此操作。它需要「{ $scope }」。
cli-scope-folder = 設定 → 隱私權 → 這部電腦上的程式 已對程式隱藏這個資料夾。
cli-policy = 你的組織政策（{ $key }）不允許程式執行此操作。
cli-paused = 代理程式存取已在設定 → 隱私權中暫停。請關閉「暫停代理程式存取」，程式才能向 Picacho 查詢郵件。

cli-cancelled = 請求在完成前已被取消。
cli-lock-off = 應用程式鎖定已關閉。請在設定 → 隱私權中開啟。
cli-no-such-account = 沒有「{ $account }」這個帳號。
cli-no-such-message = 這裡沒有程式可讀取的郵件「{ $id }」。
cli-no-such-attachment = 這封郵件沒有附件 { $part }。請執行「picacho attachment list」查看它的附件。
cli-not-downloaded = 這部電腦上沒有它。請在 Picacho 中開啟這封郵件以下載，然後再試一次。
cli-kept-in-memory = 這封郵件已加密，或位於零存取信箱，因此 Picacho 絕不會把它所保存的內容交給程式。
cli-too-large = 「{ $name }」超過 Picacho 在這裡允許的大小。
cli-file-exists = 「{ $path }」已經存在。請使用 --overwrite 來取代它。
cli-path-refused = Picacho 不允許程式使用「{ $path }」（{ $reason }）：連結、隱藏的檔案和資料夾、系統的資料夾，以及應用程式自己的資料，都不開放給程式。
cli-needs-attention = 需要先在 Picacho 中處理，才能檢查這個帳號。
cli-throttled = 它的伺服器要求 Picacho 稍後再檢查。
cli-not-checked = Picacho 停止前未檢查這個帳號。
cli-see-command-help = 執行「picacho help { $command }」可查看它需要什麼。
cli-unknown-format = 沒有「{ $format }」這個格式。請使用 json、jsonl、markdown 或 plain。
cli-unknown-command = 沒有「{ $command }」這個指令。
cli-input-source = 「{ $value }」沒有說明輸入來自何處。請用 - 表示標準輸入，或用 @FILE 表示檔案。
cli-stdin-twice = --input-json 和 --body-file 只能有一個讀取標準輸入。
cli-bad-idempotency-key = 冪等鍵由 1 到 { $max } 個字母、數字、句點、冒號、連字號和底線組成。
cli-input-invalid = 這個輸入不是 Picacho 在這裡接受的請求：{ $error }
cli-stdin-is-terminal = 標準輸入是終端機，而且已指定 --non-interactive。請用管線傳入輸入，或指定檔案。
cli-input-unreadable = 無法讀取輸入：{ $error }
cli-input-too-long = 輸入超過了 Picacho 可接受的長度。
cli-not-all-checked = 並非所有帳號都能檢查。
cli-key-reused = 這個冪等鍵已用於另一個不同的請求。
cli-in-progress = 最先以這個冪等鍵送出的請求仍在處理中。請稍後再試。
cli-declined = 你沒有允許這項變更，因此未執行任何動作。
cli-confirmation-required = 這項變更需要你的確認，但提出請求的程式無法向你詢問，因此未執行任何動作。你可以在 Picacho 中進行這項變更。
cli-draft-in-use =
    { $reason ->
        [open] 你在 Picacho 中開著這份草稿，因此在你關閉之前，程式無法變更或刪除它。
        [scheduled] 這份草稿已排定寄出，因此程式無法變更或刪除它。
       *[other] 這份草稿正在寄出，因此程式無法變更或刪除它。
    }
cli-shim-no-location = 無法確定這個程式的位置：{ $error }
cli-shim-not-found = 在 { $dir } 旁邊或上一層資料夾中找不到 Picacho。請重新安裝 Picacho。
cli-shim-cannot-start = 無法啟動 Picacho（{ $program }）：{ $error }
cli-shim-lost = 失去了 Picacho（{ $program }）的連繫：{ $error }
cli-shim-started-by-itself = 這個程式是由它自己的另一份副本啟動的。Picacho 本身程式所在的位置是不是放了它的副本？請重新安裝 Picacho。
