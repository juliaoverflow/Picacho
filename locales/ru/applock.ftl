# Picacho по-русски (перевод locales/en; там же комментарии к каждому
# сообщению).

applock-picacho-is-locked = Picacho заблокирован

applock-unlock-in-the-mail-window = Разблокируйте его в окне почты

applock-passcode = Код доступа

applock-current-passcode = Текущий код доступа

applock-new-passcode = Новый код доступа

applock-new-passcode-again = Новый код доступа ещё раз

applock-turn-on-the-app-lock-in = Сначала включите блокировку приложения в «Настройки → Конфиденциальность»

applock-couldnt-save-the-app-locks-settings = Не удалось сохранить настройки блокировки приложения: { $e }

applock-that-isnt-the-passcode = Это не тот код доступа.

applock-unlock-your-mail = разблокировать вашу почту

applock-couldnt-save-the-setting = Не удалось сохранить настройку: { $e }

applock-the-two-new-passcodes-arent-the = Два новых кода доступа не совпадают.

applock-enter-the-current-passcode = Введите текущий код доступа.

applock-picacho-will-ask-for-its-passcode = Picacho будет запрашивать код доступа

applock-the-passcode-was-changed = Код доступа изменён

applock-the-app-lock-is-off = Блокировка приложения выключена

applock-encrypt-database = зашифровать базу данных

applock-the-local-database-is-encrypted = Локальная база данных зашифрована

applock-the-local-database-is-no-longer = Локальная база данных больше не зашифрована

applock-use-or-enter-your-passcode = Используйте: { $label }, или введите код доступа.

applock-enter-your-passcode = Введите код доступа.

applock-checking = Проверка…

applock-unlock = Разблокировать

applock-use = Использовать: { $title }

applock-your-passcode-or = ваш код доступа или { $label }

applock-your-passcode = ваш код доступа

applock-app-lock = Блокировка приложения

applock-lock-picacho = Заблокировать Picacho

applock-ask-for-when-picacho-opens-and = Запрашивать при открытии Picacho: { $unlocks }.

applock-unlock-with = Разблокировка: { $title }

applock-set-up-touch-id-face-id = Чтобы использовать биометрическую разблокировку здесь, настройте её в параметрах устройства.

applock-require-the-passcode = Требовать код доступа

applock-change-passcode = Изменить код доступа…

applock-lock-now = Заблокировать сейчас

applock-hide-mail-outside-picacho = Скрывать почту вне Picacho

applock-notifications-and-widgets-say-how-much = Показывать только количество новой почты.

applock-local-database = Локальная база данных

applock-encrypt-the-local-database = Шифровать локальную базу данных

applock-mail-drafts-contacts-calendars-and-settings = Почта, контакты и настройки на этом устройстве; ключ хранится в системной связке ключей.

applock-decrypting-the-local-database = Расшифровка локальной базы данных…

applock-encrypting-the-local-database = Шифрование локальной базы данных…

applock-encrypting-copies-the-whole-database-which = Это может занять минуту. Если системная связка ключей потеряет ключ, черновики и почта, хранящиеся только на этом устройстве, будут утрачены.

applock-encrypt = Зашифровать

applock-the-database-will-be-stored-without = База данных будет храниться в незашифрованном виде, а её ключ будет удалён из связки ключей.

applock-decrypt = Расшифровать

applock-cancel = Отмена

applock-choose-a-passcode-of-at-least = Выберите код доступа не короче 4 символов. Если вы его забудете, Picacho можно будет разблокировать только удалив его данные.

applock-turn-on = Включить

applock-enter-the-current-passcode-then-the = Введите текущий код доступа, а затем новый.

applock-change-passcode-2 = Изменить код доступа

applock-enter-the-passcode-to-turn-the = Введите код доступа, чтобы выключить блокировку приложения.

applock-turn-off = Выключить

applock-saving = Сохранение…

