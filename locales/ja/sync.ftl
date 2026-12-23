# Picacho の日本語訳（locales/en から翻訳。各メッセージのコメントは
# そちらを参照してください）。

sync-auth-dns-isnt-available = DNS を利用できません

sync-auth-dns-didnt-answer-in-time = DNS が時間内に応答しませんでした

sync-auth-s-mail-servers-dns-records-fail = { $domain } のメールサーバーの DNS レコードが DNSSEC 検証に失敗しました

sync-auth-s-dane-records-fail-dnssec-validation = { $host } の DANE レコードが DNSSEC 検証に失敗したため、{ $domain } 宛てのメールを安全に配信できません

sync-auth-not-an-address = アドレスではありません

sync-caldav-the-calendar-server-didnt-list-your = カレンダーサーバーがタスクを一覧表示しませんでした。

sync-caldav-the-server-couldnt-say-when-free = サーバーは { $people } の空き時間を示せませんでした。

sync-caldav-the-servers-answer-couldnt-be-read = サーバーの応答を読み取れませんでした。

sync-caldav-the-time-asked-about-ends-before = 問い合わせた時間の終了が開始より前になっています。

sync-caldav-this-calendar-takes-at-most-guests = このカレンダーでは、1 つの予定のゲストは { $most } 人までです。

sync-caldav-this-calendar-doesnt-take-events-at = このカレンダーには、その日付の予定を追加できません。

sync-caldav-this-calendar-takes-at-most-repeats = このカレンダーでは、予定の繰り返しは { $most } 回までです。繰り返しに終了を設定してください。

sync-caldav-the-event-has-no-identifier = 予定に識別子がありません。

sync-caldav-this-event-is-too-large-for = この予定はカレンダーには大きすぎます（最大 { $kilobytes } KB）。メモを短くするか、ゲストを削除してください。

sync-caldav-give-the-calendar-a-name = カレンダーに名前を付けてください。

sync-caldav-save-the-event-before-attaching-files = ファイルを添付する前に予定を保存してください。

sync-caldav-this-calendar-server-cant-keep-attachments = このカレンダーサーバーは添付ファイルを保持できません。

sync-caldav-this-event-has-as-many-attachments = この予定にはサーバーが許可する上限（{ $most } 個）の添付ファイルがあります。

sync-caldav-this-attachment-isnt-kept-by-the = この添付ファイルはカレンダーサーバーに保存されていません。

sync-caldav-this-event-has-no-resource-name = この予定にはリソース名がありません。
sync-caldav-this-calendar-server-cant-show-one-event = このカレンダーサーバーは、1 つの予定を複数のカレンダーに表示できません。

sync-caldav-this-file-is-too-large-to-mb = このファイルは大きすぎて、この予定に添付できません（最大 { $megabytes } MB）。

sync-caldav-this-file-is-too-large-to-kb = このファイルは大きすぎて、この予定に添付できません（最大 { $kilobytes } KB）。

sync-carddav-write-something-to-look-for = 検索する内容を入力してください。

sync-carddav-no-resource-name = この連絡先にはサーバー上の名前がないため、移動できません。

sync-carddav-give-the-address-book-a-name = アドレス帳に名前を付けてください。

sync-carddav-no-address-book-on-the-server = サーバー上に新しい連絡先を追加できるアドレス帳がありません。

sync-carddav-this-contact-is-too-large-for = この連絡先はアドレス帳には大きすぎます（最大 { $kilobytes } KB）。小さい写真を使ってください。

sync-dav-the-servers-answer-couldnt-be-read = サーバーの応答を読み取れませんでした。

sync-dav-couldnt-reach = { $host } に接続できませんでした

sync-dav-the-server-is-out-of-storage = サーバー上のアカウントのストレージが不足しています。空き容量を作ってから再試行してください。

sync-dav-the-server-didnt-accept-the-user = サーバーがユーザー名とパスワードを受け付けませんでした。

sync-dav-this-was-changed-on-the-server = その間にサーバー上で変更されました。再読み込みしてから再試行してください。

sync-dav-the-server-sent-picacho-to-an = サーバーが Picacho を暗号化されていないアドレスに転送しました。

sync-dav-the-server-sent-picacho-to-outside = サーバーが Picacho をドメイン外の { $host } に転送しました。正しい場合は、代わりにそのアドレスを入力してください。

sync-dav-the-server-redirected-too-many-times = サーバーがリダイレクトを繰り返しすぎました。

sync-dav-this-server-doesnt-say-where-your = このサーバーはコレクションの場所を示しません。

sync-dav-this-server-cant-say-when-people = このサーバーは人の空き時間を示せません（スケジュール送信トレイなし）。

sync-dav-the-server-refused = サーバーが { $properties } を拒否しました。

sync-dav-the-server-didnt-say-the-saved = サーバーは保存したバージョンの ETag を示しませんでした。

sync-dav-the-server-didnt-accept-the-new = サーバーが新しい名前または色を受け付けませんでした。

sync-dav-this-server-has-no-scheduling-inbox = このサーバーにはスケジュール受信トレイがありません。

sync-dav-the-server-has-no-room-for = サーバーにこの添付ファイルを保存する空きがありません。

sync-dav-the-server-didnt-change-the-attachment = サーバーは添付ファイルを変更しませんでした（{ $status }）。

sync-dav-a-copy-or-move-stays-on = コピーと移動は 1 つのサーバー内でのみ行えます。

sync-dav-the-server-didnt-all-of-it = { $action ->
        [copy] サーバーはすべてをコピーしませんでした。
       *[move] サーバーはすべてを移動しませんでした。
    }

sync-dav-the-server-didnt-say-the-locks = サーバーはロックのトークンを示しませんでした。
sync-dav-someone-else-is-editing-this-on = ほかの人がサーバー上でこれを編集しています。編集が終わってからもう一度お試しください。

sync-dav-the-servers-answer-is-too-large = サーバーの応答が大きすぎます。

sync-dav-the-servers-changes-came-without-a = サーバーの変更が同期トークンなしで届きました。

sync-dav-enter-the-servers-address = サーバーのアドレスを入力してください。

sync-dav-the-servers-address-isnt-valid = サーバーのアドレスが無効です。

sync-dav-the-servers-address-must-start-with = サーバーのアドレスは https:// で始める必要があります。

sync-dav-this-server-doesnt-list-any-for = このサーバーはアカウントに対して何も一覧表示しません。

sync-dav-nothing-was-found-on-the-server = サーバー上にアカウントのものが見つかりませんでした。

sync-dav-the-server-no-longer-knows-what = サーバーは前回の同期以降の変更を把握していません。

sync-dav-the-server = サーバー

sync-dav-another-server = 別のサーバー

sync-dav-this-file-is-larger-than-the = このファイルはカレンダーサーバーが受け付けるサイズを超えています。

sync-dav-this-event-has-as-many-attachments = この予定にはサーバーが許可する上限の添付ファイルがあります。

sync-dav-that-attachment-is-no-longer-on = その添付ファイルはもう予定にありません。再読み込みしてください。

sync-dav-that-occurrence-isnt-part-of-the = その回は予定に含まれていません。

sync-dav-the-calendar-server-refused-the-attachment = カレンダーサーバーが添付ファイルを拒否しました。

sync-dav-the-server-doesnt-allow-this-change = サーバーはこの変更を許可していません。

sync-dav-another-address = 別のアドレス

sync-dav-the-server-has-no-such-item = サーバーにそのような項目はありません（404）。

sync-dav-the-server-answered = サーバーの応答: { $status }。

sync-dav-the-server-is-busy-seconds = サーバーはビジー状態です。{ $seconds } 秒後にもう一度お試しください。

sync-dav-the-server-is-busy-minutes = サーバーはビジー状態です。{ $minutes } 分後にもう一度お試しください。

sync-dav-the-server-moved-this-to = サーバーはこれを { $host } に移動しました。

sync-dsn-status = { $action ->
        [failed] { $recipient } に配信できませんでした。
        [delayed] { $recipient } への配信が遅れています。サーバーは引き続き試行しています。
        [delivered] { $recipient } に配信されました。
        [relayed] { $recipient } 宛てのメールは、配信を報告しないサーバーに引き渡されました。
        [expanded] { $recipient } に配信され、ほかのアドレスにも転送されました。
        [transferred] { $recipient } 宛てのメールは、メールを追跡する別のサーバーに引き渡されました。
        [opaque] { $recipient } 宛てのメールがこのサーバーに届いたかどうかは不明です。サーバーは示しません。
       *[other] { $recipient } の状態は不明です。
    }

sync-dsn-status-why = { $action ->
        [failed] { $recipient } に配信できませんでした: { $why }。
       *[delayed] { $recipient } への配信が遅れています。サーバーは引き続き試行しています: { $why }。
    }

sync-fido-proton-didnt-say-which-security-keys = Proton は使用するセキュリティキーを示しませんでした。

sync-fido-proton-sent-no-challenge = Proton がチャレンジを送信しませんでした。

sync-fido-proton-didnt-name-itself-for-the = Proton はキーに対して自身の名前を示しませんでした。

sync-fido-proton-asked-for-a-security-key = Proton が { $rp_id } のセキュリティキーを求めましたが、これは Proton ではありません。

sync-fido-this-security-key-is-locked-after = 間違った PIN の入力が多すぎたため、このセキュリティキーはロックされています。抜いてから差し直すか、リセットしてください。

sync-fido-the-security-key-wasnt-touched-in = 時間内にセキュリティキーに触れられませんでした。もう一度お試しください。

sync-fido-using-the-security-key-was-cancelled = セキュリティキーの使用をキャンセルしました。

sync-fido-picacho-isnt-allowed-to-use-bluetooth = ここでは Picacho に Bluetooth または USB のセキュリティキーの使用が許可されていません。システムの設定で許可してから、もう一度お試しください。

sync-fido-a-passkey-on-another-device-needs = 別のデバイスのパスキーを使うには、近くにあることを確認するため、両方のデバイスで Bluetooth をオンにする必要があります。Bluetooth をオンにする（設定 → プライバシーとセキュリティ → Bluetooth で Picacho による使用も許可する）か、セキュリティキーを使ってください。

sync-fido-a-passkey-on-a-phone-needs = スマートフォンのパスキーを使うには、スマートフォンが近くにあることを確認するため、このコンピューターで Bluetooth をオンにする必要があります。Bluetooth をオンにするか、セキュリティキーを使ってください。

sync-fido-that-key-or-passkey-isnt-registered = そのキーまたはパスキーは、この Proton アカウントに登録されていません。別のものか、認証アプリのコードを使ってください。

sync-fido-the-connection-to-the-security-key = セキュリティキーとの接続が切れました。完了するまでそのままにして、もう一度お試しください。

sync-fido-the-security-key-or-passkey-didnt = セキュリティキーまたはパスキーが機能しませんでした（{ $error }）。

sync-fido-windows-hello-isnt-available-on-this = このバージョンの Windows では Windows Hello を利用できません。

sync-fido-that-security-key-couldnt-be-used = そのセキュリティキーを使用できませんでした。完了するまでそのままにするか、別のキーを試してください。

sync-fido-no-security-key-was-found-plug = セキュリティキーが見つかりませんでした。差し込んでから、もう一度お試しください。

sync-fido-flatpak-cant-see-security-keys = セキュリティキーが見つかりませんでした。この Flatpak は、デバイスへのアクセスを許可しない限り USB のセキュリティキーを認識できません。`flatpak override --user --device=all tech.pinal.picacho` を実行し、Picacho を再起動してから、もう一度お試しください。

sync-fido-sign-in-cancelled = サインインをキャンセルしました。

sync-fido-your-phone-didnt-connect-in-time = スマートフォンが時間内に接続しませんでした。両方のデバイスで Bluetooth をオンにして、もう一度お試しください。

sync-fido-proton-named-itself-oddly-for-the = Proton がキーに対して不自然な名前を示しました。

sync-fido-windows-hello-stopped-unexpectedly = Windows Hello が予期せず停止しました（{ $error }）。

sync-fido-that-security-key-couldnt-be-used-2 = そのセキュリティキーを使用できませんでした。完了するまで当てたままにするか、別のキーを試してください。

sync-fido-use-a-security-key = セキュリティキーを使用

sync-fido-use-a-passkey = パスキーを使用

sync-fido-use-a-passkey-on-another-device = 別のデバイスのパスキーを使用

sync-fido-use-a-passkey-on-your-phone = スマートフォンのパスキーを使用

sync-fido-use-a-passkey-or-security-key = パスキーまたはセキュリティキーを使用

sync-fido-connecting-to-your-phone = スマートフォンに接続中…

sync-fido-confirm-the-sign-in-on-your = スマートフォンでサインインを確認してください。

sync-fido-talking-to-your-phone = スマートフォンと通信中…

sync-fido-that-pin-isnt-right-enter-your = PIN が正しくありません。セキュリティキーの PIN を入力してください。

sync-fido-this-security-key-has-a-pin = このセキュリティキーには PIN があります。キーを使うには入力してください。

sync-fido-that-pin-isnt-the-right-length = PIN の長さが正しくありません。セキュリティキーの PIN を入力してください。

sync-fido-plug-in-your-security-key-or = セキュリティキーを差し込むか、NFC をオンにしてスマートフォンに当ててください…

sync-fido-plug-in-your-security-key = セキュリティキーを差し込んでください…

sync-fido-keep-holding-your-security-key = セキュリティキーを当てたままにしてください…

sync-fido-that-security-key-couldnt-be-used-3 = そのセキュリティキーを使用できませんでした。

sync-fido-the-security-key-didnt-sign-in = セキュリティキーでサインインできませんでした。

sync-forwarding-enter-the-servers-address-like-https = サーバーのアドレスを https://… のように入力してください。

sync-forwarding-the-server-must-use-https = サーバーは https:// を使う必要があります。

sync-forwarding-enter-an-api-key = API キーを入力してください。

sync-forwarding-the-api-key-has-a-line = API キーに改行が含まれています。

sync-forwarding-could-not-reach = { $label } に接続できませんでした

sync-forwarding-did-not-accept-the-api-key = { $label } が API キーを受け付けませんでした。確認してから、もう一度お試しください。

sync-forwarding-answered = { $label } の応答: { $status }{ $detail }

sync-forwarding-sent-a-reply-picacho-cant-read = { $label } から Picacho が読み取れない応答が返されました

sync-forwarding-firefox-relay-sent-an-unexpected-reply = Firefox Relay から予期しない応答が返されました

sync-forwarding-simplelogin-wont-make-more-aliases-on = このプランでは、SimpleLogin でこれ以上エイリアスを作成できません。

sync-forwarding-simplelogin-no-longer-offers-that-domain = SimpleLogin はそのドメインを提供しなくなりました。別のドメインを選んでください。

sync-forwarding-simplelogin-has-no-mailbox-to-forward = SimpleLogin にエイリアスの転送先のメールボックスがありません

sync-forwarding-the-new-alias-was-made-but = 新しいエイリアスは作成されましたが、応答にそのアドレスが含まれていませんでした

sync-forwarding-answered-2 = { $label } の応答: { $status }

sync-forwarding-simplelogin-did-not-change-the-alias = SimpleLogin はエイリアスを変更しませんでした

sync-forwarding-only-simplelogin-has-reverse-aliases = リバースエイリアスがあるのは SimpleLogin だけです

sync-forwarding-listing-the-reverse-aliases-failed = リバースエイリアスを一覧表示できませんでした

sync-forwarding-only-simplelogin-lists-an-aliass-activity = エイリアスのアクティビティを一覧表示できるのは SimpleLogin だけです

sync-forwarding-reading-the-aliass-activity-failed = エイリアスのアクティビティを読み込めませんでした

sync-forwarding-only-simplelogin-contacts-can-be-blocked = ブロックできるのは SimpleLogin の連絡先だけです

sync-forwarding-simplelogin-did-not-say-whether-the = SimpleLogin は連絡先がブロックされているかどうかを示しませんでした

sync-forwarding-only-simplelogin-contacts-can-be-deleted = 削除できるのは SimpleLogin の連絡先だけです

sync-forwarding-simplelogin-did-not-give-an-address = SimpleLogin は連絡先のアドレスを示しませんでした

sync-forwarding-firefox-relay-aliases-have-no-display = Firefox Relay のエイリアスには表示名がありません

sync-forwarding-firefox-relay-aliases-cant-be-pinned = Firefox Relay のエイリアスはピン留めできません

sync-forwarding-an-alias-needs-somewhere-to-forward = エイリアスには転送先が必要です。

sync-forwarding-firefox-relay-forwards-to-your-accounts = Firefox Relay はアカウントのアドレスに転送します

sync-forwarding-only-simplelogin-encrypts-forwarded-mail-per = エイリアスごとに転送メールを暗号化できるのは SimpleLogin だけです

sync-forwarding-simplelogin-did-not-give-an-address-2 = SimpleLogin は { $contact } 宛てに送信するためのアドレスを示しませんでした

sync-gss-kerberos-sign-in-failed-get-a = Kerberos サインインに失敗しました: { $detail }。先にレルムのチケットを取得（kinit またはドメインへのサインイン）してから、もう一度お試しください。

sync-gss-this-computer-has-no-kerberos-gss = このコンピューターには Kerberos（GSS-API）ライブラリがありません{ $detail }。システムの Kerberos パッケージ（krb5 または heimdal）をインストールしてください。

sync-gss-the-kerberos-library-lacks = Kerberos ライブラリに { $function } がありません

sync-gss-the-kerberos-library-doesnt-name-host = Kerberos ライブラリがホストベースのサービスに名前を付けません

sync-gss-the-kerberos-library-has-no-host = Kerberos ライブラリにホストベースのサービス名の種類がありません。

sync-gss-the-kerberos-sign-in-was-already = Kerberos サインインはすでに完了していました。

sync-gss-the-servers-kerberos-answer-was-replayed = サーバーの Kerberos の応答がリプレイされたか、順序が正しくありません。サインインしませんでした。

sync-gss-the-server-didnt-prove-it-is = サーバーは名乗っているサービスであることを証明しませんでした（Kerberos の相互認証なし）。サインインしませんでした。

sync-gss-the-kerberos-sign-in-has-no = Kerberos サインインに整合性保護がありません。サインインしませんでした。

sync-gss-the-kerberos-sign-in-isnt-complete = Kerberos サインインが完了していません。

sync-gss-the-servers-kerberos-message-couldnt-be = サーバーの Kerberos メッセージを読み取れませんでした: { $error }

sync-gss-picacho-couldnt-sign-its-kerberos-answer = Picacho が Kerberos の応答に署名できませんでした: { $error }

sync-gss-the-servers-kerberos-message-couldnt-be-2 = サーバーの Kerberos メッセージを読み取れませんでした（SSPI { $status }）。

sync-gss-the-servers-kerberos-message-couldnt-be-3 = サーバーの Kerberos メッセージを読み取れませんでした。

