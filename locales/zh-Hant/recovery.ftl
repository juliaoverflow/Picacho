# Picacho in Traditional Chinese: a community translation of locales/en/recovery.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

recovery-start-over-moves-the-unreadable-database = 「重新開始」會將無法讀取的資料庫移到原位置旁（不會刪除任何內容），並以新的空資料庫開啟 Picacho：請重新新增你的帳號，伺服器上的郵件會重新下載。只儲存在這部裝置上的草稿，以及只有這部裝置保留的郵件（會從伺服器移除郵件的 POP 帳號），仍會留在舊檔案中。
recovery-nothing-was-changed-if-the-system = 沒有任何變更。如果系統鑰匙圈已鎖定，請將它解鎖，或允許 Picacho 使用，然後再試一次。
recovery-quit = 結束
recovery-move-aside-and-start-over = 移開並重新開始
recovery-start-over = 重新開始…
recovery-trying = 嘗試中…
recovery-try-again = 再試一次
recovery-picacho-couldnt-open-its-local-database = Picacho 無法開啟其本機資料庫
recovery-folder = 資料夾：{ $path }

# src/display/recovery.rs: unlocking with a security key.

recovery-keys-plug-in-a-security-key-set-up = 插入為此資料庫設定的安全金鑰並觸碰它（如有要求，請輸入 PIN）。如果一把都沒有，「重新開始」會把資料庫移到原位置旁邊（不會刪除任何內容），並用一個新的空資料庫開啟 Picacho。

recovery-keys-unlock-picacho = 解鎖 Picacho
