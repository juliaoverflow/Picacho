# Picacho по-русски (перевод locales/en; там же комментарии к каждому
# сообщению).

contacts-contacts = Контакты

contacts-in-your-address-book-the-composer = { $count ->
        [0] Сохранённых адресов нет.
        [one] Сохранён { $count } адрес.
        [few] Сохранено { $count } адреса.
        [many] Сохранено { $count } адресов.
       *[other] Сохранено { $count } адреса.
    }

contacts-contacts-server-carddav = Сервер контактов (CardDAV или LDAP)

contacts-signed-in-as-read-read-again = { $how ->
        [account] { $user }, через вашу учётную запись { $email } · Прочитано: { $synced }
        [anonymous] Без входа · Прочитано: { $synced }
        [kerberos] С Kerberos · Прочитано: { $synced }
        [browser] Вход через браузер · Прочитано: { $synced }
       *[password] { $user } · Прочитано: { $synced }
    }

contacts-reading = Чтение…

contacts-read-now = Прочитать сейчас

contacts-disconnect = Отключить

contacts-new-address-book = Новая адресная книга

contacts-make-address-book = Создать адресную книгу

contacts-read-and-edit-your-address-books = Fastmail, iCloud, Nextcloud, Radicale или другой сервер CardDAV, либо каталог LDAP, например Active Directory или OpenLDAP.

contacts-server = Сервер

contacts-user-name = Имя пользователя

contacts-password = Пароль

contacts-client-id = ID клиента

contacts-connecting = Подключение…

contacts-connect = Подключить

contacts-files = Файлы

contacts-vcard-files = Файлы vCard, CSV и LDIF

contacts-files-hint = Импорт читает файлы vCard (2.1, 3.0 и 4.0), CSV (из Google, Outlook или Thunderbird) и LDIF.

contacts-import = Импортировать…

contacts-export = Экспортировать…

contacts-export-csv = Экспортировать в CSV…

contacts-export-ldif = Экспортировать в LDIF…

contacts-remove-those-on-this-computer = Удалить контакты с этого устройства

contacts-read-contacts = { $n ->
        [one] Прочитан { $n } контакт
        [few] Прочитано { $n } контакта
        [many] Прочитано { $n } контактов
       *[other] Прочитано { $n } контакта
    }

contacts-import-2 = Импортировать

contacts-imported-contacts = { $n ->
        [one] Импортирован { $n } контакт
        [few] Импортировано { $n } контакта
        [many] Импортировано { $n } контактов
       *[other] Импортировано { $n } контакта
    }

contacts-contacts-vcf = Contacts.vcf

contacts-contacts-csv = Contacts.csv

contacts-contacts-ldif = Contacts.ldif

contacts-exported-contacts = { $n ->
        [one] Экспортирован { $n } контакт
        [few] Экспортировано { $n } контакта
        [many] Экспортировано { $n } контактов
       *[other] Экспортировано { $n } контакта
    }

contacts-read-contacts-from = { $n ->
        [one] Прочитан { $n } контакт из { $email }
        [few] Прочитано { $n } контакта из { $email }
        [many] Прочитано { $n } контактов из { $email }
       *[other] Прочитано { $n } контакта из { $email }
    }

contacts-the-server-has-no-one-else = Других подходящих людей на сервере нет.

contacts-found-1-more-on-the-server = Найден ещё 1 на сервере

contacts-found-more-on-the-server = Найдено ещё на сервере: { $n }

contacts-write-the-new-name-in-the = Сначала впишите новое имя в поле.

contacts-renamed-the-address-book = Адресная книга переименована: { $name }

contacts-deleted-the-address-book = Адресная книга удалена

contacts-made-the-address-book = Адресная книга создана: { $name }

contacts-saved = Сохранено: { $name }

contacts-address-books = Адресные книги

contacts-rename-or-delete-the-servers-address = Переименуйте или удалите адресные книги сервера.

contacts-show = Показывать

contacts-new-contacts-go-here = { $name } (сюда попадают новые контакты)

contacts-rename = Переименовать

contacts-delete = Удалить

contacts-the-server-keeps-mb-of-yours = Занято { $used } МБ, свободно { $left } МБ.

contacts-rename-uses-the-name-written-in = «Переименовать» использует имя из поля выше.

contacts-new-contact = Новый контакт

contacts-edit-contact = Изменить контакт

