# Picacho の日本語訳（locales/en から翻訳。各メッセージのコメントは
# そちらを参照してください）。

filters-text-to-look-for = 検索するテキスト

filters-header-name = ヘッダー名

filters-address-reason-or-label = アドレス、理由、またはラベル

filters-out-of-office = 不在

filters-im-away-until-monday-and-will = 月曜日まで不在にしています。戻りしだい返信いたします。

filters-2026-12-20-optional = 2026-12-20（任意）

filters-2026-12-31-optional = 2026-12-31（任意）

filters-type-what-the-filter-looks-for = フィルターで検索する内容を入力してください。

filters-choose-what-the-filter-does = フィルターの動作を選んでください。

filters-name-the-header-the-filter-looks = フィルターで調べるヘッダーの名前を入力してください。

filters-enter-the-address-mail-is-sent = メールの転送先アドレスを入力してください。

filters-write-why-mail-is-refused = メールを拒否する理由を入力してください。

filters-name-the-label = ラベルの名前を入力してください。

filters-filters-saved-on-the-server = フィルターをサーバーに保存しました

filters-from-the-server = サーバーからのメッセージ: { $t }

filters-server-administrator = サーバー管理者: { $t }

filters-this-server-also-offers-this-mailbox = このサーバーはこのメールボックスを JMAP（{ $host }）でも提供しています。JMAP は同期が速く、変更がプッシュされます。

filters-made-while-offline-will-reach-the = オフライン中に行った { $shown } 件の変更は、次回の接続時にサーバーに反映されます。

filters-asking-the-server = サーバーに問い合わせ中…

filters-asking-the-server-for-its-filters = サーバーにフィルターを問い合わせ中…

filters-this-server-doesnt-offer-filters-managesieve = このサーバーはフィルター（ManageSieve）を提供していません。

filters-try-again = 再試行

filters-archive = アーカイブ

filters-spam = 迷惑メール

filters-trash = ゴミ箱

filters-keep-in-the-inbox = 受信トレイに残す

filters-move-to = { $folder } に移動

filters-mark-as-read = 既読にする

filters-send-a-copy-to = コピーを { $to } に送信

filters-send-on-to = { $to } に転送

filters-label = ラベル「{ $l }」を付ける

filters-header = ヘッダー { $header }

filters-has-picacho-can-show = 「{ $other }」には、Picacho が表示できるフィルターが { $n } 個{ $left_out ->
        [0] {""}
       *[other] 、表示できないフィルターが { $left_out } 個
    }あります。

filters-edit-them-here = ここで編集

filters-keep-running = 「{ $other }」の実行を続ける

filters-another-apps-filters-are-on-picachos = 別のアプリのフィルターがオンになっています。Picacho のフィルターで先にそれらを実行できるため、両方が適用されます。

filters-another-apps-filters-are-on-this = 別のアプリのフィルター（「{ $other }」）がオンになっています。このサーバーで実行できるのは 1 セットだけなので、Picacho のフィルターを保存するとそれらはオフになります。

filters-no-filters-yet-mail-arriving-on = フィルターはまだありません。フィルターは、Picacho を閉じている間もサーバーに届いたメールを振り分けます。

filters-then-stop = その後停止

filters-then-continue = その後続行

filters-remove-filter = @フィルターを削除

filters-filters = フィルター

filters-delete = 削除

filters-star = スター

filters-mark-read = 既読にする

filters-label-2 = ラベル

filters-send-on = 転送

filters-refuse = 拒否

filters-move-to-folder = フォルダーに移動

filters-new-filter-when = 新しいフィルター: 条件

filters-make-a-folder-in-the-sidebar = 先にサイドバーでフォルダーを作成してください。フィルターはメールをアカウント自身のフォルダーに移動します。

filters-add-filter = フィルターを追加

filters-vacation-reply = 不在時の自動返信

filters-the-server-answers-mail-to-this = 不在の間、このアカウント宛てのメールにサーバーが差出人ごとに 1 回返信します。

