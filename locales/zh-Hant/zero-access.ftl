# Picacho in Traditional Chinese: a community translation of locales/en/zero-access.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

## 密封資料

zero-access-cant-be-opened = 無法用這部裝置上的金鑰開啟：內容已被更動，或是以其他金鑰密封。
zero-access-not-an-encrypted-file = 這不是 Pinal 加密檔案。
zero-access-unknown-key-version = 這是以 Pinal Mail 金鑰版本 { $version } 密封的，但這部裝置未取得該版本。請重新登入 Pinal Mail 以取得。
zero-access-not-a-sealed-message = 這不是 Pinal Mail 的密封郵件。
zero-access-not-a-sealed-object = 這不是 Pinal 的密封行事曆項目或聯絡人。
zero-access-index-too-large = 密封郵件的索引大小超出任何郵件可能的範圍。

## 金鑰授權

zero-access-grant-signature-invalid = Pinal Accounts 的金鑰授權並未由你帳號的身分金鑰簽章。
zero-access-grant-malformed = Pinal Accounts 的金鑰授權格式不正確（{ $field }）。
zero-access-grant-unsupported = Pinal Accounts 傳來的金鑰授權，這個版本的 Picacho 無法讀取。請更新 Picacho。
zero-access-grant-for-another-sign-in = Pinal Accounts 傳來的金鑰授權是為另一次登入所建立。
zero-access-grant-for-another-account = Pinal Accounts 傳來的金鑰授權屬於另一個帳號。
zero-access-identity-key-changed = 你的 Pinal 帳號的身分金鑰與這部裝置所知的不同，因此未接受其金鑰。如果你在 Pinal Accounts 重設了帳號的金鑰，請從 Picacho 移除此帳號後重新加入。
zero-access-grant-unknown-mode = Pinal Accounts 表示郵件處於 Picacho 不認得的模式（{ $mode }）。請更新 Picacho。
zero-access-grant-key-mismatch = Pinal Accounts 金鑰授權中的某個金鑰，與你帳號公開的金鑰不符。
zero-access-couldnt-reach-pinal-accounts = 無法連線到 Pinal Accounts 取得你的郵件金鑰。請檢查網路連線後重新登入。
zero-access-grant-refused = Pinal Accounts 未將你的郵件金鑰提供給這次登入。請重新登入。
zero-access-pinal-accounts-answered = 向 Pinal Accounts 索取你的郵件金鑰時，對方回應 { $status }。

## Pinal Mail 的 API

zero-access-not-zero-access = 這個 Pinal Mail 帳號已不再採用零存取。請重新登入，以透過 IMAP 讀取。
zero-access-start-over = Pinal Mail 已不知道這份清單上次讀到哪裡，因此會從頭重新讀取。
zero-access-changed-elsewhere = 這期間已在其他地方被更動。內容會重新讀取；如果仍需要，請再做一次更動。
zero-access-not-sealed-yet = Pinal Mail 仍在密封開啟零存取之前保存的內容。請稍後再試。
zero-access-unexpected-answer = Pinal Mail 傳來了 Picacho 未預期的回應。
zero-access-answer-too-large = Pinal Mail 的回應大小超出任何回應可能的範圍。
zero-access-couldnt-reach-pinal-mail = 無法連線到 Pinal Mail。請檢查網路連線。
zero-access-sign-in-again-for-access = 這次登入不允許該操作。請重新登入 Pinal Mail，並允許存取行事曆與聯絡人。
zero-access-add-a-recipient = 請至少加入一位收件人。

## 登入

zero-access-confirmation-code = Pinal 會顯示代碼 { $code }。只有在代碼相同時才允許。
zero-access-calendar-access-refused = Pinal 未允許這次登入存取你的行事曆與聯絡人。
zero-access-no-keys = 這部裝置沒有你的 Pinal Mail 金鑰。請重新登入 Pinal Mail 以取得。
zero-access-keys-rotated = 你的 Pinal Mail 金鑰已變更。請重新登入 Pinal Mail 以取得新的金鑰。

## 郵件

zero-access-no-such-mailbox = Pinal Mail 沒有名為 { $name } 的信箱。
zero-access-not-from-this-account = 這封郵件不是來自這個 Pinal Mail 帳號。
zero-access-not-listed-yet = 這封郵件尚未從 Pinal Mail 列出。請先檢查新郵件，然後再試一次。
zero-access-message-too-large = 這封郵件超出 Picacho 可開啟的大小。
zero-access-label-not-allowed = Pinal Mail 無法保留標籤「{ $label }」：請使用字母、數字和標點符號，且不含空格或引號。
zero-access-folder-name-not-allowed = 資料夾名稱不可為空白，也不可包含「/」。
zero-access-unopenable-subject = （無法用這部裝置上的金鑰開啟這封郵件）