sync-gss-picacho-couldnt-sign-its-kerberos-answer-2 = Picacho が Kerberos の応答に署名できませんでした（SSPI { $status }）。

sync-gss-kerberos-sign-in-isnt-available-on = Kerberos サインインはスマートフォンとタブレットでは利用できません。

sync-gss-windows-has-no-kerberos-credentials-for = Windows にあなたの Kerberos 資格情報がありません（SSPI { $status }）

sync-gss-sspi-refused = SSPI が拒否しました（{ $status }）

sync-ical-this-invitation-has-no-identifier-to = この招待には回答するための識別子がありません。

sync-ical-this-invitation-doesnt-say-who-to = この招待には回答先が示されていません。

sync-ical-the-time-proposed-ends-before-it = 提案された日時の終了が開始より前になっています。

sync-ical-accepted = 参加

sync-ical-tentatively-accepted = 仮承諾

sync-ical-declined = 不参加

sync-ical-invitation = 招待

sync-ical-delegated = 委任

sync-ical-completed = 完了

sync-ical-in-progress = 進行中
sync-ical-failed = 失敗

sync-ical-join = 参加する
sync-ical-join-meeting = 会議に参加
sync-ical-join-service = { $service } に参加

sync-ical-where = 場所

sync-ical-categories = カテゴリ

sync-ical-privacy = 公開範囲

sync-ical-confidential = 機密

sync-ical-private = 非公開

sync-ical-min-before = { $how ->
        [email] { $minutes } 分前にメール
        [sound] { $minutes } 分前にサウンド
       *[other] { $minutes } 分前にその他
    }

sync-ical-min-after = { $how ->
        [email] { $minutes } 分後にメール
        [sound] { $minutes } 分後にサウンド
       *[other] { $minutes } 分後にその他
    }

sync-ical-more-every-min = { $reminder }、その後 { $minutes } 分ごとにあと { $repeat } 回

sync-ical-reminders = リマインダー

sync-ical-all-day = { $date }、終日

sync-ical-every = { $unit ->
        [day] { $interval ->
            [1] 毎日
           *[other] { $interval } 日ごと
        }
        [week] { $interval ->
            [1] 毎週
           *[other] { $interval } 週間ごと
        }
        [month] { $interval ->
            [1] 毎月
           *[other] { $interval } か月ごと
        }
       *[year] { $interval ->
            [1] 毎年
           *[other] { $interval } 年ごと
        }
    }

sync-ical-month-name = { $month ->
        [1] 1月
        [2] 2月
        [3] 3月
        [4] 4月
        [5] 5月
        [6] 6月
        [7] 7月
        [8] 8月
        [9] 9月
        [10] 10月
        [11] 11月
       *[12] 12月
    }

sync-ical-in-months = { $months }

sync-ical-on-the-nth-kind-of-day = { $pos ->
        [-1] 最後の
        [1] 最初の
        [2] 2 番目の
        [3] 3 番目の
        [4] 4 番目の
       *[other] { $pos } 番目の
    }{ $kind ->
        [weekday] 平日
       *[weekend] 週末
    }

sync-ical-weekday-name = { $day ->
        [0] 月曜日
        [1] 火曜日
        [2] 水曜日
        [3] 木曜日
        [4] 金曜日
        [5] 土曜日
       *[6] 日曜日
    }

sync-ical-nth-weekday = { $pos ->
        [0] { $day }
        [-1] 最終{ $day }
        [1] 第 1 { $day }
        [2] 第 2 { $day }
        [3] 第 3 { $day }
        [4] 第 4 { $day }
       *[other] 第 { $pos } { $day }
    }

sync-ical-month-day = { $kind ->
        [last] 最終日
        [before-end] 月末の { $before_end } 日前
       *[day] { $day } 日
    }

sync-ical-on-days = { $days }

sync-ical-times = { $count } 回

sync-ical-until = { $date } まで

sync-ical-repeat-detail = { $repeat }、{ $detail }

sync-ical-repeat-end = { $repeat }、{ $end }

sync-imap-imap-tls-handshake-failed = IMAP の TLS ハンドシェイクに失敗しました: { $error }

sync-imap-doesnt-offer-kerberos-sign-in-auth = { $host } は Kerberos サインイン（AUTH=GSSAPI）を提供していません。パスワードを使うには、このアカウントの Kerberos をオフにしてください。

sync-imap-offers-no-sign-in-method-picacho = { $host } は Picacho が対応しているサインイン方法を提供していません。

sync-imap-imap-authentication-failed = IMAP の認証に失敗しました
sync-imap-session-cant-send-command = そのコマンドをサーバーに送信できません。
sync-imap-session-idle-refused = サーバーが新着メールの待機 (IDLE) を拒否しました。
sync-imap-session-cant-send-sign-in = サインイン名またはパスワードをこのサーバーに送信できません。
sync-imap-session-sign-in-too-many-steps = サインインの手順が多すぎます。

sync-imap-the-server-refused-the-token = サーバーがトークンを拒否しました（{ $reason }）

sync-imap-imap-server-rejected-connection = IMAP サーバーが接続を拒否しました

sync-imap-the-imap-server-refused-capability = IMAP サーバーが CAPABILITY を拒否しました

sync-imap-the-imap-servers-reply-is-too = IMAP サーバーの応答が長すぎます

sync-imap-the-imap-server-closed-the-connection = IMAP サーバーが接続を閉じました

sync-imap-is-no-longer-on-the-server = 「{ $name }」はもうサーバー上にありません。

sync-imap-is-one-of-the-mailboxs-standard = 「{ $name }」はメールボックスの標準フォルダーの 1 つなので、削除できません。

sync-imap-has-folders-inside-it-delete-those = 「{ $name }」の中にフォルダーがあります。先にそれらを削除してください。

sync-imap-enter-a-name-for-the-folder = フォルダーの名前を入力してください。

sync-imap-folder-names-cant-contain-line-breaks = フォルダー名には改行や制御文字を含められません。

sync-imap-folder-names-cant-contain-or = フォルダー名には * や % を含められません。

sync-imap-folder-names-cant-contain = フォルダー名には「{ $delimiter }」を含められません。

sync-imap-that-folder-name-is-too-long = そのフォルダー名は長すぎます。

sync-imap-is-the-name-of-a-standard = 「{ $label }」は標準フォルダーの名前です。別の名前を選んでください。

sync-imap-theres-already-a-folder-named-there = そこにはすでに「{ $label }」という名前のフォルダーがあります。

sync-imap-is-no-longer-on-the-server-2 = 「{ $folder }」はもうサーバー上にありません。

sync-imap-folders-cant-be-made-inside = 「{ $folder }」の中にはフォルダーを作成できません。

sync-imap-the-server-doesnt-allow-folders-inside = サーバーは「{ $folder }」の中にフォルダーを作成することを許可していません。

sync-imap-is-one-of-the-mailboxs-standard-2 = 「{ $folder }」はメールボックスの標準フォルダーの 1 つなので、名前を変更できません。

sync-imap-all-mail-is-not-a-folder = 「すべてのメール」はサーバー上のフォルダーではありません。

sync-imap-the-server-has-no-folder = サーバーに { $label } フォルダーがありません。

sync-imap-invalid-imap-starttls-response = IMAP の STARTTLS の応答が無効です

sync-imap-imap-starttls-was-rejected-credentials-were = IMAP の STARTTLS が拒否されました。パスワードは送信していません

sync-imap-unexpected-data-following-starttls = STARTTLS の後に予期しないデータがありました

sync-imap-rights-are-written-as-letters-rfc = 権限は「lrs」のように英字で記述します（RFC 4314 §2.1）。

sync-imap-enter-a-name-for-the-label = ラベルの名前を入力してください。

sync-imap-labels-on-this-server-cant-contain = このサーバーのラベルには、スペース、アクセント記号、( ) {"{"} {"}"} % * " \ ] を含められません。「{ $suggestion }」を試してください。

sync-imap-is-used-by-mail-apps-themselves = 「{ $label }」はメールアプリ自身が使用しています。別の名前を選んでください。

sync-imap-is-one-of-gmails-own-labels = 「{ $label }」は Gmail 独自のラベルの 1 つです。

sync-imap-invalid-mailbox-name-from-the-server = サーバーからのメールボックス名が無効です

sync-imap-the-server-did-not-supply-a = サーバーが有効な UIDVALIDITY を送りませんでした。ここにあるメールは保持されています。

sync-imap-invalid-imap-fetch = IMAP の FETCH が無効です

sync-imap-invalid-imap-response = IMAP の応答が無効です

sync-imap-the-message-is-too-large-for = メッセージがこのサーバーには大きすぎます。

sync-imap-a-folder-with-that-name-already = その名前のフォルダーはすでにあります。

sync-imap-that-folder-doesnt-exist-on-the = そのフォルダーはもうサーバー上にありません。

sync-imap-the-folder-doesnt-exist-on-the = そのフォルダーはサーバー上にありません。先に作成してください。

sync-imap-this-account-isnt-allowed-to-do = このアカウントには、ここでその操作を行う権限がありません。

sync-imap-someone-or-something-else-is-using = ほかの人またはプログラムがそのフォルダーを使用中です。しばらくしてからもう一度お試しください。

sync-imap-the-server-cant-do-that-its = サーバーはその操作を行えません（ルールで許可されていません）。

sync-imap-that-goes-past-one-of-the = サーバーの制限を超えています。

sync-imap-some-of-those-messages-were-deleted = その間に一部のメッセージが削除されました。

sync-imap-the-server-says-that-folder-is = サーバーによると、そのフォルダーは破損しています。管理者に問い合わせてください。

sync-imap-the-server-failed-try-again-later = サーバーでエラーが発生しました。後でもう一度お試しください。

sync-imap-the-server-wants-an-encrypted-connection = その操作には、サーバーが暗号化された接続を求めています。

sync-imap-the-server-asks-you-to-contact = サーバーが管理者への問い合わせを求めています。

sync-imap-delete-the-folders-inside-it-first = 先に中のフォルダーを削除してください。

sync-imap-that-folder-can-only-be-read = そのフォルダーは読み取り専用で、変更できません。

sync-imap-this-folder-cant-keep-message-numbers = このフォルダーはメッセージ番号を保持できません。全体が再読み込みされる場合があります。

sync-imap-the-server-cant-search-for-text = サーバーはその文字体系のテキストを検索できません。

sync-imap-ext-the-server-only-accepts-utf-8 = サーバーは UTF-8 セッションしか受け付けず、その有効化を拒否しました。

sync-imap-ext-the-server-only-accepts-utf-8-2 = サーバーは UTF-8 セッションしか受け付けず、それを有効にしませんでした。

sync-imap-ext-invalid-imap-sequence-set = IMAP のシーケンスセットが無効です

sync-imap-ext-invalid-imap-uid-0 = IMAP の UID 0 は無効です

sync-imap-ext-the-servers-search-result-is-too = サーバーの検索結果が大きすぎます

sync-imap-ext-invalid-imap-search = IMAP の検索が無効です

sync-imap-ext-invalid-imap-uid-in-search-response = 検索の応答に無効な IMAP UID があります

sync-imap-ext-invalid-imap-sort-response = IMAP の SORT の応答が無効です

sync-imap-ext-invalid-imap-thread-response = IMAP の THREAD の応答が無効です

sync-imap-ext-invalid-metadata-entry = METADATA のエントリが無効です

sync-imap-ext-the-server-didnt-describe-this-messages = サーバーはこのメッセージのパートを示しませんでした。

sync-imap-ext-invalid-imap-section = IMAP のセクションが無効です

sync-imap-ext-this-part-is-larger-than-picacho = このパートは Picacho がダウンロードできるサイズ（{ $megabytes } MB）を超えています。

sync-imap-ext-the-message-no-longer-exists-on = メッセージはもうサーバー上にありません

sync-imap-ext-the-server-named-an-invalid-transfer = サーバーが無効な転送エンコードを指定しました。

sync-imap-ext-this-connection-cant-send-text-with = この接続では、アクセント記号を含むテキストをサーバーの検索に送信できません。
sync-imap-extra-this-connection-cant-send-this-note = この接続では、複数行のメモやアクセント記号を含むメモをサーバーに送信できません。

sync-jmap-the-jmap-server-sent-picacho-on = JMAP サーバーが Picacho を https:// ではない { $target } に転送したため、従いませんでした。

sync-jmap-the-jmap-server-sent-picacho-on-2 = JMAP サーバーが Picacho を { $target } に転送しました。代わりにそれをサーバーとして入力してください。

sync-jmap-jmap-failed = { $what ->
        [sign-in] JMAP のサインインに失敗しました
        [download] JMAP のダウンロードに失敗しました
        [upload] JMAP のアップロードに失敗しました
        [event-stream] JMAP のイベントストリームに失敗しました
       *[request] JMAP のリクエストに失敗しました
    }

sync-jmap-the-jmap-server-answered = JMAP サーバーの応答: { $status }: { $detail }

sync-jmap-enter-your-password-or-api-token = パスワードまたは API トークンを入力してください。

sync-jmap-your-sign-in-expired-reconnect-the = サインインの有効期限が切れました。アカウントを再接続してください。

sync-jmap-the-jmap-server-redirected-without-saying = JMAP サーバーがリダイレクト先を示さずにリダイレクトしました。

sync-jmap-the-jmap-server-didnt-accept-the = JMAP サーバーがサインインを受け付けませんでした。パスワードを確認するか、サーバーが求める場合は API トークンを使ってください。

sync-jmap-doesnt-offer-jmap-no-well-known = { $host } は JMAP を提供していません（/.well-known/jmap なし）。

sync-jmap-couldnt-read-the-jmap-servers-session = JMAP サーバーのセッションを読み取れませんでした。

sync-jmap-the-jmap-servers-session-isnt-json = JMAP サーバーのセッションが、Picacho が読み取れる JSON ではありません。

sync-jmap-the-jmap-server-redirected-too-many = JMAP サーバーがリダイレクトを繰り返しすぎました。

sync-jmap-this-jmap-server-doesnt-offer-mail = この JMAP サーバーはメールを提供していません。

sync-jmap-this-jmap-account-has-no-mail = この JMAP アカウントにはメールがありません。

sync-jmap-this-shared-mail-account-is-no = この共有メールアカウントは共有されなくなりました。

sync-jmap-the-jmap-session-has-no = JMAP セッションに { $key } がありません。

sync-jmap-the-jmap-sessions-isnt-an-address = JMAP セッションの { $key } がアドレスではありません。

sync-jmap-the-jmap-servers-doesnt-use-https = JMAP サーバーの { $key } が https:// を使っていません。

sync-jmap-this-jmap-server-takes-only-method = この JMAP サーバーが一度に受け付けるメソッド呼び出しは { $max_calls } 個までです。

sync-jmap-this-request-is-larger-than-the = このリクエストは JMAP サーバーが受け付けるサイズ（最大 { $max_request } バイト）を超えています。

sync-jmap-the-jmap-server-no-longer-accepts = JMAP サーバーがサインインを受け付けなくなりました。

sync-jmap-couldnt-read-the-jmap-servers-reply = JMAP サーバーの応答を読み取れませんでした。

sync-jmap-the-jmap-servers-reply-isnt-json = JMAP サーバーの応答が JSON ではありません。

sync-jmap-the-jmap-servers-reply-has-no = JMAP サーバーの応答にメソッドの応答がありません。

sync-jmap-the-jmap-server-didnt-answer = JMAP サーバーが { $name } に応答しませんでした。

sync-jmap-the-jmap-servers-mailboxes-arent-in = JMAP サーバーのメールボックスが、Picacho が読み取れる形式ではありません。

sync-jmap-this-server-takes-folder-names-of = このサーバーのフォルダー名は最大 { $max_size_mailbox_name } バイトです。

sync-jmap-this-server-makes-new-folders-only = このサーバーでは、新しいフォルダーはほかのフォルダーの中にのみ作成できます。

sync-jmap-you-may-not-make-folders-inside = 「{ $name }」の中にフォルダーを作成することはできません。

sync-jmap-this-server-takes-folders-only-deep = このサーバーでは、フォルダーは { $most } 階層までしか作成できません。

sync-jmap-the-server-didnt-make-the-folder = サーバーはフォルダーを作成しませんでした: { $error }

sync-jmap-the-server-didnt-say-which-folder = サーバーは作成したフォルダーを示しませんでした。

sync-jmap-you-may-not-the-folder = { $what ->
        [rename] フォルダー「{ $name }」の名前を変更することはできません。
        [move] フォルダー「{ $name }」を移動することはできません。
       *[subscribe] フォルダー「{ $name }」を購読することはできません。
    }

sync-jmap-the-server-didnt-the-folder = { $what ->
        [rename] サーバーはフォルダーの名前を変更しませんでした: { $error }
        [move] サーバーはフォルダーを移動しませんでした: { $error }
       *[subscribe] サーバーはフォルダーを購読しませんでした: { $error }
    }

sync-jmap-you-may-not-delete-the-folder = フォルダー「{ $name }」を削除することはできません。

sync-jmap-the-folder-still-has-mail-in = フォルダーにまだメールがあります。先にメールを移動または削除してください。

sync-jmap-the-folder-has-folders-inside-it = フォルダーの中にフォルダーがあります。先にそれらを削除してください。

sync-jmap-the-server-didnt-delete-the-folder = サーバーはフォルダーを削除しませんでした: { $error }

sync-jmap-the-jmap-server-didnt-answer-the = JMAP サーバーがクエリに応答しませんでした。

sync-jmap-the-jmap-servers-messages-arent-in = JMAP サーバーのメッセージが、Picacho が読み取れる形式ではありません。

sync-jmap-you-may-not-put-messages-in = フォルダー「{ $name }」にメッセージを入れることはできません。

sync-jmap-the-server-didnt-change = サーバーは { $count } 件のメッセージを変更しませんでした: { $reasons }

sync-jmap-the-server-didnt-delete = サーバーは { $count } 件のメッセージを削除しませんでした: { $reasons }

sync-jmap-message-no-longer-exists-on-the = メッセージはもうサーバー上にありません

sync-jmap-message-exceeds-the-download-limit = メッセージがダウンロードの上限を超えています。

sync-jmap-jmap-download-failed = JMAP のダウンロードに失敗しました

sync-jmap-the-jmap-download-address-isnt-an = JMAP のダウンロードアドレスがアドレスではありません。

sync-jmap-the-jmap-server-redirected-the-download = JMAP サーバーがリダイレクト先を示さずにダウンロードをリダイレクトしました。

sync-jmap-the-jmap-server-redirected-the-download-2 = JMAP サーバーがダウンロードを https:// ではないアドレスにリダイレクトしました。

sync-jmap-the-jmap-server-redirected-the-download-3 = JMAP サーバーがダウンロードのリダイレクトを繰り返しすぎました。

sync-jmap-the-message-is-larger-than-the = メッセージがサーバーの受け付けるサイズを超えています。

sync-jmap-couldnt-read-the-jmap-servers-answer = アップロードに対する JMAP サーバーの応答を読み取れませんでした。

