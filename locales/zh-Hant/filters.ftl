# Picacho in Traditional Chinese: a community translation of locales/en/filters.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

filters-text-to-look-for = 要尋找的文字
filters-header-name = 標頭名稱
filters-address-reason-or-label = 地址、原因或標籤
filters-out-of-office = 不在辦公室
filters-im-away-until-monday-and-will = 我到星期一才會回來，屆時再回覆你。
filters-2026-12-20-optional = 2026-12-20（選填）
filters-2026-12-31-optional = 2026-12-31（選填）
filters-type-what-the-filter-looks-for = 請輸入篩選器要尋找的內容。
filters-choose-what-the-filter-does = 請選擇篩選器要執行的動作。
filters-name-the-header-the-filter-looks = 請填寫篩選器要檢查的標頭名稱。
filters-enter-the-address-mail-is-sent = 請輸入要轉寄郵件的地址。
filters-write-why-mail-is-refused = 請填寫拒收郵件的原因。
filters-name-the-label = 請填寫標籤名稱。
filters-filters-saved-on-the-server = 儲存在伺服器上的篩選器
filters-from-the-server = 來自伺服器：{ $t }
filters-server-administrator = 伺服器管理員：{ $t }
filters-this-server-also-offers-this-mailbox = 這個伺服器也提供透過 JMAP（{ $host }）存取此信箱，同步更快，而且變更會即時推送。
filters-made-while-offline-will-reach-the = { $count ->
        [one] 離線時所做的一項變更
       *[other] 離線時所做的 { $shown } 項變更
    }會在下次連線時送到伺服器。
filters-asking-the-server = 正在詢問伺服器…
filters-asking-the-server-for-its-filters = 正在向伺服器詢問篩選器…
filters-this-server-doesnt-offer-filters-managesieve = 這個伺服器不提供篩選器（ManageSieve）。
filters-try-again = 重試
filters-archive = 封存
filters-spam = 垃圾郵件
filters-trash = 垃圾桶
filters-keep-in-the-inbox = 保留在收件匣
filters-move-to = 移至 { $folder }
filters-mark-as-read = 標示為已讀
filters-send-a-copy-to = 寄一份拷貝給 { $to }
filters-send-on-to = 轉送給 { $to }
filters-label = 加上標籤「{ $l }」
filters-header = 標頭 { $header }
filters-has-picacho-can-show = 「{ $other }」有 { $n ->
        [one] { $n } 個篩選器
       *[other] { $n } 個篩選器
    }可由 Picacho 顯示{ $left_out ->
        [0] {""}
       *[other] ，另有 { $left_out } 個無法顯示
    }。
filters-edit-them-here = 在此編輯
filters-keep-running = 繼續執行「{ $other }」
filters-another-apps-filters-are-on-picachos = 另一個應用程式的篩選器已啟用。Picacho 的篩選器可以先執行它們，讓兩者都生效。
filters-another-apps-filters-are-on-this = 另一個應用程式的篩選器（「{ $other }」）已啟用。這個伺服器只能執行一組篩選器，所以儲存 Picacho 的篩選器會關閉它們。
filters-no-filters-yet-mail-arriving-on = 尚無篩選器。送達伺服器的郵件會由篩選器分類，即使 Picacho 已關閉也一樣。
filters-then-stop = 然後停止
filters-then-continue = 然後繼續
filters-remove-filter = @移除篩選器
filters-filters = 篩選器
filters-delete = 刪除
filters-star = 加上星號
filters-mark-read = 標示為已讀
filters-label-2 = 標籤
filters-send-on = 轉送
filters-refuse = 拒收
filters-move-to-folder = 移至資料夾
filters-new-filter-when = 新增篩選器：當
filters-make-a-folder-in-the-sidebar = 請先在側邊欄建立資料夾；篩選器會將郵件移入帳號本身的資料夾。
filters-add-filter = 新增篩選器
filters-vacation-reply = 休假回覆
filters-the-server-answers-mail-to-this = 你不在時，伺服器會回覆寄到此帳號的郵件，每位寄件人只回覆一次。
filters-the-server-answers-mail-to-this-2 = 你不在時，伺服器會回覆寄到此帳號各個地址的郵件，在下方選定的天數內，每位寄件人只回覆一次。
filters-subject = 主旨
filters-message = 訊息
filters-answer-each-sender-once-every = 每位寄件人每隔多久回覆一次
filters-day = 1 天
filters-3-days = 3 天
filters-week = 1 週
filters-2-weeks = 2 週
filters-only-between = 僅限期間
filters-leave-empty-to-answer-from-now = 留空表示從現在起回覆，直到你關閉為止。
filters-picachos-filters-are-on-for-this = 此帳號已啟用 Picacho 的篩選器。
filters-save-to-turn-these-filters-on = 儲存即可啟用這些篩選器。
filters-saving = 正在儲存…
filters-save-filters = 儲存篩選器

