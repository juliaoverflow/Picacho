# Picacho in Simplified Chinese: a community translation of locales/en/filters.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

filters-text-to-look-for = 要寻找的文字
filters-header-name = 标头名称
filters-address-reason-or-label = 地址、原因或标签
filters-out-of-office = 不在办公室
filters-im-away-until-monday-and-will = 我到星期一才会回来，届时再回复你。
filters-2026-12-20-optional = 2026-12-20（选填）
filters-2026-12-31-optional = 2026-12-31（选填）
filters-type-what-the-filter-looks-for = 请输入筛选器要寻找的内容。
filters-choose-what-the-filter-does = 请选择筛选器要运行的动作。
filters-name-the-header-the-filter-looks = 请填写筛选器要检查的标头名称。
filters-enter-the-address-mail-is-sent = 请输入要转发邮件的地址。
filters-write-why-mail-is-refused = 请填写拒收邮件的原因。
filters-name-the-label = 请填写标签名称。
filters-filters-saved-on-the-server = 保存在服务器上的筛选器
filters-from-the-server = 来自服务器：{ $t }
filters-server-administrator = 服务器管理员：{ $t }
filters-this-server-also-offers-this-mailbox = 这个服务器也提供透过 JMAP（{ $host }）访问此邮箱，同步更快，而且变更会实时推送。
filters-made-while-offline-will-reach-the = { $count ->
        [one] 脱机时所做的一项变更
       *[other] 脱机时所做的 { $shown } 项变更
    }会在下次连接时送到服务器。
filters-asking-the-server = 正在询问服务器…
filters-asking-the-server-for-its-filters = 正在向服务器询问筛选器…
filters-this-server-doesnt-offer-filters-managesieve = 这个服务器不提供筛选器（ManageSieve）。
filters-try-again = 重试
filters-archive = 归档
filters-spam = 垃圾邮件
filters-trash = 垃圾箱
filters-keep-in-the-inbox = 保留在收件箱
filters-move-to = 移至 { $folder }
filters-mark-as-read = 标示为已读
filters-send-a-copy-to = 发送一份复制给 { $to }
filters-send-on-to = 转送给 { $to }
filters-label = 加上标签“{ $l }”
filters-header = 标头 { $header }
filters-has-picacho-can-show = “{ $other }”有 { $n ->
        [one] { $n } 个筛选器
       *[other] { $n } 个筛选器
    }可由 Picacho 显示{ $left_out ->
        [0] {""}
       *[other] ，另有 { $left_out } 个无法显示
    }。
filters-edit-them-here = 在此编辑
filters-keep-running = 继续运行“{ $other }”
filters-another-apps-filters-are-on-picachos = 另一个应用程序的筛选器已激活。Picacho 的筛选器可以先运行它们，让两者都生效。
filters-another-apps-filters-are-on-this = 另一个应用程序的筛选器（“{ $other }”）已激活。这个服务器只能运行一组筛选器，所以保存 Picacho 的筛选器会关闭它们。
filters-no-filters-yet-mail-arriving-on = 尚无筛选器。送达服务器的邮件会由筛选器分类，即使 Picacho 已关闭也一样。
filters-then-stop = 然后停止
filters-then-continue = 然后继续
filters-remove-filter = @移除筛选器
filters-filters = 筛选器
filters-delete = 删除
filters-star = 加上星标
filters-mark-read = 标示为已读
filters-label-2 = 标签
filters-send-on = 转送
filters-refuse = 拒收
filters-move-to-folder = 移至文件夹
filters-new-filter-when = 添加筛选器：当
filters-make-a-folder-in-the-sidebar = 请先在侧边栏创建文件夹；筛选器会将邮件移入账号本身的文件夹。
filters-add-filter = 添加筛选器
filters-vacation-reply = 休假回复
filters-the-server-answers-mail-to-this = 你不在时，服务器会回复发送到此账号的邮件，每位发件人只回复一次。
filters-the-server-answers-mail-to-this-2 = 你不在时，服务器会回复发送到此账号各个地址的邮件，在下方选定的天数内，每位发件人只回复一次。
filters-subject = 主旨
filters-message = 消息
filters-answer-each-sender-once-every = 每位发件人每隔多久回复一次
filters-day = 1 天
filters-3-days = 3 天
filters-week = 1 周
filters-2-weeks = 2 周
filters-only-between = 仅限期间
filters-leave-empty-to-answer-from-now = 留空表示从现在起回复，直到你关闭为止。
filters-picachos-filters-are-on-for-this = 此账号已激活 Picacho 的筛选器。
filters-save-to-turn-these-filters-on = 保存即可激活这些筛选器。
filters-saving = 正在保存…
filters-save-filters = 保存筛选器

## 筛选器列表
filters-act-star = 加上星标
filters-act-delete = 删除
filters-act-refuse = 拒收
filters-kept-as-they-are = { $n ->
        [one] 其他地方创建的 { $n } 个筛选器内容超出 Picacho 筛选器能表达的范围，会保持原样。
       *[other] 其他地方创建的 { $n } 个筛选器内容超出 Picacho 筛选器能表达的范围，会保持原样。
    }
filters-test = { $field }{ $negate ->
        [yes] { $matching ->
            [contains] 不包含
            [is] 不等于
            [matches] 不符合
           *[pattern] 不符合样式
        }
       *[no] { $matching ->
            [contains] 包含
            [is] 为
            [matches] 符合
           *[pattern] 符合样式
        }
    }“{ $text }”
filters-test-larger = { $negate ->
        [yes] 不大于 { $kb } KB
       *[no] 大于 { $kb } KB
    }