sync-jmap-the-jmap-uploads-reply-isnt-json = JMAP のアップロードの応答が JSON ではありません。

sync-jmap-the-jmap-server-didnt-say-where = JMAP サーバーはアップロード先を示しませんでした。

sync-jmap-this-server-keeps-a-message-in = このサーバーでは、1 つのメッセージを入れられるフォルダーは { $most } 個までです。

sync-jmap-the-attachments-are-larger-than-this = 添付ファイルがこのサーバーで送信できるサイズ（最大 { $megabytes } MB）を超えています。

sync-jmap-this-jmap-server-doesnt-send-mail = この JMAP サーバーはメールを送信しません。

sync-jmap-the-jmap-servers-identities-arent-in = JMAP サーバーの ID が、Picacho が読み取れる形式ではありません。

sync-jmap-this-jmap-server-cant-promise-this = この JMAP サーバーは、このメッセージが経路全体で暗号化されることを保証できない（REQUIRETLS に対応していない）ため、送信しませんでした。それでも送信するには、「転送中の暗号化を必須にする」（設定 → 送信）をオフにしてください。

sync-jmap-this-jmap-server-cant-hold-a = この JMAP サーバーは、送信前にそれほど長くメッセージを保留できません。

sync-jmap-the-time-to-send-is-out = 送信日時が範囲外です。

sync-jmap-the-account-has-neither-a-drafts = アカウントには、送信元となる下書きフォルダーも送信済みフォルダーもありません。

sync-jmap-the-jmap-server-didnt-answer-the-2 = JMAP サーバーが送信に応答しませんでした。

sync-jmap-the-server-didnt-send-the-message = サーバーはメッセージを送信しませんでした。

sync-jmap-the-server-didnt-send-the-message-2 = サーバーはメッセージを送信しませんでした: { $error }

sync-jmap-the-server-didnt-say-whether-it = サーバーはメッセージを送信したかどうかを示しませんでした。

sync-jmap-the-server-kept-its-record-of = サーバーは送信の記録を保持しました: { $error }

sync-jmap-the-server-couldnt-take-the-message = サーバーはメッセージを取り消せませんでした: { $error }

sync-jmap-the-server-didnt-change-the-sending = サーバーは送信アドレスを変更しませんでした: { $error }

sync-jmap-the-server-doesnt-let-this-account = サーバーはこのアカウントが { $email } として送信することを許可していません。

sync-jmap-the-server-didnt-add-the-sending = サーバーは送信アドレスを追加しませんでした: { $error }

sync-jmap-the-server-didnt-say-which-sending = サーバーは追加した送信アドレスを示しませんでした。

sync-jmap-the-server-didnt-remove-the-sending = サーバーは送信アドレスを削除しませんでした: { $error }

sync-jmap-the-jmap-servers-reading-of-the = JMAP サーバーによるメッセージの解析結果が、Picacho が読み取れる形式ではありません。

sync-jmap-the-server-didnt-take-the-data = サーバーはデータを受け付けませんでした: { $error }

sync-jmap-the-server-didnt-say-where-it = サーバーはデータの保存先を示しませんでした。

sync-jmap-the-servers-data-isnt-base64 = サーバーのデータが base64 ではありません。

sync-jmap-the-servers-data-doesnt-match-its = サーバーのデータがダイジェストと一致しません。途中で改ざんされています。

sync-jmap-this-jmap-server-cant-send-read = この JMAP サーバーは開封確認を送信できません。

sync-jmap-the-server-didnt-send-the-read = サーバーは開封確認を送信しませんでした: { $error }

sync-jmap-the-jmap-servers-away-reply-isnt = JMAP サーバーの不在時の返信が、Picacho が読み取れる形式ではありません。

sync-jmap-this-jmap-server-doesnt-offer-an = この JMAP サーバーは不在時の自動返信を提供していません。

sync-jmap-the-server-didnt-save-the-away = サーバーは不在時の返信を保存しませんでした: { $error }

sync-jmap-this-jmap-server-doesnt-push-changes = この JMAP サーバーは変更をプッシュしません。

sync-jmap-the-jmap-event-stream-answered = JMAP のイベントストリームの応答: { $status }。

sync-jmap-the-jmap-event-stream-sent-more = JMAP のイベントストリームが、1 つのイベントの上限を超えるデータを送信しました。

sync-jmap-this-jmap-server-doesnt-offer-server = この JMAP サーバーはサーバーフィルター（JMAP for Sieve Scripts）を提供していません。

sync-jmap-the-jmap-servers-filter-scripts-arent = JMAP サーバーのフィルタースクリプトが、Picacho が読み取れる形式ではありません。

sync-jmap-these-filters-are-larger-than-the = これらのフィルターはサーバーが保持できるサイズ（最大 { $most } バイト）を超えています。いくつかのルールを削除してください。

sync-jmap-this-server-takes-filter-names-of = このサーバーのフィルター名は最大 { $most } バイトです。

sync-jmap-the-filter-server-rejected-the-filters = フィルターサーバーがフィルターを拒否しました: { $error }

sync-jmap-the-server-keeps-at-most-filter = サーバーが保持できるフィルタースクリプトは { $most } 個までで、すでにその数に達しています。先に 1 つ削除してください。

sync-jmap-the-server-didnt-save-the-filters = サーバーはフィルターを保存しませんでした: { $error }

sync-jmap-the-server-didnt-take-the-message = サーバーはメッセージを受け付けませんでした: { $error }

sync-jmap-the-server-didnt-say-where-the = サーバーはメッセージの送信先を示しませんでした。

sync-jmap-the-jmap-server-didnt-answer-2 = JMAP サーバーが { $method } に応答しませんでした。

sync-jmap-another-server = 別のサーバー

sync-jmap-couldnt-reach-the-jmap-server = JMAP サーバーに接続できませんでした: { $error }

sync-jmap-the-server-didnt-copy-message = サーバーはメッセージ { $id } をコピーしませんでした: { $error }

sync-jmap-the-jmap-event-stream-went-silent = JMAP のイベントストリームが応答しなくなりました。

sync-jmap-the-jmap-server-is-limiting-requests = JMAP サーバーがリクエストを制限しています（{ $status }）。バックグラウンド同期はしばらく待機します。

sync-jmap-the-jmap-server-refused-the-request = JMAP サーバーがリクエストを拒否しました

sync-jmap-the-jmap-server-refused-method = JMAP サーバーが { $method } を拒否しました

sync-jmap-this-account-is-shared-with-you = このアカウントは読み取り専用で共有されているため、変更できません（{ $method }）。

sync-jmap-the-jmap-server-cant-say-what = JMAP サーバーは変更内容を示せない（{ $method }）ため、すべてを再読み込みします。

sync-jscal-this-jmap-server-has-no-calendars = この JMAP サーバーにはカレンダーがありません。

sync-jscal-this-jmap-server-doesnt-keep-those = この JMAP サーバーはそれらを保持しません。

sync-jscal-only-calendars-and-address-books-are = この方法で共有できるのはカレンダー、タスクリスト、アドレス帳だけです。

sync-jscal-the-server-didnt-share-it = サーバーは共有しませんでした: { $error }

sync-jscal-this-jmap-server-has-no-directory = この JMAP サーバーには人のディレクトリがありません。

sync-jscal-this-jmap-server-doesnt-share = この JMAP サーバーはカレンダー、タスクリスト、アドレス帳を共有しません。ユーザーのディレクトリがないためです。

sync-jscal-not-an-id-the-server-gave = それはこのサーバーが発行した ID ではありません。

sync-jscal-address-books-have-no-free-busy = アドレス帳は読み取り、または読み取りと書き込みで共有します。予定の有無はカレンダー用です。

sync-jscal-the-server-no-longer-has-it = サーバーにはもうありません。カレンダーまたはアドレス帳を再読み込みしてください。

sync-jscal-its-yours-already = すでに自分のものです。ほかの人と共有してください。

sync-jscal-the-server-didnt-change-the-event = サーバーは予定を変更しませんでした: { $error }

sync-jscal-the-server-didnt-add-the-event = サーバーは予定を追加しませんでした: { $error }

sync-jscal-the-server-didnt-say-which-event = サーバーは追加した予定を示しませんでした。

sync-jscal-the-server-didnt-remove-the-event = サーバーは予定を削除しませんでした。

sync-jscal-the-server-didnt-make-the-calendar = サーバーはカレンダーを作成しませんでした: { $error }

sync-jscal-no-calendar-id = カレンダー ID がありません。

sync-jscal-this-jmap-server-has-no-contacts = この JMAP サーバーには連絡先がありません。

sync-jscal-the-server-didnt-change-the-contact = サーバーは連絡先を変更しませんでした: { $error }

sync-jscal-no-address-book-on-the-server = サーバー上に新しい連絡先を追加できるアドレス帳がありません。

sync-jscal-the-server-didnt-add-the-contact = サーバーは連絡先を追加しませんでした: { $error }

sync-jscal-no-contact-id = 連絡先 ID がありません。

sync-jscal-this-contact-isnt-on-the-jmap = この連絡先は JMAP サーバー上にありません。

sync-jscal-the-server-didnt-remove-the-contact = サーバーは連絡先を削除しませんでした。

sync-jscal-the-server-didnt-make-the-address = サーバーはアドレス帳を作成しませんでした: { $error }

sync-jscal-no-address-book-id = アドレス帳 ID がありません。

sync-jscal-your-calendar-server-cant-say-when = カレンダーサーバーはほかの人の空き時間を示せません。

sync-jscal-the-server-didnt-rename-the-calendar = サーバーはカレンダーの名前を変更しませんでした: { $error }

sync-jscal-the-server-didnt-delete-the-calendar = サーバーはカレンダーを削除しませんでした: { $error }

sync-jscal-the-server-didnt-rename-the-address = サーバーはアドレス帳の名前を変更しませんでした: { $error }

sync-jscal-the-server-didnt-delete-the-address = サーバーはアドレス帳を削除しませんでした: { $error }

sync-jscal-this-jmap-server-doesnt-offer-calendars = この JMAP サーバーはカレンダーを提供していません。

sync-jscal-this-jmap-server-doesnt-offer-contacts = この JMAP サーバーは連絡先を提供していません。

sync-jscal-someone = 誰か

sync-jscal-a-calendar = カレンダー

sync-jscal-stopped-sharing-with-you = { $who } が { $name } の共有を停止しました。

sync-jscal-shared-with-you = { $who } が { $name } を共有しました。

sync-jscal-changed-what-you-may-do-with = { $who } が { $name } に対するあなたの権限を変更しました。

sync-jscal-an-event = 予定

sync-jscal-added = { $who } が { $title } を追加しました。

sync-jscal-removed = { $who } が { $title } を削除しました。

sync-jscal-changed = { $who } が { $title } を変更しました。

sync-jscal-refused = 拒否

sync-jscal-this-jmap-server-has-no-tasks = この JMAP サーバーにはタスクがありません。

sync-jscal-the-server-didnt-make-the-task-list = サーバーはタスクリストを作成しませんでした: { $error }
sync-jscal-the-server-didnt-rename-the-task-list = サーバーはタスクリストの名前を変更しませんでした: { $error }
sync-jscal-the-server-didnt-delete-the-task-list = サーバーはタスクリストを削除しませんでした: { $error }

sync-jscal-no-task-list-id = タスクリスト ID がありません。

sync-jscal-the-server-didnt-change-the-task = サーバーはタスクを変更しませんでした: { $error }

sync-jscal-the-server-didnt-add-the-task = サーバーはタスクを追加しませんでした: { $error }

sync-jscal-the-server-didnt-say-which-task = サーバーは追加したタスクを示しませんでした。

sync-jscal-the-server-didnt-remove-the-task = サーバーはタスクを削除しませんでした。

sync-jscal-you-may-not-make-task-lists = このアカウントではタスクリストを作成できません。

sync-jscal-a-task = タスク

sync-keys-the-key-found-is-too-large = 見つかった鍵が大きすぎます。

sync-keys-keys-openpgp-org-couldnt-be-reached = keys.openpgp.org に接続できませんでした。

sync-keys-keys-openpgp-org-answered = keys.openpgp.org の応答: { $status }。

sync-keys-enter-a-keyserver-address = 鍵サーバーのアドレスを入力してください。

sync-keys-that-isnt-a-valid-keyserver-address = 有効な鍵サーバーのアドレスではありません。

sync-keys-keyservers-must-use-https-or-hkps = 鍵サーバーは HTTPS（または hkps://）を使う必要があります。

sync-keys-keyserver-address-has-no-host = 鍵サーバーのアドレスにホストがありません。

sync-keys-couldnt-be-reached = { $host } に接続できませんでした。

sync-keys-answered = { $host } の応答: { $status }。

sync-keys-no-email-addresses-on-your-keys = 鍵のメールアドレスを WKD 用にエクスポートできませんでした。

sync-keys-keys-openpgp-org-answered-2 = keys.openpgp.org の応答: { $status }: { $why }

sync-keys-keys-openpgp-org-didnt-answer-as = keys.openpgp.org から想定どおりの応答がありませんでした。

sync-keys-keys-openpgp-org-couldnt-send-the = keys.openpgp.org が確認メールを送信できませんでした（{ $status }）。

sync-keys-a-whole-fingerprint-is-needed-to = 鍵を検索するには、フィンガープリント全体が必要です。

sync-keys-the-addresss-own-domain-wkd = アドレス自身のドメイン（WKD）

sync-keys-the-addresss-domains-dnssec-signed-dns = アドレスのドメインの DNSSEC 署名付き DNS（OPENPGPKEY）

sync-keys-the-addresss-domains-dns-openpgpkey-unverified = アドレスのドメインの DNS（OPENPGPKEY、未検証）

sync-keys-it-refused-the-key = 鍵を拒否しました

sync-mime-end-to-end-encryption = エンドツーエンド暗号化

sync-mime-encrypted-but-not-decrypted-here = 暗号化されていますが、ここでは復号されていません

sync-mime-standard-encryption-tls = 標準の暗号化（TLS）

sync-mime-not-encrypted-in-transit = 転送中に暗号化されていません

sync-mime-not-recorded = 記録なし

sync-mime-attachment-deleted-note = 添付ファイル「{ $name }」（{ $size }、{ $kind }）は { $date } にこのメッセージから削除されました。

sync-mime-attachment-detached-note = 添付ファイル「{ $name }」（{ $size }、{ $kind }）は { $date } にこのメッセージから取り出され、次の場所に保存されました: { $path }

sync-mime-choose-attachments-to-remove = 削除する添付ファイルを選んでください。

sync-mime-the-attachment-is-no-longer-in = その添付ファイルはもうこのメッセージにありません。メッセージを開き直してください。

sync-mime-only-attachments-can-be-removed = メッセージから削除できるのは添付ファイルだけで、本文は削除できません。

sync-mime-the-message-couldnt-be-rewritten = 添付ファイルなしでメッセージを書き直せなかったため、元のままにしました。

sync-mime-still-holds-files = { $name } には { $files } も入っています。それらも削除するか、このファイルを残してください。

sync-mime-formatted-version-differs = { $name } の内容がテキスト版と書式付き版で異なるため、削除できません。

sync-mime-line-endings-cant-be-kept = 削除するとこのメッセージの別のファイルが変わってしまうため、何も削除していません。

sync-mime-saved-file-is-incomplete = 保存したファイルには欠ける内容があるため、このファイルはメッセージに残ります。保存や削除は個別にできます。

sync-models-couldnt-reach-the-model-download = モデルのダウンロード元に接続できませんでした

sync-models-the-model-download-answered = モデルのダウンロード元の応答: { $status }

sync-models-the-model-download-is-larger-than = モデルのダウンロードが想定より大きくなっています

sync-models-the-model-download-was-interrupted = モデルのダウンロードが中断されました

sync-msg-this-msg-file-couldnt-be-read = この .msg ファイルを読み取れませんでした。

sync-msg-this-msg-file-is-too-large = この .msg ファイルは大きすぎて開けません。

sync-msg-embedded-msg-files-are-nested-too = 埋め込まれた .msg ファイルの入れ子が深すぎます。

sync-msg-unexpected-end-of-msg-file = .msg ファイルが途中で終わっています

sync-msg-not-a-valid-outlook-msg-file = 有効な Outlook の .msg ファイルではありません（OLE2 ヘッダーがありません）。

sync-msg-unsupported-msg-sector-size = 対応していない .msg のセクターサイズです。

sync-msg-unsupported-msg-mini-sector-size = 対応していない .msg のミニセクターサイズです。

sync-msg-empty-msg-directory = .msg のディレクトリが空です。

sync-msg-missing-msg-stream = .msg のストリームがありません

sync-msg-this-msg-file-is-larger-than = この .msg ファイルは示されているサイズより大きくなっています。

sync-msg-sector-overflow = セクターのオーバーフロー

sync-msg-truncated-msg-sector = .msg のセクターが途切れています

sync-msg-mini-sector-overflow = ミニセクターのオーバーフロー

sync-msg-an-embedded-message-in-this-msg = この .msg ファイル内の埋め込みメッセージが自身を参照しています。

sync-msg-truncated-compressed-rtf = 圧縮 RTF が途切れています

sync-msg-compressed-rtf-too-large = 圧縮 RTF が大きすぎます

sync-msg-unsupported-compressed-rtf-magic = 対応していない圧縮 RTF のマジックナンバーです

sync-mta-sts-the-policy-gives-twice = ポリシーに { $key } が 2 回指定されています

sync-mta-sts-unknown-policy-mode = 不明なポリシーモード { $mode }

sync-mta-sts-max-age-isnt-a-number = max_age が数値ではありません

sync-mta-sts-not-an-stsv1-policy = STSv1 ポリシーではありません

sync-mta-sts-the-policy-has-no-mode = ポリシーにモードがありません

sync-mta-sts-the-policy-names-no-mail-servers = ポリシーにメールサーバーが指定されていません

sync-mta-sts-the-policy-has-no-max-age = ポリシーに max_age がありません

sync-mta-sts-the-policys-max-age-is-too = ポリシーの max_age が大きすぎます

sync-mta-sts-isnt-a-domain-name-that-can = { $domain } はポリシーを公開できるドメイン名ではありません

sync-mta-sts-couldnt-fetch = { $url } を取得できませんでした

sync-mta-sts-answered = { $url } の応答: { $status }

sync-mta-sts-isnt-plain-text = { $url } はプレーンテキストではありません

sync-mta-sts-couldnt-read = { $url } を読み取れませんでした

sync-mta-sts-is-too-large = { $url } が大きすぎます

sync-mta-sts-isnt-a-domain-name = { $domain } はドメイン名ではありません

sync-oauth-the-servers-sign-in-keys-jwks = サーバーのサインイン用の鍵（jwks_uri）が https で提供されていません。

sync-oauth-the-servers-sign-in-doesnt-support = サーバーのサインインが、Picacho に必要な S256 の PKCE に対応していません。