contacts-new-contact-2 = Новый контакт

contacts-edit-contact-2 = Изменить контакт

contacts-name = Имя

contacts-email-addresses = Адреса электронной почты

contacts-phone-numbers = Номера телефонов

contacts-organization = Организация

contacts-note = Заметка

contacts-postal-addresses = Почтовые адреса

contacts-birthday = День рождения

contacts-job-title = Должность

contacts-nicknames = Псевдонимы

contacts-web-and-chat = Сайты и мессенджеры

contacts-anniversary = Годовщина

contacts-members-makes-it-a-group = Участники (делают его группой)

contacts-saved-to-your-contacts-server = Сохранено на вашем сервере контактов.

contacts-saved-on-this-computer = Сохранено на этом устройстве.

contacts-save = Сохранить

contacts-cancel = Отмена

contacts-no-contacts-yet = Контактов пока нет.

contacts-no-one-matches = Никто не найден.

contacts-search-the-server = Искать на сервере

contacts-people = Люди

contacts-showing-200-of-type-to-narrow = Показано 200 из { $total }. Начните вводить, чтобы сузить список.

contacts-never = никогда

contacts-more-address-books = Другие адресные книги

contacts-add-another-account = Добавьте контакты другой учётной записи рядом с этими: провайдера почтовой учётной записи, в которую вы уже вошли, или другого сервера контактов.

contacts-add-address-books = Добавить адресные книги

contacts-address-book-removed = Адресная книга удалена

contacts-remove = Удалить

contacts-source-caption = { $kind ->
        [google] Google Контакты · Прочитано: { $synced }
        [proton] Proton Contacts · Прочитано: { $synced }
        [exchange] Exchange · Прочитано: { $synced }
        [jmap] JMAP · Прочитано: { $synced }
        [ldap] Каталог (LDAP) · Прочитано: { $synced }
       *[carddav] CardDAV · Прочитано: { $synced }
    }

contacts-delete-address-book-title = Удалить адресную книгу?

contacts-delete-address-book-body = «{ $name }» и все её контакты будут удалены с сервера. Это нельзя отменить.

contacts-delete-contact-title = Удалить контакт?

contacts-delete-contact-body = «{ $name }» будет удалён из ваших контактов. Это нельзя отменить.

contacts-server-disconnected = Сервер контактов отключён

contacts-imported-removed = Импортированные контакты удалены

contacts-contact-deleted = Контакт удалён

contacts-contacts-settings = Настройки контактов

contacts-optional = Необязательно

contacts-pronouns = Местоимения

contacts-grammatical-gender = Грамматический род

contacts-gender-placeholder = feminine, masculine, neuter, common… (необязательно)

contacts-grammatical-gender-is-one-of = Грамматический род — одно из значений: animate, common, feminine, inanimate, masculine или neuter.

contacts-language = Язык

contacts-language-placeholder = en, de-CH… (необязательно)

contacts-contact-uris = Способы связи

contacts-social-profiles = Профили в соцсетях

contacts-birthplace = Место рождения

contacts-place-of-death = Место смерти

contacts-date-of-death = Дата смерти

contacts-address-book = Адресная книга

contacts-all-address-books = Все

contacts-duplicates = Дубликаты

contacts-duplicates-title = Дубликаты контактов

contacts-duplicates-hint = Находит людей, сохранённых более одного раза, по общему адресу электронной почты, номеру телефона или полному имени во всех адресных книгах.

contacts-find-duplicates = Найти дубликаты

contacts-no-duplicates = Повторяющихся людей нет.

contacts-duplicates-found = { $n ->
        [one] { $n } человек сохранён более одного раза. Каждый объединяется с карточкой, показанной первой.
        [few] { $n } человека сохранены более одного раза. Каждый объединяется с карточкой, показанной первой.
        [many] { $n } человек сохранены более одного раза. Каждый объединяется с карточкой, показанной первой.
       *[other] { $n } человека сохранены более одного раза. Каждый объединяется с карточкой, показанной первой.
    }

contacts-duplicates-close = Готово

contacts-merge = Объединить

contacts-merge-all = Объединить все

contacts-merge-all-title = Объединить все дубликаты?

contacts-merge-all-body = { $n ->
        [one] Карточки { $n } человека станут по одной карточке на каждого, остальные будут удалены.
        [few] Карточки { $n } человек станут по одной карточке на каждого, остальные будут удалены.
        [many] Карточки { $n } человек станут по одной карточке на каждого, остальные будут удалены.
       *[other] Карточки { $n } человека станут по одной карточке на каждого, остальные будут удалены.
    }

