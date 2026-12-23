# Picacho in Simplified Chinese: a community translation of locales/en/diagnostics.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

diagnostics-title = 同步诊断
diagnostics-intro = Picacho 与每个账号的服务器之间的连接情况：服务器声明支持的功能（以及定义这些功能的 RFC）、连接如何受到保护，以及最近的同步结果。
diagnostics-no-accounts = 添加账号后即可查看其诊断。
diagnostics-loading = 正在加载…
diagnostics-refresh = 刷新
diagnostics-copy-summary = 复制摘要
diagnostics-summary-copied = 摘要已复制，不含密码、令牌或你的地址
diagnostics-overview = 概览
diagnostics-provider = 服务商
diagnostics-sign-in = 登录
diagnostics-sign-in-password = 密码
diagnostics-sign-in-oauth = 在浏览器中登录（OAuth）
diagnostics-sign-in-kerberos = Kerberos
diagnostics-sign-in-certificate = 客户端凭证
diagnostics-sign-in-app-password = 应用专用密码
diagnostics-last-success = 上次成功同步
diagnostics-never = 从未
diagnostics-last-error = 上次错误
diagnostics-none = 无
diagnostics-runs = 最近的同步和发送
diagnostics-failures = 失败
diagnostics-failing-now = 连续失败
diagnostics-median = 通常同步耗时
diagnostics-slowest = 最慢的同步
diagnostics-servers = 服务器
diagnostics-role-incoming = 收件
diagnostics-role-outgoing = 发件
diagnostics-role-api = 邮件 API
diagnostics-role-identity = { $address } 的发件
diagnostics-role-other = 还连接过
diagnostics-security-tls = TLS
diagnostics-security-starttls = STARTTLS
diagnostics-last-connection = 上次连接
diagnostics-not-connected-yet = 尚未记录到连接。Picacho 下次连接时会记录。
diagnostics-handshake-failed = TLS 握手失败：{ $error }
diagnostics-verified = 凭证已验证
diagnostics-by-exception = 已通过凭证例外接受
diagnostics-client-certificate = 已出示你的客户端凭证
diagnostics-seen = 记录于 { $when }
diagnostics-certificate = 凭证
diagnostics-issued-by = 颁发者：{ $issuer }
diagnostics-valid-until = 有效期至 { $date }
diagnostics-expired = 已于 { $date } 过期
diagnostics-capabilities = 功能
diagnostics-not-heard-yet = 尚不清楚。Picacho 下次登录时会记录。
diagnostics-sasl = 提供的登录方式
diagnostics-detail-greeting = 问候语
diagnostics-detail-before-sign-in = 仅登录前
diagnostics-detail-software = 服务器软件
diagnostics-detail-push = 推送
diagnostics-recent-syncs = 最近的同步
diagnostics-no-runs = 尚无同步记录。
diagnostics-run-sync = 同步
diagnostics-run-send = 发送
diagnostics-run-ok = 完成
diagnostics-run-retried = 尝试了两次
diagnostics-checks = 安全检查
diagnostics-checks-caption = 连接每台服务器以查看其 TLS 和凭证，并向 DNS 查询其 DANE 记录，以及你邮箱域名的 MX、MTA-STS 和 TLS-RPT 记录。除此所需外不发送任何内容：不发送密码，也不发送邮件。
diagnostics-run-checks = 运行检查
diagnostics-checking = 正在检查…
diagnostics-checked-at = 检查于 { $when }
diagnostics-refused = 已拒绝：{ $error }
diagnostics-problems = 问题
diagnostics-chain = 服务器出示的凭证
diagnostics-dnssec-secure = 已用 DNSSEC 签名
diagnostics-dnssec-insecure = 未用 DNSSEC 签名
diagnostics-dnssec-bogus = DNSSEC 验证失败
diagnostics-dane-none = 没有 TLSA 记录
diagnostics-dane-unsigned = 有 TLSA 记录，但未用 DNSSEC 签名，因此无效
diagnostics-dane-bogus = TLSA 记录未通过 DNSSEC 验证
diagnostics-dane-matched = 与服务器的凭证匹配（{ $record }）
diagnostics-dane-mismatch = 没有 TLSA 记录与服务器的凭证匹配
diagnostics-dane-unusable = 没有一条 TLSA 记录属于 DANE 定义的类型
diagnostics-dane-not-compared = 无法查看服务器的凭证以进行比较
diagnostics-domain = 邮箱域名 { $domain }
diagnostics-domain-caption = 其他服务器如何向你投递邮件。
diagnostics-mx = 邮件服务器（MX）
diagnostics-mx-none = 没有 MX 记录
diagnostics-mta-sts-none = 未发布 MTA-STS 策略
diagnostics-mta-sts-no-policy = 已发布 MTA-STS 记录，但找不到其策略
diagnostics-mta-sts-enforce = 强制执行
diagnostics-mta-sts-testing = 仅测试
diagnostics-mta-sts-off = 已关闭
diagnostics-mta-sts-covers-all = 策略列出了所有 MX 主机
diagnostics-mta-sts-uncovered = 策略未列出这些 MX 主机：{ $hosts }
diagnostics-tls-rpt-none = 不要求 TLS 报告
diagnostics-mx-dane-usable = 受 DANE 保护
diagnostics-mx-dane-none = 没有可用的 DANE 记录
diagnostics-rejections = 最近拒绝的凭证
diagnostics-export-title = 诊断包
diagnostics-export-caption = 用于附在错误报告中的 ZIP 文件：本页为每个账号显示的内容、你运行的检查，以及 Picacho 自己的日志消息。不包含密码、令牌、你的地址和姓名、文件夹名称以及任何邮件。
diagnostics-export = 导出已脱敏的诊断包
diagnostics-exported = 诊断包已保存
diagnostics-clear-title = 清除已记录的诊断
diagnostics-clear-caption = 忘记每个账号已记录的同步以及了解到的其服务器信息。此后的同步会重新记录。
diagnostics-clear-body = 每个账号已记录的同步、错误以及了解到的服务器信息都会被忘记。你的邮件和设置不会改变。
diagnostics-clear = 清除
diagnostics-cleared = 已清除记录的诊断