## 篩選器清單
filters-act-star = 加上星號
filters-act-delete = 刪除
filters-act-refuse = 拒收
filters-kept-as-they-are = { $n ->
        [one] 其他地方建立的 { $n } 個篩選器內容超出 Picacho 篩選器能表達的範圍，會保持原樣。
       *[other] 其他地方建立的 { $n } 個篩選器內容超出 Picacho 篩選器能表達的範圍，會保持原樣。
    }
filters-test = { $field }{ $negate ->
        [yes] { $matching ->
            [contains] 不包含
            [is] 不等於
            [matches] 不符合
           *[pattern] 不符合樣式
        }
       *[no] { $matching ->
            [contains] 包含
            [is] 為
            [matches] 符合
           *[pattern] 符合樣式
        }
    }「{ $text }」
filters-test-larger = { $negate ->
        [yes] 不大於 { $kb } KB
       *[no] 大於 { $kb } KB
    }
filters-test-smaller = { $negate ->
        [yes] 不小於 { $kb } KB
       *[no] 小於 { $kb } KB
    }
filters-test-attachment = { $negate ->
        [yes] 沒有附件
       *[no] 有附件
    }
filters-rule = { $tests }：{ $what }
filters-and = 且
filters-or = 或
filters-then = 則
filters-add-test = 新增條件
filters-add-action = 新增動作
filters-all-tests = 符合所有條件
filters-any-test = 符合任一條件
filters-remove-part = 移除「{ $part }」
filters-one-folder-per-filter = 一個篩選器只能將郵件移入一個資料夾
filters-two-folders = 將郵件移入兩個資料夾
filters-two-redirects = 將郵件轉送給兩個地址
filters-these-tests-together = 這些條件同時成立
filters-any-of-these-tests = 這些條件中的任何一個
filters-write-filters-as = 篩選器的撰寫方式
filters-write-filters-as-caption = 規則在這裡建立。指令碼是手寫的 Sieve，用來處理規則無法表達的情況：變數、通知、垃圾郵件分數，以及伺服器的其他擴充功能。
filters-mode-rules = 規則
filters-mode-script = 指令碼
filters-script = 指令碼
filters-script-caption = Sieve（RFC 5228）。Picacho 會檢查其語法與所需的擴充功能；其餘部分由伺服器在檢查或儲存時驗證。
filters-script-placeholder = require "fileinto";
filters-server-extensions = 此伺服器的 Sieve 擴充功能：{ $list }
filters-server-didnt-list-extensions = 此伺服器未說明支援哪些 Sieve 擴充功能。
filters-script-replaces-other = 「{ $other }」已啟用。儲存此指令碼會將其關閉，除非指令碼有引入它。
filters-start-from = 以「{ $other }」為起點
filters-check-script = 檢查指令碼
filters-checking-script = 正在檢查…
filters-script-checked = 伺服器未在指令碼中發現錯誤。
filters-script-checked-with-warnings = 伺服器未在指令碼中發現錯誤，但有警告：{ $warnings }
filters-script-checked-here = Picacho 未在指令碼中發現錯誤。這個伺服器本身無法檢查指令碼；儲存後即可看到伺服器的處理結果。
filters-script-saved-with-warnings = 伺服器已儲存指令碼，但有警告：{ $warnings }
filters-script-cant-be-read-as-rules = 無法將此指令碼解讀為規則。切換成規則後會從空白開始。
filters-script-parts-would-be-lost = { $n ->
        [one] 指令碼中有一個部分無法顯示為規則，將會遺失。
       *[other] 指令碼中有 { $n } 個部分無法顯示為規則，將會遺失。
    }
