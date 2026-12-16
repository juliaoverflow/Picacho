# Picacho in Simplified Chinese: a community translation of locales/en/server-extras.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

server-extras-show = 显示
server-extras-save = 保存
server-extras-remove = 移除
server-extras-cancel = 取消
server-extras-edit = 编辑
server-extras-check = 检查
server-extras-folder-notes = 文件夹备注
server-extras-folder-notes-caption = 服务器为此账号的文件夹保存的备注，可在此处或其他邮件应用程序中撰写。
server-extras-no-folder-has-a-note = 没有任何文件夹有备注。
server-extras-junk-filter = 移到垃圾邮件时使用的筛选器
server-extras-junk-filter-caption = 每当邮件被移到垃圾邮件时，服务器上运行的筛选器（以名称指定），例如用来训练服务器垃圾邮件过滤功能的筛选器。
server-extras-junk-filter-now = 每当邮件被移到垃圾邮件时，服务器会运行“{ $script }”。
server-extras-filter-name = 筛选器名称
server-extras-write-the-filters-name = 请先输入筛选器的名称。
server-extras-junk-filter-saved = 现在会对移到垃圾邮件的邮件运行此筛选器。
server-extras-junk-filter-removed = 现在不会对移到垃圾邮件的邮件运行任何筛选器。
server-extras-saved-searches-on-the-server = 服务器上的已保存搜索
server-extras-saved-searches-caption = 保存在此账号服务器上的搜索，其他邮件应用程序也找得到：将您的已保存搜索复制到那里，并从邮件列表的筛选菜单对文件夹运行搜索。
server-extras-copy-to-server = 复制到服务器
server-extras-copied-searches = 已将 { $n } 个搜索复制到服务器。
server-extras-mail-waiting-at-a-relay = 在中继站等候的邮件
server-extras-relay-caption = 适用于自身邮件服务器并非随时连接的域名：其邮件会在此账号的发信服务器上等候。请输入域名，并以逗号分隔。
server-extras-relay-domains-now = 发送给 { $domains } 的邮件会在此账号的发信服务器上等候。
server-extras-relay-domains-saved = 已保存中继域名。
server-extras-ask-to-send-it = 要求发送
server-extras-take-it-now = 立即接收
server-extras-the-relay-is-sending-it = 中继站正在转送等候中的邮件。
server-extras-took-relayed-mail = { $n ->
        [0] 没有等候中的邮件。
       *[other] 已将 { $n } 封邮件接收到收件箱。
    }
server-extras-add-note = 添加备注
server-extras-note = 备注
server-extras-the-server-kept-no-note = 服务器未保存此备注。
server-extras-read-again = 重新读取
server-extras-no-searches-are-kept-on-the-server = 此账号的服务器上尚未保存任何搜索。
server-extras-kept-search-in-menu = 服务器上：{ $name }
server-extras-shared-search-in-menu = 服务器上的共用搜索：{ $name }
server-extras-shared-with-everyone = 与所有人共用
server-extras-the-server-kept-the-search = 服务器未移除此搜索。
server-extras-search-removed-from-the-server = 已从服务器移除“{ $name }”。

server-extras-domain-health-for = { $domain } 的域名状况
server-extras-domain-health-caption = 检查让其他邮件服务器信任你域名的邮件并安全地向其投递的 DNS 记录：SPF、DKIM、DMARC、MX、MTA-STS、DANE、TLS-RPT、BIMI 和你的 Web 密钥目录（WKD）。
server-extras-health-check = 检查项
server-extras-health-result = 结果
server-extras-health-details = 详情
server-extras-health-good = 良好
server-extras-health-weak = 可以更强
server-extras-health-bad = 需要处理
server-extras-health-absent = 未设置
server-extras-health-unknown = 无法检查

server-extras-links-to-your-mail = 指向你邮件的链接

server-extras-links-caption = 服务器为让其他服务器读取你的邮件而生成的链接，例如用于发送大附件。撤销后，所有链接都会失效。

server-extras-revoke-links = 撤销链接

server-extras-links-revoked = 已撤销所有指向你邮件的链接。

server-extras-storage-limits = 存储限额

server-extras-storage-limits-caption = 服务器为此账号保存的邮件量。请输入新的限额（单位 MB），留空表示不限。

server-extras-no-storage-limits = 服务器没有为此账号设置存储限额。

server-extras-whole-account = 整个账号

server-extras-storage-limit-now = { $used } / { $limit }

server-extras-no-storage-limit = 不限

server-extras-set-limit = 设置限额

server-extras-write-a-limit-in-mb = 请以整数形式输入限额（单位 MB）。

server-extras-storage-limit-set = 存储限额已更改。