applock-minutes = { $minutes ->
        [one] { $minutes } минута
        [few] { $minutes } минуты
        [many] { $minutes } минут
       *[other] { $minutes } минуты
    }

applock-seconds = { $seconds } с

applock-too-many-wrong-passcodes-try-again = Слишком много неверных кодов доступа. Повторите попытку позже: { $wait }.

applock-that-isnt-the-current-passcode = Это не текущий код доступа.

applock-encrypting-stopped-part-way = Шифрование прервалось на середине.

applock-notifications-widgets = Уведомления и виджеты

applock-show-mail-in-spotlight = Показывать почту в Spotlight

applock-spotlight-caption = Находите сообщения по теме, людям и тексту в Spotlight. Выбранное сообщение откроется в Picacho. Спам и корзина не включаются.

applock-show-mail-in-windows-search = Показывать почту в поиске Windows

applock-windows-search-caption = Находите сообщения по теме, людям и тексту из меню «Пуск» и Проводника. Picacho хранит небольшую копию текста каждого сообщения для индексации в Windows; спам и корзина не включаются.

applock-show-mail-in-phone-search = Показывать почту в поиске на телефоне

applock-phone-search-caption = Находите сообщения по теме, людям и тексту через поиск на телефоне там, где он показывает данные приложений из AppSearch Android (Android 12 и новее). Выбранное сообщение откроется в Picacho. Android хранит копию текста каждого сообщения в своём индексе; спам и корзина не включаются, а когда место заканчивается, остаётся самая новая почта.

applock-system-search-not-while-hidden = Недоступно, пока почта скрыта вне Picacho или локальная база данных зашифрована.

applock-system-search-adding = { $count ->
        [one] Добавление { $count } сообщения…
        [few] Добавление { $count } сообщений…
        [many] Добавление { $count } сообщений…
       *[other] Добавление { $count } сообщения…
    }

applock-open-indexing-options = Открыть параметры индексирования

applock-show-mail-in-desktop-search = Показывать почту в поиске рабочего стола

applock-desktop-search-caption = Находите сообщения по теме, людям и тексту через поиск GNOME и KDE, пока Picacho запущен, в окне или в фоне. Выбранное сообщение откроется в Picacho. Ничего не копируется: Picacho отвечает по собственному индексу. Спам и корзина не включаются.

applock-show-mail-in-widgets-while-encrypted = Показывать почту в виджетах при шифровании

applock-show-mail-in-widgets-while-encrypted-caption = Виджеты читают файл, который хранится вне зашифрованной базы данных (и попадает в резервные копии). Если выключено, в них видно, сколько пришло писем, но не от кого и о чём.

applock-answer-desktop-search-while-encrypted = Отвечать на поиск рабочего стола при шифровании

applock-answer-desktop-search-while-encrypted-caption = Любая программа в вашем сеансе рабочего стола может обратиться к поиску Picacho. Если выключено, поиск рабочего стола не находит почту, пока база данных зашифрована.

applock-system-authentication-caption = Принимает то, что принимает вход в систему вашего компьютера, например пароль учётной записи.

applock-windows-hello-caption = Принимает ваше лицо, отпечаток пальца или PIN-код Windows Hello.

# src/display/applock_keys.rs: security keys in the app lock and for the database.

applock-keys-security-key-pin = PIN-код ключа безопасности

applock-keys-that-key-doesnt-unlock = Этот ключ безопасности не разблокирует Picacho.

applock-keys-security-key-n = Ключ безопасности { $n }

applock-keys-the-key-unlocks-picacho = Теперь ключ безопасности разблокирует Picacho

applock-keys-the-key-opens-the-database = Теперь ключ безопасности открывает локальную базу данных

applock-keys-the-keychain-keeps-the-key-again = Системная связка ключей снова хранит ключ базы данных

applock-keys-continue = Продолжить

applock-keys-use-security-key = Использовать ключ безопасности

applock-keys-remove = Удалить

