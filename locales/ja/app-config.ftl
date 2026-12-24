# Picacho の日本語訳（locales/en から翻訳。各メッセージのコメントは
# そちらを参照してください）。

developer-title = 開発者
app-config-title = 構成
app-config-explained = サインインの登録情報、サーバー、サービスキーです。通常は Picacho のビルド時に（.env から）組み込まれます。各フィールドの初期値はビルドの値、または Picacho が環境変数から読み取る値です。ここで保存した値が代わりに使われ、「デフォルトを使用」で元に戻せます。
app-config-applies = 新しいサインインとリクエストには、保存した値がすぐに使われます。追加済みのアカウントは、もう一度サインインするまでサインイン時の登録情報を使い続けます。
app-config-secrets = ここで保存した値は Picacho のデータベースではなくシステムのキーチェーンに保管され、バックアップには含まれません。

## Picacho の外部での変更

app-config-outside-notice = 開発者向けの構成が Picacho の外部で変更されました。設定 → 開発者 で確認するまで使用されません。
app-config-outside-warning = キーチェーン内の開発者向けの構成が Picacho の外部で変更されました。選択するまで、Picacho はデフォルト値を使います。これらの値は自分で変更した場合にのみ使用してください。サインイン、トークン、メールの送信先を決める値です。
app-config-outside-removed = 保存されていた構成はキーチェーンから削除されました。
app-config-outside-empty = （空）
app-config-outside-accept = これらの値を使用
app-config-outside-discard = 破棄

## グループ

app-config-group-google = Google
app-config-group-microsoft = Microsoft
app-config-group-fastmail = Fastmail
app-config-group-dropbox = Dropbox（大きな添付ファイル）
app-config-group-pinal = Pinal
app-config-group-push-relay = プッシュリレー（セルフホスト）
app-config-group-proton = Proton Mail
app-config-group-proton-push = Proton のプッシュ通知
app-config-group-proton-pass = Proton Pass
app-config-group-firebase = Firebase（Proton のプッシュ）
app-config-group-translation = 翻訳サービス
app-config-group-local-ai = ローカル AI モデル

## 値

app-config-google-client-id = OAuth クライアント ID
app-config-google-client-secret = OAuth クライアントシークレット
app-config-microsoft-client-id = Entra アプリケーション（クライアント）ID
app-config-fastmail-client-id = OAuth クライアント ID
app-config-dropbox-app-key = アプリキー
app-config-pinal-accounts = Pinal Accounts サーバー
app-config-pinal-client-id = OAuth クライアント ID
app-config-pinal-mail-domains = メールドメイン（カンマ区切り）
app-config-pinal-imap = IMAP サーバー（ホスト:ポート）
app-config-pinal-smtp = SMTP サーバー（ホスト:ポート）
app-config-pinal-mail-api = ゼロアクセスメール用の Mail API（アドレス）
app-config-push-relay = 即時通知用のプッシュリレー（アドレス）
app-config-proton-app-token = アプリ名トークン
app-config-proton-app-version = アプリのバージョン
app-config-proton-app-platform = プラットフォームの上書き
app-config-proton-push-app-token = アプリ名トークン
app-config-proton-push-app-version = アプリのバージョン
app-config-proton-push-app-platform = プラットフォーム
app-config-proton-pass-app-token = アプリ名トークン
app-config-proton-pass-app-version = アプリのバージョン
app-config-proton-pass-app-platform = プラットフォーム
app-config-fcm-api-key = Web API キー
app-config-fcm-app-id = Android アプリ ID
app-config-fcm-project-id = プロジェクト ID
app-config-fcm-sender-id = 送信者 ID（プロジェクト番号）
app-config-fcm-package = Android パッケージ名
app-config-fcm-cert-sha1 = 署名証明書の SHA-1
app-config-fcm-vapid-key = Web プッシュの VAPID キー
app-config-deepl-api-key = DeepL API キー
app-config-libretranslate-api-key = LibreTranslate API キー（キーのない自前のサーバーでは不要）
app-config-libretranslate-url = LibreTranslate サーバー
app-config-models-url = モデルのダウンロード元（公開ファイルとして検証されます）
app-config-local-models = 未公開モデルのフォルダー

app-config-local-fonts = 未公開の絵文字フォントのフォルダー

