# Picacho по-русски (перевод locales/en; там же комментарии к каждому
# сообщению).

forwarding-description = Описание

forwarding-display-name = Отображаемое имя

forwarding-the-name-recipients-see-like-jane = Имя, которое видят получатели, например Иван Петров

forwarding-unknown-contact = Неизвестный контакт

forwarding-last-written = Последнее письмо { $date }

forwarding-received = Получено

forwarding-sent = Отправлено

forwarding-d-total = { $what } { $recent } ({ $contact_recent_days } дн.) · всего { $total }{ $partial ->
        [yes] +
       *[no] {""}
    }

forwarding-cancel = Отмена

forwarding-forwarding = Пересылка

forwarding-add-service = Добавить сервис

forwarding-add-a-service = Добавить сервис

forwarding-api-key = Ключ API

forwarding-proton-account = Учётная запись Proton

forwarding-proton-pass-extra-password = Дополнительный пароль Proton Pass

forwarding-proton-password = Пароль Proton

forwarding-sign-in-to-proton-pass-to-manage = Proton завершил сеанс Proton Pass. Войдите в Proton Pass снова, чтобы управлять этими псевдонимами.

forwarding-proton-ended-the-pass-session-sign-in = Proton хранит эти псевдонимы в Proton Pass, вход в который выполняется отдельно. Войдите с паролем учётной записи Proton.

forwarding-sign-in = Войти…

forwarding-sign-in-to-proton-pass-again = Войти в Proton Pass…

forwarding-signed-in-to-proton-pass = Вход в Proton Pass выполнен

forwarding-proton-pass-signs-in-on-its-own = Вход в Proton Pass, где Proton хранит эти псевдонимы, выполняется отдельно: вход в почту не даёт к нему доступа. В системной связке ключей хранится только сеанс Pass, а не пароль.

forwarding-only-if-you-protect-proton-pass = Только если вы защищаете Proton Pass дополнительным паролем. Он хранится в системной связке ключей, как и ключи API.

forwarding-no-proton-account = Ни одна учётная запись Proton здесь не выполнила вход напрямую, либо псевдонимы каждой уже перечислены. Сначала добавьте учётную запись Proton (не через Proton Mail Bridge).

forwarding-open = Открыть

forwarding-server = Сервер

forwarding-only-for-a-self-hosted-server = Только для собственного сервера. Если пусто, используется { $default_server }.

forwarding-connecting = Подключение…

forwarding-loading-proton-addresses = Загрузка ваших адресов и псевдонимов Proton…

forwarding-connect = Подключить

forwarding-alias = { $count ->
        [one] { $count } псевдоним
        [few] { $count } псевдонима
        [many] { $count } псевдонимов
       *[other] { $count } псевдонима
    }

forwarding-to = на { $email }

forwarding-to-any-mailbox = в любой ящик

forwarding-more = Ещё

forwarding-remove-its-aliases-keep-working-picacho = Удалить { $label }? Его псевдонимы продолжат работать; Picacho перестанет ими управлять.

forwarding-remove = Удалить

forwarding-a-removed-mailbox = удалённый ящик

forwarding-any-mailbox = Любой ящик

forwarding-where-the-aliases-mail-arrives-any = Куда приходит почта псевдонимов. «Любой ящик» ищет во всех учётных записях.

forwarding-send-as-an-alias-by-choosing = Отправляйте от имени псевдонима, выбрав его в поле «От». Письмо уйдёт из ящика { $mailbox }, который должен быть подтверждённым ящиком в { $label }.

forwarding-only-relays-replies-to-mail-it = { $label } только передаёт ответы на пересланную им почту; новые сообщения нельзя отправлять от имени псевдонима.

forwarding-forwards-to = Пересылает на

forwarding-new-alias = Новый псевдоним

forwarding-no-mailbox-here-receives-its-aliases = Ни один ящик здесь пока не получает его псевдонимы; выберите ящик в поле «Пересылает на».

forwarding-cant-write-as-new-mail-and = { $aliases }: писать от своего имени нельзя; новая почта и ответы уходят от имени псевдонима, а использованный псевдоним показывается везде, где был его адрес, в полученной и отправленной почте.

forwarding-send-only-as-aliases = Отправлять только от имени псевдонимов

forwarding-no-aliases-yet = Псевдонимов пока нет.

forwarding-no-alias-matches = Подходящих псевдонимов нет.

forwarding-of-aliases = { $count ->
        [one] { $first }–{ $end } из { $count } псевдонима
        [few] { $first }–{ $end } из { $count } псевдонимов
        [many] { $first }–{ $end } из { $count } псевдонимов
       *[other] { $first }–{ $end } из { $count } псевдонима
    }

