# Picacho по-русски (перевод locales/en; там же комментарии к каждому
# сообщению).

encryption-never = Никогда

encryption-1-year = 1 год

encryption-years = { $n ->
        [one] { $n } год
        [few] { $n } года
        [many] { $n } лет
       *[other] { $n } года
    }

encryption-good = Верно

encryption-untrusted-no-trusted-authority-vouches-for = Не заслуживает доверия: ни один доверенный центр сертификации не ручается за сертификат

encryption-weak-a-key-in-its-chain-is-too-short = Слабая: ключ в цепочке сертификатов слишком короткий, чтобы ему доверять

encryption-unverified-the-message-doesnt-include-the = Не проверено: в сообщении нет сертификата

encryption-revoked-the-certificate-was-withdrawn = Отозван: сертификат был отозван

encryption-bad-the-signature-doesnt-match = Неверно: подпись не совпадает

encryption-expired = истёк { $date }

encryption-expires = истекает { $date }

encryption-your-key = ваш ключ

encryption-public-key = открытый ключ

encryption-revoked = отозван

encryption-no-name = (без имени)

encryption-revoked-2 = Отозван

encryption-your-key-2 = Ваш ключ

encryption-found-automatically-checked-by-you = Найден автоматически, проверен вами

encryption-found-automatically-not-checked-compare-the = Найден автоматически, не проверен: сравните отпечаток с владельцем ключа

encryption-public-key-2 = Открытый ключ

encryption-remove-expiry = Убрать срок действия

encryption-renew = Продлить…

encryption-show = Показать

encryption-fingerprint = Отпечаток

encryption-check = Проверить…

encryption-remove = Удалить

encryption-no-keys-yet = Ключей пока нет.

encryption-openpgp-keys = Ключи OpenPGP

encryption-import-keys = Добавить ключи

encryption-new-and-renewed-keys-expire = Новые и продлённые ключи действуют:

encryption-import-keys-2 = Импортировать ключи…

encryption-create-a-key = Создать ключ

encryption-share-your-public-key = Поделитесь открытым ключом

encryption-save-public-keys = Сохранить открытые ключи…

encryption-publish-on-keys-openpgp-org = Опубликовать на keys.openpgp.org

encryption-export-for-wkd = Экспортировать для WKD…

encryption-publish-on-keyserver = Опубликовать на сервере ключей…

encryption-ask-for-encrypted-replies = Просить зашифрованные ответы ({ $email })

encryption-find-keys = Поиск ключей

encryption-looking = Поиск…

encryption-find-key = Найти ключ

encryption-import-certificates = Импорт сертификатов

encryption-your-own-p12-pfx-with-the = .p12 или .pfx (с парольной фразой выше), .pem, .crt или .cer.

encryption-import-certificates-2 = Импортировать сертификаты…

encryption-signers = Подписавшие

encryption-certificates-in-this-message = Сертификаты в этом сообщении

encryption-this-message-carries-certificates = { $count ->
        [one] В этом сообщении { $count } сертификат
        [few] В этом сообщении { $count } сертификата
        [many] В этом сообщении { $count } сертификатов
       *[other] В этом сообщении { $count } сертификата
    }

encryption-imported-they-let-you-write-to = После импорта они позволяют писать их владельцам в зашифрованном виде. Импорт ни за что не ручается: сертификат может прислать кто угодно, а подписи с ним считаются надёжными, только если его выдал центр сертификации, которому доверяет ваша система.

encryption-import-certificates-3 = Импортировать сертификаты

encryption-revocation-lists-crl = Списки отзыва (CRL)

encryption-lists-of-withdrawn-certificates-as-your = Отозванные сертификаты, по которым проверяются подписи (.crl или .pem).

encryption-revocation-lists = Списки отзыва

encryption-revoked-3 = Отозвано: { $revoked }

encryption-an-unnamed-issuer = Издатель без названия

encryption-add-revocation-lists = Добавить списки отзыва…

encryption-save-revocation-certificate = Сохранить сертификат отзыва…

encryption-keep-it-somewhere-safe-away-from = Храните его в надёжном месте, подальше от этого устройства. Его импорт, здесь или в любом приложении, навсегда отзывает этот ключ: используйте его, только если ключ утерян или он мог попасть к кому-то ещё.

encryption-autocrypt-setup-message = Установочное сообщение Autocrypt

encryption-your-encryption-key-from-another-mail = Ваш ключ шифрования из другого почтового приложения

encryption-type-the-setup-code-that-app = Введите установочный код, который показало то приложение (36 цифр), чтобы использовать здесь тот же ключ.

encryption-import-key = Импортировать ключ

encryption-import = Импортировать

encryption-isnt-an-armored-key-file = { $path } не является файлом ключа в ASCII-формате.

encryption-imported-keys = { $n ->
        [one] Импортирован { $n } ключ
        [few] Импортировано { $n } ключа
        [many] Импортировано { $n } ключей
       *[other] Импортировано { $n } ключа
    }

encryption-your-key-from-the-other-app = Ваш ключ из другого приложения готов к использованию

encryption-add-an-account-first-the-key = Сначала добавьте учётную запись: ключ создаётся для её адреса.

encryption-your-new-key-is-ready-save = Ваш новый ключ готов. Сохраните открытый ключ, чтобы поделиться им.

encryption-renewed-share-your-public-key-again = Продлён. Поделитесь открытым ключом снова, чтобы другие увидели новую дату.

encryption-the-fingerprints-match-the-key-is = Отпечатки совпадают: ключ проверен

encryption-key-marked-as-checked = Ключ помечен как проверенный

