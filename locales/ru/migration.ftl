# Picacho по-русски (перевод locales/en; там же комментарии к каждому
# сообщению).

manage-backup-exported = Резервная копия: учётных записей — { $accounts }, настроек — { $settings }.

manage-backup-imported = Восстановлено: учётных записей — { $accounts }, настроек — { $settings }.

manage-backup-with-credentials = Вместе с ними сохранено паролей и ключей: { $count }.

manage-backup-accounts-kept = Уже были здесь и оставлены как есть: учётных записей — { $count }.

manage-backup-damaged = Эта резервная копия повреждена или неполна.

manage-backup-unsealed-credentials = В этой резервной копии есть пароли и ключи без защиты парольной фразой, а Picacho такие никогда не записывает; она не прочитана.

manage-backup-credentials-need-passphrase = Резервной копии с паролями нужна парольная фраза.

manage-backup-passphrase-too-short = Парольная фраза должна содержать не менее { $min } символов.

manage-backup-couldnt-seal = Не удалось зашифровать резервную копию.

manage-backup-too-large = Этот файл слишком велик для резервной копии Picacho.

manage-backup-not-one = Это не резервная копия Picacho.

manage-backup-newer-version = Эта резервная копия создана более новой версией Picacho ({ $version }). Обновите Picacho, чтобы её восстановить.

manage-backup-needs-passphrase = Эта резервная копия зашифрована. Введите её парольную фразу.

manage-backup-wrong-passphrase = Эта парольная фраза не открывает резервную копию.

manage-importers-files = Файлы почты

manage-importers-ost-unsupported = Автономные файлы Outlook (.ost) прочитать нельзя. Экспортируйте почту в файл PST из Outlook (Файл › Открыть и экспортировать › Импорт и экспорт), затем импортируйте его.

manage-importers-nothing-found = В { $path } не найдено ни почты, ни учётных записей, ни адресных книг, ни календарей.

manage-importers-no-folder = Не удалось создать на сервере папку для импортированной почты.

manage-importers-imported-mail = Импортировано сообщений: { $count }, из почтовых ящиков: { $mailboxes }.

manage-importers-skipped = Пропущено сообщений: { $count }.

manage-importers-failed = Часть не удалось импортировать: { $error }

manage-importers-in-local-folders = Они в локальных папках, в «{ $folder }».

manage-importers-already = Уже были на месте и не импортировались повторно: { $count }.

manage-importers-marked-deleted = Сохранено сообщений, помеченных в другом приложении как удалённые: { $count }.

manage-importers-personal-address-book = Личная адресная книга

manage-importers-collected-addresses = Собранные адреса

manage-importers-apple-full-disk-access = Папку Apple Mail прочитать не удалось. Чтобы импортировать из неё, разрешите Picacho полный доступ к диску в «Системные настройки › Конфиденциальность и безопасность», затем повторите поиск.

manage-importers-on-my-mac = На моём Mac

manage-importers-apple-account = Учётная запись { $n }

manage-importers-apple-contacts = Контакты

manage-importers-pst-unreadable = Этот файл не удалось прочитать как файл данных Outlook (PST): { $error }

manage-importers-pst-folder-gone = Этой папки больше нет в файле данных Outlook.

manage-importers-archive-unreadable = Этот архив не удалось прочитать: { $error }

manage-importers-archive-encrypted = Этот архив зашифрован паролем, а Picacho не умеет его открывать. Сначала распакуйте его с паролем, затем выберите созданную папку.

manage-importers-archive-entry-gone = Этого файла больше нет в архиве.

manage-importers-archive-entry-too-large = Файл в архиве слишком велик для импорта.

manage-importers-olm-unreadable = Этот файл не удалось прочитать как архив Outlook для Mac (.olm): { $error }

manage-importers-olm-on-my-computer = На моём компьютере

manage-importers-evolution-on-this-computer = На этом компьютере

manage-importers-evolution-personal = Личное

manage-importers-evolution-old-address-book = Адресные книги Evolution относятся к версии старше 3.8, чьи файлы прочитать нельзя. Экспортируйте их в виде файлов vCard из Evolution (Файл › Сохранить адресную книгу как vCard), затем импортируйте их в «Контактах».

