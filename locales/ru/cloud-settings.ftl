# Picacho по-русски (перевод locales/en; там же комментарии к каждому
# сообщению).

cloud-settings-explained = Вложения, слишком большие для вашего сервера исходящей почты, загружаются сюда и отправляются в виде ссылок: в Nextcloud, папку WebDAV, Google Диск, OneDrive, Proton Drive или Tuta Drive почтовой учётной записи, Dropbox, S3-совместимое хранилище или iCloud Drive. Зашифрованные сообщения таким способом никогда не передаются.

cloud-settings-kind = Хранилище

cloud-settings-server-address = Адрес сервера

cloud-settings-folder-address = Адрес папки

cloud-settings-user-name = Имя пользователя

cloud-settings-app-password = Пароль приложения

cloud-settings-password-kept = Хранится в связке ключей; введите новый, чтобы изменить

cloud-settings-folder = Папка

cloud-settings-folder-caption = Куда попадают файлы; файлы каждого сообщения — в отдельной папке

cloud-settings-public-address = Публичный адрес

cloud-settings-public-address-caption = Веб-адрес, по которому видны файлы папки, если он отличается от адреса WebDAV

cloud-settings-links-expire = Ссылки перестают работать через

cloud-settings-never = Никогда

cloud-settings-days = { $days ->
        [one] { $days } день
        [few] { $days } дня
        [many] { $days } дней
       *[other] { $days } дня
    }

cloud-settings-in-use = Большие файлы передаются через { $host }.

cloud-settings-not-set-up = Не настроено: большие вложения отправляются по почте.

cloud-settings-check = Проверить

cloud-settings-checking = Проверка…

cloud-settings-connected = Подключено.

cloud-settings-remove = Удалить

cloud-settings-save = Сохранить

cloud-settings-saved = Облачное хранилище сохранено

cloud-settings-needs-address-and-user = Введите адрес хранилища и имя пользователя.

cloud-settings-account = Учётная запись

cloud-settings-account-caption = Собственное хранилище, вход в которое выполняется так же, как в учётную запись. Picacho получает доступ только к файлам, которые сам туда помещает.

cloud-settings-no-google-account = Добавьте учётную запись Gmail со входом через Google, чтобы использовать её Google Диск.

cloud-settings-no-graph-account = Добавьте учётную запись Outlook с Microsoft Graph, чтобы использовать её OneDrive.

cloud-settings-choose-an-account = Выберите учётную запись, чьё хранилище использовать.

cloud-settings-connect = Подключить

cloud-settings-connecting = Ожидание входа в браузере…

cloud-settings-in-use-elsewhere = { $host } настроен на устройстве Apple: здесь большие вложения отправляются по почте.

cloud-settings-needs-password = Введите пароль или секретный ключ: сохранённый относился к Dropbox.

cloud-settings-needs-endpoint-and-key = Введите конечную точку хранилища и идентификатор ключа доступа.

cloud-settings-endpoint = Конечная точка

cloud-settings-endpoint-caption = Например, s3.eu-west-1.amazonaws.com, <account>.r2.cloudflarestorage.com или s3.us-west-004.backblazeb2.com

cloud-settings-bucket = Бакет

cloud-settings-region = Регион

cloud-settings-region-placeholder = Определяется по конечной точке

cloud-settings-region-caption = Для AWS и Cloudflare R2 оставьте пустым; иначе укажите так, как называет сервис (us-east-1, если названия нет)

cloud-settings-access-key = Идентификатор ключа доступа

cloud-settings-secret-key = Секретный ключ доступа

cloud-settings-s3-public-address-caption = Где файлы бакета видны публично (публичный бакет или CDN), для бессрочных ссылок; для подписанных ссылок оставьте пустым

cloud-settings-s3-links-expire-caption = Подписанные ссылки действуют не более 7 дней; с публичным адресом они бессрочные.

cloud-settings-dropbox-caption = Файлы попадают в папку Picacho в вашем Dropbox, и к каждому прилагается ссылка, по которой его может просмотреть любой, у кого она есть.