encryption-key-removed = Ключ удалён

encryption-public-key-saved = Открытый ключ сохранён

encryption-revocation-certificate-saved-keep-it-somewhere = Сертификат отзыва сохранён. Храните его в надёжном месте.

encryption-found-the-key-on-keys-openpgp = Ключ найден на keys.openpgp.org

encryption-enter-an-email-address-or-a = Введите адрес электронной почты или отпечаток ключа для поиска.

encryption-no-key-was-found-for = Для { $email } ключ не найден.

encryption-found-the-key-for-on = Ключ для { $email } найден на { $label }

encryption-found-another-key-for-on = На { $label } найден другой ключ для { $email }. Он заменяет прежний.

encryption-imported-certificates = { $n ->
        [one] Импортирован { $n } сертификат
        [few] Импортировано { $n } сертификата
        [many] Импортировано { $n } сертификатов
       *[other] Импортировано { $n } сертификата
    }

encryption-without-an-email-address-an-authoritys = { $skipped ->
        [one] пропущен { $skipped } сертификат без адреса электронной почты (центра сертификации)
        [few] пропущено { $skipped } сертификата без адреса электронной почты (центров сертификации)
        [many] пропущено { $skipped } сертификатов без адреса электронной почты (центров сертификации)
       *[other] пропущено { $skipped } сертификата без адреса электронной почты (центров сертификации)
    }

encryption-imported-and-left-out = { $imported }; { $left_out }

encryption-add = Добавить

encryption-couldnt-be-added = Не удалось добавить { $path }.

encryption-added-revocation = { $n ->
        [one] Добавлен { $n } список отзыва
        [few] Добавлено { $n } списка отзыва
        [many] Добавлено { $n } списков отзыва
       *[other] Добавлено { $n } списка отзыва
    }

encryption-revocation-list-removed = Список отзыва удалён

encryption-certificate-removed = Сертификат удалён

encryption-fingerprint-of = Отпечаток: { $who }

encryption-your-fingerprint = Ваш отпечаток

encryption-check-2 = Проверка: { $who }

encryption-read-it-out-to-people-who = Прочитайте его людям, которые пишут вам в зашифрованном виде, или дайте им отсканировать код, чтобы они знали, что имеющийся у них ключ — ваш.

encryption-ask-them-for-their-fingerprint-in = Попросите у них отпечаток (лично, по телефону или любым способом, кроме этой почты) и сравните. Если они пришлют его вам, вставьте его ниже.

encryption-fingerprint-2 = Отпечаток { $fingerprint }

encryption-qr-code-of-this-keys-fingerprint = QR-код отпечатка этого ключа

encryption-compare = Сравнить

encryption-they-match-compared-in-person = Совпадают (сверено лично)

encryption-no-certificates-yet = Сертификатов пока нет.

encryption-expires-2 = { $who }, { $own ->
        [yes] ваш сертификат
       *[no] сертификат
    }, истекает { $expires }

encryption-issued-by-expires = { $kind } · выдан: { $issuer } · истекает { $expires }

encryption-s-mime-certificates = Сертификаты S/MIME

encryption-standard-v4 = Стандартный (v4)

encryption-modern-v6 = Современный (v6)

encryption-post-quantum-keys-are-readable-by = Постквантовые ключи пока умеют читать немногие почтовые приложения.

encryption-post-quantum = Постквантовый

encryption-cant-encrypt-to-it = Шифрование невозможно: { $algorithm }

encryption-key-type = Тип ключа:

encryption-modern-keys-arent-yet-readable-by = Многие почтовые приложения пока не умеют читать современные ключи.

encryption-out-of-date-since-add-a = устарел с { $d }: добавьте более новый

encryption-next-update = следующее обновление { $d }

encryption-your-certificate-2 = Ваш сертификат

encryption-certificate = Сертификат

encryption-an-unnamed-issuer-2 = издатель без названия

encryption-you-already-have-a-key-for = У вас уже есть ключ для { $email }.

encryption-no-key-with-that-fingerprint-was = Ключ с таким отпечатком не найден.

encryption-the-key-found-couldnt-be-read = Найденный ключ не удалось прочитать.

encryption-you-already-have-a-key-for-2 = У вас уже есть ключ для { $email }, который вы импортировали сами.

encryption-found-key-isnt-the-checked-one = Найденный ключ для { $email } не совпадает с вашим, который проверен. Если их ключ сменился, сначала удалите старый.

encryption-found-key-is-no-use = Найденный ключ для { $email } не подходит для шифрования, поэтому остаётся ваш прежний.

encryption-found-key-is-gnupgs = Найденный ключ для { $email } читают немногие приложения, кроме GnuPG, поэтому остаётся ваш прежний.

encryption-from-autocrypt = Из Autocrypt

encryption-reset-autocrypt = Сбросить Autocrypt

encryption-reset-autocrypt-for = Сбросить Autocrypt для контакта

encryption-reset-autocrypt-caption = Забывает то, что заголовки Autocrypt в письмах контакта сообщили Picacho: предпочитает ли он зашифрованную почту, и ключ, полученный только через Autocrypt. Ключи, которые вы импортировали, нашли на его домене или сервере ключей либо проверили, остаются. Со следующего сообщения всё начнётся заново.

encryption-enter-an-email-address-to-reset = Введите адрес электронной почты, для которого сбросить состояние Autocrypt.

encryption-autocrypt-reset = Autocrypt сброшен для { $email }

encryption-autocrypt-nothing-to-reset = Autocrypt ничего не узнал о { $email }
