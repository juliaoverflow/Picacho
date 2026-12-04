# Picacho の日本語訳（locales/en から翻訳。各メッセージのコメントは
# そちらを参照してください）。

retention-archive-single = 1 つのフォルダー

retention-archive-yearly = 年ごと

retention-archive-monthly = 月ごと

retention-disposal-trash = ゴミ箱に移動

retention-disposal-delete = 完全に削除

retention-no-date = このメッセージ用の日付別フォルダーがありません。

retention-folder-not-made = サーバーはフォルダー { $name } を作成しませんでした。

retention-not-for-this-mailbox = このメールボックスにはクリーンアップルールを設定できません。

retention-archiving = アーカイブ

retention-file-archived-mail = アーカイブしたメールを整理

retention-file-archived-mail-caption = アーカイブフォルダー内の年または月ごとのフォルダー（Archive/2026/2026-11）に整理します。Gmail のようにアーカイブフォルダーにフォルダーを作れない場合は Archives に整理します。

retention-on-closing = Picacho の終了時

retention-on-closing-caption = ウィンドウを閉じるときに空にします。待機するのは最大 { $seconds } 秒で、それまでに終わらなかったものは次回に持ち越されます。

retention-empty-trash-of = { $account } のゴミ箱を空にする

retention-empty-spam-of = { $account } の迷惑メールを空にする

retention-cleanup = フォルダーのクリーンアップ

retention-cleanup-caption = ルールによって数時間ごとにフォルダーから古いメールを削除します。ここにあるメールだけでなく、サーバー上のすべてのメールが対象です。ほかのフォルダーの場合は、サイドバーでフォルダーのメニューから「クリーンアップルール…」を選んでください。

retention-cleanup-rule = クリーンアップルール…

retention-rule-title = { $mailbox } · { $account }

retention-edit = 編集

retention-remove = 削除

retention-add-rule-for = { $account } のルールを追加

retention-clean-up-now = 今すぐクリーンアップ

retention-cleaning-up = クリーンアップ中…

retention-editing = { $mailbox } · { $account } のクリーンアップルール

retention-older-than = 次より古いメールを削除

retention-keep-newest = 最新のものだけを保持

retention-never = なし

retention-keep-all = すべて

retention-days = { $count } 日

retention-years = { $count } 年

retention-removed-mail = 削除したメール

retention-delete-caption = サーバー上で完全に削除されます。元に戻すことはできません。

retention-deleted-for-good-here = ここから削除されたメールは完全に削除されます。

retention-spare-starred = スター付きのメールは削除しない

retention-spare-unread = 未読のメールは削除しない

retention-removes-nothing = このルールは何も削除しません。保存すると、フォルダーのルールが削除されます。

retention-save = ルールを保存

retention-cancel = キャンセル

retention-too-many-rules = クリーンアップルールは { $count } 個まで作成できます。

retention-summary-older = { $days } 日より古いもの

retention-summary-keep = 最新の { $shown } 件を保持

retention-summary-deleted = 完全に削除

retention-summary-trashed = ゴミ箱に移動

retention-summary-spares-starred = スター付きを除く

retention-summary-spares-unread = 未読を除く

retention-not-run-yet = まだ実行されていません。

retention-last-run = 最終実行 { $when }: { $count ->
    [0] 削除するものはありませんでした。
   *[other] { $shown } 件のメッセージを削除しました。
}

retention-last-failed = 最終実行 { $when }: { $e }

retention-cleaned-up = { $count ->
    [0] クリーンアップするものはありません。
   *[other] { $shown } 件のメッセージを削除しました。
}

retention-some-failed = { $count } 個のクリーンアップルールを実行できませんでした。理由はステータスに表示されます。
