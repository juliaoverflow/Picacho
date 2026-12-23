# Picacho in Simplified Chinese: a community translation of locales/en/sync.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

sync-auth-dns-isnt-available = DNS 无法使用
sync-auth-dns-didnt-answer-in-time = DNS 未能及时回应
sync-auth-s-mail-servers-dns-records-fail = { $domain } 的邮件服务器 DNS 记录未通过 DNSSEC 验证
sync-auth-s-dane-records-fail-dnssec-validation = { $host } 的 DANE 记录未通过 DNSSEC 验证，因此发送给 { $domain } 的邮件无法安全送达
sync-auth-not-an-address = 不是地址
sync-caldav-the-calendar-server-didnt-list-your = 日历服务器没有列出你的工作。
sync-caldav-the-server-couldnt-say-when-free = 服务器无法说明 { $people } 何时有空。
sync-caldav-the-servers-answer-couldnt-be-read = 无法读取服务器的回应。
sync-caldav-the-time-asked-about-ends-before = 查找的时间在开始之前就结束了。
sync-caldav-this-calendar-takes-at-most-guests = 此日历每个活动最多接受 { $most } 位来宾。
sync-caldav-this-calendar-doesnt-take-events-at = 此日历不接受该日期的活动。
sync-caldav-this-calendar-takes-at-most-repeats = 此日历每个活动最多接受 { $most } 次重复。请为重复设置结束时间。
sync-caldav-the-event-has-no-identifier = 这个活动没有识别码。
sync-caldav-this-event-is-too-large-for = 这个活动对日历来说太大（最大 { $kilobytes } KB）。请缩短备注或移除来宾。
sync-caldav-give-the-calendar-a-name = 请为日历命名。
sync-caldav-save-the-event-before-attaching-files = 请先保存活动，再附加文件。
sync-caldav-this-calendar-server-cant-keep-attachments = 此日历服务器无法保存附件。
sync-caldav-this-event-has-as-many-attachments = 这个活动的附件数量已达服务器允许的上限（{ $most }）。
sync-caldav-this-attachment-isnt-kept-by-the = 此附件并未保存在日历服务器上。
sync-caldav-this-event-has-no-resource-name = 这个活动没有资源名称。
sync-caldav-this-calendar-server-cant-show-one-event = 此日历服务器无法在多个日历中显示同一个活动。
sync-caldav-this-file-is-too-large-to-mb = 这个文件太大，无法附加到此活动（最大 { $megabytes } MB）。
sync-caldav-this-file-is-too-large-to-kb = 这个文件太大，无法附加到此活动（最大 { $kilobytes } KB）。
sync-carddav-write-something-to-look-for = 请输入要寻找的内容。

sync-carddav-no-resource-name = 这个联系人在服务器上没有可用于移动的名称。
sync-carddav-give-the-address-book-a-name = 请为通讯录命名。
sync-carddav-no-address-book-on-the-server = 服务器上没有可添加联系人的通讯录。
sync-carddav-this-contact-is-too-large-for = 这位联系人对通讯录来说太大（最大 { $kilobytes } KB）。请使用较小的相片。
sync-dav-the-servers-answer-couldnt-be-read = 无法读取服务器的回应。
sync-dav-couldnt-reach = 无法连接到 { $host }
sync-dav-the-server-is-out-of-storage = 服务器上你账号的保存空间已满。请在那里发布一些空间后再试。
sync-dav-the-server-didnt-accept-the-user = 服务器不接受该用户名和密码。
sync-dav-this-was-changed-on-the-server = 这在此期间已在服务器上变更。请重新读取后再试。
sync-dav-the-server-sent-picacho-to-an = 服务器将 Picacho 导向未加密的地址。
sync-dav-the-server-sent-picacho-to-outside = 服务器将 Picacho 导向其域名之外的 { $host }；若那是正确的，请改为输入该地址。
sync-dav-the-server-redirected-too-many-times = 服务器重新导向的次数过多。
sync-dav-this-server-doesnt-say-where-your = 此服务器没有说明你的集合放在哪里。
sync-dav-this-server-cant-say-when-people = 此服务器无法说明大家何时有空（没有调度发件箱）。
sync-dav-the-server-refused = 服务器拒绝了 { $properties }。
sync-dav-the-server-didnt-say-the-saved = 服务器没有说明已保存版本的 ETag。
sync-dav-the-server-didnt-accept-the-new = 服务器不接受新的名称或颜色。
sync-dav-this-server-has-no-scheduling-inbox = 此服务器没有调度收件箱。
sync-dav-the-server-has-no-room-for = 服务器没有空间存放此附件。
sync-dav-the-server-didnt-change-the-attachment = 服务器没有变更附件（{ $status }）。
sync-dav-a-copy-or-move-stays-on = 复制或移动只能在同一部服务器内进行。
sync-dav-the-server-didnt-all-of-it = { $action ->
        [copy] 服务器没有复制全部内容。
       *[move] 服务器没有移动全部内容。
    }
sync-dav-the-server-didnt-say-the-locks = 服务器没有说明锁定的权杖。
sync-dav-someone-else-is-editing-this-on = 有其他人正在服务器上编辑这个项目。请等他们完成后再试。
sync-dav-the-servers-answer-is-too-large = 服务器的回应太大。
sync-dav-the-servers-changes-came-without-a = 服务器的变更没有附上同步权杖。
sync-dav-enter-the-servers-address = 请输入服务器的地址。
sync-dav-the-servers-address-isnt-valid = 服务器的地址无效。
sync-dav-the-servers-address-must-start-with = 服务器的地址必须以 https:// 开头。
sync-dav-this-server-doesnt-list-any-for = 此服务器没有列出你账号的任何项目。
sync-dav-nothing-was-found-on-the-server = 在服务器上找不到你账号的任何内容。
sync-dav-the-server-no-longer-knows-what = 服务器已不知道自上次同步以来有哪些变更。
sync-dav-the-server = 该服务器
sync-dav-another-server = 另一部服务器
sync-dav-this-file-is-larger-than-the = 这个文件超过日历服务器可接受的大小。
sync-dav-this-event-has-as-many-attachments = 这个活动的附件数量已达服务器允许的上限。
sync-dav-that-attachment-is-no-longer-on = 该附件已不在活动上。请重新读取。
sync-dav-that-occurrence-isnt-part-of-the = 该次重复不属于此活动。
sync-dav-the-calendar-server-refused-the-attachment = 日历服务器拒绝了该附件。
sync-dav-the-server-doesnt-allow-this-change = 服务器不允许这项变更。
sync-dav-another-address = 另一个地址
sync-dav-the-server-has-no-such-item = 服务器上没有这个项目（404）。
sync-dav-the-server-answered = 服务器回应 { $status }。
sync-dav-the-server-is-busy-seconds = 服务器忙碌中；请在 { $seconds } 秒后再试。
sync-dav-the-server-is-busy-minutes = 服务器忙碌中；请在 { $minutes } 分钟后再试。
sync-dav-the-server-moved-this-to = 服务器已将此项目移到 { $host }。
sync-dsn-status = { $action ->
        [failed] { $recipient } 无法送达。
        [delayed] { $recipient } 已延迟；服务器仍在尝试。
        [delivered] { $recipient } 已送达。
        [relayed] { $recipient } 已转交给不回报送达状况的服务器。
        [expanded] { $recipient } 已送达，并已转交给其他地址。
        [transferred] { $recipient } 已转交给另一部会追踪邮件的服务器。
        [opaque] { $recipient } 不知是否已到达这部服务器；它不会说明。
       *[other] { $recipient } 的状态未知。
    }
sync-dsn-status-why = { $action ->
        [failed] { $recipient } 无法送达：{ $why }。
       *[delayed] { $recipient } 已延迟；服务器仍在尝试：{ $why }。
    }
sync-fido-proton-didnt-say-which-security-keys = Proton 没有说明要使用哪些安全密钥。
sync-fido-proton-sent-no-challenge = Proton 没有发送质询。
sync-fido-proton-didnt-name-itself-for-the = Proton 没有为此密钥标明自己的身份。
sync-fido-proton-asked-for-a-security-key = Proton 为 { $rp_id } 要求安全密钥，但那不是 Proton。
sync-fido-this-security-key-is-locked-after = 此安全密钥因 PIN 输入错误次数过多而锁定。请拔下后重新插入，或将它重设。
sync-fido-the-security-key-wasnt-touched-in = 未在时间内触碰安全密钥。请再试一次。
sync-fido-using-the-security-key-was-cancelled = 已取消使用安全密钥。
sync-fido-picacho-isnt-allowed-to-use-bluetooth = 不允许 Picacho 在这里使用蓝牙或 USB 安全密钥。请在系统设置中允许，然后再试一次。
sync-fido-a-passkey-on-another-device-needs = 其他设备上的密码密钥需要两端都打开蓝牙，才能确认它在附近。请打开蓝牙（并在“设置 → 隐私权与安全性 → 蓝牙”中允许 Picacho 使用），或使用安全密钥。
sync-fido-a-passkey-on-a-phone-needs = 手机上的密码密钥需要这部电脑打开蓝牙，才能确认手机在附近。请打开蓝牙，或使用安全密钥。
sync-fido-that-key-or-passkey-isnt-registered = 该密钥或密码密钥未注册到这个 Proton 账号。请使用其他方式，或使用验证器应用程序中的验证码。
sync-fido-the-connection-to-the-security-key = 与安全密钥的连接已中断。请让它保持在原位直到完成，然后再试一次。
sync-fido-the-security-key-or-passkey-didnt = 安全密钥或密码密钥无法使用（{ $error }）。
sync-fido-windows-hello-isnt-available-on-this = 此版本的 Windows 无法使用 Windows Hello。
sync-fido-that-security-key-couldnt-be-used = 无法使用该安全密钥。请让它保持在原位直到完成，或试试其他密钥。
sync-fido-no-security-key-was-found-plug = 找不到安全密钥。请插入一个后再试一次。
sync-fido-flatpak-cant-see-security-keys = 找不到安全密钥：除非你让这个 Flatpak 看见你的设备，否则它看不到 USB 安全密钥。请运行 `flatpak override --user --device=all tech.pinal.picacho`，重新启动 Picacho，然后再试一次。
sync-fido-sign-in-cancelled = 已取消登录。
sync-fido-your-phone-didnt-connect-in-time = 你的手机未能及时连接。请在两部设备上都打开蓝牙后再试一次。
sync-fido-proton-named-itself-oddly-for-the = Proton 为此密钥标明的身份不正常。
sync-fido-windows-hello-stopped-unexpectedly = Windows Hello 意外停止（{ $error }）。
sync-fido-that-security-key-couldnt-be-used-2 = 无法使用该安全密钥。请让它保持在原位直到完成，或试试其他密钥。
sync-fido-use-a-security-key = 使用安全密钥
sync-fido-use-a-passkey = 使用密码密钥
sync-fido-use-a-passkey-on-another-device = 使用其他设备上的密码密钥
sync-fido-use-a-passkey-on-your-phone = 使用手机上的密码密钥
sync-fido-use-a-passkey-or-security-key = 使用密码密钥或安全密钥
sync-fido-connecting-to-your-phone = 正在连接到你的手机…
sync-fido-confirm-the-sign-in-on-your = 请在手机上确认登录。
sync-fido-talking-to-your-phone = 正在与你的手机通信…
sync-fido-that-pin-isnt-right-enter-your = PIN 不正确。请输入你安全密钥的 PIN。
sync-fido-this-security-key-has-a-pin = 此安全密钥设有 PIN。请输入 PIN 以使用该密钥。
sync-fido-that-pin-isnt-the-right-length = PIN 的长度不正确。请输入你安全密钥的 PIN。
sync-fido-plug-in-your-security-key-or = 请插入你的安全密钥，或打开 NFC 并将它贴近手机…
sync-fido-plug-in-your-security-key = 请插入你的安全密钥…
sync-fido-keep-holding-your-security-key = 请持续握住你的安全密钥…
sync-fido-that-security-key-couldnt-be-used-3 = 无法使用该安全密钥。
sync-fido-the-security-key-didnt-sign-in = 安全密钥未能登录。
sync-forwarding-enter-the-servers-address-like-https = 请输入服务器的地址，例如 https://…
sync-forwarding-the-server-must-use-https = 服务器必须使用 https://。
sync-forwarding-enter-an-api-key = 请输入 API 密钥。
sync-forwarding-the-api-key-has-a-line = API 密钥中有换行。
sync-forwarding-could-not-reach = 无法连接到 { $label }
sync-forwarding-did-not-accept-the-api-key = { $label } 不接受此 API 密钥。请检查后再试一次。
sync-forwarding-answered = { $label } 回应 { $status }{ $detail }
sync-forwarding-sent-a-reply-picacho-cant-read = { $label } 传来 Picacho 无法读取的回应
sync-forwarding-firefox-relay-sent-an-unexpected-reply = Firefox Relay 传来非预期的回应
sync-forwarding-simplelogin-wont-make-more-aliases-on = SimpleLogin 在此方案上不会再创建更多别名。
sync-forwarding-simplelogin-no-longer-offers-that-domain = SimpleLogin 已不再提供该域名。请选择其他域名。
sync-forwarding-simplelogin-has-no-mailbox-to-forward = SimpleLogin 没有可转发别名的邮箱
sync-forwarding-the-new-alias-was-made-but = 新别名已创建，但回应中缺少其地址
sync-forwarding-answered-2 = { $label } 回应 { $status }
sync-forwarding-simplelogin-did-not-change-the-alias = SimpleLogin 没有变更别名
sync-forwarding-only-simplelogin-has-reverse-aliases = 只有 SimpleLogin 有反向别名
sync-forwarding-listing-the-reverse-aliases-failed = 列出反向别名失败
sync-forwarding-only-simplelogin-lists-an-aliass-activity = 只有 SimpleLogin 会列出别名的活动
sync-forwarding-reading-the-aliass-activity-failed = 读取别名的活动失败
sync-forwarding-only-simplelogin-contacts-can-be-blocked = 只有 SimpleLogin 的联系人可以封锁
sync-forwarding-simplelogin-did-not-say-whether-the = SimpleLogin 没有说明该联系人是否已封锁
sync-forwarding-only-simplelogin-contacts-can-be-deleted = 只有 SimpleLogin 的联系人可以删除
sync-forwarding-simplelogin-did-not-give-an-address = SimpleLogin 没有提供该联系人的地址
sync-forwarding-firefox-relay-aliases-have-no-display = Firefox Relay 别名没有显示名称
sync-forwarding-firefox-relay-aliases-cant-be-pinned = Firefox Relay 别名无法钉选
sync-forwarding-an-alias-needs-somewhere-to-forward = 别名需要有可转发的目的地。
sync-forwarding-firefox-relay-forwards-to-your-accounts = Firefox Relay 会转发到你账号的地址
sync-forwarding-only-simplelogin-encrypts-forwarded-mail-per = 只有 SimpleLogin 会依别名加密转发的邮件
sync-forwarding-simplelogin-did-not-give-an-address-2 = SimpleLogin 没有提供写信给 { $contact } 的地址
sync-gss-kerberos-sign-in-failed-get-a = Kerberos 登录失败：{ $detail }。请先取得你所属领域的票证（kinit，或登录你的域名），然后再试一次。
sync-gss-this-computer-has-no-kerberos-gss = 这部电脑没有 Kerberos（GSS-API）程序库{ $detail }。请安装系统的 Kerberos 套件（krb5 或 heimdal）。
sync-gss-the-kerberos-library-lacks = Kerberos 程序库缺少 { $function }
sync-gss-the-kerberos-library-doesnt-name-host = Kerberos 程序库没有为主机型服务命名
sync-gss-the-kerberos-library-has-no-host = Kerberos 程序库没有主机型服务名称类型。
sync-gss-the-kerberos-sign-in-was-already = Kerberos 登录已经完成。
sync-gss-the-servers-kerberos-answer-was-replayed = 服务器的 Kerberos 回应是重播的或顺序错误；未登录。
sync-gss-the-server-didnt-prove-it-is = 服务器未能证明它是所声称的服务（没有 Kerberos 双向验证）；未登录。
sync-gss-the-kerberos-sign-in-has-no = 此 Kerberos 登录没有完整性保护；未登录。
sync-gss-the-kerberos-sign-in-isnt-complete = Kerberos 登录尚未完成。
sync-gss-the-servers-kerberos-message-couldnt-be = 无法读取服务器的 Kerberos 消息：{ $error }
sync-gss-picacho-couldnt-sign-its-kerberos-answer = Picacho 无法签署其 Kerberos 回应：{ $error }
sync-gss-the-servers-kerberos-message-couldnt-be-2 = 无法读取服务器的 Kerberos 消息（SSPI { $status }）。
sync-gss-the-servers-kerberos-message-couldnt-be-3 = 无法读取服务器的 Kerberos 消息。
sync-gss-picacho-couldnt-sign-its-kerberos-answer-2 = Picacho 无法签署其 Kerberos 回应（SSPI { $status }）。
sync-gss-kerberos-sign-in-isnt-available-on = 手机和平板无法使用 Kerberos 登录。
sync-gss-windows-has-no-kerberos-credentials-for = Windows 没有你的 Kerberos 凭证（SSPI { $status }）
sync-gss-sspi-refused = SSPI 拒绝（{ $status }）
sync-ical-this-invitation-has-no-identifier-to = 这个邀请没有可回复的识别码。
sync-ical-this-invitation-doesnt-say-who-to = 这个邀请没有说明要回复给谁。
sync-ical-the-time-proposed-ends-before-it = 提议的时间在开始之前就结束了。
sync-ical-accepted = 已接受
sync-ical-tentatively-accepted = 暂时接受
sync-ical-declined = 已拒绝
sync-ical-invitation = 邀请
sync-ical-delegated = 已委派
sync-ical-completed = 已完成
sync-ical-in-progress = 进行中
sync-ical-failed = 失败
sync-ical-join = 加入
sync-ical-join-meeting = 加入会议
sync-ical-join-service = 加入 { $service }
sync-ical-where = 地点
sync-ical-categories = 类别
sync-ical-privacy = 隐私权
sync-ical-confidential = 机密
sync-ical-private = 私人
sync-ical-min-before = { $how ->
        [email] 提前 { $minutes } 分钟以电子邮件提醒
        [sound] 提前 { $minutes } 分钟以音效提醒
       *[other] 提前 { $minutes } 分钟提醒（其他方式）
    }
