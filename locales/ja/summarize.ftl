# Picacho の日本語訳（locales/en から翻訳。各メッセージのコメントは
# そちらを参照してください）。

## 閲覧画面

summarize-summarize = 要約

summarize-catch-me-up = 要点をまとめる

summarize-offer = このデバイス上で短い要約を作成します。

summarize-working-message = このメッセージを要約中…

summarize-working-thread = このスレッドを要約中…

summarize-stop = 停止

summarize-label-message = 要約

summarize-label-thread = スレッドの要約

summarize-written-by = このデバイス上で { $service } が作成しました。要約では内容を見落としたり誤解したりすることがあり、差出人の主張をそのまま繰り返すこともあります。重要な点はメール本文で確認してください。

summarize-hide = 隠す

summarize-short-message = このメッセージは短いので、そのまま読めます。

summarize-short-thread = このスレッドは短いので、そのまま読めます。

summarize-needs-download = { $language }で要約するには、{ $model }（{ $size }）が必要です。一度ダウンロードすれば、このデバイス上で実行されます。

summarize-download = ダウンロード

summarize-downloading = { $model } をダウンロード中… { $percent }%

summarize-couldnt = 要約できませんでした: { $error }

summarize-try-again = 再試行

summarize-unavailable = このデバイスには、{ $language }で要約を作成できるものがありません。

## 設定 → ローカル AI → 要約

summarize-summaries = 要約

summarize-summarize-mail = メールを要約

summarize-summarize-mail-caption = メッセージ、スレッド、その日のメールの短い要約を、あなたの言語でこのデバイス上で作成します。メールがデバイスの外に出ることはありません。

summarize-who = 要約に使うもの

summarize-checking = 確認中…

summarize-ready = { $service } が{ $language }で要約を作成します。

summarize-plan-download = { $language }でメールを要約するには、{ $model } をダウンロードしてください。

summarize-order = 試行する順序: { $services }。

summarize-local-downloaded = ダウンロード済み · { $size }

summarize-local-not-downloaded = 未ダウンロード · ダウンロードサイズ { $size }

summarize-local-downloading = ダウンロード中… { $size } の { $percent }%

summarize-delete = 削除

summarize-local-first = { $model } を優先して使用

summarize-local-first-caption = ダウンロード後は、システムのモデルがある場合でも、先にこちらを使います。

summarize-arrivals = 新着メールを届きしだい要約

summarize-arrivals-caption = 新しいスレッドや新しいメッセージが届いたスレッドをバックグラウンドで要約するため、開くとすぐに要約が表示されます。このデバイスにすでにモデルがある場合のみです。

summarize-digest = 毎日のダイジェスト

summarize-digest-where = 各受信トレイのサマリーには「毎日のダイジェスト」があります。その日のメールの要約で、そこで設定した時刻に作成され、1 週間保持されます。「すべてのアカウント」のサマリーには、すべての受信トレイを対象としたダイジェストがあります。

summarize-digest-yesterday = 昨日のメール

summarize-digest-today = 今日のここまでのメール

summarize-digest-add = 時刻を追加

summarize-digest-remove = 削除

summarize-digest-no-schedule = 時刻が設定されていません: この受信トレイのダイジェストは作成されません。

summarize-digest-schedule = 作成する時刻

summarize-digest-every-inbox = （すべての受信トレイ）

summarize-digest-not-set-up = その日のメールの要約です。対応が必要なもの、メインのスレッドごとに 1 行（VIP が先）、購入、請求書、旅行、届いたニュースレターとプロモーションの件数をまとめます。スクリーナーで待機中のメールは含まれません。

summarize-digest-set-up = 設定

summarize-digest-first = 最初のダイジェストは、次に設定された時刻に作成されます。

summarize-digest-next = 次回: { $when }

summarize-digest-next-today = 今日 { $time }

summarize-digest-next-tomorrow = 明日 { $time }

summarize-digest-next-on = { $day } { $time }

summarize-digest-named-today = 今日

summarize-digest-named-yesterday = 昨日

summarize-digest-up-to = { $time } まで

