# Picacho по-русски (перевод locales/en; там же комментарии к каждому
# сообщению).

composer-recipients = Получатели

composer-cc = Копия

composer-bcc = Скрытая копия

composer-where-replies-go = Куда идут ответы

composer-subject = Тема

composer-find-an-address = Найти адрес

composer-write-your-message = Напишите сообщение…

composer-forward = Переслать

composer-reply = Ответить

composer-new-message = Новое сообщение

composer-pasted-image = Вставленное изображение.{ $extension }

composer-paste-without-formatting = Вставить без форматирования

composer-paste-with-formatting = Вставить с форматированием

composer-choose-a-time-in-the-future = Выберите время в будущем.

composer-sends-only-as-its-aliases-choose = { $email } отправляет только от имени своих псевдонимов. Выберите псевдоним в поле «От».

composer-add-at-least-one-recipient = Добавьте хотя бы одного получателя.

composer-reply-to = Адрес для ответа: { $e }

composer-send-unencrypted = Отправить без шифрования?

composer-send-without-the-quote = Отправить без цитаты

composer-keep-editing = Продолжить редактирование

composer-this-message-has-no-subject = У этого сообщения нет темы.

composer-the-message-mentions-an-attachment-but = В сообщении упоминается вложение, но ничего не прикреплено.

composer-recipients-outside-organization = { $count ->
        [one] { $count } получатель вне вашей организации: { $names }.
        [few] { $count } получателя вне вашей организации: { $names }.
        [many] { $count } получателей вне вашей организации: { $names }.
       *[other] { $count } получателя вне вашей организации: { $names }.
    }

composer-recipients-outside-organization-more = { $count ->
        [one] { $count } получатель вне вашей организации: { $names } и ещё { $more }.
        [few] { $count } получателя вне вашей организации: { $names } и ещё { $more }.
        [many] { $count } получателей вне вашей организации: { $names } и ещё { $more }.
       *[other] { $count } получателя вне вашей организации: { $names } и ещё { $more }.
    }

composer-reply-goes-to-many = { $count ->
        [one] Этот ответ получит { $count } человек.
        [few] Этот ответ получат { $count } человека.
        [many] Этот ответ получат { $count } человек.
       *[other] Этот ответ получат { $count } человека.
    }

composer-schedule-anyway = Всё равно запланировать?

composer-send-anyway = Всё равно отправить?

composer-schedule = Запланировать

composer-send = Отправить

composer-not-sent = Не отправлено { $when }: { $send_error }

composer-scheduled-to-send-it-waits-in = Отправка запланирована: { $when }. До тех пор оно ждёт в черновиках, пока Picacho открыт.

composer-dont-send-later = Не отправлять позже

composer-remind-me-if-no-reply = Напомнить, если нет ответа

composer-reminds-you-if-no-reply = { $days ->
        [1] Если никто не ответит в течение суток, Picacho напомнит вам.
        [7] Если никто не ответит в течение недели, Picacho напомнит вам.
        [14] Если никто не ответит в течение двух недель, Picacho напомнит вам.
        [one] Если никто не ответит в течение { $days } дня, Picacho напомнит вам.
        [few] Если никто не ответит в течение { $days } дней, Picacho напомнит вам.
        [many] Если никто не ответит в течение { $days } дней, Picacho напомнит вам.
       *[other] Если никто не ответит в течение { $days } дня, Picacho напомнит вам.
    }

composer-remind-me-if-nobody-replies = НАПОМНИТЬ, ЕСЛИ НИКТО НЕ ОТВЕТИТ

composer-dont-remind-me = Не напоминать

composer-rich-text = Форматированный текст

composer-send-later = Отправить позже

composer-send-later-2 = ОТПРАВИТЬ ПОЗЖЕ

composer-no-templates-yet-write-a-message = Шаблонов пока нет. Напишите сообщение, которое часто отправляете, и сохраните его здесь.

