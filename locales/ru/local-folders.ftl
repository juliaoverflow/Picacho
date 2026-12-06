# Picacho по-русски (перевод locales/en; там же комментарии к каждому
# сообщению).

local-folders-enter-a-name = Введите название папки.

local-folders-name-too-long = Название папки может быть не длиннее { $max } байт.

local-folders-name-characters = Название папки не может содержать / \ : * ? " < > | и управляющие символы.

local-folders-name-dots = Название папки не может начинаться или заканчиваться точкой.

local-folders-name-reserved = «{ $name }» — имя, которое компьютер оставляет для себя; выберите другое.

local-folders-too-deep = Вложенность папок не может превышать { $max } уровней.

local-folders-folder-exists = Папка «{ $name }» здесь уже есть.

local-folders-folder-missing = Локальной папки { $path } больше нет.

local-folders-cant-move-into-itself = Папку нельзя переместить в саму себя или в одну из её вложенных папок.

local-folders-already-there = Эти сообщения уже в этой папке.

local-folders-cant-remove-from-mailbox = Почту из этого ящика можно архивировать, но нельзя удалить с сервера: её сообщения хранятся в других папках.

local-folders-message-missing = Этого сообщения больше нет в его локальной папке.

local-folders-message-too-large = Это сообщение слишком велико, чтобы его открыть.

local-folders-couldnt-write = Не удалось записать в { $path }.

local-folders-couldnt-delete = Не удалось удалить { $path }.

local-folders-location-unavailable = Расположение локальных папок, { $path }, недоступно. Подключите его диск или выберите другое расположение.

local-folders-location-not-absolute = Выберите папку, указав её полный путь.

local-folders-location-not-a-folder = Это не папка.

local-folders-location-overlaps = Локальные папки нельзя хранить там: выберите папку вне данных Picacho, и не целый диск.

local-folders-location-not-empty = Выберите пустую папку или такую, в которой только папки Maildir: локальные папки считают почтой всё, что в ней лежит.

local-folders-title = Локальные папки

local-folders-more = Ещё

local-folders-search = Поиск по отправителям, получателям и темам

local-folders-folder-name = Название папки

local-folders-new-folder = Новая локальная папка…

local-folders-new-folder-inside = Новая вложенная папка…

local-folders-move-folder = Переместить папку в…

local-folders-to-the-top = На верхний уровень

local-folders-show-in-files = Показать в файловом менеджере

local-folders-change-location = Изменить расположение…

local-folders-default-location = Хранить в папке данных Picacho

local-folders-choose = Выбрать

local-folders-location-set = Локальные папки теперь хранятся в { $path }.

local-folders-none = Локальных папок пока нет. Создайте одну, чтобы хранить почту на этом устройстве отдельно от учётных записей.

local-folders-intro = Выберите папку. Почта, хранящаяся здесь, не принадлежит ни одной учётной записи: архивируйте сюда почтовый ящик из его меню или копируйте сюда сообщения из них.

local-folders-all-folders = Все папки

local-folders-folder-actions = Действия с папкой

local-folders-message-actions = Действия с сообщением

local-folders-close-preview = Закрыть просмотр

local-folders-count = { $count ->
        [one] { $shown } сообщение
        [few] { $shown } сообщения
        [many] { $shown } сообщений
       *[other] { $shown } сообщения
    }

local-folders-picked = Выбрано: { $shown }

local-folders-none-match = Подходящих сообщений нет.

local-folders-folder-empty = Эта папка пуста.

local-folders-unknown-sender = Неизвестный отправитель

local-folders-from = От

local-folders-to = Кому

local-folders-cc = Копия

local-folders-date = Дата

local-folders-move = Переместить в…

local-folders-restore = Переместить в учётную запись…

local-folders-stop = Остановить

local-folders-stopped = остановлено до завершения остального

local-folders-busy = Подождите, пока это закончится: { $job }

local-folders-save-file = Сохранить как файл…

local-folders-saved-file = Сохранено: { $path }

local-folders-copy-to-local = { $count ->
        [one] Копировать в локальную папку…
       *[other] Копировать в локальную папку…
    }