sync-ical-min-after = { $how ->
        [email] 之后 { $minutes } 分钟以电子邮件提醒
        [sound] 之后 { $minutes } 分钟以音效提醒
       *[other] 之后 { $minutes } 分钟提醒（其他方式）
    }
sync-ical-more-every-min = { $reminder }，之后每 { $minutes } 分钟再提醒 { $repeat } 次
sync-ical-reminders = 提醒
sync-ical-all-day = { $date }，全天
sync-ical-every = { $unit ->
        [day] { $interval ->
            [1] 每天
           *[other] 每 { $interval } 天
        }
        [week] { $interval ->
            [1] 每周
           *[other] 每 { $interval } 周
        }
        [month] { $interval ->
            [1] 每月
           *[other] 每 { $interval } 个月
        }
       *[year] { $interval ->
            [1] 每年
           *[other] 每 { $interval } 年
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
sync-ical-in-months = 在 { $months }
sync-ical-on-the-nth-kind-of-day = 在{ $pos ->
        [-1] 最后一个
        [1] 第一个
        [2] 第二个
        [3] 第三个
        [4] 第四个
       *[other] 第 { $pos } 个
    }{ $kind ->
        [weekday] 平日
       *[weekend] 周末日
    }
sync-ical-weekday-name = { $day ->
        [0] 星期一
        [1] 星期二
        [2] 星期三
        [3] 星期四
        [4] 星期五
        [5] 星期六
       *[6] 星期日
    }
sync-ical-nth-weekday = { $pos ->
        [0] { $day }
        [-1] 最后一个{ $day }
        [1] 第一个{ $day }
        [2] 第二个{ $day }
        [3] 第三个{ $day }
        [4] 第四个{ $day }
       *[other] 第 { $pos } 个{ $day }
    }
sync-ical-month-day = { $kind ->
        [last] 最后一天
        [before-end] 月底前 { $before_end } 天
       *[day] { $day } 日
    }
sync-ical-on-days = 在 { $days }
sync-ical-times = { $count } 次
sync-ical-until = 直到 { $date }
sync-ical-repeat-detail = { $repeat } { $detail }
sync-ical-repeat-end = { $repeat }，{ $end }
sync-imap-imap-tls-handshake-failed = IMAP TLS 交握失败：{ $error }
sync-imap-doesnt-offer-kerberos-sign-in-auth = { $host } 不提供 Kerberos 登录（AUTH=GSSAPI）。请关闭此账号的 Kerberos 以使用密码。
sync-imap-offers-no-sign-in-method-picacho = { $host } 没有提供 Picacho 支持的登录方式。
sync-imap-imap-authentication-failed = IMAP 验证失败
sync-imap-session-cant-send-command = 无法将该命令发送到服务器。
sync-imap-session-idle-refused = 服务器拒绝等待新邮件 (IDLE)。
sync-imap-session-cant-send-sign-in = 无法将登录名或密码发送到此服务器。
sync-imap-session-sign-in-too-many-steps = 登录步骤过多。
sync-imap-the-server-refused-the-token = 服务器拒绝了权杖（{ $reason }）
sync-imap-imap-server-rejected-connection = IMAP 服务器拒绝连接
sync-imap-the-imap-server-refused-capability = IMAP 服务器拒绝了 CAPABILITY
sync-imap-the-imap-servers-reply-is-too = IMAP 服务器的回应太长
sync-imap-the-imap-server-closed-the-connection = IMAP 服务器已关闭连接
sync-imap-is-no-longer-on-the-server = “{ $name }”已不在服务器上。
sync-imap-is-one-of-the-mailboxs-standard = “{ $name }”是邮箱的标准文件夹之一，无法删除。
sync-imap-has-folders-inside-it-delete-those = “{ $name }”内有文件夹。请先删除那些文件夹。
sync-imap-enter-a-name-for-the-folder = 请输入文件夹的名称。
sync-imap-folder-names-cant-contain-line-breaks = 文件夹名称不能包含换行或控制字符。
sync-imap-folder-names-cant-contain-or = 文件夹名称不能包含 * 或 %。
sync-imap-folder-names-cant-contain = 文件夹名称不能包含“{ $delimiter }”。
sync-imap-that-folder-name-is-too-long = 该文件夹名称太长。
sync-imap-is-the-name-of-a-standard = “{ $label }”是标准文件夹的名称。请选择其他名称。
sync-imap-theres-already-a-folder-named-there = 那里已有名为“{ $label }”的文件夹。
sync-imap-is-no-longer-on-the-server-2 = “{ $folder }”已不在服务器上。
sync-imap-folders-cant-be-made-inside = 无法在“{ $folder }”内置立文件夹。
sync-imap-the-server-doesnt-allow-folders-inside = 服务器不允许在“{ $folder }”内置立文件夹。

sync-imap-is-one-of-the-mailboxs-standard-2 = “{ $folder }”是邮箱的标准文件夹之一，无法重命名。

sync-imap-all-mail-is-not-a-folder = “所有邮件”并不是服务器上的文件夹。

sync-imap-the-server-has-no-folder = 服务器没有 { $label } 文件夹。

sync-imap-invalid-imap-starttls-response = 无效的 IMAP STARTTLS 回应

sync-imap-imap-starttls-was-rejected-credentials-were = IMAP STARTTLS 遭拒绝，未发送你的密码

sync-imap-unexpected-data-following-starttls = STARTTLS 之后出现非预期的数据

sync-imap-rights-are-written-as-letters-rfc = 权限以字母表示（RFC 4314 §2.1），例如“lrs”。

sync-imap-enter-a-name-for-the-label = 请输入标签名称。

sync-imap-labels-on-this-server-cant-contain = 此服务器上的标签不可包含空格、重音字符或 ( ) {"{"} {"}"} % * " \ ]，请试试“{ $suggestion }”。

sync-imap-is-used-by-mail-apps-themselves = “{ $label }”是邮件应用程序本身使用的名称，请选择其他名称。

sync-imap-is-one-of-gmails-own-labels = “{ $label }”是 Gmail 本身的标签之一。

sync-imap-invalid-mailbox-name-from-the-server = 服务器传来无效的邮箱名称

sync-imap-the-server-did-not-supply-a = 服务器未发送有效的 UIDVALIDITY，这里的邮件已保留。

sync-imap-invalid-imap-fetch = 无效的 IMAP FETCH

sync-imap-invalid-imap-response = 无效的 IMAP 回应

sync-imap-the-message-is-too-large-for = 邮件太大，此服务器无法接受。

sync-imap-a-folder-with-that-name-already = 已有同名的文件夹。

sync-imap-that-folder-doesnt-exist-on-the = 该文件夹已不存在于服务器上。

sync-imap-the-folder-doesnt-exist-on-the = 服务器上没有该文件夹，请先创建。

sync-imap-this-account-isnt-allowed-to-do = 此账号无权在此运行该操作。

sync-imap-someone-or-something-else-is-using = 其他人或其他程序正在使用该文件夹，请稍后再试。

sync-imap-the-server-cant-do-that-its = 服务器无法运行该操作（其规则不允许）。

sync-imap-that-goes-past-one-of-the = 该操作超出服务器的限制之一。

sync-imap-some-of-those-messages-were-deleted = 其中部分邮件已在期间遭删除。

sync-imap-the-server-says-that-folder-is = 服务器表示该文件夹已损毁，请洽询服务器管理员。

sync-imap-the-server-failed-try-again-later = 服务器发生错误，请稍后再试。

sync-imap-the-server-wants-an-encrypted-connection = 服务器要求使用加密连接才能运行该操作。

sync-imap-the-server-asks-you-to-contact = 服务器要求您联系其管理员。

sync-imap-delete-the-folders-inside-it-first = 请先删除其中的文件夹。

sync-imap-that-folder-can-only-be-read = 该文件夹仅供读取，无法变更。

sync-imap-this-folder-cant-keep-message-numbers = 此文件夹无法保留邮件编号，可能会整个重新读取。

sync-imap-the-server-cant-search-for-text = 服务器无法以该字母系统搜索文字。

## src/sync/imap_ext.rs

sync-imap-ext-the-server-only-accepts-utf-8 = 服务器仅接受 UTF-8 工作阶段，并拒绝激活。

sync-imap-ext-the-server-only-accepts-utf-8-2 = 服务器仅接受 UTF-8 工作阶段，但未激活。

sync-imap-ext-invalid-imap-sequence-set = 无效的 IMAP 串行集

sync-imap-ext-invalid-imap-uid-0 = 无效的 IMAP UID 0

sync-imap-ext-the-servers-search-result-is-too = 服务器的搜索结果过大

sync-imap-ext-invalid-imap-search = 无效的 IMAP 搜索

sync-imap-ext-invalid-imap-uid-in-search-response = 搜索回应中含有无效的 IMAP UID

sync-imap-ext-invalid-imap-sort-response = 无效的 IMAP SORT 回应

sync-imap-ext-invalid-imap-thread-response = 无效的 IMAP THREAD 回应

sync-imap-ext-invalid-metadata-entry = 无效的 METADATA 项目

sync-imap-ext-the-server-didnt-describe-this-messages = 服务器未说明此邮件的各个部分。

sync-imap-ext-invalid-imap-section = 无效的 IMAP 区段

sync-imap-ext-this-part-is-larger-than-picacho = 此部分大于 Picacho 可下载的上限（{ $megabytes } MB）。

sync-imap-ext-the-message-no-longer-exists-on = 邮件已不存在于服务器上

sync-imap-ext-the-server-named-an-invalid-transfer = 服务器指定了无效的传输编码。

sync-imap-ext-this-connection-cant-send-text-with = 此连接无法将含重音字符的文字发送至服务器进行搜索。
sync-imap-extra-this-connection-cant-send-this-note = 此连接无法将多行或含重音字符的笔记发送至服务器。

## src/sync/jmap.rs

sync-jmap-the-jmap-server-sent-picacho-on = JMAP 服务器将 Picacho 转向 { $target }，但该地址不是 https://，因此未跟随。

sync-jmap-the-jmap-server-sent-picacho-on-2 = JMAP 服务器将 Picacho 转向 { $target }，请改为输入该地址作为服务器。

sync-jmap-jmap-failed = { $what ->
        [sign-in] JMAP 登录失败
        [download] JMAP 下载失败
        [upload] JMAP 上传失败
        [event-stream] JMAP 事件串流失败
       *[request] JMAP 要求失败
    }

sync-jmap-the-jmap-server-answered = JMAP 服务器回应 { $status }：{ $detail }

sync-jmap-enter-your-password-or-api-token = 请输入您的密码或 API 权杖。

sync-jmap-your-sign-in-expired-reconnect-the = 您的登录已过期，请重新连接账号。

sync-jmap-the-jmap-server-redirected-without-saying = JMAP 服务器重新导向，但未说明目的地。

sync-jmap-the-jmap-server-didnt-accept-the = JMAP 服务器不接受此登录。请检查密码，或在服务器要求时改用 API 权杖。

sync-jmap-doesnt-offer-jmap-no-well-known = { $host } 不提供 JMAP（没有 /.well-known/jmap）。

sync-jmap-couldnt-read-the-jmap-servers-session = 无法读取 JMAP 服务器的工作阶段。

sync-jmap-the-jmap-servers-session-isnt-json = JMAP 服务器的工作阶段不是 Picacho 可读取的 JSON。

sync-jmap-the-jmap-server-redirected-too-many = JMAP 服务器重新导向的次数过多。

sync-jmap-this-jmap-server-doesnt-offer-mail = 此 JMAP 服务器不提供邮件。

sync-jmap-this-jmap-account-has-no-mail = 此 JMAP 账号没有邮件。

sync-jmap-this-shared-mail-account-is-no = 此共用邮件账号已不再与您共用。

sync-jmap-the-jmap-session-has-no = JMAP 工作阶段中没有 { $key }。

sync-jmap-the-jmap-sessions-isnt-an-address = JMAP 工作阶段中的 { $key } 不是地址。

sync-jmap-the-jmap-servers-doesnt-use-https = JMAP 服务器的 { $key } 未使用 https://。

sync-jmap-this-jmap-server-takes-only-method = 此 JMAP 服务器一次仅接受 { $max_calls } 个方法调用。

sync-jmap-this-request-is-larger-than-the = 此要求大于 JMAP 服务器可接受的大小（上限 { $max_request } 字节）。

sync-jmap-the-jmap-server-no-longer-accepts = JMAP 服务器已不再接受此登录。

sync-jmap-couldnt-read-the-jmap-servers-reply = 无法读取 JMAP 服务器的回复。

sync-jmap-the-jmap-servers-reply-isnt-json = JMAP 服务器的回复不是 JSON。

sync-jmap-the-jmap-servers-reply-has-no = JMAP 服务器的回复中没有方法回应。

sync-jmap-the-jmap-server-didnt-answer = JMAP 服务器未回应 { $name }。

sync-jmap-the-jmap-servers-mailboxes-arent-in = JMAP 服务器的邮箱格式不是 Picacho 可读取的格式。

sync-jmap-this-server-takes-folder-names-of = 此服务器的文件夹名称最多 { $max_size_mailbox_name } 字节。

sync-jmap-this-server-makes-new-folders-only = 此服务器只能在其他文件夹内置立新文件夹。

sync-jmap-you-may-not-make-folders-inside = 您不可在“{ $name }”内置立文件夹。

sync-jmap-this-server-takes-folders-only-deep = 此服务器的文件夹最多只能有 { $most } 层。

sync-jmap-the-server-didnt-make-the-folder = 服务器未创建文件夹：{ $error }

sync-jmap-the-server-didnt-say-which-folder = 服务器未说明创建了哪个文件夹。

sync-jmap-you-may-not-the-folder = { $what ->
        [rename] 您不可重命名文件夹“{ $name }”。
        [move] 您不可移动文件夹“{ $name }”。
       *[subscribe] 您不可订阅文件夹“{ $name }”。
    }

sync-jmap-the-server-didnt-the-folder = { $what ->
        [rename] 服务器未重命名文件夹：{ $error }
        [move] 服务器未移动文件夹：{ $error }
       *[subscribe] 服务器未订阅文件夹：{ $error }
    }

sync-jmap-you-may-not-delete-the-folder = 您不可删除文件夹“{ $name }”。

sync-jmap-the-folder-still-has-mail-in = 文件夹中仍有邮件，请先移动或删除其中的邮件。

sync-jmap-the-folder-has-folders-inside-it = 文件夹中仍有其他文件夹，请先删除这些文件夹。

sync-jmap-the-server-didnt-delete-the-folder = 服务器未删除文件夹：{ $error }

sync-jmap-the-jmap-server-didnt-answer-the = JMAP 服务器未回应查找。

sync-jmap-the-jmap-servers-messages-arent-in = JMAP 服务器的邮件格式不是 Picacho 可读取的格式。

sync-jmap-you-may-not-put-messages-in = 您不可将邮件放入文件夹“{ $name }”。

sync-jmap-the-server-didnt-change = 服务器未变更 { $count } 封邮件：{ $reasons }

sync-jmap-the-server-didnt-delete = 服务器未删除 { $count } 封邮件：{ $reasons }

sync-jmap-message-no-longer-exists-on-the = 邮件已不存在于服务器上

sync-jmap-message-exceeds-the-download-limit = 邮件超过下载上限。

sync-jmap-jmap-download-failed = JMAP 下载失败

sync-jmap-the-jmap-download-address-isnt-an = JMAP 下载地址不是有效的地址。

sync-jmap-the-jmap-server-redirected-the-download = JMAP 服务器重新导向了下载，但未说明目的地。

sync-jmap-the-jmap-server-redirected-the-download-2 = JMAP 服务器将下载重新导向至非 https:// 的地址。

sync-jmap-the-jmap-server-redirected-the-download-3 = JMAP 服务器重新导向下载的次数过多。

sync-jmap-the-message-is-larger-than-the = 邮件大于服务器可接受的大小。

sync-jmap-couldnt-read-the-jmap-servers-answer = 无法读取 JMAP 服务器对上传的回应。

sync-jmap-the-jmap-uploads-reply-isnt-json = JMAP 上传的回复不是 JSON。

sync-jmap-the-jmap-server-didnt-say-where = JMAP 服务器未说明上传的文件放在哪里。

sync-jmap-this-server-keeps-a-message-in = 此服务器最多让一封邮件存在于 { $most } 个文件夹。

sync-jmap-the-attachments-are-larger-than-this = 附件大于此服务器可发送的大小（上限 { $megabytes } MB）。

sync-jmap-this-jmap-server-doesnt-send-mail = 此 JMAP 服务器不发送邮件。

sync-jmap-the-jmap-servers-identities-arent-in = JMAP 服务器的身份格式不是 Picacho 可读取的格式。

sync-jmap-this-jmap-server-cant-promise-this = 此 JMAP 服务器无法保证这封邮件全程保持加密（未提供 REQUIRETLS），因此未发送。若仍要发送，请关闭“要求传输中加密”（设置 → 发送）。

sync-jmap-this-jmap-server-cant-hold-a = 此 JMAP 服务器无法将邮件保留那么久再发送。

sync-jmap-the-time-to-send-is-out = 发送时间超出范围。

sync-jmap-the-account-has-neither-a-drafts = 此账号没有可用来发信的草稿或已发送文件夹。

sync-jmap-the-jmap-server-didnt-answer-the-2 = JMAP 服务器未回应发送要求。

sync-jmap-the-server-didnt-send-the-message = 服务器未发送邮件。

sync-jmap-the-server-didnt-send-the-message-2 = 服务器未发送邮件：{ $error }

sync-jmap-the-server-didnt-say-whether-it = 服务器未说明是否已发送邮件。

sync-jmap-the-server-kept-its-record-of = 服务器保留了发送记录：{ $error }

sync-jmap-the-server-couldnt-take-the-message = 服务器无法收回邮件：{ $error }

sync-jmap-the-server-didnt-change-the-sending = 服务器未变更发件地址：{ $error }

sync-jmap-the-server-doesnt-let-this-account = 服务器不允许此账号以 { $email } 的身份发信。

sync-jmap-the-server-didnt-add-the-sending = 服务器未添加发件地址：{ $error }

sync-jmap-the-server-didnt-say-which-sending = 服务器未说明添加了哪个发件地址。

sync-jmap-the-server-didnt-remove-the-sending = 服务器未移除发件地址：{ $error }

sync-jmap-the-jmap-servers-reading-of-the = JMAP 服务器对邮件的解析结果格式不是 Picacho 可读取的格式。

sync-jmap-the-server-didnt-take-the-data = 服务器未接受数据：{ $error }

sync-jmap-the-server-didnt-say-where-it = 服务器未说明数据存放在哪里。

sync-jmap-the-servers-data-isnt-base64 = 服务器的数据不是 base64。

sync-jmap-the-servers-data-doesnt-match-its = 服务器的数据与其哈希值不符，数据在传输途中遭到更动。

sync-jmap-this-jmap-server-cant-send-read = 此 JMAP 服务器无法发送已读回条。

sync-jmap-the-server-didnt-send-the-read = 服务器未发送已读回条：{ $error }

sync-jmap-the-jmap-servers-away-reply-isnt = JMAP 服务器的外出自动回复格式不是 Picacho 可读取的格式。

sync-jmap-this-jmap-server-doesnt-offer-an = 此 JMAP 服务器不提供外出自动回复。

sync-jmap-the-server-didnt-save-the-away = 服务器未保存外出自动回复：{ $error }

sync-jmap-this-jmap-server-doesnt-push-changes = 此 JMAP 服务器不推送变更。

sync-jmap-the-jmap-event-stream-answered = JMAP 事件串流回应 { $status }。

sync-jmap-the-jmap-event-stream-sent-more = JMAP 事件串流发送的数据超过单一事件可容纳的大小。

sync-jmap-this-jmap-server-doesnt-offer-server = 此 JMAP 服务器不提供服务器端筛选器（JMAP for Sieve Scripts）。

sync-jmap-the-jmap-servers-filter-scripts-arent = JMAP 服务器的筛选器脚本格式不是 Picacho 可读取的格式。

sync-jmap-these-filters-are-larger-than-the = 这些筛选器大于服务器可保存的大小（上限 { $most } 字节），请移除部分规则。

sync-jmap-this-server-takes-filter-names-of = 此服务器的筛选器名称最多 { $most } 字节。

sync-jmap-the-filter-server-rejected-the-filters = 筛选器服务器拒绝了这些筛选器：{ $error }

sync-jmap-the-server-keeps-at-most-filter = 服务器最多保存 { $most } 个筛选器脚本，目前已达上限，请先移除一个。

sync-jmap-the-server-didnt-save-the-filters = 服务器未保存筛选器：{ $error }

sync-jmap-the-server-didnt-take-the-message = 服务器未接受邮件：{ $error }

sync-jmap-the-server-didnt-say-where-the = 服务器未说明邮件放在哪里。

sync-jmap-the-jmap-server-didnt-answer-2 = JMAP 服务器未回应 { $method }。

sync-jmap-another-server = 另一部服务器

sync-jmap-couldnt-reach-the-jmap-server = 无法连上 JMAP 服务器：{ $error }

sync-jmap-the-server-didnt-copy-message = 服务器未复制邮件 { $id }：{ $error }

sync-jmap-the-jmap-event-stream-went-silent = JMAP 事件串流没有回应。

sync-jmap-the-jmap-server-is-limiting-requests = JMAP 服务器正在限制要求（{ $status }），背景同步将稍候再进行。

sync-jmap-the-jmap-server-refused-the-request = JMAP 服务器拒绝了此要求

sync-jmap-the-jmap-server-refused-method = JMAP 服务器拒绝了 { $method }

sync-jmap-this-account-is-shared-with-you = 此账号以唯读方式与您共用，因此无法变更（{ $method }）。

sync-jmap-the-jmap-server-cant-say-what = JMAP 服务器无法说明有哪些变更（{ $method }），因此将重新读取所有内容。

## src/sync/jscal.rs

sync-jscal-this-jmap-server-has-no-calendars = 此 JMAP 服务器没有日历。

sync-jscal-this-jmap-server-doesnt-keep-those = 此 JMAP 服务器不保存这些内容。

sync-jscal-only-calendars-and-address-books-are = 只有日历、工作列表和通讯录能以这种方式共用。

sync-jscal-the-server-didnt-share-it = 服务器未共用：{ $error }

sync-jscal-this-jmap-server-has-no-directory = 此 JMAP 服务器没有人员目录。

sync-jscal-this-jmap-server-doesnt-share = 此 JMAP 服务器不共享日历、工作列表或通讯录：它没有人员目录。

sync-jscal-not-an-id-the-server-gave = 这不是此服务器提供的 ID。

sync-jscal-address-books-have-no-free-busy = 通讯录可共用为唯读，或可读写；空闲/忙碌状态则属于日历。

sync-jscal-the-server-no-longer-has-it = 服务器已不再有此项目，请重新读取您的日历或通讯录。

sync-jscal-its-yours-already = 这已经是您的了，请与其他人共用。

sync-jscal-the-server-didnt-change-the-event = 服务器未变更活动：{ $error }

sync-jscal-the-server-didnt-add-the-event = 服务器未添加活动：{ $error }

sync-jscal-the-server-didnt-say-which-event = 服务器未说明添加了哪个活动。

sync-jscal-the-server-didnt-remove-the-event = 服务器未移除活动。

sync-jscal-the-server-didnt-make-the-calendar = 服务器未创建日历：{ $error }

sync-jscal-no-calendar-id = 没有日历 ID。

sync-jscal-this-jmap-server-has-no-contacts = 此 JMAP 服务器没有联系人。

sync-jscal-the-server-didnt-change-the-contact = 服务器未变更联系人：{ $error }

sync-jscal-no-address-book-on-the-server = 服务器上没有可接受新联系人的通讯录。

sync-jscal-the-server-didnt-add-the-contact = 服务器未添加联系人：{ $error }

sync-jscal-no-contact-id = 没有联系人 ID。

sync-jscal-this-contact-isnt-on-the-jmap = 此联系人不在 JMAP 服务器上。

sync-jscal-the-server-didnt-remove-the-contact = 服务器未移除联系人。

sync-jscal-the-server-didnt-make-the-address = 服务器未创建通讯录：{ $error }

sync-jscal-no-address-book-id = 没有通讯录 ID。

sync-jscal-your-calendar-server-cant-say-when = 您的日历服务器无法说明其他人何时有空。

sync-jscal-the-server-didnt-rename-the-calendar = 服务器未重命名日历：{ $error }

sync-jscal-the-server-didnt-delete-the-calendar = 服务器未删除日历：{ $error }

sync-jscal-the-server-didnt-rename-the-address = 服务器未重命名通讯录：{ $error }

sync-jscal-the-server-didnt-delete-the-address = 服务器未删除通讯录：{ $error }

sync-jscal-this-jmap-server-doesnt-offer-calendars = 此 JMAP 服务器不提供日历。

sync-jscal-this-jmap-server-doesnt-offer-contacts = 此 JMAP 服务器不提供联系人。

sync-jscal-someone = 某人

sync-jscal-a-calendar = 一个日历

sync-jscal-stopped-sharing-with-you = { $who } 已停止与您共用 { $name }。

sync-jscal-shared-with-you = { $who } 与您共用了 { $name }。

sync-jscal-changed-what-you-may-do-with = { $who } 变更了您对 { $name } 的权限。

sync-jscal-an-event = 一个活动

sync-jscal-added = { $who } 添加了 { $title }。

sync-jscal-removed = { $who } 移除了 { $title }。

sync-jscal-changed = { $who } 变更了 { $title }。

sync-jscal-refused = 已拒绝

sync-jscal-this-jmap-server-has-no-tasks = 此 JMAP 服务器没有工作。

sync-jscal-the-server-didnt-make-the-task-list = 服务器未创建工作列表：{ $error }
sync-jscal-the-server-didnt-rename-the-task-list = 服务器未重命名工作列表：{ $error }
sync-jscal-the-server-didnt-delete-the-task-list = 服务器未删除工作列表：{ $error }

sync-jscal-no-task-list-id = 没有工作列表 ID。

sync-jscal-the-server-didnt-change-the-task = 服务器未变更工作：{ $error }

sync-jscal-the-server-didnt-add-the-task = 服务器未添加工作：{ $error }

sync-jscal-the-server-didnt-say-which-task = 服务器未说明添加了哪个工作。

sync-jscal-the-server-didnt-remove-the-task = 服务器未移除工作。

sync-jscal-you-may-not-make-task-lists = 此账号不允许您创建工作列表。

sync-jscal-a-task = 一个工作

## src/sync/keys.rs

sync-keys-the-key-found-is-too-large = 找到的密钥太大。

sync-keys-keys-openpgp-org-couldnt-be-reached = 无法连上 keys.openpgp.org。

sync-keys-keys-openpgp-org-answered = keys.openpgp.org 回应 { $status }。

sync-keys-enter-a-keyserver-address = 请输入密钥服务器地址。

sync-keys-that-isnt-a-valid-keyserver-address = 这不是有效的密钥服务器地址。

sync-keys-keyservers-must-use-https-or-hkps = 密钥服务器必须使用 HTTPS（或 hkps://）。

sync-keys-keyserver-address-has-no-host = 密钥服务器地址没有主机名称。

sync-keys-couldnt-be-reached = 无法连上 { $host }。

sync-keys-answered = { $host } 回应 { $status }。

sync-keys-no-email-addresses-on-your-keys = 您的密钥上没有任何电子邮件地址可导出至 WKD。

sync-keys-keys-openpgp-org-answered-2 = keys.openpgp.org 回应 { $status }：{ $why }

sync-keys-keys-openpgp-org-didnt-answer-as = keys.openpgp.org 的回应不符预期。

sync-keys-keys-openpgp-org-couldnt-send-the = keys.openpgp.org 无法发送确认邮件（{ $status }）。

sync-keys-a-whole-fingerprint-is-needed-to = 查找密钥需要完整的指纹。

sync-keys-the-addresss-own-domain-wkd = 该地址自己的域名（WKD）

sync-keys-the-addresss-domains-dnssec-signed-dns = 该地址域名的 DNSSEC 签署 DNS（OPENPGPKEY）

sync-keys-the-addresss-domains-dns-openpgpkey-unverified = 该地址域名的 DNS（OPENPGPKEY，未经验证）

sync-keys-it-refused-the-key = 它拒绝了此密钥

## src/sync/mime.rs

sync-mime-end-to-end-encryption = 端对端加密

sync-mime-encrypted-but-not-decrypted-here = 已加密，但未在此解密

sync-mime-standard-encryption-tls = 标准加密（TLS）

sync-mime-not-encrypted-in-transit = 传输中未加密

sync-mime-not-recorded = 未记录

## src/sync/mime/strip.rs

sync-mime-attachment-deleted-note = 附件“{ $name }”（{ $size }，{ $kind }）已于 { $date } 从这封邮件中删除。

sync-mime-attachment-detached-note = 附件“{ $name }”（{ $size }，{ $kind }）已于 { $date } 从这封邮件中分离，并保存为：{ $path }

sync-mime-choose-attachments-to-remove = 请选择要移除的附件。

sync-mime-the-attachment-is-no-longer-in = 此附件已不在这封邮件中，请重新打开邮件。

sync-mime-only-attachments-can-be-removed = 只能移除邮件中的附件，无法移除邮件内文。

sync-mime-the-message-couldnt-be-rewritten = 无法在不含附件的情况下重写邮件，邮件维持原状。

sync-mime-still-holds-files = { $name } 中还有 { $files }。请一并移除，或保留此文件。

sync-mime-formatted-version-differs = { $name } 在纯文本版本和带格式版本中不一致，因此无法移除。

sync-mime-line-endings-cant-be-kept = 移除会改动这封邮件中的另一个文件，因此未移除任何内容。

sync-mime-saved-file-is-incomplete = 保存的文件会缺少部分内容，因此此文件保留在邮件中。你仍可单独保存或删除它。

## src/sync/models.rs

sync-models-couldnt-reach-the-model-download = 无法连上模型下载

sync-models-the-model-download-answered = 模型下载回应 { $status }

sync-models-the-model-download-is-larger-than = 模型下载大于预期

sync-models-the-model-download-was-interrupted = 模型下载已中断

## src/sync/msg.rs

sync-msg-this-msg-file-couldnt-be-read = 无法读取此 .msg 文件。

sync-msg-this-msg-file-is-too-large = 此 .msg 文件太大，无法打开。

sync-msg-embedded-msg-files-are-nested-too = 内嵌的 .msg 文件嵌套层数过深。

sync-msg-unexpected-end-of-msg-file = .msg 文件意外结束

sync-msg-not-a-valid-outlook-msg-file = 不是有效的 Outlook .msg 文件（缺少 OLE2 标头）。

sync-msg-unsupported-msg-sector-size = 不支持的 .msg 磁区大小。

sync-msg-unsupported-msg-mini-sector-size = 不支持的 .msg 迷你磁区大小。

sync-msg-empty-msg-directory = 空的 .msg 目录。

sync-msg-missing-msg-stream = 缺少 .msg 串流
sync-msg-this-msg-file-is-larger-than = 这个 .msg 文件比它自己标示的大小还要大。

sync-msg-sector-overflow = 磁区溢出

sync-msg-truncated-msg-sector = .msg 磁区被截断

sync-msg-mini-sector-overflow = 迷你磁区溢出

sync-msg-an-embedded-message-in-this-msg = 这个 .msg 文件中的内嵌邮件会循环参照自己。

sync-msg-truncated-compressed-rtf = 压缩的 RTF 被截断

sync-msg-compressed-rtf-too-large = 压缩的 RTF 太大

sync-msg-unsupported-compressed-rtf-magic = 不支持的压缩 RTF 魔术码

## MTA-STS

sync-mta-sts-the-policy-gives-twice = 政策中的 { $key } 出现了两次

sync-mta-sts-unknown-policy-mode = 未知的政策模式 { $mode }

sync-mta-sts-max-age-isnt-a-number = max_age 不是数字

sync-mta-sts-not-an-stsv1-policy = 不是 STSv1 政策

sync-mta-sts-the-policy-has-no-mode = 政策中没有模式

sync-mta-sts-the-policy-names-no-mail-servers = 政策中没有指定任何邮件服务器

sync-mta-sts-the-policy-has-no-max-age = 政策中没有 max_age

sync-mta-sts-the-policys-max-age-is-too = 政策的 max_age 太大

sync-mta-sts-isnt-a-domain-name-that-can = { $domain } 不是可发布政策的域名名称

sync-mta-sts-couldnt-fetch = 无法截取 { $url }

sync-mta-sts-answered = { $url } 回应了 { $status }

sync-mta-sts-isnt-plain-text = { $url } 不是纯文字

sync-mta-sts-couldnt-read = 无法读取 { $url }

sync-mta-sts-is-too-large = { $url } 太大

sync-mta-sts-isnt-a-domain-name = { $domain } 不是域名名称

## OAuth

sync-oauth-the-servers-sign-in-keys-jwks = 服务器的登录密钥（jwks_uri）不是透过 https 提供。

sync-oauth-the-servers-sign-in-doesnt-support = 服务器的登录不支持 Picacho 所需的 PKCE（S256）。

sync-oauth-the-servers-sign-in-settings-have = 服务器的登录设置中没有 https 授权端点。

sync-oauth-the-servers-sign-in-settings-have-2 = 服务器的登录设置中没有 https 权杖端点。

sync-oauth-doesnt-offer-browser-sign-in-for = { $host } 不提供邮件应用程序的浏览器登录{ $detail }。请改用密码或 API 权杖。

sync-oauth-the-sign-in-services-address-isnt = 登录服务的地址无效。

sync-oauth-the-sign-in-services-address-must = 登录服务的地址必须以 https:// 开头。

sync-oauth-its-sign-in-settings-are-for = 其登录设置是属于 { $named }，而不是 { $issuer }

sync-oauth-isnt-a-sign-in-service-picacho = { $issuer } 不是 Picacho 可以使用的登录服务{ $detail }。请向贵组织确认地址。

sync-oauth-its-sign-in-settings-name-no = 其登录设置中没有指定签发者

sync-oauth-its-sign-in-settings-are-for-2 = 其登录设置是属于 { $issuer }，而不是 { $origin }

sync-oauth-the-server-registered-picacho-without-a = 服务器登录了 Picacho，但没有提供用户端 ID。

sync-oauth-couldnt-reach-the-server-to-register = 无法连接到服务器，因此无法为登录登录 Picacho。

sync-oauth-the-server-didnt-register-picacho-for = 服务器没有为浏览器登录登录 Picacho。

sync-oauth-tokens-are-only-given-up-over = 权杖只会透过 https 提供。

sync-oauth-unexpected-profile-picture-address = 非预期的大头贴地址

sync-oauth-could-not-open-the-system-browser = 无法打开系统浏览器

sync-oauth-sign-in-cancelled = 已取消登录。

sync-oauth-sign-in-timed-out-please-try = 登录逾时，请再试一次。

sync-oauth-the-sign-in-answered-for-another = 这次登录的回应来自另一部服务器（{ $given }），未登录任何账号。

sync-oauth-the-sign-ins-id-token-couldnt = 无法读取这次登录的 ID 权杖。

sync-oauth-the-sign-ins-id-token-came = 这次登录的 ID 权杖来自另一部服务器（{ $issuer }）。

sync-oauth-the-sign-ins-id-token-was = 这次登录的 ID 权杖是签发给另一个应用程序的。

sync-oauth-the-sign-ins-id-token-doesnt = 这次登录的 ID 权杖没有说明是签发给哪个应用程序。

sync-oauth-the-sign-ins-id-token-has = 这次登录的 ID 权杖没有到期时间。

sync-oauth-the-sign-ins-id-token-has-2 = 这次登录的 ID 权杖已过期，请检查这部设备的时钟。

sync-oauth-the-sign-ins-id-token-doesnt-2 = 这次登录的 ID 权杖不属于这次登录。

sync-oauth-the-sign-ins-id-token-names = 这次登录的 ID 权杖没有指定账号。

sync-oauth-only-google-accounts-are-asked-for = 只有 Google 账号，以及使用 Microsoft Graph 的 Outlook 账号，才会以这种方式要求更多访问权限。

sync-oauth-doesnt-let-mail-apps-sign-in = { $host } 不允许邮件应用程序在未事先登录的情况下透过浏览器登录。请改用密码或 API 权杖。

sync-oauth-your-organizations-sign-in-doesnt-let = 贵组织的登录不允许邮件应用程序自行登录。请向管理员索取 Picacho 的用户端 ID（使用 http://127.0.0.1 重新导向的公开用户端），并在“服务器设置”中输入。

sync-oauth-the-sign-in-didnt-allow-everything = 这次登录没有允许 Picacho 要求的全部权限（未授予 { $scopes }）。请重新登录并允许。

sync-oauth-could-not-reach-pinal-accounts-check = 无法连接到 Pinal Accounts，请检查网络连接。

sync-oauth-pinal-accounts-is-not-answering-sign = Pinal Accounts 没有回应登录要求。

sync-oauth-pinal-accounts-is-misconfigured = Pinal Accounts 设置有误

sync-oauth-pinal-accounts-returned-an-unexpected-sign = Pinal Accounts 传回了非预期的登录地址。

sync-oauth-pinal-accounts-answered-for-another-account = Pinal Accounts 的回应属于另一个账号。

sync-oauth-has-no-pinal-mail-address-pinal = { $account } 没有 Pinal Mail 地址。Pinal Mail 仅适用于以 @{ $domain } 地址创建的账号。

sync-oauth-pinal-did-not-let-picacho-stay = Pinal 未让 Picacho 保持登录状态，请再试一次。

sync-oauth-sign-in-failed-at-the-token = 登录在权杖步骤失败（{ $status }：{ $code }{ $aadsts }），请再试一次。

sync-oauth-provider-did-not-return-an-access = 提供者没有传回访问权杖

sync-oauth-the-sign-in-issued-a-token = 这次登录签发了{ $kind ->
        [untyped] 未指定类型的权杖
       *[other] { $kind } 权杖
    }，Picacho 无法使用；它需要 bearer 权杖。

sync-oauth-your-sign-in-expired-reconnect-the = 您的登录已过期，请重新连接账号。

sync-oauth-no-issuer = 没有签发者

sync-oauth-sign-in-was-cancelled = 登录已取消。

sync-oauth-sign-in-was-declined = 登录遭拒：{ $error }

sync-oauth-sign-in-complete-you-can-return = 已登录，请回到 Picacho。

sync-oauth-sign-in-could-not-be-completed = 登录失败，请回到 Picacho 再试一次。

sync-oauth-none-named = 未指定

sync-oauth-this-pinal-account = 这个 Pinal 账号

## POP3

sync-pop-incomplete-or-oversized-pop3-status = POP3 状态不完整或过大

sync-pop-invalid-pop3-status = 无效的 POP3 状态

sync-pop-invalid-pop3-message-number = 无效的 POP3 邮件编号

sync-pop-invalid-pop3-command = 无效的 POP3 指令

sync-pop-the-server-refused-the-token = 服务器拒绝了权杖（{ $reason }）

sync-pop-invalid-pop3-sign-in-reply = 无效的 POP3 登录回应

sync-pop-pop3-connection-closed-unexpectedly = POP3 连接意外中断

sync-pop-incomplete-pop3-response-line = POP3 回应行不完整

sync-pop-pop3-response-exceeds-the-download-limit = POP3 回应超过下载上限

sync-pop-invalid-pop3-stat-reply = 无效的 POP3 STAT 回应

sync-pop-invalid-pop3-uidl-encoding = 无效的 POP3 UIDL 编码

sync-pop-invalid-pop3-uidl = 无效的 POP3 UIDL

sync-pop-invalid-pop3-uidl-entry = 无效的 POP3 UIDL 项目

sync-pop-invalid-pop3-uidl-identity = 无效的 POP3 UIDL 识别码

sync-pop-duplicate-pop3-uidl-identity-or-message = 重复的 POP3 UIDL 识别码或邮件编号

sync-pop-doesnt-offer-encryption-stls-on-port = { $host } 在连接端口 { $port } 上不提供加密（STLS），Picacho 不会登录。请使用连接端口 995 并从一开始就使用 TLS。

sync-pop-the-pop3-server-refused-to-start = POP3 服务器拒绝启动加密（STLS），未发送你的密码

sync-pop-unexpected-data-from-the-pop3-server = 加密启动前收到 POP3 服务器传来的非预期数据

sync-pop-pop3-tls-handshake-failed = POP3 TLS 交握失败：{ $error }

sync-pop-doesnt-take-sign-in-tokens-sasl = { $host } 不接受登录权杖（SASL OAUTHBEARER 或 XOAUTH2）。请询问贵组织，其 POP3 服务器是否支持单一登录。

sync-pop-doesnt-offer-kerberos-sign-in-sasl = { $host } 不提供 Kerberos 登录（SASL GSSAPI）。请关闭此账号的 Kerberos 以使用密码。

sync-pop-offers-no-sign-in-method-picacho = { $host } 没有提供 Picacho 支持的登录方式。

sync-pop-cant-take-a-sign-in-name = { $host } 无法接受包含非 ASCII 字符的登录名称或密码（POP3 UTF8 USER）。

sync-pop-the-pop3-mailbox-is-in-use = POP3 邮箱正被另一个工作阶段使用

sync-pop-the-pop3-server-limits-how-often-this = POP3 服务器限制此账号的登录频率

sync-pop-the-pop3-server-has-a-temporary = POP3 服务器发生暂时性问题

sync-pop-the-pop3-server-has-a-lasting = POP3 服务器发生持续性问题

sync-pop-the-pop3-server-cant-handle-utf-8 = POP3 服务器无法在此处理 UTF-8

sync-pop-pop3-server-rejected-the-request = POP3 服务器拒绝了要求

## Proton

sync-proton-proton-ended-this-session-sign-in = Proton 已结束此工作阶段。请重新登录以继续使用此账号。

sync-proton-this-build-has-no-pass-registration = 这份 Picacho 在建置时没有 Proton Pass 登录信息（PICACHO_PROTON_PASS_APP_TOKEN）。

sync-proton-proton-wants-to-check-that-its = Proton 想确认是你本人，但验证未通过。请重试以查看验证。

sync-proton-proton-didnt-accept-this-app-proton = Proton 不接受这个应用程序（{ $message }）。此账号仍可使用 Proton Mail Bridge。

sync-proton-proton-refused-this-sign-in-start = Proton 在{ $step }拒绝了这次登录（{ $error }）。请从输入密码重新开始。

sync-proton-protons-check-was-closed-before-it = Proton 的验证在完成前就被关闭了。请重新登录再试一次。

sync-proton-proton-wants-to-check-that-its-2 = Proton 想确认是您本人，这需要 Microsoft Edge WebView2。请从 go.microsoft.com/fwlink/p/?LinkId=2124703 安装，然后重新登录。

sync-proton-couldnt-find-picacho-to-show-protons = 找不到 Picacho 窗口来显示 Proton 的验证

sync-proton-couldnt-open-a-window-for-protons = 无法为 Proton 的验证打开窗口

sync-proton-sign-in-cancelled = 已取消登录。

sync-proton-proton-wants-to-check-that-its-3 = Proton 想确认是您本人，但无法在此显示其验证。请使用 Proton Mail Bridge，或先在 account.proton.me 登录一次，然后再试一次。

sync-proton-proton-still-asks-to-check-that = 尝试 { $checks } 次后，Proton 仍要求确认是您本人。请稍候一会儿，然后重新登录。

sync-proton-proton-didnt-accept-this-email-address = Proton 不接受这组电子邮件地址和密码。

sync-proton-protons-sign-in-couldnt-be-verified = 无法验证 Proton 的登录（{ $why }）。未发送任何数据，请再试一次。

sync-proton-couldnt-sign-in-to-proton = 无法登录 Proton

sync-proton-enter-the-code-from-your-authenticator = 请输入验证器应用程序中的验证码。

sync-proton-proton-didnt-accept-that-code-enter = Proton 不接受该验证码。请输入验证器应用程序中目前的验证码。

sync-proton-proton-didnt-accept-that-security-key = Proton 不接受该安全密钥或通行密钥。请使用已登录到此账号的密钥。

sync-proton-enter-the-mailbox-password = 请输入邮箱密码。

sync-proton-sign-in-to-proton-again = 请重新登录 Proton。

sync-proton-this-accounts-keys-changed-at-proton = 此账号的密钥在 Proton 已变更（可能是更改了密码？）。请重新登录。

sync-proton-this-message-is-no-longer-at = 这封邮件已不在 Proton 上。

sync-proton-the-keys-of-the-address-this = 这封邮件所发送地址的密钥已被锁定或不存在。

sync-proton-that-attachment-is-no-longer-at = 该附件已不在 Proton 上。

sync-proton-proton-sent-an-attachment-key-that = Proton 传来的附件密钥无法读取。

sync-proton-that-folder-no-longer-exists-at = 该文件夹已不存在于 Proton。

sync-proton-this-proton-account-has-no-address = 此 Proton 账号没有可用来发信的地址。

sync-proton-the-message-couldnt-be-read-to = 无法读取邮件，因此无法保存到 Proton。

sync-proton-proton-didnt-say-whether-it-kept = Proton 没有说明是否已保留这封邮件。

sync-proton-isnt-one-of-this-proton-accounts = { $from } 不是此 Proton 账号的地址之一。

sync-proton-couldnt-reach-proton = 无法连接到 Proton：{ $why }

sync-proton-proton-said-http-code = Proton 在{ $step }拒绝了这次登录。Proton 表示：“{ $message }”（HTTP { $status }，代码 { $code }）。请从输入密码重新开始。

sync-proton-http-code = Proton 在{ $step }拒绝了这次登录（HTTP { $status }，代码 { $code }）。请从输入密码重新开始。

sync-proton-at-the-password = 输入密码时

sync-proton-at-the-authenticator-code = 输入验证码时

sync-proton-at-the-security-key = 使用安全密钥时

sync-proton-that-mailbox-password-didnt-unlock-this = 该邮箱密码无法解锁此账号的密钥。

sync-proton-the-password-signed-in-but-didnt = 密码已成功登录，但无法解锁此账号的密钥。

sync-proton-while-unlocking-the-account = 解锁账号时

sync-proton-this-sign-in-has-ended = 这次登录已结束。请从输入密码重新开始。

## Proton 推送

sync-proton-push-this-copy-of-picacho-has-no = 这份 Picacho 没有用于推送的 Firebase 项目。

sync-proton-push-couldnt-make-the-push-device-key = 无法创建推送设备密钥：{ $error }

sync-proton-push-couldnt-start-receiving-pushes = 无法开始接收推送：{ $error }

## 公用网络

sync-public-net-the-address-leads-to-a-local = 该地址指向本机网络。

sync-public-net-the-servers-answer-is-too-large = 服务器的回应太大。

## SASL

sync-sasl-the-server-kept-asking-for-more = 服务器在登录期间不断要求更多数据。

sync-sasl-the-connections-channel-binding-isnt-known = 无法得知此连接的通道绑定。

sync-sasl-the-servers-kerberos-sign-in-didnt = 服务器的 Kerberos 登录没有提供其安全层。

sync-sasl-the-servers-kerberos-security-layer-offer = 服务器的 Kerberos 安全层提议格式不正确。

sync-sasl-the-server-requires-a-kerberos-security = 服务器要求使用 Picacho 不使用的 Kerberos 安全层（没有安全层时它不提供任何选项）。

sync-sasl-the-servers-scram-reply-isnt-text = 服务器的 SCRAM 回应不是文字。

sync-sasl-the-server-refused-the-sign-in = 服务器拒绝了登录（{ $error }）。

sync-sasl-the-servers-scram-reply-has-no = 服务器的 SCRAM 回应没有签章。

sync-sasl-the-servers-scram-signature-isnt-base64 = 服务器的 SCRAM 签章不是 base64。

sync-sasl-the-server-couldnt-prove-it-knows = 服务器无法证明它知道您的密码（SCRAM 签章不符），未登录。

sync-sasl-the-server-sent-an-unexpected-challenge = 服务器发送了非预期的 { $name } 挑战。

sync-sasl-the-server-didnt-prove-it-knows = 服务器没有证明它知道您的密码（没有 SCRAM 签章），未登录。

sync-sasl-the-server-accepted-the-kerberos-sign = 服务器在证明自己的身份之前就接受了 Kerberos 登录，未登录。

sync-sasl-the-server-accepted-before-the-sign-in-ended = 服务器在登录尚未完成、也未证明自己身份的情况下就接受了登录，未登录。

sync-sasl-kerberos-made-a-malformed-first-token = Kerberos 产生了格式不正确的第一个权杖。

sync-sasl-the-servers-scram-challenge-isnt-text = 服务器的 SCRAM 挑战不是文字。

sync-sasl-the-server-refused-the-sign-in-2 = 服务器拒绝了登录（{ $error }）。

sync-sasl-the-server-asked-for-a-scram = 服务器要求使用 Picacho 不认得的 SCRAM 扩充功能。

sync-sasl-the-servers-scram-challenge-has-no = 服务器的 SCRAM 挑战没有 nonce。

sync-sasl-the-servers-scram-nonce-doesnt-extend = 服务器的 SCRAM nonce 不是 Picacho 的 nonce 的延伸，未登录。

sync-sasl-the-servers-scram-challenge-has-no-2 = 服务器的 SCRAM 挑战没有 salt。

sync-sasl-the-servers-scram-salt-isnt-base64 = 服务器的 SCRAM salt 不是 base64。

sync-sasl-the-servers-scram-challenge-has-no-3 = 服务器的 SCRAM 挑战没有迭代次数。

sync-sasl-the-servers-scram-iteration-count-isnt = 服务器的 SCRAM 迭代次数不是数字。

sync-sasl-the-server-asked-for-scram-iterations = 服务器要求 { $iterations } 次 SCRAM 迭代，Picacho 最多允许 { $max_iterations } 次。

sync-sasl-the-password-has-a-character-scram = 密码中有 SCRAM 登录无法使用的字符。

sync-sasl-the-servers-sign-in-challenge-isnt = 服务器的登录挑战不是 base64。

sync-sasl-it-needs = { $status }；需要：{ $scope }

## Sieve

sync-sieve-the-server-named-a-filter-script = 服务器指定的筛选器脚本名称中含有换行。

sync-sieve-this-server-cant-run-another-script = 这部服务器无法运行 Picacho 以外的其他脚本。

sync-sieve-this-server-cant-send-vacation-replies = 这部服务器无法发送休假自动回复。

sync-sieve-write-the-vacation-replys-message = 请撰写休假自动回复的内容。

sync-sieve-enter-dates-like-2026-12-24 = 请输入如 2026-12-24 的日期。

sync-sieve-this-server-cant-limit-vacation-replies = 这部服务器无法将休假自动回复限定在特定日期。

sync-sieve-enter-the-time-zone-like-0100 = 请输入如 +0100 的时区。

sync-sieve-this-server-cant-send-vacation-replies-2 = 这部服务器无法以低于每日一次的频率发送休假自动回复。

sync-sieve-enter-the-address-the-vacation-reply = 请输入休假自动回复的发件地址。

sync-sieve-this-server-cant-keep-copies-of = 这部服务器无法保留休假自动回复的副本。

sync-sieve-each-filter-needs-something-to-look = 每个筛选器都需要指定要比对的内容。

sync-sieve-this-server-cant-match-patterns-in = 这部服务器无法在筛选器中比对样式。

sync-sieve-this-server-cant-filter-on = 这部服务器无法依“{ $label }”（{ $ext }）筛选。

sync-sieve-enter-a-size-in-kilobytes-such = 请输入以 KB 为单位的大小，例如 5000。

sync-sieve-name-the-header-the-filter-looks = 请指定筛选器要检查的标头。

sync-sieve-this-server-cant-file-mail-into = 这部服务器无法将邮件归入文件夹。

sync-sieve-isnt-a-folder-filters-can-use = “{ $folder }”不是筛选器可用的文件夹。

sync-sieve-this-server-cant-mark-mail-read = 这部服务器无法透过筛选器将邮件标示为已读。

sync-sieve-this-server-cant-star-mail-from = 这部服务器无法透过筛选器为邮件加上星标。

sync-sieve-enter-the-one-address-mail-is = 请输入邮件要转发到的唯一地址。

sync-sieve-this-server-cant-send-a-copy = 这部服务器无法在转发副本的同时保留原邮件。

sync-sieve-this-server-cant-refuse-mail-from = 这部服务器无法透过筛选器拒收邮件。

sync-sieve-this-server-cant-label-mail-from = 这部服务器无法透过筛选器为邮件加上标签。

sync-sieve-the-filter-server-closed-the-connection = 筛选器服务器已中断连接。

sync-sieve-the-filter-servers-reply-is-too = 筛选器服务器的回应太长。

sync-sieve-the-filter-server-sent-too-much = 筛选器服务器发送了过多数据。

sync-sieve-the-filter-server-refused-to = { $what ->
        [start-encryption] 筛选器服务器拒绝启动加密：{ $explain }
        [list-scripts] 筛选器服务器拒绝列出筛选器脚本：{ $explain }
        [read-filters] 筛选器服务器拒绝读取 Picacho 的筛选器：{ $explain }
        [turn-off] 筛选器服务器拒绝关闭筛选器：{ $explain }
        [remove] 筛选器服务器拒绝移除筛选器：{ $explain }
       *[turn-on] 筛选器服务器拒绝打开筛选器：{ $explain }
    }

sync-sieve-offers-no-filter-server-managesieve-on = { $host } 在连接端口 { $port } 上没有提供筛选器服务器（ManageSieve）

sync-sieve-the-filter-server-refused-the-connection = 筛选器服务器拒绝了连接：{ $text }

sync-sieve-s-filter-server-doesnt-offer-encryption = { $host } 的筛选器服务器不提供加密（STARTTLS），Picacho 不会登录。

sync-sieve-unexpected-data-from-the-filter-server = 加密启动前收到筛选器服务器传来的非预期数据。

sync-sieve-tls-with-s-filter-server-failed = 与 { $host } 筛选器服务器的 TLS 连接失败：{ $error }

sync-sieve-the-filter-server-failed-after-starttls = 筛选器服务器在 STARTTLS 之后失败：{ $text }

sync-sieve-the-filter-server-offers-no-sign = 筛选器服务器没有提供 Picacho 支持的登录方式。

sync-sieve-the-filter-server-is-busy-try = 筛选器服务器忙碌中，请稍后再试。

sync-sieve-the-filter-server-refused-the-sign = 筛选器服务器拒绝了登录：{ $reply }

sync-sieve-the-filter-server-isnt-answering = 筛选器服务器没有回应：{ $explain }

sync-sieve-the-filter-server-sends-this-account = 筛选器服务器将此账号导向域名以外的 { $host }，Picacho 不会在该处登录。

sync-sieve-this-accounts-filters-are-kept-on = 此账号的筛选器存放在 { $authority }，请将它设为筛选器服务器。

sync-sieve-the-filter-server-didnt-say-what = 筛选器服务器没有说明其筛选器能做什么。

sync-sieve-the-filter-server-cant-take-the = 筛选器服务器无法接受这些筛选器：{ $explain }

sync-sieve-the-filter-server-rejected-the-filters = 筛选器服务器拒绝了这些筛选器：{ $explain }

sync-sieve-the-filter-server-refused-to-save = 筛选器服务器拒绝保存这些筛选器：{ $explain }

sync-sieve-from = 发件人

sync-sieve-to = 收件人

sync-sieve-to-or-cc = 收件人或副本

sync-sieve-cc = 副本

sync-sieve-bcc = 密件副本

sync-sieve-subject = 主旨

sync-sieve-mailing-list = 邮件列表

sync-sieve-text = 文字

sync-sieve-larger-than-kb = 大于（KB）

sync-sieve-header = 标头

sync-sieve-delivered-to = 投递至

sync-sieve-contains = 包含

sync-sieve-is = 等于

sync-sieve-matches = 符合

sync-sieve-matches-the-pattern = 符合样式

sync-sieve-address-book = 通讯录

sync-sieve-this-server-cant-look-in-lists = 这部服务器无法用此筛选器查找通讯录或列表。

sync-sieve-isnt-a-list-filters-can-use = “{ $list }”不是筛选器可用的列表。

sync-sieve-this-server-cant-notify = 这部服务器无法透过筛选器发送通知。

sync-sieve-this-server-cant-leave-out-failure-notices = 这部服务器无法关闭筛选器转送邮件的失败通知。

sync-sieve-enter-the-address-notified = 请输入要通知的唯一地址。

sync-sieve-the-account-has-no-room-for = 账号已无空间容纳更多筛选器

sync-sieve-the-server-is-busy-try-again = 服务器忙碌中，请稍后再试

sync-sieve-the-script-doesnt-exist = 脚本不存在

sync-sieve-a-script-by-that-name-already = 已有同名的脚本

sync-sieve-the-script-is-in-use = 脚本正在使用中

sync-sieve-the-accounts-filters-are-kept-on = 此账号的筛选器存放在另一部服务器（{ $server }）

sync-sieve-the-accounts-filters-are-kept-on-unnamed = 此账号的筛选器存放在另一部服务器（未指定名称）

## Sieve 解析

sync-sieve-parse-a-comment-in-the-script-isnt = 脚本中有注解未结束。

sync-sieve-parse-a-string-in-the-script-isnt = 脚本中有字符串未结束。

sync-sieve-parse-a-text-string-in-the-script = 脚本中有 text: 字符串未结束。

sync-sieve-parse-the-script-has-a-character-sieve = 脚本中有 Sieve 不使用的字符：{ $character }

sync-sieve-parse-the-script-nests-too-deeply = 脚本的嵌套层数过深。

sync-sieve-parse-line = 第 { $line } 行

sync-sieve-parse-require-comes-first = “require”必须放在所有其他指令之前，且不能在任何区块内。

sync-sieve-parse-require-names-extensions = “require”接受脚本所使用的扩充功能名称，可以是一个字符串或字符串列表。

sync-sieve-parse-this-server-doesnt-have = 这部服务器没有“{ $extension }”扩充功能。

sync-sieve-parse-comes-only-after-an-if = “{ $command }”只能紧接在“if”或“elsif”之后。

sync-sieve-parse-needs-a-test-and-a-block = “{ $command }”的写法不符合 Sieve 的规定：“if”和“elsif”需要一个测试和一个区块，“else”只需要一个区块。

sync-sieve-parse-takes-no-test = “{ $command }”不接受测试：结尾是否漏了“;”？

sync-sieve-parse-needs-the-extension = “{ $command }”需要在“require”中加入“{ $extension }”扩充功能。

sync-sieve-parse-ihave-names-extensions = “ihave”接受扩充功能名称，可以是一个字符串或字符串列表。

sync-sieve-parse-error-takes-a-message = “error”只接受一条消息。

sync-sieve-parse-environment-takes = “environment”接受一个项目名称，以及要与它比较的值。

sync-sieve-parse-convert-takes = “convert”接受原类型、目标类型和参数列表。

sync-sieve-parse-argument-doesnt-fit = “{ $command }”在这里不能使用“{ $argument }”。

sync-sieve-parse-write-it-like = “{ $argument }”请这样写：{ $example }

sync-sieve-parse-needs-a-time-limit = “{ $argument }”还需要“:bytimerelative”或“:bytimeabsolute”。

sync-sieve-the-script-is-too-long = 脚本太长：Picacho 最多上传 { $kb } KB 的脚本。

sync-sieve-the-script-has-a-control-character = 脚本中有控制字符，Sieve 不允许。

sync-sieve-parse-the-script-has-something-where-a = 脚本中本应是指令的位置出现了其他内容。

sync-sieve-parse-a-block-in-the-script-isnt = 脚本中有区块未结束。

sync-sieve-parse-a-command-in-the-script-doesnt = 脚本中有指令没有以 ; 或区块结尾。

sync-sieve-parse-a-list-in-the-script-isnt = 脚本中有列表的写法不正确。

sync-sieve-parse-a-test-list-in-the-script = 脚本中有测试列表的写法不正确。

sync-sieve-parse-the-script-has-something-where-a-2 = 脚本中本应是测试的位置出现了其他内容。

sync-sieve-parse-the-script-has-an-unmatched-closing = 脚本中有未配对的右大括号。

## SMTP

sync-smtp-the-address-this-message-is-from = 这封邮件的发件地址已从 { $email } 移除（设置 → 发送）。请在“发件人”中选择其他地址。

sync-smtp-the-address-in-from-isnt-valid = “发件人”中的地址无效。

sync-smtp-add-at-least-one-recipient = 请至少添加一位收件人。
sync-smtp-isnt-a-valid-address = “{ $to }”不是有效的地址。
sync-smtp-enter-a-valid-reply-to-address = 请输入有效的回复地址。
sync-smtp-the-picture-cant-be-read = 无法读取图片 { $path }。
sync-smtp-attachments-are-too-large-to-send = 附件太大，无法以电子邮件发送。请改以链接分享。
sync-smtp-the-attachment-cant-be-read = 无法读取附件 { $path }。
sync-smtp-the-outgoing-server-closed-the-connection = 发件服务器已关闭连接。
sync-smtp-the-outgoing-server-sent-an-invalid = 发件服务器传来无效的回应。
sync-smtp-invalid-smtp-command = 无效的 SMTP 指令
sync-smtp-offers-no-sign-in-method-picacho = { $host } 没有提供 Picacho 支持的登录方式。
sync-smtp-offers-no-sign-in-method-it-offers = { $host } 没有提供 Picacho 支持的登录方式（它提供 { $methods }）。
sync-smtp-no-reply-to-the-message = 对该邮件没有回应
sync-smtp-tls-with-failed = 与 { $host } 的 TLS 连接失败：{ $error }
sync-smtp-refused-the-connection = { $host } 拒绝连接：{ $explained }
sync-smtp-doesnt-offer-starttls-on-port-picacho = { $host } 在连接端口 { $port } 上不提供 STARTTLS；Picacho 只会透过加密连接发信。如果此服务器一开始就使用 TLS，请为它打开“一开始就使用 TLS”。
sync-smtp-refused-starttls = { $host } 拒绝 STARTTLS：{ $explained }
sync-smtp-unexpected-data-from-before-encryption-started = 在加密开始前收到来自 { $host } 的非预期数据；没有发送任何内容。
sync-smtp-the-message-went-to-its-other = 邮件已发送给其他收件人，但未发送给 { $address }。
sync-smtp-this-message-is-with-its-attachments = 这封邮件连同附件共 { $size }；{ $host } 最多接受 { $limit }。请移除附件，或改以链接分享。
sync-smtp-cant-promise-this-message-stays-encrypted = { $host } 无法保证这封邮件全程保持加密（它不提供 REQUIRETLS），因此未发送。请关闭“要求传输加密”（设置 → { $email } → 发送）以仍然发送。
sync-smtp-cant-send-to-or-from-addresses = { $host } 无法发送给或使用带有重音符号或非拉丁字母的地址（没有 SMTPUTF8）。
sync-smtp-the-message-went-to-some-recipients = 邮件只发送给了部分收件人。
sync-smtp-refused-to-start-another-message = { $host } 拒绝开始另一封邮件：{ $explained }
sync-smtp-the-server-refused-the-recipient = 服务器拒绝收件人 { $to }。
sync-smtp-the-message-went-to-some-recipients-2 = 邮件已发送给部分收件人，但服务器拒绝了 { $to }。
sync-smtp-took-none-of-this-messages-recipients = { $host } 没有接受这封邮件的任何收件人（太多）。
sync-smtp-isnt-a-valid-address-2 = “{ $address }”不是有效的地址。
sync-smtp-cant-promise-this-message-stays-encrypted-2 = { $host } 无法保证这封邮件全程保持加密（没有 REQUIRETLS），因此未发送。
sync-smtp-this-message-is-accepts-up-to = 这封邮件为 { $size }；{ $host } 最多接受 { $limit }。
sync-smtp-cant-send-to-this-address-no = { $host } 无法发送给此地址（没有 SMTPUTF8）。
sync-smtp-cant-take-this-messages-8-bit = { $host } 无法接受这封邮件的 8 比特内容（没有 8BITMIME）。
sync-smtp-isnt-a-valid-address-3 = “{ $address }”不是有效的地址。
sync-smtp-the-server-refused-to-send-from = 服务器拒绝以 { $address } 发信：{ $explained }
sync-smtp-the-server-refused-the-recipient-2 = 服务器拒绝收件人 { $address }：{ $explained }
sync-smtp-enter-valid-recipient-email-addresses-separated = 请输入有效的收件人电子邮件地址，以逗号分隔
sync-smtp-the-outgoing-server-cant-hold-this = 发件服务器无法保留这封邮件直到预定时间。
sync-smtp-mb = { $megabytes } MB
sync-smtp-that-mailbox-doesnt-exist = 该邮箱不存在
sync-smtp-that-domain-doesnt-exist-or-takes = 该域名不存在，或不接收邮件
sync-smtp-that-address-isnt-valid = 该地址无效
sync-smtp-that-person-has-moved-and-no = 该人已搬离，不再在那里收信
sync-smtp-the-server-wont-send-from-this = 服务器不会以此地址发信
sync-smtp-that-domain-takes-no-mail-null = 该域名不接收邮件（null MX）
sync-smtp-that-mailbox-isnt-taking-mail-now = 该邮箱目前不接收邮件
sync-smtp-that-mailbox-is-full = 该邮箱已满
sync-smtp-the-message-is-too-large = 邮件太大
sync-smtp-the-servers-storage-is-full = 服务器的保存空间已满
sync-smtp-the-recipients-server-couldnt-be-reached = 无法连接到收件人的服务器
sync-smtp-the-recipients-domain-couldnt-be-routed = 无法将邮件递送到收件人的域名
sync-smtp-too-many-recipients-for-one-message = 一封邮件的收件人太多
sync-smtp-the-server-cant-take-this-messages = 服务器无法接受这封邮件的格式
sync-smtp-the-server-refused-this-by-its = 服务器依其政策拒绝了这项请求
sync-smtp-the-sign-in-wasnt-accepted = 登录未被接受
sync-smtp-this-account-is-disabled = 此账号已禁用
sync-smtp-spf-says-this-server-may-not = SPF 指出这部服务器不得代表此地址发信
sync-smtp-the-message-failed-the-receiving-servers = 这封邮件未通过接收服务器的发件人检查
sync-smtp-the-server-cant-keep-the-message = 服务器无法让邮件全程保持加密
sync-smtp-the-server-cant-take-this-now = 服务器目前无法接受，之后可能可以
sync-smtp-the-outgoing-server-refused-ehlo = 发件服务器拒绝 EHLO：{ $explained }
sync-smtp-refused-the-sign-in-with = { $host } 拒绝以 { $name } 登录：{ $why }
sync-smtp-the-server-refused-the-message = 服务器拒绝了这封邮件：{ $explained }
sync-smtp-the-server-couldnt-fetch-the-message = 服务器无法取得要发送的邮件：{ $explained }
sync-smtp-smtp-delivery-failed-your-draft-has = SMTP 发送失败。你的草稿已保留；请检查服务器和账号设置。
sync-smtp-the-server-refused-to-send-from-2 = 服务器拒绝以 { $from } 发信：{ $explained }
sync-smtp-encrypted-mail-with-bcc-cant-be = 含有密件副本的加密邮件无法透过 { $service } 发送，否则会泄漏谁收到密件副本。请分别发送给他们，或关闭加密。
sync-stream-mail-server-response-exceeds-the-32 = 邮件服务器的回应超过 32 MB 的工作阶段指令上限
sync-stream-compressed-imap-stream = 压缩的 IMAP 串流：{ $error }
sync-stream-the-server-ended-compression = 服务器结束了压缩
sync-websocket-the-jmap-server-agreed-to-more = JMAP 服务器同意了多个 WebSocket 扩充功能。
sync-websocket-the-jmap-server-turned-on-a = JMAP 服务器打开了未被要求的 WebSocket 扩充功能。
sync-websocket-the-jmap-server-asked-for-a = JMAP 服务器要求的压缩窗口比 Picacho 使用的小。
sync-websocket-the-jmap-server-agreed-to-websocket = JMAP 服务器同意 WebSocket 压缩，但使用了 Picacho 不认得的设置。
sync-websocket-the-jmap-server-agreed-to-websocket-2 = JMAP 服务器同意 WebSocket 压缩，但缺少被要求的内容。
sync-websocket-the-jmap-server-sent-a-websocket = JMAP 服务器传来无法解压缩的 WebSocket 消息。
sync-websocket-the-jmap-server-sent-too-large = JMAP 服务器传来的 WebSocket 消息太大。
sync-websocket-the-websocket-address-isnt-valid = WebSocket 地址无效。
sync-websocket-the-websocket-address-doesnt-use-wss = WebSocket 地址未使用 wss://。
sync-websocket-the-websocket-address-has-no-host = WebSocket 地址没有主机。
sync-websocket-tls-with-failed = 与 { $host } 的 TLS 连接失败：{ $error }
sync-websocket-the-jmap-servers-websocket-address-isnt = JMAP 服务器的 WebSocket 地址无效。
sync-websocket-the-jmap-server-no-longer-accepts = JMAP 服务器已不再接受此登录。
sync-websocket-the-jmap-server-didnt-open-the = JMAP 服务器没有打开 WebSocket：{ $reply }
sync-websocket-the-jmap-servers-websocket-answer-is = JMAP 服务器的 WebSocket 回应太长。
sync-websocket-the-jmap-servers-answer-didnt-upgrade = JMAP 服务器的回应没有升级为 WebSocket。
sync-websocket-the-jmap-servers-websocket-answer-doesnt = JMAP 服务器的 WebSocket 回应与请求不符。
sync-websocket-the-jmap-server-didnt-agree-to = JMAP 服务器不同意透过 WebSocket 使用 JMAP。
sync-websocket-the-jmap-server-sent-a-websocket-2 = JMAP 服务器传来设置了保留比特的 WebSocket 框架。
sync-websocket-the-jmap-server-sent-a-masked = JMAP 服务器传来经过遮罩的 WebSocket 框架。
sync-websocket-the-jmap-server-sent-an-invalid = JMAP 服务器传来无效的 WebSocket 控制框架。
sync-websocket-the-jmap-server-sent-a-websocket-3 = JMAP 服务器传来没有对应消息的 WebSocket 接续框架。
sync-websocket-the-jmap-server-started-a-websocket = JMAP 服务器在一则 WebSocket 消息中开始了另一则。
sync-websocket-the-jmap-server-sent-a-binary = JMAP 服务器传来二进位的 WebSocket 消息。
sync-websocket-the-jmap-server-sent-text-that = JMAP 服务器传来不是 UTF-8 的文字。
sync-websocket-the-jmap-server-sent-an-unknown = JMAP 服务器传来未知的 WebSocket 框架。
sync-wire-mail-server-response-exceeds-the-32 = 邮件服务器的回应超过 32 MB 的工作阶段指令上限
sync-wire-mail-server-command-timed-out = 邮件服务器指令逾时
sync-rest-it-no-longer-exists-at-the = 它在服务器上已不存在。
sync-rest-your-sign-in-expired-reconnect-the = 你的登录已过期。请在“设置”中重新连接账号。
sync-rest-the-server-pointed-elsewhere = { $service } 指向了其他地方；请求未发出。
sync-rest-couldnt-reach = 无法连接到 { $service }。请检查你的网络连接。
sync-rest-didnt-accept-the-sign-in = { $service } 不接受此登录：{ $message }
sync-rest-is-limiting-requests = { $service } 正在限制请求（{ $status }）；Picacho 稍后会再试。
sync-rest-answered = { $service } 回应 { $status }：{ $message }
sync-rest-the-answer-was-too-large = 服务器的回应太大。
sync-gmail-gmail-left-a-request-unanswered = Gmail 有部分请求没有回应。请再试一次。
sync-gmail-gmail-sent-no-source = Gmail 没有发送邮件的原始内容。
sync-gmail-gmail-answered-a-batch-in-a = Gmail 以 Picacho 无法读取的格式回应。
sync-graph-signed-or-encrypted-mail-this-large = 这么大的已签署或加密邮件无法完整透过 Microsoft 365 发送：请关闭格式（之后会以内嵌 PGP 发送）、分开发送文件，或关闭签署和加密。
sync-graph-microsoft-gave-nowhere-to-upload = Microsoft 365 没有提供上传附件的位置。
sync-graph-the-message-is-too-large-to = 这封邮件太大，无法一次完整保存到 Microsoft 365。
sync-ews-couldnt-reach-the-exchange-server = 无法连接到位于 { $url } 的 Exchange 服务器。请检查你的网络连接。
sync-ews-exchange-didnt-accept-the-sign-in = Exchange 不接受此登录。请检查用户名（DOMAIN\name 或 name@domain）和密码。
sync-ews-this-server-accepts-only-basic-sign-in = 这部 Exchange 服务器只接受基本登录，这会直接发送你的密码，而不是密码的证明。如果你信任此服务器，请打开“允许基本登录”后再试一次。
sync-ews-basic-sign-in-is-only-sent-over-https = 基本登录会直接发送你的密码，因此 Picacho 只会透过 HTTPS 用于账号自己的 Exchange 服务器。
sync-ews-exchange-wont-hold-the-stream-open = Exchange（或途中的某个环节）一直立刻结束等待新邮件；因此改为每半分钟检查一次收件箱。
sync-ews-exchange-answered = Exchange 回应 { $status }：{ $message }
sync-activesync-folders-changed = 服务器上的文件夹已更改。请重试。
sync-activesync-device-not-allowed = Exchange 不允许 Picacho 同步此邮箱。你的组织可能需要允许此设备。
sync-activesync-wipe-requested = 你的组织要求清除此设备。Picacho 没有这样做，并已停止同步此账户。
sync-activesync-policy-refused = 你的组织要求设备密码或加密，而 Picacho 不会强制执行。
# $status: a number the server answered with
sync-activesync-answered = Exchange ActiveSync 回应状态 { $status }。
sync-activesync-not-offered = 此服务器不提供 Exchange ActiveSync。
sync-feed-isnt-a-calendar-address = { $url } 不是日历的地址：日历地址以 webcal://、https:// 或 http:// 开头。
sync-feed-couldnt-reach = 无法连接到 { $host }
sync-feed-answered = { $host } 回应 { $status }
sync-feed-is-too-large = { $host } 上的日历太大，无法订阅。
sync-feed-isnt-a-calendar = { $host } 传来的内容不是日历。
sync-feed-proton-booking-page = 这是 Proton 日历的预约页面，用于在浏览器中预约时间，而不是可订阅的日历。Proton 日历的公开链接以 calendar.ics 结尾。
sync-google-youre-not-a-guest-of-this-event = Google 没有将你列为此活动的来宾。
sync-google-photo-too-large = 这位联系人的相片太大，无法发送给 Google。请使用较小的相片。
sync-google-photo-unreadable = 这位联系人的相片不是 Picacho 能读取的图片，因此不会发送给 Google。
sync-proton-pim-proton-answered = Proton 回应 { $status }（代码 { $code }）：{ $message }
sync-proton-pim-this-contact-couldnt-be-read-whole = 这位 Proton 联系人有一部分无法在这里读取或验证，因此不会在这里变更：保存会遗失那一部分。请在 Proton Mail 中编辑。
sync-proton-pim-proton-didnt-take-the-contact = Proton 没有接受该联系人：{ $message }
sync-proton-pim-proton-didnt-take-the-event = Proton 没有接受该活动：{ $message }
sync-proton-pim-this-calendars-keys-couldnt-be = 无法解锁此日历的密钥。
sync-proton-pim-this-proton-calendar-is-read-only = 这个 Proton 日历是唯读的。
sync-proton-pim-proton-didnt-delete-the-contact = Proton 没有删除该联系人。
sync-proton-calendar-not-a-proton-id = Proton 回应了 Picacho 不接受的识别码。
sync-proton-calendar-name-too-long = Proton 日历的名称最多 { $most } 个字符。
sync-proton-calendar-no-address-for-a-calendar = 这个 Proton 账号没有可拥有日历的地址。
sync-proton-calendar-not-an-address = Proton 不接受 { $email } 作为来宾的地址。
sync-proton-calendar-too-many-guests = Proton 日历的活动最多有 { $most } 位来宾。
sync-proton-calendar-uid-unusable = 这个活动的识别码无法保存在 Proton 日历中。
sync-proton-calendar-not-an-answer = Proton 日历接受“接受”、“可能”和“拒绝”作为回复。
sync-proton-calendar-not-a-guest = Proton 日历没有将你列为此活动的来宾。
sync-proton-aliases-this-sign-in-has-no-pass-access = Proton 没有让 Picacho 的登录访问 Proton Pass（Proton 保存别名的地方）（缺少：{ $missing }）。
sync-proton-aliases-pass-has-an-extra-password = Proton 拒绝此工作阶段使用 Proton Pass（代码 9108）：它需要账号的 Pass 额外密码（请在“设置 → 转发”中随 Proton 账号输入），若没有，则需要 Proton 允许其访问 Pass 的注册。
sync-proton-aliases-the-pass-extra-password-is-wrong = Proton 不接受 Proton Pass 的额外密码。
sync-proton-aliases-pass-is-locked = 此工作阶段的 Proton Pass 已以 PIN 锁定。请在 Proton Pass 中解锁，然后再试一次。
sync-proton-aliases-this-registration-has-no-pass-access = Proton 没有让 Picacho 用于 Proton Pass 的工作阶段（{ $app }）访问 Pass，而账号也没有可取得访问权的 Pass 额外密码。其权限范围：{ $scopes }。
sync-proton-aliases-sign-in-to-proton-pass = 请登录 Proton Pass 以管理这些别名。
sync-proton-aliases-proton-ended-the-pass-session = Proton 已结束 Proton Pass 工作阶段。请重新登录 Proton Pass 以管理这些别名。
sync-proton-aliases-addresses-dont-have-that = { $email } 是账号自己的 Proton 地址之一，没有这项功能；只有 Proton Pass 的别名才有。
sync-proton-aliases-proton-doesnt-let-this-account-delete-addresses = Proton 不允许此账号删除地址。请改为将它关闭。
sync-proton-aliases-not-a-proton-alias = { $email } 不是此 Proton 账号的别名。
sync-proton-aliases-not-a-proton-contact = 该联系人不是 Proton 别名的联系人。
sync-proton-aliases-not-a-proton-mailbox = 这不是 Proton 的别名邮箱之一。
sync-proton-aliases-a-pass-key-wouldnt-open = 无法用此账号的密钥打开 Proton Pass 密钥。
sync-proton-aliases-proton-wont-make-more-aliases = Proton 在此方案上不会再创建更多别名。
sync-proton-aliases-proton-no-longer-offers-that-domain = Proton 已不再提供该域名。请选择其他域名。
sync-proton-aliases-proton-has-no-mailbox-to-forward = Proton 没有可转发别名的邮箱。
sync-proton-aliases-the-new-alias-was-made-but = 新别名已创建，但无法读取 Proton 的回应。请刷新以查看。
sync-proton-aliases-proton-didnt-give-a-reverse-alias = Proton 没有提供写信给 { $contact } 的地址。
sync-sieve-smaller-than-kb = 小于（KB）
sync-sieve-has-attachments = 有附件
sync-dav-the-server-didnt-add-it = 服务器没有添加它。
sync-dav-the-server-didnt-say-where-it = 服务器没有说明它把它放在哪里。
sync-dav-that-name-cant-be-used = 该名称无法使用。
sync-dav-the-server-didnt-change-the-binding = 服务器没有移动或链接它。
sync-dav-that-would-put-a-collection-inside = 这样会把集合放进它自己里面。
sync-dav-something-already-has-that-name = 那里已有东西使用该名称。
sync-dav-acl-that-conflicts-with-access-the = 这与服务器固定保留的访问权限冲突。
sync-dav-acl-the-server-only-takes-simpler = 服务器只接受比这更简单的共用方式。
sync-dav-acl-the-server-doesnt-offer-that = 服务器不提供这种访问权限。
sync-dav-acl-the-server-doesnt-know-that = 服务器不认识该人。
sync-dav-acl-the-server-requires-an-entry = 服务器要求保留一项它自己的访问权限。
sync-dav-acl-the-server-didnt-change-who = 服务器没有变更谁有访问权限。
sync-jcal-the-data-is-malformed = 日历或联系人数据格式不正确。
sync-tzdist-the-answer-is-too-large = 时区服务的回应太大。
sync-tzdist-the-address-isnt-valid = 时区服务的地址无效。
sync-tzdist-the-address-must-start-with-https = 时区服务的地址必须以 https:// 开头。
sync-tzdist-the-service-pointed-elsewhere = 时区服务指向了另一个网站。
sync-tzdist-couldnt-reach-the-time-zone-service = 无法连接到时区服务。
sync-tzdist-the-service-doesnt-have-that-zone = 时区服务没有该时区。
sync-tzdist-the-service-answered = 时区服务回应 { $status }。
sync-tzdist-the-services-answer-couldnt-be-read = 无法读取时区服务的回应。
sync-tzdist-the-service-doesnt-offer-time-zones = 时区服务不提供时区。
sync-caldav-share-type-a-name-or-address = 请输入名称或地址。
sync-caldav-share-the-server-didnt-keep-your-hours = 日历服务器没有保存你的工作时间。
sync-ical-participants = 参与者
sync-ical-places = 地点
sync-ical-resources = 资源
sync-ical-links = 链接
sync-ical-about = 关于
sync-ical-in-the-calendar = { $calendar ->
    [hebrew] 依希伯来历
    [chinese] 依农历
    [dangi] 依韩国历
    [ethiopic] 依埃塞俄比亚历
    [ethioaa] 依埃塞俄比亚历
    [coptic] 依科普特历
    [persian] 依波斯历
    [indian] 依印度国历
    [buddhist] 依佛历
    [japanese] 依日本历
    [roc] 依民国历
    [julian] 依儒略历
    [islamic] 依伊斯兰历
    [islamic-civil] 依伊斯兰历
    [islamic-tbla] 依伊斯兰历
    [islamic-rgsa] 依伊斯兰历
    [islamic-umalqura] 依伊斯兰历（乌姆库拉）
   *[other] 依 { $calendar } 历
}
sync-caldav-this-calendar-cant-repeat-events-in = 此日历无法依{ $calendar }历重复活动。
sync-webpush-the-push-message-is-malformed = 服务器传来的推播消息格式不正确。
sync-webpush-the-push-message-couldnt-be-decrypted = 无法解密服务器传来的推播消息。
sync-jmap-push-the-push-address-isnt-valid = 推播地址不是有效的 https:// 地址。
sync-jmap-push-the-server-refused-the-subscription = JMAP 服务器拒绝了推播订阅：{ $reason }
sync-imap-extra-that-filter-name-cant-be-used = 该名称无法使用。
sync-imap-extra-the-server-didnt-sign-out = IMAP 服务器没有注销。
sync-imap-extra-the-server-wont-run-scripts-for = 服务器不会对此文件夹运行筛选器。
sync-imap-this-accounts-mail-is-on = 这个账号的邮件在 { $host } 上。请将收信服务器改为它。
sync-imap-that-folder-is-kept-on-another = 该文件夹保存在另一部服务器上。
sync-smtp-thats-not-a-domain-name = 这不是域名名称。
sync-smtp-the-server-cant-start-delivering-queued = 无法要求 { $host } 投递等待中的邮件（没有 ETRN）。
sync-smtp-the-server-refused-to-deliver-queued = 服务器拒绝投递等待中的邮件：{ $explained }
sync-smtp-odmr-doesnt-relay-mail-on-demand = { $host } 不提供依需求转送邮件（没有 ATRN）。
sync-smtp-odmr-the-relay-refused = 转送服务器拒绝交出邮件：{ $explained }
sync-smtp-odmr-the-relay-closed-the-connection = 转送服务器已关闭连接。
sync-smtp-odmr-a-relayed-message-is-too-large = 转送的邮件太大。
sync-smtp-odmr-the-relay-sent-too-many-messages = 转送服务器一次传来太多邮件。
sync-ical-related-to = 相关项目
sync-ical-related = { $kind } { $target }
sync-ical-related-with-gap = { $kind } { $target }（{ $minutes } 分钟）
sync-ical-groups = 群组
sync-ical-data = 数据
sync-smtp-mtqp-not-a-tracking-server = 服务器没有以邮件追踪服务器的身份回应。
sync-smtp-mtqp-the-server-closed-the-connection = 追踪服务器已关闭连接。
sync-smtp-mtqp-the-answer-is-too-long = 追踪服务器的回应太长。
sync-smtp-mtqp-refused = { $host } 拒绝追踪邮件：{ $explained }
sync-smtp-mtqp-wouldnt-say = { $host } 不愿说明邮件的后续状况：{ $explained }
sync-smtp-mtqp-data-before-encryption = { $host } 在加密开始前就发送了数据。
sync-smtp-mtqp-couldnt-find = 找不到追踪服务器 { $host }。
sync-smtp-mtqp-couldnt-connect = 无法连接到追踪服务器 { $host }：{ $error }
sync-smtp-mtqp-not-tracked = 这封邮件发送时没有激活追踪。
sync-ldap-the-directory-sent-an-answer = 目录传来无法读取的回应。
sync-ldap-an-answer-from-the-directory-was-too-large = 目录的回应太大，无法读取。
sync-ldap-isnt-a-search-filter = “{ $filter }”不是搜索筛选条件，正确的例如 (objectClass=person)。
sync-ldap-isnt-an-ldap-address = “{ $url }”不是目录地址，正确的例如 ldaps://ldap.example.com/dc=example,dc=com。
sync-ldap-the-address-asks-for-an-extension = 目录地址要求使用扩充功能 { $name }，Picacho 不支持。
sync-ldap-the-directory-didnt-accept-the-user = 目录不接受该用户名或密码。
sync-ldap-the-directory-wants-a-stronger-sign = 目录要求比此连接上的密码更强的登录方式。
sync-ldap-the-directory-has-no-entry = 目录中没有项目 { $base }。请检查其地址中的基底 DN。
sync-ldap-the-directory-doesnt-let-this-user = 目录不允许此用户读取其中的人员。
sync-ldap-the-directory-sent-picacho-to-another = 目录将 Picacho 转介到另一部服务器（{ $to }）。请改用该服务器的地址。
sync-ldap-the-directory-is-busy-or-unavailable = 目录忙碌中或无法使用：{ $message }
sync-ldap-the-directory-answered = 目录回应错误 { $code }：{ $message }
sync-ldap-the-directory-closed-the-connection = 目录已关闭连接。{ $message }
sync-ldap-couldnt-connect-securely-to-the-directory = 无法安全地连接到目录：{ $error }
sync-ldap-a-client-certificate-needs-tls = 使用用户端凭证登录需要加密连接：ldaps:// 地址，或提供 StartTLS 的目录。
sync-ldap-the-directory-doesnt-offer-starttls = 目录不提供 StartTLS，因此其连接无法加密。若有 ldaps:// 地址，请使用它。{ $message }
sync-ldap-sign-in-with-both-a-user-and = 请同时提供用户（DN，或 Active Directory 的 user@domain）和密码，或两者都不填，以不登录的方式读取目录。
sync-ldap-the-directory-didnt-say-where-its = 目录没有说明其人员在哪里。请在其地址中加入基底 DN，例如 ldaps://ldap.example.com/dc=example,dc=com。
sync-ldap-type-part-of-a-name-or-address = 请输入名称或地址的一部分，以搜索目录。
sync-ldap-no-directory-server-was-found = 找不到目录服务器。
sync-ldap-name-the-directorys-server-or-its = 请指定目录的服务器（ldaps://ldap.example.com），或提供含其域名的基底 DN（ldap:///dc=example,dc=com），或以 user@domain 登录以便找到它。
sync-ldap-the-current-password-is-wrong = 当前密码不正确。
sync-ldap-the-directory-refused-the-new-password = { $said ->
        [nothing] 目录拒绝了新密码。
       *[why] 目录拒绝了新密码： { $message }
    }
sync-ldap-the-directory-doesnt-let-you-change = 目录不允许你更改此密码。
sync-ldap-changing-the-password-needs-encryption = 只能通过加密连接更改密码。
sync-ldap-the-directory-doesnt-change-passwords = 目录不提供更改密码的功能。
sync-ldap-the-directory-didnt-say-whether-the-password = 目录没有说明密码是否已更改。如果旧密码不能用了，请使用新密码。
sync-ldap-write-a-new-password = 请输入新密码。
sync-google-share-not-someone-to-share-with = 这不是可以共用的对象：请输入对方的地址。
sync-google-share-its-yours-already = 这已经是你的了；请与其他人共用。
sync-google-share-anyone = 任何人（公开）
sync-google-share-everyone-at = { $domain } 的所有人
sync-google-share-contacts-arent-delegated = Google 不允许此账号委派其联系人：Google Workspace 只允许其管理员许可的账号这样做，其他 Google 账号则不行。
sync-graph-share-exchange-doesnt-allow-that-access = Exchange 不允许他们有该访问权限。
sync-graph-share-your-organization = 你的组织
sync-graph-share-its-yours-already = 这已经是你的了；请与其他人共用。
sync-graph-share-not-an-address = 请输入要共用对象的地址。
sync-ews-share-only-calendars-have-free-busy = 只有日历可以共用为空闲/忙碌；请共用为读取，或读取和写入。
sync-ews-share-no-such-folder = Exchange 找不到该文件夹。
sync-ews-share-this-folder-isnt-shared = 这里只能共用日历和联系人文件夹。
sync-ews-share-too-many-entries = 这个文件夹已与超过 { $most } 个人和群组共用；请在 Outlook 中变更其共用设置。
sync-ews-share-an-entry-names-no-one = Exchange 列出了与此文件夹共用的某个对象，却没有说明是谁，因此不会在这里变更其共用设置；请在 Outlook 中变更。
sync-ews-share-everyone-in-your-organization = 你组织中的所有人
sync-ews-share-people-outside-your-organization = 你组织以外的人
sync-ews-share-its-yours-already = 这已经是你的了；请与其他人共用。
sync-ews-share-not-an-address = 请输入要共用对象的地址。
sync-oauth-dropbox-port-busy = 另一个应用程序正在使用连接端口 { $port }，而 Dropbox 会将登录结果传回这里。请关闭它后再试一次。
sync-oauth-dropbox-not-registered = 这个版本的 Picacho 没有 Dropbox 应用程序密钥（设置 → 开发人员 → 设置档中的 PICACHO_DROPBOX_APP_KEY）。
sync-proton-drive-no-access = Proton 没有让 Picacho 登录所用的工作阶段（{ $app }）访问 Proton Drive。其权限范围：{ $scopes }。

# src/sync/fido_secret.rs: security keys' hmac-secret.

fido-secret-this-security-key-isnt-set-up = 此安全密钥未为此设置。请使用其他密钥，或在“设置 → 隐私”中设置此密钥。

fido-secret-this-security-key-has-no-hmac-secret = 此安全密钥无法为 Picacho 保存密钥（缺少 FIDO2 的 hmac-secret 扩展）。大多数 FIDO2 密钥都有；较旧的仅支持 U2F 的密钥没有。

fido-secret-this-security-key-no-longer-verifies = 此安全密钥设置时使用了 PIN，但现在没有 PIN（是否已重置？）。请重新为它设置 PIN，或使用其他密钥。

fido-secret-the-security-key-didnt-answer = 安全密钥没有响应。请重试。

sync-smtp-the-plus-address-tag-isnt-valid = “{ $tag }”不能作为加号地址标签：请使用字母、数字、“-”、“_”或“.”，最多 40 个，且地址本身不含“+”。

sync-dav-server-collections-made-elsewhere = 日历、任务列表、笔记本和通讯录需在 Picacho 或其账户中创建。
sync-dav-server-collections-deleted-elsewhere = 日历、任务列表、笔记本和通讯录需在 Picacho 或其账户中删除。
sync-dav-server-read-only = 此集合对此应用为只读。
sync-dav-server-utf8 = 项目须以 UTF-8 文本发送。
sync-dav-server-wrong-kind = 这不是此集合类型的项目。
sync-dav-server-report-of-collection = 报告须向日历或通讯录请求。
sync-dav-server-report-not-offered = 不提供该报告。
sync-dav-server-this-device-only = 只有这部设备上的应用可以连接。
sync-dav-server-no-web-pages = 网页不能连接。
sync-dav-server-sign-in = 请使用 Picacho 为此应用提供的用户名和应用密码登录。
sync-dav-server-too-large = 太大，无法接收。
sync-dav-server-wrong-password = 这不是 Picacho 提供的应用密码，或已被撤销。
sync-dav-server-not-answered = 无法响应此请求。

sync-tuta-tuta-ended-this-session-sign-in = Tuta 已结束此会话。请重新登录。
sync-tuta-couldnt-reach-tuta = 无法连接 Tuta：{ $why }
sync-tuta-tuta-doesnt-accept-this-version = Tuta 不接受此版本的 Picacho。请更新 Picacho。
sync-tuta-tuta-says-this-account-cant = Tuta 表示此账户目前无法使用。
sync-tuta-tuta-didnt-accept-that-email = Tuta 不接受该邮箱地址和密码。
sync-tuta-this-sign-in-has-ended = 此登录已结束。请重新开始。
sync-tuta-enter-the-code-from-your = 输入身份验证器应用中的代码。
sync-tuta-tuta-didnt-accept-that-code = Tuta 不接受该代码。请输入当前代码。
sync-tuta-this-tuta-account-has-no = 此 Tuta 账户没有邮箱。
sync-tuta-that-folder-no-longer-exists = 该文件夹在 Tuta 上已不存在。
sync-tuta-that-attachment-is-no-longer = 该附件在 Tuta 上已不存在。
sync-tuta-the-message-couldnt-be-read = 无法读取该邮件。
sync-tuta-isnt-one-of-this-tuta = { $from } 不是此 Tuta 账户的地址。
sync-tuta-these-addresses-dont-exist = 以下地址不存在：{ $addresses }
sync-tuta-this-message-is-no-longer = 此邮件在 Tuta 上已不存在。

sync-proton-unavailable = 此 Picacho 副本没有 Proton 应用注册，因此 Proton Mail 只能通过 Proton Mail Bridge 连接。可在“设置 → 开发者”中添加。
sync-tuta-unavailable = 此 Picacho 副本没有 Tuta 客户端版本，因此无法添加 Tuta Mail。可在“设置 → 开发者”中设置。

sync-tuta-the-contact-couldnt-be-read = 无法读取该联系人。
sync-tuta-that-calendar-no-longer-exists = 该日历在 Tuta 上已不存在。
sync-tuta-the-event-couldnt-be-read = 无法读取该日程。

sync-tuta-only-shares-with-tuta-users = { $address } 不是 Tuta 地址。Tuta 只与 Tuta 用户共享日历。

sync-fido-use-a-security-key-here = 请在这里使用安全密钥。

sync-ical-travel-time = 路程时间

sync-ical-travel-minutes = { $minutes } 分钟

sync-ical-location-reminders = 地点提醒

sync-ical-on-arriving = 到达 { $places } 时

sync-ical-on-leaving = 离开 { $places } 时

sync-ical-on-connecting = 连接到车辆时

sync-ical-on-disconnecting = 离开车辆时

sync-ical-reminder = 提醒

sync-ical-formatted-notes = 带格式的备注

sync-ical-not-a-description = 该地址没有可显示的说明。

sync-imap-preauth-before-starttls = IMAP 服务器跳过了 STARTTLS（PREAUTH），因此 Picacho 关闭了未加密的连接

sync-imap-context-no-result = IMAP 服务器没有返回其持续更新的搜索的结果

sync-imap-context-invalid-update = 无效的 IMAP 搜索更新

sync-jmap-this-server-cant-sort-mail-so = 此服务器无法按此方式排序邮件。

sync-jmap-this-folder-is-no-longer-on = 此文件夹已不在服务器上。

sync-jmap-this-jmap-server-doesnt-share-folders = 此 JMAP 服务器不共享文件夹：它没有通讯录。

sync-jmap-the-server-didnt-share-the-folder = 服务器未共享该文件夹：{ $error }

sync-jmap-this-jmap-server-takes-no-uploads = 此 JMAP 服务器不接受上传。

sync-jmap-this-jmap-server-offers-no-downloads = 此 JMAP 服务器不提供下载。

sync-jmap-this-jmap-server-keeps-no-files = 此 JMAP 服务器不保存文件。

sync-jmap-the-server-didnt-keep-the-file = 服务器未保存该文件：{ $error }

sync-jmap-the-server-has-no-place-for-files = 服务器上没有 Picacho 可以存放文件的文件夹。

sync-jmap-the-file-is-too-large-to-attach = 文件太大，无法添加为附件。

sync-jmap-this-jmap-server-doesnt-snooze = 此 JMAP 服务器自身不支持推迟邮件。

sync-jmap-the-server-didnt-snooze = 服务器未推迟该邮件：{ $error }

sync-jmap-it-changed-on-the-server-meanwhile = 它在此期间已在服务器上更改。请重新查看后再试一次。

sync-jscal-task-lists-have-no-free-busy = 工作列表以只读或读写方式共享；空闲/忙碌是日历才有的选项。

sync-jscal-enter-an-email-address = 请输入电子邮件地址。

sync-jscal-the-server-didnt-add-the-invitation-address = 服务器未添加该地址：{ $error }

sync-jscal-the-server-didnt-change-the-invitation-address = 服务器未更改该地址：{ $error }

sync-jscal-the-server-didnt-remove-the-invitation-address = 服务器未移除该地址：{ $error }

sync-jscal-a-shared-calendar-cant-be-the-default = 与你共享的日历不能成为你在服务器上的默认日历。

sync-jscal-the-server-didnt-keep-the-default = 服务器未保留该默认设置：{ $error }

sync-oauth-dav-the-servers-sign-in-settings-must-be-https = 服务器的登录设置必须通过 https 读取。

sync-oauth-dav-the-servers-sign-in-settings-are-for-another = 服务器的登录设置属于另一台服务器。

sync-oauth-dav-the-server-doesnt-take-tokens-picacho-sends = 服务器不接受 Picacho 发送的登录令牌的形式。

sync-oauth-dav-doesnt-offer-browser-sign-in = { $host } 不支持通过浏览器登录。请改用密码。

sync-oauth-dav-doesnt-let-apps-register = 服务器的登录服务不允许应用注册。请输入其管理员为 Picacho 提供的客户端 ID，或使用密码。

sync-oauth-dav-sign-in-to-the-server-again = 你的登录已过期。请重新登录服务器。

sync-proton-kt-data-old = 此版本的 Key Transparency 数据来自 { $date }，太旧，无法用于核对。请更新 Picacho。

sync-proton-kt-recipient-failed = { $count ->
    [one] 未发送：Key Transparency 无法验证 Proton 给出的 { $address } 的密钥（{ $why }）。
   *[other] 未发送：Key Transparency 无法验证 Proton 给出的 { $address } 等另外 { $count } 位收件人的密钥（{ $why }）。
}

sync-proton-pin-mismatch = { $host } 返回的证书不是 Proton 的，因此 Picacho 未连接。此网络上可能有设备在读取你的连接。（{ $why }）

sync-sasl-no-sign-in-can-act-as = { $host } 没有可以代为 { $name } 操作的登录方式。

sync-proton-calendar-not-a-repeat = 此活动在该时间不会重复。

sync-proton-share-not-an-address = { $address } 不是电子邮件地址。

sync-proton-share-purpose-too-long = 标签最多 { $most } 个字符。

sync-proton-share-only-your-own = 只有你自己的 Proton 日历可以共享或创建链接。

sync-proton-share-not-with-yourself = 这是你自己的地址之一。

sync-proton-share-too-many = 一个 Proton 日历最多可与 { $most } 人共享。

sync-proton-share-not-a-proton-user = { $address } 不是 Proton 用户。Proton 日历只能与 Proton 用户共享。

sync-proton-share-too-many-links = 一个 Proton 日历最多可有 { $most } 个链接。

sync-proton-share-invitation-gone = 这个邀请已不存在。

sync-proton-share-not-your-address = 这个日历共享给了不属于此账号的地址。

sync-proton-share-not-verified = 邀请的签名与为 { $from } 固定的密钥不符，因此未接受。

sync-proton-meet-not-made = Proton Meet 未创建会议。

sync-proton-busy-bad-range = 所查询的时间段在开始之前就结束了。

sync-proton-group-needs-a-name = 请为群组命名。

sync-proton-group-name-too-long = 群组名称最多 { $most } 个字符。

sync-proton-group-not-a-contact = Proton 将群组与联系人分开保存。请为该群组新建一个联系人。

sync-proton-group-gone = Proton 上已没有此群组。请重新读取你的联系人。

sync-proton-group-exists = 已有名为 { $name } 的群组。

sync-proton-group-only-proton-contacts = Proton 群组中只能包含你的 Proton 联系人。

sync-proton-group-not-changed = Proton 未更改该群组：{ $message }

sync-ical-numbered-month = { $leap ->
    [yes] 闰 { $month } 月
   *[no] { $month } 月
}

sync-ical-skip = { $skip ->
    [backward] （日期不存在时提前）
   *[forward] （日期不存在时顺延）
}

sync-dav-server-not-kept = 此处不保存属性。

sync-dav-server-gone = 该项目已不存在。

sync-dav-server-not-bound = 此处不能把项目放入多个集合。

sync-dav-server-sharing-off = 应用不能共享集合。请在 Picacho 的设置中开启。

sync-dav-server-no-free-busy = 此处不响应空闲和忙碌时间的查询。

sync-dav-server-no-attachments = 此处不为项目保存文件。

sync-dav-server-items-only = 只有项目可以复制、移动和绑定。日历和通讯录保持原位。

sync-tuta-no-security-key-picacho-can-use = 此账号的安全密钥都无法在这里使用。请改为在另一台设备上批准登录。

sync-tuta-tuta-didnt-accept-that-security-key = Tuta 不接受该安全密钥。

sync-tuta-not-approved-in-time = 登录未在限定时间内获批。请重试。

sync-tuta-the-sign-in-was-declined = 登录已被拒绝或已结束。请重新开始。

sync-tuta-shared-folder-fixed = 共享邮箱自带的文件夹无法重命名或删除。

sync-tuta-too-many-rules = Tuta 最多保留 { $most } 条收件箱规则。

sync-tuta-cant-leave-own-calendar = 这个日历是你自己的。请改为删除它。

sync-tuta-list-not-an-address = { $address } 不是电子邮件地址。

sync-tuta-list-too-long = 一个联系人列表最多可包含 { $most } 个地址。

sync-tuta-list-name-it = 请为联系人列表命名。

sync-tuta-list-gone = 该联系人列表已不存在。

sync-tuta-list-read-only = 此联系人列表以只读方式与你共享。

sync-tuta-template-name-it = 请为其设置标题。

sync-tuta-template-too-long = 内容太长，无法保存到 Tuta。

sync-tuta-template-tag = 快捷方式不能含空格，最多 64 个字符。

sync-tuta-template-language = 请使用 en 或 de 之类的语言代码，每个只能用一次。

sync-tuta-template-write-it = 请先输入文本。

sync-tuta-template-gone = 它在 Tuta 上已不存在。

sync-tuta-template-group-gone = 该模板组已不存在。

sync-tuta-template-read-only = 此模板组以只读方式与你共享。

sync-tuta-template-not-yours-to-share = 只有所有者或其允许的人才能共享这个模板组。

sync-proton-address-invalid = 这不是有效的地址。

sync-proton-already-sent = Proton 已发送此邮件。

sync-proton-color-invalid = 请选择类似 #3366ff 的颜色。

sync-proton-domain-invalid = 这不是有效的域名。

sync-proton-eo-too-large = 这封设有密码的邮件太大，无法在这里打开。

sync-proton-eo-unreadable = 无法读取这封设有密码的邮件。

sync-proton-expiration-too-soon = 请选择至少 15 分钟之后的过期时间。

sync-proton-hint-too-long = 密码提示请少于 { $most } 个字符。

sync-proton-import-host-invalid = 这不是有效的服务器名称。

sync-proton-import-refused = Proton 没有开始导入。

sync-proton-no-such-recipient = { $address } 不存在。

sync-proton-password-too-short = 请使用至少 { $least } 个字符的密码。

sync-proton-reply-too-long = 自动回复太长。

sync-proton-schedule-in-the-past = 请选择未来的时间。

sync-proton-signature-too-long = 签名太长。

sync-proton-undo-too-late = 已来不及撤销：邮件已发送。

sync-proton-wrong-password = 密码错误。

sync-proton-eo-reply-empty = 请先写回复。

sync-proton-eo-reply-too-long = 回复太长。

sync-proton-eo-too-many-replies = Proton 不再接受对这封邮件的回复。

sync-proton-sieve-problem = 第 { $line } 行，第 { $column } 列：{ $message }

sync-proton-security-needs-password = Proton 需要你的密码才能执行此操作。请在密码栏中输入后重试。

sync-proton-security-wrong-password = Proton 不接受该密码。

sync-proton-security-needs-code = Proton 需要验证器应用中的验证码才能执行此操作。请在密码旁输入后重试。

sync-proton-security-no-such-level = 这不是登录日志的设置项。

sync-proton-security-not-this-session = 这是 Picacho 自己的会话。移除该账号即可结束它。

sync-proton-security-no-such-session = 该会话已不存在。

sync-proton-security-no-such-address = 该地址已不属于此账号。

sync-proton-security-key-not-usable = Picacho 无法使用该密钥。请先在 Proton 设置中解锁它。

sync-proton-security-compromised-not-primary = 标记为已泄露的密钥不能作为主密钥。

sync-proton-security-primary-stays = 主密钥不能被标记或删除。请先将另一个密钥设为主密钥。

sync-proton-security-not-a-private-key = 请粘贴 ASCII 封装格式的 OpenPGP 私钥。

sync-proton-security-key-passphrase-wrong = 该口令无法解锁此密钥。

sync-proton-security-key-unreadable = 无法读取该密钥：{ $why }

sync-proton-security-encryption-fixed = Proton 不允许更改此地址的加密设置。

sync-proton-aliases-pass-has-no-pgp = Proton Pass 别名没有 PGP 设置：其邮件以加密形式保存在你的 Proton 邮箱中。

sync-proton-drive-no-such-item = 该项目已不在 Proton Drive 中。

sync-proton-drive-bad-name = 该名称不能在 Proton Drive 中使用。

sync-proton-drive-not-a-file = 只能上传文件。

sync-proton-drive-download-failed = 下载失败。

sync-proton-drive-damaged = 文件在传输中损坏，因此未保存。

sync-proton-pass-vault = 保险库

sync-proton-pass-username = 用户名

sync-proton-pass-email = 电子邮件

sync-proton-pass-password = 密码

sync-proton-pass-passkeys = 通行密钥

sync-proton-pass-cardholder = 持卡人

sync-proton-pass-card-number = 卡号

sync-proton-pass-expires = 有效期

sync-proton-pass-security-code = 安全码

sync-proton-pass-pin = PIN

sync-proton-pass-full-name = 全名

sync-proton-pass-phone = 电话

sync-proton-pass-birthdate = 出生日期

sync-proton-pass-organization = 组织

sync-proton-pass-address = 地址

sync-proton-pass-postal-code = 邮政编码

sync-proton-pass-city = 城市

sync-proton-pass-region = 省/州或地区

sync-proton-pass-country = 国家/地区

sync-proton-pass-company = 公司

sync-proton-pass-job-title = 职位

sync-proton-pass-website = 网站

sync-proton-pass-social-security = 社会保障号码

sync-proton-pass-passport = 护照号码

sync-proton-pass-license = 驾照号码

sync-proton-pass-public-key = 公钥

sync-proton-pass-private-key = 私钥

sync-proton-pass-network = 网络

sync-proton-pass-alias = 别名

sync-proton-pass-too-long = 太长，无法保存。

sync-proton-pass-needs-title = 请设置标题。

sync-proton-pass-no-such-item = 该项目已不在 Proton Pass 中。

sync-proton-pass-change-in-pass = 请在 Proton Pass 中更改这类项目。

sync-tuta-bad-calendar-address = 这不是 Picacho 能读取的日历地址。

sync-tuta-calendar-name-too-long = 请缩短日历的名称。

sync-tuta-too-many-reminders = 一个日历最多保留 10 条默认提醒。

sync-tuta-not-a-domain = { $domain } 不是域名。

sync-tuta-not-an-alias = { $local } 不能作为地址的开头。请使用字母、数字、点、连字符和下划线。

sync-tuta-alias-not-available = { $address } 不可用。

sync-tuta-no-more-aliases = 你的 Tuta 套餐没有更多别名额度了。

sync-tuta-primary-stays = 主要地址不能关闭。

sync-tuta-name-too-long = 请使用更短的名称。

sync-tuta-name-the-signature = 请为签名命名。

sync-tuta-signature-too-long = 该签名太长。

sync-tuta-choose-a-signature = 请选择新邮件的签名。

sync-tuta-bad-reminder = Tuta 以开始前的整数分钟保存提醒。

sync-tuta-password-too-short = 请使用至少 { $least } 个字符的密码。

sync-tuta-password-too-long = 该密码太长。

sync-tuta-recipient-keys-changed = 未发送任何内容。这些收件人的密钥在你检查后发生了变化：{ $addresses }

sync-tuta-message-too-large = 此邮件对 Tuta 来说太大。

sync-tuta-too-many-failed-sends = 发送失败次数过多。请稍后重试。

sync-tuta-no-passwords-from-shared = 共享邮箱无法发送设有密码的邮件。请去掉密码，或改用你自己的地址发送。

sync-tuta-too-late-to-take-back = 已来不及撤回：Tuta 已发送。

sync-tuta-wrong-external-password = Tuta 不接受该密码。

sync-tuta-link-outdated = 此链接已过期。请打开你收到的最新链接。

sync-tuta-not-a-protected-link = 这不是指向设有密码的 Tuta 邮件的链接。

sync-tuta-reply-empty = 请先写回复。

sync-tuta-reply-too-long = 回复太长。

sync-reply-too-many-files = 一封回复最多带 { $most } 个文件。

sync-reply-files-too-large = 一封回复的文件总共最多 { $most } MB。

sync-tuta-cant-reply-from-here = 无法从这封邮件所在的 Tuta 邮箱回复它。

sync-tuta-drive-none = 此 Tuta 账号没有 Tuta Drive。

sync-tuta-drive-unreadable = 无法解密 Tuta Drive 的文件夹。

sync-tuta-drive-link-gone = 那个文件已不再从 Tuta Drive 分享。

sync-tuta-drive-link-password-empty = 请输入链接的密码。

sync-tuta-drive-link-password-invalid = 请使用更短的链接密码，不要包含制表符或换行。

sync-proton-kt-key-failed = Key Transparency 无法验证 Proton 给出的 { $address } 的密钥（{ $why }）。

sync-proton-drive-cant-move-there = 项目只能移到同一云盘中的其他文件夹。

sync-proton-pass-totp = 一次性验证码密钥

sync-proton-pass-bad-date = 请按 YYYY-MM-DD 的格式输入日期。

sync-proton-pass-bad-totp = 这既不是一次性验证码密钥，也不是 otpauth:// 地址。

sync-proton-pass-file-too-large = 该文件太大，无法在这里下载。

sync-tuta-label-name = 请输入不含“/”的标签名称。

sync-tuta-not-a-label = 这是文件夹，不是标签。

sync-tuta-label-exists = 已有名为 { $name } 的标签。

sync-tuta-other-mailbox = 文件夹只能在其所在邮箱内移动。

sync-tuta-folder-holds-no-folders = 该文件夹不能包含其他文件夹。

sync-tuta-unsubscribe-link = 该退订链接不是安全的网页链接。

sync-tuta-too-many-reported = 请一次举报较少的邮件。

sync-tuta-this-session = 那是 Picacho 自己的会话。移除该账号即可结束它。

sync-tuta-wrong-password = 密码错误。

sync-tuta-code-doesnt-match = 验证码不匹配。请检查应用中的密钥后重试。

sync-tuta-identity-key-not-made = Tuta 没有保留新的身份密钥。请重试。

sync-tuta-not-an-address = 请输入一个电子邮件地址。

sync-tuta-fingerprint-changed = 你比对期间密钥发生了变化。请重新查找。

sync-tuta-no-identity-key = Tuta 没有 { $address } 的身份密钥。

sync-caldav-journal-not-repeating = 此备注不会重复。

sync-dav-sharing-the-server-didnt-share-it = 服务器未更改共享对象。

sync-dav-sharing-invitation-gone = 该邀请已不在服务器上。

sync-dav-sharing-the-server-didnt-take-the-answer = 服务器未接受你的回复。

sync-dav-sharing-invited = { $name }（已邀请）

sync-dav-sharing-declined = { $name }（已拒绝）

sync-dav-sharing-unknown = { $name }（服务器不认识）

sync-dav-sharing-free-busy-isnt-shared-here = 此服务器共享日历的权限是读取或更改，没有仅限空闲/忙碌的选项。

sync-dav-push-the-push-couldnt-be-read = 无法读取日历服务器的推送。

sync-dav-push-the-server-didnt-subscribe = 服务器未订阅推送。

sync-caldav-proxy-the-server-has-no-delegates = 此日历服务器没有代理人功能。

sync-caldav-proxy-not-your-own-delegate = 你不能成为自己的代理人。

sync-caldav-proxy-the-server-didnt-change-it = 服务器未更改你的代理人。

sync-dav-edit-that-collection-has-it-already = 它已在那里。

sync-fido-the-key-made-an-odd-credential = 无法读取密钥的响应。请换一个密钥。

sync-fido-the-key-made-a-credential-for-another-site = 密钥响应的是另一个网站。

sync-fido-the-key-cant-make-the-kind-of = Tuta 需要 P-256 密钥，但这个密钥创建的是另一种类型。

sync-tuta-new-key-not-asked-for = Tuta 并未请求新密钥。

sync-tuta-new-key-removed = 密钥无法登录，因此未保留：{ $why }

sync-tuta-new-key-not-removed = 密钥无法登录，也无法再次移除。请在“两步登录”中移除它。{ $why }

sync-dav-out-of-time = 没有足够时间读完服务器。

sync-dns-address-invalid = 这不是 DNS over HTTPS 地址。

sync-dns-address-not-https = 地址必须以 https:// 开头。

sync-dns-not-found = 未找到该名称。

sync-dns-address-not-tls = 请输入服务名称（如 dns.example）或 tls:// 地址。

sync-dns-tls-address-invalid = 这不是 DNS over TLS 地址。

sync-dns-address-not-quic = 请输入服务名称（如 dns.example）或 quic:// 地址。

sync-dns-quic-address-invalid = 这不是 DNS over QUIC 地址。

sync-dns-quic-port-refused = DNS over QUIC 不能使用端口 53。

sync-dns-service-without-quic = 此服务不提供 DNS over QUIC。

sync-dns-encrypted-unavailable = 无法使用加密 DNS 服务。

sync-dns-encrypted-timed-out = 加密 DNS 服务未及时响应。
sync-dns-service-records-unavailable = 加密 DNS 服务无法查询如何连接 { $host }。

sync-oauth-signed-request-needs-key = 此登录只接受签名请求。请用应用的私钥代替客户端密钥。

sync-oauth-exchange-not-an-access-token = 登录服务器没有为此服务器发放访问令牌。

sync-oauth-key-kind-unsupported = Picacho 支持 2048 位及以上的 RSA 密钥，以及 P-256、Ed25519 和 Ed448 密钥。

sync-oauth-key-alg-not-taken = 登录服务不接受 { $alg } 密钥。请向管理员索取 RSA 或 P-256 密钥。

sync-oauth-token-bound-to-another-certificate = 登录服务将其令牌绑定到了另一个证书。

sync-oauth-key-unreadable = 文件中没有 Picacho 能读取的私钥。不支持受密码短语保护的密钥。

sync-oauth-pushed-request-refused = 登录服务未接受登录请求。

sync-oauth-service-account-unreadable = 这不是服务账号密钥文件。

sync-oauth-service-account-google-only = 服务账号密钥仅适用于 Google 账号。

sync-oauth-service-account-needs-address = 输入服务账号所代表的地址。

sync-oauth-device-unreadable = 登录服务发送的代码 Picacho 无法使用。

sync-oauth-device-expired = 代码已过期，请重试。

sync-oauth-device-not-offered = 此账号无法在其他设备上登录。

sync-oauth-step-up-sign-in-again = 服务器要求更近期或更强的登录验证。请重新登录。

sync-oauth-step-up-still-refused = 服务器仍不接受此登录。请向其管理员询问所需条件。

sync-oauth-step-up-unmet = 登录服务无法按服务器的要求让你登录。请联系你的管理员。

sync-sieve-this-server-cant-add-invitations = 此服务器无法通过筛选器将邀请添加到日历。

sync-sieve-only-one-filter-can-add = 只能有一个筛选器将邀请添加到日历。

sync-sieve-a-filter-that-refuses-mail = 筛选器不能同时拒收邮件和将邀请添加到日历。

sync-sieve-enter-the-time-mail-comes-back = 请输入邮件返回的时间，例如 08:00。

sync-sieve-this-server-cant-snooze = 此服务器无法通过筛选器延后邮件。

sync-sieve-a-filter-cant-refuse-and-snooze = 一个筛选器不能既拒收邮件又延后。

sync-sieve-parse-snooze-takes-times = “snooze”需要一个时间列表。
