# Picacho の日本語訳（locales/en から翻訳。各メッセージのコメントは
# そちらを参照してください）。

forwarding-description = 説明

forwarding-display-name = 表示名

forwarding-the-name-recipients-see-like-jane = 受信者に表示される名前（例: 山田 花子）

forwarding-unknown-contact = 不明な連絡先

forwarding-last-written = 最終送信: { $date }

forwarding-received = 受信

forwarding-sent = 送信

forwarding-d-total = { $what } { $recent }（{ $contact_recent_days } 日）· 合計 { $total }{ $partial ->
        [yes] +
       *[no] {""}
    }

forwarding-cancel = キャンセル

forwarding-forwarding = 転送

forwarding-add-service = サービスを追加

forwarding-add-a-service = サービスを追加

forwarding-api-key = API キー

forwarding-proton-account = Proton アカウント

forwarding-proton-pass-extra-password = Proton Pass の追加パスワード

forwarding-proton-password = Proton のパスワード

forwarding-sign-in-to-proton-pass-to-manage = Proton が Proton Pass のセッションを終了しました。これらのエイリアスを管理するには、もう一度 Proton Pass にサインインしてください。

forwarding-proton-ended-the-pass-session-sign-in = Proton はこれらのエイリアスを Proton Pass に保管しており、Proton Pass には個別にサインインします。アカウントの Proton のパスワードでサインインしてください。

forwarding-sign-in = サインイン…

forwarding-sign-in-to-proton-pass-again = Proton Pass にサインイン…

forwarding-signed-in-to-proton-pass = Proton Pass にサインインしました

forwarding-proton-pass-signs-in-on-its-own = Proton がこれらのエイリアスを保管する Proton Pass には個別にサインインします。Proton はメールのサインインに Proton Pass へのアクセスを与えないためです。保存されるのは Pass のセッションだけで、システムのキーチェーンに保管されます。パスワードは保存されません。

forwarding-only-if-you-protect-proton-pass = Proton Pass を追加パスワードで保護している場合のみ。API キーと同様に、システムのキーチェーンに保管されます。

forwarding-no-proton-account = 直接サインインしている Proton アカウントがないか、各アカウントのエイリアスはすでに一覧にあります。先に Proton アカウントを（Proton Mail Bridge を経由せずに）追加してください。

forwarding-open = 開く

forwarding-server = サーバー

forwarding-only-for-a-self-hosted-server = セルフホストのサーバーの場合のみ。空欄の場合は { $default_server } を使います。

forwarding-connecting = 接続中…
forwarding-loading-proton-addresses = Proton のアドレスとエイリアスを読み込み中…

forwarding-connect = 接続

forwarding-alias = エイリアス { $count } 個

forwarding-to = 転送先: { $email }

forwarding-to-any-mailbox = 転送先: 任意のメールボックス

forwarding-more = その他

forwarding-remove-its-aliases-keep-working-picacho = { $label } を削除しますか？エイリアスは引き続き機能しますが、Picacho での管理は停止します。

forwarding-remove = 削除

forwarding-a-removed-mailbox = 削除されたメールボックス

forwarding-any-mailbox = 任意のメールボックス

forwarding-where-the-aliases-mail-arrives-any = エイリアス宛てのメールが届く場所です。「任意のメールボックス」はすべてのアカウントを探します。

forwarding-send-as-an-alias-by-choosing = 差出人でエイリアスを選ぶと、エイリアスとして送信できます。送信は { $mailbox } から行われ、これは { $label } で確認済みのメールボックスである必要があります。

forwarding-only-relays-replies-to-mail-it = { $label } は転送したメールへの返信のみを中継します。新しいメッセージをエイリアスとして送信することはできません。

forwarding-forwards-to = 転送先

forwarding-new-alias = 新しいエイリアス

forwarding-no-mailbox-here-receives-its-aliases = このエイリアスを受信するメールボックスがまだありません。「転送先」で選んでください。

forwarding-cant-write-as-new-mail-and = { $aliases } は自身として送信できません。新規メールと返信はエイリアスとして送信され、受信・送信したメールでは、そのアドレスがあった場所に使用したエイリアスが表示されます。

forwarding-send-only-as-aliases = エイリアスとしてのみ送信

forwarding-no-aliases-yet = エイリアスはまだありません。

forwarding-no-alias-matches = 一致するエイリアスはありません。

