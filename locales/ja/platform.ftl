# Picacho の日本語訳（locales/en から翻訳。各メッセージのコメントは
# そちらを参照してください）。

android-keys-security-keys-cant-be-used-on = このスマートフォンではセキュリティキーを使用できません。

android-keys-sign-in-cancelled = サインインをキャンセルしました。

android-keys-picacho-wasnt-allowed-to-use-the = Picacho にセキュリティキーの使用が許可されませんでした。もう一度差し込んで、Picacho による使用を許可してください。

android-keys-passkeys-cant-be-used-on-this = このスマートフォンではパスキーを使用できません。

android-keys-using-a-passkey-was-cancelled = パスキーの使用をキャンセルしました。

android-keys-open-picacho-to-use-a-passkey = パスキーを使うには Picacho を開いてください。

android-keys-no-passkey-for-this-proton-account = この Proton アカウントのパスキーが見つかりませんでした。別の方法か、認証アプリのコードを使ってください。

android-keys-passkeys-need-android-14-or-later = ここでパスキーを使うには Android 14 以降が必要です。セキュリティキーか、認証アプリのコードを使ってください。

android-keys-your-password-manager-didnt-let-picacho = パスワードマネージャーが Picacho による Proton のパスキーの使用を許可しませんでした。ほかのサイトのパスキーを要求できるのは、パスワードマネージャーが認識しているブラウザーだけです。セキュリティキーか、認証アプリのコードを使ってください。

android-keys-the-passkey-didnt-work = パスキーが機能しませんでした。

android-keys-the-passkey-didnt-work-2 = パスキーが機能しませんでした（{ $detail }）。

android-keys-the-passkeys-answer-couldnt-be-read = パスキーの応答を読み取れませんでした。

android-keys-the-passkeys-answer-was-incomplete = パスキーの応答が不完全でした。

android-saving-isnt-available-yet = 保存はまだ利用できません

android-couldnt-save-the-file = ファイルを保存できませんでした

android-saved-file-couldnt-be-checked = 保存したファイルを読み直して確認できませんでした。

android-could-not-open-the-browser = ブラウザーを開けませんでした

android-proton-wants-to-check-that-its = Proton が本人確認を求めていますが、確認画面を表示できませんでした。

android-sign-in-cancelled = サインインをキャンセルしました。

android-unlock-picacho = Picacho のロックを解除

android-use-passcode = パスコードを使用

android-the-fingerprint-or-face-prompt-couldnt = 指紋または顔認証の画面を表示できませんでした。

android-this-phones-android-is-too-old = このスマートフォンの Android は古いため、指紋または顔認証によるロック解除を使用できません。

ios-keys-this-device-cant-read-security-keys = このデバイスには NFC がないため、セキュリティキーを読み取れません。別のデバイスのパスキーか、認証アプリのコードを使ってください。

ios-keys-that-isnt-a-security-key = それはセキュリティキーではありません。セキュリティキーを iPhone の上部に近づけてください。

ios-keys-hold-your-security-key-still = セキュリティキーを iPhone の上部に近づけたまま、動かさないでください。

ios-keys-sign-in-cancelled = サインインをキャンセルしました。

ios-keys-no-security-key-was-found-hold = セキュリティキーが見つかりませんでした。iPhone の上部に平らに当てて、もう一度お試しください。

ios-keys-using-the-security-key-was-cancelled = セキュリティキーの使用をキャンセルしました。

ios-proton-wants-to-check-that-its = Proton が本人確認を求めていますが、確認画面を表示できませんでした。

ios-verify-that-its-you = 本人確認

ios-sign-in-cancelled = サインインをキャンセルしました。

main-cannot-find-the-application-data-directory = アプリケーションのデータディレクトリが見つかりません

main-picacho-is-already-running-but-isnt = Picacho はすでに実行中ですが、応答していません。終了してから、もう一度 Picacho を開いてください。
main-no-such-profile = 「{ $name }」というプロファイルはありません。プロファイル: { $profiles }。