sync-oauth-the-servers-sign-in-settings-have = サーバーのサインイン設定に https の認可エンドポイントがありません。

sync-oauth-the-servers-sign-in-settings-have-2 = サーバーのサインイン設定に https のトークンエンドポイントがありません。

sync-oauth-doesnt-offer-browser-sign-in-for = { $host } はメールアプリ向けのブラウザーサインインを提供していません{ $detail }。代わりにパスワードまたは API トークンを使ってください。

sync-oauth-the-sign-in-services-address-isnt = サインインサービスのアドレスが無効です。

sync-oauth-the-sign-in-services-address-must = サインインサービスのアドレスは https:// で始める必要があります。

sync-oauth-its-sign-in-settings-are-for = サインイン設定は { $issuer } ではなく { $named } 用です

sync-oauth-isnt-a-sign-in-service-picacho = { $issuer } は Picacho が使用できるサインインサービスではありません{ $detail }。組織にアドレスを確認してください。

sync-oauth-its-sign-in-settings-name-no = サインイン設定に発行者が指定されていません

sync-oauth-its-sign-in-settings-are-for-2 = サインイン設定は { $origin } ではなく { $issuer } 用です

sync-oauth-the-server-registered-picacho-without-a = サーバーがクライアント ID なしで Picacho を登録しました。

sync-oauth-couldnt-reach-the-server-to-register = サインイン用に Picacho を登録するためにサーバーに接続できませんでした。

sync-oauth-the-server-didnt-register-picacho-for = サーバーはブラウザーサインイン用に Picacho を登録しませんでした。

sync-oauth-tokens-are-only-given-up-over = トークンは https でのみ引き渡されます。

sync-oauth-unexpected-profile-picture-address = 予期しないプロフィール画像のアドレス

sync-oauth-could-not-open-the-system-browser = システムのブラウザーを開けませんでした

sync-oauth-sign-in-cancelled = サインインをキャンセルしました。

sync-oauth-sign-in-timed-out-please-try = サインインがタイムアウトしました。もう一度お試しください。

sync-oauth-the-sign-in-answered-for-another = サインインが別のサーバー（{ $given }）から応答したため、サインインしませんでした。

sync-oauth-the-sign-ins-id-token-couldnt = サインインの ID トークンを読み取れませんでした。

sync-oauth-the-sign-ins-id-token-came = サインインの ID トークンは別のサーバー（{ $issuer }）から発行されました。

sync-oauth-the-sign-ins-id-token-was = サインインの ID トークンは別のアプリに発行されました。

sync-oauth-the-sign-ins-id-token-doesnt = サインインの ID トークンに、どのアプリに発行されたかが示されていません。

sync-oauth-the-sign-ins-id-token-has = サインインの ID トークンに有効期限がありません。

sync-oauth-the-sign-ins-id-token-has-2 = サインインの ID トークンの有効期限が切れています。このデバイスの時計を確認してください。

sync-oauth-the-sign-ins-id-token-doesnt-2 = サインインの ID トークンはこのサインインのものではありません。

sync-oauth-the-sign-ins-id-token-names = サインインの ID トークンにアカウントが指定されていません。

sync-oauth-only-google-accounts-are-asked-for = この方法で追加のアクセス許可を求めるのは、Google アカウントと Microsoft Graph を使う Outlook アカウントだけです。

sync-oauth-doesnt-let-mail-apps-sign-in = { $host } は、事前に登録していないメールアプリのブラウザーでのサインインを許可していません。代わりにパスワードまたは API トークンを使ってください。

sync-oauth-your-organizations-sign-in-doesnt-let = 組織のサインインでは、メールアプリが自身を登録することはできません。管理者に Picacho 用のクライアント ID（リダイレクト先が http://127.0.0.1 のパブリッククライアント）を依頼し、サーバーの設定に入力してください。

sync-oauth-the-sign-in-didnt-allow-everything = サインインで Picacho が求めたすべての権限が許可されませんでした（{ $scopes } が許可されていません）。もう一度サインインして許可してください。

sync-oauth-could-not-reach-pinal-accounts-check = Pinal Accounts に接続できませんでした。接続を確認してください。

sync-oauth-pinal-accounts-is-not-answering-sign = Pinal Accounts がサインインのリクエストに応答していません。

sync-oauth-pinal-accounts-is-misconfigured = Pinal Accounts の設定が正しくありません

sync-oauth-pinal-accounts-returned-an-unexpected-sign = Pinal Accounts が予期しないサインインのアドレスを返しました。

sync-oauth-pinal-accounts-answered-for-another-account = Pinal Accounts が別のアカウントについて応答しました。

sync-oauth-has-no-pinal-mail-address-pinal = { $account } には Pinal Mail のアドレスがありません。Pinal Mail は @{ $domain } のアドレスで作成したアカウント用です。

sync-oauth-pinal-did-not-let-picacho-stay = Pinal が Picacho のサインイン状態の維持を許可しませんでした。もう一度お試しください。

sync-oauth-sign-in-failed-at-the-token = トークンの段階でサインインに失敗しました（{ $status }: { $code }{ $aadsts }）。もう一度お試しください。

sync-oauth-provider-did-not-return-an-access = プロバイダーがアクセストークンを返しませんでした

sync-oauth-the-sign-in-issued-a-token = { $kind ->
        [untyped] サインインで種類のないトークンが発行されましたが、Picacho はこれを使用できません。ベアラートークンが必要です。
       *[other] サインインで { $kind } トークンが発行されましたが、Picacho はこれを使用できません。ベアラートークンが必要です。
    }

sync-oauth-your-sign-in-expired-reconnect-the = サインインの有効期限が切れました。アカウントを再接続してください。

sync-oauth-no-issuer = 発行者なし

sync-oauth-sign-in-was-cancelled = サインインはキャンセルされました。

sync-oauth-sign-in-was-declined = サインインが拒否されました: { $error }

sync-oauth-sign-in-complete-you-can-return = サインインしました。Picacho に戻ってください。

sync-oauth-sign-in-could-not-be-completed = サインインに失敗しました。Picacho に戻って、もう一度お試しください。

sync-oauth-none-named = 指定なし

sync-oauth-this-pinal-account = この Pinal アカウント

sync-pop-incomplete-or-oversized-pop3-status = POP3 のステータスが不完全か、大きすぎます

sync-pop-invalid-pop3-status = POP3 のステータスが無効です

sync-pop-invalid-pop3-message-number = POP3 のメッセージ番号が無効です

sync-pop-invalid-pop3-command = POP3 のコマンドが無効です

sync-pop-the-server-refused-the-token = サーバーがトークンを拒否しました（{ $reason }）

sync-pop-invalid-pop3-sign-in-reply = POP3 のサインインの応答が無効です

sync-pop-pop3-connection-closed-unexpectedly = POP3 の接続が予期せず閉じられました

sync-pop-incomplete-pop3-response-line = POP3 の応答行が不完全です

sync-pop-pop3-response-exceeds-the-download-limit = POP3 の応答がダウンロードの上限を超えています

sync-pop-invalid-pop3-stat-reply = POP3 の STAT の応答が無効です

sync-pop-invalid-pop3-uidl-encoding = POP3 の UIDL のエンコードが無効です

sync-pop-invalid-pop3-uidl = POP3 の UIDL が無効です

sync-pop-invalid-pop3-uidl-entry = POP3 の UIDL のエントリが無効です

sync-pop-invalid-pop3-uidl-identity = POP3 の UIDL の識別子が無効です

sync-pop-duplicate-pop3-uidl-identity-or-message = POP3 の UIDL の識別子またはメッセージ番号が重複しています

sync-pop-doesnt-offer-encryption-stls-on-port = { $host } はポート { $port } で暗号化（STLS）を提供していないため、Picacho はサインインしません。最初から TLS を使うポート 995 を使ってください。

sync-pop-the-pop3-server-refused-to-start = POP3 サーバーが暗号化（STLS）の開始を拒否しました。パスワードは送信していません

sync-pop-unexpected-data-from-the-pop3-server = 暗号化の開始前に POP3 サーバーから予期しないデータがありました

sync-pop-pop3-tls-handshake-failed = POP3 の TLS ハンドシェイクに失敗しました: { $error }

sync-pop-doesnt-take-sign-in-tokens-sasl = { $host } はサインイントークン（SASL OAUTHBEARER または XOAUTH2）を受け付けません。組織の POP3 サーバーがシングルサインオンに対応しているか確認してください。

sync-pop-doesnt-offer-kerberos-sign-in-sasl = { $host } は Kerberos サインイン（SASL GSSAPI）を提供していません。パスワードを使うには、このアカウントの Kerberos をオフにしてください。

sync-pop-offers-no-sign-in-method-picacho = { $host } は Picacho が対応しているサインイン方法を提供していません。

sync-pop-cant-take-a-sign-in-name = { $host } は ASCII 以外の文字を含むサインイン名やパスワードを受け付けられません（POP3 UTF8 USER）。

sync-pop-the-pop3-mailbox-is-in-use = POP3 メールボックスは別のセッションで使用中です

sync-pop-the-pop3-server-limits-how-often-this = POP3 サーバーがこのアカウントのサインインの頻度を制限しています

sync-pop-the-pop3-server-has-a-temporary = POP3 サーバーで一時的な問題が発生しています

sync-pop-the-pop3-server-has-a-lasting = POP3 サーバーで継続的な問題が発生しています

sync-pop-the-pop3-server-cant-handle-utf-8 = POP3 サーバーはここで UTF-8 を扱えません

sync-pop-pop3-server-rejected-the-request = POP3 サーバーがリクエストを拒否しました

sync-proton-proton-ended-this-session-sign-in = Proton がこのセッションを終了しました。このアカウントを引き続き使うには、もう一度サインインしてください。

sync-proton-this-build-has-no-pass-registration = この Picacho は Proton Pass の登録（PICACHO_PROTON_PASS_APP_TOKEN）なしでビルドされています。

sync-proton-proton-wants-to-check-that-its = Proton が本人確認を求めていますが、確認に通りませんでした。もう一度試すと確認が表示されます。

sync-proton-proton-didnt-accept-this-app-proton = Proton がこのアプリを受け付けませんでした（{ $message }）。このアカウントでは Proton Mail Bridge は引き続き使えます。

sync-proton-proton-refused-this-sign-in-start = Proton が{ $step }でこのサインインを拒否しました（{ $error }）。パスワードから始め直してください。

sync-proton-protons-check-was-closed-before-it = Proton の確認が完了する前に閉じられました。もう一度試すには、もう一度サインインしてください。

sync-proton-proton-wants-to-check-that-its-2 = Proton が本人確認を求めていますが、それには Microsoft Edge WebView2 が必要です。go.microsoft.com/fwlink/p/?LinkId=2124703 からインストールして、もう一度サインインしてください。

sync-proton-couldnt-find-picacho-to-show-protons = Proton の確認を表示するための Picacho が見つかりませんでした

sync-proton-couldnt-open-a-window-for-protons = Proton の確認用のウィンドウを開けませんでした

sync-proton-sign-in-cancelled = サインインをキャンセルしました。

sync-proton-proton-wants-to-check-that-its-3 = Proton が本人確認を求めていますが、ここでは確認画面を表示できませんでした。Proton Mail Bridge を使うか、account.proton.me で一度サインインしてから、もう一度お試しください。

sync-proton-proton-still-asks-to-check-that = { $checks } 回試行しても、Proton が引き続き本人確認を求めています。しばらく待ってから、もう一度サインインしてください。

sync-proton-proton-didnt-accept-this-email-address = Proton がこのメールアドレスとパスワードを受け付けませんでした。

sync-proton-protons-sign-in-couldnt-be-verified = Proton のサインインを検証できませんでした（{ $why }）。何も送信していません。もう一度お試しください。

sync-proton-couldnt-sign-in-to-proton = Proton にサインインできませんでした

sync-proton-enter-the-code-from-your-authenticator = 認証アプリのコードを入力してください。

sync-proton-proton-didnt-accept-that-code-enter = Proton がそのコードを受け付けませんでした。認証アプリに表示されている現在のコードを入力してください。

sync-proton-proton-didnt-accept-that-security-key = Proton がそのセキュリティキーまたはパスキーを受け付けませんでした。このアカウントに登録されているものを使ってください。

sync-proton-enter-the-mailbox-password = メールボックスのパスワードを入力してください。

sync-proton-sign-in-to-proton-again = もう一度 Proton にサインインしてください。

sync-proton-this-accounts-keys-changed-at-proton = このアカウントの鍵が Proton で変更されました（パスワードを変更しましたか？）。もう一度サインインしてください。

sync-proton-this-message-is-no-longer-at = このメッセージはもう Proton にありません。

sync-proton-the-keys-of-the-address-this = このメッセージの宛先アドレスの鍵がロックされているか、なくなっています。

sync-proton-that-attachment-is-no-longer-at = その添付ファイルはもう Proton にありません。

sync-proton-proton-sent-an-attachment-key-that = Proton から読み取れない添付ファイルの鍵が送信されました。

sync-proton-that-folder-no-longer-exists-at = そのフォルダーはもう Proton にありません。

sync-proton-this-proton-account-has-no-address = この Proton アカウントには送信元のアドレスがありません。

sync-proton-the-message-couldnt-be-read-to = Proton に保存するためにメッセージを読み取れませんでした。

sync-proton-proton-didnt-say-whether-it-kept = Proton はメッセージを保持したかどうかを示しませんでした。

sync-proton-isnt-one-of-this-proton-accounts = { $from } はこの Proton アカウントのアドレスではありません。

sync-proton-couldnt-reach-proton = Proton に接続できませんでした: { $why }

sync-proton-proton-said-http-code = Proton が{ $step }でこのサインインを拒否しました。Proton からのメッセージ:「{ $message }」（HTTP { $status }、コード { $code }）。パスワードから始め直してください。

sync-proton-http-code = Proton が{ $step }でこのサインインを拒否しました（HTTP { $status }、コード { $code }）。パスワードから始め直してください。

sync-proton-at-the-password = パスワードの段階

sync-proton-at-the-authenticator-code = 認証コードの段階

sync-proton-at-the-security-key = セキュリティキーの段階

sync-proton-that-mailbox-password-didnt-unlock-this = そのメールボックスのパスワードでは、このアカウントの鍵のロックを解除できませんでした。

sync-proton-the-password-signed-in-but-didnt = パスワードでサインインはできましたが、このアカウントの鍵のロックは解除できませんでした。

sync-proton-while-unlocking-the-account = アカウントのロック解除中

sync-proton-this-sign-in-has-ended = このサインインは終了しました。パスワードから始め直してください。

sync-proton-push-this-copy-of-picacho-has-no = この Picacho にはプッシュ用の Firebase プロジェクトがありません。

sync-proton-push-couldnt-make-the-push-device-key = プッシュ用のデバイスキーを作成できませんでした: { $error }

sync-proton-push-couldnt-start-receiving-pushes = プッシュの受信を開始できませんでした: { $error }

sync-public-net-the-address-leads-to-a-local = アドレスはローカルネットワークを指しています。

sync-public-net-the-servers-answer-is-too-large = サーバーの応答が大きすぎます。

sync-sasl-the-server-kept-asking-for-more = サインイン中にサーバーが追加の情報を求め続けました。

sync-sasl-the-connections-channel-binding-isnt-known = 接続のチャネルバインディングが不明です。

sync-sasl-the-servers-kerberos-sign-in-didnt = サーバーの Kerberos サインインがセキュリティレイヤーを提示しませんでした。

sync-sasl-the-servers-kerberos-security-layer-offer = サーバーの Kerberos のセキュリティレイヤーの提示が不正な形式です。

sync-sasl-the-server-requires-a-kerberos-security = サーバーが Picacho の使わない Kerberos のセキュリティレイヤーを必須としています（なしの選択肢を提示していません）。

sync-sasl-the-servers-scram-reply-isnt-text = サーバーの SCRAM の応答がテキストではありません。

sync-sasl-the-server-refused-the-sign-in = サーバーがサインインを拒否しました（{ $error }）。

sync-sasl-the-servers-scram-reply-has-no = サーバーの SCRAM の応答に署名がありません。

sync-sasl-the-servers-scram-signature-isnt-base64 = サーバーの SCRAM の署名が base64 ではありません。

sync-sasl-the-server-couldnt-prove-it-knows = サーバーはパスワードを知っていることを証明できませんでした（SCRAM の署名が一致しません）。サインインしませんでした。

sync-sasl-the-server-sent-an-unexpected-challenge = サーバーが予期しない { $name } チャレンジを送信しました。

sync-sasl-the-server-didnt-prove-it-knows = サーバーはパスワードを知っていることを証明しませんでした（SCRAM の署名なし）。サインインしませんでした。

sync-sasl-the-server-accepted-the-kerberos-sign = サーバーが自身の身元を証明する前に Kerberos サインインを受け付けました。サインインしませんでした。

sync-sasl-the-server-accepted-before-the-sign-in-ended = サーバーが身元を証明しないまま、完了前にサインインを受け付けました。サインインしませんでした。

sync-sasl-kerberos-made-a-malformed-first-token = Kerberos が不正な形式の最初のトークンを作成しました。

sync-sasl-the-servers-scram-challenge-isnt-text = サーバーの SCRAM チャレンジがテキストではありません。

sync-sasl-the-server-refused-the-sign-in-2 = サーバーがサインインを拒否しました（{ $error }）。

sync-sasl-the-server-asked-for-a-scram = サーバーが Picacho の知らない SCRAM 拡張を求めました。

sync-sasl-the-servers-scram-challenge-has-no = サーバーの SCRAM チャレンジに nonce がありません。

sync-sasl-the-servers-scram-nonce-doesnt-extend = サーバーの SCRAM の nonce が Picacho のものを拡張していません。サインインしませんでした。

sync-sasl-the-servers-scram-challenge-has-no-2 = サーバーの SCRAM チャレンジにソルトがありません。

sync-sasl-the-servers-scram-salt-isnt-base64 = サーバーの SCRAM のソルトが base64 ではありません。

sync-sasl-the-servers-scram-challenge-has-no-3 = サーバーの SCRAM チャレンジに反復回数がありません。

sync-sasl-the-servers-scram-iteration-count-isnt = サーバーの SCRAM の反復回数が数値ではありません。

sync-sasl-the-server-asked-for-scram-iterations = サーバーが SCRAM の反復回数として { $iterations } 回を求めました。Picacho が許可するのは { $max_iterations } 回までです。

sync-sasl-the-password-has-a-character-scram = パスワードに SCRAM サインインで使えない文字が含まれています。

sync-sasl-the-servers-sign-in-challenge-isnt = サーバーのサインインのチャレンジが base64 ではありません。

sync-sasl-it-needs = { $status }。必要な権限: { $scope }

sync-sieve-the-server-named-a-filter-script = サーバーが改行を含む名前のフィルタースクリプトを示しました。

sync-sieve-this-server-cant-run-another-script = このサーバーは Picacho のスクリプトから別のスクリプトを実行できません。

