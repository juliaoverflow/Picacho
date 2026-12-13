# Picacho の日本語訳（locales/en/ask.ftl から翻訳。各メッセージのコメントはそちらを参照してください）。

ask-turn-on-first = 先に［設定］→［ローカル AI］で「受信箱に質問」をオンにしてください。

ask-type-a-question = 質問を入力してください。

ask-no-model = ここで回答できるモデルがまだありません。モデルサーバーを設定するか、［要約］で Qwen3 をダウンロードしてください。

ask-empty-answer = { $model } から回答がありませんでした。

ask-server-bad-address = サーバーのアドレスではありません。http://127.0.0.1:11434 のように、http:// または https:// とホストで指定してください。

ask-server-off = 組織のポリシーにより、メールをモデルサーバーに送ることはできません。

ask-server-internet = このサーバーはインターネット上にあります。使えるのは、このデバイスか自分のネットワーク上のサーバーだけです。

ask-server-not-this-computer = ここで使えるのは、このデバイス上のモデルサーバーだけです。

ask-server-unresolved = このサーバーの名前が見つかりませんでした。

ask-server-unreachable = モデルサーバーに接続できませんでした。

ask-server-answered = モデルサーバーの応答: { $status }

ask-server-unreadable = モデルサーバーの応答を読み取れませんでした。

ask-server-choose-a-model = モデルを選んでください。

ask-server-bad-key = このキーは使えません。

ask-server-kind-other = その他のサーバー

ask-policy-sets-no-model-servers = メールはモデルサーバーに送られません。

ask-policy-sets-model-servers-here = 使えるのはこのデバイス上のモデルサーバーだけです。

ask-policy-invalid-model-servers = ポリシーの { $key } が無効なため、モデルサーバーには何も送られません。

ask-inbox-ask-your-inbox = 受信箱に質問

ask-inbox-palette-keywords = 質問 回答 AI 検索 メール

ask-inbox-placeholder = メールについて質問（例: 「自動車保険の更新日はいつ？」）

ask-inbox-ask = 質問

ask-inbox-stop = 停止

ask-inbox-caption = 回答は、このデバイス上のメール、添付ファイル、予定、メモから作られ、各内容の出典へのリンクが付きます。

ask-inbox-searching = メールを調べています…

ask-inbox-writing = { $model } が回答を書いています…

ask-inbox-writing-plain = 回答を書いています…

ask-inbox-nothing-found = このデバイスには一致するものがありません。別の言葉で試してください。

ask-inbox-uncited = この回答には出典がありません。頼る前に確認してください。

ask-inbox-sources = 出典

ask-inbox-page = { $page } ページ

ask-inbox-answered-by = { $model } が、このデバイス上の { $count } 件から回答しました。

ask-inbox-check = メールがモデルを誤らせようとすることがあります。大事な点は出典で確認してください。

ask-inbox-withheld = 暗号化された { $count } 件はモデルサーバーに渡していません。

ask-inbox-switch-caption = このデバイス上のメール、添付ファイル、予定、メモから質問に答え、各回答の出典にリンクします。

ask-inbox-who = 質問する

ask-inbox-who-caption = モデルサーバーが設定されていればそれが答え、なければ Apple のモデル、Gemini Nano、またはこのデバイスにある Qwen3 が答えます。コマンドパレットからも使えます。

ask-inbox-open = 「受信箱に質問」を開く

ask-inbox-use-a-server = モデルサーバーを使う

ask-inbox-server-caption = Ollama、llama.cpp、LM Studio、または OpenAI 互換 API のサーバー（このデバイスか自分のネットワーク上）。暗号化されたメールは、このデバイス上のサーバーにだけ渡します。

ask-inbox-server-caption-here = Ollama、llama.cpp、LM Studio、または OpenAI 互換 API のサーバー（このデバイス上）。

ask-inbox-server-kind = サーバー

ask-inbox-address = アドレス

ask-inbox-address-caption = 空欄なら、このデバイス上のサーバーの通常のアドレスを使います。ネットワークや tailnet 上のサーバーは、そのアドレスを入力します（例: http://192.168.1.20:11434）。

ask-inbox-model = モデル

ask-inbox-find-models = モデルを検索

ask-inbox-no-models = サーバーにモデルがありません。

ask-inbox-key = キー

ask-inbox-key-caption = サーバーが求める場合だけ。システムのキーチェーンに保存されます。

ask-inbox-key-kept = キーがシステムのキーチェーンに保存されています。置き換えるには別のキーを入力してください。

ask-inbox-key-placeholder = キー

ask-inbox-forget-key = キーを削除

ask-inbox-context = コンテキスト

ask-inbox-context-caption = モデルが一度に読む量です。サーバー側が対応していれば、大きいほど多く見つかります。

ask-inbox-context-k = { $size }K

ask-inbox-save = 保存

ask-inbox-saving = 保存中…

ask-inbox-server-saved = 保存しました。

ask-server-service-name = 自分のモデルサーバー

ask-server-private = 暗号化されたメールはほかのコンピューター上のモデルサーバーには送られず、このデバイスには要約できるものがありません。

ask-inbox-server-summaries = 要約に使う

ask-inbox-server-summaries-caption = 新しいメールは届いたときに要約のためサーバーへ送られます。暗号化されたメールは、このデバイス上のサーバーにだけ送られます。

ask-inbox-server-writing = 文章作成の手助けに使う

ask-inbox-server-writing-caption = 手助けを頼むと、下書きと返信先のメッセージがサーバーへ送られます。暗号化されたメールは、このデバイス上のサーバーにだけ送られます。
