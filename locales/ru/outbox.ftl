# Picacho по-русски (перевод locales/en; там же комментарии к каждому
# сообщению).

outbox-title = Исходящие

outbox-caption = Сообщения, отправленные без подключения, ждут здесь и уходят, как только появляется соединение. Откройте сообщение, чтобы изменить его до отправки.

outbox-empty = Ничего не ждёт отправки.

outbox-status = { $count ->
    [one] { $count } сообщение ждёт отправки
    [few] { $count } сообщения ждут отправки
    [many] { $count } сообщений ждут отправки
   *[other] { $count } сообщения ждут отправки
}

outbox-status-failed = В исходящих: { $count }, не отправлено: { $failed }

outbox-to = Кому: { $to }

outbox-waiting = Ожидает соединения с { $since }

outbox-waiting-tried = Ожидает с { $since }, попыток: { $count }: { $reason }

outbox-sending = Отправка…

outbox-failed = Не отправлено: { $error }

outbox-send-now = Отправить сейчас

outbox-try-again = Повторить

outbox-send-all = Отправить всё сейчас

outbox-edit = Изменить

outbox-move-to-drafts = Переместить в черновики

outbox-delete = Удалить

outbox-being-sent = Это сообщение отправляется.

outbox-moved-to-drafts = Перемещено в черновики. Оно отправится, только когда вы отправите его снова.

outbox-saved-offline = Нет соединения: сообщение ждёт в исходящих и будет отправлено, когда вы снова будете в сети.

outbox-message-sent = Сообщение из исходящих отправлено. { $notes }

outbox-couldnt-send = Сообщение из исходящих не удалось отправить: { $error } Оно ждёт там, пока вы это не исправите.

outbox-draft-waiting = В исходящих, ждёт соединения · { $body }

outbox-draft-failed = В исходящих, не отправлено: { $send_error } · { $body }

outbox-banner-waiting = В исходящих: оно будет отправлено, как только появится соединение, если только не открыто здесь.

outbox-banner-failed = В исходящих, не отправлено: { $send_error } Измените его и отправьте снова.
