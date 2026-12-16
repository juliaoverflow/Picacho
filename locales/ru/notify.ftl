# Picacho по-русски (перевод locales/en; там же комментарии к каждому
# сообщению).

notify-new-messages = { $count ->
        [1] Новое сообщение
        [one] { $count } новое сообщение
        [few] { $count } новых сообщения
        [many] { $count } новых сообщений
       *[other] { $count } нового сообщения
    }

notify-a-snoozed-message-is-back-in = Отложенное сообщение вернулось во входящие

notify-snoozed-messages-are-back-in-the = Отложенных сообщений, вернувшихся во входящие: { $count }

notify-back-from-snooze = Возвращено из отложенных

notify-scheduled-message-sent = Запланированное сообщение отправлено

notify-no-reply-yet = Ответа пока нет

notify-a-message-without-a-reply = Нет ответа на сообщение, которого вы ждёте

notify-messages-without-a-reply = Нет ответа на сообщения, которых вы ждёте: { $count }

notify-to = { $subject } — кому: { $to }

notify-a-scheduled-message-wasnt-sent = Запланированное сообщение не отправлено

notify-its-in-drafts = Оно в черновиках.

notify-its-in-drafts-2 = { $subject }: { $error } Оно в черновиках.

notify-no-subject = (Без темы)

notify-upcoming-event = Ближайшее событие

notify-calendar = Календарь

notify-open = Открыть

notify-actions = Действия

notify-mark-as-read = Прочитано

notify-archive = В архив

notify-delete = Удалить

notify-reply = Ответить
notify-join-meeting = Подключиться к встрече

notify-mark-all-as-read = Все прочитаны

notify-archive-all = Все в архив

notify-delete-all = Удалить все

notify-the-account-is-gone = Учётной записи больше нет

notify-digest-title = Ваш дайджест · { $day }

notify-digest-ready = { $count ->
    [one] Ваш дайджест из { $count } цепочки или сообщения готов.
    [few] Ваш дайджест из { $count } цепочек и сообщений готов.
    [many] Ваш дайджест из { $count } цепочек и сообщений готов.
   *[other] Ваш дайджест из { $count } цепочек и сообщений готов.
}

notify-digest-ready-needs = { $needs ->
    [one] Ваш дайджест из { $count } цепочек и сообщений готов; { $needs } требует вас.
    [few] Ваш дайджест из { $count } цепочек и сообщений готов; { $needs } требуют вас.
    [many] Ваш дайджест из { $count } цепочек и сообщений готов; { $needs } требуют вас.
   *[other] Ваш дайджест из { $count } цепочек и сообщений готов; { $needs } требуют вас.
    }

notify-outbox-message-sent = Сообщение из исходящих отправлено

notify-an-outbox-message-wasnt-sent = Сообщение из исходящих не удалось отправить

notify-its-in-the-outbox = Оно ждёт в исходящих.

notify-its-in-the-outbox-2 = { $subject }: { $error } Оно ждёт в исходящих.

notify-picacho-is-locked-with-a-security-key = Picacho заблокирован ключом безопасности

notify-open-picacho-and-unlock-it = Почта не проверяется, пока вы не откроете Picacho и не разблокируете его ключом безопасности.

notify-keep-in-touch = Поддерживать связь
notify-keep-in-touch-one = Пора написать: { $name }
notify-keep-in-touch-many = Пора написать людям: { $count }
notify-keep-in-touch-someone = Пора написать тому, с кем вы поддерживаете связь
notify-contacts = Контакты

notify-dismiss = Закрыть

notify-snooze-minutes = Отложить на 10 минут
