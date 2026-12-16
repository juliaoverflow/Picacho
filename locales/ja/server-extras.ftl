# Picacho の日本語訳（locales/en から翻訳。各メッセージのコメントは
# そちらを参照してください）。

server-extras-show = 表示

server-extras-save = 保存

server-extras-remove = 削除

server-extras-cancel = キャンセル

server-extras-edit = 編集

server-extras-check = 確認

server-extras-folder-notes = フォルダーのメモ

server-extras-folder-notes-caption = サーバーがこのアカウントのフォルダーに保持しているメモです。ここやほかのメールアプリで書いたものです。

server-extras-no-folder-has-a-note = メモのあるフォルダーはありません。

server-extras-junk-filter = 迷惑メールに移動したメール用のフィルター

server-extras-junk-filter-caption = メールが迷惑メールに移動されるたびに実行される、サーバー上のフィルター（名前で指定）です。サーバーのスパムフィルターに学習させるものなどがあります。

server-extras-junk-filter-now = メールが迷惑メールに移動されるたびに、サーバーが「{ $script }」を実行します。

server-extras-filter-name = フィルター名

server-extras-write-the-filters-name = 先にフィルターの名前を入力してください。

server-extras-junk-filter-saved = 迷惑メールに移動したメールでフィルターが実行されるようになりました。

server-extras-junk-filter-removed = 迷惑メールに移動したメールでフィルターが実行されなくなりました。

server-extras-saved-searches-on-the-server = サーバー上の保存した検索

server-extras-saved-searches-caption = このアカウントのサーバーに保存されている検索で、ほかのメールアプリからも見つけられます。保存した検索をそこにコピーし、メッセージリストのフィルターメニューからフォルダーで実行できます。

server-extras-copy-to-server = サーバーにコピー

server-extras-copied-searches = { $n } 件の検索をサーバーにコピーしました。

server-extras-mail-waiting-at-a-relay = リレーで待機中のメール

server-extras-relay-caption = 自身のメールサーバーが常に接続されているとは限らないドメイン用です。そのドメインのメールは、このアカウントの送信サーバーで待機します。ドメインをカンマ区切りで入力してください。

server-extras-relay-domains-now = { $domains } 宛てのメールは、このアカウントの送信サーバーで待機します。

server-extras-relay-domains-saved = リレーのドメインを保存しました。

server-extras-ask-to-send-it = 送信を依頼

server-extras-take-it-now = 今すぐ受け取る

server-extras-the-relay-is-sending-it = リレーが待機中のメールを送信しています。

server-extras-took-relayed-mail = { $n ->
        [0] 待機中のメールはありませんでした。
       *[other] { $n } 件のメッセージを受信トレイに取り込みました。
    }

server-extras-add-note = メモを追加

server-extras-note = メモ

server-extras-the-server-kept-no-note = サーバーはメモを保持しませんでした。

server-extras-read-again = 再読み込み

server-extras-no-searches-are-kept-on-the-server = このアカウントのサーバーにはまだ検索が保存されていません。

server-extras-kept-search-in-menu = サーバー上: { $name }

server-extras-shared-search-in-menu = サーバー上で共有: { $name }

server-extras-shared-with-everyone = 全員と共有

server-extras-the-server-kept-the-search = サーバーは検索を削除しませんでした。

server-extras-search-removed-from-the-server = 「{ $name }」をサーバーから削除しました。

server-extras-domain-health-for = { $domain } のドメインの状態
server-extras-domain-health-caption = 他のメールサーバーがあなたのドメインのメールを信頼し、安全に配信するための DNS レコードを確認します：SPF、DKIM、DMARC、MX、MTA-STS、DANE、TLS-RPT、BIMI、Web Key Directory（WKD）。
server-extras-health-check = 項目
server-extras-health-result = 結果
server-extras-health-details = 詳細
server-extras-health-good = 良好
server-extras-health-weak = 強化の余地あり
server-extras-health-bad = 要対応
server-extras-health-absent = 未設定
server-extras-health-unknown = 確認できません

server-extras-links-to-your-mail = メールへのリンク

server-extras-links-caption = 他のサーバーがメッセージを読めるように、サーバーが作成したリンクです。大きな添付ファイルの送信などに使われます。取り消すとすべて無効になります。

server-extras-revoke-links = リンクを取り消す

server-extras-links-revoked = メールへのリンクをすべて取り消しました。

server-extras-storage-limits = ストレージの上限

server-extras-storage-limits-caption = このアカウントのメールをサーバーが保管できる量です。新しい上限を MB で入力するか、空欄にすると無制限になります。

server-extras-no-storage-limits = サーバーには、このアカウントのストレージ上限がありません。

server-extras-whole-account = アカウント全体

server-extras-storage-limit-now = { $used } / { $limit }

server-extras-no-storage-limit = 上限なし

server-extras-set-limit = 上限を設定

server-extras-write-a-limit-in-mb = 上限は MB の整数で入力してください。

server-extras-storage-limit-set = ストレージの上限を変更しました。