composer-save-this-message-as-a-template = Сохранить это сообщение как шаблон

composer-write-something-first-then-save-it = Сначала что-нибудь напишите, затем сохраните как шаблон

composer-template = Шаблон

composer-attach = Прикрепить

composer-save-draft = Сохранить черновик

composer-move-into-main-window = Вернуть в главное окно

composer-restore = Восстановить

composer-minimize = Свернуть

composer-exit-full-size = Выйти из полноэкранного режима

composer-full-size = На весь экран

composer-open-in-new-window = Открыть в новом окне

composer-pop-out-reply = Вынести ответ в окно

composer-save-and-close = Сохранить и закрыть

composer-new-alias-for = Новый псевдоним { $label } для { $email }

composer-removed-address = Удалённый адрес

composer-this-address-was-removed-from-choose = Этот адрес удалён из { $email }. Выберите другой.

composer-sent-through = Отправлено через { $host }.

composer-sent-through-s-server = Отправлено через сервер { $email }.

composer-choose-an-alias = Выберите псевдоним

composer-sends-only-as-its-aliases-settings = { $email } отправляет только от имени своих псевдонимов («Настройки → Пересылка»).

composer-no-longer-exists-choose-another-address = { $send_as } больше не существует. Выберите другой адрес.

composer-sent-through-from-recipients-see = Отправлено через { $label } с адреса { $email }. Получатели увидят { $email2 }.

composer-from = От

composer-accounts = Учётные записи

composer-through = Через { $host }

composer-through-2 = Через { $email }

composer-aliases = Псевдонимы { $label }

composer-sends-through = Отправляет через { $email }

composer-through-3 = { $note } · через { $email }

composer-no-address-matches = Подходящих адресов нет.

composer-to = Кому

composer-reply-to-2 = Адрес для ответа

composer-bold = Полужирный

composer-italic = Курсив

composer-underline = Подчёркнутый

composer-strikethrough = Зачёркнутый

composer-code = Код

composer-heading = Заголовок

composer-bulleted-list = Маркированный список

composer-numbered-list = Нумерованный список

composer-quote = Цитата

composer-link = Ссылка

composer-link-address = Адрес ссылки

composer-remove-link = Удалить ссылку

composer-aligned-left-center = Выравнивание по левому краю: по центру

composer-centered-align-right = По центру: по правому краю

composer-aligned-right-align-left = Выравнивание по правому краю: по левому краю

composer-clear-formatting = Очистить форматирование

composer-no-spelling-suggestions = Нет вариантов

composer-learn-spelling = Добавить в словарь

composer-ignore-spelling = Игнорировать

composer-spelling-language = Язык проверки орфографии: { $language }

composer-spelling-automatic = Автоматически

composer-spelling-automatic-hint = Языки приложения и системы

composer-check-spelling-in = Проверять орфографию этого сообщения на языке

composer-spelling-looking = Поиск словарей…

composer-spelling-no-dictionaries = Словари орфографии не установлены

composer-spelling-missing = { $language } (словаря здесь нет)

composer-cut = Вырезать

composer-copy = Копировать

composer-paste = Вставить

composer-select-all = Выбрать всё

composer-preview = Просмотр

composer-remove = Удалить

composer-sending = Отправка…

composer-draft-saved = Черновик сохранён

composer-editing = Редактирование…

composer-send-later-3 = Отправить позже…

composer-attach-files-or-drop-them-here = Прикрепить файлы (или перетащить сюда)

composer-templates = Шаблоны

composer-templates-heading = ШАБЛОНЫ

composer-formatting-on-sent-with-bold-lists = Форматирование включено: письмо уйдёт с полужирным шрифтом, списками и ссылками

composer-plain-text-turn-formatting-on = Простой текст: включить форматирование

composer-signed-with-your-openpgp-key = Подписано вашим ключом OpenPGP

composer-sign-with-your-openpgp-key = Подписать вашим ключом OpenPGP