sync-sieve-this-server-cant-send-vacation-replies = このサーバーは不在時の返信を送信できません。

sync-sieve-write-the-vacation-replys-message = 不在時の返信のメッセージを入力してください。

sync-sieve-enter-dates-like-2026-12-24 = 日付は 2026-12-24 の形式で入力してください。

sync-sieve-this-server-cant-limit-vacation-replies = このサーバーは不在時の返信を日付で制限できません。

sync-sieve-enter-the-time-zone-like-0100 = タイムゾーンは +0900 の形式で入力してください。

sync-sieve-this-server-cant-send-vacation-replies-2 = このサーバーは 1 日に 1 回より多く不在時の返信を送信できません。

sync-sieve-enter-the-address-the-vacation-reply = 不在時の返信の送信元アドレスを入力してください。

sync-sieve-this-server-cant-keep-copies-of = このサーバーは不在時の返信のコピーを保持できません。

sync-sieve-each-filter-needs-something-to-look = 各フィルターには検索する内容が必要です。

sync-sieve-this-server-cant-match-patterns-in = このサーバーはフィルターでパターンを照合できません。

sync-sieve-this-server-cant-filter-on = このサーバーは { $label } でフィルタリングできません（{ $ext }）。

sync-sieve-enter-a-size-in-kilobytes-such = サイズをキロバイト単位で入力してください（例: 5000）。

sync-sieve-name-the-header-the-filter-looks = フィルターで調べるヘッダーの名前を入力してください。

sync-sieve-this-server-cant-file-mail-into = このサーバーはメールをフォルダーに振り分けられません。

sync-sieve-isnt-a-folder-filters-can-use = 「{ $folder }」はフィルターで使用できるフォルダーではありません。

sync-sieve-this-server-cant-mark-mail-read = このサーバーはフィルターでメールを既読にできません。

sync-sieve-this-server-cant-star-mail-from = このサーバーはフィルターでメールにスターを付けられません。

sync-sieve-enter-the-one-address-mail-is = メールの転送先アドレスを 1 つ入力してください。

sync-sieve-this-server-cant-send-a-copy = このサーバーは、メッセージを残したままコピーを送信することはできません。

sync-sieve-this-server-cant-refuse-mail-from = このサーバーはフィルターでメールを拒否できません。

sync-sieve-this-server-cant-label-mail-from = このサーバーはフィルターでメールにラベルを付けられません。

sync-sieve-the-filter-server-closed-the-connection = フィルターサーバーが接続を閉じました。

sync-sieve-the-filter-servers-reply-is-too = フィルターサーバーの応答が長すぎます。

sync-sieve-the-filter-server-sent-too-much = フィルターサーバーが送信したデータが多すぎます。

sync-sieve-the-filter-server-refused-to = { $what ->
        [start-encryption] フィルターサーバーが暗号化の開始を拒否しました: { $explain }
        [list-scripts] フィルターサーバーがフィルタースクリプトの一覧表示を拒否しました: { $explain }
        [read-filters] フィルターサーバーが Picacho のフィルターの読み込みを拒否しました: { $explain }
        [turn-off] フィルターサーバーがフィルターをオフにすることを拒否しました: { $explain }
        [remove] フィルターサーバーがフィルターの削除を拒否しました: { $explain }
       *[turn-on] フィルターサーバーがフィルターをオンにすることを拒否しました: { $explain }
    }

sync-sieve-offers-no-filter-server-managesieve-on = { $host } はポート { $port } でフィルターサーバー（ManageSieve）を提供していません

sync-sieve-the-filter-server-refused-the-connection = フィルターサーバーが接続を拒否しました: { $text }

sync-sieve-s-filter-server-doesnt-offer-encryption = { $host } のフィルターサーバーは暗号化（STARTTLS）を提供していないため、Picacho はサインインしません。

sync-sieve-unexpected-data-from-the-filter-server = 暗号化の開始前にフィルターサーバーから予期しないデータがありました。

sync-sieve-tls-with-s-filter-server-failed = { $host } のフィルターサーバーとの TLS に失敗しました: { $error }

sync-sieve-the-filter-server-failed-after-starttls = STARTTLS の後にフィルターサーバーでエラーが発生しました: { $text }

sync-sieve-the-filter-server-offers-no-sign = フィルターサーバーは Picacho が対応しているサインイン方法を提供していません。

sync-sieve-the-filter-server-is-busy-try = フィルターサーバーはビジー状態です。後でもう一度お試しください。

sync-sieve-the-filter-server-refused-the-sign = フィルターサーバーがサインインを拒否しました: { $reply }

sync-sieve-the-filter-server-isnt-answering = フィルターサーバーが応答しません: { $explain }

sync-sieve-the-filter-server-sends-this-account = フィルターサーバーがこのアカウントをドメイン外の { $host } に転送しようとしています。Picacho はそこにはサインインしません。

sync-sieve-this-accounts-filters-are-kept-on = このアカウントのフィルターは { $authority } に保存されています。それをフィルターサーバーとして設定してください。

sync-sieve-the-filter-server-didnt-say-what = フィルターサーバーはフィルターでできることを示しませんでした。

sync-sieve-the-filter-server-cant-take-the = フィルターサーバーはフィルターを受け付けられません: { $explain }

sync-sieve-the-filter-server-rejected-the-filters = フィルターサーバーがフィルターを拒否しました: { $explain }

sync-sieve-the-filter-server-refused-to-save = フィルターサーバーがフィルターの保存を拒否しました: { $explain }

sync-sieve-from = 差出人

sync-sieve-to = 宛先

sync-sieve-to-or-cc = 宛先または Cc

sync-sieve-cc = Cc

sync-sieve-bcc = Bcc

sync-sieve-subject = 件名

sync-sieve-mailing-list = メーリングリスト

sync-sieve-text = テキスト

sync-sieve-larger-than-kb = サイズの下限（KB）

sync-sieve-header = ヘッダー

sync-sieve-delivered-to = 配信先

sync-sieve-contains = を含む

sync-sieve-is = と等しい

sync-sieve-matches = に一致する

sync-sieve-matches-the-pattern = のパターンに一致する

sync-sieve-address-book = アドレス帳

sync-sieve-this-server-cant-look-in-lists = このサーバーは、このフィルターでアドレス帳やリストを調べることができません。

sync-sieve-isnt-a-list-filters-can-use = 「{ $list }」はフィルターで使用できるリストではありません。

sync-sieve-this-server-cant-notify = このサーバーはフィルターから通知を送信できません。

sync-sieve-this-server-cant-leave-out-failure-notices = このサーバーでは、フィルターが転送したメールの配信失敗通知をオフにできません。

sync-sieve-enter-the-address-notified = 通知先のアドレスを 1 つ入力してください。

sync-sieve-the-account-has-no-room-for = アカウントにこれ以上フィルターを追加する空きがありません

sync-sieve-the-server-is-busy-try-again = サーバーはビジー状態です。後でもう一度お試しください

sync-sieve-the-script-doesnt-exist = スクリプトがありません

sync-sieve-a-script-by-that-name-already = その名前のスクリプトはすでにあります

sync-sieve-the-script-is-in-use = スクリプトは使用中です

sync-sieve-the-accounts-filters-are-kept-on = アカウントのフィルターは別のサーバー（{ $server }）に保存されています

sync-sieve-the-accounts-filters-are-kept-on-unnamed = アカウントのフィルターは別のサーバー（名前なし）に保存されています

sync-sieve-parse-a-comment-in-the-script-isnt = スクリプト内のコメントが閉じられていません。

sync-sieve-parse-a-string-in-the-script-isnt = スクリプト内の文字列が閉じられていません。

sync-sieve-parse-a-text-string-in-the-script = スクリプト内の text: 文字列が閉じられていません。

sync-sieve-parse-the-script-has-a-character-sieve = スクリプトに Sieve で使わない文字があります: { $character }

sync-sieve-parse-the-script-nests-too-deeply = スクリプトの入れ子が深すぎます。

sync-sieve-parse-line = { $line } 行目

sync-sieve-parse-require-comes-first = 「require」は、どのブロックにも入れずに、ほかのすべてのコマンドより前に置きます。

sync-sieve-parse-require-names-extensions = 「require」には、スクリプトで使う拡張機能の名前を文字列または文字列のリストで指定します。

sync-sieve-parse-this-server-doesnt-have = このサーバーには「{ $extension }」拡張機能がありません。

sync-sieve-parse-comes-only-after-an-if = 「{ $command }」は「if」または「elsif」の直後にのみ置けます。

sync-sieve-parse-needs-a-test-and-a-block = 「{ $command }」が Sieve の書式に従っていません。「if」と「elsif」には条件とブロック、「else」にはブロックのみを指定します。

sync-sieve-parse-takes-no-test = 「{ $command }」は条件を取りません。末尾に「;」がありませんか？

sync-sieve-parse-needs-the-extension = 「{ $command }」を使うには、「require」に「{ $extension }」拡張機能が必要です。

sync-sieve-parse-ihave-names-extensions = 「ihave」には、拡張機能の名前を文字列または文字列のリストで指定します。

sync-sieve-parse-error-takes-a-message = 「error」には、メッセージを1つ指定します。

sync-sieve-parse-environment-takes = 「environment」には、項目の名前と、比較する値を指定します。

sync-sieve-parse-convert-takes = 「convert」には、変換元の形式、変換後の形式、パラメーターのリストを指定します。

sync-sieve-parse-argument-doesnt-fit = ここでは「{ $command }」に「{ $argument }」を付けられません。

sync-sieve-parse-write-it-like = 「{ $argument }」は次のように書きます：{ $example }

sync-sieve-parse-needs-a-time-limit = 「{ $argument }」には、「:bytimerelative」か「:bytimeabsolute」も必要です。

sync-sieve-the-script-is-too-long = スクリプトが長すぎます。Picacho がアップロードできるスクリプトは { $kb } KB までです。

sync-sieve-the-script-has-a-control-character = スクリプトに、Sieve では使えない制御文字があります。

sync-sieve-parse-the-script-has-something-where-a = スクリプトのコマンドを置くべき場所に別のものがあります。

sync-sieve-parse-a-block-in-the-script-isnt = スクリプト内のブロックが閉じられていません。

sync-sieve-parse-a-command-in-the-script-doesnt = スクリプト内のコマンドが ; またはブロックで終わっていません。

sync-sieve-parse-a-list-in-the-script-isnt = スクリプト内のリストの書き方が正しくありません。

sync-sieve-parse-a-test-list-in-the-script = スクリプト内の条件リストの書き方が正しくありません。

sync-sieve-parse-the-script-has-something-where-a-2 = スクリプトの条件を置くべき場所に別のものがあります。

sync-sieve-parse-the-script-has-an-unmatched-closing = スクリプトに対応のない閉じ括弧があります。

sync-smtp-the-address-this-message-is-from = このメッセージの差出人アドレスは { $email } から削除されました（設定 → 送信）。差出人で別のアドレスを選んでください。

sync-smtp-the-address-in-from-isnt-valid = 差出人のアドレスが無効です。

sync-smtp-add-at-least-one-recipient = 宛先を 1 つ以上追加してください。

sync-smtp-isnt-a-valid-address = 「{ $to }」は有効なアドレスではありません。

sync-smtp-enter-a-valid-reply-to-address = 有効な返信先アドレスを入力してください。

sync-smtp-the-picture-cant-be-read = 画像 { $path } を読み取れません。

sync-smtp-attachments-are-too-large-to-send = 添付ファイルが大きすぎてメールで送信できません。代わりにリンクで共有してください。

sync-smtp-the-attachment-cant-be-read = 添付ファイル { $path } を読み取れません。

sync-smtp-the-outgoing-server-closed-the-connection = 送信サーバーが接続を閉じました。

sync-smtp-the-outgoing-server-sent-an-invalid = 送信サーバーが無効な応答を送信しました。

sync-smtp-invalid-smtp-command = SMTP のコマンドが無効です

sync-smtp-offers-no-sign-in-method-picacho = { $host } は Picacho が対応しているサインイン方法を提供していません。

sync-smtp-offers-no-sign-in-method-it-offers = { $host } は Picacho が対応しているサインイン方法を提供していません（提供しているのは { $methods }）。

sync-smtp-no-reply-to-the-message = メッセージへの応答がありません

sync-smtp-tls-with-failed = { $host } との TLS に失敗しました: { $error }

sync-smtp-refused-the-connection = { $host } が接続を拒否しました: { $explained }

sync-smtp-doesnt-offer-starttls-on-port-picacho = { $host } はポート { $port } で STARTTLS を提供していません。Picacho は暗号化された接続でのみ送信します。このサーバーが最初から TLS を使う場合は、「最初から TLS」をオンにしてください。

sync-smtp-refused-starttls = { $host } が STARTTLS を拒否しました: { $explained }

sync-smtp-unexpected-data-from-before-encryption-started = 暗号化の開始前に { $host } から予期しないデータがありました。何も送信していません。

sync-smtp-the-message-went-to-its-other = メッセージはほかの宛先には送信されましたが、{ $address } には送信されませんでした。

sync-smtp-this-message-is-with-its-attachments = このメッセージは添付ファイルを含めて { $size } ですが、{ $host } が受け付けるのは { $limit } までです。添付ファイルを削除するか、リンクで共有してください。

sync-smtp-cant-promise-this-message-stays-encrypted = { $host } は、このメッセージが経路全体で暗号化されることを保証できない（REQUIRETLS に対応していない）ため、送信しませんでした。それでも送信するには、「転送中の暗号化を必須にする」（設定 → { $email } → 送信）をオフにしてください。

sync-smtp-cant-send-to-or-from-addresses = { $host } は、アクセント記号やラテン文字以外を含むアドレスとの間で送信できません（SMTPUTF8 なし）。

sync-smtp-the-message-went-to-some-recipients = メッセージは一部の宛先にのみ送信されました。

sync-smtp-refused-to-start-another-message = { $host } が次のメッセージの開始を拒否しました: { $explained }

sync-smtp-the-server-refused-the-recipient = サーバーが宛先 { $to } を拒否しました。

sync-smtp-the-message-went-to-some-recipients-2 = メッセージは一部の宛先に送信されましたが、サーバーが { $to } を拒否しました。

sync-smtp-took-none-of-this-messages-recipients = { $host } はこのメッセージの宛先を 1 つも受け付けませんでした（多すぎます）。

sync-smtp-isnt-a-valid-address-2 = 「{ $address }」は有効なアドレスではありません。

sync-smtp-cant-promise-this-message-stays-encrypted-2 = { $host } は、このメッセージが経路全体で暗号化されることを保証できない（REQUIRETLS なし）ため、送信しませんでした。

sync-smtp-this-message-is-accepts-up-to = このメッセージは { $size } ですが、{ $host } が受け付けるのは { $limit } までです。

sync-smtp-cant-send-to-this-address-no = { $host } はこのアドレスに送信できません（SMTPUTF8 なし）。

sync-smtp-cant-take-this-messages-8-bit = { $host } はこのメッセージの 8 ビットのコンテンツを受け付けられません（8BITMIME なし）。

sync-smtp-isnt-a-valid-address-3 = 「{ $address }」は有効なアドレスではありません。

sync-smtp-the-server-refused-to-send-from = サーバーが { $address } からの送信を拒否しました: { $explained }

sync-smtp-the-server-refused-the-recipient-2 = サーバーが宛先 { $address } を拒否しました: { $explained }

sync-smtp-enter-valid-recipient-email-addresses-separated = 有効な宛先のメールアドレスをカンマ区切りで入力してください

sync-smtp-the-outgoing-server-cant-hold-this = 送信サーバーは送信日時までこのメッセージを保留できません。

sync-smtp-mb = { $megabytes } MB

sync-smtp-that-mailbox-doesnt-exist = そのメールボックスは存在しません

sync-smtp-that-domain-doesnt-exist-or-takes = そのドメインは存在しないか、メールを受け付けていません

sync-smtp-that-address-isnt-valid = そのアドレスは無効です

sync-smtp-that-person-has-moved-and-no = その人は移転しており、そのアドレスではメールを受け取っていません

sync-smtp-the-server-wont-send-from-this = サーバーはこのアドレスからは送信しません

sync-smtp-that-domain-takes-no-mail-null = そのドメインはメールを受け付けていません（null MX）

sync-smtp-that-mailbox-isnt-taking-mail-now = そのメールボックスは現在メールを受け付けていません

sync-smtp-that-mailbox-is-full = そのメールボックスはいっぱいです

sync-smtp-the-message-is-too-large = メッセージが大きすぎます

sync-smtp-the-servers-storage-is-full = サーバーのストレージがいっぱいです

sync-smtp-the-recipients-server-couldnt-be-reached = 宛先のサーバーに接続できませんでした

sync-smtp-the-recipients-domain-couldnt-be-routed = 宛先のドメインへの経路が見つかりませんでした

sync-smtp-too-many-recipients-for-one-message = 1 つのメッセージの宛先が多すぎます

sync-smtp-the-server-cant-take-this-messages = サーバーはこのメッセージの形式を受け付けられません

sync-smtp-the-server-refused-this-by-its = サーバーがポリシーによりこれを拒否しました

sync-smtp-the-sign-in-wasnt-accepted = サインインが受け付けられませんでした

sync-smtp-this-account-is-disabled = このアカウントは無効になっています

sync-smtp-spf-says-this-server-may-not = SPF によると、このサーバーはこのアドレスから送信できません

sync-smtp-the-message-failed-the-receiving-servers = メッセージが受信サーバーの差出人チェックに失敗しました

sync-smtp-the-server-cant-keep-the-message = サーバーはメッセージを経路全体で暗号化したままにできません

sync-smtp-the-server-cant-take-this-now = サーバーは現在これを受け付けられません。後で受け付ける可能性があります

sync-smtp-the-outgoing-server-refused-ehlo = 送信サーバーが EHLO を拒否しました: { $explained }

sync-smtp-refused-the-sign-in-with = { $host } が { $name } でのサインインを拒否しました: { $why }

sync-smtp-the-server-refused-the-message = サーバーがメッセージを拒否しました: { $explained }

sync-smtp-the-server-couldnt-fetch-the-message = サーバーが送信するメッセージを取得できませんでした: { $explained }

sync-smtp-smtp-delivery-failed-your-draft-has = SMTP での送信に失敗しました。下書きは保持されています。サーバーとアカウントの設定を確認してください。

sync-smtp-the-server-refused-to-send-from-2 = サーバーが { $from } からの送信を拒否しました: { $explained }

sync-smtp-encrypted-mail-with-bcc-cant-be = Bcc を含む暗号化されたメールは、Bcc の受信者を明かさずに { $service } 経由で送信することはできません。別々に送信するか、暗号化をオフにしてください。

sync-stream-mail-server-response-exceeds-the-32 = メールサーバーの応答がセッションコマンドの上限（32 MB）を超えています


sync-stream-compressed-imap-stream = 圧縮された IMAP ストリーム: { $error }