local-folders-move-to-local = { $count ->
        [one] Переместить в локальную папку…
       *[other] Переместить в локальную папку…
    }

local-folders-move-to-folder = { $count ->
        [1] Переместить в папку…
       *[other] Переместить выбранные в папку…
    }

local-folders-copy-to-folder = { $count ->
        [1] Копировать в папку…
       *[other] Копировать выбранные в папку…
    }

local-folders-copy-to-account = { $count ->
        [1] Копировать в учётную запись…
       *[other] Копировать выбранные в учётную запись…
    }

local-folders-move-to-account = { $count ->
        [1] Переместить в учётную запись…
       *[other] Переместить выбранные в учётную запись…
    }

local-folders-archive-mailbox = Архивировать в локальные папки…

local-folders-new-named = Новая папка { $folder }

local-folders-new-folder-title = Новая локальная папка

local-folders-rename-title = Переименовать локальную папку

local-folders-create = Создать

local-folders-new-at-top = Папка на верхнем уровне локальных папок.

local-folders-new-inside = Папка внутри { $folder }.

local-folders-new-for-messages = { $count ->
        [1] Папка для этого сообщения на верхнем уровне локальных папок.
        [one] Папка для { $shown } сообщения на верхнем уровне локальных папок.
        [few] Папка для { $shown } сообщений на верхнем уровне локальных папок.
        [many] Папка для { $shown } сообщений на верхнем уровне локальных папок.
       *[other] Папка для { $shown } сообщения на верхнем уровне локальных папок.
    }

local-folders-rename-caption = Новое название для { $folder }.

local-folders-delete-folder-body = { $count ->
        [one] { $folder }, её { $shown } сообщение и вложенные папки будут навсегда удалены с этого устройства.
        [few] { $folder }, её { $shown } сообщения и вложенные папки будут навсегда удалены с этого устройства.
        [many] { $folder }, её { $shown } сообщений и вложенные папки будут навсегда удалены с этого устройства.
       *[other] { $folder }, её { $shown } сообщения и вложенные папки будут навсегда удалены с этого устройства.
    }

local-folders-delete-body = { $count ->
        [1] Это сообщение будет навсегда удалено с этого устройства. Нигде больше оно не хранится, если вы его не копировали.
       *[other] Сообщений, которые будут навсегда удалены с этого устройства: { $shown }. Нигде больше они не хранятся, если вы их не копировали.
    }

local-folders-move-title = Переместить в локальную папку

local-folders-move-body = { $count ->
        [1] Это сообщение сохраняется в { $folder } на этом устройстве, а затем удаляется с его сервера (в Gmail перемещается в корзину).
       *[other] Сообщений: { $shown }. Они сохраняются в { $folder } на этом устройстве, а затем удаляются с их серверов (в Gmail перемещаются в корзину).
    }

local-folders-move-confirm = Переместить

local-folders-archive-title = Архивировать в локальные папки

local-folders-archive-intro = Сохраняет { $mailbox } из { $account } на этом устройстве, каждое сообщение точно в том виде, в каком оно было доставлено, в локальной папке, не принадлежащей ни одной учётной записи.

local-folders-into = Куда

local-folders-which = Сообщения

local-folders-all-mail = Все

local-folders-older-than = { $days ->
        [30] Старше месяца
        [90] Старше 3 месяцев
        [365] Старше года
        [730] Старше 2 лет
       *[other] Старше { $days } дн.
    }

local-folders-remove-from-server = Удалить с сервера

local-folders-remove-caption = Каждое сообщение удаляется с сервера после сохранения здесь (в Gmail перемещается в корзину). Сообщения, уже находящиеся в папке, считаются сохранёнными.

local-folders-archive-whole = Сначала запрашивается список всего почтового ящика на сервере, поэтому архивируется и почта, ещё не загруженная на это устройство.

local-folders-archive = Архивировать

local-folders-archive-and-remove = Архивировать и удалить

local-folders-copying = { $count ->
        [one] Копирование { $shown } сообщения в { $place }…
        [few] Копирование { $shown } сообщений в { $place }…
        [many] Копирование { $shown } сообщений в { $place }…
       *[other] Копирование { $shown } сообщения в { $place }…
    }

