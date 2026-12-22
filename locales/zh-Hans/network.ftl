# Picacho in Simplified Chinese: a community translation of locales/en/network.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

## 透过代理服务器连接

sync-proxy-connection-failed = 连接失败：{ $error }
sync-proxy-auth-required = 代理服务器要求用户名和密码
sync-proxy-auth-rejected = 代理服务器不接受这组用户名和密码
sync-proxy-refused = 代理服务器拒绝了连接：{ $reason }
sync-proxy-garbled = Picacho 无法理解代理服务器的回应
sync-proxy-unsendable = 无法将服务器的名称或认证数据发送给代理服务器
sync-proxy-closed-early = 代理服务器关闭了连接
sync-proxy-timed-out = 逾时
sync-proxy-proxy-unresolved = 无法解析代理服务器的名称
sync-proxy-unresolved = 无法解析 { $host }
sync-proxy-inside = { $host } 会连到这部设备或其网络，而这个连接不得连到那里
sync-proxy-could-not-connect = 无法连接到 { $host }:{ $port }：{ $error }
sync-proxy-proxied-inside = 未透过代理服务器连接到 { $host }，因为它可能连到这部设备或其网络（请见设置 → 阅读）
sync-proxy-through-failed = 无法透过代理服务器 { $proxy } 连接到 { $host }:{ $port }：{ $error }
sync-proxy-unsupported = 代理服务器 { $proxy } 是透过 TLS 连接，而邮件连接无法使用这种方式

## SOCKS 回应（RFC 1928）

sync-proxy-socks-general-failure = 一般失败
sync-proxy-socks-not-allowed = 依其规则不允许
sync-proxy-socks-network-unreachable = 网络无法连接
sync-proxy-socks-host-unreachable = 服务器无法连接
sync-proxy-socks-connection-refused = 服务器拒绝了连接
sync-proxy-socks-ttl-expired = 连接在途中逾期
sync-proxy-socks-command-not-supported = 不支持连接
sync-proxy-socks-address-not-supported = 不支持这种地址
sync-proxy-socks-code = 回应 { $code }

## 代理服务器自动设置（PAC）文件

sync-proxy-pac-bad-url = PAC 文件的地址必须以 http://、https:// 或 file:// 开头。
sync-proxy-pac-too-large = PAC 文件超过 1 MB。
sync-proxy-pac-unreadable = PAC 文件不是有效的 JavaScript：{ $error }
sync-proxy-pac-no-function = PAC 文件没有 FindProxyForURL 函数。
sync-proxy-pac-too-slow = PAC 文件回应的时间太久。
sync-proxy-pac-timed-out = PAC 文件未能及时回应。
sync-proxy-pac-busy = PAC 文件正忙于回应其他要求。
sync-proxy-pac-wedged = PAC 文件已停止回应。
sync-proxy-pac-stopped = PAC 文件的工作进程已停止。
sync-proxy-pac-failed = 无法使用 PAC 文件：{ $error }

## 设置的检查

sync-proxy-problem-host = 请输入代理服务器的服务器名称或地址。
sync-proxy-problem-port = 请输入代理服务器的连接端口（1–65535）。
sync-proxy-problem-user = 用户名太长，或含有代理服务器无法接受的字符（HTTP 代理服务器的用户名不能含有冒号）。
sync-proxy-problem-password = 密码太长（最多 255 字节），或含有换行。
sync-proxy-problem-tor-host = 请输入 Tor 监听的地址，例如 127.0.0.1。
sync-proxy-problem-tor-port = 请输入 Tor 的 SOCKS 连接端口：9050，Tor Browser 则是 9150。
sync-proxy-problem-pac-url = 请输入 PAC 文件的地址，以 http://、https:// 或 file:// 开头。
sync-proxy-problem-bypass = 要直接连接的服务器列表太长，或含有换行或其他控制字符。

## 设置的测试