sync-stream-the-server-ended-compression = サーバーが圧縮を終了しました

sync-websocket-the-jmap-server-agreed-to-more = JMAP サーバーが複数の WebSocket 拡張に同意しました。

sync-websocket-the-jmap-server-turned-on-a = JMAP サーバーが要求していない WebSocket 拡張をオンにしました。

sync-websocket-the-jmap-server-asked-for-a = JMAP サーバーが Picacho の使うものより小さい圧縮ウィンドウを求めました。

sync-websocket-the-jmap-server-agreed-to-websocket = JMAP サーバーが Picacho の知らない設定で WebSocket の圧縮に同意しました。

sync-websocket-the-jmap-server-agreed-to-websocket-2 = JMAP サーバーが要求した内容なしで WebSocket の圧縮に同意しました。

sync-websocket-the-jmap-server-sent-a-websocket = JMAP サーバーが展開できない WebSocket メッセージを送信しました。

sync-websocket-the-jmap-server-sent-too-large = JMAP サーバーが大きすぎる WebSocket メッセージを送信しました。

sync-websocket-the-websocket-address-isnt-valid = WebSocket のアドレスが無効です。

sync-websocket-the-websocket-address-doesnt-use-wss = WebSocket のアドレスが wss:// を使っていません。

sync-websocket-the-websocket-address-has-no-host = WebSocket のアドレスにホストがありません。

sync-websocket-tls-with-failed = { $host } との TLS に失敗しました: { $error }

sync-websocket-the-jmap-servers-websocket-address-isnt = JMAP サーバーの WebSocket のアドレスが無効です。

sync-websocket-the-jmap-server-no-longer-accepts = JMAP サーバーがサインインを受け付けなくなりました。

sync-websocket-the-jmap-server-didnt-open-the = JMAP サーバーが WebSocket を開きませんでした: { $reply }

sync-websocket-the-jmap-servers-websocket-answer-is = JMAP サーバーの WebSocket の応答が長すぎます。

sync-websocket-the-jmap-servers-answer-didnt-upgrade = JMAP サーバーの応答が WebSocket にアップグレードされませんでした。

sync-websocket-the-jmap-servers-websocket-answer-doesnt = JMAP サーバーの WebSocket の応答がリクエストと一致しません。

sync-websocket-the-jmap-server-didnt-agree-to = JMAP サーバーが WebSocket で JMAP を使うことに同意しませんでした。

sync-websocket-the-jmap-server-sent-a-websocket-2 = JMAP サーバーが予約ビットの設定された WebSocket フレームを送信しました。

sync-websocket-the-jmap-server-sent-a-masked = JMAP サーバーがマスクされた WebSocket フレームを送信しました。

sync-websocket-the-jmap-server-sent-an-invalid = JMAP サーバーが無効な WebSocket の制御フレームを送信しました。

sync-websocket-the-jmap-server-sent-a-websocket-3 = JMAP サーバーがメッセージなしで WebSocket の継続フレームを送信しました。

sync-websocket-the-jmap-server-started-a-websocket = JMAP サーバーが別のメッセージの途中で WebSocket メッセージを開始しました。

sync-websocket-the-jmap-server-sent-a-binary = JMAP サーバーがバイナリの WebSocket メッセージを送信しました。

sync-websocket-the-jmap-server-sent-text-that = JMAP サーバーが UTF-8 ではないテキストを送信しました。

sync-websocket-the-jmap-server-sent-an-unknown = JMAP サーバーが不明な WebSocket フレームを送信しました。

sync-wire-mail-server-response-exceeds-the-32 = メールサーバーの応答がセッションコマンドの上限（32 MB）を超えています

sync-wire-mail-server-command-timed-out = メールサーバーのコマンドがタイムアウトしました

sync-rest-it-no-longer-exists-at-the = サーバー上にもう存在しません。

sync-rest-your-sign-in-expired-reconnect-the = サインインの有効期限が切れました。設定でアカウントを再接続してください。

sync-rest-the-server-pointed-elsewhere = { $service } が別の場所を指定したため、リクエストを送信しませんでした。

sync-rest-couldnt-reach = { $service } に接続できませんでした。接続を確認してください。

sync-rest-didnt-accept-the-sign-in = { $service } がサインインを受け付けませんでした: { $message }

sync-rest-is-limiting-requests = { $service } がリクエストを制限しています（{ $status }）。Picacho は後で再試行します。

sync-rest-answered = { $service } の応答: { $status }: { $message }

sync-rest-the-answer-was-too-large = サーバーの応答が大きすぎました。

sync-gmail-gmail-left-a-request-unanswered = Gmail がリクエストの一部に応答しませんでした。もう一度お試しください。

sync-gmail-gmail-sent-no-source = Gmail がメッセージのソースを送信しませんでした。

sync-gmail-gmail-answered-a-batch-in-a = Gmail が Picacho の読み取れない形式で応答しました。

sync-graph-signed-or-encrypted-mail-this-large = これほど大きな署名付きまたは暗号化されたメールは、Microsoft 365 経由でそのまま送信できません。書式をオフにする（インライン PGP で送信されます）か、ファイルを別々に送信するか、署名と暗号化をオフにしてください。

sync-graph-microsoft-gave-nowhere-to-upload = Microsoft 365 が添付ファイルのアップロード先を示しませんでした。

sync-graph-the-message-is-too-large-to = メッセージが大きすぎて、Microsoft 365 にひとまとまりで保存できません。

sync-ews-couldnt-reach-the-exchange-server = { $url } の Exchange サーバーに接続できませんでした。接続を確認してください。

sync-ews-exchange-didnt-accept-the-sign-in = Exchange がサインインを受け付けませんでした。ユーザー名（DOMAIN\name または name@domain）とパスワードを確認してください。

sync-ews-this-server-accepts-only-basic-sign-in = この Exchange サーバーは、パスワードの証明ではなくパスワードそのものを送信する基本認証しか受け付けません。サーバーを信頼できる場合は、「基本認証を許可」をオンにしてもう一度お試しください。

sync-ews-basic-sign-in-is-only-sent-over-https = 基本認証はパスワードそのものを送信するため、Picacho はアカウント自身の Exchange サーバーに HTTPS で接続する場合にのみ使用します。

sync-ews-exchange-wont-hold-the-stream-open = Exchange（またはその途中にあるもの）が新着メールの待機をすぐに終了してしまうため、代わりに 30 秒ごとに受信トレイを確認します。

sync-ews-exchange-answered = Exchange の応答: { $status }: { $message }
sync-activesync-folders-changed = サーバーのフォルダーが変更されました。もう一度お試しください。
sync-activesync-device-not-allowed = Exchange がこのメールボックスの同期を Picacho に許可しませんでした。組織でこのデバイスを許可する必要があるかもしれません。
sync-activesync-wipe-requested = 組織がこのデバイスの消去を求めました。Picacho は消去せず、このアカウントの同期を停止しました。
sync-activesync-policy-refused = 組織が求めるデバイスのパスワードまたは暗号化を、Picacho は強制しません。
# $status: a number the server answered with
sync-activesync-answered = Exchange ActiveSync がステータス { $status } で応答しました。
sync-activesync-not-offered = このサーバーは Exchange ActiveSync に対応していません。

sync-feed-isnt-a-calendar-address = { $url } はカレンダーのアドレスではありません。webcal://、https://、http:// のいずれかで始まります。

sync-feed-couldnt-reach = { $host } に接続できませんでした

sync-feed-answered = { $host } の応答: { $status }

sync-feed-is-too-large = { $host } のカレンダーは大きすぎて購読できません。

sync-feed-isnt-a-calendar = { $host } から送信されたものはカレンダーではありません。

sync-feed-proton-booking-page = それは Proton Calendar の予約ページで、ブラウザーで日時を予約するためのものです。購読するカレンダーではありません。Proton カレンダーの公開リンクは calendar.ics で終わります。

sync-google-youre-not-a-guest-of-this-event = Google では、あなたはこの予定のゲストとして登録されていません。

sync-google-photo-too-large = この連絡先の写真は大きすぎて Google に送信できません。小さい写真を使ってください。

sync-google-photo-unreadable = この連絡先の写真は Picacho が読み取れる画像ではないため、Google に送信しません。

sync-proton-pim-proton-answered = Proton の応答: { $status }（コード { $code }）: { $message }

sync-proton-pim-this-contact-couldnt-be-read-whole = この Proton の連絡先の一部をここで読み取りまたは検証できなかったため、ここでは変更しません。保存するとその部分が失われるためです。Proton Mail で編集してください。

sync-proton-pim-proton-didnt-take-the-contact = Proton が連絡先を受け付けませんでした: { $message }

sync-proton-pim-proton-didnt-take-the-event = Proton が予定を受け付けませんでした: { $message }

sync-proton-pim-this-calendars-keys-couldnt-be = このカレンダーの鍵のロックを解除できませんでした。

sync-proton-pim-this-proton-calendar-is-read-only = この Proton カレンダーは読み取り専用です。

sync-proton-pim-proton-didnt-delete-the-contact = Proton は連絡先を削除しませんでした。

sync-proton-calendar-not-a-proton-id = Proton が Picacho の受け付けない識別子で応答しました。

sync-proton-calendar-name-too-long = Proton カレンダーの名前は最大 { $most } 文字です。

sync-proton-calendar-no-address-for-a-calendar = この Proton アカウントには、カレンダーを持てるアドレスがありません。

sync-proton-calendar-not-an-address = Proton は { $email } をゲストのアドレスとして受け付けません。

sync-proton-calendar-too-many-guests = Proton Calendar の予定のゲストは最大 { $most } 人です。

sync-proton-calendar-uid-unusable = この予定の識別子は Proton Calendar に保存できません。

sync-proton-calendar-not-an-answer = Proton Calendar が受け付ける回答は、参加、未定、不参加です。

sync-proton-calendar-not-a-guest = Proton Calendar では、あなたはこの予定のゲストとして登録されていません。

sync-proton-aliases-this-sign-in-has-no-pass-access = Proton は Picacho のサインインに、Proton がエイリアスを保管している Proton Pass へのアクセス権を与えませんでした（不足: { $missing }）。

sync-proton-aliases-pass-has-an-extra-password = Proton がこのセッションでの Proton Pass の使用を拒否しました（コード 9108）。アカウントの Pass の追加パスワード（設定 → 転送 で Proton アカウントと一緒に入力）か、追加パスワードがない場合は、Proton が Pass へのアクセスを許可する登録が必要です。

sync-proton-aliases-the-pass-extra-password-is-wrong = Proton が Proton Pass の追加パスワードを受け付けませんでした。

sync-proton-aliases-pass-is-locked = このセッションの Proton Pass は PIN でロックされています。Proton Pass でロックを解除してから、もう一度お試しください。

sync-proton-aliases-this-registration-has-no-pass-access = Proton は Picacho が Proton Pass に使うセッション（{ $app }）に Pass へのアクセス権を与えておらず、アカウントにはアクセス権を与える Pass の追加パスワードもありません。スコープ: { $scopes }。

sync-proton-aliases-sign-in-to-proton-pass = これらのエイリアスを管理するには、Proton Pass にサインインしてください。

sync-proton-aliases-proton-ended-the-pass-session = Proton が Proton Pass のセッションを終了しました。これらのエイリアスを管理するには、もう一度 Proton Pass にサインインしてください。

sync-proton-aliases-addresses-dont-have-that = { $email } はアカウント自身の Proton アドレスの 1 つで、それはありません。あるのは Proton Pass のエイリアスだけです。

sync-proton-aliases-proton-doesnt-let-this-account-delete-addresses = Proton はこのアカウントにアドレスの削除を許可していません。代わりにオフにしてください。

sync-proton-aliases-not-a-proton-alias = { $email } はこの Proton アカウントのエイリアスではありません。

sync-proton-aliases-not-a-proton-contact = その連絡先は Proton のエイリアスの連絡先ではありません。

sync-proton-aliases-not-a-proton-mailbox = それは Proton のエイリアス用メールボックスではありません。

sync-proton-aliases-a-pass-key-wouldnt-open = Proton Pass の鍵をこのアカウントの鍵で開けませんでした。

sync-proton-aliases-proton-wont-make-more-aliases = このプランでは、Proton でこれ以上エイリアスを作成できません。

sync-proton-aliases-proton-no-longer-offers-that-domain = Proton はそのドメインを提供しなくなりました。別のドメインを選んでください。

sync-proton-aliases-proton-has-no-mailbox-to-forward = Proton にエイリアスの転送先のメールボックスがありません。

sync-proton-aliases-the-new-alias-was-made-but = 新しいエイリアスは作成されましたが、Proton の応答を読み取れませんでした。確認するには更新してください。

sync-proton-aliases-proton-didnt-give-a-reverse-alias = Proton は { $contact } 宛てに送信するためのアドレスを示しませんでした。

sync-sieve-smaller-than-kb = サイズの上限（KB）

sync-sieve-has-attachments = 添付ファイルあり

## WebDAV のバインドと新しいメンバー（RFC 5842、RFC 5995）

sync-dav-the-server-didnt-add-it = サーバーは追加しませんでした。
sync-dav-the-server-didnt-say-where-it = サーバーは保存先を示しませんでした。
sync-dav-that-name-cant-be-used = その名前は使用できません。
sync-dav-the-server-didnt-change-the-binding = サーバーは移動もリンクもしませんでした。
sync-dav-that-would-put-a-collection-inside = コレクションをそれ自身の中に入れることになります。
sync-dav-something-already-has-that-name = そこにはすでにその名前のものがあります。

## WebDAV のアクセス制御（RFC 3744）

sync-dav-acl-that-conflicts-with-access-the = サーバーが固定しているアクセス権と競合します。
sync-dav-acl-the-server-only-takes-simpler = サーバーはそれより単純な共有しか受け付けません。
sync-dav-acl-the-server-doesnt-offer-that = サーバーはその種類のアクセス権を提供していません。
sync-dav-acl-the-server-doesnt-know-that = サーバーはその人を認識していません。
sync-dav-acl-the-server-requires-an-entry = サーバーが自身のために保持しているアクセス権が必要です。
sync-dav-acl-the-server-didnt-change-who = サーバーはアクセス権を持つ人を変更しませんでした。

## jCal、jCard、xCal、xCard（RFC 7265、RFC 7095、RFC 6321、RFC 6351）

sync-jcal-the-data-is-malformed = カレンダーまたは連絡先のデータが不正な形式です。

## タイムゾーン配信サービス（RFC 7808）

sync-tzdist-the-answer-is-too-large = タイムゾーンサービスの応答が大きすぎます。
sync-tzdist-the-address-isnt-valid = タイムゾーンサービスのアドレスが無効です。
sync-tzdist-the-address-must-start-with-https = タイムゾーンサービスのアドレスは https:// で始める必要があります。
sync-tzdist-the-service-pointed-elsewhere = タイムゾーンサービスが別のサイトを指定しました。
sync-tzdist-couldnt-reach-the-time-zone-service = タイムゾーンサービスに接続できませんでした。
sync-tzdist-the-service-doesnt-have-that-zone = タイムゾーンサービスにそのタイムゾーンがありません。
sync-tzdist-the-service-answered = タイムゾーンサービスの応答: { $status }。
sync-tzdist-the-services-answer-couldnt-be-read = タイムゾーンサービスの応答を読み取れませんでした。
sync-tzdist-the-service-doesnt-offer-time-zones = タイムゾーンサービスがタイムゾーンを提供していません。

## カレンダーの共有と空き状況（RFC 3744、RFC 7953）

sync-caldav-share-type-a-name-or-address = 名前またはアドレスを入力してください。
sync-caldav-share-the-server-didnt-keep-your-hours = カレンダーサーバーは勤務時間を保持しませんでした。

## iCalendar の予定の公開と関連付け（RFC 9073、RFC 9253）

sync-ical-participants = 参加者
sync-ical-places = 場所
sync-ical-resources = リソース
sync-ical-links = リンク
sync-ical-about = 概要

## ほかの暦法での繰り返し（RFC 7529）

sync-ical-in-the-calendar = { $calendar ->
    [hebrew] ユダヤ暦で
    [chinese] 中国暦で
    [dangi] 朝鮮暦で
    [ethiopic] エチオピア暦で
    [ethioaa] エチオピア暦で
    [coptic] コプト暦で
    [persian] ペルシア暦で
    [indian] インド国定暦で
    [buddhist] 仏暦で
    [japanese] 和暦で
    [roc] 民国紀元で
    [julian] ユリウス暦で
    [islamic] イスラム暦で
    [islamic-civil] イスラム暦で
    [islamic-tbla] イスラム暦で
    [islamic-rgsa] イスラム暦で
    [islamic-umalqura] イスラム暦（ウンム・アル＝クラー）で
   *[other] { $calendar } 暦で
}
sync-caldav-this-calendar-cant-repeat-events-in = このカレンダーでは、{ $calendar } 暦で予定を繰り返すことはできません。

## Web Push（RFC 8291）と JMAP のプッシュ購読（RFC 8620 §7.2、RFC 9749）

sync-webpush-the-push-message-is-malformed = サーバーからのプッシュメッセージが不正な形式です。
sync-webpush-the-push-message-couldnt-be-decrypted = サーバーからのプッシュメッセージを復号できませんでした。
sync-jmap-push-the-push-address-isnt-valid = プッシュのアドレスが有効な https:// のアドレスではありません。
sync-jmap-push-the-server-refused-the-subscription = JMAP サーバーがプッシュの購読を拒否しました: { $reason }

## その他の IMAP 拡張（RFC 5466、RFC 6785、RFC 8437）

sync-imap-extra-that-filter-name-cant-be-used = その名前は使用できません。
sync-imap-extra-the-server-didnt-sign-out = IMAP サーバーがサインアウトしませんでした。
sync-imap-extra-the-server-wont-run-scripts-for = サーバーはこのフォルダーに対してフィルターを実行しません。
sync-imap-this-accounts-mail-is-on = このアカウントのメールは { $host } にあります。受信サーバーをそれに変更してください。
sync-imap-that-folder-is-kept-on-another = そのフォルダーは別のサーバーに保存されています。

## SMTP: ETRN（RFC 1985）、ODMR（RFC 2645）

sync-smtp-thats-not-a-domain-name = それはドメイン名ではありません。
sync-smtp-the-server-cant-start-delivering-queued = { $host } に待機中のメールの配信を依頼することはできません（ETRN なし）。
sync-smtp-the-server-refused-to-deliver-queued = サーバーが待機中のメールの配信を拒否しました: { $explained }
sync-smtp-odmr-doesnt-relay-mail-on-demand = { $host } はオンデマンドでメールを中継しません（ATRN なし）。
sync-smtp-odmr-the-relay-refused = リレーがメールの引き渡しを拒否しました: { $explained }
sync-smtp-odmr-the-relay-closed-the-connection = リレーが接続を閉じました。
sync-smtp-odmr-a-relayed-message-is-too-large = 中継されたメッセージが大きすぎます。
sync-smtp-odmr-the-relay-sent-too-many-messages = リレーが一度に送信したメッセージが多すぎます。
sync-ical-related-to = 関連
sync-ical-related = { $kind } { $target }
sync-ical-related-with-gap = { $kind } { $target }（{ $minutes } 分）
sync-ical-groups = グループ
sync-ical-data = データ