filters-test-smaller = { $negate ->
        [yes] 不小于 { $kb } KB
       *[no] 小于 { $kb } KB
    }
filters-test-attachment = { $negate ->
        [yes] 没有附件
       *[no] 有附件
    }
filters-rule = { $tests }：{ $what }
filters-and = 且
filters-or = 或
filters-then = 则
filters-add-test = 添加条件
filters-add-action = 添加动作
filters-all-tests = 符合所有条件
filters-any-test = 符合任一条件
filters-remove-part = 移除“{ $part }”
filters-one-folder-per-filter = 一个筛选器只能将邮件移入一个文件夹
filters-two-folders = 将邮件移入两个文件夹
filters-two-redirects = 将邮件转送给两个地址
filters-these-tests-together = 这些条件同时成立
filters-any-of-these-tests = 这些条件中的任何一个
filters-write-filters-as = 筛选器的撰写方式
filters-write-filters-as-caption = 规则在这里创建。脚本是手写的 Sieve，用来处理规则无法表达的情况：变量、通知、垃圾邮件分数，以及服务器的其他扩充功能。
filters-mode-rules = 规则
filters-mode-script = 脚本
filters-script = 脚本
filters-script-caption = Sieve（RFC 5228）。Picacho 会检查其语法与所需的扩充功能；其余部分由服务器在检查或保存时验证。
filters-script-placeholder = require "fileinto";
filters-server-extensions = 此服务器的 Sieve 扩充功能：{ $list }
filters-server-didnt-list-extensions = 此服务器未说明支持哪些 Sieve 扩充功能。
filters-script-replaces-other = “{ $other }”已激活。保存此脚本会将其关闭，除非脚本有引入它。
filters-start-from = 以“{ $other }”为起点
filters-check-script = 检查脚本
filters-checking-script = 正在检查…
filters-script-checked = 服务器未在脚本中发现错误。
filters-script-checked-with-warnings = 服务器未在脚本中发现错误，但有警告：{ $warnings }
filters-script-checked-here = Picacho 未在脚本中发现错误。这个服务器本身无法检查脚本；保存后即可看到服务器的处理结果。
filters-script-saved-with-warnings = 服务器已保存脚本，但有警告：{ $warnings }
filters-script-cant-be-read-as-rules = 无法将此脚本解读为规则。切换成规则后会从空白开始。
filters-script-parts-would-be-lost = { $n ->
        [one] 脚本中有一个部分无法显示为规则，将会遗失。
       *[other] 脚本中有 { $n } 个部分无法显示为规则，将会遗失。
    }
filters-keep-the-script = 保留脚本
filters-switch-anyway = 仍要切换
filters-not-made-from-what-was-done-offline = 脱机时所做的下列变更未完成：
filters-dismiss = 关闭
filters-filters-will-be-saved-on-the-server = 筛选器会在下次连接时保存到服务器

filters-switch-to-jmap = 切换到 JMAP

filters-server-reply = 服务器上设置的自动回复

filters-server-reply-on = 已开启。

filters-server-reply-between = 从 { $from } 到 { $until } 开启。

filters-server-reply-until = 开启至 { $until }。

filters-server-reply-subject = 主题：{ $subject }

filters-server-reply-edit-here = 在此编辑

filters-server-reply-turn-off = 关闭

filters-vacation-formatted = 带格式的版本

filters-vacation-formatted-caption = 会显示格式的邮件应用收到的是这个版本，而不是文本。只更改文本时，会根据文本重新生成此版本；清空它则只发送文本。

filters-vacation-html-placeholder = <p>我周一前不在。</p>

filters-add-to-calendar = 添加到日历

filters-act-calendar = 将邀请添加到日历

filters-act-calendar-with = 将邀请添加到日历（{ $options }）

filters-act-calendar-updates-only = 仅限已有的活动

filters-act-calendar-public-events = 也包括没有邀请的活动

filters-act-calendar-delete-cancelled = 移除已取消的活动

filters-calendar-updates-only = 仅更新已有的活动

filters-calendar-public-events = 也包括没有邀请的活动

filters-calendar-delete-cancelled = 移除已取消的活动

filters-calendar-caption = 仅用于你信任的发件人：服务器会直接更改你的日历，不会询问。

filters-test-address-book = { $negate ->
        [yes] { $field }不在通讯录中
       *[no] { $field }在通讯录中
    }

filters-test-list = { $negate ->
        [yes] { $field }不在列表“{ $list }”中
       *[no] { $field }在列表“{ $list }”中
    }

filters-address-book-caption = 邮件服务器为此账号保存的通讯录，可能与 Picacho 的联系人不同。

filters-notify = 通知

filters-act-notify = 通知 { $to }

filters-act-notify-with = 通知 { $to }，主题为“{ $text }”

filters-notify-subject = 主题（选填）

filters-notify-caption = 每收到一封邮件，服务器就会向此地址发送一封简短邮件。未填写主题时，使用原邮件的主题。

filters-no-failure-notices = 不发送失败通知

filters-no-failure-notices-caption = 如果邮件无法送达此地址，不会通知任何人。

filters-act-without-failure-notices = { $action }，不发送失败通知

# A filter's action, on a button
filters-snooze = 延后

filters-snooze-time = 时间，例如 08:00

filters-snooze-caption = 邮件会在“已延后”中等到所选日期的这个时间；不选日期则每天都可以。如果还选了文件夹，邮件会回到那里。

# Lowercase: part of a sentence describing a filter. $time: a time of day, "08:00"
filters-act-snooze = 延后至 { $time }

# $days: short weekday names, "Mon, Tue"
filters-act-snooze-days = 延后至 { $time }（{ $days }）