manage-importers-kmail-local-folders = Локальные папки

manage-importers-kmail-akonadi = KMail хранит почту учётных записей IMAP в базе данных Akonadi, которую Picacho не читает: она вернётся с сервера после настройки учётной записи здесь.

manage-importers-takeout-gmail = Gmail

manage-importers-takeout-tasks = Задачи

manage-importers-takeout-unreadable = Этот почтовый ящик Google Takeout не удалось прочитать: { $error }

manage-importers-thunderbird-calendar = Календарь

manage-importers-thunderbird-calendar-old = Этот календарь Thunderbird относится к версии старше Thunderbird 3, чьи календари прочитать нельзя. Сначала откройте его в более новом Thunderbird или экспортируйте его в файл .ics и импортируйте в календарь.

manage-importers-thunderbird-keys-unreadable = Ключи OpenPGP Thunderbird не удалось прочитать.

manage-importers-thunderbird-primary-password = Ключи Thunderbird защищены его основным паролем. Введите его, затем импортируйте ключи снова.

manage-importers-imported-calendars = Импортировано событий: { $events }, задач: { $tasks }.

manage-importers-calendar-already = Уже были в календаре и оставлены как есть: { $count }.

manage-importers-calendar-left-out = Не удалось прочитать и пропущено элементов: { $count }.

manage-importers-calendar-failed = Календарь не принял элементов: { $count }.

manage-importers-imported-rules = Добавлено правил: { $count }.

manage-importers-rules-already = Уже были: { $count }.

manage-importers-rules-waiting = Относятся к ещё не настроенным учётным записям: { $count }. Настройте их, затем импортируйте фильтры снова.

manage-importers-rules-left-out = Фильтров, проверяющих или делающих то, что правила не умеют, и потому пропущенных: { $count }.

manage-settings-sync-no-account = Этой учётной записи больше нет в Picacho.

manage-settings-sync-account-cant = Настройки нельзя хранить на сервере { $email }: выберите учётную запись, которая не использует POP3.

manage-settings-sync-choose-account-first = Сначала выберите учётную запись, через которую синхронизируются настройки.

manage-settings-sync-needs-passphrase = Синхронизируемые настройки зашифрованы. Введите парольную фразу синхронизации, заданную на другом компьютере, чтобы синхронизировать их здесь.

manage-settings-sync-wrong-passphrase = Синхронизируемые настройки зашифрованы другой парольной фразой: возможно, её изменили на другом компьютере. Введите её здесь, чтобы продолжить синхронизацию.

manage-settings-sync-damaged = Синхронизируемые настройки на сервере не удалось расшифровать: их изменили там. Ничего не взято и не перезаписано.

manage-settings-sync-passphrase-too-short = Парольная фраза синхронизации должна содержать не менее { $min } символов.

manage-settings-sync-passphrase-too-long = Эта парольная фраза синхронизации слишком длинная.

manage-settings-sync-couldnt-seal = Не удалось зашифровать синхронизируемые настройки.

manage-shared-list-too-long = То, что Picacho хранит на сервере, слишком длинно для чтения.

manage-shared-list-unreadable = То, что Picacho хранит на сервере, не удалось прочитать; возможно, оно создано более новой версией Picacho.

manage-shared-remove-old-notes = удалить заметки, которые больше не нужны

manage-maildir-bad-reference = Сохранённое сообщение указывает на файл вне папки Maildir Picacho.

manage-maildir-file-missing = Файл сообщения { $path } отсутствует.

manage-maildir-couldnt-write = Не удалось записать файл сообщения в { $path }.

manage-maildir-not-while-encrypted = Хранилище Maildir держит сообщения в виде читаемых файлов, поэтому оно недоступно, пока база данных зашифрована.

migration-profiles = Профили

migration-profiles-caption = Каждый профиль хранит собственные учётные записи, настройки и почту на этом устройстве и открывается как отдельный Picacho. Picacho можно также запустить с именем профиля: picacho --profile Work.

migration-profile-name = Название профиля

migration-profile-made = Профиль «{ $name }» создан.

migration-profile-opening = Открытие «{ $name }»…

migration-profile-is-this-one = Это профиль, открытый сейчас. Откройте другой профиль, чтобы удалить этот.

