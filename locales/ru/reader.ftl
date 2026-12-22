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
reader-view-in-archive = Открыть в архиве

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

reader-trackers-blocked = { $count ->
        [one] Заблокировано { $shown } скрытое следящее изображение, сообщающее отправителю, когда вы открываете письмо
        [few] Заблокировано { $shown } скрытых следящих изображения, сообщающих отправителю, когда вы открываете письмо
        [many] Заблокировано { $shown } скрытых следящих изображений, сообщающих отправителю, когда вы открываете письмо
       *[other] Заблокировано { $shown } скрытого следящего изображения, сообщающих отправителю, когда вы открываете письмо
    }

reader-trackers-blocked-from = { $count ->
        [one] Заблокирован { $shown } трекер, сообщающий отправителю, когда вы открываете письмо: { $providers }
        [few] Заблокировано { $shown } трекера, сообщающих отправителю, когда вы открываете письмо: { $providers }
        [many] Заблокировано { $shown } трекеров, сообщающих отправителю, когда вы открываете письмо: { $providers }
       *[other] Заблокировано { $shown } трекера, сообщающих отправителю, когда вы открываете письмо: { $providers }
    }

reader-trackers-separator = { ", " }

reader-trackers-sites-you-blocked = заблокированные вами сайты

reader-trackers-your-address = изображения с вашим адресом электронной почты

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

reader-thread-show-as-tree = Деревом

reader-thread-show-by-date = По дате

# The open message, where a conversation's tree lists it
reader-thread-reading = Открыто сейчас

# A hunk of a patch in a message, quoted alone in a reply to comment under it
reader-quote-hunk = Процитировать в ответе

reader-copy-hunk = Копировать фрагмент

reader-hunk-copied = Фрагмент скопирован

reader-hunk-too-large-to-copy = Фрагмент слишком велик для буфера обмена Android

reader-patch-more-lines = Ещё строк патча: { $count }

# Bidirectional control characters ("Trojan Source") in a patch
reader-patch-reordering = В этом патче есть символы, меняющие порядок текста (их число: { $count }). Так можно скрыть, что на самом деле делает изменение. Они показаны своими кодами.

reader-dmarc-report = Отчёт DMARC
reader-dmarc-report-from = Отчёт DMARC от { $organization } о домене { $domain }, с { $start } по { $end }
reader-dmarc-report-totals = Писем: { $messages }. Прошли DMARC: { $passed }, не прошли: { $failed } (в карантине: { $quarantined }, отклонено: { $rejected })
reader-dmarc-report-policy = Политика домена для писем, не прошедших проверку: { $policy }, для { $percent }% из них
reader-dmarc-report-policy-all = Политика домена для писем, не прошедших проверку: { $policy }
reader-dmarc-report-policy-testing = Политика домена для писем, не прошедших проверку: { $policy }, в тестовом режиме
reader-dmarc-report-nonexistent = Несуществующие поддомены: { $policy }
reader-report-domain = Домен
reader-report-policy = Политика
reader-report-successful = Успешно
reader-report-failed = Неудачно
reader-report-failures = Сбои
reader-report-failure = Сбой
reader-report-receiving-server = Принимающий сервер
reader-report-sending-server = Отправляющий сервер
reader-report-sessions = Сеансы
reader-report-messages = Письма
reader-report-applied = Применено
reader-report-from-domain = Домен отправителя
reader-report-pass = прошло
reader-report-fail = не прошло
reader-report-neutral = нейтрально
reader-report-delivered = доставлено
reader-report-quarantined = в карантине
reader-report-rejected = отклонено
reader-report-more = Ещё не показано: { $n }

reader-feedback-report = Отчёт о жалобе

reader-feedback-report-kind = { $kind ->
        [abuse] Жалоба на спам
        [fraud] Жалоба на мошенничество
        [virus] Сообщение о вирусе
        [not-spam] Отметка «не спам»
        [auth-failure] Отчёт о сбое проверки подлинности
        *[other] Отчёт о жалобе
    }

reader-feedback-report-says = { $kind ->
        [abuse] Получатель отметил письмо как спам.
        [fraud] Получатель сообщил о письме как о мошенничестве или фишинге.
        [virus] О письме сообщили, что в нём вирус.
        [not-spam] Получатель отметил письмо как не спам.
        [auth-failure] Письмо не прошло проверку отправителя (DKIM, SPF или DMARC).
        *[other] Почтовый сервис прислал отзыв о письме.
    }

