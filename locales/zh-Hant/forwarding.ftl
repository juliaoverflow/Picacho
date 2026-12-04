# Picacho in Traditional Chinese: a community translation of locales/en/forwarding.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

## 轉寄服務與別名

forwarding-description = 說明

forwarding-display-name = 顯示名稱

forwarding-the-name-recipients-see-like-jane = 收件人看到的名稱，例如王小明

forwarding-unknown-contact = 未知的聯絡人

forwarding-last-written = 上次寫信：{ $date }

forwarding-received = 已接收

forwarding-sent = 已寄出

forwarding-d-total = { $what } { $recent }（{ $contact_recent_days } 天）· 共 { $total }{ $partial ->
        [yes] +
       *[no] {""}
    }

forwarding-cancel = 取消

forwarding-forwarding = 轉寄

forwarding-add-service = 新增服務

forwarding-add-a-service = 新增服務

forwarding-api-key = API 金鑰

forwarding-proton-account = Proton 帳號

forwarding-proton-pass-extra-password = Proton Pass 額外密碼

forwarding-proton-password = Proton 密碼

forwarding-sign-in-to-proton-pass-to-manage = Proton 已結束 Proton Pass 工作階段。請重新登入 Proton Pass 以管理這些別名。

forwarding-proton-ended-the-pass-session-sign-in = Proton 將這些別名存放在 Proton Pass，而 Proton Pass 會自行登入。請使用此帳號的 Proton 密碼登入。

forwarding-sign-in = 登入…

forwarding-sign-in-to-proton-pass-again = 登入 Proton Pass…

forwarding-signed-in-to-proton-pass = 已登入 Proton Pass

forwarding-proton-pass-signs-in-on-its-own = Proton 存放這些別名的 Proton Pass 會自行登入：Proton 不讓郵件登入存取它。只有 Pass 工作階段會保存在系統鑰匙圈中，密碼不會。

forwarding-only-if-you-protect-proton-pass = 只有在你以額外密碼保護 Proton Pass 時才需要。它會和 API 金鑰一樣保存在系統鑰匙圈中。

forwarding-no-proton-account = 這裡沒有直接登入的 Proton 帳號，或每個帳號的別名都已列出。請先新增 Proton 帳號（不要透過 Proton Mail Bridge）。

forwarding-open = 開啟

forwarding-server = 伺服器

forwarding-only-for-a-self-hosted-server = 僅適用於自行架設的伺服器。留空則使用 { $default_server }。

forwarding-connecting = 正在連線…
forwarding-loading-proton-addresses = 正在載入你的 Proton 地址和別名…

forwarding-connect = 連線

forwarding-alias = { $count ->
        [one] { $count } 個別名
       *[other] { $count } 個別名
    }

forwarding-to = 寄至 { $email }

forwarding-to-any-mailbox = 寄至任何信箱

forwarding-more = 更多

forwarding-remove-its-aliases-keep-working-picacho = 要移除 { $label } 嗎？其別名仍會繼續運作，但 Picacho 將不再管理它們。

forwarding-remove = 移除

forwarding-a-removed-mailbox = 已移除的信箱

forwarding-any-mailbox = 任何信箱

forwarding-where-the-aliases-mail-arrives-any = 別名郵件送達的位置。選擇「任何信箱」會在每個帳號中尋找。

forwarding-send-as-an-alias-by-choosing = 在「寄件人」中選擇別名，即可以該別名寄信。信件會從 { $mailbox } 寄出，該信箱必須是 { $label } 上已驗證的信箱。

forwarding-only-relays-replies-to-mail-it = { $label } 只會轉送對其轉寄郵件的回覆，無法以別名寄出新郵件。

forwarding-forwards-to = 轉寄至

forwarding-new-alias = 新增別名

forwarding-no-mailbox-here-receives-its-aliases = 這裡還沒有信箱接收它的別名，請在「轉寄至」中選擇一個。

forwarding-cant-write-as-new-mail-and = { $aliases } 無法以{ $count ->
        [one] 自己
       *[other] 自己
    }的名義寫信：新郵件和回覆都會以別名寄出，且在收到和寄出的郵件中，原本顯示其地址的地方都會顯示所用的別名。

forwarding-send-only-as-aliases = 僅以別名寄信

forwarding-no-aliases-yet = 還沒有別名。

