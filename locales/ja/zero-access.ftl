# Picacho の日本語訳（locales/en から翻訳。各メッセージのコメントは
# そちらを参照してください）。

## 封印されたデータ

zero-access-cant-be-opened = このデバイスにある鍵では開けません。変更されたか、別の鍵で封印されています。
zero-access-not-an-encrypted-file = これは Pinal の暗号化ファイルではありません。
zero-access-unknown-key-version = これは Pinal Mail の鍵のバージョン { $version } で封印されていますが、このデバイスはその鍵を受け取っていません。受け取るには、もう一度 Pinal Mail にサインインしてください。
zero-access-not-a-sealed-message = これは封印された Pinal Mail のメッセージではありません。
zero-access-not-a-sealed-object = これは封印された Pinal のカレンダー項目または連絡先ではありません。
zero-access-index-too-large = 封印されたメッセージのインデックスが、どのメッセージにもあり得ない大きさです。

## 鍵の付与

zero-access-grant-signature-invalid = Pinal Accounts の鍵の付与が、アカウントの ID 鍵で署名されていません。
zero-access-grant-malformed = Pinal Accounts の鍵の付与が不正な形式です（{ $field }）。
zero-access-grant-unsupported = Pinal Accounts から、このバージョンの Picacho では読み取れない鍵の付与が送信されました。Picacho をアップデートしてください。
zero-access-grant-for-another-sign-in = Pinal Accounts から、別のサインイン用の鍵の付与が送信されました。
zero-access-grant-for-another-account = Pinal Accounts から、別のアカウント用の鍵の付与が送信されました。
zero-access-identity-key-changed = Pinal アカウントの ID 鍵がこのデバイスの知っているものと異なるため、鍵を受け入れませんでした。Pinal Accounts でアカウントの鍵をリセットした場合は、このアカウントを Picacho から削除して、もう一度追加してください。
zero-access-grant-unknown-mode = Pinal Accounts によると、Mail は Picacho の知らないモード（{ $mode }）になっています。Picacho をアップデートしてください。
zero-access-grant-key-mismatch = Pinal Accounts の鍵の付与に含まれる鍵が、アカウントが公開している鍵と異なります。
zero-access-couldnt-reach-pinal-accounts = メールの鍵を取得するために Pinal Accounts に接続できませんでした。接続を確認して、もう一度サインインしてください。
zero-access-grant-refused = Pinal Accounts がこのサインインにメールの鍵を渡しませんでした。もう一度サインインしてください。
zero-access-pinal-accounts-answered = メールの鍵を要求したところ、Pinal Accounts が { $status } を返しました。

## Pinal Mail の API

zero-access-not-zero-access = この Pinal Mail アカウントはゼロアクセスではなくなりました。IMAP で読むには、もう一度サインインしてください。
zero-access-start-over = Pinal Mail はこの一覧の続きの位置を把握していないため、最初から読み込み直します。
zero-access-changed-elsewhere = その間にほかの場所で変更されました。再読み込みするので、まだ必要であればもう一度変更してください。
zero-access-not-sealed-yet = Pinal Mail は、ゼロアクセスをオンにする前に保存していたデータをまだ封印しています。しばらくしてからもう一度お試しください。
zero-access-unexpected-answer = Pinal Mail から Picacho が想定していない応答が返されました。
zero-access-answer-too-large = Pinal Mail の応答が、あり得ない大きさでした。
zero-access-couldnt-reach-pinal-mail = Pinal Mail に接続できませんでした。接続を確認してください。
zero-access-sign-in-again-for-access = このサインインではそれは許可されていません。カレンダーと連絡先へのアクセスを許可して、もう一度 Pinal Mail にサインインしてください。
zero-access-add-a-recipient = 宛先を 1 つ以上追加してください。

## サインイン

zero-access-confirmation-code = Pinal にコード { $code } が表示されます。同じコードの場合にのみ許可してください。
zero-access-calendar-access-refused = Pinal はこのサインインにカレンダーと連絡先へのアクセスを許可しませんでした。
zero-access-no-keys = このデバイスには Pinal Mail の鍵がありません。取得するには、もう一度 Pinal Mail にサインインしてください。
zero-access-keys-rotated = Pinal Mail の鍵が変更されました。新しい鍵を取得するには、もう一度 Pinal Mail にサインインしてください。

## メール