migration-this-profile = { $name } (текущий)

migration-open = Открыть

migration-save-name = Сохранить название

migration-add-existing = Добавить папку…

migration-cancel = Отмена

migration-ask-caption = Показывает менеджер профилей перед открытием Picacho. Запуск Picacho с -P показывает его один раз.

migration-backup = Резервная копия

migration-backup-caption = Резервная копия хранит ваши настройки, правила, подписи, контакты и календари, хранящиеся здесь, и ваши учётные записи, чтобы другой компьютер или профиль мог начать с того же места. Почты в ней нет: она вернётся с ваших серверов.

migration-passphrase = Парольная фраза

migration-passphrase-caption = Шифрует резервную копию. Нужна для её восстановления, поэтому храните её надёжно.

migration-include-credentials = Включить пароли и ключи

migration-include-credentials-caption = Пароли и входы ваших учётных записей, ключи OpenPGP и S/MIME и пароли календарей и адресных книг, чтобы нигде не пришлось входить заново. Требуется парольная фраза.

migration-export = Создать копию…

migration-restore = Восстановить…

migration-restore-from = Восстановить { $name }

migration-restore-caption = Уже существующие здесь учётные записи остаются как есть; настройки из копии заменяют текущие.

migration-restore-settings = Настройки, правила и списки

migration-restore-accounts = Учётные записи

migration-restore-credentials = Пароли и ключи

migration-restore-now = Восстановить

migration-working = Выполняется…

migration-other-apps = Импорт из другого приложения

migration-other-apps-caption = Переносит учётные записи, почту, хранящуюся на этом компьютере, адресные книги, календари и задачи из Thunderbird, Apple Mail, Outlook (файлы PST), Outlook для Mac (архивы .olm), Evolution и KMail, почту, контакты, календари и задачи из загрузки Google Takeout, а также фильтры Thunderbird, Evolution и KMail и ключи OpenPGP Thunderbird. В другом приложении ничего не меняется.

migration-scan = Найти почтовые приложения

migration-looking = Поиск…

migration-choose = Выбрать папку или файл…

migration-nothing-found = Профили Thunderbird, Apple Mail, Outlook, Evolution или KMail не найдены. Вместо этого выберите папку профиля, файл PST или .olm, загрузку Google Takeout или файлы почты для импорта.

migration-set-up = Настроить…

migration-account-added = Добавлено

migration-mailboxes = Почтовые ящики, хранящиеся на этом компьютере

migration-mailboxes-caption = Каждый попадает в папку с тем же названием на сервере (входящие, отправленные, корзина и подобные — в свои), остальные — внутрь «Imported».

migration-mailboxes-local-caption = Каждый попадает в папку с тем же названием внутри «Imported» в локальных папках, в том же дереве, что и в другом приложении.

migration-messages = { $count ->
        [one] { $count } сообщение
        [few] { $count } сообщения
        [many] { $count } сообщений
       *[other] { $count } сообщения
    }

migration-size = { $size } МБ

migration-toggle-all = Выбрать все или снять выбор

migration-into = Куда

migration-into-caption = Где хранится импортированная почта: на сервере учётной записи или в локальных папках на этом компьютере, не принадлежащих ни одной учётной записи.

migration-into-local-folders = Локальные папки

migration-import-mail = Импортировать почту

migration-importing = Импорт почтового ящика { $at } из { $total }…

migration-stop = Остановить

migration-choose-account = Выберите учётную запись или локальные папки, в которые импортировать почту.

migration-choose-mailboxes = Выберите хотя бы один почтовый ящик для импорта.

migration-contacts = { $count ->
        [one] { $count } контакт
        [few] { $count } контакта
        [many] { $count } контактов
       *[other] { $count } контакта
    }

migration-import-contacts = Импортировать контакты

migration-contacts-imported = Импортировано контактов: { $count }.

migration-calendars = событий: { $events }, задач: { $tasks }

migration-where-new-ones-go = Куда попадают новые

migration-events-into = События в

migration-events-into-caption = Календарь, в который попадают события. Уже существующее там событие заменяется, поэтому повторный импорт ничего не добавляет дважды; приглашения никому не отправляются.

