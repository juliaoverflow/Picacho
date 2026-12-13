# Picacho по-русски (перевод locales/en; там же комментарии к каждому
# сообщению).

organize-mark-read = Пометить прочитанным

organize-star = Пометить звёздочкой

organize-archive = В архив

organize-spam = В спам

organize-trash = В корзину

organize-move-to-folder = Переместить в папку

organize-label = Метка

organize-text-to-look-for-as-newsletter = Искомый текст, например newsletter@shop.example

organize-folder-or-label-name = Название папки или метки

organize-copy-to-folder = Копировать в папку

organize-forward = Переслать

organize-redirect = Перенаправить

organize-reply-with-template = Ответить шаблоном

organize-delete-permanently = Удалить навсегда

organize-play-sound = Воспроизвести звук

organize-run-command = Выполнить команду

organize-addresses-to-send-to = Адреса, например ana@example.com, team@example.com

organize-command-to-run = Команда, например notify-send "New invoice"

organize-command-not-allowed-here = Её команда не выполняется на этом компьютере, пока вы не разрешите

organize-allow-command = Разрешить команду

organize-when-mail-arrives = Когда приходит почта

organize-after-sending = После отправки

organize-no-templates-yet = Сначала напишите шаблон в «Настройки → Создание писем», затем выберите его здесь.

organize-forward-caption = Отправляется из учётной записи как пересылка, с текстом и вложениями. Зашифрованная почта остаётся зашифрованной или не пересылается.

organize-redirect-caption = Отправляется без изменений, как будто доставлена им. Если учётная запись отправляет через API провайдера (Gmail, Outlook, Exchange, Proton, JMAP), письмо пересылается вложением.

organize-reply-caption = Каждый отправитель получает его не чаще раза в неделю. Списки рассылки, автоматическая почта и адреса no-reply его никогда не получают.

organize-delete-caption = Удаляется навсегда, а не перемещается в корзину. Gmail удаляет только из корзины, поэтому там письмо попадает в корзину.

organize-command-caption = Выполняется без оболочки. Исходник сообщения подаётся на вход, а PICACHO_FROM, PICACHO_TO, PICACHO_SUBJECT, PICACHO_MESSAGE_ID, PICACHO_DATE, PICACHO_ACCOUNT и PICACHO_DIRECTION передаются в окружении. Через минуту она останавливается.

organize-copy-caption = Копия помещается в папку; сообщение остаётся там, где было.

organize-address-or-domain-to-block = Адрес или @домен для блокировки

organize-already-in-all-mail = Уже во «Всей почте»

organize-started-in-drafts = { $n ->
        [one] В черновиках начат { $n } черновик
        [few] В черновиках начато { $n } черновика
        [many] В черновиках начато { $n } черновиков
       *[other] В черновиках начато { $n } черновика
    }

organize-moving-to = { $n ->
        [one] Перемещение { $n } сообщения в { $name }…
        [few] Перемещение { $n } сообщений в { $name }…
        [many] Перемещение { $n } сообщений в { $name }…
       *[other] Перемещение { $n } сообщения в { $name }…
    }

organize-unpin = Открепить

organize-pin-to-top = Закрепить сверху

organize-unmute-conversation = Включить звук цепочки

organize-mute-conversation = Отключить звук цепочки

organize-watch-conversation = Следить за цепочкой

organize-stop-watching-conversation = Перестать следить за цепочкой

organize-watched-conversation = Цепочка под наблюдением

organize-print = Печать…

organize-unblock = Разблокировать { $from }

organize-block = Заблокировать { $from }

organize-group-by-conversation = Группировать по цепочкам

organize-comfortable-rows = Свободные строки

organize-compact-rows = Компактные строки

organize-reader-beside-list = Окно чтения рядом со списком

organize-reader-below-list = Окно чтения под списком

organize-conversation-unmuted = Звук цепочки включён

organize-conversation-muted-new-messages-in-it = Звук цепочки отключён: новые сообщения в ней помечаются прочитанными и не сопровождаются уведомлениями

organize-conversation-watched-new-messages-in-it = Слежение за цепочкой: новые сообщения в ней выделяются и всегда сопровождаются уведомлениями

organize-stopped-watching-conversation = Слежение за цепочкой прекращено

organize-blocked-their-mail-goes-to-trash = { $from } заблокирован: его почта попадает в корзину

organize-unblocked = { $from } разблокирован

organize-type-an-address-or-and-a = Введите адрес или @ и домен

organize-saved-its-in-the-sidebar-under = Сохранено: оно на боковой панели в разделе «Сохранённые поиски»

organize-type-the-folder-or-labels-name = Введите название папки или метки

organize-a-rule-couldnt-be-applied = Не удалось применить правило: { $e }

organize-add-a-rule-or-block-a = Сначала добавьте правило или заблокируйте отправителя

organize-no-mail-in-your-inboxes-matches = Ни одно письмо во входящих не подходит под правила

organize-rules-applied-to-1-message = Правила применены к 1 сообщению

