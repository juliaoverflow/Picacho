# Picacho in Traditional Chinese: a community translation of locales/en/security-keys.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

security-keys-no-reader = 未連接智慧卡讀卡機或安全金鑰。
security-keys-no-pcsc-service = 智慧卡服務未在執行（Linux 上為 pcscd）。
security-keys-no-card-in-reader = 讀卡機中沒有卡片。
security-keys-pcsc-error = 智慧卡服務回應了 { $code }。
security-keys-no-pcsc-library = 未安裝智慧卡服務（{ $error }）。在 Linux 上，請安裝 pcsc-lite 並啟動 pcscd；在 Flatpak 中，Picacho 需要有權存取該服務。
security-keys-not-on-this-device = 這部裝置不支援透過 USB 使用安全金鑰。
security-keys-no-pinpad = 不支援自帶 PIN 輸入鍵盤的讀卡機。
security-keys-insert-the-card = 請連接安全金鑰 { $ident }。
security-keys-insert-the-token = 請連接安全金鑰或插入智慧卡。
security-keys-enter-the-pin = 請輸入安全金鑰的 PIN。
security-keys-wrong-pin = { $tries ->
        [0] PIN 錯誤，金鑰已將其鎖定。請使用 PUK 或管理員 PIN 解除鎖定。
        [one] PIN 錯誤。金鑰鎖定前還剩 1 次機會。
       *[other] PIN 錯誤。金鑰鎖定前還剩 { $tries } 次機會。
    }
security-keys-the-card-refused-the-pin = 安全金鑰拒絕了此 PIN。請再次解鎖。
security-keys-the-token-refused-the-pin = PIN 錯誤。每次輸入錯誤都會累計，直到被鎖定。
security-keys-the-pin-is-blocked = PIN 已被鎖定。請使用金鑰本身的工具解除鎖定。
security-keys-unlock-to-use = 請解鎖安全金鑰 { $name } 以使用它。
security-keys-the-card-doesnt-sign = 這個安全金鑰沒有簽章金鑰。
security-keys-the-card-holds-another-key = 這個安全金鑰中的金鑰與新增的不同。請將其移除後重新新增。
security-keys-the-certificate-isnt-the-cards = 該憑證不屬於這個安全金鑰上的金鑰。
security-keys-no-module-there = 在 { $path } 找不到 PKCS#11 模組。
security-keys-module-wont-load = 無法載入 PKCS#11 模組：{ $error }
security-keys-no-identity-on-the-token = 這個安全金鑰中沒有附帶私密金鑰、對應電子郵件地址的 S/MIME 憑證。
security-keys-the-key-isnt-on-the-token = 私密金鑰已不在安全金鑰上。
security-keys-paste-the-certificate = Picacho 在此處、金鑰的 URL 或 keys.openpgp.org 上都找不到這把金鑰的憑證（其公開金鑰）。請使用「匯入金鑰」匯入（從 GnuPG 或你金鑰的應用程式匯出），然後再次新增安全金鑰。
security-keys-no-longer-added = 該安全金鑰已不在已新增的清單中。
security-keys-title = 安全金鑰
security-keys-none-yet = 尚無安全金鑰。你放在 YubiKey、Nitrokey 或智慧卡上的金鑰會在該裝置上簽章與解密，永遠不會離開它。
security-keys-pin = PIN
security-keys-pin-caption = 安全金鑰的 PIN，用於解鎖或新增金鑰。它只會保存在記憶體中，閒置 30 分鐘或 Picacho 鎖定後即清除；輸入錯誤的 PIN 會累計，直到金鑰被鎖定。
security-keys-pin-placeholder = PIN
security-keys-openpgp-cards = OpenPGP 卡片
security-keys-openpgp-cards-caption = 透過智慧卡服務使用的 YubiKey、Nitrokey、Gnuk 和其他 OpenPGP 卡片。你金鑰的憑證會在此處、卡片的 URL 或 keys.openpgp.org 上尋找。
security-keys-find-cards = 尋找安全金鑰
security-keys-looking = 尋找中…
security-keys-no-new-cards = 沒有連接尚未新增的 OpenPGP 卡片。
security-keys-card-facts = { $ident } · { $tries ->
        [one] 剩 1 次 PIN 機會
       *[other] 剩 { $tries } 次 PIN 機會
    }
