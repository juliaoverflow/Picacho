# Picacho の日本語訳（locales/en から翻訳。各メッセージのコメントは
# そちらを参照してください）。

## プロキシ経由の接続

sync-proxy-connection-failed = 接続に失敗しました: { $error }
sync-proxy-auth-required = プロキシがユーザー名とパスワードを求めています
sync-proxy-auth-rejected = プロキシがユーザー名とパスワードを受け付けませんでした
sync-proxy-refused = プロキシが拒否しました: { $reason }
sync-proxy-garbled = プロキシの応答を Picacho が理解できませんでした
sync-proxy-unsendable = サーバー名または認証情報をプロキシに送信できません
sync-proxy-closed-early = プロキシが接続を閉じました
sync-proxy-timed-out = タイムアウトしました
sync-proxy-proxy-unresolved = プロキシの名前を解決できませんでした
sync-proxy-unresolved = { $host } を解決できませんでした
sync-proxy-inside = { $host } はこのコンピューターまたはそのネットワークを指しており、この接続ではアクセスできない可能性があります
sync-proxy-could-not-connect = { $host }:{ $port } に接続できませんでした: { $error }
sync-proxy-proxied-inside = { $host } はプロキシ経由で要求されませんでした。プロキシがこのコンピューターやそのネットワークにアクセスする可能性があるためです（設定 → 閲覧 を参照）
sync-proxy-through-failed = プロキシ { $proxy } 経由で { $host }:{ $port } に接続できませんでした: { $error }
sync-proxy-unsupported = プロキシ { $proxy } には TLS で接続しますが、メールの接続では TLS を使用できません

## SOCKS の応答（RFC 1928）

sync-proxy-socks-general-failure = 一般的なエラー
sync-proxy-socks-not-allowed = ルールにより許可されていません
sync-proxy-socks-network-unreachable = ネットワークに到達できません
sync-proxy-socks-host-unreachable = サーバーに到達できません
sync-proxy-socks-connection-refused = サーバーが接続を拒否しました
sync-proxy-socks-ttl-expired = 接続が途中で期限切れになりました
sync-proxy-socks-command-not-supported = 接続に対応していません
sync-proxy-socks-address-not-supported = その種類のアドレスに対応していません
sync-proxy-socks-code = 応答 { $code }

## プロキシ自動設定（PAC）ファイル

sync-proxy-pac-bad-url = PAC ファイルのアドレスは http://、https://、file:// のいずれかで始める必要があります。
sync-proxy-pac-too-large = PAC ファイルが 1 MB を超えています。
sync-proxy-pac-unreadable = PAC ファイルが有効な JavaScript ではありません: { $error }
sync-proxy-pac-no-function = PAC ファイルに FindProxyForURL 関数がありません。
sync-proxy-pac-too-slow = PAC ファイルの応答に時間がかかりすぎました。
sync-proxy-pac-timed-out = PAC ファイルが時間内に応答しませんでした。
sync-proxy-pac-busy = PAC ファイルはほかのリクエストへの応答で手一杯です。
sync-proxy-pac-wedged = PAC ファイルが応答しなくなりました。
sync-proxy-pac-stopped = PAC ファイルのワーカーが停止しました。
sync-proxy-pac-failed = PAC ファイルを使用できませんでした: { $error }

## 設定のチェック

sync-proxy-problem-host = プロキシのサーバー名またはアドレスを入力してください。
sync-proxy-problem-port = プロキシのポート（1〜65535）を入力してください。
sync-proxy-problem-user = ユーザー名が長すぎるか、プロキシが受け付けられない文字が含まれています（HTTP プロキシではコロンは使えません）。
sync-proxy-problem-password = パスワードが長すぎる（最大 255 バイト）か、改行が含まれています。
sync-proxy-problem-tor-host = Tor が待ち受けるアドレス（127.0.0.1 など）を入力してください。
sync-proxy-problem-tor-port = Tor の SOCKS ポートを入力してください: 9050、Tor Browser の場合は 9150。
sync-proxy-problem-pac-url = http://、https://、file:// のいずれかで始まる PAC ファイルのアドレスを入力してください。
sync-proxy-problem-bypass = 直接接続するサーバーのリストが長すぎるか、改行やその他の制御文字が含まれています。

