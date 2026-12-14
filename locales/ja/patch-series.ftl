patch-series-title = パッチを送信

patch-series-palette = パッチを送信…

patch-series-palette-keywords = git send-email format-patch パッチ シリーズ カバーレター

patch-series-explained = git send-email と同じように、各パッチを番号付きの個別のメッセージとして、最初のメッセージのスレッドに送信します。

patch-series-choose-files = パッチファイルを選択…

patch-series-choose-repository = リポジトリを選択…

patch-series-choose-repository-first = 先にリポジトリを選択してください。

patch-series-range = コミット

patch-series-range-placeholder = origin/main.. または -3

patch-series-load = 読み込む

patch-series-reading = パッチを読み込み中…

patch-series-from = 差出人 { $address }

patch-series-to = 宛先

patch-series-to-placeholder = アドレス（カンマ区切り）

patch-series-cc = Cc

patch-series-cc-placeholder = アドレス（カンマ区切り）

patch-series-answer = 「{ $subject }」への返信

patch-series-answer-caption = 前のバージョンのカバーレターなど、このメッセージのスレッドにシリーズを入れます。

patch-series-prefix = プレフィックス

patch-series-version = バージョン

patch-series-cover = カバーレター

patch-series-cover-caption = 最初に送信され、シリーズを紹介します。

patch-series-cover-subject = カバーレターの件名

patch-series-cover-placeholder = シリーズの内容とその理由

patch-series-count = パッチ { $count } 件

patch-series-send =
    { $count ->
        [one] 送信
       *[other] { $count } 件のメッセージを送信
    }

patch-series-sending = 送信中…

patch-series-sent = { $count } 件のメッセージを送信しました。

patch-series-stopped =
    { $sent ->
        [0] 何も送信されませんでした: { $error }
       *[other] { $count } 件中 { $sent } 件で停止しました: { $error }
    }

patch-series-no-account = パッチを送信するアカウントを追加してください。

patch-series-nothing-to-send = 先に送信するパッチを選択してください。

patch-series-add-recipient = 宛先にアドレスを 1 つ以上追加してください。

patch-series-version-invalid = バージョンは 1 以上の数字にしてください。

patch-series-cover-needs-subject = カバーレターに件名を付けてください。

patch-series-not-a-patch = git format-patch のパッチではありません。

patch-series-file-not-a-patch = { $name } は git format-patch のパッチではありません。

patch-series-not-utf8 = パッチが UTF-8 テキストではありません。

patch-series-file-not-utf8 = { $name } は UTF-8 テキストではありません。

patch-series-cant-read = { $name } を読み込めません。

patch-series-too-large = パッチが大きすぎて送信できません。

patch-series-too-many = シリーズのパッチは最大 { $most } 件です。

patch-series-range-invalid = origin/main.. や -3 のように、Git が受け付ける形でコミットを入力してください。

patch-series-range-empty = その範囲にコミットはありません。

patch-series-not-a-repository = そのフォルダを開けません。

patch-series-no-git = Git がインストールされていないか、Picacho が見つけられません。

patch-series-git-failed = Git を実行できませんでした。

patch-series-git-too-long = Git に時間がかかりすぎたため停止しました。

patch-series-git-said = Git がパッチを書き出せませんでした: { $error }

patch-series-sending-soon = { $count } 件のメッセージを送信中…

patch-series-canceled = パッチは送信されませんでした。

patch-series-send-rest =
    { $count ->
        [one] 最後の 1 件を送信
       *[other] 残りの { $count } 件を送信
    }

patch-series-partly-sent = { $count } 件中 { $sent } 件を送信しました。送信すると、残りを作成時のまま同じスレッドで送信します。

patch-series-sign = 各パッチに署名

patch-series-sign-caption = OpenPGP 鍵または S/MIME 証明書で署名します。署名は git am が読み飛ばす添付ファイルになります。
