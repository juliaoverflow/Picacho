# Picacho in Traditional Chinese: a community translation of locales/en/compose-rules.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

compose-rules-method-any = OpenPGP 或 S/MIME

compose-rules-applies-internal = 組織內部

compose-rules-applies-external = 組織外部

compose-rules-applies-everyone = 所有人

compose-rules-and-more = { $names } 等另外 { $more } 個

compose-rules-no-own-openpgp-key = 你沒有自己的 OpenPGP 金鑰（設定 → 加密）

compose-rules-key-missing = 這裡沒有 { $address } 的 OpenPGP 金鑰

compose-rules-key-expired-on = { $address } 的 OpenPGP 金鑰已於 { $date } 過期

compose-rules-key-expired = { $address } 的 OpenPGP 金鑰已過期

compose-rules-key-revoked = { $address } 的 OpenPGP 金鑰已被撤銷

compose-rules-key-unsupported = { $address } 的 OpenPGP 金鑰使用 Picacho 不支援的加密方式

compose-rules-key-not-for-encryption = 無法加密至 { $address } 的 OpenPGP 金鑰

compose-rules-certificate-missing = 這裡沒有 { $address } 的 S/MIME 憑證

compose-rules-certificate-expired-on = { $address } 的 S/MIME 憑證已於 { $date } 過期

compose-rules-certificate-expired = { $address } 的 S/MIME 憑證已過期

compose-rules-certificate-revoked = { $address } 的 S/MIME 憑證已被撤銷

compose-rules-key-expires-before-sending = { $address } 的 OpenPGP 金鑰將於 { $date } 過期，早於這封郵件的寄出時間：除非事先續期，否則它不會寄出。

compose-rules-certificate-expires-before-sending = { $address } 的 S/MIME 憑證將於 { $date } 過期，早於這封郵件的寄出時間：除非事先續期，否則它不會寄出。

compose-rules-blocked = 未寄出：規則「{ $rule }」要求加密寄給 { $who } 的郵件，但{ $reasons }。沒有任何內容以未加密形式寄出。

compose-rules-blocked-conflict = 規則「{ $openpgp_rule }」要求對 { $openpgp_address } 使用 OpenPGP，規則「{ $smime_rule }」要求對 { $smime_address } 使用 S/MIME：一封郵件無法同時兩者兼顧。請分別寄送。

composer-rules-encryption-required = 加密保持開啟：規則「{ $rule }」要求對 { $who } 加密。

composer-rules-kind-required = 規則「{ $rule }」要求使用 { $kind } 加密。

composer-rules-plain-doubt = 規則「{ $rule }」要求對這些收件人使用純文字，但這封郵件帶有格式。

composer-rules-looking-up-keys = 正在尋找收件人的 OpenPGP 金鑰…

composer-rules-cant-encrypt = 規則「{ $rule }」要求加密寄給 { $who } 的郵件，但{ $reasons }。在此之前無法寄出。

composer-rules-encrypted = 依照規則「{ $rule }」對 { $who } 的要求，使用 { $kind } 加密。

composer-rules-encrypted-preferred = 依照規則「{ $rule }」的偏好進行加密。

composer-rules-prefers-encryption = 規則「{ $rule }」偏好加密，但並非每位收件人在這裡都有金鑰或憑證。

composer-rules-formatted = 格式化（規則「{ $rule }」）

composer-rules-plain = 純文字（規則「{ $rule }」）

composer-rules-signature = 來自規則「{ $rule }」的簽名檔

composer-rules-no-signature = 無簽名檔（規則「{ $rule }」）

recipient-rules-title = 收件人規則

recipient-rules-explained = 為特定的人、網域或寄件人選擇格式、簽名檔或加密方式。對每位收件人，由第一條有所規定的規則決定；寄給多人的郵件會遵循所有規則：只要有規則要求就用純文字，只要有規則強制就加密。

recipient-rules-add = 新增規則

recipient-rules-new-rule = 新規則

recipient-rules-edit-rule = 編輯規則

recipient-rules-name-placeholder = 名稱（選填），例如：核心郵件論壇

recipient-rules-patterns-placeholder = 地址和網域，例如：lists.kernel.org, legal@example.com

recipient-rules-patterns-caption = 網域也包含其子網域。以逗號或空格分隔。

recipient-rules-organization-caption = 內部指組織的網域（見上方「寄送」），未設定時指你的地址所在的網域。

recipient-rules-everyone-caption = 在下方選擇一個寄件人後，這會成為該信箱自己的預設值。

recipient-rules-applies-to = 適用於

recipient-rules-applies-listed = 這些地址和網域

recipient-rules-from = 寄件人

recipient-rules-every-sender = 所有信箱

recipient-rules-removed-account = 已移除的帳號

recipient-rules-as-usual = 照常

recipient-rules-format-plain = 純文字

recipient-rules-format-formatted = 格式化

recipient-rules-signature-none = 無簽名檔

recipient-rules-signature-own = 此簽名檔

recipient-rules-signature-placeholder = 簽名檔，使用 Markdown 或 HTML

recipient-rules-encryption = 加密

recipient-rules-encryption-prefer = 盡可能

recipient-rules-encryption-require = 一律

recipient-rules-encryption-prefer-caption = 只要每位收件人的金鑰或憑證都在這裡就加密；否則照常寄出。

recipient-rules-encryption-require-caption = 絕不以未加密形式寄出：只要有收件人的金鑰缺少、過期或被撤銷，郵件就無法寄出。

recipient-rules-method = 類型

recipient-rules-cancel = 取消

recipient-rules-save = 儲存規則

recipient-rules-saved = 已儲存規則「{ $name }」

recipient-rules-edit = @編輯規則

recipient-rules-remove = @移除規則

recipient-rules-move-up = @上移

recipient-rules-move-down = @下移

recipient-rules-turned-on = 規則已開啟

recipient-rules-too-many = 最多只能有 { $most } 條規則

recipient-rules-not-addresses = 這些不是地址或網域：{ $words }

recipient-rules-needs-recipients = 請至少新增一個地址或網域

recipient-rules-needs-signature = 請填寫此規則使用的簽名檔

recipient-rules-does-nothing = 請為此規則選擇格式、簽名檔或加密方式

recipient-rules-effect-prefers = 盡可能使用 { $kind } 加密

recipient-rules-effect-requires = 一律使用 { $kind } 加密

recipient-rules-effect-from = 寄件人：{ $sender }

compose-rules-revocation-unchecked = 無法用簽發者的撤銷清單檢查 { $address } 的 S/MIME 憑證（{ $why }）

composer-rules-revocation-checked-when-sent = 寄出時會用簽發者的撤銷清單檢查 { $address } 的 S/MIME 憑證：若無法檢查，郵件就不會寄出。

composer-rules-revocation-unknown = 這裡還沒有涵蓋 { $address } 的 S/MIME 憑證的撤銷清單（{ $why }）：寄出時會取得其簽發者的清單。

recipient-rules-check-revocation = 僅在可以檢查撤銷時

recipient-rules-check-revocation-caption = 使用 S/MIME 時：只有在簽發者目前的撤銷清單確認每位收件人的憑證未被撤銷後才寄出。

recipient-rules-effect-revocation = 已檢查撤銷
