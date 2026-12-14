# Picacho in Simplified Chinese: a community translation of locales/en/security-keys.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

security-keys-no-reader = 未连接智能卡读卡机或安全密钥。
security-keys-no-pcsc-service = 智能卡服务未在运行（Linux 上为 pcscd）。
security-keys-no-card-in-reader = 读卡机中没有卡片。
security-keys-pcsc-error = 智能卡服务回应了 { $code }。
security-keys-no-pcsc-library = 未安装智能卡服务（{ $error }）。在 Linux 上，请安装 pcsc-lite 并启动 pcscd；在 Flatpak 中，Picacho 需要有权访问该服务。
security-keys-not-on-this-device = 这部设备不支持透过 USB 使用安全密钥。
security-keys-no-pinpad = 不支持自带 PIN 输入键盘的读卡机。
security-keys-insert-the-card = 请连接安全密钥 { $ident }。
security-keys-insert-the-token = 请连接安全密钥或插入智能卡。
security-keys-enter-the-pin = 请输入安全密钥的 PIN。
security-keys-wrong-pin = { $tries ->
        [0] PIN 错误，密钥已将其锁定。请使用 PUK 或管理员 PIN 解除锁定。
        [one] PIN 错误。密钥锁定前还剩 1 次机会。
       *[other] PIN 错误。密钥锁定前还剩 { $tries } 次机会。
    }
security-keys-the-card-refused-the-pin = 安全密钥拒绝了此 PIN。请再次解锁。
security-keys-the-token-refused-the-pin = PIN 错误。每次输入错误都会累计，直到被锁定。
security-keys-the-pin-is-blocked = PIN 已被锁定。请使用密钥本身的工具解除锁定。
security-keys-unlock-to-use = 请解锁安全密钥 { $name } 以使用它。
security-keys-the-card-doesnt-sign = 这个安全密钥没有签章密钥。
security-keys-the-card-holds-another-key = 这个安全密钥中的密钥与添加的不同。请将其移除后重新添加。
security-keys-the-certificate-isnt-the-cards = 该凭证不属于这个安全密钥上的密钥。
security-keys-no-module-there = 在 { $path } 找不到 PKCS#11 模块。
security-keys-module-wont-load = 无法加载 PKCS#11 模块：{ $error }
security-keys-no-identity-on-the-token = 这个安全密钥中没有附带私密密钥、对应电子邮件地址的 S/MIME 凭证。
security-keys-the-key-isnt-on-the-token = 私密密钥已不在安全密钥上。
security-keys-paste-the-certificate = Picacho 在此处、密钥的 URL 或 keys.openpgp.org 上都找不到这把密钥的凭证（其公开密钥）。请使用“导入密钥”导入（从 GnuPG 或你密钥的应用程序导出），然后再次添加安全密钥。
security-keys-no-longer-added = 该安全密钥已不在已添加的列表中。
security-keys-title = 安全密钥
security-keys-none-yet = 尚无安全密钥。你放在 YubiKey、Nitrokey 或智能卡上的密钥会在该设备上签章与解密，永远不会离开它。
security-keys-pin = PIN
security-keys-pin-caption = 安全密钥的 PIN，用于解锁或添加密钥。它只会保存在内存中，闲置 30 分钟或 Picacho 锁定后即清除；输入错误的 PIN 会累计，直到密钥被锁定。
security-keys-pin-placeholder = PIN
security-keys-openpgp-cards = OpenPGP 卡片
security-keys-openpgp-cards-caption = 透过智能卡服务使用的 YubiKey、Nitrokey、Gnuk 和其他 OpenPGP 卡片。你密钥的凭证会在此处、卡片的 URL 或 keys.openpgp.org 上寻找。
security-keys-find-cards = 寻找安全密钥
security-keys-looking = 寻找中…
security-keys-no-new-cards = 没有连接尚未添加的 OpenPGP 卡片。
security-keys-card-facts = { $ident } · { $tries ->
        [one] 剩 1 次 PIN 机会
       *[other] 剩 { $tries } 次 PIN 机会
    }
security-keys-add = 添加
security-keys-added = 已添加 { $name }
security-keys-pkcs11 = PKCS#11 权杖（S/MIME）
security-keys-pkcs11-caption = PKCS#11 模块（例如 OpenSC 或 Yubico 的 ykcs11）可访问智能卡或 YubiKey PIV 上的 S/MIME 凭证。
security-keys-pkcs11-found = PKCS#11 模块（例如 OpenSC 或 Yubico 的 ykcs11）可访问智能卡或 YubiKey PIV 上的 S/MIME 凭证。此处找到：{ $modules }
security-keys-module-placeholder = PKCS#11 模块的路径
security-keys-add-from-token = 添加凭证
security-keys-certificates-added = { $count ->
        [one] 已添加 1 个凭证
       *[other] 已添加 { $count } 个凭证
    }
security-keys-kind-openpgp = OpenPGP 卡片
security-keys-kind-smime = S/MIME 权杖
security-keys-locked = 已锁定
security-keys-unlocked = 已解锁
security-keys-unlock = 解锁
security-keys-unlock-named = 解锁 { $name }
security-keys-lock = 锁定
security-keys-remove = 移除
security-keys-message-needs-key = 这封邮件已加密给你的安全密钥。请输入其 PIN 以阅读。
security-keys-on-key = 位于 { $name }
security-keys-piv-pin-length = PIV PIN 为 6 到 8 个字符。它未被发送，因此没有消耗任何尝试次数。
security-keys-piv-card-refused = PIV 卡拒绝了此操作（{ $code }）。
security-keys-piv-unsupported-key = PIV 卡的密钥类型无法在此用于 S/MIME（可用 1024 到 4096 位的 RSA，或 EC P-256 或 P-384）。
security-keys-piv-yubikey = YubiKey { $serial }
security-keys-piv-card = PIV 卡 { $serial }

security-keys-already-added = 已连接的安全密钥上的证书都已添加。若要添加其他密钥，请先连接它。

security-keys-no-answer = 安全密钥停止响应。

security-keys-connection-lost = 与安全密钥的连接已断开。请重新连接。

security-keys-reader-error = 读卡器报告了一个错误（{ $code }）。

security-keys-reader-unsupported = 不支持此读卡器。支持 YubiKey、Nitrokey 等安全密钥。

security-keys-busy = 安全密钥正忙。请重试。

security-keys-cancelled = 已取消。

security-keys-hold-to-device = 将安全密钥靠近 iPhone 顶部。

security-keys-none-found = 未找到安全密钥。请将其靠近手机或插入，然后重试。

security-keys-none-found-nfc-off = 未找到安全密钥。请插入，或打开 NFC 后将其靠近手机。

security-keys-waiting-hold = 将安全密钥平贴在手机背面，或将其插入。

security-keys-waiting-plug-in = 请插入安全密钥。

security-keys-cancel = 取消

security-keys-openpgp-cards-caption-phone = YubiKey、Nitrokey 及其他 OpenPGP 卡，插入或靠近手机即可使用。密钥的证书会在此处、卡片的 URL 或 keys.openpgp.org 上查找。

security-keys-piv = S/MIME 证书（PIV）

security-keys-piv-caption-phone = YubiKey 的 PIV 或其他 PIV 卡上的 S/MIME 证书，插入或靠近手机即可使用。

security-keys-read-with-key = 使用安全密钥阅读

security-keys-message-needs-tap = 此邮件已加密给你的安全密钥。插入密钥或将其靠近手机即可阅读。