applock-keys-unlock-with-a-security-key = Разблокировка ключом безопасности

applock-keys-unlock-caption = Подключите ключ безопасности FIDO2 (YubiKey, Nitrokey, SoloKey, Token2…) и коснитесь его, введя PIN-код, если он есть. Нужно расширение hmac-secret, которое есть у большинства ключей FIDO2.

applock-keys-require-a-security-key-to-open = Требовать ключ безопасности для открытия Picacho

applock-keys-database-off-caption = Хранит ключ базы данных только защищённым вашим ключом безопасности, а не в системной связке ключей: Picacho открывается, когда ключ подключён и вы коснулись его. До тех пор почта в фоне не проверяется. Настройте и запасной ключ: без них базу данных не прочитать.

applock-keys-database-on-caption = Ключ базы данных хранится только защищённым этими ключами. Picacho открывается, когда один из них подключён и вы коснулись его, а до тех пор почта в фоне не проверяется. Если удалить последний ключ, ключ базы данных вернётся в системную связку ключей.

applock-keys-add-security-key = Добавить ключ безопасности

applock-keys-add-another-key = Добавить ещё ключ

applock-keys-use-your-security-key-or = Используйте ключ безопасности или введите код доступа.

applock-required-by-organization = Ваша организация требует блокировку приложения, поэтому её нельзя выключить.

applock-encryption-required-by-organization = Ваша организация требует шифрования локальной базы данных, поэтому расшифровать её нельзя.

applock-policy-encrypting = Ваша организация требует шифрования локальной базы данных: идёт шифрование.

applock-policy-encryption-failed = Ваша организация требует шифрования локальной базы данных, но зашифровать её не удалось: { $e }. Picacho повторит попытку при следующем открытии.

applock-policy-choose-passcode = Выберите код доступа

applock-policy-choose-passcode-caption = Ваша организация требует код доступа не короче 4 символов для открытия Picacho.

applock-policy-lock-after-caption = { $minutes ->
        [0] Ваша организация требует код доступа сразу, как только вы уходите из Picacho.
        [one] Ваша организация разрешает не более { $minutes } минуты.
        [few] Ваша организация разрешает не более { $minutes } минут.
        [many] Ваша организация разрешает не более { $minutes } минут.
       *[other] Ваша организация разрешает не более { $minutes } минуты.
    }

applock-policy-title = Управляется вашей организацией

applock-policy-explained = Эти настройки задаёт политика вашей организации, и здесь их изменить нельзя:

applock-policy-read-from = Прочитано из: { $sources }.

applock-policy-sets-encryption = Локальная база данных зашифрована.

applock-policy-sets-lock = Блокировка приложения включена.

applock-policy-sets-lock-after = { $minutes ->
        [0] Picacho блокируется, как только вы из него уходите.
        [one] Picacho блокируется не позже чем через { $minutes } минуту после ухода.
        [few] Picacho блокируется не позже чем через { $minutes } минуты после ухода.
        [many] Picacho блокируется не позже чем через { $minutes } минут после ухода.
       *[other] Picacho блокируется не позже чем через { $minutes } минуты после ухода.
    }

applock-policy-sets-no-external-ai = Почта никогда не отправляется службам перевода или ИИ за пределами этого устройства.

applock-policy-sets-no-cloud = Большие вложения не передаются из облачного хранилища.

applock-policy-sets-cloud-only = Большие вложения передаются только из: { $storages }.

applock-policy-sets-proxy-locked = Подключения идут так, как задано политикой («Настройки → Сеть»).

applock-policy-sets-proxy-default = Подключения идут так, как предложено политикой, пока вы не выберете другой способ («Настройки → Сеть»).

applock-policy-sets-authorities = { $count ->
        [one] { $count } центр сертификации считается доверенным («Настройки → Сеть»).
        [few] { $count } центра сертификации считаются доверенными («Настройки → Сеть»).
        [many] { $count } центров сертификации считаются доверенными («Настройки → Сеть»).
       *[other] { $count } центра сертификации считаются доверенными («Настройки → Сеть»).
    }

