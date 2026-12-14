# Picacho по-русски (перевод locales/en; там же комментарии к каждому
# сообщению).

subscriptions-mark-all-as-read = Пометить все прочитанными

subscriptions-mark-all-as-unread = Пометить все непрочитанными

subscriptions-move-all-to-inbox = Переместить все во входящие

subscriptions-archive-all = Все в архив

subscriptions-move-all-to-spam = Переместить все в спам

subscriptions-move-all-to-trash = Переместить все в корзину

subscriptions-move-all-to-folder = Переместить все в папку…

subscriptions-message = { $count ->
        [one] { $shown } сообщение
        [few] { $shown } сообщения
        [many] { $shown } сообщений
       *[other] { $shown } сообщения
    }

subscriptions-marked-from-as-read = Помечено прочитанным: { $messages } от { $who }

subscriptions-marked-from-as-unread = Помечено непрочитанным: { $messages } от { $who }

subscriptions-moved-from-to = Перемещено: { $messages } от { $who } в { $to }

subscriptions-couldnt-change-s-mail = Не удалось изменить почту { $who }: { $e }

subscriptions-add-this-mailboxs-account-to-unsubscribe = Добавьте учётную запись этого почтового ящика, чтобы отписаться.

subscriptions-checking-how-to-unsubscribe-from = Проверка способа отписаться от { $who }…

subscriptions-couldnt-unsubscribe = Не удалось отписаться: { $e }

subscriptions-email-to-unsubscribe = Написать на { $to }, чтобы отписаться?

subscriptions-a-message-saying-unsubscribe-with-the = Сообщение со словом «unsubscribe» и темой «{ $subject }» будет отправлено с { $email } на { $to }.

subscriptions-send = Отправить

subscriptions-open-s-unsubscribe-page = Открыть страницу отписки { $who }?

subscriptions-will-open-in-your-browser = { $url } откроется в вашем браузере.

subscriptions-open = Открыть

subscriptions-the-senders-signature-doesnt-cover-this =
    {""}
    Подпись отправителя не охватывает этот запрос, поэтому он может исходить не от { $address }.

subscriptions-cancel = Отмена

subscriptions-unsubscribed-from = Вы отписались от { $who }

subscriptions-picacho-only-opens-web-and-email = Picacho открывает только веб-ссылки и ссылки на электронную почту.

subscriptions-finish-unsubscribing-from-on-the-page = Завершите отписку от { $who } на открывшейся странице

subscriptions-unsubscribed = Отписано

subscriptions-unsubscribing = Отписка…

subscriptions-unsubscribe = Отписаться

subscriptions-this-message-is-from-a-mailing = Это сообщение из списка рассылки или подписки.

subscriptions-subscriptions = Подписки

subscriptions-choose-a-subscription-to-see-its = Выберите подписку, чтобы увидеть её почту

subscriptions-subscribed = Подписан · { $shown }

subscriptions-unsubscribed-2 = Отписан · { $shown }

subscriptions-senders-whose-mail-offers-to-unsubscribe = Отправители, чьи письма предлагают отписаться

subscriptions-sender-message-unread = отправителей: { $senders_shown } · сообщений: { $messages_shown } · непрочитанных: { $unread }

subscriptions-loading = Загрузка…

subscriptions-you-havent-unsubscribed-from-anything-yet = Вы пока ни от чего не отписались

subscriptions-no-subscriptions-found = Подписок не найдено

subscriptions-more-actions = @Другие действия

subscriptions-unread = Непрочитанных: { $shown }

subscriptions-message-2 = { $count ->
        [one] { $shown } сообщение
        [few] { $shown } сообщения
        [many] { $shown } сообщений
       *[other] { $shown } сообщения
    }

subscriptions-selected = { $count ->
       *[other] Выбрано: { $shown }
    }

subscriptions-mark-as-read = @Пометить прочитанным

subscriptions-move-to-trash = @Переместить в корзину

subscriptions-done = Готово

subscriptions-back-to-subscriptions = @Назад к подпискам

subscriptions-message-unread = { $address } · сообщений: { $shown } · непрочитанных: { $unread }

subscriptions-no-messages = Нет сообщений

subscriptions-back-to-the-list = @Назад к списку

subscriptions-subscriptions-2 = Подписки › { $name }

subscriptions-last-email = Последнее письмо { $date }

# The stream of newsletters from the Inbox, read one article at a time
subscriptions-reading = Чтение

# Button over the subscriptions that opens Reading
subscriptions-read = Читать

subscriptions-read-newsletters = Читать рассылки

subscriptions-back-to-reading = @Назад к чтению

subscriptions-reading-archive = @В архив

subscriptions-reading-nothing = Во входящих нет рассылок

subscriptions-reading-no-subject = (Без темы)

subscriptions-reading-articles = { $count ->
        [one] { $shown } статья
        [few] { $shown } статьи
        [many] { $shown } статей
       *[other] { $shown } статьи
    } · непрочитанных: { $unread }

# Switch in Reading and in Settings → Rules & Layout; off at first
subscriptions-reading-hide-inbox = Скрывать рассылки во входящих

subscriptions-reading-hide-inbox-caption = Рассылки от отправителей, на которых вы подписаны, видны только в разделе «Чтение».