## 各値の出どころ

app-config-source-default = { $variable } · デフォルト
app-config-source-default-none = { $variable } · 未設定
app-config-source-fallback = { $variable } · 未設定のため { $fallback }
app-config-source-settings = { $variable } · ここで設定
app-config-source-off = { $variable } · ここでオフ
app-config-use-default = デフォルトを使用

## 保存

app-config-save = 保存
app-config-saving = 保存中…
app-config-saved = 構成を保存しました
app-config-unchanged = 変更はありません
app-config-invalid-text = 改行やその他の制御文字は含められません。
app-config-invalid-url = http または https のアドレスではありません。
app-config-invalid-dropbox-app-key = Dropbox のアプリキー（英数字）ではありません。
app-config-invalid-server = ホストとポート（mail.example.com:993 など）ではありません。
app-config-invalid-push-relay = ホストの後に何も付かない https のアドレスではありません（http はこのデバイスのみ）。

app-config-invalid-libretranslate-url = https のアドレスではない（http はこのコンピューターのみ）か、ユーザー名、パスワード、クエリ、フラグメントを含んでいます。
app-config-unknown = 設定で指定できる値ではありません。

## 開発者: 診断

developer-diagnostics-title = 診断
developer-diagnostics = 診断の概要
developer-diagnostics-caption = Picacho のバージョン、ビルド、プラットフォームと、各構成値の出どころです（値、アドレス、フォルダーは含みません）。バグ報告に貼り付けるためのものです。
developer-copy-diagnostics = コピー
developer-diagnostics-copied = 診断情報をコピーしました
developer-logs = ログ
developer-logs-caption = ウィンドウとバックグラウンドプロセスが最後に書き込んだ行です。ログは Picacho をターミナルから起動していない場合にのみ保存されます。
developer-refresh-logs = 更新
developer-open-folder = 開く
developer-log-none = まだログはありません。
developer-log-empty = ログは空です。
developer-couldnt-open-folder = フォルダーを開けませんでした: { $error }

## 開発者: データの場所

developer-locations-title = データの場所
developer-location-data = データ（アカウント、メールキャッシュ、データベース）
developer-location-settings = 設定（settings.json、ショートカット、テーマ）
developer-location-state = ウィンドウの状態（state.json）
developer-location-cache = キャッシュ（削除しても安全）
developer-location-models = ローカル AI モデル
developer-location-logs = ログ
developer-location-profiles = その他のプロファイル
developer-location-keychain = キーチェーンのサービス
developer-location-keychain-caption = パスワード、トークン、開発者向けの構成は、この名前でシステムのキーチェーンに保管されます。

## 開発者: スマートフォンのレイアウトのプレビュー

developer-preview-title = スマートフォンのレイアウトのプレビュー
developer-preview = スマートフォンのレイアウトを表示
developer-preview-caption-set = ここで選択済みです。次回 Picacho の起動時に有効になります。
developer-preview-caption-env-on = デフォルトでオン（PICACHO_MOBILE）。次回 Picacho の起動時に有効になります。
developer-preview-caption-env-off = デフォルトでオフ（PICACHO_MOBILE）。次回 Picacho の起動時に有効になります。
developer-preview-top = 上の余白（ポイント）
developer-preview-bottom = 下の余白（ポイント）
developer-preview-inset-caption = 空欄の場合: { $points }（デフォルト）。
developer-preview-saved = 保存しました。次回 Picacho の起動時に有効になります。
developer-preview-bad-inset = 上下の余白は、それぞれ 0〜200 のポイント数で指定してください。

## 開発者: サブタブ

developer-tab-general = 一般
developer-tab-logs = ログ
developer-logs-title = ログ

app-config-group-tuta = Tuta Mail
app-config-tuta-client-version = クライアントのバージョン
app-config-tuta-client-name = クライアント名
app-config-tuta-platform = プラットフォームの上書き
app-config-tuta-api = API サーバー
app-config-tuta-mail-namespace = メール名前空間
app-config-tuta-system-sender = システム送信者
app-config-invalid-mail-namespace = 英小文字だけではありません。
app-config-invalid-address = メールアドレスではありません。
app-config-invalid-tuta-platform = linux、macos、windows、android、ios、web のいずれでもありません。
