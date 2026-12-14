# Picacho по-русски (перевод locales/en; там же комментарии к каждому
# сообщению).

security-keys-no-reader = Не подключены ни считыватель смарт-карт, ни ключ безопасности.

security-keys-no-pcsc-service = Служба смарт-карт не запущена (pcscd в Linux).

security-keys-no-card-in-reader = В считывателе нет карты.

security-keys-pcsc-error = Служба смарт-карт ответила: { $code }.

security-keys-no-pcsc-library = Служба смарт-карт не установлена ({ $error }). В Linux установите pcsc-lite и запустите pcscd; во Flatpak Picacho нужен доступ к ней.

security-keys-not-on-this-device = Ключи безопасности по USB на этом устройстве недоступны.

security-keys-no-pinpad = Считыватели с собственной панелью PIN не поддерживаются.

security-keys-insert-the-card = Подключите ключ безопасности { $ident }.

security-keys-insert-the-token = Подключите ключ безопасности или вставьте смарт-карту.

security-keys-enter-the-pin = Введите PIN-код ключа безопасности.

security-keys-wrong-pin = { $tries ->
        [0] Неверный PIN-код, и ключ его заблокировал. Разблокируйте его с помощью PUK или PIN-кода администратора.
        [one] Неверный PIN-код. Осталась { $tries } попытка до блокировки ключа.
        [few] Неверный PIN-код. Осталось { $tries } попытки до блокировки ключа.
        [many] Неверный PIN-код. Осталось { $tries } попыток до блокировки ключа.
       *[other] Неверный PIN-код. Осталось { $tries } попытки до блокировки ключа.
    }

security-keys-the-card-refused-the-pin = Ключ безопасности отклонил PIN-код. Разблокируйте его снова.

security-keys-the-token-refused-the-pin = Неверный PIN-код. Каждая неверная попытка приближает его блокировку.

security-keys-the-pin-is-blocked = PIN-код заблокирован. Разблокируйте его средствами самого ключа.

security-keys-unlock-to-use = Разблокируйте ключ безопасности { $name }, чтобы использовать его.

security-keys-the-card-doesnt-sign = У этого ключа безопасности нет ключа подписи.

security-keys-the-card-holds-another-key = На ключе безопасности хранится другой ключ, не тот, что был добавлен. Удалите его и добавьте снова.

security-keys-the-certificate-isnt-the-cards = Этот сертификат не относится к ключам на этом ключе безопасности.

security-keys-no-module-there = По адресу { $path } нет модуля PKCS#11.

security-keys-module-wont-load = Не удалось загрузить модуль PKCS#11: { $error }

security-keys-no-identity-on-the-token = На ключе безопасности нет сертификата S/MIME для адреса электронной почты с его закрытым ключом.

security-keys-the-key-isnt-on-the-token = Закрытого ключа больше нет на ключе безопасности.

security-keys-paste-the-certificate = Picacho не удалось найти сертификат этого ключа (его открытый ключ) здесь, по URL ключа или на keys.openpgp.org. Импортируйте его через «Импортировать ключи» (экспортированный из GnuPG или приложения вашего ключа), затем добавьте ключ безопасности снова.

security-keys-no-longer-added = Этот ключ безопасности больше не добавлен.

security-keys-title = Ключи безопасности

security-keys-none-yet = Ключей безопасности пока нет. Ваши ключи на YubiKey, Nitrokey или смарт-карте подписывают и расшифровывают прямо там и никогда не покидают его.

security-keys-pin = PIN-код

security-keys-pin-caption = PIN-код ключа безопасности для его разблокировки или добавления. Он хранится только в памяти, пока он не используется 30 минут или Picacho не заблокируется; неверные PIN-коды приближают блокировку ключа.

security-keys-pin-placeholder = PIN-код

security-keys-openpgp-cards = Карты OpenPGP

security-keys-openpgp-cards-caption = YubiKey, Nitrokey, Gnuk и другие карты OpenPGP через службу смарт-карт. Сертификат вашего ключа ищется здесь, по URL карты или на keys.openpgp.org.

security-keys-find-cards = Найти ключи безопасности

security-keys-looking = Поиск…

security-keys-no-new-cards = Не подключено ни одной карты OpenPGP, которая ещё не добавлена.

