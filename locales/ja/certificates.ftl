# Picacho の日本語訳（locales/en から翻訳。各メッセージのコメントは
# そちらを参照してください）。

## 証明書の読み込み

trust-not-a-certificate = Picacho が読み取れる証明書ではありません。
trust-no-certificates-in-file = このファイルに証明書（PEM、DER、PKCS#7）が見つかりませんでした。
trust-too-many-in-file = 1 つのファイルに含められる証明書は { $n } 個までです。
trust-file-too-large = { $file } は証明書ファイルとしては大きすぎます。
trust-not-an-authority = 「{ $name }」は認証局ではありません。サーバー自身の証明書を受け入れるには、下でサーバーを調べてその証明書を信頼してください。
trust-authority-expired = 「{ $name }」は期限切れのため、何も保証できません。
trust-too-many-authorities = Picacho が独自に信頼できる認証局は { $n } 個までです。
trust-too-many-exceptions = Picacho が保持できるサーバーの例外は { $n } 個までです。
trust-invalid-host = サーバーの名前または IP アドレスを入力してください。
trust-invalid-port = 1〜65535 のポートを入力してください。

## 接続

trust-hint-settings = 信頼するには 設定 → ネットワーク → 証明書 を参照してください
trust-exception-mismatch = { $host }:{ $port } は、信頼済みのものとは異なる証明書を提示しました（SHA-256 { $found }）。サーバーの証明書が差し替えられた場合は、設定 → ネットワーク → 証明書 でもう一度調べてください。
trust-exception-unverifiable-with-client-certificate = クライアント証明書は検証済みのサーバーにしか送信されませんが、例外として信頼している { $host } の証明書は単独では検証できません（期限切れか、自己署名ではありません）。接続しませんでした。検証できる証明書を依頼するか、発行した認証局を 設定 → ネットワーク → 証明書 で追加してください。
trust-no-certificate = サーバーは証明書を提示しませんでした。
trust-encrypted-hello-refused = { $host } は、サーバー名を隠す接続（Encrypted Client Hello）を拒否しました。
trust-certificate-changed = { $host } が 2 回目の接続で別の証明書を提示しました。もう一度お試しください
trust-unknown-destination = Picacho はこの接続の接続先サーバーを判断できませんでした
trust-handshake-failed = セキュリティで保護された接続を確立できませんでした: { $error }
trust-starttls-refused = サーバーが暗号化を開始しませんでした: { $said }
trust-starttls-garbled = 暗号化前のサーバーの応答を Picacho が理解できませんでした。
trust-data-before-tls = 暗号化の開始前にサーバーが予期しないデータを送信しました。

## サーバーへの接続方法

trust-upgrade = 暗号化
trust-upgrade-none = TLS
trust-upgrade-imap = IMAP STARTTLS
trust-upgrade-pop = POP3 STLS
trust-upgrade-smtp = SMTP STARTTLS
trust-upgrade-sieve = Sieve STARTTLS
trust-upgrade-ldap = LDAP StartTLS

## 証明書の問題

trust-problem-expired = 証明書の有効期限が切れています。
trust-problem-not-yet-valid = 証明書はまだ有効ではありません。
trust-problem-self-signed = 証明書が自分自身を保証しています（自己署名）。信頼された認証局による保証がありません。
trust-problem-unknown-issuer = 証明書が信頼されていない認証局によって発行されたか、サーバーが中間認証局を送信しませんでした。
trust-problem-name-mismatch = 証明書はこのサーバー以外の名前に対するものです。
trust-problem-other = 証明書を検証できません: { $error }

## 設定

trust-authorities = 認証局
trust-authorities-explained = システムの認証局に加えて Picacho が信頼する認証局（会社独自のルートなど）です。それぞれ、サーバーへの接続、S/MIME 署名、またはその両方について信頼できます。システムの信頼ストアは変更されません。
trust-no-authorities = なし: Picacho はシステムが信頼する認証局を信頼します。
trust-add-authority = 認証局を追加…
trust-authority-caption = 発行者: { $issuer } · 有効期限: { $until } · { $fingerprint }…
trust-for-connections = 接続
trust-for-smime = S/MIME
trust-show-details = 詳細
trust-hide-details = 詳細を隠す
trust-remove = 削除
trust-remove-authority-title = この認証局の信頼を解除しますか？
trust-remove-authority-body = 「{ $name }」だけが保証しているサーバーと S/MIME 署名者は、今後信頼されなくなります。
trust-authorities-added =
    { $n ->
        [0] これらの認証局はすでに信頼されていました。
       *[other] { $n } 個の認証局を信頼しました。
    }
trust-authority-added = 「{ $name }」を認証局として信頼しました。
trust-authority-removed = この認証局の信頼を解除しました。
trust-saved = 保存しました。
trust-saving = 保存中…

trust-exceptions = サーバーの例外
trust-exceptions-explained = 検証できなくても Picacho が証明書を受け入れるサーバー（自己署名など）です。各例外は 1 つのサーバーとポート、およびその証明書そのものに対するものです。サーバーが別の証明書を提示した場合、Picacho は接続を拒否します。
trust-no-exceptions = なし。
trust-exception-caption = { $name } · 有効期限: { $until } · SHA-256 { $fingerprint }
trust-remove-exception-title = この例外を削除しますか？
trust-remove-exception-body = Picacho は { $host }:{ $port } の証明書を再び通常どおり検証します。
trust-exception-added = Picacho は { $host }:{ $port } に対してこの証明書を受け入れます。
trust-exception-removed = 例外を削除しました。

trust-examine-title = サーバーの証明書を調べる
trust-recent-explained = 最近、証明書が原因で拒否されたサーバー:
trust-examine-explained = 信頼する前に、サーバーが提示する証明書と、それが信頼されない理由を確認できます。暗号化の開始に必要なもの以外はサーバーに送信されません。
trust-host = サーバー
trust-host-placeholder = mail.example.com
trust-port = ポート
trust-examine = 調べる
trust-examining = 接続中…
trust-dismiss = 閉じる
trust-close = 閉じる
trust-accepted-verified = Picacho はこの証明書を信頼しています: 検証に成功しました。
trust-accepted-exception = Picacho はこの証明書を受け入れています: 例外として設定されています。
trust-refused = Picacho はこの証明書を信頼していません: { $error }
trust-chain = 発行経路: { $names }
trust-this-certificate = このサーバーに対してこの証明書を信頼
trust-its-authority = 認証局「{ $name }」を信頼
trust-before-trusting = サーバーの管理者から SHA-256 フィンガープリントの確認を受けた証明書だけを信頼してください。そうでない場合、ネットワーク上の誰かがサーバーになりすまし、メールやパスワードを盗み見ている可能性があります。
trust-subject = 発行先
trust-issuer = 発行者
trust-names = 名前
trust-valid = 有効期間
trust-valid-range = { $from } 〜 { $until }
trust-serial = シリアル番号
trust-and-more = 、ほか { $n } 件
trust-managed-connections = 組織により、接続に対して信頼されています
trust-managed-smime = 組織により、S/MIME に対して信頼されています
trust-managed-both = 組織により、接続と S/MIME に対して信頼されています

trust-dane-mismatch = { $host }:{ $port } が、DANE レコードに載っていない証明書を提示したため、接続しませんでした。

trust-dane-records-bogus = { $host }:{ $port } の DANE レコードが DNSSEC の検証に失敗したため、接続しませんでした。