composer-signed-with-your-s-mime-certificate = Подписано вашим сертификатом S/MIME

composer-sign-with-your-s-mime-certificate = Подписать вашим сертификатом S/MIME

composer-normal-priority-mark-as-important = Обычный приоритет: пометить как важное

composer-high-priority-mark-as-low-priority = Высокий приоритет: пометить как неважное

composer-low-priority-back-to-normal = Низкий приоритет: вернуть обычный

composer-encrypted-to-each-recipients-openpgp-key = Шифруется ключом OpenPGP каждого получателя

composer-encrypt-with-openpgp-picacho-looks-up = Зашифровать с помощью OpenPGP (Picacho ищет ключи получателей)

composer-encrypted-to-each-recipients-s-mime = Шифруется сертификатом S/MIME каждого получателя

composer-encrypt-with-s-mime-recipients-must = Зашифровать с помощью S/MIME (получатели должны были прислать вам подписанное письмо)

composer-the-subject-is-encrypted-too-others = Тема тоже зашифрована (остальные увидят «...»)

composer-encrypt-the-subject-too = Шифровать и тему

composer-using-s-mime-switch-to-openpgp = Используется S/MIME: переключить на OpenPGP

composer-using-openpgp-switch-to-s-mime = Используется OpenPGP: переключить на S/MIME

composer-sent-as-inline-pgp = Отправляется как встроенный PGP (простой текст, для программ без PGP/MIME): переключить на PGP/MIME

composer-sent-as-pgp-mime = Отправляется как PGP/MIME: переключить на встроенный PGP для программ, читающих только его

composer-discard-draft = Удалить черновик

composer-new-message-2 = Новое сообщение

composer-slash-heading-1 = Заголовок 1

composer-slash-heading-1-detail = Крупный заголовок раздела

composer-slash-heading-2 = Заголовок 2

composer-slash-heading-2-detail = Заголовок раздела

composer-slash-heading-3 = Заголовок 3

composer-slash-heading-3-detail = Заголовок поменьше

composer-slash-bulleted-list = Маркированный список

composer-slash-bulleted-list-detail = Список с маркерами

composer-slash-numbered-list = Нумерованный список

composer-slash-numbered-list-detail = Список с номерами

composer-slash-quote = Цитата

composer-slash-quote-detail = Текст, выделенный как цитата

composer-slash-code-block = Блок кода

composer-slash-code-block-detail = Текст моноширинным шрифтом, как набран

composer-slash-table = Таблица

composer-slash-table-detail = Сетка из 2 строк и 3 столбцов

composer-slash-divider = Разделитель

composer-slash-divider-detail = Линия через всё сообщение

composer-slash-emoji = Эмодзи

composer-slash-emoji-detail = Выбрать эмодзи

composer-slash-date = Сегодняшняя дата

composer-slash-date-detail = Дата, записанная словами

composer-slash-time = Время

composer-slash-time-detail = Текущее время

composer-slash-no-match = Подходящих команд нет

composer-slash-template = Шаблон

composer-find = Найти

composer-replace-with = Заменить на

composer-replaced = { $count ->
        [one] Заменено { $count } совпадение
        [few] Заменено { $count } совпадения
        [many] Заменено { $count } совпадений
       *[other] Заменено { $count } совпадения
    }

composer-no-matches = Совпадений нет

composer-match-of = { $current } из { $count }

composer-previous-match = Назад

composer-next-match = Далее

composer-match-case = Учитывать регистр

composer-replace = Заменить

composer-replace-all = Заменить все

composer-close-find = Закрыть поиск

composer-find-and-replace = Найти и заменить

composer-find-an-emoji = Найти эмодзи

composer-recently-used = Недавно использованные

composer-no-emoji-found = Эмодзи не найдены

composer-insert-emoji = Вставить эмодзи

composer-text-style = Цвет, шрифт и размер текста

composer-automatic-color = Автоматически

composer-no-highlight = Без выделения

