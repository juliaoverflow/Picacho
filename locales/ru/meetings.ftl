meetings-answer-yes = да
meetings-answer-maybe = возможно
meetings-answer-no = нет
meetings-poll-subject = Выберите время: { $title }
meetings-poll-intro = { $name } ищет время для «{ $title }».
meetings-poll-where = Где: { $place }
meetings-poll-times = Какое время вам подходит? ({ $zone })
meetings-poll-how = Ответьте да, возможно или нет после каждого номера или воспользуйтесь ссылками.
meetings-poll-only-this = Подходит только это
meetings-poll-answer = Ответить по каждому времени
meetings-poll-form-intro = Замените каждый ответ на да, возможно или нет и отправьте.
meetings-polls = Опросы о встречах
meetings-polls-about = Найти время с людьми вне вашего календаря
meetings-polls-about-caption = Предложите несколько вариантов по почте. Люди отвечают письмом, а приглашение уходит, когда ответы собраны.
meetings-poll-new = Новый опрос
meetings-poll-check = Проверить ответы
meetings-poll-checking = Проверка…
meetings-poll-title = Название
meetings-poll-title-hint = Планёрка
meetings-poll-people = Кого спросить
meetings-poll-people-hint = ana@example.com, bo@example.com
meetings-poll-place = Где
meetings-poll-place-hint = Комната или ссылка на видеозвонок
meetings-poll-from = Отправить от
meetings-poll-length = Длительность
meetings-minutes = { $minutes } мин
meetings-days =
    { $days ->
        [one] { $days } день
        [few] { $days } дня
        [many] { $days } дней
       *[other] { $days } дня
    }
meetings-poll-times-label = Предлагаемое время
meetings-poll-times-caption = Свободное время в рабочие часы. Выберите от 2 до { $most }.
meetings-poll-looking = Поиск свободного времени…
meetings-poll-no-free-times = В ближайшие две недели свободного времени нет.
meetings-poll-look-again = Искать снова
meetings-poll-open-for = Открыт
meetings-poll-auto = Отправить приглашение самостоятельно
meetings-poll-auto-caption = Когда все ответят или опрос закроется, лучшее время уйдёт приглашением.
meetings-poll-send = Отправить опрос
meetings-poll-sent =
    { $count ->
        [one] Опрос отправлен { $count } человеку.
        [few] Опрос отправлен { $count } людям.
        [many] Опрос отправлен { $count } людям.
       *[other] Опрос отправлен { $count } людям.
    }
meetings-poll-state-open = Ответили { $answered } из { $asked } · закроется { $closes }
meetings-poll-state-ready = Ответы собраны. Выберите время.
meetings-poll-state-sending = Отправка приглашения…
meetings-poll-state-scheduled = Приглашение отправлено на { $time }
meetings-poll-state-no-time = Нет времени, подходящего всем. Выберите любое или остановите опрос.
meetings-poll-state-cancelled = Остановлен
meetings-poll-tally = да: { $yes }, возможно: { $maybe }, нет: { $no }
meetings-poll-pick-hint = Выберите время, чтобы сразу отправить приглашение.
meetings-poll-pick = Отправить приглашение
meetings-poll-pick-title = Отправить приглашение?
meetings-poll-pick-body =
    { $count ->
        [one] «{ $title }» в { $time } уйдёт { $count } опрошенному человеку.
        [few] «{ $title }» в { $time } уйдёт { $count } опрошенным людям.
        [many] «{ $title }» в { $time } уйдёт { $count } опрошенным людям.
       *[other] «{ $title }» в { $time } уйдёт { $count } опрошенным людям.
    }
meetings-poll-stop = Остановить
meetings-poll-stop-title = Остановить этот опрос?
meetings-poll-stop-body = Ответы на «{ $title }» больше не будут читаться. Никому не сообщается.
meetings-poll-forget = Убрать
meetings-poll-sent-invitation = Приглашение отправлено.
meetings-poll-scheduled = Приглашение на «{ $title }» отправлено.
meetings-poll-ready = Ответы на «{ $title }» собраны. Выберите время.
meetings-poll-no-time = Для «{ $title }» нет времени, подходящего всем.
meetings-poll-not-sent = Не удалось отправить приглашение на «{ $title }»: { $why }
meetings-poll-gone = Этого опроса больше нет.
meetings-poll-no-account = Учётной записи, от которой идёт опрос, больше нет.
meetings-poll-needs-title = Дайте опросу название.
meetings-poll-bad-address = { $address } — не адрес электронной почты.
meetings-poll-needs-people = Добавьте, кого спросить.
meetings-poll-too-many-people = Опрос может спросить не больше { $most } человек.
meetings-poll-needs-times = Выберите хотя бы два варианта времени.
meetings-poll-too-many-times = Опрос может предложить не больше { $most } вариантов.
meetings-poll-already-sent = Приглашение этого опроса уже отправлено.
meetings-poll-being-sent = Приглашение этого опроса сейчас отправляется.
meetings-booking-links = Ссылки для записи
meetings-booking-add = Добавить страницы записи из
meetings-booking-add-caption = Страницы, где люди сами записываются к вам. Делитесь ими через «Вставить свободное время» в редакторе.
meetings-booking-kept = Своя ссылка
meetings-booking-calcom-about = Создайте ключ API в Cal.com в разделе Settings → Developer → API keys.
meetings-booking-nextcloud-about = Записи из приложения «Календарь» в Nextcloud. Создайте пароль приложения в Настройки → Безопасность.
meetings-booking-proton-about = Страницы записи Proton Calendar через вашу учётную запись Proton.
meetings-booking-kept-about = У календарей CalDAV и Pinal нет страниц записи. Сохраните здесь страницу, сделанную в другом месте, чтобы делиться ею.
meetings-booking-api-key = Ключ API
meetings-booking-calcom-server = Сервер API (только для своего сервера)
meetings-booking-app-password = Пароль приложения
meetings-booking-proton-account = Учётная запись Proton
meetings-booking-connect = Добавить
meetings-booking-count =
    { $count ->
        [one] { $count } страница
        [few] { $count } страницы
        [many] { $count } страниц
       *[other] { $count } страницы
    }
