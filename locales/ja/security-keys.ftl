# Picacho の日本語訳（locales/en から翻訳。各メッセージのコメントは
# そちらを参照してください）。

security-keys-no-reader = スマートカードリーダーまたはセキュリティキーが接続されていません。

security-keys-no-pcsc-service = スマートカードサービス（Linux では pcscd）が実行されていません。

security-keys-no-card-in-reader = リーダーにカードが入っていません。

security-keys-pcsc-error = スマートカードサービスの応答: { $code }。

security-keys-no-pcsc-library = スマートカードサービスがインストールされていません（{ $error }）。Linux では pcsc-lite をインストールして pcscd を起動してください。Flatpak では、Picacho にそのアクセス権が必要です。

security-keys-not-on-this-device = このデバイスでは USB のセキュリティキーを使用できません。

security-keys-no-pinpad = 独自の PIN パッドを持つリーダーには対応していません。

security-keys-insert-the-card = セキュリティキー { $ident } を接続してください。

security-keys-insert-the-token = セキュリティキーを接続するか、スマートカードを挿入してください。

security-keys-enter-the-pin = セキュリティキーの PIN を入力してください。

security-keys-wrong-pin = { $tries ->
        [0] PIN が間違っているため、キーが PIN をブロックしました。PUK または管理者 PIN でブロックを解除してください。
       *[other] PIN が間違っています。あと { $tries } 回間違えるとキーが PIN をブロックします。
    }

security-keys-the-card-refused-the-pin = セキュリティキーが PIN を拒否しました。もう一度ロックを解除してください。

security-keys-the-token-refused-the-pin = PIN が間違っています。間違えるたびにブロックまでの回数が減ります。

security-keys-the-pin-is-blocked = PIN はブロックされています。キー専用のツールでブロックを解除してください。

security-keys-unlock-to-use = セキュリティキー { $name } を使うには、ロックを解除してください。

security-keys-the-card-doesnt-sign = このセキュリティキーには署名用の鍵がありません。

security-keys-the-card-holds-another-key = セキュリティキーには、追加したものとは別の鍵が入っています。削除してから、もう一度追加してください。

security-keys-the-certificate-isnt-the-cards = その証明書はこのセキュリティキーの鍵用ではありません。

security-keys-no-module-there = { $path } に PKCS#11 モジュールがありません。

security-keys-module-wont-load = PKCS#11 モジュールを読み込めませんでした: { $error }

security-keys-no-identity-on-the-token = セキュリティキーには、メールアドレス用の S/MIME 証明書と秘密鍵の組がありません。

security-keys-the-key-isnt-on-the-token = 秘密鍵はもうセキュリティキーにありません。

security-keys-paste-the-certificate = この鍵の証明書（公開鍵）が、ここにも、キーの URL にも、keys.openpgp.org にも見つかりませんでした。「鍵をインポート」で（GnuPG またはキーのアプリからエクスポートした）証明書をインポートしてから、もう一度セキュリティキーを追加してください。

security-keys-no-longer-added = そのセキュリティキーはもう追加されていません。

security-keys-title = セキュリティキー

security-keys-none-yet = セキュリティキーはまだありません。YubiKey、Nitrokey、スマートカード上の鍵は、その中で署名と復号を行い、外に出ることはありません。

security-keys-pin = PIN

security-keys-pin-caption = ロック解除や追加に使うセキュリティキーの PIN です。メモリ内にのみ保持され、30 分間使用されないか Picacho がロックされると消去されます。間違った PIN はキーのブロックまでの回数に数えられます。

security-keys-pin-placeholder = PIN

security-keys-openpgp-cards = OpenPGP カード

security-keys-openpgp-cards-caption = スマートカードサービス経由の YubiKey、Nitrokey、Gnuk、その他の OpenPGP カードです。鍵の証明書は、ここ、カードの URL、または keys.openpgp.org で見つかります。

security-keys-find-cards = セキュリティキーを探す