cli-see-help = コマンドと指定できる内容は「picacho help」で確認できます。
cli-unknown-option = ここには「{ $option }」というオプションはありません。
cli-needs-value = 「{ $option }」の後には値が必要です。
cli-not-a-number = 「{ $value }」は「{ $option }」に指定できる数値ではありません。
cli-search-needs-words = 検索する内容を指定してください。
cli-unexpected = 「{ $command }」には「{ $argument }」を指定できません。
cli-body-unreadable = メッセージの本文を読み込めませんでした: { $error }
cli-body-too-long = メッセージの本文が Picacho で扱える長さを超えています。
cli-not-a-file = 「{ $path }」は添付できるファイルではありません。
cli-no-answer = Picacho が時間内に応答しませんでした。
cli-other-version = 実行中の Picacho はこの要求を理解できません。終了してから、もう一度 Picacho を開いてください。
cli-bad-request = Picacho は要求を読み取れませんでした: { $detail }
cli-busy = Picacho はほかの要求を処理中です。少ししてからもう一度お試しください。
cli-unavailable = Picacho は今これを実行できません。
cli-locked = Picacho はロックされています。ロックを解除してから、もう一度お試しください。
cli-lock-off = アプリロックはオフです。設定 → プライバシー でオンにしてください。
cli-no-such-account = 「{ $account }」というアカウントはありません。
cli-needs-attention = 確認する前に、Picacho で対応が必要です。
cli-throttled = サーバーから、次の確認まで待つよう求められました。
cli-not-checked = Picacho が停止する前に確認されませんでした。
cli-scope = 設定 → プライバシー → このコンピューター上のプログラム で、プログラムにこの操作が許可されていません。「{ $scope }」が必要です。
cli-scope-folder = 設定 → プライバシー → このコンピューター上のプログラム で、このフォルダーはプログラムに見えないようになっています。
cli-policy = 組織のポリシー（{ $key }）により、プログラムにこの操作は許可されていません。
cli-paused = 設定 → プライバシー で、エージェントのアクセスが一時停止されています。プログラムが Picacho にメールについて問い合わせられるようにするには、「エージェントのアクセスを一時停止」をオフにしてください。

cli-cancelled = 要求は完了する前にキャンセルされました。
cli-no-such-message = ここでプログラムが読み取れるメッセージ「{ $id }」はありません。
cli-no-such-attachment = このメッセージには添付ファイル { $part } がありません。「picacho attachment list」で添付ファイルを確認できます。
cli-not-downloaded = これはこのコンピューターにありません。Picacho でメッセージを開いてダウンロードしてから、もう一度お試しください。
cli-kept-in-memory = このメッセージは暗号化されているか、ゼロアクセスのメールボックスにあるため、Picacho は保持している内容をプログラムに渡しません。
cli-too-large = 「{ $name }」は、ここで Picacho が許可しているサイズを超えています。
cli-file-exists = 「{ $path }」はすでに存在します。置き換えるには --overwrite を使ってください。
cli-path-refused = Picacho は、プログラムが「{ $path }」を使うことを許可していません（{ $reason }）。リンク、隠しファイルやフォルダー、システムのフォルダー、アプリ自身のデータは、プログラムから保護されています。
cli-see-command-help = 指定できる内容は「picacho help { $command }」で確認できます。
cli-unknown-format = 「{ $format }」という形式はありません。json、jsonl、markdown、plain のいずれかを使ってください。
cli-unknown-command = 「{ $command }」というコマンドはありません。
cli-input-source = 「{ $value }」では入力元が分かりません。標準入力には - を、ファイルには @FILE を使ってください。
cli-stdin-twice = 標準入力を読み取れるのは、--input-json と --body-file のどちらか一方だけです。
cli-bad-idempotency-key = べき等キーは、英字、数字、ドット、コロン、ハイフン、アンダースコアの 1 〜 { $max } 文字です。
cli-input-invalid = この入力は、ここで Picacho が受け付ける要求ではありません: { $error }
cli-stdin-is-terminal = 標準入力はターミナルですが、--non-interactive が指定されています。入力をパイプで渡すか、ファイルを指定してください。
cli-input-unreadable = 入力を読み取れませんでした: { $error }
cli-input-too-long = 入力が Picacho で扱える長さを超えています。
cli-not-all-checked = すべてのアカウントを確認できたわけではありません。
cli-key-reused = このべき等キーは、別の要求にすでに使われています。
cli-in-progress = このべき等キーで最初に送られた要求が、まだ処理中です。少ししてからもう一度お試しください。
cli-declined = この変更は許可されなかったため、何も行われませんでした。
cli-confirmation-required = この変更にはあなたの確認が必要ですが、要求したプログラムがあなたに確認できなかったため、何も行われませんでした。変更は Picacho で行えます。
cli-draft-in-use = { $reason ->
    [open] この下書きは Picacho で開かれているため、閉じるまでプログラムは変更も削除もできません。
    [scheduled] この下書きは送信予約されているため、プログラムは変更も削除もできません。
   *[other] この下書きは送信中のため、プログラムは変更も削除もできません。
}
cli-shim-no-location = このプログラムの場所を特定できません: { $error }
cli-shim-not-found = { $dir } の隣にも 1 つ上のフォルダーにも Picacho がありません。Picacho をインストールし直してください。
cli-shim-cannot-start = Picacho（{ $program }）を起動できませんでした: { $error }
cli-shim-lost = Picacho（{ $program }）を見失いました: { $error }
cli-shim-started-by-itself = このプログラムは、それ自身の別のコピーから起動されました。Picacho 本体のプログラムがあるべき場所に、このプログラムのコピーが置かれていませんか。Picacho をインストールし直してください。
