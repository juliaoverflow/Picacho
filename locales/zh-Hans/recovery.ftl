# Picacho in Simplified Chinese: a community translation of locales/en/recovery.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

recovery-start-over-moves-the-unreadable-database = “重新开始”会将无法读取的数据库移到原位置旁（不会删除任何内容），并以新的空数据库打开 Picacho：请重新添加你的账号，服务器上的邮件会重新下载。只保存在这部设备上的草稿，以及只有这部设备保留的邮件（会从服务器移除邮件的 POP 账号），仍会留在旧文件中。
recovery-nothing-was-changed-if-the-system = 没有任何变更。如果系统钥匙圈已锁定，请将它解锁，或允许 Picacho 使用，然后再试一次。
recovery-quit = 结束
recovery-move-aside-and-start-over = 移开并重新开始
recovery-start-over = 重新开始…
recovery-trying = 尝试中…
recovery-try-again = 再试一次
recovery-picacho-couldnt-open-its-local-database = Picacho 无法打开其本机数据库
recovery-folder = 文件夹：{ $path }

# src/display/recovery.rs: unlocking with a security key.

recovery-keys-plug-in-a-security-key-set-up = 插入为此数据库设置的安全密钥并触碰它（如有要求，请输入 PIN）。如果一把都没有，“重新开始”会把数据库移到原位置旁边（不会删除任何内容），并用一个新的空数据库打开 Picacho。

recovery-keys-unlock-picacho = 解锁 Picacho