sync-proxy-test-through = 已透过 { $proxy } 连接到 { $server }。
sync-proxy-test-direct = 已直接连接到 { $server }（这些设置不会对它使用代理服务器）。
sync-proxy-test-reached = 已连上 { $proxy } 的代理服务器。请添加账号，以测试透过它的完整连接。
sync-proxy-test-unreachable = 无法连上 { $proxy } 的代理服务器：{ $error }
sync-proxy-test-pac-loaded = 已加载 PAC 文件。请添加账号，以测试透过它的完整连接。
sync-proxy-test-nothing = 这些设置没有使用自己的代理服务器。

## 设置 → 网络

network-proxy = 代理服务器
network-explained = Picacho 对网络服务的连接，以及（除非你关闭）对邮件服务器的连接，都可以透过代理服务器。这部设备上的服务器（例如 Proton Mail Bridge）一律直接连接。
network-mode-system = 系统
network-mode-direct = 不使用代理服务器
network-mode-manual = 手动
network-mode-tor = Tor
network-mode-pac = 自动（PAC）
network-system-web = 网页要求使用系统的代理服务器：{ $proxy }。
network-system-web-none = 系统没有为网页要求设置代理服务器。
network-system-mail = 邮件服务器使用 ALL_PROXY 中的代理服务器：{ $proxy }。
network-system-mail-none = 邮件服务器直接连接：未设置适用所有通信协定的 ALL_PROXY（HTTP_PROXY 和 HTTPS_PROXY 仅用于网页要求）。
network-direct-explained = 无论系统的代理服务器设置为何，每个服务器都直接连接。
network-kind = 类型
network-host = 服务器
network-host-placeholder = proxy.example.com
network-port = 连接端口
network-user = 用户名
network-password = 密码
network-optional = 选填
network-password-kept = 已保存密码；留空即可保留。
network-password-forgotten = 保存时会清除已保存的密码。
network-forget-password = 清除密码
network-keep-password = 保留密码
network-remote-dns = 透过代理服务器查找名称
network-remote-dns-caption = 由代理服务器寻找每个服务器的地址，因此这部设备的 DNS 不会得知 Picacho 连接到哪些服务器。
network-bypass = 直接连接到
network-bypass-caption = 不经过代理服务器的服务器，以逗号分隔：名称（名称也涵盖其子域名）、地址或范围（例如 10.0.0.0/8），以及代表不含点的名称的 <local>。
network-bypass-placeholder = intranet.example.com, 10.0.0.0/8, <local>
network-mail-too = 用于邮件服务器
network-mail-too-caption = IMAP、POP3、SMTP 和 ManageSieve 也会透过代理服务器连接，而不只是网页要求。HTTP 代理服务器必须允许对邮件连接端口使用 CONNECT。
network-tor-explained = Tor 必须在这部设备上运行。每个连接都会经过它，每个服务器各走独立的线路，而且不会绕过它：如果 Tor 没有运行，就无法连接。
network-tor-host = Tor 的地址
network-tor-port = SOCKS 连接端口
network-tor-port-caption = Tor 服务为 9050，Tor Browser 为 9150。
network-tor-privacy = 使用 Tor 时，Picacho 不会自行查找名称，因此不会检查发件人的 DKIM、SPF 和 DMARC 记录，也不会检查服务器的 DANE 记录。
network-pac-url = PAC 文件地址
network-pac-url-caption = 你的网络所使用的代理服务器自动设置档（通常是 wpad.dat），地址为 http://、https:// 或 file://。一律直接截取。
network-pac-credentials = 对于 PAC 文件指定、且会询问连接者身份的代理服务器：
network-pac-last-error = PAC 文件上次失败：{ $error }。在它恢复正常前，Picacho 会直接连接。
network-test = 测试
network-testing = 正在测试…
network-save = 保存
network-saving = 正在保存…
network-saved = 已保存网络设置。

