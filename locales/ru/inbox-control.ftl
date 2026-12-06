# Picacho по-русски (перевод locales/en; там же комментарии к каждому
# сообщению).

inbox-control-inbox-control = УПРАВЛЕНИЕ ВХОДЯЩИМИ

inbox-control-vip = VIP

inbox-control-vips = VIP

inbox-control-screener = Новые отправители

inbox-control-notifications = Уведомления

inbox-control-quiet-hours = Тихие часы

inbox-control-vip-placeholder = Адрес или @домен, например boss@work.example

inbox-control-starts-placeholder = С, например 22:00

inbox-control-ends-placeholder = До, например 07:00

inbox-control-day-mon = Пн

inbox-control-day-tue = Вт

inbox-control-day-wed = Ср

inbox-control-day-thu = Чт

inbox-control-day-fri = Пт

inbox-control-day-sat = Сб

inbox-control-day-sun = Вс

inbox-control-every-day = Каждый день

inbox-control-weekdays = По будням

inbox-control-weekends = По выходным

inbox-control-no-days = Ни одного дня

inbox-control-notify-everything = Всё

inbox-control-notify-primary-and-vips = Основные и VIP

inbox-control-notify-vips-only = Только VIP

inbox-control-add-to-vips = Добавить отправителя в VIP

inbox-control-remove-from-vips = Убрать отправителя из VIP

inbox-control-approve-sender = Одобрить отправителя

inbox-control-route-to-category = Одобрить в категорию…

inbox-control-block-sender = Заблокировать отправителя

inbox-control-now-a-vip = { $from } теперь VIP: его письма помечаются и всегда сопровождаются уведомлением

inbox-control-no-longer-a-vip = { $from } больше не VIP

inbox-control-approved = { $from } одобрен: его письма приходят во входящие

inbox-control-approved-several = Одобрено отправителей: { $count }; их письма приходят во входящие

inbox-control-blocked-several = Заблокировано отправителей: { $count }; их письма попадают в корзину

inbox-control-enter-times-like = Введите время, например 22:00 и 07:00

inbox-control-choose-a-day = Выберите дни, в которые это действует

inbox-control-paused-until = Уведомления приостановлены до { $time }

inbox-control-back-to-inbox = Назад во входящие

inbox-control-waiting-in-screener = { $count ->
        [one] { $count } сообщение от нового отправителя ждёт в разделе «Новые отправители»
        [few] { $count } сообщения от новых для вас людей ждут в разделе «Новые отправители»
        [many] { $count } сообщений от новых для вас людей ждут в разделе «Новые отправители»
       *[other] { $count } сообщения от новых для вас людей ждут в разделе «Новые отправители»
    }

inbox-control-review = Просмотреть

inbox-control-vips-about = Письма ваших VIP

inbox-control-screener-empty = Новых отправителей нет: письма от тех, кто пишет впервые, показываются здесь, пока вы не решите

inbox-control-first-time-sender = { $count ->
        [1] Первое письмо от этого отправителя
        [one] { $count } письмо от этого отправителя, пишущего впервые
        [few] { $count } письма от этого отправителя, пишущего впервые
        [many] { $count } писем от этого отправителя, пишущего впервые
       *[other] { $count } письма от этого отправителя, пишущего впервые
    }

inbox-control-approve = Одобрить

inbox-control-category = Категория

inbox-control-block = Заблокировать

inbox-control-remove = Удалить

inbox-control-vips-caption = Письма VIP помечаются короной, собираются в разделе VIP на боковой панели и сопровождаются уведомлением независимо от настроек уведомлений ниже.

inbox-control-add-vip = Добавить VIP

inbox-control-screen-new-senders = Проверять новых отправителей

inbox-control-screen-new-senders-caption = Письма от тех, кого нет в ваших контактах и кому вы не писали, ждут в разделе «Новые отправители» без уведомлений, пока вы не одобрите, не заблокируете или не распределите отправителя. На сервере ничего не перемещается.

inbox-control-none-approved = Одобренных отправителей пока нет

inbox-control-approved-sender = { $from } допущен

inbox-control-forget = Забыть

inbox-control-alert-for = Уведомлять о

inbox-control-alert-for-caption = О какой новой почте Picacho сообщает. О почте VIP сообщается всегда.

inbox-control-alert-category = Уведомлять о категории «{ $category }»

inbox-control-quiet-hours-caption = В это время уведомления не показываются; почта по-прежнему приходит.

inbox-control-window = { $start } – { $end }

inbox-control-add-quiet-time = Добавить тихое время

inbox-control-add = Добавить

inbox-control-vips-break-through = Пропускать VIP

inbox-control-vips-break-through-caption = Сообщать о письмах VIP в тихие часы

inbox-control-resume = Возобновить

inbox-control-pause-notifications = Приостановить уведомления

inbox-control-for-an-hour = На час

inbox-control-until-tomorrow = До завтрашнего утра

inbox-control-delivery = Доставка

inbox-control-scheduled-delivery = Доставлять почту по расписанию

inbox-control-scheduled-delivery-caption = Новые письма ждут — без уведомлений и без счётчиков — и приходят во «Входящие» все вместе в указанное ниже время. На сервере ничего не меняется, и поиск по-прежнему их находит.

inbox-control-delivery-times = Доставлять в

inbox-control-no-delivery-times = Время доставки не задано: письма приходят сразу

inbox-control-delivery-placeholder = Время, например 09:00

inbox-control-add-delivery-time = Добавить время

inbox-control-remove-delivery-time = Удалить { $time }

inbox-control-delivery-days = Дни доставки

inbox-control-deliver-vips-at-once = Доставлять письма VIP сразу

inbox-control-deliver-vips-at-once-caption = Письма от VIP приходят сразу, и о них сообщается как обычно

inbox-control-next-delivery = Следующая доставка в { $time }

inbox-control-no-delivery-scheduled = Доставка не запланирована: выберите время и день

inbox-control-waiting-count = { $count ->
        [one] { $count } письмо ждёт
        [few] { $count } письма ждут
        [many] { $count } писем ждут
       *[other] { $count } письма ждут
    }

inbox-control-waiting-for-delivery = { $count ->
        [one] { $count } письмо ждёт доставки в { $time }
        [few] { $count } письма ждут доставки в { $time }
        [many] { $count } писем ждут доставки в { $time }
       *[other] { $count } письма ждут доставки в { $time }
    }

inbox-control-waiting-for-delivery-now = { $count ->
        [one] { $count } письмо ждёт доставки
        [few] { $count } письма ждут доставки
        [many] { $count } писем ждут доставки
       *[other] { $count } письма ждут доставки
    }

inbox-control-deliver-now = Доставить сейчас

inbox-control-deliver-mail-now = Доставить почту сейчас

inbox-control-delivered = { $count ->
        [one] Доставлено { $count } письмо
        [few] Доставлено { $count } письма
        [many] Доставлено { $count } писем
       *[other] Доставлено { $count } письма
    }

inbox-control-enter-a-time-like = Введите время, например 09:00

inbox-control-too-many-delivery-times = Не больше { $count } вариантов времени доставки