migration-tasks-into = Задачи в

migration-tasks-into-caption = Список задач, в который попадают задачи; выполненные попадают в «Завершённые».

migration-import-calendars = Импортировать календари

migration-importing-calendar = Импорт календаря { $at } из { $total }…

migration-rules = { $count ->
        [one] { $count } фильтр как правило
        [few] { $count } фильтра как правила
        [many] { $count } фильтров как правила
       *[other] { $count } фильтра как правила
    }

migration-import-rules = Импортировать фильтры

migration-keys = Ключи OpenPGP: ваших — { $own }, чужих — { $others }

migration-keys-caption = Ваши ключи и ключи тех, кому вы пишете. Ключи, принятые Thunderbird, считаются доверенными; остальные сохраняются как непроверенные.

migration-keys-caption-protected = Ваши ключи открываются парольной фразой, которую Thunderbird хранит для них. Если Thunderbird запрашивает основной пароль или у ключа своя парольная фраза, введите её здесь.

migration-key-password = Основной пароль или парольная фраза

migration-import-keys = Импортировать ключи

migration-keys-imported = Импортировано ваших ключей: { $own }, чужих: { $others }.

migration-keys-undecided = Ещё не принято в Thunderbird и сохранено как непроверенные: { $count }.

migration-keys-rejected = Отклонённых в Thunderbird и пропущенных ключей: { $count }.

migration-keys-need-primary-password = Ваших ключей, которым нужен основной пароль Thunderbird: { $count }. Введите его и импортируйте снова.

migration-keys-locked = Ваших ключей со своей парольной фразой: { $count }. Введите её и импортируйте снова (по одной фразе за раз, импортируя заново после каждой).

migration-keys-unreadable = Ключей, которые не удалось прочитать: { $count }.

migration-settings-sync = Синхронизация настроек

migration-sync-caption = Поддерживает одинаковые настройки Picacho на всех ваших компьютерах через одну из ваших учётных записей: они хранятся приватно на её сервере, где их читает только ваш Picacho.

migration-sync-through = Синхронизировать настройки через

migration-sync-through-caption = Выберите одну и ту же учётную запись на каждом компьютере.

migration-sync-off-choice = Выкл.

migration-sync-appearance = Оформление

migration-sync-appearance-caption = Светлая или тёмная тема, тема и акцент, анимация и контраст, панели инструментов и размер текста.

migration-sync-reading = Чтение и конфиденциальность

migration-sync-reading-caption = Язык, сортировка, очистка ссылок и предупреждения, логотипы отправителей, доверенные сайты, параметры чтения по умолчанию и параметры печати.

migration-sync-organizing = Правила и управление входящими

migration-sync-organizing-caption = Правила, заблокированные отправители, сохранённые поиски, VIP, «Новые отправители», категории входящих и «Поддерживать связь».

migration-sync-last = Последняя синхронизация: { $when }

migration-sync-not-yet = Ещё не синхронизировано

migration-sync-now = Синхронизировать сейчас

migration-sync-on = Синхронизация настроек включена.

migration-sync-off = Синхронизация настроек выключена.

migration-synced = Настройки синхронизированы.

migration-sync-encryption = Шифрование

migration-sync-encryption-off-caption = Задайте парольную фразу, чтобы шифровать синхронизируемые настройки на этом компьютере до их отправки на сервер. Тогда можно синхронизировать и рабочие области, правила очистки папок, то, чему научился локальный ИИ, и фильтр спама. Используйте одну и ту же парольную фразу на каждом компьютере: восстановить её нельзя.

migration-sync-encryption-on-caption = Синхронизируемые настройки шифруются вашей парольной фразой на этом компьютере: сервер хранит только то, что не может прочитать. Используйте одну и ту же парольную фразу на каждом компьютере.

migration-sync-passphrase = Парольная фраза синхронизации

migration-sync-encrypt = Зашифровать

migration-sync-change-passphrase = Изменить парольную фразу

migration-sync-turn-off-encryption = Выключить шифрование

migration-sync-encrypted = Синхронизация настроек зашифрована.

migration-sync-passphrase-changed = Парольная фраза синхронизации изменена. Введите новую на других компьютерах.