filters-keep-the-script = 保留指令碼
filters-switch-anyway = 仍要切換
filters-not-made-from-what-was-done-offline = 離線時所做的下列變更未完成：
filters-dismiss = 關閉
filters-filters-will-be-saved-on-the-server = 篩選器會在下次連線時儲存到伺服器

filters-switch-to-jmap = 切換到 JMAP

filters-server-reply = 伺服器上設定的自動回覆

filters-server-reply-on = 已開啟。

filters-server-reply-between = 從 { $from } 到 { $until } 開啟。

filters-server-reply-until = 開啟至 { $until }。

filters-server-reply-subject = 主旨：{ $subject }

filters-server-reply-edit-here = 在此編輯

filters-server-reply-turn-off = 關閉

filters-vacation-formatted = 含格式的版本

filters-vacation-formatted-caption = 會顯示格式的郵件應用程式收到的是這個版本，而不是文字。只變更文字時，會根據文字重新產生此版本；清空它則只寄出文字。

filters-vacation-html-placeholder = <p>我週一前不在。</p>

filters-add-to-calendar = 加入行事曆

filters-act-calendar = 將邀請加入行事曆

filters-act-calendar-with = 將邀請加入行事曆（{ $options }）

filters-act-calendar-updates-only = 僅限已有的活動

filters-act-calendar-public-events = 也包括沒有邀請的活動

filters-act-calendar-delete-cancelled = 移除已取消的活動

filters-calendar-updates-only = 僅更新已有的活動

filters-calendar-public-events = 也包括沒有邀請的活動

filters-calendar-delete-cancelled = 移除已取消的活動

filters-calendar-caption = 僅用於你信任的寄件者：伺服器會直接變更你的行事曆，不會詢問。

filters-test-address-book = { $negate ->
        [yes] { $field }不在通訊錄中
       *[no] { $field }在通訊錄中
    }

filters-test-list = { $negate ->
        [yes] { $field }不在清單「{ $list }」中
       *[no] { $field }在清單「{ $list }」中
    }

filters-address-book-caption = 郵件伺服器為此帳號保存的通訊錄，可能與 Picacho 的聯絡人不同。

filters-notify = 通知

filters-act-notify = 通知 { $to }

filters-act-notify-with = 通知 { $to }，主旨為「{ $text }」

filters-notify-subject = 主旨（選填）

filters-notify-caption = 每收到一封郵件，伺服器就會向此地址寄一封簡短郵件。未填寫主旨時，使用原郵件的主旨。

filters-no-failure-notices = 不傳送失敗通知

filters-no-failure-notices-caption = 如果郵件無法送達此地址，不會通知任何人。

filters-act-without-failure-notices = { $action }，不傳送失敗通知

# A filter's action, on a button
filters-snooze = 延後

filters-snooze-time = 時間，例如 08:00

filters-snooze-caption = 郵件會在「已延後」中等到所選日子的這個時間；不選日子則每天都可以。如果也選了資料夾，郵件會回到那裡。

# Lowercase: part of a sentence describing a filter. $time: a time of day, "08:00"
filters-act-snooze = 延後至 { $time }

# $days: short weekday names, "Mon, Tue"
filters-act-snooze-days = 延後至 { $time }（{ $days }）