sync-proxy-kerberos-not-through-tor = Kerberos 登录无法透过 Tor：系统的 Kerberos 会自行联系你的领域服务器，而这会绕过 Tor。请在设置 → 网络中选择其他设置，或以其他方式登录。
network-kerberos-tor = 以 Kerberos 登录的账号不会透过 Tor 连接：系统的 Kerberos 会绕过 Tor 联系你的领域服务器。
network-kerberos-direct = Kerberos 登录会依系统的 Kerberos 设置（krb5.conf，或 Windows 域名）询问你的领域服务器，而不是透过这个代理服务器；邮件服务器本身仍会透过它。
sync-proxy-pac-stopped-running = PAC 文件已被停止：它运行太久或使用太多内存。
sync-proxy-pac-no-process = 无法启动运行 PAC 文件的处理程序：{ $error }

## 账号自己的网络设置

network-applies-to = 设置对象
network-applies-to-profile = 所有账号（设置档）
network-account-own = { $account }（自己的设置）
network-account-explained = { $account } 可以不按设置档，而用自己的方式连接：透过 Tor 或自己的代理服务器，或直接连接它的服务器，其他账号则继续使用设置档的设置。
network-accounts-own = 有自己设置的账号：{ $accounts }。
network-mode-profile = 跟随设置档
network-account-follows = { $account } 使用设置档的设置（{ $mode }）。
network-account-everything = 这个账号的所有连接都走这条路：连接邮件服务器以及网页请求。
network-proton-push-tor = Proton Mail 的推送通知不会透过 Tor 送达：它们经由 Firebase 自己的连接送达，会绕过 Tor。Picacho 会改为检查新邮件。
sync-proxy-proton-push-not-through-tor = Proton Mail 的推送通知无法透过 Tor：它们经由 Firebase 自己的连接送达，会绕过 Tor。Picacho 会改为检查新邮件。
sync-proxy-webview-cannot-follow = Proton 想确认是你本人，但在这里无法用这些网络设置显示它的验证：它的窗口不能使用要求密码的代理服务器，在这个系统上也不能使用任何代理服务器。请在设置 → 网络中选择其他设置来登录，然后再改回这个设置。
network-set-by-organization = Picacho 的连接方式由你的组织设定，因此无法在此变更这些设置。
network-organization-default = 你的组织建议了这些设置；保存你自己的设置会取代它们。

network-doh-explained = 通过加密服务查询服务器名称，让你的网络看不到 Picacho 连接了哪些服务器。

network-doh-service = 服务

network-doh-off = 关闭（系统 DNS）

network-doh-custom = 自定义

network-doh-address = 地址

network-doh-address-caption = 服务的 https 地址，例如 https://dns.example/dns-query。

network-doh-tor = 开启 Tor 时，由 Tor 查询名称。

network-encrypted-dns = 加密 DNS

network-dns-protocol = 协议

network-dns-over-https = DNS over HTTPS

network-dns-over-tls = DNS over TLS

network-dot-address-caption = 服务名称，端口不是 853 时附上端口，如 dns.example 或 dns.example:853。

network-dns-over-quic = DNS over QUIC

network-doh-network = 我的网络的 DNS 服务器

network-doh-network-caption = 网络的 DNS 服务器支持时加密，否则与“关闭”时一样查询。

network-dns-now-checking = 正在检查你的网络支持什么…

network-dns-now-encrypted = 目前已加密：由你的网络的 DNS 服务器（{ $resolver }）通过 { $protocol } 查询。

network-dns-now-not-offered = 目前未加密：你的网络的 DNS 服务器没有提供 Picacho 可用的加密连接。

network-dns-now-unverified = 目前未加密：你的网络的 DNS 服务器提供加密，但 Picacho 无法确认该服务器确实属于它。

network-dns-now-local = 目前 Picacho 未加密：由这台电脑上的 DNS 服务器应答，Picacho 无法判断它是否加密。