applock-policy-sets-sso = Адреса на { $domains } входят через { $issuer }.

applock-policy-sets-security-labels = Метки безопасности при написании писем: { $labels }.

applock-policy-sets-no-cli-automation = Программы не могут спрашивать Picacho о почте через его командную строку.

applock-policy-sets-no-mcp = ИИ-агенты (серверы Model Context Protocol) не могут спрашивать Picacho о почте.

applock-policy-sets-no-automation = Программы не могут спрашивать Picacho о почте.

applock-policy-sets-automation-scopes = Программам можно дать только: { $scopes }.

applock-policy-unreadable = Не удалось прочитать политику из { $source }: { $error }

applock-policy-insecure = { $path } могут изменить не только системные администраторы, поэтому он не используется.

applock-policy-invalid = Параметр { $key } в политике недопустим, поэтому политика не используется.

applock-policy-invalid-restricting = Параметр { $key } в политике недопустим, поэтому программам на этом компьютере запрещено всё, что он мог бы разрешить.

applock-policy-unknown = Параметр { $key } в политике не является настройкой, известной Picacho.

applock-policy-certificate = Сертификат { $entry } из политики не является доверенным: { $error }

applock-policy-path-not-absolute = файл сертификата задаётся полным путём

applock-policy-too-large = он слишком велик

applock-policy-not-an-object = это не объект JSON

applock-programs-title = Программы на этом компьютере

applock-programs-pause = Приостановить доступ агентов

applock-programs-pause-caption = Сразу лишает скрипты и ИИ-агентов любых сведений о вашей почте, что бы вы ни разрешили ниже. Ваш выбор сохраняется до тех пор, пока вы не выключите паузу.

applock-programs-pause-on-caption = Доступ агентов приостановлен: программы ничего не знают о вашей почте, пока вы не выключите паузу. Заблокировать Picacho они по-прежнему могут.

applock-programs-scope = О чём могут спрашивать программы

applock-programs-scope-off = Ни о чём

applock-programs-scope-read-metadata = Количество и отправители

applock-programs-scope-read-body = Чтение почты

applock-programs-scope-triage-and-drafts = Чтение и черновики

applock-programs-scope-pim-write = Чтение, черновики и календари

applock-programs-scope-off-caption = Программы, запущенные от вашего имени, например скрипты и ИИ-агенты, использующие «picacho», ничего не знают о вашей почте. Заблокировать Picacho они по-прежнему могут.

applock-programs-scope-read-metadata-caption = Программы могут считать непрочитанную почту, проверять новую и искать по отправителю, теме, дате, папке и пометкам. Содержимое сообщений они никогда не видят.

applock-programs-scope-read-body-caption = Программы могут также искать по тексту сообщений и видеть их предпросмотр.

applock-programs-scope-triage-and-drafts-caption = Программы могут также создавать, изменять и удалять черновики и открывать новые сообщения, чтобы вы их дописали. Без вас ничего не отправляется.

applock-programs-scope-pim-write-caption = Программы могут также изменять календари, контакты и задачи там, где Picacho это позволяет.

applock-programs-scopes-by-organization = Ваша организация выбирает, что из этого можно дать программам.

applock-programs-scope-not-allowed = Ваша организация не позволяет давать программам такой доступ.

applock-programs-cli-off-by-organization = Ваша организация не позволяет программам спрашивать Picacho о почте через его командную строку.

applock-programs-accounts = Учётные записи, которые видят программы

applock-programs-accounts-caption = Программы ничего не знают об учётной записи, выключенной здесь. Учётные записи, добавленные позже, выключены, если вы выключили хотя бы одну.

applock-programs-choose-folders = Выбрать папки

applock-programs-hide-folders = Скрыть папки