diagnostics-health-mx-null = 不接收邮件（空 MX）
diagnostics-health-spf-none = 没有 SPF 记录：收件方无法判断哪些服务器可以代表此域名发信
diagnostics-health-spf-lookups-ok = DNS 查询：{ $n } 次（收件方最多跟随 10 次）
diagnostics-health-spf-lookups = DNS 查询：{ $n } 次；收件方只跟随 10 次，其余判为失败
diagnostics-health-spf-neutral-all = 以“?all”结尾：其他服务器的邮件为中立，而非失败
diagnostics-health-spf-several = 有多条 SPF 记录：收件方会将其全部判为失败
diagnostics-health-spf-ptr = 使用了“ptr”，收件方被要求不要依赖它
diagnostics-health-spf-no-all = 结尾没有“-all”或“~all”：其他服务器的邮件为中立
diagnostics-health-spf-pass-all = “+all”会让任何服务器通过
diagnostics-health-spf-missing-include = 包含了 { $domain }，但它没有发布 SPF 记录
diagnostics-health-spf-unknown = 收件方无法读取“{ $term }”
diagnostics-health-dkim-none = 未找到 DKIM 密钥（已尝试选择器：{ $n } 个，来自你的邮件、其 DMARC 报告和常用选择器）
diagnostics-health-dkim-broken = { $selector }：无法读取密钥
diagnostics-health-dkim-revoked = { $selector }：已吊销（空密钥）
diagnostics-health-dkim-testing = { $selector }：测试中（t=y），其签名视为未签名
diagnostics-health-dkim-short = { $selector }：{ $bits } 位 RSA 强度不足；请使用 2048 位
diagnostics-health-dkim-key = { $selector }：{ $kind }，{ $bits } 位
diagnostics-health-dkim-reports = 签名失败的报告发送至 { $to }（占失败签名的 { $percent }%）
diagnostics-health-dkim-reports-no-address = _report._domainkey 记录未指明地址（ra=），因此不会发送报告
diagnostics-health-dkim-reports-unusable = _report._domainkey 记录无法读取或存在多条，因此不会发送报告
diagnostics-health-dmarc-none = 没有 DMARC 策略：收件方自行决定如何处理未通过的邮件
diagnostics-health-dmarc-invalid = DMARC 记录没有指定有效策略（p=）
diagnostics-health-dmarc-policy = 对 { $percent }% 未通过的邮件采用“{ $policy }”策略，发布于 { $at }
diagnostics-health-dmarc-policy-at = 采用“{ $policy }”策略，发布于 { $at }
diagnostics-health-dmarc-testing = 处于测试模式（t=y）：接收方会采用低一级的策略
diagnostics-health-dmarc-pct = pct={ $percent } 已不再属于 DMARC：请用 t=y 测试策略
diagnostics-health-dmarc-monitor = “p=none”仅做监测：报告无误后请提升为 quarantine 或 reject
diagnostics-health-dmarc-no-reports = 未要求汇总报告（rua）
diagnostics-health-dmarc-reports = 汇总报告发送至 { $to }
diagnostics-health-dmarc-unauthorized = { $to } 未同意接收此域名的报告，因此收件方不会发送给它
diagnostics-health-tls-rpt = 报告发送至 { $to }
diagnostics-health-bimi-none = 没有 BIMI 记录
diagnostics-health-bimi-not-eligible = 只有 DMARC 策略对 100% 邮件采用 quarantine 或 reject 时才会显示徽标
diagnostics-health-bimi-location = 徽标地址必须是指向 SVG 文件的 HTTPS 链接
diagnostics-health-bimi-no-certificate = 没有商标证书（a=）：没有它，Gmail 和 Apple Mail 不显示徽标
diagnostics-health-bimi-verified = { $holder } 的验证商标证书（VMC），有效期至 { $until }
diagnostics-health-bimi-common = { $holder } 的普通商标证书（CMC），有效期至 { $until }
diagnostics-health-bimi-certificate-failed = 商标证书验证未通过：{ $error }
diagnostics-health-wkd-advanced = 高级方式
diagnostics-health-wkd-direct = 直接方式
diagnostics-health-wkd-key = 为 { $email } 提供密钥 { $fingerprint }（{ $method }）
diagnostics-health-wkd-no-key = 已设置 Web 密钥目录（{ $method }），但没有为 { $email } 提供可用的密钥
diagnostics-health-wkd-none = 没有 Web 密钥目录：联系人无法通过你的域名找到你的 OpenPGP 密钥
diagnostics-health-dnsbl-listed = { $subject } 在 { $list } 上：使用它的收件服务器会拒收其邮件或将其归为垃圾邮件
diagnostics-health-dnsbl-clear = 不在 { $lists } 上
diagnostics-health-dnsbl-checked = 已检查：{ $subjects }
diagnostics-health-dnsbl-unusable = { $lists } 未通过你的 DNS 服务器正确应答，因此未检查
diagnostics-health-dnsbl-nothing = 没有可检查的公网地址
diagnostics-tab = 同步诊断
diagnostics-record = 记录同步诊断
diagnostics-record-caption-off = 关闭：不记录有关你的服务器、连接或同步的任何信息。打开后，可以查看此后服务器支持的功能、连接如何受到保护以及同步结果，并导出用于错误报告的诊断包。
diagnostics-record-caption-on = 打开：Picacho 记录其连接和同步的情况，仅保存在这台电脑上（从不同步）。关闭后会忘记所有记录。
diagnostics-pim = 日历和联系人
diagnostics-pinned = 凭证已验证且与固定值一致
diagnostics-run-drafts = 草稿
diagnostics-run-calendar = 日历
diagnostics-run-contacts = 联系人
diagnostics-dns-reason =
    { $code ->
        [0] 其他错误
        [1] 不支持的 DNSSEC 密钥类型
        [2] 不支持的 DNSSEC 摘要类型
        [3] 过期的应答
        [4] 应答已被策略替换
        [5] 无法检查 DNSSEC
        [6] DNSSEC 验证失败
        [7] DNSSEC 签名已过期
        [8] DNSSEC 签名尚未生效
        [9] 缺少 DNSSEC 密钥
        [10] 缺少 DNSSEC 签名
        [11] DNSSEC 密钥不适用于区域
        [12] 缺少 DNSSEC 证明
        [13] 已记录的错误
        [14] 服务器尚未就绪
        [15] 被服务器运营者屏蔽
        [16] 因外部命令被屏蔽
        [17] 被你要求的过滤器屏蔽
        [18] 不允许查询此服务器
        [19] 名称不存在的过期应答
        [20] 服务器不负责此域名
        [21] 不支持的查询
        [22] 无法连接到域名的名称服务器
        [23] 网络错误
        [24] 域名的数据无法使用
        [25] DNSSEC 签名在生效前就过期
        [26] 查询过早
        [27] 不支持的 NSEC3 迭代次数
        [28] 无法遵循所要求的策略
        [29] 由服务器生成的应答
        [30] 无效的记录类型
        [31] 查询过多
        [32] 配额已用完
        [33] 此域名已关闭 DNSSEC
        [34] 此域名需要更新的 DNS
        [35] 被另一台 DNS 服务器屏蔽
       *[other] 未知原因
    }
diagnostics-dns-says = DNS 服务器的说明：{ $reason }（代码 { $code }）
diagnostics-dns-says-more = DNS 服务器的说明：{ $reason }（代码 { $code }），“{ $text }”

diagnostics-health-caa-none = 没有 CAA “issuemail” 记录：任何证书颁发机构都可以为其地址颁发 S/MIME 证书

# $issuers: certificate authorities, by domain; $at: the domain whose record it is
diagnostics-health-caa-issuers = 根据 { $at }，只有 { $issuers } 可以为其地址颁发 S/MIME 证书

diagnostics-health-caa-nobody = 根据 { $at }，任何证书颁发机构都不能为其地址颁发 S/MIME 证书
