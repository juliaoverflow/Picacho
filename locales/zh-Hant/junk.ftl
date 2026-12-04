# Picacho in Traditional Chinese: a community translation of locales/en/junk.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

junk-section = 垃圾郵件
junk-filter-on-this-computer = 在這部裝置上過濾垃圾郵件
junk-filter-on-this-computer-caption = 從你移入和移出垃圾郵件的郵件中學習，並將它確定是垃圾郵件的新郵件移到垃圾郵件。即使關閉也會持續學習。
junk-sensitivity = 靈敏度
junk-sensitivity-caption = 它要有多確定，才會將郵件判定為垃圾郵件。
junk-sensitivity-cautious = 保守
junk-sensitivity-balanced = 平衡
junk-sensitivity-aggressive = 積極
junk-spare-known = 絕不將認識的人寄來的郵件判為垃圾郵件
junk-spare-known-caption = 通訊錄中的人，以及你寫過信的人。
junk-mark-read = 將垃圾郵件標示為已讀
junk-reading-what-it-learned = 正在讀取它學到的內容…
junk-taught = 目前已學習 { $spam } 封垃圾郵件和 { $ham } 封正常郵件。
junk-needs-more = 還需要再學習 { $spam } 封垃圾郵件和 { $ham } 封正常郵件後，才會開始判斷。
junk-learning = 正在從這裡的郵件學習…
junk-checking = 正在你的收件匣中尋找垃圾郵件…
junk-forgetting = 正在忘記它學到的內容…
junk-learn-from-mail-here = 從這裡的郵件學習
junk-check-inboxes-now = 立即檢查收件匣
junk-forget-what-it-learned = 忘記它學到的內容…
junk-forget-for-good = 永久忘記
junk-keep-it = 保留
junk-learn-caption = 「從這裡的郵件學習」會將每個帳號的垃圾郵件視為垃圾郵件，並將收件匣中的已讀郵件視為正常郵件。它學到的內容只會留在這部裝置上，並以打亂的指紋而非文字保存。
junk-trained = { $total ->
    [0] 沒有新的內容可學習：這裡的郵件都已學習過。
   *[other] 已從 { $spam } 封垃圾郵件和 { $ham } 封正常郵件學習。
}
junk-couldnt-learn = 垃圾郵件過濾器無法學習：{ $e }
junk-swept = { $count ->
    [0] 在你的收件匣中沒有找到垃圾郵件。
   *[other] 已將 { $shown } 封郵件移到垃圾郵件。
}
junk-couldnt-check = 無法在所有地方移動垃圾郵件：{ $e }
junk-forgotten = 垃圾郵件過濾器已忘記它學到的所有內容。
junk-couldnt-forget = 垃圾郵件過濾器無法忘記：{ $e }
junk-accounts = 垃圾郵件過濾器判斷的帳號
junk-server-headers = 伺服器的垃圾郵件標頭
junk-server-headers-caption = 執行垃圾郵件過濾器的郵件伺服器（SpamAssassin、Rspamd、Microsoft 365）會將判斷結果寫入每封郵件。請只相信你確知有執行過濾器的伺服器：任何人都可以寫入這類標頭。伺服器表示不是垃圾郵件時，絕不會讓郵件免於進入垃圾郵件。
junk-trust-server = 將其垃圾郵件過濾器判為垃圾郵件的郵件移到垃圾郵件
junk-score = 垃圾郵件分數起點
junk-score-caption = 你為 SpamAssassin、Rspamd 和其他分數設定的門檻。Microsoft 的垃圾郵件信賴等級則依其自身標準。
junk-score-servers-own = 伺服器的判斷
junk-score-at-least = { $score } 以上
junk-engine-spamassassin = SpamAssassin
junk-engine-rspamd = Rspamd
junk-engine-microsoft = Microsoft 365 和 Exchange
junk-engine-other = 其他垃圾郵件標記
junk-server-says-spam = 伺服器上的 { $engine } 將這封郵件標示為垃圾郵件。
junk-server-says-spam-score = 伺服器上的 { $engine } 將這封郵件標示為垃圾郵件（分數 { $score }）。
