# Picacho の日本語訳（locales/en から翻訳。各メッセージのコメントは
# そちらを参照してください）。

rule-effects-too-much-sent = 過去 1 時間にルールが { $email } から { $count } 件のメッセージを送信しました。残りは次の 1 時間まで待機します

rule-effects-template-gone = ルールが返信に使うテンプレート「{ $name }」がありません。設定 → ルールとレイアウト で別のテンプレートを選んでください

rule-effects-command-not-allowed = コマンド「{ $command }」はこのコンピューターで許可されていません。設定 → ルールとレイアウト で許可してください

rule-effects-after-sending-failed = 送信はしましたが、ルールが送信後の処理をすべて行えませんでした: { $error }

rule-effects-encrypted-not-forwarded = 暗号化されたメッセージはルールで転送されません

rule-effects-too-many-commands = 実行待ちのコマンドが多すぎるため、このコマンドは除外されました

rule-effects-command-didnt-start = { $program } を開始できませんでした

rule-effects-command-took-too-long = { $program } の実行に時間がかかりすぎたため、停止しました

rule-effects-extension-not-installed = 拡張機能「{ $id }」はこのコンピューターにインストールされていません

rule-effects-extension-manifest = 拡張機能「{ $id }」は使用できません。extension.json が正しくありません（{ $why }）

rule-effects-extension-not-allowed = 拡張機能「{ $name }」はこのコンピューターで許可されていないか、許可後に変更されています。設定 → ルールとレイアウト で許可してください

rule-effects-extension-didnt-start = 拡張機能「{ $name }」を開始できませんでした

rule-effects-extension-took-too-long = 拡張機能「{ $name }」の実行に時間がかかりすぎたため、停止されました

rule-effects-extension-bad-answer = 拡張機能「{ $name }」が Picacho の理解できない応答を返しました

rule-effects-extension-failed = 拡張機能「{ $name }」が失敗しました: { $detail }
