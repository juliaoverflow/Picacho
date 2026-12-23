# Picacho の日本語訳（locales/en から翻訳。各メッセージのコメントは
# そちらを参照してください）。

compose-rules-method-any = OpenPGP または S/MIME

compose-rules-applies-internal = 組織内

compose-rules-applies-external = 組織外

compose-rules-applies-everyone = 全員

compose-rules-and-more = { $names } ほか { $more } 件

compose-rules-no-own-openpgp-key = 自分の OpenPGP 鍵がありません（設定 → 暗号化）

compose-rules-key-missing = { $address } の OpenPGP 鍵がここにありません

compose-rules-key-expired-on = { $address } の OpenPGP 鍵は { $date } に期限切れになりました

compose-rules-key-expired = { $address } の OpenPGP 鍵は期限切れです

compose-rules-key-revoked = { $address } の OpenPGP 鍵は失効しています

compose-rules-key-unsupported = { $address } の OpenPGP 鍵の暗号方式に Picacho は対応していません

compose-rules-key-not-for-encryption = { $address } の OpenPGP 鍵では暗号化できません

compose-rules-certificate-missing = { $address } の S/MIME 証明書がここにありません

compose-rules-certificate-expired-on = { $address } の S/MIME 証明書は { $date } に期限切れになりました

compose-rules-certificate-expired = { $address } の S/MIME 証明書は期限切れです

compose-rules-certificate-revoked = { $address } の S/MIME 証明書は失効しています

compose-rules-key-expires-before-sending = { $address } の OpenPGP 鍵は、このメッセージが送信される前の { $date } に期限切れになります。それまでに鍵が更新されないと送信されません。

compose-rules-certificate-expires-before-sending = { $address } の S/MIME 証明書は、このメッセージが送信される前の { $date } に期限切れになります。それまでに証明書が更新されないと送信されません。

compose-rules-blocked = 送信されませんでした: ルール「{ $rule }」は { $who } への暗号化を必須にしていますが、{ $reasons }。暗号化されずに送信されたものはありません。

compose-rules-blocked-conflict = ルール「{ $openpgp_rule }」は { $openpgp_address } に OpenPGP を、ルール「{ $smime_rule }」は { $smime_address } に S/MIME を必須にしています。1 通のメッセージを両方にはできません。別々のメッセージで送ってください。

composer-rules-encryption-required = 暗号化はオンのままです: ルール「{ $rule }」が { $who } に必須にしています。

composer-rules-kind-required = ルール「{ $rule }」は { $kind } による暗号化を必須にしています。

composer-rules-plain-doubt = ルール「{ $rule }」はこれらの宛先にプレーンテキストを求めていますが、メッセージは書式付きです。

composer-rules-looking-up-keys = 宛先の OpenPGP 鍵を探しています…

composer-rules-cant-encrypt = ルール「{ $rule }」は { $who } への暗号化を必須にしていますが、{ $reasons }。それまで送信できません。

composer-rules-encrypted = ルール「{ $rule }」が { $who } に必須にしているとおり、{ $kind } で暗号化します。

composer-rules-encrypted-preferred = ルール「{ $rule }」の希望どおり暗号化します。

composer-rules-prefers-encryption = ルール「{ $rule }」は暗号化を希望していますが、鍵や証明書がここにない宛先があります。

composer-rules-formatted = 書式付き（ルール「{ $rule }」）

composer-rules-plain = プレーンテキスト（ルール「{ $rule }」）

composer-rules-signature = ルール「{ $rule }」の署名

composer-rules-no-signature = 署名なし（ルール「{ $rule }」）

recipient-rules-title = 宛先ごとのルール

recipient-rules-explained = 特定の人、ドメイン、送信者ごとに形式、署名、暗号化を選べます。各宛先について、何かを指定している最初のルールが優先されます。複数の宛先へのメッセージはすべてのルールに従います（いずれかのルールが求めればプレーンテキスト、いずれかが必須にすれば暗号化）。

recipient-rules-add = ルールを追加

recipient-rules-new-rule = 新しいルール

recipient-rules-edit-rule = ルールを編集

recipient-rules-name-placeholder = 名前（任意）、例: カーネルのメーリングリスト

recipient-rules-patterns-placeholder = アドレスとドメイン、例: lists.kernel.org, legal@example.com

recipient-rules-patterns-caption = ドメインはそのサブドメインも含みます。カンマまたはスペースで区切ってください。

recipient-rules-organization-caption = 組織内とは、組織のドメイン（上の「送信」）、指定がなければ自分のアドレスのドメインのことです。

recipient-rules-everyone-caption = 下で送信者を 1 つ選ぶと、そのメールボックス独自の既定値になります。

recipient-rules-applies-to = 対象

recipient-rules-applies-listed = これらのアドレスとドメイン

recipient-rules-from = 差出人

recipient-rules-every-sender = すべてのメールボックス

recipient-rules-removed-account = 削除されたアカウント

recipient-rules-as-usual = いつもどおり

recipient-rules-format-plain = プレーンテキスト

recipient-rules-format-formatted = 書式付き

recipient-rules-signature-none = 署名なし

recipient-rules-signature-own = この署名

recipient-rules-signature-placeholder = 署名（Markdown または HTML）

recipient-rules-encryption = 暗号化

recipient-rules-encryption-prefer = 可能なとき

recipient-rules-encryption-require = 常に

recipient-rules-encryption-prefer-caption = すべての宛先の鍵または証明書がここにあれば暗号化し、なければいつもどおり送信します。

recipient-rules-encryption-require-caption = 暗号化せずに送信することはありません。宛先の鍵がない、期限切れ、または失効している間は送信できません。

recipient-rules-method = 種類

recipient-rules-cancel = キャンセル

recipient-rules-save = ルールを保存

recipient-rules-saved = ルール「{ $name }」を保存しました

recipient-rules-edit = @ルールを編集

recipient-rules-remove = @ルールを削除

recipient-rules-move-up = @上へ移動

recipient-rules-move-down = @下へ移動

recipient-rules-turned-on = ルールをオン

recipient-rules-too-many = ルールは最大 { $most } 件までです

recipient-rules-not-addresses = アドレスでもドメインでもありません: { $words }

recipient-rules-needs-recipients = アドレスまたはドメインを 1 つ以上追加してください

recipient-rules-needs-signature = このルールで使う署名を入力してください

recipient-rules-does-nothing = このルールの形式、署名、暗号化のいずれかを選んでください

recipient-rules-effect-prefers = 可能なとき { $kind } で暗号化

recipient-rules-effect-requires = 常に { $kind } で暗号化

recipient-rules-effect-from = 差出人: { $sender }

compose-rules-revocation-unchecked = { $address } の S/MIME 証明書を発行者の失効リストで確認できませんでした（{ $why }）

composer-rules-revocation-checked-when-sent = { $address } の S/MIME 証明書は、送信時に発行者の失効リストで確認されます。確認できない場合は送信されません。

composer-rules-revocation-unknown = { $address } の S/MIME 証明書を確認できる失効リストがまだここにありません（{ $why }）。送信時に発行者のリストを取得します。

recipient-rules-check-revocation = 失効を確認できる場合のみ

recipient-rules-check-revocation-caption = S/MIME の場合: 発行者の最新の失効リストで、各宛先の証明書が失効していないとわかったときだけ送信します。

recipient-rules-effect-revocation = 失効を確認
