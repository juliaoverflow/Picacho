# Picacho по-русски (перевод locales/en; там же комментарии к каждому
# сообщению).

developer-title = Разработчик

app-config-title = Конфигурация

app-config-explained = Регистрации для входа, серверы и ключи служб, которые обычно встраиваются при сборке Picacho (из .env). Каждое поле начинается со значения сборки или окружения там, где Picacho его читает; то, что вы сохраните здесь, используется вместо него, а «По умолчанию» возвращает прежнее значение.

app-config-applies = Новые входы и запросы сразу используют сохранённое. Уже добавленные учётные записи сохраняют регистрацию, с которой вошли, пока не войдут снова.

app-config-secrets = То, что сохранено здесь, хранится в системной связке ключей, а не в базе данных Picacho, и не включается в резервные копии.

app-config-outside-notice = Конфигурация разработчика была изменена вне Picacho. Она не используется, пока вы не проверите её в «Настройки → Разработчик».

app-config-outside-warning = Конфигурация разработчика в связке ключей была изменена вне Picacho. Пока вы не выберете, Picacho использует значения по умолчанию. Используйте эти значения, только если изменили их сами: они определяют, куда отправляются входы, токены и почта.

app-config-outside-removed = Сохранённая конфигурация удалена из связки ключей.

app-config-outside-empty = (пусто)

app-config-outside-accept = Использовать эти значения

app-config-outside-discard = Отклонить

app-config-group-google = Google

app-config-group-microsoft = Microsoft

app-config-group-fastmail = Fastmail

app-config-group-dropbox = Dropbox (большие вложения)

app-config-group-pinal = Pinal

app-config-group-push-relay = Push-ретранслятор (собственный)

app-config-group-proton = Proton Mail

app-config-group-proton-push = Push-уведомления Proton

app-config-group-proton-pass = Proton Pass

app-config-group-firebase = Firebase (push Proton)

app-config-group-translation = Службы перевода

app-config-group-local-ai = Модели локального ИИ

app-config-google-client-id = Идентификатор клиента OAuth

app-config-google-client-secret = Секрет клиента OAuth

app-config-microsoft-client-id = Идентификатор приложения Entra (клиента)

app-config-fastmail-client-id = Идентификатор клиента OAuth

app-config-dropbox-app-key = Ключ приложения

app-config-pinal-accounts = Сервер Pinal Accounts

app-config-pinal-client-id = Идентификатор клиента OAuth

app-config-pinal-mail-domains = Почтовые домены (через запятую)

app-config-pinal-imap = Сервер IMAP (хост:порт)

app-config-pinal-smtp = Сервер SMTP (хост:порт)

app-config-pinal-mail-api = API почты для почты с нулевым доступом (адрес)

app-config-push-relay = Push-ретранслятор для мгновенных уведомлений (адрес)

app-config-proton-app-token = Токен имени приложения

app-config-proton-app-version = Версия приложения

app-config-proton-app-platform = Переопределение платформы

app-config-proton-push-app-token = Токен имени приложения

app-config-proton-push-app-version = Версия приложения

app-config-proton-push-app-platform = Платформа

app-config-proton-pass-app-token = Токен имени приложения

app-config-proton-pass-app-version = Версия приложения

app-config-proton-pass-app-platform = Платформа

app-config-fcm-api-key = Веб-ключ API

app-config-fcm-app-id = Идентификатор приложения Android

app-config-fcm-project-id = Идентификатор проекта

app-config-fcm-sender-id = Идентификатор отправителя (номер проекта)

app-config-fcm-package = Имя пакета Android

app-config-fcm-cert-sha1 = SHA-1 сертификата подписи

app-config-fcm-vapid-key = Ключ VAPID для веб-push

app-config-deepl-api-key = Ключ API DeepL

app-config-libretranslate-api-key = Ключ API LibreTranslate (не нужен для собственного сервера без ключей)

app-config-libretranslate-url = Сервер LibreTranslate

app-config-models-url = Откуда загружать модели (проверяются как опубликованные файлы)