forwarding-no-alias-matches = 沒有符合的別名。

forwarding-of-aliases = 第 { $first }–{ $end } 個，共 { $count } 個別名

forwarding-first = « 第一頁

forwarding-previous = ‹ 上一頁

forwarding-page-of = 第 { $page } 頁，共 { $pages } 頁 · { $label }

forwarding-next = 下一頁 ›

forwarding-last = 最後一頁 »

forwarding-a-prefix = { $to_lowercase } 前置字串

forwarding-a-random-prefix = 隨機前置字串

forwarding-creates = 將建立 { $prefix }{ $suffix }

forwarding-creates-with = 將以 { $suffix } 建立 { $random }

forwarding-creates-with-this-domain-only-takes = 將以 { $suffix } 建立 { $random }。此網域僅接受隨機別名。

forwarding-loading-domains = 正在載入網域…

forwarding-default-domain = 預設網域

forwarding-wont-make-more-aliases-on-this = { $label } 在此方案下無法建立更多別名。

forwarding-couldnt-list-domains-new-aliases-use = 無法列出網域：{ $e }。新別名將使用預設網域。

forwarding-try-again = 重試

forwarding-new-alias-2 = 新增別名

forwarding-forwards-to-2 = 轉寄至 { $email }

forwarding-random-prefix = 隨機前置字串

forwarding-creating = 正在建立…

forwarding-create = 建立

forwarding-forward-mail-sent-to-this-alias = 轉寄寄到此別名的郵件

forwarding-off = 關閉

forwarding-own-account = 獨立帳號

forwarding-save = 儲存

forwarding-delete-mail-sent-to-it-will = 要刪除 { $email } 嗎？寄到它的郵件將被拒收。

forwarding-delete = 刪除

forwarding-reverse-aliases = 反向別名

forwarding-refresh = 重新整理

forwarding-writing-to-one-of-these-from = 從你的信箱寫信給其中任一個，會以該別名寄出。它們在此處已部分隱藏；請拷貝後再使用。

forwarding-loading = 正在載入…

forwarding-adding = 正在新增…

forwarding-add = 新增

forwarding-delete-the-contact-its-reverse-alias = 要刪除聯絡人 { $title } 嗎？其反向別名將失效。

forwarding-none-yet-simplelogin-makes-one-for = 目前沒有。{ $label } 會為每位寫信到此別名、或你從此別名寫信給的對象建立一個；若要寫信給新對象，請在上方新增。

forwarding-no-contact-matches = 沒有符合的聯絡人。

forwarding-of-contacts = 第 { $first }–{ $end } 位，共 { $total_shown } 位聯絡人

forwarding-blocked = 已封鎖

forwarding-copy-reverse-alias = 拷貝反向別名

forwarding-copy-reverse-alias-2 = 拷貝反向別名

forwarding-unblock-contact = 解除封鎖聯絡人

forwarding-block-contact = 封鎖聯絡人

forwarding-delete-contact = 刪除聯絡人…

forwarding-contact-deleted = 聯絡人已刪除

forwarding-enter-the-address-you-want-to = 請輸入你要寫信的地址。

forwarding-reverse-alias-for-ready-copied = { $contact } 的反向別名已準備好 · 已拷貝

forwarding-default-recipient = 預設收件人

forwarding-an-alias-needs-at-least-one = 別名至少需要一個信箱。

forwarding-refresh-aliases = 重新整理別名

forwarding-remove-service = 移除服務…

forwarding-copy-address = 拷貝地址

forwarding-add-description = 新增說明…

forwarding-edit-description = 編輯說明…

forwarding-set-display-name = 設定顯示名稱…

forwarding-edit-display-name = 編輯顯示名稱…

forwarding-unpin = 取消釘選

forwarding-pin = 釘選

forwarding-encrypt-with-pgp = 以 PGP 加密

forwarding-hide-reverse-aliases = 隱藏反向別名

forwarding-show-reverse-aliases = 顯示反向別名

forwarding-show-in-its-mailbox = 顯示在其信箱中

forwarding-show-as-its-own-account = 顯示為獨立帳號

forwarding-delete-alias = 刪除別名…

forwarding-delete-address = 刪除地址…

forwarding-the-mailbox-you-write-from = 你寫信所用的信箱
