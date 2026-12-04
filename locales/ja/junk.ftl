# Picacho の日本語訳（locales/en から翻訳。各メッセージのコメントは
# そちらを参照してください）。

junk-section = 迷惑メール

junk-filter-on-this-computer = このコンピューターで迷惑メールをフィルタリング

junk-filter-on-this-computer-caption = 迷惑メールフォルダーに出し入れしたメールから学習し、迷惑メールだと確信した新着メールを迷惑メールフォルダーに移動します。オフの間も学習します。

junk-sensitivity = 感度

junk-sensitivity-caption = メールを迷惑メールと判定するのに必要な確信度です。

junk-sensitivity-cautious = 慎重

junk-sensitivity-balanced = 標準

junk-sensitivity-aggressive = 積極的

junk-spare-known = 知り合いからのメールは迷惑メールにしない

junk-spare-known-caption = アドレス帳に登録されている人と、メールを送ったことのある人です。

junk-mark-read = 迷惑メールを既読にする

junk-reading-what-it-learned = 学習内容を読み込み中…

junk-taught = これまでに迷惑メール { $spam } 件、正常なメール { $ham } 件を学習しました。

junk-needs-more = あと迷惑メール { $spam } 件、正常なメール { $ham } 件を学習すると判定を始めます。

junk-learning = ここにあるメールから学習中…

junk-checking = 受信トレイの迷惑メールを探しています…

junk-forgetting = 学習内容を消去中…

junk-learn-from-mail-here = ここにあるメールから学習

junk-check-inboxes-now = 今すぐ受信トレイをチェック

junk-forget-what-it-learned = 学習内容を消去…

junk-forget-for-good = 完全に消去

junk-keep-it = 残す

junk-learn-caption = 「ここにあるメールから学習」は、各アカウントの迷惑メールフォルダーを迷惑メールとして、受信トレイ内の既読メールを正常なメールとして扱います。学習内容はこのコンピューターに残り、単語ではなく変換されたフィンガープリントとして保存されます。

junk-trained = { $total ->
    [0] 新しく学習するものはありません。ここにあるメールは学習済みです。
   *[other] 迷惑メール { $spam } 件と正常なメール { $ham } 件から学習しました。
}

junk-couldnt-learn = 迷惑メールフィルターが学習できませんでした: { $e }

junk-swept = { $count ->
    [0] 受信トレイに迷惑メールは見つかりませんでした。
   *[other] { $shown } 件のメッセージを迷惑メールに移動しました。
}

junk-couldnt-check = 一部の迷惑メールを移動できませんでした: { $e }

junk-forgotten = 迷惑メールフィルターは学習内容をすべて消去しました。

junk-couldnt-forget = 迷惑メールフィルターの学習内容を消去できませんでした: { $e }

junk-accounts = 迷惑メールフィルターを使うアカウント

junk-server-headers = サーバーのスパムヘッダー

junk-server-headers-caption = スパムフィルターを実行するメールサーバー（SpamAssassin、Rspamd、Microsoft 365）は、判定結果を各メッセージに書き込みます。このようなヘッダーは誰でも書き込めるため、スパムフィルターを実行していることがわかっているサーバーの場合にのみ信頼してください。サーバーがスパムではないと判定しても、メールが迷惑メールから除外されることはありません。

junk-trust-server = スパムフィルターがスパムと判定したメールを迷惑メールに移動

junk-score = 迷惑メールとするスコア

junk-score-caption = SpamAssassin、Rspamd などのスコアに対する独自のしきい値です。Microsoft のスパム信頼レベルは独自のしきい値に従います。

junk-score-servers-own = サーバーの判定

junk-score-at-least = { $score } 以上

junk-engine-spamassassin = SpamAssassin

junk-engine-rspamd = Rspamd

junk-engine-microsoft = Microsoft 365 と Exchange

junk-engine-other = その他のスパムフラグ

junk-server-says-spam = サーバーの { $engine } がこのメッセージをスパムと判定しました。

junk-server-says-spam-score = サーバーの { $engine } がこのメッセージをスパムと判定しました（スコア { $score }）。