zero-access-no-such-mailbox = Pinal Mail にメールボックス { $name } はありません。
zero-access-not-from-this-account = このメッセージはこの Pinal Mail アカウントのものではありません。
zero-access-not-listed-yet = このメッセージはまだ Pinal Mail から一覧に取得されていません。メールを確認してから、もう一度お試しください。
zero-access-message-too-large = このメッセージは Picacho で開けるサイズを超えています。
zero-access-label-not-allowed = Pinal Mail ではラベル「{ $label }」を保持できません。スペースや引用符を含まない英字、数字、記号を使ってください。
zero-access-folder-name-not-allowed = フォルダー名は空にできず、「/」を含めることもできません。
zero-access-unopenable-subject = （このメッセージはこのデバイスにある鍵では開けません）

## カレンダーと連絡先

zero-access-only-zero-access-accounts = 封印されたカレンダーと連絡先を保持するのは、ゼロアクセスの Pinal Mail アカウントだけです。
zero-access-not-a-pinal-collection = これは Pinal Mail の封印されたカレンダーまたはアドレス帳ではありません。
zero-access-object-too-large = この項目は Pinal Mail には大きすぎます。
zero-access-object-without-uid = この項目には識別子（UID）がありません。
zero-access-app-passwords-need-open-mode = Pinal Mail がアプリパスワードを受け付けませんでした。アプリパスワードは、Pinal の「プライバシー」タブでオンにするオープンモードでのみ使えます。
zero-access-not-an-app-password = それは Pinal のアプリパスワードではありません。Pinal の「プライバシー」タブで作成してください。abcd2345-efgh6789-… のような形式です。

## 設定

zero-access-title = ゼロアクセスメール
zero-access-off = ゼロアクセス保存はオフです
zero-access-off-about = Pinal アカウントで Pinal Mail 用にオンにしてから、ここでもう一度サインインしてください。
zero-access-mode-private = プライベートモード: Pinal のサーバーはメール、カレンダー、連絡先を読めません。読めるのは、あなたの鍵を持つ Pinal 独自のアプリだけです。
zero-access-mode-open = オープンモード: 標準のメールアプリもアプリパスワードでサインインでき、そのために Pinal のサーバーが鍵をメモリ内に保持します。
zero-access-read-sealed = Picacho は封印されたまま読み込み、このデバイス上で開きます。検索もここで実行されます。
zero-access-read-with-app-password = Picacho は、ほかのメールアプリと同様に、アプリパスワードを使って IMAP で読み込みます。
zero-access-privacy-tab = プライバシーの設定
zero-access-app-password = 代わりにアプリパスワードを使う
zero-access-app-password-about = オープンモードでは、ここで開く代わりに、ほかのメールアプリと同様に IMAP と SMTP でこのメールボックスを読み込みます。アプリパスワードは Pinal の「プライバシー」タブで作成してください。
zero-access-use-app-password = アプリパスワードを使用
zero-access-open-here-instead = 代わりにこのデバイスでメールを開く
zero-access-open-here-instead-about = プライベートモードと同様に、このデバイス上の鍵でこのメールボックスを封印したまま読むには、もう一度 Pinal にサインインしてください。

zero-access-sealed-name = （名前を開けません）
zero-access-someone-elses-collection = これは他の人があなたと共有しています。変更や共有ができるのは所有者だけです。
zero-access-shared-to-read = これは読み取り専用であなたと共有されています。
zero-access-shares-to-read-or-write = Pinal Mail での共有は、読み取り、または読み取りと書き込みです。
zero-access-their-key = 相手の鍵：{ $fingerprint }。相手の設定に表示される鍵と一致するはずです。
zero-access-their-key-changed = 相手の鍵が { $fingerprint } に変わりました。本人に確認してから、アクセス権を選び直してください。
zero-access-shared-by = { $address } が共有
zero-access-leave-book-title = アドレス帳から退出しますか？
zero-access-leave-book-body = 「{ $name }」があなたのアドレス帳から削除されます。所有者のもとには残り、所有者は再度共有できます。
zero-access-left-book = アドレス帳から退出しました。
zero-access-key = あなたの鍵
zero-access-key-about = カレンダーやアドレス帳をあなたと共有する人が、表示された鍵と照合できます。
zero-access-seal-names = カレンダーとアドレス帳の名前を隠す
zero-access-seal-names-about = 名前と色をこのデバイス上で封印し、Pinal のサーバーが読めないようにします。オフにしても、封印済みの名前は封印されたままです。
zero-access-names-sealed = 名前は封印されています。
zero-access-names-readable = 新しい名前は封印されません。
zero-access-publish-busy = 予定が入っている時間を表示
zero-access-publish-busy-about = 会う時間を探す人に、予定が入っている時間だけが表示され、内容は表示されません。Pinal のサーバーはこの時間を読めます。
zero-access-busy-published = 予定が入っている時間を表示しています。
zero-access-busy-withdrawn = 予定が入っている時間を表示していません。