migration-sync-unencrypted = Синхронизация настроек на этом компьютере больше не зашифрована.

migration-sync-workspaces = Рабочие области

migration-sync-workspaces-caption = Рабочие области, их учётные записи (по адресу), календари, уведомления и расписания.

migration-sync-cleanup = Правила очистки

migration-sync-cleanup-caption = Правила очистки папок, очистка корзины и спама при закрытии и архивация по дате.

migration-sync-local-ai = Обучение локального ИИ

migration-sync-local-ai-caption = Как вы распределяли почту по категориям входящих и какие предложенные ответы вы выбирали или отклоняли.

migration-sync-junk = Фильтр спама

migration-sync-junk-caption = Настройки фильтра спама и почта, которую вы пометили как спам или не спам: каждый компьютер учится на своей копии.

migration-sync-notebooks = Блокноты

migration-sync-notebooks-caption = Блокноты на этом компьютере и их заметки, сначала новейшие, сколько поместится (2 МБ в сжатом виде). У блокнотов на серверах CalDAV есть свой сервер.

migration-sync-notebooks-left-out = { $count ->
        [one] Блокноты на этом компьютере и их заметки. { $count } более старая заметка не помещается (2 МБ в сжатом виде) и остаётся на этом компьютере.
        [few] Блокноты на этом компьютере и их заметки. { $count } более старые заметки не помещаются (2 МБ в сжатом виде) и остаются на этом компьютере.
        [many] Блокноты на этом компьютере и их заметки. { $count } более старых заметок не помещаются (2 МБ в сжатом виде) и остаются на этом компьютере.
       *[other] Блокноты на этом компьютере и их заметки. { $count } более старой заметки не помещаются (2 МБ в сжатом виде) и остаются на этом компьютере.
    }

migration-storage = Хранилище

migration-maildir = Хранить загруженную почту в файлах Maildir

migration-maildir-caption = Каждое сообщение хранится файлом в папке Maildir, который читают mutt, notmuch и средства резервного копирования, а не внутри базы данных Picacho. Поиск и списки Picacho работают так же.

migration-maildir-on = Загруженная почта теперь хранится в файлах Maildir.

migration-maildir-off = Загруженная почта теперь хранится в базе данных.

migration-maildir-moving-out = Перенос сообщений в файлы Maildir: { $count }…

migration-maildir-moving-in = Перенос сообщений обратно в базу данных: { $count }…

migration-maildir-kept = Сообщений, хранящихся как файлы Maildir: { $count }.

migration-maildir-in-database = Загруженная почта хранится в базе данных Picacho.

migration-show-folder = Показать папку

migration-restore-or-import = Восстановить резервную копию или импортировать из другого приложения

manage-archive-folder-name = Picacho Archive

manage-archive-calendar = Календарь

manage-archive-untitled-note = Заметка без названия

manage-archive-readme = Этот архив создан Picacho. Почта находится в «Mail», по одной папке на учётную запись, каждая почтовая папка — файл mbox (её подпапки лежат в папке с тем же названием рядом), которые могут импортировать Thunderbird, Apple Mail, mutt и Picacho. В «Local Folders» хранится почта, находившаяся на том компьютере, так же. Календари и задачи — файлы iCalendar (.ics), контакты — файлы vCard (.vcf), а заметки — файлы журнала iCalendar и файлы Markdown. «settings.picacho-backup» восстанавливает настройки и учётные записи в «Настройки → Резервное копирование и синхронизация». «manifest.json» говорит, что где находится.

manage-archive-made = Архивировано: сообщений — { $messages }, почтовых ящиков — { $mailboxes }, событий и задач — { $events }, контактов — { $contacts }, заметок — { $notes }.

manage-archive-left-out = Не удалось прочитать и пропущено сообщений: { $count }.

manage-archive-not-listed = Серверам не удалось перечислить сообщений: { $count }; их нет в архиве.

manage-archive-offline = Не удалось связаться с серверами учётных записей: { $count }; архивирована почта на этом компьютере.

manage-archive-not-sealed-archive = Это не зашифрованный архив Picacho.

manage-archive-damaged = Этот архив повреждён или неполон.

manage-archive-newer-version = Этот архив создан более новой версией Picacho ({ $version }). Обновите Picacho, чтобы открыть его.

