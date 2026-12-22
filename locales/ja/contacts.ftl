# Picacho の日本語訳（locales/en から翻訳。各メッセージのコメントは
# そちらを参照してください）。

contacts-contacts = 連絡先

contacts-in-your-address-book-the-composer = { $count ->
        [0] 保存されたアドレスはありません。
       *[other] { $count } 件のアドレスが保存されています。
    }

contacts-contacts-server-carddav = 連絡先サーバー（CardDAV または LDAP）

contacts-signed-in-as-read-read-again = { $how ->
        [account] { $user }（{ $email } アカウント経由）· 読み込み: { $synced }
        [anonymous] サインインなし · 読み込み: { $synced }
        [kerberos] Kerberos を使用 · 読み込み: { $synced }
        [browser] ブラウザでサインイン済み · 読み込み: { $synced }
       *[password] { $user } · 読み込み: { $synced }
    }

contacts-reading = 読み込み中…

contacts-read-now = 今すぐ読み込む

contacts-disconnect = 切断

contacts-new-address-book = 新しいアドレス帳

contacts-make-address-book = アドレス帳を作成

contacts-read-and-edit-your-address-books = Fastmail、iCloud、Nextcloud、Radicale、その他の CardDAV サーバー、または Active Directory や OpenLDAP などの LDAP ディレクトリ。

contacts-server = サーバー

contacts-user-name = ユーザー名

contacts-password = パスワード

contacts-client-id = クライアント ID

contacts-connecting = 接続中…

contacts-connect = 接続

contacts-files = ファイル

contacts-vcard-files = vCard、CSV、LDIF ファイル

contacts-files-hint = 「インポート」は vCard（2.1、3.0、4.0）、CSV（Google、Outlook、Thunderbird から書き出したもの）、LDIF ファイルを読み込みます。

contacts-import = インポート…

contacts-export = エクスポート…

contacts-export-csv = CSV をエクスポート…

contacts-export-ldif = LDIF をエクスポート…

contacts-remove-those-on-this-computer = このデバイス上の連絡先を削除

contacts-read-contacts = { $n } 件の連絡先を読み込みました

contacts-import-2 = インポート

contacts-imported-contacts = { $n } 件の連絡先をインポートしました

contacts-contacts-vcf = 連絡先.vcf

contacts-contacts-csv = 連絡先.csv

contacts-contacts-ldif = 連絡先.ldif

contacts-exported-contacts = { $n } 件の連絡先をエクスポートしました

contacts-read-contacts-from = { $email } から { $n } 件の連絡先を読み込みました

contacts-the-server-has-no-one-else = サーバーにはほかに該当する人はいません。

contacts-found-1-more-on-the-server = サーバーでさらに 1 件見つかりました

contacts-found-more-on-the-server = サーバーでさらに { $n } 件見つかりました

contacts-write-the-new-name-in-the = 先にフィールドに新しい名前を入力してください。

contacts-renamed-the-address-book = アドレス帳の名前を { $name } に変更しました

contacts-deleted-the-address-book = アドレス帳を削除しました

contacts-made-the-address-book = アドレス帳 { $name } を作成しました

contacts-saved = { $name } を保存しました

contacts-address-books = アドレス帳

contacts-rename-or-delete-the-servers-address = サーバーのアドレス帳の名前を変更または削除します。

contacts-show = 表示

contacts-new-contacts-go-here = { $name }（新しい連絡先の追加先）

contacts-rename = 名前を変更

contacts-delete = 削除

contacts-the-server-keeps-mb-of-yours = { $used } MB 使用中、残り { $left } MB。

contacts-rename-uses-the-name-written-in = 「名前を変更」は上のフィールドの名前を使います。

contacts-new-contact = 新しい連絡先

contacts-edit-contact = 連絡先を編集

contacts-new-contact-2 = 新しい連絡先

contacts-edit-contact-2 = 連絡先を編集

contacts-name = 名前

contacts-email-addresses = メールアドレス

contacts-phone-numbers = 電話番号

