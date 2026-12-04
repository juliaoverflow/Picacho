# Picacho по-русски (перевод locales/en; там же комментарии к каждому
# сообщению).

reader-names-and-more = { $names } и ещё { $shown }

reader-message = Сообщение

reader-messages-selected = { $count ->
        [one] Выбрано { $shown } сообщение
        [few] Выбрано { $shown } сообщения
        [many] Выбрано { $shown } сообщений
       *[other] Выбрано { $shown } сообщения
    }

reader-unread-from = { $count ->
       *[other] Непрочитанных: { $shown } · от { $who }
    }

reader-from = От { $who }

reader-mark-as-read = Пометить прочитанным

reader-mark-as-unread = Пометить непрочитанным

reader-unstar = Снять звёздочку

reader-star = Пометить звёздочкой

reader-archive = В архив

reader-move-to-inbox = Переместить во входящие

reader-move-to-spam = Переместить в спам

reader-move-to-trash = Переместить в корзину

reader-move-to-folder = Переместить в папку…

reader-copy-to-folder = Копировать в папку…

reader-clear-selection = Снять выделение

reader-no-message-selected = Сообщение не выбрано

reader-message-actions = Действия с сообщением

reader-back-to-messages = @Назад к сообщениям

reader-reply = Ответить

reader-reply-all = @Ответить всем

reader-reply-all-2 = Ответить всем

reader-reply-list = @Ответить в список

reader-reply-list-2 = Ответить в список

reader-mailing-list = Список рассылки

reader-list-help = Справка

reader-list-subscribe = Подписаться

reader-list-unsubscribe = Отписаться

reader-list-post = Написать в список

reader-list-owner = Владелец

reader-list-archive = Архив

reader-list-on-the-web = { $kind } (веб)

reader-list-by-email = { $kind } (почта)

reader-forward = Переслать

reader-open-in-new-window = @Открыть в новом окне

reader-archive-message = @Архивировать сообщение

reader-snooze-until = @Отложить до…

reader-remind-me-if-no-reply = @Напомнить, если нет ответа…

reader-mark-read-unread = @Пометить прочитанным / непрочитанным

reader-move-to-trash-2 = @Переместить в корзину

reader-delete-permanently = @Удалить навсегда…

reader-preview = Просмотр

reader-save = Сохранить

reader-failed = Не удалось

reader-delayed = Задержано

reader-delivered = Доставлено

reader-relayed = Передано

reader-expanded = Развёрнуто

reader-transferred = Передано дальше

reader-opaque = Неизвестно

reader-unknown = Неизвестно

reader-delivery-report = Отчёт о доставке

reader-this-message-is-encrypted = Это сообщение зашифровано

reader-enter-your-pinal-password-to-read = Введите пароль Pinal, чтобы читать зашифрованную почту на этом устройстве. После сброса пароля используйте прежний пароль или ключ восстановления.

reader-password-or-recovery-key = Пароль или ключ восстановления

reader-unlocking = Разблокировка…

reader-unlock = Разблокировать

reader-loading-message = Загрузка сообщения…

reader-hide-details = Скрыть подробности

reader-show-details = Показать подробности

reader-message-details = Сведения о сообщении

reader-checking-the-sender = Проверка отправителя…

reader-check-sender = Проверить отправителя

reader-looks-up-spf-dkim-and-dmarc = Проверяет SPF, DKIM, DMARC и логотип бренда; DNS отправителя может увидеть, когда это произошло.

reader-couldnt-check-the-sender-no-dns = Не удалось проверить отправителя (нет ответа DNS)

reader-show-raw = Показать исходник

reader-light-email = Светлое письмо

reader-dark-email = Тёмное письмо

reader-formatted = С форматированием

reader-show-the-senders-formatting = Показать форматирование отправителя

reader-plain-text = Простой текст

reader-show-the-plain-text-version = Показать версию в простом тексте

reader-remote-images-and-styles-load-from = Внешние изображения и стили загружаются с серверов отправителя

reader-remote-images-are-blocked-so-senders = Внешние изображения заблокированы, чтобы отправитель не узнал, что вы открыли это письмо

reader-remote-images = Внешние изображения

reader-view-headers = Показать заголовки

reader-view-html = Показать HTML

reader-view-raw = Показать исходник

reader-couldnt-verify-the-signing-key-may = Не удалось проверить (ключ подписи, возможно, с тех пор изменился)

reader-with-domain = { $to_uppercase } с доменом { $d }

reader-not-checked-use-check-sender-in = Не проверено (используйте «Проверить отправителя» в сведениях о сообщении)

reader-not-recorded = Не записано

reader-message-id = Идентификатор сообщения

reader-created-at = Создано

reader-from-2 = От

reader-sent-by = Отправил

reader-to = Кому

reader-subject = Тема

reader-domain-asks-to-failures = { $verdict } (домен требует применять к сбоям политику: { $p })

reader-note = Примечание

reader-only-the-start-of-the-message = Подписано только начало сообщения; текст после него мог быть добавлен.

reader-security = Безопасность

reader-copy-to-clipboard = Копировать в буфер обмена

reader-download-raw = Скачать исходник

reader-this-message-has-no-html-part = В этом сообщении нет части HTML; оно в простом тексте.

reader-suggested-replies = Предлагаемые ответы

reader-suggested-by-local-ai-right-click = Предложено локальным ИИ. Нажмите правой кнопкой, чтобы перестать это предлагать.

reader-couldnt-verify-key-may-have-changed = { $name } не удалось проверить (ключ, возможно, изменился)

reader-conversation-messages = ЦЕПОЧКА · СООБЩЕНИЙ: { $count }

reader-to-2 = кому: { $to }

reader-more-messages = Ещё сообщений: { $hidden }

reader-to-undisclosed-recipients = скрытым получателям

reader-to-cc = кому: { $to } · копия: { $cc }

reader-cc-only = скрытым получателям · копия: { $cc }

reader-this-message-has-no-text-body = В этом сообщении нет текстовой части.

reader-hide-quoted-text = Скрыть цитируемый текст

reader-show-quoted-text = Показать цитируемый текст

reader-show-mail-labeled = Показать почту с меткой «{ $shown }»

reader-me = мне

reader-server-check = сервер:

reader-the-server-verified-the-signature = Почтовый сервер проверил подпись S/MIME.

reader-the-server-found-the-signature-isnt-valid = Почтовый сервер обнаружил, что подпись S/MIME недействительна.

reader-signed-the-server-hasnt-checked-it = Подписано S/MIME; почтовый сервер ещё не проверил подпись.

reader-the-server-couldnt-check-the-signature = Почтовому серверу не удалось проверить подпись.

reader-tls-report = Отчёт TLS

reader-tls-report-from = Отчёт TLS от { $organization }, с { $start } по { $end }

reader-tls-report-no-policy = без политики

reader-tls-report-sessions = Доставлено по TLS: { $successes }, не удалось: { $failures }

reader-converted-by = { $known ->
        [both] { $by } преобразовал часть { $date }: из { $was } в { $now }.
        [date] { $by } преобразовал часть { $date }, исходный вид: { $was }.
        [now] { $by } преобразовал часть: из { $was } в { $now }.
       *[neither] { $by } преобразовал часть, исходный вид: { $was }.
    }

reader-converted-a-server = Сервер

reader-converted-another-form = другой вид

reader-remote-content-for-this-sender = Внешнее содержимое для этого отправителя
