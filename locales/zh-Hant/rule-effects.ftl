# Picacho in Traditional Chinese: a community translation of locales/en/rule-effects.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

rule-effects-too-much-sent = 過去一小時內，規則已從 { $email } 寄出 { $count } 封郵件：其餘的會等到下一個小時
rule-effects-template-gone = 規則用來回覆的範本「{ $name }」已不存在：請在「設定 → 規則與版面」中選擇其他範本
rule-effects-command-not-allowed = 這部裝置尚未允許指令「{ $command }」：請在「設定 → 規則與版面」中允許
rule-effects-after-sending-failed = 郵件已寄出，但規則無法完成寄出後的所有操作：{ $error }
rule-effects-encrypted-not-forwarded = 規則不會轉寄加密郵件
rule-effects-too-many-commands = 等待執行的指令太多：這一個已被略過
rule-effects-command-didnt-start = 無法啟動 { $program }
rule-effects-command-took-too-long = { $program } 耗時過長，已被停止

## 擴充功能：以類型化 JSON 接收郵件的程式

rule-effects-extension-not-installed = 這部電腦上沒有安裝擴充功能「{ $id }」
rule-effects-extension-manifest = 無法使用擴充功能「{ $id }」：它的 extension.json 有問題（{ $why }）
rule-effects-extension-not-allowed = 擴充功能「{ $name }」尚未在這部電腦上獲得允許，或在允許之後有變更：請在「設定 → 規則與版面」中允許它
rule-effects-extension-didnt-start = 無法啟動擴充功能「{ $name }」
rule-effects-extension-took-too-long = 擴充功能「{ $name }」花費太久，已被停止
rule-effects-extension-bad-answer = 擴充功能「{ $name }」回應了 Picacho 無法理解的內容
rule-effects-extension-failed = 擴充功能「{ $name }」失敗：{ $detail }