contacts-organization = 組織

contacts-note = メモ

contacts-postal-addresses = 住所

contacts-birthday = 誕生日

contacts-job-title = 役職

contacts-nicknames = ニックネーム

contacts-web-and-chat = Web とチャット

contacts-anniversary = 記念日

contacts-members-makes-it-a-group = メンバー（グループになります）

contacts-saved-to-your-contacts-server = 連絡先サーバーに保存しました。

contacts-saved-on-this-computer = このデバイスに保存しました。

contacts-save = 保存

contacts-cancel = キャンセル

contacts-no-contacts-yet = 連絡先はまだありません。

contacts-no-one-matches = 一致する人はいません。

contacts-search-the-server = サーバーを検索

contacts-people = 人物

contacts-showing-200-of-type-to-narrow = { $total } 件中 200 件を表示しています。入力して絞り込んでください。

contacts-never = 未読み込み

contacts-more-address-books = その他のアドレス帳

contacts-add-another-account = 別のアカウントの連絡先をここに追加します。サインイン済みのメールアカウントのプロバイダーか、別の連絡先サーバーを使えます。

contacts-add-address-books = アドレス帳を追加

contacts-address-book-removed = アドレス帳を削除しました

contacts-remove = 削除

contacts-source-caption = { $kind ->
        [google] Google コンタクト · 読み込み: { $synced }
        [proton] Proton Contacts · 読み込み: { $synced }
        [exchange] Exchange · 読み込み: { $synced }
        [jmap] JMAP · 読み込み: { $synced }
        [ldap] ディレクトリ（LDAP）· 読み込み: { $synced }
       *[carddav] CardDAV · 読み込み: { $synced }
    }

contacts-delete-address-book-title = アドレス帳を削除しますか？

contacts-delete-address-book-body = 「{ $name }」とその中のすべての連絡先がサーバーから削除されます。この操作は元に戻せません。

contacts-delete-contact-title = 連絡先を削除しますか？

contacts-delete-contact-body = 「{ $name }」が連絡先から削除されます。この操作は元に戻せません。

contacts-server-disconnected = 連絡先サーバーを切断しました

contacts-imported-removed = インポートした連絡先を削除しました

contacts-contact-deleted = 連絡先を削除しました

## 連絡先ビュー

contacts-contacts-settings = 連絡先の設定

contacts-optional = 任意

contacts-pronouns = 代名詞

contacts-grammatical-gender = 文法上の性

contacts-gender-placeholder = feminine、masculine、neuter、common…（任意）

contacts-grammatical-gender-is-one-of = 文法上の性は animate、common、feminine、inanimate、masculine、neuter のいずれかです。

contacts-language = 言語

contacts-language-placeholder = ja、en、de-CH…（任意）

contacts-contact-uris = 問い合わせフォーム

contacts-social-profiles = ソーシャルプロフィール

contacts-birthplace = 出生地

contacts-place-of-death = 死亡地

contacts-date-of-death = 死亡日

contacts-address-book = アドレス帳

contacts-all-address-books = すべて

## 設定 → 連絡先: 重複している人

contacts-duplicates = 重複
contacts-duplicates-title = 重複している連絡先
contacts-duplicates-hint = すべてのアドレス帳から、同じメールアドレス、電話番号、フルネームを持つ、複数回登録されている人を探します。
contacts-find-duplicates = 重複を検索
contacts-no-duplicates = 重複して登録されている人はいません。
contacts-duplicates-found = { $n } 人が複数回登録されています。それぞれ最初に表示されているカードに統合されます。
contacts-duplicates-close = 完了
contacts-merge = 統合
contacts-merge-all = すべて統合
contacts-merge-all-title = すべての重複を統合しますか？
contacts-merge-all-body = { $n } 人のカードがそれぞれ 1 枚にまとめられ、ほかのカードは削除されます。
contacts-merged = { $n } 枚のカードを { $name } に統合しました
contacts-merged-all = { $n } 人のカードを統合しました