reader-feedback-detail = Поле

reader-feedback-value = Значение

reader-feedback-from = От

reader-feedback-to = Кому

reader-feedback-subject = Тема

reader-feedback-sent = Отправлено

reader-feedback-message-id = ID письма

reader-feedback-envelope-from = Отправитель конверта

reader-feedback-envelope-to = Получатель конверта

reader-feedback-arrived = Получено

reader-feedback-failed-check = Непройденная проверка
reader-feedback-check = { $check ->
        [adsp] домен заявляет, что подписывает всю свою почту (ADSP)
        [bodyhash] DKIM: текст изменён после подписания
        [revoked] DKIM: ключ отозван
        [signature] DKIM: подпись не прошла проверку
        [spf] SPF
        [dmarc] DMARC
        *[other] другое
    }
reader-feedback-unaligned = Не выровнено
reader-feedback-dkim-signature = Подпись DKIM
reader-feedback-requested = Отчёт запрошен
reader-feedback-requested-by-signature = подписью DKIM (r=y)
reader-feedback-spf-record = Запись SPF
reader-feedback-delivery = Доставка

reader-feedback-link = Ссылка

reader-feedback-auth-results = Результаты проверки подлинности

reader-feedback-incidents = Сколько раз

reader-feedback-reported-by = Кто сообщил

reader-feedback-reported-with = Чем отправлено

reader-keep-on-server = Сохранить на сервере

reader-tuta-sender-verified = Tuta проверила ключ отправителя.

reader-tuta-sender-verified-by-you = Tuta проверила ключ отправителя, который проверили и вы.

reader-tuta-sender-failed = Tuta не смогла проверить ключ отправителя.

reader-tuta-sender-downgraded = Старое шифрование: отправитель не проверен.

reader-smime-when-it-arrived = При получении: { $status }.

reader-smime-state-verified = проверена

reader-smime-state-not-valid = недействительна

reader-smime-state-not-checked = не проверялась

reader-smime-checked-at = Проверено { $date }.

proton-extras-deletes-itself = Это сообщение удалится у всех { $when }.

proton-extras-keep = Оставить

proton-extras-kept = Само оно не удалится.

proton-extras-scheduled = Proton отправит это сообщение в запланированное время.

proton-extras-tuta-scheduled = Tuta отправит это сообщение в запланированное время.

proton-extras-take-back = Вернуть

proton-extras-taken-back = Возвращено в черновики.

proton-extras-eo-banner = Это сообщение ведёт на письмо, защищённое паролем.

proton-extras-eo-password = Пароль

proton-extras-eo-open = Открыть

proton-extras-eo-reply = Ответить

proton-extras-eo-send-reply = Отправить ответ

proton-extras-eo-attach = Вложить файлы…

proton-extras-eo-remove-file = Убрать { $name }

proton-extras-eo-replied = Ответ отправлен через Proton.

proton-extras-eo-replied-tuta = Ответ отправлен через Tuta.

proton-extras-eo-password-first = Сначала введите пароль сообщения.

tuta-report-spam = Пожаловаться на спам

tuta-report-phishing = Пожаловаться на фишинг

tuta-reported-spam = Сообщено в Tuta как спам.

tuta-reported-phishing = Сообщено в Tuta как фишинг.

tuta-report-asked-title = { $count ->
        [one] Сообщить Tuta, что { $count } письмо — спам?
        [few] Сообщить Tuta, что { $count } письма — спам?
        [many] Сообщить Tuta, что { $count } писем — спам?
       *[other] Сообщить Tuta, что { $count } письма — спам?
    }

tuta-report-asked-body = Тогда Tuta сможет прочитать эти письма, и только их, чтобы улучшить свой спам-фильтр.

tuta-report-asked-report = Сообщить

reader-expired-on = Истекло { $date }

reader-expired = Истекло

reader-reactions = Реакции
reader-reacted = Реакция: { $emoji }
reader-reaction-chip = { $emoji }, реакций: { $count }
reader-reaction-you = Вы
reader-reaction-add = Добавить реакцию
reader-reaction-more = Больше эмодзи
reader-reaction-fewer = Меньше эмодзи
reader-reaction-failed = Реакция не отправлена: { $error }