applock-programs-hide-codes = Скрывать коды для входа от программ

applock-programs-hide-codes-caption = Коды в том, что читают программы, показываются точками.

applock-programs-hide-secrets = Скрывать пароли и ключи от программ

applock-programs-hide-secrets-caption = Пароли, токены и ключи в том, что читают программы, удаляются.

applock-programs-allowed-folders = Скрытые папки, которые могут использовать программы

applock-programs-allowed-folders-caption = Программы не могут прикреплять файлы из папок, имя которых начинается с точки (например, .ssh или .config), где хранятся ключи и настройки, и сохранять в них вложения. Добавьте сюда папку, чтобы всё же разрешить её; скрытые папки внутри неё остаются недоступны.

applock-programs-add-allowed-folder = Добавить папку…

applock-programs-choose-allowed-folder = Выберите папку, которую могут использовать программы

applock-programs-remove-allowed-folder = Удалить

applock-programs-folder-refused = Программам нельзя дать «{ $path }» ({ $reason }): это системная папка, собственные данные приложения или данные Picacho.

applock-programs-too-many-folders = Программам можно дать не больше { $max } папок.

applock-programs-locked-and-encrypted = Пока Picacho заблокирован, программы не видят почту. Они никогда не видят содержимое почты со сквозным шифрованием, а также почту в ящиках Proton и Pinal Mail с нулевым доступом.

applock-activity-title = Действия агентов

applock-activity-log = Запросы от программ

applock-activity-caption = О чём скрипты и ИИ-агенты спрашивали Picacho на этом компьютере: когда, из какого профиля, о чём, какая учётная запись и чем закончилось. Содержимое почты и поисковые запросы никогда не записываются. Хранятся последние запросы (не более { $kept }).

applock-activity-refresh = Обновить

applock-activity-clear = Очистить журнал

applock-activity-show-more = Показать ещё

applock-activity-loading = Загрузка…

applock-activity-empty = Пока ни одна программа ни о чём не спрашивала Picacho.

applock-activity-client-cli = Командная строка

applock-activity-client-mcp = ИИ-агент (MCP)

applock-activity-all-accounts = Все учётные записи

applock-activity-in-profile = { $account } · профиль «{ $profile }»

applock-activity-status-ok = Отвечено

applock-activity-status-partial = Выполнено частично

applock-activity-status-dry-run = Проверено, не выполнено

applock-activity-status-paused = Отказано: доступ агентов приостановлен

applock-activity-status-scope = Отказано: не разрешено

applock-activity-status-policy = Отказано вашей организацией

applock-activity-status-locked = Отказано: Picacho был заблокирован

applock-activity-status-no-such-account = Нет такой учётной записи

applock-activity-status-no-such-message = Нет такого сообщения

applock-activity-status-declined = Не выполнено: вы не разрешили

applock-activity-status-confirmation-required = Не выполнено: нужно ваше подтверждение

applock-activity-status-failed = Не удалось ({ $code })

applock-activity-unknown-command = Нечитаемый запрос

applock-activity-status-busy = Отказано: слишком много сразу

applock-activity-status-cancelled = Отменено

applock-activity-status-unreadable = Отказано: не удалось прочитать

applock-programs-mcp-off-by-organization = Ваша организация не позволяет ИИ-агентам спрашивать Picacho о почте через «picacho mcp».

applock-activity-client-other = Другая программа

applock-keys-name = Название

applock-keys-name-it = Дайте ключу безопасности название.

applock-keys-save = Сохранить

applock-keys-rename = Переименовать

applock-policy-sets-no-dav-server = Приложения на этом устройстве не могут подключаться к календарям, контактам, задачам и заметкам Picacho.
applock-policy-sets-no-system-bridges = Календари, контакты, задачи и заметки Picacho не показываются в собственных приложениях телефона.
applock-policy-android-managed = управляемая конфигурация Android
applock-policy-ios-managed = управляемая конфигурация приложения iOS