contacts-ldap-hint = ディレクトリの場合: ldaps://ldap.example.com/dc=example,dc=com（StartTLS を使う ldap:// も可）、または DNS でサーバーを探す ldap:///dc=example,dc=com。DN または user@domain、Kerberos でサインインするか、どちらも使わずにサインインなしで読み取ります。

contacts-ldap-kept-offline = このデバイスに保存する人

contacts-ldap-kept-offline-hint = 入力時の候補用に、ディレクトリ内のアドレスを持つ人を保存します。それ以外の人はディレクトリを検索してください。

contacts-ldap-search-only = 検索のみ

contacts-ldap-people = { $n }

contacts-ldap-kerberos = Kerberos でサインイン

contacts-ldap-kerberos-hint = ディレクトリの場合: パスワードの代わりに、このコンピューターの Kerberos チケット（kinit または Windows ドメインのサインイン）を使います。

contacts-ldap-live = 入力中に検索

contacts-ldap-live-hint = このデバイスに保存している人に加えて、宛先の入力中にディレクトリに問い合わせます。

contacts-ldap-live-on = 入力中にディレクトリに問い合わせます。

contacts-ldap-live-off = 入力中にディレクトリに問い合わせなくなりました。

contacts-ldap-signed-in-as = { $who } としてサインイン中

contacts-ldap-signed-in-as-no-one = ディレクトリはあなたを匿名ユーザーとして扱っています。

contacts-ldap-password = ディレクトリのパスワード

contacts-ldap-password-hint = ディレクトリ側のパスワードを変更します。同じパスワードを使うすべてのものに影響します。

contacts-ldap-change-password = パスワードを変更

contacts-ldap-current-password = 現在のパスワード

contacts-ldap-new-password = 新しいパスワード

contacts-ldap-new-password-again = 新しいパスワード（確認）

contacts-ldap-passwords-differ = 新しいパスワードが一致しません。

contacts-ldap-password-changed = パスワードを変更しました

contacts-ldap-password-not-saved = パスワードは変更されましたが、このデバイスに保存できませんでした。Picacho を終了すると失われるため、書き留めてください。{ $error }

contacts-ldap-password-not-saved-for = 同じサインインを使う { $directory } の新しいパスワードを保存できませんでした。Picacho を終了すると失われるため、書き留めてください。{ $error }

contacts-ldap-password-chosen = ディレクトリが別のパスワードを選びました

contacts-ldap-password-chosen-hint = これが現在のパスワードです。ここにしか表示されません。

contacts-ldap-password-copy = コピー

contacts-ldap-password-done = 完了

crm-people = 人
crm-companies = 会社
crm-keep-in-touch = 連絡を保つ
crm-keep-in-touch-due = 連絡を保つ · 期限 { $count } 件
crm-cadence-7 = 毎週
crm-cadence-14 = 2週間ごと
crm-cadence-30 = 毎月
crm-cadence-90 = 3か月ごと
crm-cadence-180 = 6か月ごと
crm-cadence-365 = 毎年
crm-cadence-other = { $days ->
       *[other] { $days } 日ごと
    }
crm-off = オフ
crm-never-written = まだメールしていません
crm-last-written = { $days ->
        [0] 最後のメール: 今日
        [1] 最後のメール: 昨日
       *[other] 最後のメール: { $days } 日前
    }
crm-due-today = 今日が期限
crm-overdue = { $days ->
       *[other] { $days } 日超過
    }
crm-due-in = { $days ->
       *[other] あと { $days } 日
    }
crm-snooze = 1週間後に通知
crm-done = 連絡済みにする
crm-stop = 連絡の管理をやめる
crm-keep-in-touch-empty = まだ誰もいません。連絡先で連絡する頻度を選んでください。
crm-no-companies = まだ会社はありません。ドメインを入力すると開けます。
crm-open-domain = { $domain } を開く
crm-people-count = { $count ->
       *[other] { $count } 人
    }