filters-the-server-answers-mail-to-this-2 = 不在の間、このアカウントのアドレス宛てのメールに、下で選んだ日数ごとに差出人あたり 1 回サーバーが返信します。

filters-subject = 件名

filters-message = メッセージ

filters-answer-each-sender-once-every = 各差出人への返信間隔

filters-day = 1 日

filters-3-days = 3 日

filters-week = 1 週間

filters-2-weeks = 2 週間

filters-only-between = 期間を限定

filters-leave-empty-to-answer-from-now = 空欄にすると、今からオフにするまで返信します。

filters-picachos-filters-are-on-for-this = このアカウントでは Picacho のフィルターがオンになっています。

filters-save-to-turn-these-filters-on = 保存するとこれらのフィルターがオンになります。

filters-saving = 保存中…

filters-save-filters = フィルターを保存

filters-act-star = スターを付ける

filters-act-delete = 削除する

filters-act-refuse = 拒否する

filters-kept-as-they-are = ほかの場所で作成された { $n } 個のフィルターは、Picacho のフィルターで表現できない内容を含むため、そのまま保持されます。

filters-test = { $field }{ $negate ->
        [yes] { $matching ->
            [contains] が「{ $text }」を含まない
            [is] が「{ $text }」と等しくない
            [matches] が「{ $text }」に一致しない
           *[pattern] がパターン「{ $text }」に一致しない
        }
       *[no] { $matching ->
            [contains] が「{ $text }」を含む
            [is] が「{ $text }」と等しい
            [matches] が「{ $text }」に一致する
           *[pattern] がパターン「{ $text }」に一致する
        }
    }

filters-test-larger = { $negate ->
        [yes] { $kb } KB 以下
       *[no] { $kb } KB より大きい
    }

filters-test-smaller = { $negate ->
        [yes] { $kb } KB 以上
       *[no] { $kb } KB より小さい
    }

filters-test-attachment = { $negate ->
        [yes] 添付ファイルがない
       *[no] 添付ファイルがある
    }

filters-rule = { $tests }: { $what }

filters-and = かつ

filters-or = または

filters-then = 次に

filters-add-test = 条件を追加

filters-add-action = 動作を追加

filters-all-tests = すべての条件に一致

filters-any-test = いずれかの条件に一致

filters-remove-part = 「{ $part }」を削除

filters-one-folder-per-filter = 1 つのフィルターでメールを移動できるフォルダーは 1 つだけです

filters-two-folders = メールを 2 つのフォルダーに移動すること

filters-two-redirects = メールを 2 つのアドレスに転送すること

filters-these-tests-together = これらの条件の組み合わせ

filters-any-of-these-tests = これらの条件のいずれか 1 つ

filters-write-filters-as = フィルターの記述方法

filters-write-filters-as-caption = ルールはここで作成します。スクリプトは手書きの Sieve で、ルールでは表現できないもの（変数、通知、スパムスコア、サーバーのその他の拡張機能）に使います。

filters-mode-rules = ルール

filters-mode-script = スクリプト

filters-script = スクリプト

filters-script-caption = Sieve（RFC 5228）。Picacho は文法と必要な拡張機能をチェックします。それ以外は、チェック時または保存時にサーバーがチェックします。

filters-script-placeholder = require "fileinto";

filters-server-extensions = このサーバーの Sieve 拡張機能: { $list }

filters-server-didnt-list-extensions = このサーバーは対応している Sieve 拡張機能を示しませんでした。

filters-script-replaces-other = 「{ $other }」がオンになっています。このスクリプトを保存すると、スクリプトにそれを含めない限りオフになります。

filters-start-from = 「{ $other }」から始める

filters-check-script = スクリプトをチェック

filters-checking-script = チェック中…

filters-script-checked = サーバーはスクリプトにエラーを見つけませんでした。

filters-script-checked-with-warnings = サーバーはスクリプトにエラーを見つけませんでしたが、警告があります: { $warnings }