summarize-digest-so-far = ここまで

summarize-digest-whole-day = 終日

summarize-digest-older = 前のダイジェスト

summarize-digest-newer = 次のダイジェスト

summarize-digest-customize = カスタマイズ

summarize-digest-includes = 含める内容

summarize-digest-include-counts = ほかに届いたメールの件数

summarize-digest-length = メインのスレッド

summarize-digest-notify-title = 通知

summarize-digest-notify = 作成されたら通知する

summarize-digest-stat-needs-you = 対応が必要 { $count } 件

summarize-digest-stat-primary = { $count } 件のスレッド

summarize-digest-stat-other = その他のメッセージ { $count } 件

summarize-digest-open-inbox = 受信トレイを開く

summarize-digest-view-more = さらに表示…

summarize-digest-length-brief = 簡潔

summarize-digest-length-standard = 標準

summarize-digest-length-full = すべて

summarize-digest-all-inboxes = すべての受信トレイ

summarize-digest-removed-inbox = 削除された受信トレイ

## 毎日のダイジェスト（src/manage/summarize/digest.rs、src/display/digest.rs）

summarize-digest-day-whole = { $date }

summarize-digest-day-so-far = { $date }（ここまで）

summarize-digest-needs-you = 対応が必要

summarize-digest-primary = メイン

summarize-digest-transactions = 購入と配送

summarize-digest-finance = 銀行と請求書

summarize-digest-travel = 旅行

summarize-digest-other = その他

summarize-digest-more = ほかに { $count } 件のスレッドがあります。

summarize-digest-vip = VIP

summarize-digest-needs-line = { $sender } さんからの依頼: { $what }

summarize-digest-line-mail = { $sender }: { $subject }

summarize-digest-line-parcel = { $sender }: { $status } · { $parcel }

summarize-digest-line-receipt = { $merchant }: { $amount } の領収書

summarize-digest-line-refund = { $merchant }: { $amount } の返金

summarize-digest-overview-empty = 受信トレイに新しいものは届いていません。

summarize-digest-overview-template = メインに { $conversations } 件のスレッドがあり、{ $needs ->
    [0] 対応を待っているものはありません
   *[other] { $needs } 件が対応を待っています
}。ほかに { $others } 件のメッセージがあります。

summarize-digest-no-inbox = その受信トレイはもうありません。

summarize-digest-busy = このダイジェストはすでに作成中です。

summarize-digest-none = まだダイジェストはありません。上の時刻に作成されます。今すぐ作成するには「今すぐ作成」を選んでください。

summarize-digest-none-unscheduled = まだダイジェストはありません。毎日作成するには上で時刻を追加するか、「今すぐ作成」で今すぐ作成してください。

summarize-digest-off = 毎日ダイジェストを作成するには、設定 → ローカル AI で要約をオンにしてください。

summarize-digest-build-now = 今すぐ作成

summarize-digest-rebuild = もう一度作成

summarize-digest-writing = ダイジェストを作成中…

summarize-digest-partial = 一部の行はテンプレートです。すべてを作成する時間がありませんでした。完成させるには、もう一度作成してください。

summarize-digest-memory-only = このダイジェストには暗号化されたメールが含まれていたため、Picacho の実行中にのみ保持されていました。表示するには、もう一度作成してください。

summarize-digest-encrypted = 暗号化されたメールを含みます。メモリ内にのみ保持され、ディスクには保存されません。

summarize-digest-written-by = 各行と概要は、このデバイス上で { $service } が作成しました。各行を選ぶとそのスレッドが開きます。要約では内容を見落としたり誤解したりすることがあり、差出人の主張をそのまま繰り返すこともあります。

summarize-digest-templates = Picacho がすでにメールから見つけた内容から作成しました。各行を選ぶとそのスレッドが開きます。

summarize-digest-couldnt = ダイジェストを作成できませんでした: { $error }

summarize-deleted-model = { $model } を削除しました

summarize-delete-sheet-note = システムのモデルがある場合は、引き続きそれで要約します。ない場合は、これをもう一度ダウンロードするよう求められます。