composer-default-font = Шрифт сообщения

composer-normal-size = Обычный

composer-text-color = Цвет текста

composer-highlight = Выделение

composer-size = Размер

composer-font = Шрифт

composer-table = Таблица

composer-insert-table = Вставить таблицу

composer-table-size = Таблица { $rows } × { $columns }

composer-insert-row-above = Вставить строку выше

composer-insert-row-below = Вставить строку ниже

composer-insert-column-left = Вставить столбец слева

composer-insert-column-right = Вставить столбец справа

composer-widen-column = Расширить столбец

composer-narrow-column = Сузить столбец

composer-equal-columns = Одинаковая ширина столбцов

composer-delete-row = Удалить строку

composer-delete-column = Удалить столбец

composer-delete-table = Удалить таблицу

composer-drag-column-edges = Перетаскивайте границы между столбцами, чтобы изменить их ширину.

composer-pictures-size = Изображения: { $size }

composer-pictures-size-tip = Насколько крупными отправляются изображения: маленькие уходят быстрее и занимают меньше места в чужих почтовых ящиках. Нажмите, чтобы изменить.

composer-too-large-encrypted = Эти вложения могут быть слишком большими для отправки, а зашифрованное сообщение не может передавать их ссылками.

composer-too-large-shared = Слишком велики для отправки по почте: самые большие файлы уйдут ссылками из { $host }.

composer-too-large-set-up-cloud = Эти вложения могут быть слишком большими для отправки. Настройте облачное хранилище в «Настройки → Создание писем», чтобы передавать их ссылками.

composer-more = Ещё

composer-mail-merge = Рассылка

composer-mail-merge-2 = Рассылка…

composer-close-mail-merge = Закрыть рассылку

composer-merge-explained = Отправьте это сообщение каждому человеку из таблицы, сохранённой в формате CSV. Вставьте метку столбца в тему или текст, и каждое сообщение получит значение для этого человека.

composer-merge-choose = Выбрать файл CSV…

composer-merge-other-file = Другой файл…

composer-merge-file = { $file }: { $count ->
        [one] { $count } строка
        [few] { $count } строки
        [many] { $count } строк
       *[other] { $count } строки
    }

composer-merge-addresses-from = Адреса из столбца

composer-merge-next-column = Использовать следующий столбец

composer-merge-placeholders = Метки (вставляются там, где курсор)

composer-merge-preview = Сообщение { $current } из { $count }

composer-merge-to = Кому: { $to }

composer-merge-skipped = { $count ->
        [one] В { $count } строке нет адреса электронной почты, она пропускается.
        [few] В { $count } строках нет адреса электронной почты, они пропускаются.
        [many] В { $count } строках нет адреса электронной почты, они пропускаются.
       *[other] В { $count } строки нет адреса электронной почты, они пропускаются.
    }

composer-merge-no-copies = Копия и скрытая копия не используются: каждое сообщение уходит только на адрес из своей строки.

composer-merge-no-addresses = Ни в одной строке выбранного столбца нет адреса электронной почты.

composer-merge-confirm = { $count ->
        [one] Отправить { $count } персонализированное сообщение?
        [few] Отправить { $count } персонализированных сообщения?
        [many] Отправить { $count } персонализированных сообщений?
       *[other] Отправить { $count } персонализированного сообщения?
    }

composer-merge-send = { $count ->
        [one] Отправить { $count } сообщение
        [few] Отправить { $count } сообщения
        [many] Отправить { $count } сообщений
       *[other] Отправить { $count } сообщения
    }

composer-merge-sending = Отправка { $current } из { $count }…

composer-snippets = Фрагменты

composer-snippet = Фрагмент

composer-save-selection-as-snippet = Сохранить выделенное как фрагмент

composer-select-text-for-a-snippet = Сначала выделите текст, который нужно сохранить как фрагмент.

composer-ask-for-read-receipt = Запросить уведомление о прочтении

composer-ask-for-delivery-receipt = Запросить отчёты о доставке