filters-script-checked-here = Picacho はスクリプトにエラーを見つけませんでした。このサーバーは自身でスクリプトをチェックできないため、保存するとサーバーの判断がわかります。

filters-script-saved-with-warnings = サーバーはスクリプトを保存しましたが、警告があります: { $warnings }

filters-script-cant-be-read-as-rules = このスクリプトはルールとして読み取れません。ルールに切り替えると、ルールなしの状態から始まります。

filters-script-parts-would-be-lost = スクリプトのうち { $n } 個の部分はルールとして表示できず、失われます。

filters-keep-the-script = スクリプトを維持

filters-switch-anyway = このまま切り替える

filters-not-made-from-what-was-done-offline = オフライン中の操作のうち、反映されなかったもの:

filters-dismiss = 閉じる

filters-filters-will-be-saved-on-the-server = フィルターは次回の接続時にサーバーに保存されます

filters-switch-to-jmap = JMAP に切り替える

filters-server-reply = サーバーで設定された不在返信

filters-server-reply-on = オン。

filters-server-reply-between = { $from } から { $until } までオン。

filters-server-reply-until = { $until } までオン。

filters-server-reply-subject = 件名: { $subject }

filters-server-reply-edit-here = ここで編集

filters-server-reply-turn-off = オフにする

filters-vacation-formatted = 書式付きの版

filters-vacation-formatted-caption = 書式を表示するメールアプリには、テキストの代わりにこちらが送られます。テキストだけを変更すると、そこから作り直されます。テキストだけを送るには空にしてください。

filters-vacation-html-placeholder = <p>月曜日まで不在です。</p>

filters-add-to-calendar = カレンダーに追加

filters-act-calendar = 招待をカレンダーに追加する

filters-act-calendar-with = 招待をカレンダーに追加する（{ $options }）

filters-act-calendar-updates-only = 既存の予定のみ

filters-act-calendar-public-events = 招待のない予定も

filters-act-calendar-delete-cancelled = キャンセルされた予定は削除

filters-calendar-updates-only = 既存の予定のみ更新

filters-calendar-public-events = 招待のない予定も

filters-calendar-delete-cancelled = キャンセルされた予定を削除

filters-calendar-caption = 信頼できる送信者にのみ使用してください。サーバーが確認なしでカレンダーを変更します。

filters-test-address-book = { $negate ->
        [yes] { $field }がアドレス帳にない
       *[no] { $field }がアドレス帳にある
    }

filters-test-list = { $negate ->
        [yes] { $field }がリスト「{ $list }」にない
       *[no] { $field }がリスト「{ $list }」にある
    }

filters-address-book-caption = メールサーバーがこのアカウント用に保持しているアドレス帳です。Picacho の連絡先とは異なる場合があります。

filters-notify = 通知

filters-act-notify = { $to } に通知

filters-act-notify-with = { $to } に「{ $text }」と通知

filters-notify-subject = 件名（任意）

filters-notify-caption = メッセージごとに、サーバーがこのアドレスへ短いメールを送信します。件名を指定しない場合は、元のメッセージの件名になります。

filters-no-failure-notices = 失敗通知なし

filters-no-failure-notices-caption = このアドレスに配信できなくても、誰にも通知されません。

filters-act-without-failure-notices = { $action }（失敗通知なし）

# A filter's action, on a button
filters-snooze = スヌーズ

filters-snooze-time = 時刻（例: 08:00）

filters-snooze-caption = メールは、選んだ曜日のこの時刻までスヌーズ中で待機します。曜日を選ばない場合は毎日が対象です。フォルダーも選ぶと、そこに戻ります。

# Lowercase: part of a sentence describing a filter. $time: a time of day, "08:00"
filters-act-snooze = { $time } までスヌーズ

# $days: short weekday names, "Mon, Tue"
filters-act-snooze-days = { $time } までスヌーズ（{ $days }）
