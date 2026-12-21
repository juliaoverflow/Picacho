# Picacho の日本語訳（locales/en から翻訳。各メッセージのコメントは
# そちらを参照してください）。

manage-tasks-no-subject = （件名なし）
manage-tasks-from-email = { $from } より、{ $when }
manage-tasks-microsoft-to-do = Microsoft To Do（{ $email }）
manage-tasks-google-tasks = Google ToDo リスト（{ $email }）
manage-tasks-only-outlook-and-google = 追加できるタスクサービスがあるのは、Microsoft Graph を使う Outlook アカウントと Google アカウントだけです。
manage-tasks-this-account-keeps-only-tasks = このアカウントはタスクのみを保持します。
manage-tasks-not-a-task-list = それはこのアカウントのタスクリストではありません。
manage-tasks-the-service-didnt-say-which-task = タスクサービスは作成したタスクを示しませんでした。
manage-tasks-exchange-tasks = Exchange のタスク（{ $email }）
manage-tasks-only-tasks-go-in-a-task-list = タスクリストに入れられるのはタスクだけです。
manage-tasks-give-the-list-a-name = リストに名前を付けてください。
manage-tasks-that-list-name-cant-be-used = リストの名前は 255 文字以内の 1 行にしてください。
manage-tasks-this-list-doesnt-repeat-tasks = このリストのタスクは繰り返せません。

manage-tasks-repeat-needs-due = 繰り返すには、タスクに期限を設定してください。
manage-tasks-this-account-cant-make-task-lists = Picacho にタスクリストの作成を許可しているタスクサービスがありません。Exchange、タスクを保持する JMAP サーバー、Microsoft To Do、Google ToDo リストでは作成できます。
manage-tasks-this-list-cant-be-changed = このリストはここでは名前の変更や削除ができません。サービス独自のリストであるか、サービスが Picacho によるリストの変更を許可していません。
manage-tasks-the-service-didnt-say-which-list = タスクサービスは作成したリストを示しませんでした。

## タスクビュー

tasks-today = 今日
tasks-upcoming = 今後
tasks-overdue = 期限切れ
tasks-all = すべて
tasks-completed = 完了
tasks-no-due-date = 期限なし
tasks-priority = 優先度
tasks-priority-none = なし
tasks-priority-low = 低
tasks-priority-medium = 中
tasks-priority-high = 高
tasks-add-a-task = タスクを追加
tasks-due-placeholder = 期限: 2026-11-24、2026-11-24 17:00、または「明日の午後 5 時」
tasks-title = タスク
tasks-due = 期限
tasks-notes = メモ
tasks-tags = タグ
tasks-lists = リスト
tasks-list = リスト
tasks-write-the-due-date = 期限は 2026-11-24 や 2026-11-24 17:00 の形式か、言葉（「明日の午後 5 時」）で入力してください。
tasks-deleted = タスクを削除しました
tasks-done = タスクを完了しました
tasks-opened-again = 「{ $summary }」を未完了に戻しました
tasks-history-cleared = 完了履歴を消去しました
tasks-read = 未完了のタスク { $n } 件
tasks-read-from = { $email } の未完了のタスク { $n } 件
tasks-service-removed = タスクサービスを削除しました
tasks-set-up-a-task-list-first = 先にタスクの保存先を設定してください。設定 → カレンダー でカレンダーサーバーを設定するか、タスクで Microsoft To Do、Google ToDo リスト、Exchange アカウントのタスクを追加します。
tasks-added-to-tasks = 「{ $summary }」をタスクに追加しました
tasks-reading = 読み込み中…
tasks-read-now = 今すぐ読み込む
tasks-new-task = 新しいタスク
tasks-new-subtask = 「{ $parent }」の新しいサブタスク
tasks-add = 追加
tasks-all-lists = すべてのリスト
tasks-unnamed-list = タスク
tasks-make-default-list = 新しいタスクの追加先にする
tasks-no-task-lists = タスクの保存先がまだありません。設定 → カレンダー でタスクを保持するカレンダーサーバーを接続するか、下で Microsoft To Do、Google ToDo リスト、Exchange アカウントのタスクを追加してください。
tasks-nothing-today = 今日が期限のものはありません。
tasks-nothing-upcoming = 今後の予定はありません。
tasks-nothing-overdue = 期限切れのものはありません。
tasks-nothing-to-do = やることはありません。
tasks-nothing-done = 最近ここで完了したタスクはありません。
tasks-mark-done = 「{ $summary }」を完了にする
tasks-open-email = メールを開く
tasks-open-link = リンクを開く
tasks-open-linked-email = このタスクの作成元のメールを開く
tasks-add-subtask = サブタスク
tasks-done-on-in = { $when } に完了 · { $list }
tasks-done-on = { $when } に完了
tasks-reopen = 未完了に戻す
tasks-clear-history = 完了履歴を消去
tasks-task-services = タスクサービス
tasks-service-read = 未完了のタスクはここから読み込まれます。最終読み込み: { $synced }。
tasks-google-tasks-caption = このアカウントのサインインを使う Google ToDo リストです。Google では初回のみタスクへのアクセスの許可を求められます。
tasks-microsoft-to-do-caption = このアカウントのサインインを使う Microsoft To Do です。Microsoft では初回のみタスクへのアクセスの許可を求められます。
tasks-add-google-tasks = Google ToDo リストを追加
tasks-add-microsoft-to-do = Microsoft To Do を追加
tasks-exchange-tasks-caption = このアカウントのサインインを使う Exchange のタスクです。タスクフォルダーとその中のタスクフォルダー、繰り返しタスクも含まれます。
tasks-add-exchange-tasks = Exchange のタスクを追加
tasks-repeat = 繰り返し
tasks-repeat-never = なし
tasks-repeat-daily = 毎日
tasks-repeat-weekly = 毎週
tasks-repeat-monthly = 毎月
tasks-repeat-yearly = 毎年
tasks-repeats = 繰り返し
tasks-new-list = 新しいリスト
tasks-rename-list = リストの名前を変更
tasks-delete-list = リストを削除
tasks-list-name = リスト名
tasks-list-made = リスト「{ $name }」を作成しました
tasks-list-renamed = リストの名前を「{ $name }」に変更しました
tasks-list-deleted = リストを削除しました
tasks-delete-list-title = リストを削除
tasks-delete-list-body = 「{ $name }」とそのタスクが、保存先のサービスで削除されます。Exchange では削除済みアイテムに保持されます。

