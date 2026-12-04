# Picacho の日本語訳（locales/en から翻訳。各メッセージのコメントは
# そちらを参照してください）。

bimi-couldnt-fetch-the-certificate = マーク証明書を取得できませんでした

bimi-the-certificate-address-isnt-valid = マーク証明書のアドレスが無効です

bimi-the-certificate-isnt-served-over-https = マーク証明書が HTTPS で提供されていません

bimi-the-certificate-is-too-large = マーク証明書が大きすぎます

bimi-the-certificate-cant-be-read = マーク証明書を読み取れません

bimi-the-certificate-isnt-vouched-for = この証明書を保証するマーク検証機関がありません（{ $error }）

bimi-the-certificate-isnt-for-bimi = この証明書はマーク証明書ではありません

bimi-the-certificate-is-for-another-domain = マーク証明書は別のドメインのものです

bimi-the-certificate-carries-no-logo = マーク証明書にロゴが含まれていません

bimi-the-certificate-was-revoked = マーク証明書は失効しています

bimi-the-logo-is-too-large = ロゴが大きすぎます

bimi-the-logo-cant-be-drawn = ロゴを描画できません

bimi-the-logo-isnt-svg-tiny-ps = ロゴが自身の範囲外を参照しています。ブランドロゴではこれは許可されていません

bimi-verified-mark = { $holder }（{ $domain }）の検証済みロゴ（登録商標）

bimi-common-mark = { $holder }（{ $domain }）の検証済みロゴ（使用中の商標）

bimi-no-logo-dmarc = ロゴなし: ドメインが DMARC を適用していないか、このメッセージが DMARC に合格しませんでした

bimi-no-logo-published = ロゴは公開されていません

bimi-no-logo-self-asserted = ロゴは表示されません: ドメインのロゴにマーク証明書がありません

bimi-no-logo-invalid = ロゴは表示されません: { $why }

bimi-senders = 差出人

bimi-check-senders-when-messages-open = メッセージを開くときに差出人を確認

bimi-check-senders-caption = 確認なしで DKIM、SPF、DMARC をチェックし、検証済みのブランドロゴ（BIMI）を表示します。照会は各差出人の DNS に届くため、メールを開いたタイミングが差出人に伝わる可能性があります。