## 設定のテスト

sync-proxy-test-through = { $proxy } 経由で { $server } に接続しました。
sync-proxy-test-direct = { $server } に直接接続しました（この設定ではこのサーバーにプロキシを使いません）。
sync-proxy-test-reached = { $proxy } のプロキシに到達しました。プロキシ経由の接続全体をテストするには、アカウントを追加してください。
sync-proxy-test-unreachable = { $proxy } のプロキシに到達できませんでした: { $error }
sync-proxy-test-pac-loaded = PAC ファイルを読み込みました。プロキシ経由の接続全体をテストするには、アカウントを追加してください。
sync-proxy-test-nothing = この設定では独自のプロキシを使いません。

## 設定 → ネットワーク

network-proxy = プロキシ
network-explained = Web サービスへの接続と、（オフにしない限り）メールサーバーへの接続は、プロキシを経由できます。Proton Mail Bridge など、このコンピューター上のサーバーには常に直接接続します。
network-mode-system = システム
network-mode-direct = プロキシなし
network-mode-manual = 手動
network-mode-tor = Tor
network-mode-pac = 自動（PAC）
network-system-web = Web リクエストはシステムのプロキシを使います: { $proxy }。
network-system-web-none = システムに Web リクエスト用のプロキシが設定されていません。
network-system-mail = メールサーバーには ALL_PROXY のプロキシを使います: { $proxy }。
network-system-mail-none = メールサーバーには直接接続します。すべてのプロトコル用の設定である ALL_PROXY が設定されていません（HTTP_PROXY と HTTPS_PROXY は Web リクエスト専用です）。
network-direct-explained = システムのプロキシ設定に関係なく、すべてのサーバーに直接接続します。
network-kind = 種類
network-host = サーバー
network-host-placeholder = proxy.example.com
network-port = ポート
network-user = ユーザー名
network-password = パスワード
network-optional = 任意
network-password-kept = パスワードは保存されています。そのままにするには空欄のままにしてください。
network-password-forgotten = 保存すると、保存されているパスワードは消去されます。
network-forget-password = パスワードを消去
network-keep-password = パスワードを保持
network-remote-dns = プロキシ経由で名前を解決
network-remote-dns-caption = プロキシが各サーバーのアドレスを調べるため、Picacho がどのサーバーに接続するかがこのコンピューターの DNS に伝わりません。
network-bypass = 直接接続する対象
network-bypass-caption = プロキシを経由しないサーバーをカンマ区切りで指定します。名前（サブドメインも含む）、アドレス、10.0.0.0/8 のような範囲、ドットを含まない名前を表す <local> を使えます。
network-bypass-placeholder = intranet.example.com, 10.0.0.0/8, <local>
network-mail-too = メールサーバーにも使用
network-mail-too-caption = Web リクエストだけでなく、IMAP、POP3、SMTP、ManageSieve もプロキシ経由で接続します。HTTP プロキシでは、メールのポートへの CONNECT が許可されている必要があります。
network-tor-explained = このコンピューターで Tor が実行されている必要があります。すべての接続が Tor を経由し、サーバーごとに個別の回線を使います。Tor を迂回するものはないため、Tor が実行されていなければ何も接続しません。
network-tor-host = Tor のアドレス
network-tor-port = SOCKS ポート
network-tor-port-caption = Tor サービスは 9050、Tor Browser は 9150。
network-tor-privacy = Tor を使う場合、Picacho は自身で名前を解決しないため、差出人の DKIM、SPF、DMARC レコードやサーバーの DANE レコードを確認しません。
network-pac-url = PAC ファイルのアドレス
network-pac-url-caption = ネットワークで使われているプロキシ自動設定ファイル（多くは wpad.dat）の、http://、https://、file:// のアドレスです。常に直接取得されます。
network-pac-credentials = PAC ファイルが指定する、接続者の認証を求めるプロキシ用:
network-pac-last-error = 前回 PAC ファイルが失敗しました: { $error }。機能するまで、Picacho は直接接続します。
network-test = テスト
network-testing = テスト中…
network-save = 保存
network-saving = 保存中…
network-saved = ネットワークの設定を保存しました。