contacts-merged = { $n ->
        [one] Объединено в { $name }
        [few] Объединено { $n } карточки в { $name }
        [many] Объединено { $n } карточек в { $name }
       *[other] Объединено { $n } карточки в { $name }
    }

contacts-merged-all = { $n ->
        [one] Объединены карточки { $n } человека
        [few] Объединены карточки { $n } человек
        [many] Объединены карточки { $n } человек
       *[other] Объединены карточки { $n } человека
    }

contacts-ldap-hint = Для каталога: ldaps://ldap.example.com/dc=example,dc=com (или ldap://, который использует StartTLS), либо ldap:///dc=example,dc=com, чтобы найти его серверы в DNS. Входите как DN или user@domain, через Kerberos или без входа, чтобы читать каталог анонимно.

contacts-ldap-kept-offline = Люди, сохранённые на этом устройстве

contacts-ldap-kept-offline-hint = Люди из каталога с адресом, для подсказок при вводе. Остальных ищите поиском.

contacts-ldap-search-only = Только поиск

contacts-ldap-people = { $n }

contacts-ldap-kerberos = Войти через Kerberos

contacts-ldap-kerberos-hint = Для каталога: использует билет Kerberos этого компьютера (kinit или вход в домен Windows) вместо пароля.

contacts-ldap-live = Искать при вводе

contacts-ldap-live-hint = Запрашивать у каталога людей по мере ввода получателей, помимо сохранённых на этом устройстве.

contacts-ldap-live-on = Каталог опрашивается при вводе.

contacts-ldap-live-off = Каталог больше не опрашивается при вводе.

contacts-ldap-signed-in-as = Вход выполнен как { $who }

contacts-ldap-signed-in-as-no-one = Каталог считает вас анонимным пользователем.

contacts-ldap-password = Пароль каталога

contacts-ldap-password-hint = Меняет его в каталоге, для всего, где он используется.

contacts-ldap-change-password = Сменить пароль

contacts-ldap-current-password = Текущий пароль

contacts-ldap-new-password = Новый пароль

contacts-ldap-new-password-again = Новый пароль ещё раз

contacts-ldap-passwords-differ = Новые пароли не совпадают.

contacts-ldap-password-changed = Пароль изменён

contacts-ldap-password-not-saved = Пароль изменён, но это устройство не смогло его сохранить. Запишите его: Picacho забудет его при выходе. { $error }

contacts-ldap-password-not-saved-for = Не удалось сохранить новый пароль для { $directory } с тем же входом. Запишите его: Picacho забудет его при выходе. { $error }

contacts-ldap-password-chosen = Каталог выбрал другой пароль

contacts-ldap-password-chosen-hint = Теперь это ваш пароль. Он показан только здесь.

contacts-ldap-password-copy = Копировать

contacts-ldap-password-done = Готово

crm-people = Люди
crm-companies = Компании
crm-keep-in-touch = Поддерживать связь
crm-keep-in-touch-due = Поддерживать связь · { $count } пора
crm-cadence-7 = Раз в неделю
crm-cadence-14 = Раз в 2 недели
crm-cadence-30 = Раз в месяц
crm-cadence-90 = Раз в 3 месяца
crm-cadence-180 = Раз в 6 месяцев
crm-cadence-365 = Раз в год
crm-cadence-other = { $days ->
        [one] Каждые { $days } день
        [few] Каждые { $days } дня
       *[other] Каждые { $days } дней
    }
crm-off = Выкл.
crm-never-written = Писем ещё не было
crm-last-written = { $days ->
        [0] Последнее письмо сегодня
        [1] Последнее письмо вчера
        [one] Последнее письмо { $days } день назад
        [few] Последнее письмо { $days } дня назад
       *[other] Последнее письмо { $days } дней назад
    }
crm-due-today = Пора сегодня
crm-overdue = { $days ->
        [one] Просрочено на { $days } день
        [few] Просрочено на { $days } дня
       *[other] Просрочено на { $days } дней
    }
crm-due-in = { $days ->
        [one] Через { $days } день
        [few] Через { $days } дня
       *[other] Через { $days } дней
    }