security-keys-card-facts = { $ident } · { $tries ->
        [one] осталась { $tries } попытка PIN-кода
        [few] осталось { $tries } попытки PIN-кода
        [many] осталось { $tries } попыток PIN-кода
       *[other] осталось { $tries } попытки PIN-кода
    }

security-keys-add = Добавить

security-keys-added = { $name } добавлен

security-keys-pkcs11 = Токены PKCS#11 (S/MIME)

security-keys-pkcs11-caption = Модуль PKCS#11, например OpenSC или ykcs11 от Yubico, даёт доступ к сертификатам S/MIME на смарт-карте или в PIV YubiKey.

security-keys-pkcs11-found = Модуль PKCS#11, например OpenSC или ykcs11 от Yubico, даёт доступ к сертификатам S/MIME на смарт-карте или в PIV YubiKey. Найдено здесь: { $modules }

security-keys-module-placeholder = Путь к модулю PKCS#11

security-keys-add-from-token = Добавить сертификаты

security-keys-certificates-added = { $count ->
        [one] Добавлен { $count } сертификат
        [few] Добавлено { $count } сертификата
        [many] Добавлено { $count } сертификатов
       *[other] Добавлено { $count } сертификата
    }

security-keys-kind-openpgp = Карта OpenPGP

security-keys-kind-smime = Токен S/MIME

security-keys-locked = Заблокирован

security-keys-unlocked = Разблокирован

security-keys-unlock = Разблокировать

security-keys-unlock-named = Разблокировать { $name }

security-keys-lock = Заблокировать

security-keys-remove = Удалить

security-keys-message-needs-key = Это сообщение зашифровано для вашего ключа безопасности. Введите его PIN-код, чтобы прочитать.

security-keys-on-key = На { $name }

security-keys-piv-pin-length = PIN-код PIV — от 6 до 8 символов. Он не был отправлен, поэтому попытка не израсходована.

security-keys-piv-card-refused = Карта PIV отклонила операцию ({ $code }).

security-keys-piv-unsupported-key = Ключ карты PIV такого вида, что S/MIME не может его здесь использовать (RSA от 1024 до 4096 бит или EC P-256 либо P-384).

security-keys-piv-yubikey = YubiKey { $serial }

security-keys-piv-card = Карта PIV { $serial }

security-keys-already-added = Сертификаты на подключённых ключах безопасности уже добавлены. Чтобы добавить другой ключ, подключите его.

security-keys-no-answer = Ключ безопасности перестал отвечать.

security-keys-connection-lost = Соединение с ключом безопасности потеряно. Подключите его снова.

security-keys-reader-error = Считыватель карт сообщил об ошибке ({ $code }).

security-keys-reader-unsupported = Этот считыватель карт не поддерживается. Ключи безопасности, такие как YubiKey или Nitrokey, поддерживаются.

security-keys-busy = Ключ безопасности занят. Попробуйте ещё раз.

security-keys-cancelled = Отменено.

security-keys-hold-to-device = Поднесите ключ безопасности к верхней части iPhone.

security-keys-none-found = Ключ безопасности не найден. Поднесите его к телефону или подключите и попробуйте ещё раз.

security-keys-none-found-nfc-off = Ключ безопасности не найден. Подключите его или включите NFC и поднесите его к телефону.

security-keys-waiting-hold = Приложите ключ безопасности к задней панели телефона или подключите его.

security-keys-waiting-plug-in = Подключите ключ безопасности.

security-keys-cancel = Отмена

security-keys-openpgp-cards-caption-phone = YubiKey, Nitrokey и другие карты OpenPGP, подключённые или поднесённые к телефону. Сертификат вашего ключа ищется здесь, по URL карты или на keys.openpgp.org.

security-keys-piv = Сертификаты S/MIME (PIV)

security-keys-piv-caption-phone = Сертификаты S/MIME в PIV ключа YubiKey или на другой карте PIV, подключённой или поднесённой к телефону.

security-keys-read-with-key = Прочитать с ключом безопасности

security-keys-message-needs-tap = Это письмо зашифровано для вашего ключа безопасности. Подключите его или поднесите к телефону, чтобы прочитать.
