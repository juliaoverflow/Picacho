# Picacho の日本語訳（locales/en から翻訳。各メッセージのコメントは
# そちらを参照してください）。

diagnostics-title = 同期の診断
diagnostics-intro = 各アカウントのサーバーへの Picacho の接続がどうだったか：サーバーが対応を表明している機能（とそれを定める RFC）、接続の保護のされ方、最近の同期の結果。
diagnostics-no-accounts = アカウントを追加すると診断を表示できます。
diagnostics-loading = 読み込み中…
diagnostics-refresh = 更新
diagnostics-copy-summary = 概要をコピー
diagnostics-summary-copied = 概要をコピーしました（パスワード、トークン、あなたのアドレスは含みません）
diagnostics-overview = 概要
diagnostics-provider = プロバイダ
diagnostics-sign-in = サインイン
diagnostics-sign-in-password = パスワード
diagnostics-sign-in-oauth = ブラウザでのサインイン（OAuth）
diagnostics-sign-in-kerberos = Kerberos
diagnostics-sign-in-certificate = クライアント証明書
diagnostics-sign-in-app-password = アプリパスワード
diagnostics-last-success = 最後に成功した同期
diagnostics-never = なし
diagnostics-last-error = 最後のエラー
diagnostics-none = なし
diagnostics-runs = 最近の同期と送信
diagnostics-failures = 失敗
diagnostics-failing-now = 連続した失敗
diagnostics-median = 通常の同期時間
diagnostics-slowest = 最も遅い同期
diagnostics-servers = サーバー
diagnostics-role-incoming = 受信メール
diagnostics-role-outgoing = 送信メール
diagnostics-role-api = メール API
diagnostics-role-identity = { $address } の送信メール
diagnostics-role-other = ほかに接続したサーバー
diagnostics-security-tls = TLS
diagnostics-security-starttls = STARTTLS
diagnostics-last-connection = 最後の接続
diagnostics-not-connected-yet = まだ接続が記録されていません。次に Picacho が接続したときに記録されます。
diagnostics-handshake-failed = TLS ハンドシェイクに失敗しました：{ $error }
diagnostics-verified = 証明書を検証済み
diagnostics-by-exception = 証明書の例外により許可
diagnostics-client-certificate = クライアント証明書を提示しました
diagnostics-seen = 確認日時：{ $when }
diagnostics-certificate = 証明書
diagnostics-issued-by = 発行者：{ $issuer }
diagnostics-valid-until = 有効期限：{ $date }
diagnostics-expired = { $date } に期限切れ
diagnostics-capabilities = 機能
diagnostics-not-heard-yet = まだわかりません。次に Picacho がサインインしたときに記録されます。
diagnostics-sasl = 提供されているサインイン方式
diagnostics-detail-greeting = あいさつ
diagnostics-detail-before-sign-in = サインイン前のみ
diagnostics-detail-software = サーバーソフトウェア
diagnostics-detail-push = プッシュ
diagnostics-recent-syncs = 最近の同期
diagnostics-no-runs = 同期の記録はまだありません。
diagnostics-run-sync = 同期
diagnostics-run-send = 送信
diagnostics-run-ok = 完了
diagnostics-run-retried = 2 回試行
diagnostics-checks = セキュリティチェック
diagnostics-checks-caption = 各サーバーに接続して TLS と証明書を調べ、DNS にそのサーバーの DANE レコードと、メールアドレスのドメインの MX、MTA-STS、TLS-RPT レコードを問い合わせます。そのために必要なもの以外は送信しません：パスワードもメールも送りません。
diagnostics-run-checks = チェックを実行
diagnostics-checking = チェック中…
diagnostics-checked-at = チェック日時：{ $when }
diagnostics-refused = 拒否：{ $error }
diagnostics-problems = 問題
diagnostics-chain = サーバーが示した証明書
diagnostics-dnssec-secure = DNSSEC で署名済み
diagnostics-dnssec-insecure = DNSSEC で署名されていません
diagnostics-dnssec-bogus = DNSSEC の検証に失敗しました
diagnostics-dane-none = TLSA レコードなし
diagnostics-dane-unsigned = TLSA レコードはありますが、DNSSEC で署名されていないため無効です
diagnostics-dane-bogus = TLSA レコードが DNSSEC の検証に失敗します
diagnostics-dane-matched = サーバーの証明書と一致します（{ $record }）
diagnostics-dane-mismatch = サーバーの証明書と一致する TLSA レコードがありません
diagnostics-dane-unusable = DANE が定める種類の TLSA レコードがありません
diagnostics-dane-not-compared = 比較のためのサーバーの証明書を確認できませんでした
diagnostics-domain = メールのドメイン { $domain }
diagnostics-domain-caption = ほかのサーバーがあなたにメールを届ける方法。
diagnostics-mx = メールサーバー（MX）
diagnostics-mx-none = MX レコードなし
diagnostics-mta-sts-none = MTA-STS ポリシーは公開されていません
diagnostics-mta-sts-no-policy = MTA-STS レコードは公開されていますが、ポリシーが見つかりませんでした
diagnostics-mta-sts-enforce = 強制
diagnostics-mta-sts-testing = テストのみ
diagnostics-mta-sts-off = オフ
diagnostics-mta-sts-covers-all = ポリシーにすべての MX ホストが記載されています
diagnostics-mta-sts-uncovered = ポリシーに次の MX ホストが記載されていません：{ $hosts }
diagnostics-tls-rpt-none = TLS レポートを求めていません
diagnostics-mx-dane-usable = DANE で保護
diagnostics-mx-dane-none = 使用できる DANE レコードなし
diagnostics-rejections = 最近拒否された証明書
diagnostics-export-title = 診断パッケージ
diagnostics-export-caption = 不具合報告に添付する ZIP ファイル：このページに表示される各アカウントの内容、実行したチェック、Picacho 自身のログメッセージ。パスワード、トークン、あなたのアドレスと名前、フォルダ名、すべてのメールは含まれません。
diagnostics-export = 編集済み診断パッケージを書き出す
diagnostics-exported = 診断パッケージを保存しました
diagnostics-clear-title = 記録した診断を消去
diagnostics-clear-caption = 各アカウントの同期の記録とサーバーについてわかったことを消去します。これ以降の同期は再び記録されます。
diagnostics-clear-body = 各アカウントの同期の記録、エラー、サーバーについてわかったことが消去されます。メールと設定は変わりません。
diagnostics-clear = 消去
diagnostics-cleared = 記録した診断を消去しました