forwarding-of-aliases = エイリアス { $count } 個中 { $first }–{ $end }

forwarding-first = « 最初

forwarding-previous = ‹ 前へ

forwarding-page-of = { $pages } ページ中 { $page } ページ · { $label }

forwarding-next = 次へ ›

forwarding-last = 最後 »

forwarding-a-prefix = { $to_lowercase }のプレフィックス

forwarding-a-random-prefix = ランダムなプレフィックス

forwarding-creates = { $prefix }{ $suffix } を作成します

forwarding-creates-with = { $suffix } で { $random }を作成します

forwarding-creates-with-this-domain-only-takes = { $suffix } で { $random }を作成します。このドメインではランダムなエイリアスのみ作成できます。

forwarding-loading-domains = ドメインを読み込み中…

forwarding-default-domain = デフォルトのドメイン

forwarding-wont-make-more-aliases-on-this = { $label } では、このプランでこれ以上エイリアスを作成できません。

forwarding-couldnt-list-domains-new-aliases-use = ドメインを一覧表示できませんでした: { $e }。新しいエイリアスにはデフォルトのドメインを使います。

forwarding-try-again = 再試行

forwarding-new-alias-2 = 新しいエイリアス

forwarding-forwards-to-2 = { $email } に転送

forwarding-random-prefix = ランダムなプレフィックス

forwarding-creating = 作成中…

forwarding-create = 作成

forwarding-forward-mail-sent-to-this-alias = このエイリアス宛てのメールを転送

forwarding-off = オフ

forwarding-own-account = 独自のアカウント

forwarding-save = 保存

forwarding-delete-mail-sent-to-it-will = { $email } を削除しますか？このアドレス宛てのメールは拒否されます。

forwarding-delete = 削除

forwarding-reverse-aliases = リバースエイリアス

forwarding-refresh = 更新

forwarding-writing-to-one-of-these-from = メールボックスからこれらのいずれかに送信すると、エイリアスとして送信されます。ここでは一部が隠されています。使うにはコピーしてください。

forwarding-loading = 読み込み中…

forwarding-adding = 追加中…

forwarding-add = 追加

forwarding-delete-the-contact-its-reverse-alias = 連絡先 { $title } を削除しますか？そのリバースエイリアスは機能しなくなります。

forwarding-none-yet-simplelogin-makes-one-for = まだありません。{ $label } は、このエイリアスにメールを送ってきた人や、このエイリアスからメールを送った人ごとに作成します。新しい相手に送るには、上で追加してください。

forwarding-no-contact-matches = 一致する連絡先はありません。

forwarding-of-contacts = 連絡先 { $total_shown } 件中 { $first }–{ $end }

forwarding-blocked = ブロック中

forwarding-copy-reverse-alias = リバースエイリアスをコピー

forwarding-copy-reverse-alias-2 = リバースエイリアスをコピー

forwarding-unblock-contact = 連絡先のブロックを解除

forwarding-block-contact = 連絡先をブロック

forwarding-delete-contact = 連絡先を削除…

forwarding-contact-deleted = 連絡先を削除しました

forwarding-enter-the-address-you-want-to = 送信先のアドレスを入力してください。

forwarding-reverse-alias-for-ready-copied = { $contact } のリバースエイリアスの準備ができました · コピーしました

forwarding-default-recipient = デフォルトの受信者

forwarding-an-alias-needs-at-least-one = エイリアスには少なくとも 1 つのメールボックスが必要です。

forwarding-refresh-aliases = エイリアスを更新

forwarding-remove-service = サービスを削除…

forwarding-copy-address = アドレスをコピー

forwarding-add-description = 説明を追加…

forwarding-edit-description = 説明を編集…

forwarding-set-display-name = 表示名を設定…

forwarding-edit-display-name = 表示名を編集…

forwarding-unpin = ピン留めを解除

forwarding-pin = ピン留め

forwarding-encrypt-with-pgp = PGP で暗号化

forwarding-hide-reverse-aliases = リバースエイリアスを隠す

forwarding-show-reverse-aliases = リバースエイリアスを表示

forwarding-show-in-its-mailbox = 所属するメールボックスに表示

forwarding-show-as-its-own-account = 独立したアカウントとして表示

forwarding-delete-alias = エイリアスを削除…

forwarding-delete-address = アドレスを削除…

forwarding-the-mailbox-you-write-from = 送信元のメールボックス