composer-custom-headers = Свои заголовки

composer-custom-headers-add = Добавить свои заголовки…

composer-custom-headers-edit = Свои заголовки ({ $count })…

composer-custom-headers-summary = Свои заголовки: { $names }

composer-custom-headers-placeholder = X-Header-Name: значение

composer-custom-headers-caption = По одному в строке, в виде «X-Name: значение». Имена начинаются с «X-».

composer-custom-headers-close = Закрыть свои заголовки

composer-edit-html = Изменить HTML

composer-html-source-back = Вернуться к редактору с форматированием

composer-html-source-notice = Вы редактируете HTML: он отправляется как написан. При возврате к редактору с форматированием то, что он не умеет показывать, например некоторые макеты, может быть упрощено.

composer-autocrypt-tip-encrypt = Autocrypt предлагает шифровать

composer-autocrypt-tip-discourage = Autocrypt не советует: некоторые получатели могут не читать зашифрованную почту

composer-autocrypt-tip-disable = Для некоторых получателей пока нет известного ключа

composer-autocrypt-suggests-encrypting = Все, кому вы пишете, могут читать зашифрованную почту и предпочитают её (Autocrypt).

composer-autocrypt-suggests-encrypting-reply = Это ответ на зашифрованное письмо, и все, кому вы пишете, могут читать зашифрованную почту: зашифровать и ответ?

composer-autocrypt-encrypt = Зашифровать

composer-autocrypt-not-now = Не сейчас

composer-autocrypt-discourages-encrypting = Некоторые получатели могут не суметь прочитать зашифрованную почту: их ключ устарел (их письма какое-то время приходят без него) или получен только из чужого сообщения.

composer-autocrypt-no-key-yet = Для некоторых получателей пока нет известного ключа; Picacho ищет их при отправке и сообщит, у кого их нет.

composer-autocrypt-discouraged-doubt = Некоторые получатели могут не суметь прочитать зашифрованную почту: их ключ устарел или получен только из чужого сообщения (Autocrypt).

composer-available-times = Вставить свободное время…
composer-available-title = Вставить свободное время
composer-available-close = Закрыть свободное время
composer-available-explained = Ваше свободное рабочее время из календаря будет вставлено в место курсора.
composer-available-length = Длительность встречи
composer-available-minutes = { $minutes } мин
composer-available-within = В течение
composer-available-days = { $days ->
        [one] { $days } дня
        [few] { $days } дней
        [many] { $days } дней
       *[other] { $days } дня
    }
composer-available-also-in = Также показать время в
composer-available-zone-hint = Город или пояс собеседника (необязательно)
composer-available-looking = Смотрим ваш календарь…
composer-available-none = В это время в рабочие часы нет свободного времени.
composer-available-no-calendar = Подключите календарь, чтобы предлагать свободное время.
composer-available-insert = Вставить
composer-slash-available = Свободное время
composer-slash-available-detail = Свободное время из календаря

# Plus addressing (you+tag@domain) in From.
composer-plus-tag = +метка
composer-plus-tag-make = Отправить с адреса +метка, созданного для получателя
composer-plus-tag-another = Создать другую метку
composer-plus-tag-remove = Отправить с адреса без метки
composer-plus-tag-placeholder = метка
composer-plus-tag-invalid = «{ $tag }» не может быть меткой: используйте буквы, цифры, «-», «_» или «.», до 40.

# The footer's button and its menu's name
composer-assist = Помощь в письме

composer-assist-menu-caption = Работает с выделенным или со всем, что вы написали.

# Tasks, in the menu, the slash menu and the panel's heading
composer-assist-replies = Предложить ответы

composer-assist-expand = Развернуть в текст

composer-assist-professional = Сделать деловым

composer-assist-friendly = Сделать дружелюбным

composer-assist-concise = Сделать короче

composer-assist-proofread = Проверить текст