crm-everyone-at = { $domain } のすべての人
crm-all-companies = すべての会社
crm-conversations = 会話
crm-meetings = ミーティング
crm-company-no-people = まだ誰もいません
crm-company-no-mail = やり取りしたメールはありません
crm-company-no-attachments = 共有された添付ファイルはありません
crm-company-no-meetings = ミーティングはありません

contacts-export-vcard21 = vCard 2.1 を書き出す…

contacts-labels-hint = 行の先頭にラベルを付けて分類できます: work: …、home: …、cell: …、最初に使うものには pref: …

contacts-alt-names = 他の言語での名前

contacts-alt-name-placeholder = sv: Ana Ek

contacts-alt-name-invalid = 名前の前に言語コードを付けてください（例: sv: { $text }）

contacts-role = 役割

contacts-sex = 性別

contacts-sex-placeholder = M、F、O、N、U のいずれか。続けて本人の言葉（省略可）

contacts-categories = タグ

contacts-category-placeholder = タグ

contacts-langs = 話せる言語

contacts-language-invalid = { $text } は言語コードではありません（例: en、de-CH）。

contacts-tz = タイムゾーン

contacts-tz-placeholder = Europe/Stockholm または +01:00（省略可）

contacts-geo = 位置

contacts-geo-placeholder = 59.33, 18.07（省略可）

contacts-geo-invalid = 位置は「緯度, 経度」の形式で入力してください。

contacts-keys = 鍵と証明書

contacts-key-placeholder = 鍵の場所: https://…

contacts-key-openpgp = OpenPGP 鍵 { $id }

contacts-key-smime = S/MIME 証明書 { $id }

contacts-key-other = 鍵

contacts-key-invalid = { $text } は、ここに保存された鍵でもアドレスでもありません。

contacts-cal-uris = カレンダー

contacts-fb-urls = 空き時間と予定あり時間

contacts-cal-adr-uris = 招待の送り先

contacts-address-placeholder = https://…

contacts-invitations-placeholder = name@example.com

contacts-address-invalid = { $text } はアドレスではありません。

contacts-expertise = 専門分野

contacts-expertise-placeholder = expert: 化学（beginner、average、expert のいずれか）

contacts-hobbies = 趣味

contacts-hobby-placeholder = high: ヨット（high、medium、low のいずれか）

contacts-interests = 関心事

contacts-interest-placeholder = medium: ジャズ（high、medium、low のいずれか）

contacts-directories = ディレクトリ

contacts-logo = ロゴ

contacts-sound = 音声

contacts-media-placeholder = アドレス: https://…

contacts-embedded-image = カードに保存された画像、{ $size } KB

contacts-embedded-sound = カードに保存された音声、{ $size } KB

contacts-media-invalid = { $text } は、ここに保存されたものでもアドレスでもありません。

contacts-pgp = Proton による暗号化

contacts-pgp-encrypt = この相手へのメールを暗号化

contacts-pgp-sign = この相手へのメールに署名

contacts-pgp-scheme = 形式

contacts-pgp-default = Proton の既定

contacts-pgp-always = 常にする

contacts-pgp-never = しない

contacts-pgp-mime = PGP/MIME

contacts-pgp-inline = インライン

contacts-pgp-pinned = この相手の公開鍵が固定されています。

contacts-pgp-pins = 暗号化すると、Picacho が持つこの相手の公開鍵が固定されます。

contacts-pgp-for = 設定の対象

contacts-pgp-all = すべてのアドレス

contacts-pgp-mime-type = 送信形式

contacts-pgp-mime-type-caption = この相手へのメールが署名も暗号化もされない場合に使います。

contacts-pgp-plain = プレーンテキスト

contacts-pgp-html = HTML

contacts-tuta-shares-lists = Tuta が他の Tuta ユーザーと共有するのは連絡先リストで、あなたの連絡先ではありません。

contacts-tuta-list-invitations = 共有されている連絡先リスト

contacts-tuta-list-accepted = 連絡先リストを追加しました。

contacts-write-the-servers-address = 先にサーバーのアドレスを入力してください。

contacts-sign-in-with-browser = ブラウザでサインイン
