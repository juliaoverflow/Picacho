# Picacho по-русски (перевод locales/en; там же комментарии к каждому
# сообщению).

filters-text-to-look-for = Искомый текст

filters-header-name = Название заголовка

filters-address-reason-or-label = Адрес, причина или метка

filters-out-of-office = Нет на месте

filters-im-away-until-monday-and-will = Меня не будет до понедельника, отвечу по возвращении.

filters-2026-12-20-optional = 2026-12-20 (необязательно)

filters-2026-12-31-optional = 2026-12-31 (необязательно)

filters-type-what-the-filter-looks-for = Введите, что ищет фильтр.

filters-choose-what-the-filter-does = Выберите, что делает фильтр.

filters-name-the-header-the-filter-looks = Укажите заголовок, который проверяет фильтр.

filters-enter-the-address-mail-is-sent = Введите адрес, на который пересылается почта.

filters-write-why-mail-is-refused = Напишите, почему почта отклоняется.

filters-name-the-label = Назовите метку.

filters-filters-saved-on-the-server = Фильтры сохранены на сервере

filters-from-the-server = С сервера: { $t }

filters-server-administrator = Администратор сервера: { $t }

filters-this-server-also-offers-this-mailbox = Этот сервер также предоставляет этот почтовый ящик по JMAP ({ $host }): так синхронизация быстрее, а изменения приходят сразу.

filters-made-while-offline-will-reach-the = Изменения, сделанные без подключения ({ $shown }), попадут на сервер при следующем подключении.

filters-asking-the-server = Опрос сервера…

filters-asking-the-server-for-its-filters = Запрос фильтров у сервера…

filters-this-server-doesnt-offer-filters-managesieve = Этот сервер не предоставляет фильтры (ManageSieve).

filters-try-again = Повторить

filters-archive = В архив

filters-spam = В спам

filters-trash = В корзину

filters-keep-in-the-inbox = оставить во входящих

filters-move-to = переместить в { $folder }

filters-mark-as-read = пометить прочитанным

filters-send-a-copy-to = отправить копию на { $to }

filters-send-on-to = переслать на { $to }

filters-label = метка «{ $l }»

filters-header = Заголовок { $header }

filters-has-picacho-can-show = В «{ $other }» фильтров, которые может показать Picacho: { $n }{ $left_out ->
        [0] {""}
       *[other] , и ещё { $left_out }, которые он показать не может
    }.

filters-edit-them-here = Изменить здесь

filters-keep-running = Продолжать выполнять «{ $other }»

filters-another-apps-filters-are-on-picachos = Включены фильтры другого приложения. Фильтры Picacho могут выполнять их первыми, так что действуют оба набора.

filters-another-apps-filters-are-on-this = Включены фильтры другого приложения («{ $other }»). Этот сервер может выполнять только один набор, поэтому при сохранении фильтров Picacho те будут отключены.

filters-no-filters-yet-mail-arriving-on = Фильтров пока нет. Почта, приходящая на сервер, сортируется ими, даже когда Picacho закрыт.

filters-then-stop = Затем остановиться

filters-then-continue = Затем продолжить

filters-remove-filter = @Удалить фильтр

filters-filters = Фильтры

filters-delete = Удалить

filters-star = Пометить звёздочкой

filters-mark-read = Пометить прочитанным

filters-label-2 = Метка

filters-send-on = Переслать

filters-refuse = Отклонить

filters-move-to-folder = Переместить в папку

filters-new-filter-when = Новый фильтр: когда

filters-make-a-folder-in-the-sidebar = Сначала создайте папку на боковой панели: фильтры перемещают почту в собственные папки учётной записи.

filters-add-filter = Добавить фильтр

filters-vacation-reply = Автоответ на время отсутствия

filters-the-server-answers-mail-to-this = Сервер отвечает на почту, приходящую на эту учётную запись, пока вас нет, один раз каждому отправителю.

filters-the-server-answers-mail-to-this-2 = Сервер отвечает на почту, приходящую на адреса этой учётной записи, пока вас нет, один раз каждому отправителю в течение выбранного ниже срока.