crm-snooze = Отложить на неделю
crm-done = Отметить: на связи
crm-stop = Больше не напоминать
crm-keep-in-touch-empty = Пока никого. Выберите у контакта, как часто поддерживать связь.
crm-no-companies = Компаний пока нет. Введите домен, чтобы открыть компанию.
crm-open-domain = Открыть { $domain }
crm-people-count = { $count ->
        [one] { $count } человек
        [few] { $count } человека
       *[other] { $count } человек
    }
crm-everyone-at = Все из { $domain }
crm-all-companies = Все компании
crm-conversations = Переписка
crm-meetings = Встречи
crm-company-no-people = Пока никого
crm-company-no-mail = Писем с ними нет
crm-company-no-attachments = Общих вложений нет
crm-company-no-meetings = Встреч с ними нет

contacts-export-vcard21 = Экспорт в vCard 2.1…

contacts-labels-hint = Начните строку с метки, чтобы отнести её к типу: work: …, home: …, cell: …, pref: … для основного.

contacts-alt-names = Имя на других языках

contacts-alt-name-placeholder = sv: Ana Ek

contacts-alt-name-invalid = Перед именем укажите код языка, например sv: { $text }

contacts-role = Роль

contacts-sex = Пол

contacts-sex-placeholder = M, F, O, N или U; затем их собственные слова (необязательно)

contacts-categories = Теги

contacts-category-placeholder = Тег

contacts-langs = Языки, на которых говорит

contacts-language-invalid = { $text } не код языка, например en или de-CH.

contacts-tz = Часовой пояс

contacts-tz-placeholder = Europe/Stockholm или +01:00 (необязательно)

contacts-geo = Местоположение

contacts-geo-placeholder = 59.33, 18.07 (необязательно)

contacts-geo-invalid = Укажите положение как широту и долготу.

contacts-keys = Ключи и сертификаты

contacts-key-placeholder = Где лежит их ключ: https://…

contacts-key-openpgp = Ключ OpenPGP { $id }

contacts-key-smime = Сертификат S/MIME { $id }

contacts-key-other = Ключ

contacts-key-invalid = { $text } — не ключ, хранящийся здесь, и не адрес.

contacts-cal-uris = Календари

contacts-fb-urls = Свободное и занятое время

contacts-cal-adr-uris = Куда идут приглашения

contacts-address-placeholder = https://…

contacts-invitations-placeholder = name@example.com

contacts-address-invalid = { $text } — не адрес.

contacts-expertise = Специализации

contacts-expertise-placeholder = expert: химия (beginner, average или expert)

contacts-hobbies = Хобби

contacts-hobby-placeholder = high: парусный спорт (high, medium или low)

contacts-interests = Интересы

contacts-interest-placeholder = medium: джаз (high, medium или low)

contacts-directories = Справочники

contacts-logo = Логотип

contacts-sound = Звук

contacts-media-placeholder = Его адрес: https://…

contacts-embedded-image = Картинка хранится в карточке, { $size } КБ

contacts-embedded-sound = Звук хранится в карточке, { $size } КБ

contacts-media-invalid = { $text } не хранится здесь и не является адресом.

contacts-pgp = Шифрование через Proton

contacts-pgp-encrypt = Шифровать письма им

contacts-pgp-sign = Подписывать письма им

contacts-pgp-scheme = Формат

contacts-pgp-default = По умолчанию в Proton

contacts-pgp-always = Всегда

contacts-pgp-never = Никогда

contacts-pgp-mime = PGP/MIME

contacts-pgp-inline = Встроенный

contacts-pgp-pinned = Для этого контакта закреплён открытый ключ.

contacts-pgp-pins = При шифровании закрепляется открытый ключ, который есть у Picacho для этого контакта.

contacts-pgp-for = Настройки для

contacts-pgp-all = Все адреса

contacts-pgp-mime-type = Отправлять как

contacts-pgp-mime-type-caption = Используется, когда письма этому контакту не подписаны и не зашифрованы.

contacts-pgp-plain = Обычный текст

contacts-pgp-html = HTML

contacts-tuta-shares-lists = Tuta делится списками контактов с другими пользователями Tuta, а не вашими контактами.

contacts-tuta-list-invitations = Списки контактов, которыми с вами поделились

contacts-tuta-list-accepted = Список контактов добавлен.

contacts-write-the-servers-address = Сначала введите адрес сервера.

contacts-sign-in-with-browser = Войти через браузер
