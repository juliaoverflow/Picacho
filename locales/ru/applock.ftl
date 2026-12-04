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
