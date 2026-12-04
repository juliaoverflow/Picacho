# Picacho の日本語訳（locales/en から翻訳。各メッセージのコメントは
# そちらを参照してください）。

manage-translate-not-agreed = 許可するまで、Picacho は { $service } にメールを送信しません。

manage-translate-unavailable = このデバイスには、これらの言語間で翻訳できるものがありません。

manage-translate-incomplete = { $service } はメッセージ全体を翻訳しませんでした。

manage-translate-couldnt-reach = { $service } に接続できませんでした。

manage-translate-key-refused = { $service } が API キーを拒否しました。

manage-translate-key-needed = { $service } には API キーが必要です。設定 → 開発者 で { $variable } を設定してください。

manage-translate-quota = { $service } の API キーは現在、割り当てを使い切っています。

manage-translate-busy = { $service } は現在リクエストが多すぎます。後でもう一度お試しください。

manage-translate-answered = { $service } がエラー { $status } を返しました。

manage-translate-answered-with = { $service } がエラー { $status } を返しました: { $message }

manage-translate-system-failed = { $service } はメッセージを翻訳できませんでした。

manage-translate-model-wont-load = 翻訳モデル { $model } を読み込めません。削除してもう一度ダウンロードしてください。

translate-this-message-is-in = このメッセージは{ $language }です。

translate-translate = 翻訳

translate-always-translate = { $language }を常に翻訳

translate-never-translate = { $language }は翻訳しない

translate-translating-from = { $language }から翻訳中…

translate-allow = { $service } を許可

translate-download-instead = 代わりにモデルをダウンロード（{ $size }）

translate-sends-to = この{ $language }のメッセージを翻訳すると、{ $service }（{ $host }）に送信されます。

translate-needs-download = このデバイスで{ $language }を翻訳するには、Envoy Translate のモデル（ダウンロードサイズ { $size }）が必要です。

translate-download = ダウンロード

translate-downloading = { $language }の翻訳モデルをダウンロード中… { $percent }%

translate-original-in = 原文（{ $language }）を表示しています。

translate-translated-from = { $service } が{ $language }から翻訳しました。

translate-show-translation = 翻訳を表示

translate-show-original = 原文を表示

translate-couldnt = この{ $language }のメッセージを翻訳できませんでした: { $error }

translate-try-again = 再試行

translate-nothing-translates = このメッセージは{ $language }ですが、このデバイスにはまだ翻訳できるものがありません。

translate-nothing-translates-keys = このメッセージは{ $language }です。Picacho にはまだこの言語の翻訳モデルがなく、翻訳サービスも設定されていません。サービスを使うには、設定 → 開発者（または Picacho の環境変数）で { $variables } を設定してください。

translate-translation = 翻訳

translate-translate-mail = メールを翻訳

translate-translate-mail-caption = 読めない言語で書かれたメッセージの翻訳を提案します。オフにすると、Picacho がダウンロードした翻訳モデルは削除されます。

translate-into = 翻訳先の言語

translate-into-system = システムの言語

translate-target-system = システムの言語（{ $language }）

translate-always-title = 常に翻訳

translate-always-caption = これらの言語のメッセージは、開くとすぐに翻訳されます。

translate-never-title = 翻訳を提案しない

translate-never-caption = { $language }以外に読める言語です。

translate-add = 追加

translate-services = 翻訳に使うもの

translate-services-caption = この順序で試行し、メッセージの言語に対応している最初のものが翻訳します。暗号化されたメールがどこかに送信されることはありません。

translate-pill-on-device = このデバイス上

translate-pill-sends = { $host } にメールを送信

translate-asks-first = 事前に確認

translate-stop-allowing = 許可を取り消す

translate-services-need-keys = さらに多くのサービスで翻訳するには、設定 → 開発者（または Picacho の環境変数）で { $variables } を設定してください。

translate-models = Envoy Translate

translate-own-models = 優先して使用

translate-own-models-caption = システムの翻訳やサービスより先に、このデバイス上の Envoy Translate で翻訳します。

translate-models-caption = ダウンロードした各言語は{ $language }に翻訳されます。1 言語あたり約 80 MB です。

translate-download-language = 言語をダウンロード

translate-language-size = { $language } · { $size }

translate-none-downloaded = まだダウンロードした言語はありません。

translate-no-models-into = Envoy Translate はまだ{ $language }への翻訳に対応していません。

translate-no-models-here = この Picacho のビルドには、ダウンロードできる Envoy Translate のモデルがまだありません。

translate-model-downloading = ダウンロード中… { $percent }%

translate-delete = 削除

translate-models-credit = このデバイス上で動作する Picacho 独自の翻訳モデルです。Helsinki-NLP の OPUS-MT（Apache-2.0）と HPLT プロジェクト（CC-BY-4.0）のモデルを元に、Picacho が 8 ビットに変換したものです。

translate-local-ai-link = ローカル AI の設定

translate-mb = { $mb } MB

translate-local-ai-off = オフ。Picacho 独自の翻訳モデルである Envoy Translate が、言語ごとにダウンロードして、このデバイス上でメールを翻訳します。

translate-local-ai-none = ダウンロードした Envoy Translate の言語はありません。

translate-local-ai-downloaded = { $count } 言語をダウンロード済み、{ $size } MB

translate-open-settings = 翻訳の設定
