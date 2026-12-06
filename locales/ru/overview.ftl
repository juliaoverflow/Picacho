# Picacho по-русски (перевод locales/en; там же комментарии к каждому
# сообщению).

overview-good-morning = Доброе утро

overview-good-afternoon = Добрый день

overview-good-evening = Добрый вечер

overview-brief-unread = { $count ->
    [one] { $count } непрочитанное сообщение
    [few] { $count } непрочитанных сообщения
    [many] { $count } непрочитанных сообщений
   *[other] { $count } непрочитанного сообщения
}

overview-brief-needs = { $count ->
    [one] { $count } дело, требующее вашего внимания
    [few] { $count } дела, требующих вашего внимания
    [many] { $count } дел, требующих вашего внимания
   *[other] { $count } дела, требующего вашего внимания
}

overview-brief-inbox = { $count ->
    [one] { $unread } ждёт во входящих.
   *[other] { $unread } ждут во входящих.
}

overview-brief-inbox-and-needs = { $count ->
    [one] { $unread } ждёт во входящих, а последний дайджест нашёл: { $needs }.
   *[other] { $unread } ждут во входящих, а последний дайджест нашёл: { $needs }.
}

overview-brief-read-but-needs = Всё прочитано, хотя последний дайджест нашёл: { $needs }.

overview-brief-all-read = Всё во { $inbox } прочитано.

overview-brief-inbox-word = входящих

overview-brief-all-quiet = Всё прочитано. Сегодня ничего не требует вашего внимания.

overview-brief-replies = { $count ->
    [one] { $count } ответ
    [few] { $count } ответа
    [many] { $count } ответов
   *[other] { $count } ответа
}

overview-brief-overdue = { $count ->
    [one] { $all ->
        [one] он просрочен
       *[other] { $count } просрочен
    }
    [few] { $count } просрочены
    [many] { $count } просрочено
   *[other] { $count } просрочено
}

overview-brief-waiting = Вы ждёте { $replies }.

overview-brief-waiting-overdue = Вы ждёте { $replies }, и { $overdue }.

overview-brief-next-event = Далее: { $event }.

overview-brief-event = { $title } { $when }

overview-brief-packages = { $count ->
    [one] { $count } посылка
    [few] { $count } посылки
    [many] { $count } посылок
   *[other] { $count } посылки
}

overview-brief-on-the-way = { $packages } в пути.

overview-brief-on-the-way-due = { $count ->
    [one] { $packages } в пути, ожидается: { $when }.
   *[other] { $packages } в пути, первая ожидается: { $when }.
}

overview-brief-snoozed-link = { $count ->
    [one] { $count } отложенное сообщение
    [few] { $count } отложенных сообщения
    [many] { $count } отложенных сообщений
   *[other] { $count } отложенного сообщения
}

overview-brief-snoozed = { $count ->
    [one] { $snoozed } вернётся { $when }.
   *[other] { $snoozed } вернутся на этой неделе, первое — { $when }.
}

overview-brief-spent = { $count ->
    [one] В этом месяце вы потратили { $amount } по { $count } чеку.
    [few] В этом месяце вы потратили { $amount } по { $count } чекам.
    [many] В этом месяце вы потратили { $amount } по { $count } чекам.
   *[other] В этом месяце вы потратили { $amount } по { $count } чека.
}

overview-brief-trip-starts = { $trip } начинается: { $when }.

overview-brief-trip-under-way = { $trip } уже началась.

overview-brief-trip-to = Ваша поездка — { $place }

overview-brief-next-trip = Ваша следующая поездка

overview-brief-when-at = в { $time }

overview-brief-when-today = сегодня

overview-brief-when-tomorrow = завтра

overview-brief-when-tomorrow-at = завтра в { $time }

overview-brief-when-on = { $date }

overview-brief-when-on-at = { $date }, в { $time }

overview-coming-up = Ближайшее

overview-nothing-scheduled = В вашем календаре на ближайшие две недели ничего нет.

overview-all-day = Весь день

overview-tomorrow = Завтра

overview-back-soon = Возврат из отложенных

overview-open-calendar = Открыть календарь

overview-waiting-for-replies = Жду ответов

overview-waiting-meta = { $count ->
    [one] { $count } сообщение
    [few] { $count } сообщения
    [many] { $count } сообщений
   *[other] { $count } сообщения
}

overview-waiting-meta-overdue = { $count ->
    [one] { $count } сообщение
    [few] { $count } сообщения
    [many] { $count } сообщений
   *[other] { $count } сообщения
} · просрочено: { $overdue }

overview-to-sent = Кому: { $to } · отправлено { $sent }

overview-overdue-tag = Просрочено

overview-remind = Напомнить: { $when }

overview-more = ещё { $count }

overview-open-waiting = Открыть «Жду ответа»

overview-inbox-activity = Активность входящих

overview-last-two-weeks = Последние 14 дней

overview-this-week = { $count ->
    [one] сообщение за последние 7 дней
    [few] сообщения за последние 7 дней
    [many] сообщений за последние 7 дней
   *[other] сообщения за последние 7 дней
}

overview-vs-last-week = { $percent }% к прошлой неделе

overview-day-count = { $day }: { $count ->
    [one] { $count } сообщение
    [few] { $count } сообщения
    [many] { $count } сообщений
   *[other] { $count } сообщения
}

overview-top-senders = Кто писал больше всех

overview-no-mail-lately = За последние две недели новой почты нет.
