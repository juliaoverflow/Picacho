# Picacho の日本語訳（locales/en から翻訳。各メッセージのコメントは
# そちらを参照してください）。

redirect-title = メッセージをリダイレクト

redirect-menu = リダイレクト…

redirect-send = リダイレクト

redirect-to-placeholder = 宛先: アドレス（カンマ区切り）

redirect-explained = メッセージはそのまま送信されます。差出人は { $sender } のままで、件名、本文、添付ファイルも変更されません。新しい受信者にはリダイレクトしたことがわかり、返信は { $sender } に届きます。

redirect-service-cant = { $service } ではメッセージをそのままリダイレクトできないため、新しいメッセージに添付して自分から送信します。

redirect-stays-encrypted = このメッセージは自分宛てに暗号化されています。そのままリダイレクトしても、新しい受信者は読むことができません。

redirect-account-gone = このメッセージのアカウントはもう Picacho にありません。

redirect-redirecting = { $count ->
        [1] { $to } にリダイレクト中
       *[other] { $count } 件のアドレスにリダイレクト中: { $to }
    }

redirect-sent = { $count ->
        [1] { $to } にリダイレクトしました
       *[other] { $count } 件のアドレスにリダイレクトしました: { $to }
    }

redirect-sent-as-attachment = { $count ->
        [1] { $to } に添付ファイルとして送信しました
       *[other] { $count } 件のアドレスに添付ファイルとして送信しました: { $to }
    }

redirect-canceled = リダイレクトをキャンセルしました

redirect-failed = リダイレクトできませんでした: { $error }

redirect-sent-encrypted = { $count ->
        [1] 宛先ごとのルールに従い、暗号化したメッセージに添付して { $to } に送信しました
       *[other] 宛先ごとのルールに従い、暗号化したメッセージに添付して { $count } 件のアドレスに送信しました: { $to }
    }