organize-rules-applied-to-messages = { $count ->
        [one] Правила применены к { $shown } сообщению
        [few] Правила применены к { $shown } сообщениям
        [many] Правила применены к { $shown } сообщениям
       *[other] Правила применены к { $shown } сообщения
    }

organize-rules-couldnt-be-applied-everywhere = Не удалось применить правила везде: { $e }

organize-searching-message-text = Поиск по тексту сообщений…

organize-asking-the-server-about-mail-not = Запрос к серверу о ещё не загруженной почте…

organize-save-search = Сохранить поиск

organize-search-all-mail-on-this-computer = Искать по всей почте на этом устройстве

organize-search-in-folder = Искать в { $folder }

organize-back-to-where-you-were = @Назад туда, где вы были

organize-results-on-this-computer = Результаты на этом устройстве

organize-no-messages-found-in-every-accounts = Сообщений не найдено в почте всех учётных записей

organize-1-message-from-every-accounts-mail = 1 сообщение из почты всех учётных записей

organize-messages-from-every-accounts-mail = { $count ->
        [one] { $shown } сообщение из почты всех учётных записей
        [few] { $shown } сообщения из почты всех учётных записей
        [many] { $shown } сообщений из почты всех учётных записей
       *[other] { $shown } сообщения из почты всех учётных записей
    }

organize-saved-searches = СОХРАНЁННЫЕ ПОИСКИ

organize-open = Открыть

organize-remove-saved-search = Удалить сохранённый поиск

organize-comfortable = Свободно

organize-compact = Компактно

organize-beside-the-list = Рядом со списком

organize-below-the-list = Под списком

organize-layout = Раскладка

organize-rows = Строки

organize-reader = Окно чтения

organize-group-by-conversation-2 = Группировать по цепочкам

organize-saved-searches-2 = Сохранённые поиски

organize-search-then-choose-save-search-beside = Выполните поиск, затем выберите «Сохранить поиск» рядом с полем поиска.

organize-blocked-senders = Заблокированные отправители

organize-unblock-2 = Разблокировать

organize-block-2 = Заблокировать

organize-rules = Правила

organize-remove-rule = @Удалить правило

organize-when = Когда

organize-applying = Применение…

organize-apply-rules-now = Применить правила сейчас

organize-add-rule = Добавить правило

organize-dont-notify = Не уведомлять

organize-header-name = Заголовок, например X-Mailer

organize-then-stop = Последующие правила не применяются к тому, что оно находит

organize-being-changed-below = Изменяется ниже

organize-move-up = @Выше

organize-edit-rule = Изменить

organize-remove-part = Удалить «{ $part }»

organize-attachment-condition = Почта с вложениями (включите «Не совпадает» для почты без них)

organize-new-rule = Новое правило

organize-change-rule = Изменить правило

organize-all-conditions = Все условия

organize-any-condition = Любое условие

organize-doesnt-match = Не совпадает

organize-add-condition = Добавить условие

organize-then = затем

organize-add-action = Добавить действие

organize-stop-other-rules = Остановиться после этого правила

organize-stop-other-rules-caption = Последующие правила не применяются к почте, которая подходит под это

organize-cancel = Отмена

organize-save-rule = Сохранить правило

organize-favorites = ИЗБРАННОЕ

organize-favorites-label = Избранные папки

organize-add-to-favorites = Добавить в избранное

organize-remove-from-favorites = Убрать из избранного

organize-too-many-favorites = Можно хранить до { $n } избранных папок.

organize-sidebar-move-up = Выше

organize-sidebar-move-down = Ниже

organize-new-virtual-folder = Новая виртуальная папка…

organize-new-virtual-folder-with-this = Новая виртуальная папка с этой папкой…

organize-new-virtual-folder-title = Новая виртуальная папка

organize-edit-virtual-folder = Изменить виртуальную папку

organize-edit-saved-search = Изменить…

organize-virtual-folder-name = Название (необязательно)

organize-virtual-folder-name-label = Название

organize-virtual-folder-query = Оставьте пустым, чтобы показывать всё из папок

organize-virtual-folder-query-label = Поиск

organize-virtual-folder-query-caption = Что показывать из выбранных папок, в виде запроса в поле поиска: is:unread, from:ana, has:attachment…

organize-virtual-folder-folders = Папки

organize-virtual-folder-folders-caption = Выберите папки, в которых искать. Они могут принадлежать разным учётным записям.

organize-virtual-folder-folders-chosen = { $n ->
        [one] Выбрана { $n } папка
        [few] Выбрано { $n } папки
        [many] Выбрано { $n } папок
       *[other] Выбрано { $n } папки
    }

organize-virtual-folder-save = Сохранить виртуальную папку

organize-virtual-folder-choose-folders = Выберите хотя бы одну папку, в которой будет искать виртуальная папка.

organize-virtual-folder-too-many-folders = Виртуальная папка может искать не более чем в { $n } папках.

organize-virtual-folder-folders-gone = Папок, в которых искала эта виртуальная папка, больше нет.

organize-too-many-saved-searches = Сохранённых поисков слишком много. Удалите один, чтобы сохранить другой.

organize-virtual-folder-and-more = { $names } и ещё { $n }

