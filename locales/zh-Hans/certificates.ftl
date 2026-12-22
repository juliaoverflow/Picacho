# Picacho in Simplified Chinese: a community translation of locales/en/certificates.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

## 读取凭证

trust-not-a-certificate = 这不是 Picacho 能读取的凭证。
trust-no-certificates-in-file = 在这个文件中找不到任何凭证（PEM、DER 或 PKCS#7）。
trust-too-many-in-file = 一个文件最多只能包含 { $n } 张凭证。
trust-file-too-large = { $file } 太大，不可能是凭证文件。
trust-not-an-authority = “{ $name }”不是凭证机构。若要接受单一服务器本身的凭证，请在下方检查该服务器，并信任其凭证。
trust-authority-expired = “{ $name }”已过期，因此无法为任何对象背书。
trust-too-many-authorities = Picacho 最多信任 { $n } 个自己的凭证机构。
trust-too-many-exceptions = Picacho 最多保留 { $n } 个服务器例外。
trust-invalid-host = 请输入服务器的名称或 IP 地址。
trust-invalid-port = 请输入 1 到 65535 之间的连接端口。

## 连接

trust-hint-settings = 若要信任它，请前往“设置 → 网络 → 凭证”
trust-exception-mismatch = { $host }:{ $port } 显示的凭证与你先前为它信任的凭证不同（SHA-256 { $found }）。如果服务器的凭证已更换，请在“设置 → 网络 → 凭证”中重新检查。
trust-exception-unverifiable-with-client-certificate = 你的用户端凭证只会发送给事先通过验证的服务器，而 { $host } 的凭证是以例外方式信任，无法单独验证（已过期，或不是自行签署）；因此未连接。请索取可通过验证的凭证，或在“设置 → 网络 → 凭证”中添加签发该凭证的机构。
trust-no-certificate = 服务器未提供任何凭证。
trust-encrypted-hello-refused = { $host } 拒绝了隐藏其名称的连接（Encrypted Client Hello）。
trust-certificate-changed = { $host } 在第二次连接时显示了不同的凭证；请再试一次
trust-unknown-destination = Picacho 无法判断这个连接是要连到哪个服务器
trust-handshake-failed = 无法创建安全连接：{ $error }
trust-starttls-refused = 服务器未启动加密：{ $said }
trust-starttls-garbled = 服务器在加密前的回应，Picacho 无法理解。
trust-data-before-tls = 服务器在加密开始前发送了非预期的数据。

## 服务器的连接方式

trust-upgrade = 加密
trust-upgrade-none = TLS
trust-upgrade-imap = IMAP STARTTLS
trust-upgrade-pop = POP3 STLS
trust-upgrade-smtp = SMTP STARTTLS
trust-upgrade-sieve = Sieve STARTTLS
trust-upgrade-ldap = LDAP StartTLS

## 凭证的问题

trust-problem-expired = 凭证已过期。
trust-problem-not-yet-valid = 凭证尚未生效。
trust-problem-self-signed = 凭证由自己背书（自行签署），没有受信任的机构为它背书。
trust-problem-unknown-issuer = 凭证是由不受信任的机构所签发，或服务器没有发送中间的凭证机构。
trust-problem-name-mismatch = 凭证所属的名称与这个服务器的名称不符。
trust-problem-other = 凭证无法通过验证：{ $error }

## 设置

trust-authorities = 凭证机构
trust-authorities-explained = Picacho 除了信任系统信任的机构之外，还会信任这里的机构，例如贵公司自己的根凭证。每个机构可以信任用于服务器连接、S/MIME 签章，或两者皆是。系统的信任存放区不会变更。
trust-no-authorities = 无：Picacho 信任系统所信任的凭证机构。
trust-add-authority = 添加凭证机构…
trust-authority-caption = 由 { $issuer } 签发 · 有效期限至 { $until } · { $fingerprint }…
trust-for-connections = 连接
trust-for-smime = S/MIME
trust-show-details = 详细数据
trust-hide-details = 隐藏详细数据
trust-remove = 移除
trust-remove-authority-title = 要停止信任这个凭证机构吗？
trust-remove-authority-body = 只由“{ $name }”背书的服务器和 S/MIME 签署者将不再受到信任。
trust-authorities-added =
    { $n ->
        [0] 这些凭证机构原本就已受到信任。
        [one] 已信任一个凭证机构。
       *[other] 已信任 { $n } 个凭证机构。
    }
trust-authority-added = 已将“{ $name }”信任为凭证机构。
trust-authority-removed = 已不再信任这个凭证机构。
trust-saved = 已保存。
trust-saving = 正在保存…

trust-exceptions = 服务器例外
trust-exceptions-explained = 这些服务器的凭证虽然无法通过验证（例如自行签署的凭证），Picacho 仍会接受。每个例外只适用于一个服务器与连接端口，以及该确切的凭证：如果服务器显示另一张凭证，Picacho 会拒绝连接。
trust-no-exceptions = 无。
trust-exception-caption = { $name } · 有效期限至 { $until } · SHA-256 { $fingerprint }
trust-remove-exception-title = 要移除这个例外吗？
trust-remove-exception-body = Picacho 将再次照常验证 { $host }:{ $port } 的凭证。
trust-exception-added = Picacho 接受 { $host }:{ $port } 的这张凭证。
trust-exception-removed = 已移除这个例外。

trust-examine-title = 检查服务器的凭证
trust-recent-explained = 最近因凭证而被拒绝：
trust-examine-explained = 在信任之前，先查看服务器显示的是哪张凭证，以及为何不受信任。除了启动加密所需的数据外，不会发送任何内容给服务器。
trust-host = 服务器
trust-host-placeholder = mail.example.com
trust-port = 连接端口
trust-examine = 检查
trust-examining = 正在连接…
trust-dismiss = 关闭
trust-close = 关闭
trust-accepted-verified = Picacho 信任这张凭证：它通过了验证。
trust-accepted-exception = Picacho 接受这张凭证：你已为它创建例外。
trust-refused = Picacho 不信任这张凭证：{ $error }
trust-chain = 签发路径：{ $names }
trust-this-certificate = 为此服务器信任这张凭证
trust-its-authority = 信任其凭证机构“{ $name }”
trust-before-trusting = 只信任服务器管理员向你确认过 SHA-256 指纹的凭证。否则，网络上的某人可能正在冒充该服务器，以窃取你的邮件和密码。
trust-subject = 签发给
trust-issuer = 签发者
trust-names = 名称
trust-valid = 有效期间
trust-valid-range = { $from } 至 { $until }
trust-serial = 序号
trust-and-more = ，另有 { $n } 个
trust-managed-connections = 你的组织已信任它用于连接
trust-managed-smime = 你的组织已信任它用于 S/MIME
trust-managed-both = 你的组织已信任它用于连接和 S/MIME

trust-dane-mismatch = { $host }:{ $port } 出示的证书不在其 DANE 记录中，未连接。

trust-dane-records-bogus = { $host }:{ $port } 的 DANE 记录未通过 DNSSEC 校验，未连接。