meetings-booking-new = Новая страница
meetings-booking-remove = Убрать
meetings-booking-remove-title = Убрать этот сервис?
meetings-booking-remove-body = { $service } и его страницы останутся как есть. Picacho забудет данные входа.
meetings-booking-title = Название
meetings-booking-title-hint = Знакомство
meetings-booking-address = Адрес
meetings-booking-make = Добавить страницу
meetings-booking-hidden = скрыта
meetings-booking-no-link = Здесь нет ссылки
meetings-booking-copy = Копировать ссылку
meetings-booking-open = Открыть
meetings-booking-hide = Скрыть
meetings-booking-show = Показать
meetings-booking-delete-title = Удалить эту страницу?
meetings-booking-delete-body = «{ $title }» будет удалена в сервисе. Уже сделанные записи останутся.
meetings-booking-insert = Вставить «{ $title }»
meetings-booking-untitled = Страница записи
meetings-booking-bad-link = Введите адрес страницы, начиная с https://.
meetings-booking-service-gone = Этот сервис больше не настроен.
meetings-booking-sign-in-again = Его ключа или пароля нет в связке ключей. Уберите сервис и добавьте снова.
meetings-booking-too-many-services = Можно добавить не больше { $most } сервисов.
meetings-booking-too-many-links = Можно сохранить не больше { $most } ссылок.
meetings-booking-needs-proton = Выберите учётную запись Proton, в которую выполнен вход здесь.
meetings-booking-needs-title = Дайте странице название.
meetings-booking-cant-hide = Этот сервис не умеет скрывать страницы.
sync-booking-bad-server = Введите адрес сервера, например https://cloud.example.com.
sync-booking-https-only = Сервер должен использовать HTTPS.
sync-booking-unreachable = Не удалось связаться с { $service }.
sync-booking-refused-sign-in = { $service } не принял ключ или пароль.
sync-booking-answered = { $service } ответил { $status }{ $detail }.
sync-booking-unreadable = { $service } прислал ответ, который Picacho не может прочитать.
sync-booking-needs-key = Введите ключ API.
sync-booking-needs-password = Введите имя пользователя и пароль приложения.
sync-booking-bad-page = Это не страница этого сервиса.
sync-proton-booking-no-calendar = Сначала создайте свой календарь в Proton Calendar.
meetings-booking-no-hours = В ваших рабочих часах нет времени для этой страницы.

meetings-booking-edit = Изменить

meetings-booking-notes = Заметки

meetings-booking-notes-hint = О чём встреча

meetings-booking-place = Место

meetings-booking-place-hint = Где встречаетесь

meetings-booking-calendar = Записи попадают в

meetings-booking-calendar-caption = Календарь, в который добавляются новые записи.

meetings-booking-save = Сохранить страницу

meetings-booking-changed = Страница изменена.

meetings-booking-with-meet = Proton Meet

meetings-booking-notice = Записываться не позднее чем

meetings-booking-notice-caption = За сколько времени до слота можно записаться.

meetings-booking-notice-none = В любое время

meetings-booking-notice-two-hours = За 2 часа

meetings-booking-notice-next-day = Со следующего дня

meetings-booking-notice-two-days = За 2 дня

meetings-booking-busy-from = Занятость по календарям

meetings-booking-busy-from-caption = События в этих календарях закрывают запись. Календарь самой страницы учитывается всегда.

meetings-booking-reading-calendars = Чтение ваших календарей…

meetings-booking-meet = Добавить ссылку Proton Meet

meetings-booking-meet-caption = Proton создаёт видеовстречу для каждой записи.

meetings-booking-cant-change = Страницы этого сервиса нельзя изменить здесь.

meetings-booking-page-gone = Этой страницы больше нет. Обновите список страниц.

sync-proton-booking-bad-notice = Выберите, за сколько времени можно записываться.

sync-proton-booking-not-your-calendar = Выберите календари этого аккаунта Proton.

sync-proton-booking-too-many-calendars = Выберите не более { $most } календарей.

sync-proton-booking-page-gone = В Proton этой страницы больше нет. Обновите список страниц.

sync-proton-booking-cant-open = Ссылку этой страницы нельзя открыть здесь, поэтому изменить её тоже нельзя.

meetings-no-poll-in-message = В этом сообщении нет опроса.

meetings-poll-was-cancelled = Этот опрос отменён.

meetings-poll-is-closed = Голосование в этом опросе завершено.

meetings-vote-first = Сначала выберите «Да», «Возможно» или «Нет» для какого-нибудь времени.

meetings-poll-other-mode = Этот опрос просит голос такого вида, который Picacho отправить не может.