security-keys-looking = 探しています…

security-keys-no-new-cards = まだ追加されていない OpenPGP カードは接続されていません。

security-keys-card-facts = { $ident } · PIN の残り試行回数 { $tries } 回

security-keys-add = 追加

security-keys-added = { $name } を追加しました

security-keys-pkcs11 = PKCS#11 トークン（S/MIME）

security-keys-pkcs11-caption = OpenSC や Yubico の ykcs11 などの PKCS#11 モジュールを使って、スマートカードや YubiKey の PIV 上の S/MIME 証明書にアクセスします。

security-keys-pkcs11-found = OpenSC や Yubico の ykcs11 などの PKCS#11 モジュールを使って、スマートカードや YubiKey の PIV 上の S/MIME 証明書にアクセスします。ここで見つかったもの: { $modules }

security-keys-module-placeholder = PKCS#11 モジュールのパス

security-keys-add-from-token = 証明書を追加

security-keys-certificates-added = { $count } 個の証明書を追加しました

security-keys-kind-openpgp = OpenPGP カード

security-keys-kind-smime = S/MIME トークン

security-keys-locked = ロック中

security-keys-unlocked = ロック解除済み

security-keys-unlock = ロック解除

security-keys-unlock-named = { $name } のロックを解除

security-keys-lock = ロック

security-keys-remove = 削除

security-keys-message-needs-key = このメッセージはセキュリティキー宛てに暗号化されています。読むには PIN を入力してください。

security-keys-on-key = { $name } 上

security-keys-piv-pin-length = PIV の PIN は 6 〜 8 文字です。PIN は送信されていないため、試行回数は消費されていません。

security-keys-piv-card-refused = PIV カードが操作を拒否しました（{ $code }）。

security-keys-piv-unsupported-key = この PIV カードの鍵は、ここで S/MIME が使用できない種類です（RSA 1024 〜 4096 ビット、または EC P-256 / P-384 に対応）。

security-keys-piv-yubikey = YubiKey { $serial }

security-keys-piv-card = PIV カード { $serial }

security-keys-already-added = 接続中のセキュリティキーの証明書はすでに追加されています。別のキーを追加するには、接続してください。

security-keys-no-answer = セキュリティキーが応答しなくなりました。

security-keys-connection-lost = セキュリティキーとの接続が切れました。もう一度接続してください。

security-keys-reader-error = カードリーダーがエラーを報告しました（{ $code }）。

security-keys-reader-unsupported = このカードリーダーには対応していません。YubiKey や Nitrokey などのセキュリティキーには対応しています。

security-keys-busy = セキュリティキーは使用中です。もう一度お試しください。

security-keys-cancelled = キャンセルしました。

security-keys-hold-to-device = セキュリティキーを iPhone の上部にかざしてください。

security-keys-none-found = セキュリティキーが見つかりません。電話にかざすか差し込んで、もう一度お試しください。

security-keys-none-found-nfc-off = セキュリティキーが見つかりません。差し込むか、NFC をオンにして電話にかざしてください。

security-keys-waiting-hold = セキュリティキーを電話の背面に平らに当てるか、差し込んでください。

security-keys-waiting-plug-in = セキュリティキーを差し込んでください。

security-keys-cancel = キャンセル

security-keys-openpgp-cards-caption-phone = YubiKey、Nitrokey などの OpenPGP カードを、差し込むか電話にかざして使います。鍵の証明書は、ここ、カードの URL、または keys.openpgp.org で探します。

security-keys-piv = S/MIME 証明書（PIV）

security-keys-piv-caption-phone = YubiKey の PIV やほかの PIV カード上の S/MIME 証明書を、差し込むか電話にかざして使います。

security-keys-read-with-key = セキュリティキーで読む

security-keys-message-needs-tap = このメッセージはセキュリティキー宛てに暗号化されています。読むにはキーを差し込むか、電話にかざしてください。