local-folders-moving = { $count ->
        [one] Перемещение { $shown } сообщения в { $place }…
        [few] Перемещение { $shown } сообщений в { $place }…
        [many] Перемещение { $shown } сообщений в { $place }…
       *[other] Перемещение { $shown } сообщения в { $place }…
    }

local-folders-archiving = Архивация в { $place }…

local-folders-archiving-removing = Архивация в { $place } и удаление с сервера…

local-folders-importing = Импорт в { $place }…

local-folders-restoring = { $count ->
        [one] Перемещение { $shown } сообщения в { $place }…
        [few] Перемещение { $shown } сообщений в { $place }…
        [many] Перемещение { $shown } сообщений в { $place }…
       *[other] Перемещение { $shown } сообщения в { $place }…
    }

local-folders-copied-to = Скопировано сообщений в { $place }: { $shown }

local-folders-moved-to = Перемещено сообщений в { $place }: { $shown }

local-folders-restored-to = Добавлено сообщений в { $place }: { $shown }

local-folders-imported-into = Импортировано сообщений в { $place }: { $shown }

local-folders-exported = Экспортировано сообщений: { $shown }

local-folders-already-kept = Уже были на месте: { $shown }

local-folders-deleted = Удалено сообщений: { $shown }

local-folders-deleted-folder = Удалена папка { $folder } и сообщений: { $shown }

local-folders-key-missing = Ключа локальных папок нет в связке ключей этого компьютера, поэтому их зашифрованные сообщения нельзя открыть.

local-folders-key-not-saved = Не удалось сохранить ключ локальных папок в связке ключей, поэтому ничего не было зашифровано.

local-folders-other-key = Это сообщение было зашифровано на другом компьютере или в другом профиле ключом, которого здесь нет.

local-folders-converting = Перевод локальных папок на шифрование базы данных…

local-folders-converted = Локальные папки теперь следуют шифрованию базы данных.

local-folders-trash-stays = Корзину локальных папок нельзя переименовать, переместить или удалить; очистите её.

local-folders-empty-trash-body = Всё в корзине локальных папок будет навсегда удалено с этого устройства.

local-folders-emptied = Корзина очищена: удалено сообщений: { $shown }

local-folders-to-trash-menu = { $count ->
        [1] Переместить в корзину
       *[other] Переместить выбранные в корзину
    }

local-folders-to-trash = Перемещено сообщений в корзину: { $shown }

local-folders-folder-to-trash-menu = Переместить папку в корзину

local-folders-delete-folder-for-good = Удалить папку навсегда…

local-folders-folder-to-trash = Папка { $folder } и сообщений в ней перемещено в корзину: { $shown }

local-folders-unlisted = Сообщений на сервере, которые не удалось перечислить и которые остались там: { $shown }

local-folders-offline = не удалось связаться с сервером, поэтому архивирована только почта на этом устройстве

local-folders-show-html = Показать форматирование

local-folders-plain-text = Простой текст

local-folders-load-remote = Загрузить внешнее содержимое

local-folders-save-attachment = Сохранить { $name }

local-folders-synced = Синхронизируется другим приложением (mbsync, offlineimap)

local-folders-synced-on = Файлы локальных папок остаются обычными для приложения, которое их синхронизирует, а его изменения появляются здесь сразу.

local-folders-synced-off = Файлы локальных папок снова шифруются, пока шифруются данные Picacho.

local-folders-synced-needs-location = Другое приложение может синхронизировать только выбранное вами расположение.

local-folders-layout-nested = Папки внутри папок («Verbatim» в mbsync)

local-folders-layout-maildir-plus = Maildir++: «Входящие» наверху, .Папка.Вложенная

local-folders-layout-flat = Плоско: Папка.Вложенная (offlineimap)

local-folders-name-dots-flat = В именах папок здесь нельзя использовать точку: в этом расположении папки разделяются точками.

local-folders-inbox-is-the-root = В расположении Maildir++ «Входящие» — это само расположение: внутри нет папок, и никакая другая папка не может называться INBOX.

local-folders-synced-zero-access = Собственное шифрование этого сообщения нельзя хранить в папке, которую синхронизирует другое приложение: оно попало бы на сервер этого приложения в читаемом виде.
