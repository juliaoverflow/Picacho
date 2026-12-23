# Picacho in Simplified Chinese: a community translation of locales/en/compose-rules.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

compose-rules-method-any = OpenPGP 或 S/MIME

compose-rules-applies-internal = 组织内部

compose-rules-applies-external = 组织外部

compose-rules-applies-everyone = 所有人

compose-rules-and-more = { $names } 等另外 { $more } 个

compose-rules-no-own-openpgp-key = 你没有自己的 OpenPGP 密钥（设置 → 加密）

compose-rules-key-missing = 这里没有 { $address } 的 OpenPGP 密钥

compose-rules-key-expired-on = { $address } 的 OpenPGP 密钥已于 { $date } 过期

compose-rules-key-expired = { $address } 的 OpenPGP 密钥已过期

compose-rules-key-revoked = { $address } 的 OpenPGP 密钥已被吊销

compose-rules-key-unsupported = { $address } 的 OpenPGP 密钥使用 Picacho 不支持的加密方式

compose-rules-key-not-for-encryption = 无法加密到 { $address } 的 OpenPGP 密钥

compose-rules-certificate-missing = 这里没有 { $address } 的 S/MIME 凭证

compose-rules-certificate-expired-on = { $address } 的 S/MIME 凭证已于 { $date } 过期

compose-rules-certificate-expired = { $address } 的 S/MIME 凭证已过期

compose-rules-certificate-revoked = { $address } 的 S/MIME 凭证已被吊销

compose-rules-key-expires-before-sending = { $address } 的 OpenPGP 密钥将于 { $date } 过期，早于这封邮件的发送时间：除非事先续期，否则它不会发出。

compose-rules-certificate-expires-before-sending = { $address } 的 S/MIME 凭证将于 { $date } 过期，早于这封邮件的发送时间：除非事先续期，否则它不会发出。

compose-rules-blocked = 未发送：规则“{ $rule }”要求加密发给 { $who } 的邮件，但{ $reasons }。没有任何内容以未加密形式发出。

compose-rules-blocked-conflict = 规则“{ $openpgp_rule }”要求对 { $openpgp_address } 使用 OpenPGP，规则“{ $smime_rule }”要求对 { $smime_address } 使用 S/MIME：一封邮件不能同时两者兼顾。请分别发送。

composer-rules-encryption-required = 加密保持开启：规则“{ $rule }”要求对 { $who } 加密。

composer-rules-kind-required = 规则“{ $rule }”要求使用 { $kind } 加密。

composer-rules-plain-doubt = 规则“{ $rule }”要求对这些收件人使用纯文字，但这封邮件带有格式。

composer-rules-looking-up-keys = 正在查找收件人的 OpenPGP 密钥…

composer-rules-cant-encrypt = 规则“{ $rule }”要求加密发给 { $who } 的邮件，但{ $reasons }。在此之前无法发送。

composer-rules-encrypted = 按照规则“{ $rule }”对 { $who } 的要求，使用 { $kind } 加密。

composer-rules-encrypted-preferred = 按照规则“{ $rule }”的偏好进行加密。

composer-rules-prefers-encryption = 规则“{ $rule }”偏好加密，但并非每位收件人在这里都有密钥或凭证。

composer-rules-formatted = 格式化（规则“{ $rule }”）

composer-rules-plain = 纯文字（规则“{ $rule }”）

composer-rules-signature = 来自规则“{ $rule }”的签名档

composer-rules-no-signature = 无签名档（规则“{ $rule }”）

recipient-rules-title = 收件人规则

recipient-rules-explained = 为特定的人、域名或发件人选择格式、签名档或加密方式。对每位收件人，由第一条有所规定的规则决定；发给多人的邮件会遵循所有规则：只要有规则要求就用纯文字，只要有规则强制就加密。

recipient-rules-add = 添加规则

recipient-rules-new-rule = 新规则

recipient-rules-edit-rule = 编辑规则

recipient-rules-name-placeholder = 名称（可选），例如：内核邮件列表

recipient-rules-patterns-placeholder = 地址和域名，例如：lists.kernel.org, legal@example.com

recipient-rules-patterns-caption = 域名也包括其子域名。用逗号或空格分隔。

recipient-rules-organization-caption = 内部指组织的域名（见上方“发送”），未设置时指你的地址所在的域名。

recipient-rules-everyone-caption = 在下方选择一个发件人后，这将成为该邮箱自己的默认设置。

recipient-rules-applies-to = 适用于

recipient-rules-applies-listed = 这些地址和域名

recipient-rules-from = 发件人

recipient-rules-every-sender = 所有邮箱

recipient-rules-removed-account = 已移除的账户

recipient-rules-as-usual = 照常

recipient-rules-format-plain = 纯文字

recipient-rules-format-formatted = 格式化

recipient-rules-signature-none = 无签名档

recipient-rules-signature-own = 此签名档

recipient-rules-signature-placeholder = 签名档，使用 Markdown 或 HTML

recipient-rules-encryption = 加密

recipient-rules-encryption-prefer = 尽可能

recipient-rules-encryption-require = 始终

recipient-rules-encryption-prefer-caption = 只要每位收件人的密钥或凭证都在这里就加密；否则照常发送。

recipient-rules-encryption-require-caption = 绝不以未加密形式发送：只要有收件人的密钥缺失、过期或被吊销，邮件就无法发送。

recipient-rules-method = 类型

recipient-rules-cancel = 取消

recipient-rules-save = 保存规则

recipient-rules-saved = 已保存规则“{ $name }”

recipient-rules-edit = @编辑规则

recipient-rules-remove = @移除规则

recipient-rules-move-up = @上移

recipient-rules-move-down = @下移

recipient-rules-turned-on = 规则已开启

recipient-rules-too-many = 最多只能有 { $most } 条规则

recipient-rules-not-addresses = 这些不是地址或域名：{ $words }

recipient-rules-needs-recipients = 请至少添加一个地址或域名

recipient-rules-needs-signature = 请填写此规则使用的签名档

recipient-rules-does-nothing = 请为此规则选择格式、签名档或加密方式

recipient-rules-effect-prefers = 尽可能使用 { $kind } 加密

recipient-rules-effect-requires = 始终使用 { $kind } 加密

recipient-rules-effect-from = 发件人：{ $sender }

compose-rules-revocation-unchecked = 无法用颁发者的吊销列表检查 { $address } 的 S/MIME 凭证（{ $why }）

composer-rules-revocation-checked-when-sent = 发送时会用颁发者的吊销列表检查 { $address } 的 S/MIME 凭证：若无法检查，邮件就不会发出。

composer-rules-revocation-unknown = 这里还没有涵盖 { $address } 的 S/MIME 凭证的吊销列表（{ $why }）：发送时会获取其颁发者的列表。

recipient-rules-check-revocation = 仅在可以检查吊销时

recipient-rules-check-revocation-caption = 使用 S/MIME 时：只有在颁发者当前的吊销列表确认每位收件人的凭证未被吊销后才发送。

recipient-rules-effect-revocation = 已检查吊销