cloud-settings-dropbox-connected = Подключено как { $account }. Подключитесь снова, чтобы использовать другую учётную запись.

cloud-settings-dropbox-not-connected = Не подключено: «Подключить» открывает Dropbox в браузере.

cloud-settings-dropbox-not-registered = В этой сборке Picacho нет ключа приложения Dropbox («Настройки → Разработка → Конфигурация»).

cloud-settings-dropbox-links-expire-caption = Ссылки с ограниченным сроком требуют платного тарифа Dropbox; иначе они бессрочные.

cloud-settings-icloud-explained = Файлы помещаются в папку Picacho в iCloud Drive, а после загрузки iCloud создаёт ссылку, по которой любой может скачать копию. Срок действия ссылок определяет iCloud.

cloud-settings-no-proton-account = Добавьте учётную запись Proton (со входом напрямую в Proton, а не через Bridge), чтобы использовать её Proton Drive.

cloud-settings-proton-account-caption = Собственный Proton Drive, доступ через вход в учётную запись. Файлы шифруются на этом устройстве до загрузки; в ссылках после символа # указан их пароль.

cloud-settings-not-allowed = { $host } настроен, но ваша организация этого не разрешает: большие вложения отправляются по почте.

cloud-settings-turned-off-by-organization = Ваша организация не разрешает передавать большие вложения из облачного хранилища.

cloud-settings-limited-by-organization = Ваша организация разрешает только хранилища, перечисленные здесь.

cloud-settings-no-tuta-account = Добавьте аккаунт Tuta, чтобы пользоваться его Tuta Drive.

cloud-settings-tuta-account-caption = Собственный Tuta Drive, через вход в аккаунт. Файлы шифруются на этом устройстве до загрузки; ключ в ссылках стоит после #.

cloud-settings-link-password-on = Для ссылок нужен пароль

cloud-settings-link-password-on-caption = Сообщите пароль получателям другим способом. Выключено: файл откроет любой, у кого есть ссылка.

cloud-settings-link-password = Пароль ссылки

cloud-settings-needs-link-password = Введите пароль для ссылок.

cloud-settings-links = Отправленные ссылки

cloud-settings-links-caption = Копируйте, меняйте или отключайте ссылки на файлы, отправленные из Tuta Drive.

cloud-settings-links-show = Показать

cloud-settings-links-refresh = Обновить

cloud-settings-links-loading = Загрузка…

cloud-settings-links-none = Ссылок пока не отправлено.

cloud-settings-links-more = { $count ->
        [one] Ещё { $count } старая ссылка не показана.
        [few] Ещё { $count } старые ссылки не показаны.
        [many] Ещё { $count } старых ссылок не показано.
       *[other] Ещё { $count } старой ссылки не показано.
    }

cloud-settings-link-sent = Отправлено { $date }

cloud-settings-link-ends = Действует до { $date }

cloud-settings-link-no-end = Бессрочно

cloud-settings-link-protected = Нужен пароль

cloud-settings-link-copy = Копировать ссылку

cloud-settings-link-copied = Ссылка скопирована

cloud-settings-link-new-end = Перестаёт работать через

cloud-settings-link-add-password = Добавить пароль

cloud-settings-link-remove-password = Убрать пароль

cloud-settings-link-password-title = Изменить ссылку?

cloud-settings-link-password-body = Для { $name } создаётся новая ссылка, а старая перестаёт работать. Picacho копирует новую ссылку, чтобы вы её отправили.

cloud-settings-link-new-copied = Новая ссылка скопирована. Старая больше не работает.

cloud-settings-link-changed = Ссылка изменена

cloud-settings-link-stop = Закрыть доступ

cloud-settings-link-stop-title = Закрыть доступ к { $name }?

cloud-settings-link-stop-body = Ссылка перестанет работать. Файл останется в Tuta Drive.

cloud-settings-link-stopped = Ссылка отключена