organize-virtual-folder-tip = { $query }, в { $folders }

organize-virtual-folder-tip-all = Всё в { $folders }

organize-virtual-folder-in = В { $folders }

organize-virtual-folder-everything = Всё

organize-saved-search-everywhere = В почте всех учётных записей

organize-saved-search-found-nothing = Сообщений не найдено

organize-saved-search-found = { $count ->
        [one] { $shown } сообщение
        [few] { $shown } сообщения
        [many] { $shown } сообщений
       *[other] { $shown } сообщения
    }

organize-favorites-2 = Избранные папки

organize-favorites-empty = Выберите «Добавить в избранное» в меню папки, чтобы она всегда была вверху боковой панели.

organize-favorite-not-here = Не показана: её учётной записи или папки здесь нет либо она не в этой рабочей области

organize-favorite-move-down = @Ниже

organize-includes-mail-similar-in-meaning = Включая почту, похожую по смыслу

organize-run-extension = Отправить расширению

organize-no-extensions-yet = На этом компьютере ещё не установлено ни одного расширения: см. «Расширения» ниже.

organize-extension-caption = Расширение получает отправителя, получателей, тему и дату сообщения, а также то, что ему позволяет читать его extension.json. Его ответ может только пометить, отметить звёздочкой, добавить метку или заметку, как разрешает его extension.json.

organize-extension-not-installed-here = Его расширение не установлено на этом компьютере

organize-extension-not-allowed-here = Его расширение не запускается на этом компьютере, пока вы не разрешите
organize-run-plugin = Отправить плагину
organize-no-plugin-rules = Ни один разрешённый плагин пока ничего не предлагает для правил: см. Настройки → Плагины.
organize-plugin-caption = Плагин получает отправителя, получателей, тему и дату письма и то, что ему разрешено читать в Настройки → Плагины. Его ответ может только отмечать, помечать звёздочкой, добавлять ярлык или заметку — как вы разрешили.
organize-plugin-not-installed-here = Его плагин не установлен на этом устройстве
organize-plugin-not-allowed-here = Его плагин не разрешён на этом устройстве: см. Настройки → Плагины

organize-extensions-title = Расширения

# $path: the folder extensions are installed in
organize-extensions-none = Расширений пока нет. Расширение — это папка в { $path } с файлом extension.json, где названы его программа и то, что она может читать и делать: приложение для заметок, трекер задач или CRM смогут получать сообщения от правил и из меню сообщения в виде типизированного JSON.

# $path: the folder extensions are installed in
organize-extensions-intro = Расширения — это папки в { $path }. Каждое запускается только после разрешения здесь и спрашивает снова, если его extension.json меняет то, что оно запускает или может делать.

organize-extensions-confined = На этом компьютере расширение пишет только в свою папку и в те, что названы в его extension.json, и использует сеть, только если в его extension.json указано "network": true.

organize-extensions-confined-files = На этом компьютере расширение пишет только в свою папку и в те, что названы в его extension.json; эта система не может запретить ему доступ к сети.

organize-extensions-not-confined = Эта система не может ограничить расширение его папками или запретить ему сеть: оно работает с вашими правами, как любая установленная вами программа.

organize-extensions-uses-network = Использует сеть.

# $places: folders, as a list
organize-extensions-writes-to = Пишет в: { $places }.

organize-extensions-show-folder = Показать папку

organize-extensions-not-allowed = Не разрешено на этом компьютере: правила и меню его не запускают.

organize-extensions-reads-envelope = отправителя, получателей, тему и дату

organize-extensions-reads-text = текст сообщения

organize-extensions-reads-source = всё сообщение

organize-extensions-writes-mark = помечать прочитанным или непрочитанным

organize-extensions-writes-star = отмечать звёздочкой

organize-extensions-writes-label = добавлять метки

organize-extensions-writes-note = дописывать в заметку

# $reads: what it gets, as a list; $writes: what it may do, as a list
organize-extensions-permissions = Получает: { $reads }. Может: { $writes }.

organize-extensions-permissions-read-only = Получает: { $reads }. Ничего не меняет.

# $name: the extension's name
organize-extensions-send-to = Отправить в { $name }

organize-extensions-sending = Отправка в { $name }…

# $log: what the extension said it did
organize-extensions-answered = { $name }: { $log }

# $count: how many messages
organize-extensions-sent = { $count ->
    [one] Отправлено в { $name }.
    [few] Отправлено { $count } сообщения в { $name }.
    [many] Отправлено { $count } сообщений в { $name }.
   *[other] Отправлено { $count } сообщения в { $name }.
}

organize-extensions-refused = { $count ->
    [one] Оно запросило одно недозволенное действие, которое было пропущено.
    [few] Оно запросило { $count } недозволенных действия, которые были пропущены.
    [many] Оно запросило { $count } недозволенных действий, которые были пропущены.
   *[other] Оно запросило { $count } недозволенного действия, которые были пропущены.
}

# A conversation's row in the message list, shown as a tree of its replies
organize-open-conversation = Развернуть переписку

organize-close-conversation = Свернуть переписку