diagnostics-health-mx-null = メールを受け付けません（null MX）
diagnostics-health-spf-none = SPF レコードがありません：受信側はこのドメインとして送信できるサーバーを判断できません
diagnostics-health-spf-lookups-ok = DNS 参照：{ $n } 回（受信側が辿る上限は 10 回）
diagnostics-health-spf-lookups = DNS 参照：{ $n } 回。受信側は 10 回までしか辿らず、それ以上は失敗とします
diagnostics-health-spf-neutral-all = 「?all」で終わっています：他のサーバーからのメールは失敗ではなく中立になります
diagnostics-health-spf-several = SPF レコードが複数あります：受信側はすべてを失敗とします
diagnostics-health-spf-ptr = 「ptr」を使っています。受信側はこれに頼らないよう求められています
diagnostics-health-spf-no-all = 末尾に「-all」も「~all」もありません：他のサーバーからのメールは中立になります
diagnostics-health-spf-pass-all = 「+all」はどのサーバーでも合格にします
diagnostics-health-spf-missing-include = { $domain } を含めていますが、SPF レコードを公開していません
diagnostics-health-spf-unknown = 受信側は「{ $term }」を読み取れません
diagnostics-health-dkim-none = DKIM 鍵が見つかりません（試したセレクター：{ $n } 個。あなたのメール、その DMARC レポート、一般的なものから）
diagnostics-health-dkim-broken = { $selector }：鍵を読み取れません
diagnostics-health-dkim-revoked = { $selector }：失効済み（空の鍵）
diagnostics-health-dkim-testing = { $selector }：テスト中（t=y）のため、署名は無いものとして扱われます
diagnostics-health-dkim-short = { $selector }：{ $bits } ビットの RSA は脆弱です。2048 ビットを使ってください
diagnostics-health-dkim-key = { $selector }：{ $kind }、{ $bits } ビット
diagnostics-health-dkim-reports = 失敗した署名のレポートの送信先：{ $to }（失敗した署名の { $percent }%）
diagnostics-health-dkim-reports-no-address = _report._domainkey レコードにアドレス（ra=）がないため、レポートは送信されません
diagnostics-health-dkim-reports-unusable = _report._domainkey レコードが読み取れないか複数あるため、レポートは送信されません
diagnostics-health-dmarc-none = DMARC ポリシーがありません：不合格メールの扱いは受信側の判断に任されます
diagnostics-health-dmarc-invalid = DMARC レコードに有効なポリシー（p=）がありません
diagnostics-health-dmarc-policy = 不合格メールの { $percent }% に「{ $policy }」を適用（{ $at } で公開）
diagnostics-health-dmarc-policy-at = 「{ $policy }」を適用（{ $at } で公開）
diagnostics-health-dmarc-testing = テストモード（t=y）：受信側は一段階緩いポリシーを適用します
diagnostics-health-dmarc-pct = pct={ $percent } は DMARC から外れました：ポリシーの試験には t=y を使ってください
diagnostics-health-dmarc-monitor = 「p=none」は監視のみです：レポートに問題がなければ quarantine か reject に上げてください
diagnostics-health-dmarc-no-reports = 集計レポート（rua）を求めていません
diagnostics-health-dmarc-reports = 集計レポートの送信先：{ $to }
diagnostics-health-dmarc-unauthorized = { $to } はこのドメインのレポートの受け取りに同意していないため、受信側は送りません
diagnostics-health-tls-rpt = レポートの送信先：{ $to }
diagnostics-health-bimi-none = BIMI レコードがありません
diagnostics-health-bimi-not-eligible = ロゴは、メールの 100% に quarantine か reject を適用する DMARC ポリシーがある場合にのみ表示されます
diagnostics-health-bimi-location = ロゴのアドレスは SVG ファイルへの HTTPS リンクである必要があります
diagnostics-health-bimi-no-certificate = マーク証明書（a=）がありません：Gmail と Apple Mail は証明書なしではロゴを表示しません
diagnostics-health-bimi-verified = { $holder } の認証マーク証明書（VMC）、{ $until } まで有効
diagnostics-health-bimi-common = { $holder } のコモンマーク証明書（CMC）、{ $until } まで有効
diagnostics-health-bimi-certificate-failed = マーク証明書を確認できません：{ $error }
diagnostics-health-wkd-advanced = アドバンスト方式
diagnostics-health-wkd-direct = ダイレクト方式
diagnostics-health-wkd-key = { $email } の鍵 { $fingerprint } を提供しています（{ $method }）
diagnostics-health-wkd-no-key = Web Key Directory は設定されています（{ $method }）が、{ $email } の使える鍵を提供していません
diagnostics-health-wkd-none = Web Key Directory がありません：相手はあなたのドメインから OpenPGP 鍵を見つけられません
diagnostics-health-dnsbl-listed = { $subject } は { $list } に載っています：これを使う受信側はメールを拒否するか迷惑メールにします
diagnostics-health-dnsbl-clear = { $lists } には載っていません
diagnostics-health-dnsbl-checked = 確認対象：{ $subjects }
diagnostics-health-dnsbl-unusable = { $lists } はお使いの DNS サーバー経由で正しく応答しなかったため、確認していません
diagnostics-health-dnsbl-nothing = 確認する公開アドレスがありません
diagnostics-tab = 同期の診断
diagnostics-record = 同期の診断を記録
diagnostics-record-caption-off = オフ：サーバー、接続、同期については何も記録しません。オンにすると、これ以降のサーバーの機能、接続の保護のされ方、同期の結果を表示でき、不具合報告用のパッケージを書き出せます。
diagnostics-record-caption-on = オン：Picacho は接続と同期の結果をこのコンピュータにのみ記録します（同期されません）。オフにすると記録したものはすべて消去されます。
diagnostics-pim = カレンダーと連絡先
diagnostics-pinned = 証明書を検証し、ピン留めと一致
diagnostics-run-drafts = 下書き
diagnostics-run-calendar = カレンダー
diagnostics-run-contacts = 連絡先
diagnostics-dns-reason =
    { $code ->
        [0] その他のエラー
        [1] 未対応の DNSSEC 鍵の種類
        [2] 未対応の DNSSEC ダイジェストの種類
        [3] 古い応答
        [4] ポリシーで置き換えられた応答
        [5] DNSSEC を確認できませんでした
        [6] DNSSEC の検証に失敗しました
        [7] DNSSEC 署名の期限切れ
        [8] DNSSEC 署名がまだ有効ではありません
        [9] DNSSEC 鍵がありません
        [10] DNSSEC 署名がありません
        [11] ゾーン用ではない DNSSEC 鍵
        [12] DNSSEC の証明がありません
        [13] 記録されていたエラー
        [14] サーバーの準備ができていません
        [15] サーバーの運営者がブロック
        [16] 外部の命令によりブロック
        [17] あなたが設定したフィルターでブロック
        [18] このサーバーへの問い合わせは許可されていません
        [19] 名前が存在しないという古い応答
        [20] このドメインの担当サーバーではありません
        [21] 未対応の問い合わせ
        [22] ドメインのネームサーバーに接続できません
        [23] ネットワークエラー
        [24] ドメインのデータを使えません
        [25] DNSSEC 署名の期限が開始より前です
        [26] 問い合わせが早すぎます
        [27] 未対応の NSEC3 反復回数
        [28] 指定されたポリシーに従えません
        [29] サーバーが作成した応答
        [30] 無効なレコードの種類
        [31] 問い合わせが多すぎます
        [32] 割り当てを使い切りました
        [33] このドメインでは DNSSEC が無効です
        [34] このドメインには新しい方式の DNS が必要です
        [35] 別の DNS サーバーがブロック
       *[other] 不明な理由
    }
diagnostics-dns-says = DNS サーバーの説明: { $reason }（コード { $code }）
diagnostics-dns-says-more = DNS サーバーの説明: { $reason }（コード { $code }）「{ $text }」

diagnostics-health-caa-none = CAA の「issuemail」レコードがありません。どの認証局もこのドメインのアドレスに S/MIME 証明書を発行できます

# $issuers: certificate authorities, by domain; $at: the domain whose record it is
diagnostics-health-caa-issuers = { $at } の指定により、このドメインのアドレスに S/MIME 証明書を発行できるのは { $issuers } だけです

diagnostics-health-caa-nobody = { $at } の指定により、どの認証局もこのドメインのアドレスに S/MIME 証明書を発行できません
