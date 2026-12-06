# Picacho の日本語訳（locales/en から翻訳。各メッセージのコメントは
# そちらを参照してください）。

read-aloud-read-message = 読み上げ
read-aloud-read-digest = 読み上げ
read-aloud-player = 読み上げ
read-aloud-play = 再生
read-aloud-pause = 一時停止
read-aloud-play-again = もう一度再生
read-aloud-previous = 前の文
read-aloud-next = 次の文
read-aloud-stop = 読み上げを停止
read-aloud-speed-value = { $speed }×
read-aloud-speed = 速度: { $speed }
read-aloud-progress = { $at } / { $count }
read-aloud-preparing = 準備しています…
read-aloud-finished = 読み上げが終わりました。
read-aloud-shortcut-read = 読み上げ、一時停止、再開
read-aloud-shortcut-stop = 読み上げを停止
read-aloud-shortcut-faster = 読み上げを速く
read-aloud-shortcut-slower = 読み上げを遅く
read-aloud-settings = 読み上げ
read-aloud-settings-speed = 速度
read-aloud-settings-speed-explained = システムの音声でメッセージやダイジェストを読み上げる速さです。
read-aloud-settings-quoted = 引用文と署名も読み上げる
read-aloud-settings-quoted-explained = 返信が引用している以前のメッセージと、送信者の署名も読み上げます。
read-aloud-from = 差出人: { $sender }。
read-aloud-subject = 件名: { $subject }。
read-aloud-no-subject = 件名なし
read-aloud-received = 受信日時: { $date } { $time }。
read-aloud-sent = 送信日時: { $date } { $time }。
read-aloud-no-text = このメッセージには本文がありません。
read-aloud-attachments = { $count ->
   *[other] 添付ファイルが { $count } 件あります。
}
read-aloud-has-attachments = 添付ファイルがあります。
read-aloud-link = { $site } へのリンク
read-aloud-cut = これ以降は長すぎるため読み上げません。
read-aloud-digest-title = 毎日のダイジェスト、{ $day }
read-aloud-digest-count = { $category }: { $count }
read-aloud-message-gone = このメッセージはもうありません。
read-aloud-unavailable = このデバイスでは読み上げを利用できません。
read-aloud-no-voices = このデバイスには読み上げに使える音声がありません。システムの音声設定で追加してください。
read-aloud-no-sound = 読み上げに使えるサウンド出力がありません。
read-aloud-synthesis-failed = システムの音声でこれを読み上げられませんでした。
read-aloud-install-dispatcher = 読み上げには Speech Dispatcher を使います。espeak-ng などの音声と一緒にインストールしてください（speech-dispatcher パッケージ）。
read-aloud-flatpak-needs-dispatcher = 読み上げにはこのコンピューターの Speech Dispatcher を使います。espeak-ng などの音声と一緒にインストールし（speech-dispatcher パッケージ）、起動してください。
read-aloud-dispatcher-address = Speech Dispatcher のアドレス（SPEECHD_ADDRESS）は Picacho が使えるもの（このコンピューター上のソケット）ではありません。
read-aloud-dispatcher-gone = Speech Dispatcher が停止しました。
read-aloud-dispatcher-silent = Speech Dispatcher が応答しませんでした。
read-aloud-dispatcher-refused = Speech Dispatcher に拒否されました: { $reason }