## メールから作成したタスク

tasks-add-to-tasks = タスクに追加
tasks-add-to-tasks-button = @タスクに追加
tasks-add-selection-to-tasks = 選択範囲をタスクに追加

## タスクサービス

sync-todo-steps-have-no-steps = Microsoft To Do では、ステップはタスクの下にのみ作成でき、ほかのステップの下には作成できません。

## Exchange のタスク（EWS）

sync-ews-tasks-exchange-cant-repeat-so = Exchange ではその方法でタスクを繰り返せません。繰り返せるのは、毎日、選んだ曜日に毎週、日付または曜日（「第 2 火曜日」）で毎月または毎年で、終了は日付または回数で指定します。
sync-ews-tasks-a-repeating-task-needs-a-due-date = 繰り返しタスクには期限が必要です。
sync-ews-tasks-exchange-has-no-tasks-folder = Exchange はこのメールボックスのタスクの保存場所を示しませんでした。
sync-ews-tasks-exchange-didnt-say-which-folder = Exchange は作成したフォルダーを示しませんでした。

tasks-status = ステータス
tasks-status-not-started = 未着手
tasks-status-in-progress = 進行中
tasks-status-waiting = 待機中
tasks-status-failed = 失敗
tasks-estimate-minutes = 約 { $minutes } 分
tasks-estimate-hours = 約 { $hours } 時間
tasks-estimate-hours-minutes = 約 { $hours } 時間 { $minutes } 分
tasks-estimate = 見積もり時間
tasks-estimate-none = なし
tasks-layout = タスクの表示方法
tasks-layout-list = リスト
tasks-layout-board = ボード
tasks-board-group-by = グループ化
tasks-board-by-status = ステータス
tasks-board-no-priority = 優先度なし
tasks-board-drop-here = ここにタスクをドロップ
tasks-board-nothing-here = タスクはありません
tasks-board-show-all = すべて表示（{ $n } 件）
tasks-board-column = { $column }、{ $n } 件のタスク
tasks-board-card-done = { $summary }、完了
tasks-subtask-of = 「{ $parent }」のサブタスク
tasks-subtasks = サブタスク { $n } 件
tasks-move-task = 「{ $summary }」を移動
tasks-moved = 「{ $summary }」を { $column } に移動しました
tasks-put-back = 「{ $summary }」を元に戻しました
tasks-board-still-saving = 直前に移動したタスクをまだ保存しています。少し待ってからもう一度移動してください。
tasks-extract-action-items = アクションアイテムを抽出
tasks-added-action-items = アクションアイテム { $count } 件をタスクに追加しました
tasks-added-action-items-but = アクションアイテム { $count } 件をタスクに追加しました。残りは追加できませんでした: { $error }
tasks-action-items-already-tasks = この会話のアクションアイテムはすでにタスクに入っています
tasks-no-action-items-found = この会話に期限やアクションアイテムは見つかりませんでした
tasks-action-items-encrypted = アクションアイテムは見つかりませんでした。暗号化されたメッセージは対象外のため、その内容がタスクに入ることはありません
tasks-action-items-removed = タスク { $count } 件を削除しました

tasks-reading-action-items = この会話からアクションアイテムを探しています…

manage-tasks-this-list-isnt-shared-from-here = このリストはここからは共有されません。