sync-smtp-mtqp-not-a-tracking-server = サーバーがメッセージ追跡サーバーとして応答しませんでした。

sync-smtp-mtqp-the-server-closed-the-connection = 追跡サーバーが接続を閉じました。

sync-smtp-mtqp-the-answer-is-too-long = 追跡サーバーの応答が長すぎます。

sync-smtp-mtqp-refused = { $host } がメールの追跡を拒否しました: { $explained }

sync-smtp-mtqp-wouldnt-say = { $host } はメッセージがどうなったかを示しませんでした: { $explained }

sync-smtp-mtqp-data-before-encryption = 暗号化の開始前に { $host } がデータを送信しました。

sync-smtp-mtqp-couldnt-find = 追跡サーバー { $host } が見つかりませんでした。

sync-smtp-mtqp-couldnt-connect = 追跡サーバー { $host } に接続できませんでした: { $error }

sync-smtp-mtqp-not-tracked = このメッセージは追跡付きで送信されていません。

sync-ldap-the-directory-sent-an-answer = ディレクトリから読み取れない応答が返されました。

sync-ldap-an-answer-from-the-directory-was-too-large = ディレクトリからの応答が大きすぎて読み取れませんでした。

sync-ldap-isnt-a-search-filter = 「{ $filter }」は (objectClass=person) のような検索フィルターではありません。

sync-ldap-isnt-an-ldap-address = 「{ $url }」は ldaps://ldap.example.com/dc=example,dc=com のようなディレクトリのアドレスではありません。

sync-ldap-the-address-asks-for-an-extension = ディレクトリのアドレスが拡張機能 { $name } を必須としていますが、Picacho は対応していません。

sync-ldap-the-directory-didnt-accept-the-user = ディレクトリがユーザー名またはパスワードを受け付けませんでした。

sync-ldap-the-directory-wants-a-stronger-sign = ディレクトリは、この接続ではパスワードより強力なサインインを必須としています。

sync-ldap-the-directory-has-no-entry = ディレクトリにエントリ { $base } がありません。アドレスのベース DN を確認してください。

sync-ldap-the-directory-doesnt-let-this-user = ディレクトリはこのユーザーに人物の読み取りを許可していません。

sync-ldap-the-directory-sent-picacho-to-another = ディレクトリが Picacho を別のサーバー（{ $to }）に紹介しました。代わりにそのサーバーのアドレスを使ってください。

sync-ldap-the-directory-is-busy-or-unavailable = ディレクトリがビジー状態か、利用できません: { $message }

sync-ldap-the-directory-answered = ディレクトリがエラー { $code } で応答しました: { $message }

sync-ldap-the-directory-closed-the-connection = ディレクトリが接続を閉じました。{ $message }

sync-ldap-couldnt-connect-securely-to-the-directory = ディレクトリに安全に接続できませんでした: { $error }

sync-ldap-a-client-certificate-needs-tls = クライアント証明書でサインインするには、暗号化された接続（ldaps:// のアドレス、または StartTLS を提供するディレクトリ）が必要です。

sync-ldap-the-directory-doesnt-offer-starttls = ディレクトリが StartTLS を提供していないため、接続を暗号化できません。ldaps:// のアドレスがあれば、それを使ってください。{ $message }

sync-ldap-sign-in-with-both-a-user-and = ユーザー（DN、または Active Directory の場合は user@domain）とパスワードの両方を指定するか、サインインせずにディレクトリを読み取る場合はどちらも指定しないでください。

sync-ldap-the-directory-didnt-say-where-its = ディレクトリは人物の場所を示しませんでした。ldaps://ldap.example.com/dc=example,dc=com のように、アドレスにベース DN を追加してください。

sync-ldap-type-part-of-a-name-or-address = ディレクトリで検索する名前またはアドレスの一部を入力してください。

sync-ldap-no-directory-server-was-found = ディレクトリサーバーが見つかりませんでした。

sync-ldap-name-the-directorys-server-or-its = 見つけられるよう、ディレクトリのサーバー（ldaps://ldap.example.com）を指定するか、ドメインを含むベース DN（ldap:///dc=example,dc=com）を指定するか、user@domain としてサインインしてください。

sync-ldap-the-current-password-is-wrong = 現在のパスワードが違います。

sync-ldap-the-directory-refused-the-new-password = { $said ->
        [nothing] ディレクトリが新しいパスワードを拒否しました。
       *[why] ディレクトリが新しいパスワードを拒否しました: { $message }
    }

sync-ldap-the-directory-doesnt-let-you-change = ディレクトリはこのパスワードの変更を許可していません。

sync-ldap-changing-the-password-needs-encryption = パスワードは暗号化された接続でのみ変更できます。

sync-ldap-the-directory-doesnt-change-passwords = ディレクトリはパスワードの変更に対応していません。

sync-ldap-the-directory-didnt-say-whether-the-password = パスワードが変更されたかどうか、ディレクトリから応答がありませんでした。古いパスワードが使えなくなったら、新しいパスワードを使ってください。

sync-ldap-write-a-new-password = 新しいパスワードを入力してください。

sync-google-share-not-someone-to-share-with = 共有できる相手ではありません。相手のアドレスを入力してください。

sync-google-share-its-yours-already = すでに自分のものです。ほかの人と共有してください。

sync-google-share-anyone = 全員（一般公開）

sync-google-share-everyone-at = { $domain } の全員

sync-google-share-contacts-arent-delegated = Google ではこのアカウントの連絡先を委任できません。Google Workspace では管理者が許可したアカウントだけが委任でき、ほかの Google アカウントでは委任できません。

sync-graph-share-exchange-doesnt-allow-that-access = Exchange はその相手にそのアクセス権を許可していません。

sync-graph-share-your-organization = 自分の組織

sync-graph-share-its-yours-already = すでに自分のものです。ほかの人と共有してください。

sync-graph-share-not-an-address = 共有相手のアドレスを入力してください。

sync-ews-share-only-calendars-have-free-busy = 予定の有無として共有できるのはカレンダーだけです。これは読み取り、または読み取りと書き込みで共有してください。

sync-ews-share-no-such-folder = Exchange がそのフォルダーを見つけられませんでした。

sync-ews-share-this-folder-isnt-shared = ここから共有できるのはカレンダーと連絡先フォルダーだけです。

sync-ews-share-too-many-entries = このフォルダーは { $most } 人・グループを超える相手と共有されています。共有設定は Outlook で変更してください。

sync-ews-share-an-entry-names-no-one = Exchange がこのフォルダーの共有相手を誰か示さずに一覧に含めたため、ここでは共有設定を変更しません。Outlook で変更してください。

sync-ews-share-everyone-in-your-organization = 組織内の全員

sync-ews-share-people-outside-your-organization = 組織外の人

sync-ews-share-its-yours-already = すでに自分のものです。ほかの人と共有してください。

sync-ews-share-not-an-address = 共有相手のアドレスを入力してください。

sync-oauth-dropbox-port-busy = Dropbox がサインインの結果を返すポート { $port } を別のアプリが使用しています。そのアプリを閉じてから、もう一度お試しください。

sync-oauth-dropbox-not-registered = この Picacho のビルドには Dropbox のアプリキーがありません（設定 → 開発者 → 構成 の PICACHO_DROPBOX_APP_KEY）。

sync-proton-drive-no-access = Proton は Picacho がサインインしたセッション（{ $app }）に Proton Drive へのアクセス権を与えていません。スコープ: { $scopes }。

# src/sync/fido_secret.rs: security keys' hmac-secret.

fido-secret-this-security-key-isnt-set-up = このセキュリティキーはこの用途に設定されていません。別のキーを使うか、設定 → プライバシーでこのキーを設定してください。

fido-secret-this-security-key-has-no-hmac-secret = このセキュリティキーは Picacho のための秘密を保持できません（FIDO2 の hmac-secret 拡張がありません）。ほとんどの FIDO2 キーにはありますが、古い U2F 専用キーにはありません。

fido-secret-this-security-key-no-longer-verifies = このセキュリティキーは PIN 付きで設定されましたが、現在は PIN がありません（リセットされましたか？）。もう一度 PIN を設定するか、別のキーを使ってください。

fido-secret-the-security-key-didnt-answer = セキュリティキーが応答しませんでした。もう一度お試しください。

sync-smtp-the-plus-address-tag-isnt-valid = 「{ $tag }」はプラスアドレスのタグにできません。英数字、「-」「_」「.」を 40 文字まで、「+」を含まないアドレスで使えます。

sync-dav-server-collections-made-elsewhere = カレンダー、タスクリスト、ノートブック、アドレス帳は Picacho かそのアカウントで作成します。
sync-dav-server-collections-deleted-elsewhere = カレンダー、タスクリスト、ノートブック、アドレス帳は Picacho かそのアカウントで削除します。
sync-dav-server-read-only = このコレクションは、このアプリでは読み取り専用です。
sync-dav-server-utf8 = 項目は UTF-8 テキストで送信してください。
sync-dav-server-wrong-kind = このコレクションの種類の項目ではありません。
sync-dav-server-report-of-collection = レポートはカレンダーかアドレス帳に対して要求してください。
sync-dav-server-report-not-offered = そのレポートには対応していません。
sync-dav-server-this-device-only = 接続できるのはこのデバイスのアプリだけです。
sync-dav-server-no-web-pages = ウェブページは接続できません。
sync-dav-server-sign-in = Picacho がこのアプリに発行したユーザー名とアプリパスワードでサインインしてください。
sync-dav-server-too-large = 大きすぎて受け付けられません。
sync-dav-server-wrong-password = Picacho が発行したアプリパスワードではないか、取り消されています。
sync-dav-server-not-answered = 要求に応答できませんでした。

sync-tuta-tuta-ended-this-session-sign-in = Tuta がこのセッションを終了しました。もう一度サインインしてください。
sync-tuta-couldnt-reach-tuta = Tuta に接続できませんでした: { $why }
sync-tuta-tuta-doesnt-accept-this-version = Tuta はこのバージョンの Picacho を受け付けません。Picacho をアップデートしてください。
sync-tuta-tuta-says-this-account-cant = Tuta によると、このアカウントは現在使用できません。
sync-tuta-tuta-didnt-accept-that-email = Tuta はそのメールアドレスとパスワードを受け付けませんでした。
sync-tuta-this-sign-in-has-ended = このサインインは終了しました。最初からやり直してください。
sync-tuta-enter-the-code-from-your = 認証アプリのコードを入力してください。
sync-tuta-tuta-didnt-accept-that-code = Tuta はそのコードを受け付けませんでした。現在のコードを入力してください。
sync-tuta-this-tuta-account-has-no = この Tuta アカウントにはメールボックスがありません。
sync-tuta-that-folder-no-longer-exists = そのフォルダーは Tuta にもうありません。
sync-tuta-that-attachment-is-no-longer = その添付ファイルは Tuta にもうありません。
sync-tuta-the-message-couldnt-be-read = メッセージを読み取れませんでした。
sync-tuta-isnt-one-of-this-tuta = { $from } はこの Tuta アカウントのアドレスではありません。
sync-tuta-these-addresses-dont-exist = 次のアドレスは存在しません: { $addresses }
sync-tuta-this-message-is-no-longer = このメッセージは Tuta にもうありません。

sync-proton-unavailable = この Picacho には Proton のアプリ登録がないため、Proton Mail は Proton Mail Bridge 経由でのみ接続できます。設定 → 開発者で追加できます。
sync-tuta-unavailable = この Picacho には Tuta のクライアントバージョンがないため、Tuta Mail を追加できません。設定 → 開発者で設定できます。

sync-tuta-the-contact-couldnt-be-read = 連絡先を読み取れませんでした。
sync-tuta-that-calendar-no-longer-exists = そのカレンダーは Tuta にもうありません。
sync-tuta-the-event-couldnt-be-read = 予定を読み取れませんでした。

sync-tuta-only-shares-with-tuta-users = { $address } は Tuta のアドレスではありません。Tuta はカレンダーを Tuta ユーザーとのみ共有します。

sync-fido-use-a-security-key-here = ここでセキュリティキーを使ってください。

sync-ical-travel-time = 移動時間

sync-ical-travel-minutes = { $minutes } 分

sync-ical-location-reminders = 場所のリマインダー

sync-ical-on-arriving = { $places } に到着したとき

sync-ical-on-leaving = { $places } を出たとき

sync-ical-on-connecting = 車に接続したとき

sync-ical-on-disconnecting = 車から離れたとき

sync-ical-reminder = リマインダー

sync-ical-formatted-notes = 書式付きメモ

sync-ical-not-a-description = そのアドレスからは、表示できる説明を取得できません。

sync-imap-preauth-before-starttls = IMAP サーバーが STARTTLS を省略した（PREAUTH）ため、Picacho は暗号化されていない接続を閉じました

sync-imap-context-no-result = IMAP サーバーが、継続的に更新される検索の結果を送ってきませんでした

sync-imap-context-invalid-update = IMAP 検索の更新が無効です

sync-jmap-this-server-cant-sort-mail-so = このサーバーでは、その並べ替えはできません。

sync-jmap-this-folder-is-no-longer-on = このフォルダーはサーバー上にもうありません。

sync-jmap-this-jmap-server-doesnt-share-folders = この JMAP サーバーはフォルダーを共有できません。ユーザー一覧がないためです。

sync-jmap-the-server-didnt-share-the-folder = サーバーがフォルダーを共有しませんでした: { $error }

sync-jmap-this-jmap-server-takes-no-uploads = この JMAP サーバーはアップロードを受け付けません。

sync-jmap-this-jmap-server-offers-no-downloads = この JMAP サーバーはダウンロードを提供していません。

sync-jmap-this-jmap-server-keeps-no-files = この JMAP サーバーはファイルを保管しません。

sync-jmap-the-server-didnt-keep-the-file = サーバーがファイルを保管しませんでした: { $error }

sync-jmap-the-server-has-no-place-for-files = サーバーに、Picacho がファイルを置けるフォルダーがありません。

sync-jmap-the-file-is-too-large-to-attach = ファイルが大きすぎて添付できません。

sync-jmap-this-jmap-server-doesnt-snooze = この JMAP サーバーには、メールをスヌーズする機能がありません。

sync-jmap-the-server-didnt-snooze = サーバーがメッセージをスヌーズしませんでした: { $error }

sync-jmap-it-changed-on-the-server-meanwhile = その間にサーバー上で変更されました。もう一度確認してから、やり直してください。

sync-jscal-task-lists-have-no-free-busy = タスクリストは、読み取り、または読み取りと書き込みで共有します。空き時間の共有はカレンダーのものです。

sync-jscal-enter-an-email-address = メールアドレスを入力してください。

sync-jscal-the-server-didnt-add-the-invitation-address = サーバーがアドレスを追加しませんでした: { $error }

sync-jscal-the-server-didnt-change-the-invitation-address = サーバーがアドレスを変更しませんでした: { $error }

sync-jscal-the-server-didnt-remove-the-invitation-address = サーバーがアドレスを削除しませんでした: { $error }

sync-jscal-a-shared-calendar-cant-be-the-default = あなたと共有されているカレンダーを、サーバー上の既定のカレンダーにはできません。

sync-jscal-the-server-didnt-keep-the-default = サーバーが既定の設定を保持しませんでした: { $error }

sync-oauth-dav-the-servers-sign-in-settings-must-be-https = サーバーのサインイン設定は https で読み取る必要があります。

sync-oauth-dav-the-servers-sign-in-settings-are-for-another = サーバーのサインイン設定が、別のサーバー用のものです。

sync-oauth-dav-the-server-doesnt-take-tokens-picacho-sends = サーバーは、Picacho が送る形式のサインイントークンを受け付けません。

sync-oauth-dav-doesnt-offer-browser-sign-in = { $host } はブラウザでのサインインに対応していません。代わりにパスワードを使ってください。

sync-oauth-dav-doesnt-let-apps-register = サーバーのサインインではアプリを登録できません。管理者が Picacho 用に発行したクライアント ID を入力するか、パスワードを使ってください。

sync-oauth-dav-sign-in-to-the-server-again = サインインの有効期限が切れました。サーバーに再度サインインしてください。

sync-proton-kt-data-old = このビルドの Key Transparency データは { $date } のもので、検証には古すぎます。Picacho を更新してください。

sync-proton-kt-recipient-failed = { $count ->
    [one] 送信しませんでした: Key Transparency が、Proton から渡された { $address } の鍵を検証できませんでした（{ $why }）。
   *[other] 送信しませんでした: Key Transparency が、Proton から渡された { $address } ほか { $count } 件の鍵を検証できませんでした（{ $why }）。
}

sync-proton-pin-mismatch = { $host } が Proton のものではない証明書で応答したため、Picacho は接続しませんでした。このネットワーク上の何かが通信を読み取っている可能性があります。（{ $why }）

sync-sasl-no-sign-in-can-act-as = { $host } には、{ $name } として動作できるサインイン方法がありません。

sync-proton-calendar-not-a-repeat = この予定は、その時刻には繰り返されません。

sync-proton-share-not-an-address = { $address } はメールアドレスではありません。

sync-proton-share-purpose-too-long = ラベルは { $most } 文字以内にしてください。

sync-proton-share-only-your-own = 共有やリンクの作成ができるのは、自分の Proton カレンダーだけです。

sync-proton-share-not-with-yourself = これはあなた自身のアドレスです。

sync-proton-share-too-many = Proton カレンダーを共有できるのは最大 { $most } 人までです。

sync-proton-share-not-a-proton-user = { $address } は Proton ユーザーではありません。Proton カレンダーは Proton ユーザーとしか共有できません。

sync-proton-share-too-many-links = Proton カレンダーに作成できるリンクは最大 { $most } 個までです。

sync-proton-share-invitation-gone = この招待はもうありません。

sync-proton-share-not-your-address = このカレンダーは、このアカウントのものではないアドレスと共有されています。

sync-proton-share-not-verified = 招待の署名が { $from } に固定された鍵と一致しないため、承諾しませんでした。

sync-proton-meet-not-made = Proton Meet がミーティングを作成しませんでした。

sync-proton-busy-bad-range = 指定した時間帯の終了が開始より前です。

sync-proton-group-needs-a-name = グループに名前を付けてください。

sync-proton-group-name-too-long = グループ名は { $most } 文字以内にしてください。

sync-proton-group-not-a-contact = Proton ではグループは連絡先とは別に管理されます。グループ用に新しい連絡先を作成してください。

sync-proton-group-gone = Proton にこのグループはもうありません。連絡先を読み込み直してください。

sync-proton-group-exists = { $name } というグループはすでにあります。