manage-archive-needs-passphrase = Сначала введите парольную фразу архива в поле «Парольная фраза».

manage-archive-wrong-passphrase = Эта парольная фраза не открывает этот архив.

manage-backup-schedule-off = Выкл.

manage-backup-schedule-daily = Ежедневно

manage-backup-schedule-weekly = Еженедельно

manage-backup-schedule-settings = Настройки и учётные записи

manage-backup-schedule-everything = Всё

manage-backup-schedule-needs-passphrase = Резервные копии по расписанию шифруются: сначала сохраните для них парольную фразу.

manage-backup-schedule-choose-folder = Выберите папку для резервных копий.

manage-backup-schedule-folder-unwritable = В папку резервных копий нельзя записывать.

manage-backup-schedule-no-cloud = Облачное хранилище не настроено. Настройте его в «Настройки → Создание писем → Большие вложения».

manage-backup-schedule-cloud-unsupported = Это облачное хранилище нельзя использовать на этом устройстве.

migration-archive = Полный архив

migration-archive-caption = Всё в одном файле ZIP: почта всех ваших учётных записей во всех папках в их дереве, с вложениями, локальные папки, календари и задачи, контакты, заметки и настройки. Ещё не загруженная почта загружается для архива и отпускается после записи. С парольной фразой архив шифруется и открывается здесь обратно в файл ZIP.

migration-archive-export = Экспортировать архив…

migration-archive-open = Открыть зашифрованный архив…

migration-archive-opened = Архив открыт в файл ZIP.

migration-archiving = Архивация почтового ящика { $at } из { $total }…

migration-schedule = Резервные копии по расписанию

migration-schedule-caption = Picacho сам создаёт резервные копии, шифруя их сохранённой здесь парольной фразой, пока он открыт или работает в фоне, и хранит самые новые копии.

migration-schedule-how-often = Как часто

migration-schedule-what = Что

migration-schedule-settings-caption = Настройки, правила, подписи, контакты и календари, хранящиеся здесь, и учётные записи: небольшая и быстрая копия.

migration-schedule-everything-caption = Полный архив: вся почта, календари, контакты, заметки и настройки. Он может быть большим и занять время.

migration-schedule-where = Куда

migration-schedule-folder = Папка

migration-schedule-cloud = Облачное хранилище

migration-schedule-no-folder = Папка пока не выбрана.

migration-schedule-device-folder = В «Файлы › На iPhone › Picacho › Backups».

migration-schedule-choose-folder = Выбрать папку…

migration-schedule-cloud-caption = В папке «Backups» в { $place }.

migration-schedule-cloud-none = Сначала настройте облачное хранилище в «Настройки → Создание писем → Большие вложения».

migration-schedule-keep = Хранить

migration-schedule-keep-caption = Сколько резервных копий хранится; более старые удаляются.

migration-schedule-keep-all = Все

migration-schedule-credentials-caption = Пароли и входы ваших учётных записей и ваши ключи в каждой резервной копии.

migration-schedule-passphrase = Парольная фраза резервных копий

migration-schedule-passphrase-kept = Парольная фраза сохранена в связке ключей этого компьютера. Для восстановления резервной копии она нужна, поэтому сохраните её и в другом надёжном месте.

migration-schedule-passphrase-needed = Резервные копии по расписанию всегда шифруются. Сохраните парольную фразу, которой они шифруются; для восстановления она нужна.

migration-schedule-save-passphrase = Сохранить парольную фразу

migration-schedule-change-passphrase = Изменить парольную фразу

migration-schedule-forget-passphrase = Забыть парольную фразу

migration-schedule-passphrase-saved = Парольная фраза для резервных копий по расписанию сохранена.

migration-schedule-now = Создать копию сейчас

migration-schedule-making = Создание копии…

migration-schedule-never = Резервных копий пока нет.

migration-schedule-last = Последняя копия: { $when }, в { $place }.

migration-schedule-failed = Не удалось создать копию от { $when }: { $error }

migration-schedule-made = Копия создана как { $name }, в { $place }.

migration-schedule-already-running = Резервная копия уже создаётся.

migration-schedule-stopped = Создание резервной копии остановлено.