# Under each task in the slash menu
composer-assist-slash-detail = Помощь в письме, на этом устройстве

composer-assist-working = Пишу на этом устройстве…

composer-assist-stop = Остановить

composer-assist-close = Закрыть

composer-assist-try-again = Повторить

composer-assist-replace = Заменить

composer-assist-open-settings = Открыть настройки

composer-assist-unchanged = Исправления не нужны.

composer-assist-ready = Предложение готово.

composer-assist-replies-ready = { $count ->
        [one] Предложен { $count } ответ.
        [few] Предложено { $count } ответа.
        [many] Предложено { $count } ответов.
       *[other] Предложено { $count } ответа.
    }

# Above a proofreading's changes, struck through and written in
composer-assist-changes = { $count ->
        [one] { $count } изменение
        [few] { $count } изменения
        [many] { $count } изменений
       *[other] { $count } изменения
    }

# $service: "Qwen3 1.7B", "Apple Foundation Models", "Gemini Nano"
composer-assist-written-by = Написано в { $service }. Прочитайте перед отправкой: возможны ошибки.

composer-assist-on-device = Работает на этом устройстве. Ничего никуда не отправляется и не сохраняется.

composer-assist-not-in-html = Помощь в письме работает с текстом сообщения, а не с HTML, написанным вручную.

composer-assist-select-text = В этой части есть картинки, таблицы или линии. Выделите текст, с которым нужно работать.

composer-assist-changed = Текст изменился после того, как это было написано. Повторите.

composer-plus-tag-refused-before = Сервер этого адреса уже отклонял его плюс-адреса

composer-tuta-templates = Шаблоны Tuta

composer-tuta-knowledge-base = База знаний

composer-tuta-keys-changed = { $count ->
        [one] Ключ { $addresses } изменился. Tuta не отправит письмо, пока вы его не примете.
        [few] Ключи { $addresses } изменились. Tuta не отправит письмо, пока вы их не примете.
        [many] Ключи { $addresses } изменились. Tuta не отправит письмо, пока вы их не примете.
       *[other] Ключи { $addresses } изменились. Tuta не отправит письмо, пока вы их не примете.
    }

composer-tuta-keys-accept = Принять новые ключи

composer-tuta-keys-accepting = Принимаем…

composer-proton-options = Пароль и срок действия

composer-proton-password = Пароль для получателей вне Proton

composer-proton-hint = Подсказка к паролю

composer-proton-password-caption = Получатели, для которых Proton не может зашифровать письмо, читают его на сайте Proton с этим паролем. Сообщите им пароль другим способом.

composer-proton-expires = Удалить у всех через

composer-proton-expires-never = Никогда

composer-proton-expires-hour = 1 час

composer-proton-expires-day = 1 день

composer-proton-expires-week = 1 неделя

composer-proton-expires-four-weeks = 4 недели

composer-proton-summary-both = Защищено паролем и удаляется само после отправки

composer-proton-summary-password = Защищено паролем для получателей вне Proton

composer-proton-summary-expires = Удаляется у всех само после отправки

composer-tuta-options = Пароль для получателей вне Tuta

composer-tuta-password = Пароль для получателей вне Tuta

composer-tuta-password-caption = Получатели без Tuta читают письмо на сайте Tuta с этим паролем. Сообщите им пароль другим способом.

composer-tuta-summary-password = Защищено паролем для получателей вне Tuta

composer-server-files-title = Вложить из файлов сервера

composer-server-files-reading = Чтение файлов сервера…

composer-server-files-none = На сервере пока нет файлов.

composer-server-files-attach = Вложить { $name }

composer-set-expiry-date = Указать срок действия…

composer-change-expiry-date = Изменить срок действия…

composer-expiry-date = Срок действия

composer-expiry-date-2 = СРОК ДЕЙСТВИЯ

composer-set-expiry = Указать

composer-expires-on = Истекает: { $when }

composer-change-expiry = Изменить

composer-remove-expiry = Убрать