filters-subject = Тема

filters-message = Сообщение

filters-answer-each-sender-once-every = Отвечать каждому отправителю один раз в

filters-day = День

filters-3-days = 3 дня

filters-week = Неделю

filters-2-weeks = 2 недели

filters-only-between = Только в период с

filters-leave-empty-to-answer-from-now = Оставьте пустым, чтобы отвечать с этого момента, пока вы не выключите автоответ.

filters-picachos-filters-are-on-for-this = Фильтры Picacho включены для этой учётной записи.

filters-save-to-turn-these-filters-on = Сохраните, чтобы включить эти фильтры.

filters-saving = Сохранение…

filters-save-filters = Сохранить фильтры

filters-act-star = пометить звёздочкой

filters-act-delete = удалить

filters-act-refuse = отклонить

filters-kept-as-they-are = { $n ->
        [one] { $n } фильтр, созданный в другом месте, содержит больше, чем могут выразить фильтры Picacho; он сохраняется как есть.
        [few] { $n } фильтра, созданных в другом месте, содержат больше, чем могут выразить фильтры Picacho; они сохраняются как есть.
        [many] { $n } фильтров, созданных в другом месте, содержат больше, чем могут выразить фильтры Picacho; они сохраняются как есть.
       *[other] { $n } фильтра, созданных в другом месте, содержат больше, чем могут выразить фильтры Picacho; они сохраняются как есть.
    }

filters-test = { $field } { $negate ->
        [yes] { $matching ->
            [contains] не содержит
            [is] не равно
            [matches] не соответствует
           *[pattern] не соответствует шаблону
        }
       *[no] { $matching ->
            [contains] содержит
            [is] равно
            [matches] соответствует
           *[pattern] соответствует шаблону
        }
    } «{ $text }»

filters-test-larger = { $negate ->
        [yes] не больше { $kb } КБ
       *[no] больше { $kb } КБ
    }

filters-test-smaller = { $negate ->
        [yes] не меньше { $kb } КБ
       *[no] меньше { $kb } КБ
    }

filters-test-attachment = { $negate ->
        [yes] нет вложений
       *[no] есть вложения
    }

filters-rule = { $tests }: { $what }

filters-and = и

filters-or = или

filters-then = затем

filters-add-test = Добавить условие

filters-add-action = Добавить действие

filters-all-tests = Выполняются все условия

filters-any-test = Выполняется любое условие

filters-remove-part = Удалить «{ $part }»

filters-one-folder-per-filter = Фильтр может перемещать почту только в одну папку

filters-two-folders = перемещение почты в две папки

filters-two-redirects = пересылку почты на два адреса

filters-these-tests-together = эти условия вместе

filters-any-of-these-tests = любое из этих условий

filters-write-filters-as = Записывать фильтры как

filters-write-filters-as-caption = Правила создаются здесь. Скрипт — это Sieve, написанный вручную, для того, что правила выразить не могут: переменные, уведомления, оценки спама и другие расширения сервера.

filters-mode-rules = Правила

filters-mode-script = Скрипт

filters-script = Скрипт

filters-script-caption = Sieve (RFC 5228). Picacho проверяет грамматику и требуемые расширения; остальное сервер проверяет при проверке или сохранении.

filters-script-placeholder = require "fileinto";

filters-server-extensions = Расширения Sieve на этом сервере: { $list }

filters-server-didnt-list-extensions = Этот сервер не сообщил, какие расширения Sieve у него есть.

filters-script-replaces-other = Включён «{ $other }». При сохранении этого скрипта он будет выключен, если только скрипт его не подключает.

filters-start-from = Начать с «{ $other }»

filters-check-script = Проверить скрипт

filters-checking-script = Проверка…

filters-script-checked = Сервер не нашёл ошибок в скрипте.

filters-script-checked-with-warnings = Сервер не нашёл ошибок в скрипте, но есть предупреждения: { $warnings }