sync-proxy-kerberos-not-through-tor = Kerberos サインインは Tor を経由できません。システムの Kerberos がレルムのサーバーに直接接続するため、Tor を迂回してしまいます。設定 → ネットワーク で別の設定を選ぶか、別の方法でサインインしてください。
network-kerberos-tor = Kerberos でサインインするアカウントは Tor 経由では接続しません。システムの Kerberos が Tor を迂回してレルムのサーバーに接続してしまうためです。
network-kerberos-direct = Kerberos サインインは、このプロキシではなく、システムの Kerberos の設定（krb5.conf または Windows ドメイン）に従ってレルムのサーバーに問い合わせます。メールサーバー自体への接続はプロキシを経由します。
sync-proxy-pac-stopped-running = PAC ファイルを停止しました。実行時間が長すぎるか、メモリを使いすぎました。
sync-proxy-pac-no-process = PAC ファイルを実行するプロセスを開始できませんでした: { $error }

## アカウント独自のネットワーク設定

network-applies-to = 設定の対象
network-applies-to-profile = すべてのアカウント（プロファイル）
network-account-own = { $account }（独自の設定）
network-account-explained = { $account } はプロファイルの設定の代わりに独自の方法で接続できます。Tor や独自のプロキシを経由したり、サーバーに直接接続したりでき、ほかのアカウントはプロファイルの設定のままです。
network-accounts-own = 独自の設定があるアカウント: { $accounts }。
network-mode-profile = プロファイルの設定
network-account-follows = { $account } はプロファイルの設定（{ $mode }）に従います。
network-account-everything = このアカウントのすべての接続（メールサーバーへの接続と Web リクエスト）がこの方法を使います。
network-proton-push-tor = Proton Mail のプッシュ通知は Tor 経由では届きません。通知は Firebase 独自の接続で届くため、Tor を迂回してしまいます。代わりに Picacho が新着メールを確認します。
sync-proxy-proton-push-not-through-tor = Proton Mail のプッシュ通知は Tor を経由できません。通知は Firebase 独自の接続で届くため、Tor を迂回してしまいます。代わりに Picacho が新着メールを確認します。
sync-proxy-webview-cannot-follow = Proton が本人確認を求めていますが、ここではこのネットワーク設定で確認画面を表示できません。確認ウィンドウはパスワードを求めるプロキシを使えず、このシステムではプロキシ自体を使えません。サインインするには 設定 → ネットワーク で別の設定を選び、その後この設定に戻してください。

network-set-by-organization = Picacho の接続方法は組織が設定しているため、これらの設定はここでは変更できません。

network-organization-default = 組織がこれらの設定を推奨しています。ご自身の設定を保存すると置き換わります。

network-doh-explained = サーバー名を暗号化されたサービスで調べます。Picacho がどのサーバーに接続するかをネットワークから見えなくします。

network-doh-service = サービス

network-doh-off = オフ（システムの DNS）

network-doh-custom = カスタム

network-doh-address = アドレス

network-doh-address-caption = サービスの https アドレス（例: https://dns.example/dns-query）。

network-doh-tor = Tor がオンのときは Tor が名前を調べます。

network-encrypted-dns = 暗号化 DNS

network-dns-protocol = プロトコル

network-dns-over-https = DNS over HTTPS

network-dns-over-tls = DNS over TLS

network-dot-address-caption = サービス名。ポートが 853 以外ならポートも付けます（例: dns.example、dns.example:853）。

network-dns-over-quic = DNS over QUIC

network-doh-network = ネットワークの DNS サーバー

network-doh-network-caption = ネットワークの DNS サーバーが対応していれば暗号化し、対応していなければ「オフ」と同じように調べます。

network-dns-now-checking = ネットワークの対応状況を確認しています…

network-dns-now-encrypted = 現在は暗号化されています。{ $protocol }、ネットワークの DNS サーバー（{ $resolver }）。

network-dns-now-not-offered = 現在は暗号化されていません。ネットワークの DNS サーバーに、Picacho が使える暗号化接続がありません。

network-dns-now-unverified = 現在は暗号化されていません。ネットワークの DNS サーバーは対応していますが、接続先が本物か確認できませんでした。

network-dns-now-local = 現在、Picacho では暗号化していません。このコンピューター上の DNS サーバーが応答しており、暗号化しているかどうかは Picacho にはわかりません。