forwarding-first = « Первая

forwarding-previous = ‹ Предыдущая

forwarding-page-of = Страница { $page } из { $pages } · { $label }

forwarding-next = Следующая ›

forwarding-last = Последняя »

forwarding-a-prefix = префикс ({ $to_lowercase })

forwarding-a-random-prefix = случайный префикс

forwarding-creates = Создаёт { $prefix }{ $suffix }

forwarding-creates-with = Создаёт { $random } и добавляет { $suffix }

forwarding-creates-with-this-domain-only-takes = Создаёт { $random } и добавляет { $suffix }. Этот домен принимает только случайные псевдонимы.

forwarding-loading-domains = Загрузка доменов…

forwarding-default-domain = Домен по умолчанию

forwarding-wont-make-more-aliases-on-this = { $label } не создаст больше псевдонимов на этом тарифе.

forwarding-couldnt-list-domains-new-aliases-use = Не удалось получить список доменов: { $e }. Новые псевдонимы используют домен по умолчанию.

forwarding-try-again = Повторить

forwarding-new-alias-2 = Новый псевдоним

forwarding-forwards-to-2 = Пересылает на { $email }

forwarding-random-prefix = Случайный префикс

forwarding-creating = Создание…

forwarding-create = Создать

forwarding-forward-mail-sent-to-this-alias = Пересылать почту, отправленную на этот псевдоним

forwarding-off = Выкл.

forwarding-own-account = Собственная учётная запись

forwarding-save = Сохранить

forwarding-delete-mail-sent-to-it-will = Удалить { $email }? Почта, отправленная на него, будет отклоняться.

forwarding-delete = Удалить

forwarding-reverse-aliases = Обратные псевдонимы

forwarding-refresh = Обновить

forwarding-writing-to-one-of-these-from = Письмо на один из них из вашего ящика отправляется от имени псевдонима. Здесь они частично скрыты; скопируйте нужный, чтобы использовать.

forwarding-loading = Загрузка…

forwarding-adding = Добавление…

forwarding-add = Добавить

forwarding-delete-the-contact-its-reverse-alias = Удалить контакт { $title }? Его обратный псевдоним перестанет работать.

forwarding-none-yet-simplelogin-makes-one-for = Пока нет. { $label } создаёт его для каждого, кто пишет на этот псевдоним или кому вы пишете с него; добавьте контакт выше, чтобы написать кому-то новому.

forwarding-no-contact-matches = Подходящих контактов нет.

forwarding-of-contacts = { $total_shown ->
        [one] { $first }–{ $end } из { $total_shown } контакта
        [few] { $first }–{ $end } из { $total_shown } контактов
        [many] { $first }–{ $end } из { $total_shown } контактов
       *[other] { $first }–{ $end } из { $total_shown } контакта
    }

forwarding-blocked = Заблокирован

forwarding-copy-reverse-alias = Скопировать обратный псевдоним

forwarding-copy-reverse-alias-2 = Скопировать обратный псевдоним

forwarding-unblock-contact = Разблокировать контакт

forwarding-block-contact = Заблокировать контакт

forwarding-delete-contact = Удалить контакт…

forwarding-contact-deleted = Контакт удалён

forwarding-enter-the-address-you-want-to = Введите адрес, на который хотите написать.

forwarding-reverse-alias-for-ready-copied = Обратный псевдоним для { $contact } готов · скопирован

forwarding-default-recipient = Получатель по умолчанию

forwarding-an-alias-needs-at-least-one = Псевдониму нужен хотя бы один ящик.

forwarding-refresh-aliases = Обновить псевдонимы

forwarding-remove-service = Удалить сервис…

forwarding-copy-address = Скопировать адрес

forwarding-add-description = Добавить описание…

forwarding-edit-description = Изменить описание…

forwarding-set-display-name = Задать отображаемое имя…

forwarding-edit-display-name = Изменить отображаемое имя…

forwarding-unpin = Открепить

forwarding-pin = Закрепить

forwarding-encrypt-with-pgp = Шифровать с помощью PGP

forwarding-hide-reverse-aliases = Скрыть обратные псевдонимы

forwarding-show-reverse-aliases = Показать обратные псевдонимы

forwarding-show-in-its-mailbox = Показать в его ящике

forwarding-show-as-its-own-account = Показать как отдельную учётную запись

forwarding-delete-alias = Удалить псевдоним…

forwarding-delete-address = Удалить адрес…

forwarding-the-mailbox-you-write-from = ящик, из которого вы пишете