filters-script-checked-here = Picacho не нашёл ошибок в скрипте. Этот сервер не умеет проверять скрипты сам; после сохранения будет видно, как он его воспринял.

filters-script-saved-with-warnings = Сервер сохранил скрипт, но есть предупреждения: { $warnings }

filters-script-cant-be-read-as-rules = Скрипт нельзя прочитать как правила. При переключении на правила начнётся пустой список.

filters-script-parts-would-be-lost = { $n ->
        [one] { $n } часть скрипта нельзя показать в виде правила, и она будет потеряна.
        [few] { $n } части скрипта нельзя показать в виде правил, и они будут потеряны.
        [many] { $n } частей скрипта нельзя показать в виде правил, и они будут потеряны.
       *[other] { $n } части скрипта нельзя показать в виде правил, и они будут потеряны.
    }

filters-keep-the-script = Оставить скрипт

filters-switch-anyway = Всё равно переключить

filters-not-made-from-what-was-done-offline = Не выполнено из сделанного без подключения:

filters-dismiss = Скрыть

filters-filters-will-be-saved-on-the-server = Фильтры будут сохранены на сервере при следующем подключении

filters-switch-to-jmap = Перейти на JMAP

filters-server-reply = Автоответ, заданный на сервере

filters-server-reply-on = Включён.

filters-server-reply-between = Включён с { $from } по { $until }.

filters-server-reply-until = Включён до { $until }.

filters-server-reply-subject = Тема: { $subject }

filters-server-reply-edit-here = Изменить здесь

filters-server-reply-turn-off = Выключить

filters-vacation-formatted = Версия с оформлением

filters-vacation-formatted-caption = Отправляется вместо текста почтовыми приложениями, которые показывают оформление. Если изменить только текст, эта версия создаётся из него заново; очистите её, чтобы отправлять только текст.

filters-vacation-html-placeholder = <p>Меня не будет до понедельника.</p>

filters-add-to-calendar = Добавить в календарь

filters-act-calendar = добавить приглашения в календарь

filters-act-calendar-with = добавить приглашения в календарь ({ $options })

filters-act-calendar-updates-only = только уже существующие события

filters-act-calendar-public-events = и события без приглашения

filters-act-calendar-delete-cancelled = отменённые события удаляются

filters-calendar-updates-only = Обновлять только существующие события

filters-calendar-public-events = И события без приглашения

filters-calendar-delete-cancelled = Удалять отменённые события

filters-calendar-caption = Только для надёжных отправителей: сервер меняет ваш календарь без вопросов.

filters-test-address-book = { $negate ->
        [yes] { $field } нет в адресной книге
       *[no] { $field } есть в адресной книге
    }

filters-test-list = { $negate ->
        [yes] { $field } нет в списке «{ $list }»
       *[no] { $field } есть в списке «{ $list }»
    }

filters-address-book-caption = Адресная книга, которую почтовый сервер ведёт для этой учётной записи. Она может отличаться от контактов Picacho.

filters-notify = Уведомить

filters-act-notify = уведомить { $to }

filters-act-notify-with = уведомить { $to } с темой «{ $text }»

filters-notify-subject = Тема (необязательно)

filters-notify-caption = На каждое письмо сервер отправляет на этот адрес короткое уведомление. Если тема не указана, берётся тема письма.

filters-no-failure-notices = Без уведомлений о недоставке

filters-no-failure-notices-caption = Если письмо не удастся доставить на этот адрес, никто об этом не узнает.

filters-act-without-failure-notices = { $action }, без уведомлений о недоставке

# A filter's action, on a button
filters-snooze = Отложить

filters-snooze-time = Время, например 08:00

filters-snooze-caption = Письма ждут в «Отложенных» до этого времени в один из выбранных дней, а если дни не выбраны — в любой день. Если выбрана и папка, письма вернутся в неё.

# Lowercase: part of a sentence describing a filter. $time: a time of day, "08:00"
filters-act-snooze = отложить до { $time }

# $days: short weekday names, "Mon, Tue"
filters-act-snooze-days = отложить до { $time } ({ $days })
