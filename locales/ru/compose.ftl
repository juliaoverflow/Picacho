# Picacho по-русски (перевод locales/en; там же комментарии к каждому
# сообщению).

compose-that-email-link-isnt-valid = Эта ссылка на электронную почту недействительна.

compose-no-list-to-reply-to = Это сообщение пришло не из списка рассылки, принимающего ответы по электронной почте.

compose-this-scheduled-message-is-being-sent = Это запланированное сообщение отправляется прямо сейчас.

compose-new-message = Новое сообщение

compose-connect-an-account-before-sending-your = Подключите учётную запись перед отправкой. Черновик сохранён.

compose-message-sent = Сообщение отправлено

compose-message-sent-waiting = Сообщение отправлено. Оно в разделе «Жду ответа», пока кто-нибудь не ответит.

compose-message-sent-2 = Сообщение отправлено. { $notes }

compose-scheduled-to-send = Отправка запланирована: { $when }.

compose-handed-to-the-server-which-sends = Передано серверу, который отправит его { $when }, даже если Picacho закрыт.

compose-the-server-couldnt-take-it-picacho = Сервер не смог принять его ({ $e }); Picacho отправит его { $when }.

compose-its-account-was-removed = Его учётная запись удалена.

compose-scheduled-message-sent = Запланированное сообщение отправлено. { $notes }

compose-a-scheduled-message-wasnt-sent-its = Запланированное сообщение не отправлено: { $error } Оно в черновиках.

compose-from-was-reset-to = { $gone } Адрес отправителя сброшен на { $from }.

compose-sending-messages = { $count ->
        [one] Отправка { $count } сообщения…
        [few] Отправка { $count } сообщений…
        [many] Отправка { $count } сообщений…
       *[other] Отправка { $count } сообщения…
    }

compose-sending = Отправка…

compose-undo = Отменить

compose-merge-sent = { $count ->
        [one] Отправлено { $count } сообщение
        [few] Отправлено { $count } сообщения
        [many] Отправлено { $count } сообщений
       *[other] Отправлено { $count } сообщения
    }

compose-merge-some-failed = Отправлено { $sent } из { $count }. Не отправлено: { $failed }

compose-merge-already-sending = Рассылка уже отправляется; эта уйдёт, когда закончится предыдущая.

compose-merge-resuming = Отправка сообщений рассылки, оставшихся после остановки Picacho: { $count }

compose-saved-to-drafts = Сохранено в черновики

compose-this-message-cant-be-edited-as-new = Учётная запись этого сообщения здесь не настроена, поэтому его нельзя изменить как новое.

compose-the-message-couldnt-be-opened-as-new = Не удалось открыть сообщение как новое: { $e }

compose-plus-tag-refused = { $error } Отправитель снова { $from }: отправьте ещё раз, чтобы отправить с него. Ответы с { $from } теперь уходят с него, а не с его плюс-адресов, пока один из плюс-адресов не будет отправлен успешно.