## 行事曆與聯絡人

zero-access-only-zero-access-accounts = 只有採用零存取的 Pinal Mail 帳號才會保存密封的行事曆與聯絡人。
zero-access-not-a-pinal-collection = 這不是 Pinal Mail 的密封行事曆或通訊錄。
zero-access-object-too-large = 這個項目太大，Pinal Mail 無法處理。
zero-access-object-without-uid = 這個項目沒有識別碼（UID）。
zero-access-app-passwords-need-open-mode = Pinal Mail 未接受這組應用程式密碼。應用程式密碼僅適用於開放模式，需在 Pinal 的「隱私權」分頁中開啟。
zero-access-not-an-app-password = 這不是 Pinal 應用程式密碼。請在 Pinal 的「隱私權」分頁中建立：格式類似 abcd2345-efgh6789-…

## 設定

zero-access-title = 零存取郵件
zero-access-off = 零存取儲存已關閉
zero-access-off-about = 在你的 Pinal 帳號中為 Pinal Mail 開啟，然後在此重新登入。
zero-access-mode-private = 私密模式：Pinal 的伺服器無法讀取你的郵件、行事曆或聯絡人；只有 Pinal 自家的應用程式搭配你的金鑰才能讀取。
zero-access-mode-open = 開放模式：一般郵件應用程式也能以應用程式密碼登入，此時 Pinal 的伺服器會替它們將你的金鑰保留在記憶體中。
zero-access-read-sealed = Picacho 以密封狀態讀取，並在這部裝置上開啟；搜尋也在本機執行。
zero-access-read-with-app-password = Picacho 與其他郵件應用程式一樣，使用應用程式密碼透過 IMAP 讀取。
zero-access-privacy-tab = 隱私權設定
zero-access-app-password = 改用應用程式密碼
zero-access-app-password-about = 在開放模式下，與其他郵件應用程式一樣，透過 IMAP 和 SMTP 讀取這個信箱，而不是在這裡開啟。請在 Pinal 的「隱私權」分頁中建立應用程式密碼。
zero-access-use-app-password = 使用應用程式密碼
zero-access-open-here-instead = 改為在這部裝置上開啟郵件
zero-access-open-here-instead-about = 請重新登入 Pinal，以便在這部裝置上用你的金鑰讀取這個信箱的密封內容，如同私密模式。

zero-access-sealed-name = （無法開啟名稱）
zero-access-someone-elses-collection = 這是其他人與你分享的。只有擁有者可以更改或分享。
zero-access-shared-to-read = 這是與你分享供讀取的，不能更改。
zero-access-shares-to-read-or-write = Pinal Mail 的分享權限為讀取，或讀取與寫入。
zero-access-their-key = 對方的金鑰：{ $fingerprint }。它應與對方設定中顯示的一致。
zero-access-their-key-changed = 對方的金鑰已變為 { $fingerprint }。請與對方核對，然後重新選擇其存取權限。
zero-access-shared-by = 由 { $address } 分享
zero-access-leave-book-title = 退出通訊錄？
zero-access-leave-book-body = 「{ $name }」將從你的通訊錄中移除。它仍歸擁有者所有，對方可以再次與你分享。
zero-access-left-book = 已退出通訊錄。
zero-access-key = 你的金鑰
zero-access-key-about = 與你分享行事曆或通訊錄的人可以將它與自己看到的金鑰核對。
zero-access-seal-names = 隱藏行事曆和通訊錄名稱
zero-access-seal-names-about = 在這部裝置上密封名稱和顏色，使 Pinal 的伺服器無法讀取。關閉後，已密封的名稱仍保持密封。
zero-access-names-sealed = 名稱已密封。
zero-access-names-readable = 新名稱不會密封。
zero-access-publish-busy = 顯示我的忙碌時間
zero-access-publish-busy-about = 尋找會面時間的人會看到你何時忙碌，但看不到在忙什麼。Pinal 的伺服器可以讀取這些時間。
zero-access-busy-published = 你的忙碌時間已顯示。
zero-access-busy-withdrawn = 你的忙碌時間不再顯示。