security-keys-add = 新增
security-keys-added = 已新增 { $name }
security-keys-pkcs11 = PKCS#11 權杖（S/MIME）
security-keys-pkcs11-caption = PKCS#11 模組（例如 OpenSC 或 Yubico 的 ykcs11）可存取智慧卡或 YubiKey PIV 上的 S/MIME 憑證。
security-keys-pkcs11-found = PKCS#11 模組（例如 OpenSC 或 Yubico 的 ykcs11）可存取智慧卡或 YubiKey PIV 上的 S/MIME 憑證。此處找到：{ $modules }
security-keys-module-placeholder = PKCS#11 模組的路徑
security-keys-add-from-token = 新增憑證
security-keys-certificates-added = { $count ->
        [one] 已新增 1 個憑證
       *[other] 已新增 { $count } 個憑證
    }
security-keys-kind-openpgp = OpenPGP 卡片
security-keys-kind-smime = S/MIME 權杖
security-keys-locked = 已鎖定
security-keys-unlocked = 已解鎖
security-keys-unlock = 解鎖
security-keys-unlock-named = 解鎖 { $name }
security-keys-lock = 鎖定
security-keys-remove = 移除
security-keys-message-needs-key = 這封郵件已加密給你的安全金鑰。請輸入其 PIN 以閱讀。
security-keys-on-key = 位於 { $name }
security-keys-piv-pin-length = PIV PIN 為 6 到 8 個字元。它尚未送出，因此沒有用掉任何嘗試次數。
security-keys-piv-card-refused = PIV 卡片拒絕了這項操作（{ $code }）。
security-keys-piv-unsupported-key = PIV 卡片的金鑰屬於 S/MIME 在這裡無法使用的類型（RSA 1024 到 4096 位元，或 EC P-256 或 P-384）。
security-keys-piv-yubikey = YubiKey { $serial }
security-keys-piv-card = PIV 卡片 { $serial }

security-keys-already-added = 已連接的安全金鑰上的憑證都已加入。若要加入其他金鑰，請先連接它。

security-keys-no-answer = 安全金鑰停止回應。

security-keys-connection-lost = 與安全金鑰的連線已中斷。請重新連接。

security-keys-reader-error = 讀卡機回報了一個錯誤（{ $code }）。

security-keys-reader-unsupported = 不支援此讀卡機。支援 YubiKey、Nitrokey 等安全金鑰。

security-keys-busy = 安全金鑰忙碌中。請再試一次。

security-keys-cancelled = 已取消。

security-keys-hold-to-device = 將安全金鑰靠近 iPhone 頂部。

security-keys-none-found = 找不到安全金鑰。請將其靠近手機或插入，然後再試一次。

security-keys-none-found-nfc-off = 找不到安全金鑰。請插入，或開啟 NFC 後將其靠近手機。

security-keys-waiting-hold = 將安全金鑰平貼在手機背面，或將其插入。

security-keys-waiting-plug-in = 請插入安全金鑰。

security-keys-cancel = 取消

security-keys-openpgp-cards-caption-phone = YubiKey、Nitrokey 及其他 OpenPGP 卡，插入或靠近手機即可使用。金鑰的憑證會在此處、卡片的 URL 或 keys.openpgp.org 上尋找。

security-keys-piv = S/MIME 憑證（PIV）

security-keys-piv-caption-phone = YubiKey 的 PIV 或其他 PIV 卡上的 S/MIME 憑證，插入或靠近手機即可使用。

security-keys-read-with-key = 使用安全金鑰閱讀

security-keys-message-needs-tap = 此郵件已加密給你的安全金鑰。插入金鑰或將其靠近手機即可閱讀。
