# Picacho in Simplified Chinese: a community translation of locales/en/retention.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

retention-archive-single = 单一文件夹
retention-archive-yearly = 依年份
retention-archive-monthly = 依月份
retention-disposal-trash = 移到垃圾箱
retention-disposal-delete = 永久删除
retention-no-date = 这封邮件没有对应日期的文件夹。
retention-folder-not-made = 服务器没有创建文件夹 { $name }。
retention-not-for-this-mailbox = 无法为这个邮箱设置清理规则。
retention-archiving = 归档
retention-file-archived-mail = 归档已归档的邮件
retention-file-archived-mail-caption = 依年份或月份，归档到归档文件夹内的文件夹（Archive/2026/2026-11），若归档文件夹不能包含文件夹（例如 Gmail），则归档到 Archives 中。
retention-on-closing = Picacho 关闭时
retention-on-closing-caption = 在窗口关闭时清空，最多等待 { $seconds } 秒。到时尚未完成的部分会留待下次。
retention-empty-trash-of = 清空 { $account } 的垃圾箱
retention-empty-spam-of = 清空 { $account } 的垃圾邮件
retention-cleanup = 文件夹清理
retention-cleanup-caption = 规则会每隔几小时移除文件夹中的旧邮件，并向服务器询问所有邮件，而不只是这里的邮件。其他文件夹请在侧边栏中文件夹的菜单里选择“清理规则…”。
retention-cleanup-rule = 清理规则…
retention-rule-title = { $mailbox } · { $account }
retention-edit = 编辑
retention-remove = 移除
retention-add-rule-for = 为 { $account } 添加规则
retention-clean-up-now = 立即清理
retention-cleaning-up = 清理中…
retention-editing = { $mailbox } · { $account } 的清理规则
retention-older-than = 移除早于此时间的邮件
retention-keep-newest = 只保留最新的
retention-never = 永不
retention-keep-all = 全部
retention-days = { $count } 天
retention-years = { $count } 年
retention-removed-mail = 移除的邮件
retention-delete-caption = 会在服务器上永久删除：无法复原。
retention-deleted-for-good-here = 从这里移除的邮件会被永久删除。
retention-spare-starred = 绝不移除已加星标的邮件
retention-spare-unread = 绝不移除未读的邮件
retention-removes-nothing = 这个规则不会移除任何内容：保存后会移除该文件夹的规则。
retention-save = 保存规则
retention-cancel = 取消
retention-too-many-rules = 最多可以有 { $count } 条清理规则。
retention-summary-older = 早于 { $days } 天
retention-summary-keep = 保留最新的 { $shown }
retention-summary-deleted = 永久删除
retention-summary-trashed = 移到垃圾箱
retention-summary-spares-starred = 保留已加星标的
retention-summary-spares-unread = 保留未读的
retention-not-run-yet = 尚未运行。
retention-last-run = 上次运行于 { $when }：{ $count ->
    [0] 没有需要移除的邮件。
   *[other] 已移除 { $shown } 封邮件。
}
retention-last-failed = 上次运行于 { $when }：{ $e }
retention-cleaned-up = { $count ->
    [0] 没有需要清理的内容。
   *[other] 已移除 { $shown } 封邮件。
}
retention-some-failed = { $count } 条清理规则无法运行。其状态会说明原因。