app-config-local-models = Папка неопубликованных моделей

app-config-local-fonts = Папка невыпущенных шрифтов эмодзи

app-config-source-default = { $variable } · по умолчанию

app-config-source-default-none = { $variable } · не задано

app-config-source-fallback = { $variable } · не задано, поэтому { $fallback }

app-config-source-settings = { $variable } · задано здесь

app-config-source-off = { $variable } · отключено здесь

app-config-use-default = По умолчанию

app-config-save = Сохранить

app-config-saving = Сохранение…

app-config-saved = Конфигурация сохранена

app-config-unchanged = Ничего не изменилось

app-config-invalid-text = не может содержать переводы строк и другие управляющие символы.

app-config-invalid-url = не является адресом http или https.

app-config-invalid-dropbox-app-key = не является ключом приложения Dropbox (буквы и цифры).

app-config-invalid-server = не является хостом и портом, например mail.example.com:993.

app-config-invalid-push-relay = не является адресом https без ничего после хоста (http только для этого устройства).

app-config-invalid-libretranslate-url = не является адресом https (http только для этого компьютера) или содержит имя пользователя, пароль, запрос или фрагмент.

app-config-unknown = не является значением, которое задают настройки.

developer-diagnostics-title = Диагностика

developer-diagnostics = Сводка диагностики

developer-diagnostics-caption = Версия, сборка и платформа Picacho и источник каждого значения конфигурации — без самих значений, адресов и папок: чтобы вставить в отчёт об ошибке.

developer-copy-diagnostics = Копировать

developer-diagnostics-copied = Диагностика скопирована

developer-logs = Журналы

developer-logs-caption = Последние строки, записанные окном и фоновым процессом. Журналы сохраняются, только если Picacho запущен не из терминала.

developer-refresh-logs = Обновить

developer-open-folder = Открыть

developer-log-none = Журнала пока нет.

developer-log-empty = Журнал пуст.

developer-couldnt-open-folder = Не удалось открыть папку: { $error }

developer-locations-title = Расположение данных

developer-location-data = Данные (учётные записи, кэш почты, база данных)

developer-location-settings = Настройки (settings.json, сочетания клавиш, темы)

developer-location-state = Состояние окна (state.json)

developer-location-cache = Кэш (можно удалять)

developer-location-models = Модели локального ИИ

developer-location-logs = Журналы

developer-location-profiles = Другие профили

developer-location-keychain = Служба связки ключей

developer-location-keychain-caption = Пароли, токены и конфигурация разработчика хранятся в системной связке ключей под этим именем.

developer-preview-title = Предпросмотр телефонной раскладки

developer-preview = Показывать телефонную раскладку

developer-preview-caption-set = Выбрано здесь. Вступит в силу при следующем запуске Picacho.

developer-preview-caption-env-on = Включено по умолчанию (PICACHO_MOBILE). Вступит в силу при следующем запуске Picacho.

developer-preview-caption-env-off = Выключено по умолчанию (PICACHO_MOBILE). Вступит в силу при следующем запуске Picacho.

developer-preview-top = Отступ сверху (пункты)

developer-preview-bottom = Отступ снизу (пункты)

developer-preview-inset-caption = Пусто: { $points }, по умолчанию.

developer-preview-saved = Сохранено. Вступит в силу при следующем запуске Picacho.

developer-preview-bad-inset = Отступы сверху и снизу должны быть числом пунктов от 0 до 200.

developer-tab-general = Общие

developer-tab-logs = Журналы

developer-logs-title = Журналы

app-config-group-tuta = Tuta Mail
app-config-tuta-client-version = Версия клиента
app-config-tuta-client-name = Имя клиента
app-config-tuta-platform = Переопределение платформы
app-config-tuta-api = Сервер API
app-config-tuta-mail-namespace = Пространство имён почты
app-config-tuta-system-sender = Системный отправитель
app-config-invalid-mail-namespace = содержит не только строчные латинские буквы.
app-config-invalid-address = не является адресом электронной почты.
app-config-invalid-tuta-platform = не linux, macos, windows, android, ios или web.