sync-proton-group-only-proton-contacts = Proton のグループに入れられるのは、Proton の連絡先だけです。

sync-proton-group-not-changed = Proton がグループを変更しませんでした: { $message }

sync-ical-numbered-month = { $leap ->
    [yes] 閏 { $month } 月
   *[no] { $month } 月
}

sync-ical-skip = { $skip ->
    [backward] （該当する日がないときは前の日）
   *[forward] （該当する日がないときは後の日）
}

sync-dav-server-not-kept = ここではプロパティは保持されません。

sync-dav-server-gone = その項目はもうありません。

sync-dav-server-not-bound = ここでは、項目を複数のコレクションに入れることはできません。

sync-dav-server-sharing-off = アプリはコレクションを共有できません。Picacho の設定でオンにしてください。

sync-dav-server-no-free-busy = ここでは、空き時間と予定あり時間の問い合わせには応答しません。

sync-dav-server-no-attachments = ここでは、項目に添付するファイルは保持されません。

sync-dav-server-items-only = コピー、移動、バインドできるのは項目だけです。カレンダーとアドレス帳はそのままです。

sync-tuta-no-security-key-picacho-can-use = このアカウントのセキュリティキーは、ここでは使えません。代わりに別のデバイスでサインインを承認してください。

sync-tuta-tuta-didnt-accept-that-security-key = Tuta はそのセキュリティキーを受け付けませんでした。

sync-tuta-not-approved-in-time = サインインが時間内に承認されませんでした。もう一度お試しください。

sync-tuta-the-sign-in-was-declined = サインインは拒否されたか、終了しました。最初からやり直してください。

sync-tuta-shared-folder-fixed = 共有メールボックス自身のフォルダーは、名前の変更も削除もできません。

sync-tuta-too-many-rules = Tuta で保持できる受信トレイのルールは最大 { $most } 件です。

sync-tuta-cant-leave-own-calendar = このカレンダーはあなたのものです。代わりに削除してください。

sync-tuta-list-not-an-address = { $address } はメールアドレスではありません。

sync-tuta-list-too-long = 連絡先リストに入れられるアドレスは最大 { $most } 件です。

sync-tuta-list-name-it = 連絡先リストに名前を付けてください。

sync-tuta-list-gone = その連絡先リストはもうありません。

sync-tuta-list-read-only = この連絡先リストは、読み取り専用で共有されています。

sync-tuta-template-name-it = タイトルを付けてください。

sync-tuta-template-too-long = 長すぎて Tuta に保存できません。

sync-tuta-template-tag = ショートカットには、スペースを含められず、64 文字までです。

sync-tuta-template-language = en や de のような言語コードを、それぞれ 1 回だけ使ってください。

sync-tuta-template-write-it = 先にテキストを入力してください。

sync-tuta-template-gone = Tuta にはもうありません。

sync-tuta-template-group-gone = そのテンプレートグループはもうありません。

sync-tuta-template-read-only = このテンプレートグループは、読み取り専用で共有されています。

sync-tuta-template-not-yours-to-share = このテンプレートグループを共有できるのは、所有者か、所有者が許可した人だけです。

sync-proton-address-invalid = 有効なアドレスではありません。

sync-proton-already-sent = Proton はこのメッセージをすでに送信しました。

sync-proton-color-invalid = #3366ff のような色を指定してください。

sync-proton-domain-invalid = 有効なドメイン名ではありません。

sync-proton-eo-too-large = このパスワード保護付きメッセージは大きすぎて、ここでは開けません。

sync-proton-eo-unreadable = このパスワード保護付きメッセージを読み取れませんでした。

sync-proton-expiration-too-soon = 有効期限は、今から 15 分以上先にしてください。

sync-proton-hint-too-long = パスワードのヒントは { $most } 文字未満にしてください。

sync-proton-import-host-invalid = 有効なサーバー名ではありません。

sync-proton-import-refused = Proton がインポートを開始しませんでした。

sync-proton-no-such-recipient = { $address } は存在しません。

sync-proton-password-too-short = { $least } 文字以上のパスワードを使ってください。

sync-proton-reply-too-long = 自動返信が長すぎます。

sync-proton-schedule-in-the-past = 未来の時刻を選んでください。

sync-proton-signature-too-long = 署名が長すぎます。

sync-proton-undo-too-late = 取り消すには遅すぎます。メッセージは送信済みです。

sync-proton-wrong-password = パスワードが違います。

sync-proton-eo-reply-empty = まず返信を書いてください。

sync-proton-eo-reply-too-long = 返信が長すぎます。

sync-proton-eo-too-many-replies = Proton はこのメッセージへの返信をこれ以上受け付けません。

sync-proton-sieve-problem = { $line } 行目、{ $column } 列目: { $message }

sync-proton-security-needs-password = これには Proton がパスワードを求めています。パスワード欄に入力して、もう一度お試しください。

sync-proton-security-wrong-password = Proton がそのパスワードを受け付けませんでした。

sync-proton-security-needs-code = これには Proton が認証アプリのコードを求めています。パスワードの横に入力して、もう一度お試しください。

sync-proton-security-no-such-level = サインイン履歴の設定ではありません。

sync-proton-security-not-this-session = これは Picacho 自身のセッションです。終了するには、アカウントを削除してください。

sync-proton-security-no-such-session = そのセッションはもうありません。

sync-proton-security-no-such-address = そのアドレスは、もうこのアカウントのものではありません。

sync-proton-security-key-not-usable = その鍵は Picacho で使えません。先に Proton の設定でロックを解除してください。

sync-proton-security-compromised-not-primary = 漏えいの可能性ありと記録された鍵は、プライマリ鍵にできません。

sync-proton-security-primary-stays = プライマリ鍵は記録の変更も削除もできません。先に別の鍵をプライマリにしてください。

sync-proton-security-not-a-private-key = ASCII アーマー形式の OpenPGP 秘密鍵を貼り付けてください。

sync-proton-security-key-passphrase-wrong = そのパスフレーズでは鍵のロックを解除できません。

sync-proton-security-key-unreadable = 鍵を読み取れませんでした: { $why }

sync-proton-security-encryption-fixed = Proton では、このアドレスの暗号化設定は変更できません。

sync-proton-aliases-pass-has-no-pgp = Proton Pass のエイリアスには PGP の設定がありません。メールは暗号化されたまま Proton のメールボックスに保管されます。

sync-proton-drive-no-such-item = その項目は Proton Drive にもうありません。

sync-proton-drive-bad-name = その名前は Proton Drive では使えません。

sync-proton-drive-not-a-file = アップロードできるのはファイルだけです。

sync-proton-drive-download-failed = ダウンロードに失敗しました。

sync-proton-drive-damaged = ファイルが破損した状態で届いたため、保存しませんでした。

sync-proton-pass-vault = ボールト

sync-proton-pass-username = ユーザー名

sync-proton-pass-email = メール

sync-proton-pass-password = パスワード

sync-proton-pass-passkeys = パスキー

sync-proton-pass-cardholder = カード名義人

sync-proton-pass-card-number = カード番号

sync-proton-pass-expires = 有効期限

sync-proton-pass-security-code = セキュリティコード

sync-proton-pass-pin = PIN

sync-proton-pass-full-name = 氏名

sync-proton-pass-phone = 電話

sync-proton-pass-birthdate = 生年月日

sync-proton-pass-organization = 組織

sync-proton-pass-address = 住所

sync-proton-pass-postal-code = 郵便番号

sync-proton-pass-city = 市区町村

sync-proton-pass-region = 都道府県・地域

sync-proton-pass-country = 国

sync-proton-pass-company = 会社

sync-proton-pass-job-title = 役職

sync-proton-pass-website = ウェブサイト

sync-proton-pass-social-security = 社会保障番号

sync-proton-pass-passport = パスポート番号

sync-proton-pass-license = 免許証番号

sync-proton-pass-public-key = 公開鍵

sync-proton-pass-private-key = 秘密鍵

sync-proton-pass-network = ネットワーク

sync-proton-pass-alias = エイリアス

sync-proton-pass-too-long = 長すぎて保存できません。

sync-proton-pass-needs-title = タイトルを付けてください。

sync-proton-pass-no-such-item = そのアイテムは Proton Pass にもうありません。

sync-proton-pass-change-in-pass = この種類のアイテムは Proton Pass で変更してください。

sync-tuta-bad-calendar-address = Picacho が読み取れるカレンダーのアドレスではありません。

sync-tuta-calendar-name-too-long = カレンダーの名前をもっと短くしてください。

sync-tuta-too-many-reminders = 1 つのカレンダーに設定できる既定のリマインダーは最大 10 件です。

sync-tuta-not-a-domain = { $domain } はドメイン名ではありません。

sync-tuta-not-an-alias = { $local } はアドレスの先頭にできません。英字、数字、ドット、ハイフン、アンダースコアを使ってください。

sync-tuta-alias-not-available = { $address } は使用できません。

sync-tuta-no-more-aliases = ご利用の Tuta プランでは、これ以上エイリアスを追加できません。

sync-tuta-primary-stays = プライマリアドレスはオフにできません。

sync-tuta-name-too-long = もっと短い名前にしてください。

sync-tuta-name-the-signature = 署名に名前を付けてください。

sync-tuta-signature-too-long = その署名は長すぎます。

sync-tuta-choose-a-signature = 新規メールの署名を選んでください。

sync-tuta-bad-reminder = Tuta のリマインダーは、開始の何分前かを整数で指定します。

sync-tuta-password-too-short = { $least } 文字以上のパスワードを使ってください。

sync-tuta-password-too-long = そのパスワードは長すぎます。

sync-tuta-recipient-keys-changed = 何も送信しませんでした。次の受信者の鍵は、確認後に変更されています: { $addresses }

sync-tuta-message-too-large = このメッセージは Tuta には大きすぎます。

sync-tuta-too-many-failed-sends = 送信の失敗が多すぎます。後でもう一度お試しください。

sync-tuta-no-passwords-from-shared = 共有メールボックスからは、パスワード保護付きのメールを送れません。パスワードを外すか、自分のアドレスから送信してください。

sync-tuta-too-late-to-take-back = 取り戻すには遅すぎます。Tuta はすでに送信しました。

sync-tuta-wrong-external-password = Tuta はそのパスワードを受け付けませんでした。

sync-tuta-link-outdated = このリンクは古くなっています。最後に届いた新しいリンクを開いてください。

sync-tuta-not-a-protected-link = これは、パスワードで保護された Tuta メッセージへのリンクではありません。

sync-tuta-reply-empty = まず返信を書いてください。

sync-tuta-reply-too-long = 返信が長すぎます。

sync-reply-too-many-files = 返信に付けられるファイルは { $most } 個までです。

sync-reply-files-too-large = 返信のファイルは合計 { $most } MB までです。

sync-tuta-cant-reply-from-here = このメッセージには、その Tuta メールボックスから返信できません。

sync-tuta-drive-none = この Tuta アカウントには Tuta Drive がありません。

sync-tuta-drive-unreadable = Tuta Drive のフォルダーを復号できませんでした。

sync-tuta-drive-link-gone = そのファイルはもう Tuta Drive から共有されていません。

sync-tuta-drive-link-password-empty = リンクのパスワードを入力してください。

sync-tuta-drive-link-password-invalid = タブや改行を含まない、もっと短いリンクパスワードにしてください。

sync-proton-kt-key-failed = Key Transparency が、Proton から渡された { $address } の鍵を検証できませんでした（{ $why }）。

sync-proton-drive-cant-move-there = 項目は、同じドライブ内の別のフォルダーにしか移動できません。

sync-proton-pass-totp = ワンタイムコードのシークレット

sync-proton-pass-bad-date = 日付は YYYY-MM-DD の形式で入力してください。

sync-proton-pass-bad-totp = ワンタイムコードのシークレットでも otpauth:// アドレスでもありません。

sync-proton-pass-file-too-large = そのファイルは大きすぎて、ここではダウンロードできません。

sync-tuta-label-name = 「/」を含まないラベル名を入力してください。

sync-tuta-not-a-label = これはフォルダーで、ラベルではありません。

sync-tuta-label-exists = { $name } というラベルはすでにあります。

sync-tuta-other-mailbox = フォルダーは、同じメールボックス内でしか移動できません。

sync-tuta-folder-holds-no-folders = そのフォルダーには、ほかのフォルダーを入れられません。

sync-tuta-unsubscribe-link = その配信停止リンクは、安全なウェブリンクではありません。

sync-tuta-too-many-reported = 一度に報告するメッセージを減らしてください。

sync-tuta-this-session = これは Picacho 自身のセッションです。終了するには、アカウントを削除してください。

sync-tuta-wrong-password = パスワードが違います。

sync-tuta-code-doesnt-match = コードが一致しません。アプリ内のキーを確認して、もう一度お試しください。

sync-tuta-identity-key-not-made = Tuta が新しい ID 鍵を保持しませんでした。もう一度お試しください。

sync-tuta-not-an-address = メールアドレスを 1 つ入力してください。

sync-tuta-fingerprint-changed = 照合している間に鍵が変更されました。もう一度検索してください。

sync-tuta-no-identity-key = Tuta には { $address } の ID 鍵がありません。

sync-caldav-journal-not-repeating = このメモは繰り返しません。

sync-dav-sharing-the-server-didnt-share-it = サーバーが共有先を変更しませんでした。

sync-dav-sharing-invitation-gone = その招待はサーバー上にもうありません。

sync-dav-sharing-the-server-didnt-take-the-answer = サーバーがあなたの返答を受け付けませんでした。

sync-dav-sharing-invited = { $name }（招待済み）

sync-dav-sharing-declined = { $name }（辞退）

sync-dav-sharing-unknown = { $name }（サーバーに登録なし）

sync-dav-sharing-free-busy-isnt-shared-here = このサーバーのカレンダー共有は「読み取り」か「変更」で、空き時間のみの共有はありません。

sync-dav-push-the-push-couldnt-be-read = カレンダーサーバーからのプッシュ通知を読み取れませんでした。

sync-dav-push-the-server-didnt-subscribe = サーバーがプッシュ通知を登録しませんでした。

sync-caldav-proxy-the-server-has-no-delegates = このカレンダーサーバーには、代理人の機能がありません。

sync-caldav-proxy-not-your-own-delegate = 自分自身を代理人にはできません。

sync-caldav-proxy-the-server-didnt-change-it = サーバーが代理人を変更しませんでした。

sync-dav-edit-that-collection-has-it-already = すでにそこにあります。

sync-fido-the-key-made-an-odd-credential = キーの応答を読み取れませんでした。別のキーを試してください。

sync-fido-the-key-made-a-credential-for-another-site = キーが別のサイト向けに応答しました。

sync-fido-the-key-cant-make-the-kind-of = Tuta には P-256 のキーが必要ですが、このキーは別の種類を作成しました。

sync-tuta-new-key-not-asked-for = Tuta は新しいキーを要求していませんでした。

sync-tuta-new-key-removed = キーでサインインできなかったため、キーは保存されませんでした: { $why }

sync-tuta-new-key-not-removed = キーでサインインできず、削除もできませんでした。「2 段階認証」で削除してください。{ $why }

sync-dav-out-of-time = サーバーの読み込みを終える時間がありませんでした。

sync-dns-address-invalid = DNS over HTTPS のアドレスではありません。

sync-dns-address-not-https = アドレスは https:// で始めてください。

sync-dns-not-found = 名前が見つかりませんでした。

sync-dns-address-not-tls = dns.example のようなサービス名か、tls:// アドレスを入力してください。

sync-dns-tls-address-invalid = DNS over TLS のアドレスではありません。

sync-dns-address-not-quic = dns.example のようなサービス名か、quic:// アドレスを入力してください。

sync-dns-quic-address-invalid = DNS over QUIC のアドレスではありません。

sync-dns-quic-port-refused = DNS over QUIC ではポート 53 を使えません。

sync-dns-service-without-quic = このサービスは DNS over QUIC に対応していません。

sync-dns-encrypted-unavailable = 暗号化 DNS サービスを使用できません。

sync-dns-encrypted-timed-out = 暗号化 DNS サービスが時間内に応答しませんでした。
sync-dns-service-records-unavailable = 暗号化 DNS サービスは { $host } への接続方法を調べられませんでした。

sync-oauth-signed-request-needs-key = このサインインは署名付きリクエストのみ受け付けます。クライアントシークレットの代わりにアプリの秘密鍵を入力してください。

sync-oauth-exchange-not-an-access-token = サインインサーバーがこのサーバー用のアクセストークンを発行しませんでした。

sync-oauth-key-kind-unsupported = Picacho が使えるのは 2048 ビット以上の RSA 鍵と、P-256、Ed25519、Ed448 の鍵です。

sync-oauth-key-alg-not-taken = このサインインサービスは { $alg } 鍵を受け付けません。RSA 鍵か P-256 鍵を管理者に依頼してください。

sync-oauth-token-bound-to-another-certificate = サインインサービスがトークンを別の証明書に結び付けました。

sync-oauth-key-unreadable = ファイルに Picacho が読める秘密鍵がありません。パスフレーズ付きの鍵には対応していません。

sync-oauth-pushed-request-refused = サインインサービスがサインインの要求を受け付けませんでした。

sync-oauth-service-account-unreadable = サービスアカウントの鍵ファイルではありません。

sync-oauth-service-account-google-only = サービスアカウントの鍵は Google アカウントでのみ使えます。

sync-oauth-service-account-needs-address = サービスアカウントが代理で使うアドレスを入力してください。

sync-oauth-device-unreadable = サインインサービスが Picacho で使えないコードを送ってきました。

sync-oauth-device-expired = コードの有効期限が切れました。もう一度お試しください。

sync-oauth-device-not-offered = このアカウントは別のデバイスでサインインできません。

sync-oauth-step-up-sign-in-again = サーバーがより新しい、またはより強力なサインインを求めています。もう一度サインインしてください。

sync-oauth-step-up-still-refused = サーバーはまだこのサインインを受け付けません。必要な条件をサーバーの管理者に確認してください。

sync-oauth-step-up-unmet = サインインサービスは、サーバーが求める方法でサインインできません。管理者に問い合わせてください。

sync-sieve-this-server-cant-add-invitations = このサーバーはフィルターで招待をカレンダーに追加できません。

sync-sieve-only-one-filter-can-add = 招待をカレンダーに追加できるフィルターは1つだけです。

sync-sieve-a-filter-that-refuses-mail = フィルターでメールの拒否と招待のカレンダー追加を同時に行うことはできません。

sync-sieve-enter-the-time-mail-comes-back = メールが戻る時刻を入力してください（例: 08:00）。

sync-sieve-this-server-cant-snooze = このサーバーはフィルターでメールをスヌーズできません。

sync-sieve-a-filter-cant-refuse-and-snooze = 1 つのフィルターで拒否とスヌーズを同時に行うことはできません。

sync-sieve-parse-snooze-takes-times = 「snooze」には時刻のリストを 1 つ指定します。
