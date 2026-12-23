# Picacho по-русски (перевод locales/en; там же комментарии к каждому
# сообщению).

sync-auth-dns-isnt-available = DNS недоступен

sync-auth-dns-didnt-answer-in-time = DNS не ответил вовремя

sync-auth-s-mail-servers-dns-records-fail = Записи DNS почтовых серверов { $domain } не проходят проверку DNSSEC

sync-auth-s-dane-records-fail-dnssec-validation = Записи DANE { $host } не проходят проверку DNSSEC, поэтому почту для { $domain } нельзя доставить безопасно

sync-auth-not-an-address = Не адрес

sync-caldav-the-calendar-server-didnt-list-your = Сервер календаря не перечислил ваши задачи.

sync-caldav-the-server-couldnt-say-when-free = Серверу не удалось определить, когда свободны: { $people }.

sync-caldav-the-servers-answer-couldnt-be-read = Ответ сервера не удалось прочитать.

sync-caldav-the-time-asked-about-ends-before = Запрошенное время заканчивается раньше, чем начинается.

sync-caldav-this-calendar-takes-at-most-guests = Этот календарь принимает не более { $most } гостей на событие.

sync-caldav-this-calendar-doesnt-take-events-at = Этот календарь не принимает события на эту дату.

sync-caldav-this-calendar-takes-at-most-repeats = Этот календарь принимает не более { $most } повторов события. Задайте повторам конец.

sync-caldav-the-event-has-no-identifier = У события нет идентификатора.

sync-caldav-this-event-is-too-large-for = Это событие слишком велико для календаря (не более { $kilobytes } КБ). Сократите его заметки или уберите гостей.

sync-caldav-give-the-calendar-a-name = Дайте календарю название.

sync-caldav-save-the-event-before-attaching-files = Сохраните событие, прежде чем прикреплять файлы.

sync-caldav-this-calendar-server-cant-keep-attachments = Этот сервер календаря не может хранить вложения.

sync-caldav-this-event-has-as-many-attachments = У этого события столько вложений, сколько разрешает сервер ({ $most }).

sync-caldav-this-attachment-isnt-kept-by-the = Это вложение не хранится на сервере календаря.

sync-caldav-this-event-has-no-resource-name = У этого события нет имени ресурса.

sync-caldav-this-calendar-server-cant-show-one-event = Этот сервер календаря не может показывать одно событие в нескольких календарях.

sync-caldav-this-file-is-too-large-to-mb = Этот файл слишком велик, чтобы прикрепить его к событию (не более { $megabytes } МБ).

sync-caldav-this-file-is-too-large-to-kb = Этот файл слишком велик, чтобы прикрепить его к событию (не более { $kilobytes } КБ).

sync-carddav-write-something-to-look-for = Напишите, что искать.

sync-carddav-no-resource-name = У этого контакта нет имени на сервере, по которому его можно переместить.

sync-carddav-give-the-address-book-a-name = Дайте адресной книге название.

sync-carddav-no-address-book-on-the-server = Ни одна адресная книга на сервере не может принимать новые контакты.

sync-carddav-this-contact-is-too-large-for = Этот контакт слишком велик для адресной книги (не более { $kilobytes } КБ). Используйте фото поменьше.

sync-dav-the-servers-answer-couldnt-be-read = Ответ сервера не удалось прочитать.

sync-dav-couldnt-reach = Не удалось связаться с { $host }

sync-dav-the-server-is-out-of-storage = На сервере закончилось место для вашей учётной записи. Освободите его там и повторите попытку.

sync-dav-the-server-didnt-accept-the-user = Сервер не принял имя пользователя и пароль.

sync-dav-this-was-changed-on-the-server = Это тем временем изменили на сервере. Прочитайте его снова и повторите попытку.

sync-dav-the-server-sent-picacho-to-an = Сервер перенаправил Picacho на адрес без шифрования.

sync-dav-the-server-sent-picacho-to-outside = Сервер перенаправил Picacho на { $host }, за пределы его домена; если это верно, введите вместо этого тот адрес.

sync-dav-the-server-redirected-too-many-times = Сервер перенаправлял слишком много раз.

sync-dav-this-server-doesnt-say-where-your = Этот сервер не сообщает, где находятся ваши коллекции.

sync-dav-this-server-cant-say-when-people = Этот сервер не может сообщить, когда люди свободны (нет исходящих расписания).

sync-dav-the-server-refused = Сервер отклонил { $properties }.

sync-dav-the-server-didnt-say-the-saved = Сервер не сообщил ETag сохранённой версии.

sync-dav-the-server-didnt-accept-the-new = Сервер не принял новое имя или цвет.

sync-dav-this-server-has-no-scheduling-inbox = У этого сервера нет входящих расписания.

sync-dav-the-server-has-no-room-for = На сервере нет места для этого вложения.

sync-dav-the-server-didnt-change-the-attachment = Сервер не изменил вложение ({ $status }).

sync-dav-a-copy-or-move-stays-on = Копирование или перемещение выполняется в пределах одного сервера.

sync-dav-the-server-didnt-all-of-it = { $action ->
        [copy] Сервер скопировал не всё.
       *[move] Сервер переместил не всё.
    }

sync-dav-the-server-didnt-say-the-locks = Сервер не сообщил токен блокировки.

sync-dav-someone-else-is-editing-this-on = Кто-то другой изменяет это на сервере. Повторите попытку, когда он закончит.

sync-dav-the-servers-answer-is-too-large = Ответ сервера слишком велик.

sync-dav-the-servers-changes-came-without-a = Изменения сервера пришли без токена синхронизации.

sync-dav-enter-the-servers-address = Введите адрес сервера.

sync-dav-the-servers-address-isnt-valid = Адрес сервера недействителен.

sync-dav-the-servers-address-must-start-with = Адрес сервера должен начинаться с https://.

sync-dav-this-server-doesnt-list-any-for = Этот сервер не перечисляет ничего для вашей учётной записи.

sync-dav-nothing-was-found-on-the-server = На сервере ничего не найдено для вашей учётной записи.

sync-dav-the-server-no-longer-knows-what = Сервер больше не знает, что изменилось с последней синхронизации.

sync-dav-the-server = сервер

sync-dav-another-server = другой сервер

sync-dav-this-file-is-larger-than-the = Этот файл больше, чем принимает сервер календаря.

sync-dav-this-event-has-as-many-attachments = У этого события столько вложений, сколько разрешает сервер.

sync-dav-that-attachment-is-no-longer-on = Этого вложения больше нет у события. Прочитайте его снова.

sync-dav-that-occurrence-isnt-part-of-the = Это вхождение не является частью события.

sync-dav-the-calendar-server-refused-the-attachment = Сервер календаря отклонил вложение.

sync-dav-the-server-doesnt-allow-this-change = Сервер не разрешает это изменение.

sync-dav-another-address = другой адрес

sync-dav-the-server-has-no-such-item = На сервере нет такого элемента (404).

sync-dav-the-server-answered = Сервер ответил: { $status }.

sync-dav-the-server-is-busy-seconds = Сервер занят; повторите попытку через { $seconds ->
        [one] { $seconds } секунду
        [few] { $seconds } секунды
        [many] { $seconds } секунд
       *[other] { $seconds } секунды
    }.

sync-dav-the-server-is-busy-minutes = Сервер занят; повторите попытку через { $minutes ->
        [one] { $minutes } минуту
        [few] { $minutes } минуты
        [many] { $minutes } минут
       *[other] { $minutes } минуты
    }.

sync-dav-the-server-moved-this-to = Сервер переместил это на { $host }.

sync-dsn-status = { $action ->
        [failed] { $recipient }: доставить не удалось.
        [delayed] { $recipient }: доставка задерживается; сервер продолжает попытки.
        [delivered] { $recipient }: доставлено.
        [relayed] { $recipient }: передано серверу, который не сообщает о доставке.
        [expanded] { $recipient }: доставлено и передано на другие адреса.
        [transferred] { $recipient }: передано другому серверу, отслеживающему почту.
        [opaque] { $recipient }: неизвестно, дошло ли до этого сервера; он не сообщает.
       *[other] { $recipient }: статус неизвестен.
    }

sync-dsn-status-why = { $action ->
        [failed] { $recipient }: доставить не удалось: { $why }.
       *[delayed] { $recipient }: доставка задерживается; сервер продолжает попытки: { $why }.
    }

sync-fido-proton-didnt-say-which-security-keys = Proton не сообщил, какие ключи безопасности использовать.

sync-fido-proton-sent-no-challenge = Proton не прислал запрос проверки.

sync-fido-proton-didnt-name-itself-for-the = Proton не назвал себя для ключа.

sync-fido-proton-asked-for-a-security-key = Proton запросил ключ безопасности для { $rp_id }, который не является Proton.

sync-fido-this-security-key-is-locked-after = Этот ключ безопасности заблокирован после слишком многих неверных PIN-кодов. Отключите его и подключите снова либо сбросьте.

sync-fido-the-security-key-wasnt-touched-in = К ключу безопасности не прикоснулись вовремя. Повторите попытку.

sync-fido-using-the-security-key-was-cancelled = Использование ключа безопасности отменено.

sync-fido-picacho-isnt-allowed-to-use-bluetooth = Picacho здесь не разрешено использовать Bluetooth или ключи безопасности USB. Разрешите это в системных настройках и повторите попытку.

sync-fido-a-passkey-on-another-device-needs = Ключу доступа на другом устройстве нужен включённый Bluetooth, здесь и там, чтобы понять, что он рядом. Включите Bluetooth (и разрешите Picacho его использовать в «Настройки → Конфиденциальность и безопасность → Bluetooth») либо используйте ключ безопасности.

sync-fido-a-passkey-on-a-phone-needs = Ключу доступа на телефоне нужен включённый Bluetooth на этом компьютере, чтобы понять, что телефон рядом. Включите Bluetooth либо используйте ключ безопасности.

sync-fido-that-key-or-passkey-isnt-registered = Этот ключ или ключ доступа не зарегистрирован в этой учётной записи Proton. Используйте другой либо код из приложения-аутентификатора.

sync-fido-the-connection-to-the-security-key = Соединение с ключом безопасности потеряно. Держите его на месте, пока всё не завершится, и повторите попытку.

sync-fido-the-security-key-or-passkey-didnt = Ключ безопасности или ключ доступа не сработал ({ $error }).

sync-fido-windows-hello-isnt-available-on-this = Windows Hello недоступна в этой версии Windows.

sync-fido-that-security-key-couldnt-be-used = Этот ключ безопасности не удалось использовать. Держите его на месте, пока всё не завершится, либо попробуйте другой.

sync-fido-no-security-key-was-found-plug = Ключ безопасности не найден. Подключите его и повторите попытку.

sync-fido-flatpak-cant-see-security-keys = Ключ безопасности не найден: этот Flatpak не видит ключи безопасности USB, пока вы не разрешите ему видеть ваши устройства. Выполните `flatpak override --user --device=all tech.pinal.picacho`, снова запустите Picacho и повторите попытку.

sync-fido-sign-in-cancelled = Вход отменён.

sync-fido-your-phone-didnt-connect-in-time = Телефон не подключился вовремя. Повторите попытку с включённым Bluetooth на обоих устройствах.

sync-fido-proton-named-itself-oddly-for-the = Proton назвал себя для ключа странным образом.

sync-fido-windows-hello-stopped-unexpectedly = Windows Hello неожиданно остановилась ({ $error }).

sync-fido-that-security-key-couldnt-be-used-2 = Этот ключ безопасности не удалось использовать. Держите его на месте, пока всё не завершится, либо попробуйте другой.

sync-fido-use-a-security-key = Использовать ключ безопасности

sync-fido-use-a-passkey = Использовать ключ доступа

sync-fido-use-a-passkey-on-another-device = Использовать ключ доступа на другом устройстве

sync-fido-use-a-passkey-on-your-phone = Использовать ключ доступа на телефоне

sync-fido-use-a-passkey-or-security-key = Использовать ключ доступа или ключ безопасности

sync-fido-connecting-to-your-phone = Подключение к телефону…

sync-fido-confirm-the-sign-in-on-your = Подтвердите вход на телефоне.

sync-fido-talking-to-your-phone = Обмен данными с телефоном…

sync-fido-that-pin-isnt-right-enter-your = Неверный PIN-код. Введите PIN-код вашего ключа безопасности.

sync-fido-this-security-key-has-a-pin = У этого ключа безопасности есть PIN-код. Введите его, чтобы использовать ключ.

sync-fido-that-pin-isnt-the-right-length = PIN-код неверной длины. Введите PIN-код вашего ключа безопасности.

sync-fido-plug-in-your-security-key-or = Подключите ключ безопасности или включите NFC, чтобы приложить его к телефону…

sync-fido-plug-in-your-security-key = Подключите ключ безопасности…

sync-fido-keep-holding-your-security-key = Продолжайте держать ключ безопасности…

sync-fido-that-security-key-couldnt-be-used-3 = Этот ключ безопасности не удалось использовать.

sync-fido-the-security-key-didnt-sign-in = Ключ безопасности не выполнил вход.

sync-forwarding-enter-the-servers-address-like-https = Введите адрес сервера, например https://…

sync-forwarding-the-server-must-use-https = Сервер должен использовать https://.

sync-forwarding-enter-an-api-key = Введите ключ API.

sync-forwarding-the-api-key-has-a-line = В ключе API есть перевод строки.

sync-forwarding-could-not-reach = Не удалось связаться с { $label }

sync-forwarding-did-not-accept-the-api-key = { $label } не принял ключ API. Проверьте его и повторите попытку.

sync-forwarding-answered = { $label } ответил: { $status }{ $detail }

sync-forwarding-sent-a-reply-picacho-cant-read = { $label } прислал ответ, который Picacho не может прочитать

sync-forwarding-firefox-relay-sent-an-unexpected-reply = Firefox Relay прислал неожиданный ответ

sync-forwarding-simplelogin-wont-make-more-aliases-on = SimpleLogin не создаст больше псевдонимов на этом тарифе.

sync-forwarding-simplelogin-no-longer-offers-that-domain = SimpleLogin больше не предлагает этот домен. Выберите другой.

sync-forwarding-simplelogin-has-no-mailbox-to-forward = В SimpleLogin нет почтового ящика, на который можно переслать псевдоним

sync-forwarding-the-new-alias-was-made-but = Новый псевдоним создан, но его адреса в ответе не было

sync-forwarding-answered-2 = { $label } ответил: { $status }

sync-forwarding-simplelogin-did-not-change-the-alias = SimpleLogin не изменил псевдоним

sync-forwarding-only-simplelogin-has-reverse-aliases = Обратные псевдонимы есть только у SimpleLogin

sync-forwarding-listing-the-reverse-aliases-failed = Не удалось получить список обратных псевдонимов

sync-forwarding-only-simplelogin-lists-an-aliass-activity = Активность псевдонима перечисляет только SimpleLogin

sync-forwarding-reading-the-aliass-activity-failed = Не удалось прочитать активность псевдонима

sync-forwarding-only-simplelogin-contacts-can-be-blocked = Блокировать можно только контакты SimpleLogin

sync-forwarding-simplelogin-did-not-say-whether-the = SimpleLogin не сообщил, заблокирован ли контакт

sync-forwarding-only-simplelogin-contacts-can-be-deleted = Удалять можно только контакты SimpleLogin

sync-forwarding-simplelogin-did-not-give-an-address = SimpleLogin не выдал адрес для контакта

sync-forwarding-firefox-relay-aliases-have-no-display = У псевдонимов Firefox Relay нет отображаемого имени

sync-forwarding-firefox-relay-aliases-cant-be-pinned = Псевдонимы Firefox Relay нельзя закрепить

sync-forwarding-an-alias-needs-somewhere-to-forward = Псевдониму нужно место, куда пересылать.

sync-forwarding-firefox-relay-forwards-to-your-accounts = Firefox Relay пересылает на адрес вашей учётной записи

sync-forwarding-only-simplelogin-encrypts-forwarded-mail-per = Шифрует пересылаемую почту для каждого псевдонима только SimpleLogin

sync-forwarding-simplelogin-did-not-give-an-address-2 = SimpleLogin не выдал адрес для написания { $contact }

sync-gss-kerberos-sign-in-failed-get-a = Не удалось войти через Kerberos: { $detail }. Сначала получите билет для вашей области (kinit или войдите в свой домен), затем повторите попытку.

sync-gss-this-computer-has-no-kerberos-gss = На этом компьютере нет библиотеки Kerberos (GSS-API){ $detail }. Установите пакет Kerberos вашей системы (krb5 или heimdal).

sync-gss-the-kerberos-library-lacks = В библиотеке Kerberos нет { $function }

sync-gss-the-kerberos-library-doesnt-name-host = Библиотека Kerberos не называет службы на основе хоста

sync-gss-the-kerberos-library-has-no-host = В библиотеке Kerberos нет типа имени службы на основе хоста.

sync-gss-the-kerberos-sign-in-was-already = Вход через Kerberos уже был завершён.

sync-gss-the-servers-kerberos-answer-was-replayed = Ответ Kerberos сервера повторён или пришёл не по порядку; вход не выполнен.

sync-gss-the-server-didnt-prove-it-is = Сервер не доказал, что он именно та служба, за которую себя выдаёт (нет взаимной аутентификации Kerberos); вход не выполнен.

sync-gss-the-kerberos-sign-in-has-no = У входа через Kerberos нет защиты целостности; вход не выполнен.

sync-gss-the-kerberos-sign-in-isnt-complete = Вход через Kerberos не завершён.

sync-gss-the-servers-kerberos-message-couldnt-be = Сообщение Kerberos сервера не удалось прочитать: { $error }

sync-gss-picacho-couldnt-sign-its-kerberos-answer = Picacho не удалось подписать свой ответ Kerberos: { $error }

sync-gss-the-servers-kerberos-message-couldnt-be-2 = Сообщение Kerberos сервера не удалось прочитать (SSPI { $status }).

sync-gss-the-servers-kerberos-message-couldnt-be-3 = Сообщение Kerberos сервера не удалось прочитать.

sync-gss-picacho-couldnt-sign-its-kerberos-answer-2 = Picacho не удалось подписать свой ответ Kerberos (SSPI { $status }).

sync-gss-kerberos-sign-in-isnt-available-on = Вход через Kerberos недоступен на телефонах и планшетах.

sync-gss-windows-has-no-kerberos-credentials-for = У Windows нет учётных данных Kerberos для вас (SSPI { $status })

sync-gss-sspi-refused = SSPI отклонил ({ $status })

sync-ical-this-invitation-has-no-identifier-to = У этого приглашения нет идентификатора, на который можно ответить.

sync-ical-this-invitation-doesnt-say-who-to = В этом приглашении не указано, кому отвечать.

sync-ical-the-time-proposed-ends-before-it = Предложенное время заканчивается раньше, чем начинается.

sync-ical-accepted = Принято

sync-ical-tentatively-accepted = Принято предварительно

sync-ical-declined = Отклонено

sync-ical-invitation = Приглашение

sync-ical-delegated = Делегировано

sync-ical-completed = Завершено

sync-ical-in-progress = В процессе
sync-ical-failed = Не выполнена

sync-ical-join = Присоединиться
sync-ical-join-meeting = Подключиться к встрече
sync-ical-join-service = Подключиться: { $service }

sync-ical-where = Где

sync-ical-categories = Категории

sync-ical-privacy = Конфиденциальность

sync-ical-confidential = Конфиденциально

sync-ical-private = Личное

sync-ical-min-before = { $how ->
        [email] письмо за { $minutes } мин
        [sound] звук за { $minutes } мин
       *[other] напоминание за { $minutes } мин
    }

sync-ical-min-after = { $how ->
        [email] письмо через { $minutes } мин после
        [sound] звук через { $minutes } мин после
       *[other] напоминание через { $minutes } мин после
    }

sync-ical-more-every-min = { $reminder }, ещё { $repeat } раз с интервалом { $minutes } мин

sync-ical-reminders = Напоминания

sync-ical-all-day = { $date }, весь день

sync-ical-every = { $unit ->
        [day] { $interval ->
            [1] Каждый день
            [one] Каждые { $interval } день
            [few] Каждые { $interval } дня
            [many] Каждые { $interval } дней
           *[other] Каждые { $interval } дня
        }
        [week] { $interval ->
            [1] Каждую неделю
            [one] Каждые { $interval } неделю
            [few] Каждые { $interval } недели
            [many] Каждые { $interval } недель
           *[other] Каждые { $interval } недели
        }
        [month] { $interval ->
            [1] Каждый месяц
            [one] Каждые { $interval } месяц
            [few] Каждые { $interval } месяца
            [many] Каждые { $interval } месяцев
           *[other] Каждые { $interval } месяца
        }
       *[year] { $interval ->
            [1] Каждый год
            [one] Каждые { $interval } год
            [few] Каждые { $interval } года
            [many] Каждые { $interval } лет
           *[other] Каждые { $interval } года
        }
    }

sync-ical-month-name = { $month ->
        [1] январе
        [2] феврале
        [3] марте
        [4] апреле
        [5] мае
        [6] июне
        [7] июле
        [8] августе
        [9] сентябре
        [10] октябре
        [11] ноябре
       *[12] декабре
    }

sync-ical-in-months = в { $months }

sync-ical-on-the-nth-kind-of-day = в { $pos ->
        [-1] последний
        [1] первый
        [2] второй
        [3] третий
        [4] четвёртый
       *[other] { $pos }-й
    } { $kind ->
        [weekday] будний день
       *[weekend] выходной день
    }

sync-ical-weekday-name = { $day ->
        [0] понедельник
        [1] вторник
        [2] среда
        [3] четверг
        [4] пятница
        [5] суббота
       *[6] воскресенье
    }

sync-ical-nth-weekday = { $pos ->
        [0] { $day }
        [-1] { $day } (последний)
        [1] { $day } (1-й)
        [2] { $day } (2-й)
        [3] { $day } (3-й)
        [4] { $day } (4-й)
       *[other] { $day } (№ { $pos })
    }

sync-ical-month-day = { $kind ->
        [last] последний день
        [before-end] за { $before_end } дн. до конца
       *[day] { $day }-е число
    }

sync-ical-on-days = дни: { $days }

sync-ical-times = { $count ->
        [one] { $count } раз
        [few] { $count } раза
        [many] { $count } раз
       *[other] { $count } раза
    }

sync-ical-until = до { $date }

sync-ical-repeat-detail = { $repeat }, { $detail }

sync-ical-repeat-end = { $repeat }, { $end }

sync-imap-imap-tls-handshake-failed = Не удалось выполнить рукопожатие IMAP TLS: { $error }

sync-imap-doesnt-offer-kerberos-sign-in-auth = { $host } не предлагает вход через Kerberos (AUTH=GSSAPI). Выключите Kerberos для этой учётной записи, чтобы использовать пароль.

sync-imap-offers-no-sign-in-method-picacho = { $host } не предлагает способа входа, который поддерживает Picacho.

sync-imap-imap-authentication-failed = Не удалась аутентификация IMAP
sync-imap-session-cant-send-command = Не удалось отправить эту команду серверу.
sync-imap-session-idle-refused = Сервер отказался ждать новую почту (IDLE).
sync-imap-session-cant-send-sign-in = Не удалось отправить этому серверу имя для входа или пароль.
sync-imap-session-sign-in-too-many-steps = Вход занял слишком много шагов.

sync-imap-the-server-refused-the-token = Сервер отклонил токен ({ $reason })

sync-imap-imap-server-rejected-connection = Сервер IMAP отклонил подключение

sync-imap-the-imap-server-refused-capability = Сервер IMAP отклонил CAPABILITY

sync-imap-the-imap-servers-reply-is-too = Ответ сервера IMAP слишком длинный

sync-imap-the-imap-server-closed-the-connection = Сервер IMAP закрыл соединение

sync-imap-is-no-longer-on-the-server = «{ $name }» больше нет на сервере.

sync-imap-is-one-of-the-mailboxs-standard = «{ $name }» — одна из стандартных папок почтового ящика, её нельзя удалить.

sync-imap-has-folders-inside-it-delete-those = Внутри «{ $name }» есть папки. Сначала удалите их.

sync-imap-enter-a-name-for-the-folder = Введите название папки.

sync-imap-folder-names-cant-contain-line-breaks = Названия папок не могут содержать переводы строк и управляющие символы.

sync-imap-folder-names-cant-contain-or = Названия папок не могут содержать * или %.

sync-imap-folder-names-cant-contain = Названия папок не могут содержать «{ $delimiter }».

sync-imap-that-folder-name-is-too-long = Это название папки слишком длинное.

sync-imap-is-the-name-of-a-standard = «{ $label }» — название стандартной папки. Выберите другое.

sync-imap-theres-already-a-folder-named-there = Папка «{ $label }» там уже есть.

sync-imap-is-no-longer-on-the-server-2 = «{ $folder }» больше нет на сервере.

sync-imap-folders-cant-be-made-inside = Внутри «{ $folder }» нельзя создавать папки.

sync-imap-the-server-doesnt-allow-folders-inside = Сервер не разрешает папки внутри «{ $folder }».

sync-imap-is-one-of-the-mailboxs-standard-2 = «{ $folder }» — одна из стандартных папок почтового ящика, её нельзя переименовать.

sync-imap-all-mail-is-not-a-folder = «Вся почта» — не папка на сервере.

sync-imap-the-server-has-no-folder = На сервере нет папки «{ $label }».

sync-imap-invalid-imap-starttls-response = Недопустимый ответ IMAP STARTTLS

sync-imap-imap-starttls-was-rejected-credentials-were = IMAP STARTTLS отклонён; ваш пароль не отправлялся

sync-imap-unexpected-data-following-starttls = Неожиданные данные после STARTTLS

sync-imap-rights-are-written-as-letters-rfc = Права записываются буквами (RFC 4314 §2.1), например «lrs».

sync-imap-enter-a-name-for-the-label = Введите название метки.

sync-imap-labels-on-this-server-cant-contain = Метки на этом сервере не могут содержать пробелы, диакритические знаки и ( ) {"{"} {"}"} % * " \ ]. Попробуйте «{ $suggestion }».

sync-imap-is-used-by-mail-apps-themselves = «{ $label }» используется самими почтовыми приложениями. Выберите другое название.

sync-imap-is-one-of-gmails-own-labels = «{ $label }» — одна из собственных меток Gmail.

sync-imap-invalid-mailbox-name-from-the-server = Недопустимое имя почтового ящика от сервера

sync-imap-the-server-did-not-supply-a = Сервер не прислал допустимый UIDVALIDITY; почта здесь сохранена.

sync-imap-invalid-imap-fetch = Недопустимый IMAP FETCH

sync-imap-invalid-imap-response = Недопустимый ответ IMAP

sync-imap-the-message-is-too-large-for = Сообщение слишком велико для этого сервера.

sync-imap-a-folder-with-that-name-already = Папка с таким названием уже существует.

sync-imap-that-folder-doesnt-exist-on-the = Этой папки больше нет на сервере.

sync-imap-the-folder-doesnt-exist-on-the = Папки нет на сервере; сначала создайте её.

sync-imap-this-account-isnt-allowed-to-do = Этой учётной записи здесь это не разрешено.

sync-imap-someone-or-something-else-is-using = Кто-то или что-то другое сейчас использует эту папку; повторите попытку чуть позже.

sync-imap-the-server-cant-do-that-its = Сервер не может этого сделать (его правила не позволяют).

sync-imap-that-goes-past-one-of-the = Это выходит за один из лимитов сервера.

sync-imap-some-of-those-messages-were-deleted = Некоторые из этих сообщений тем временем удалены.

sync-imap-the-server-says-that-folder-is = Сервер сообщает, что эта папка повреждена; обратитесь к его администратору.

sync-imap-the-server-failed-try-again-later = Сбой сервера; повторите попытку позже.

sync-imap-the-server-wants-an-encrypted-connection = Для этого сервер требует зашифрованное соединение.

sync-imap-the-server-asks-you-to-contact = Сервер просит обратиться к его администратору.

sync-imap-delete-the-folders-inside-it-first = Сначала удалите папки внутри неё.

sync-imap-that-folder-can-only-be-read = Эту папку можно только читать, но не изменять.

sync-imap-this-folder-cant-keep-message-numbers = Эта папка не может хранить номера сообщений; она может быть прочитана заново целиком.

sync-imap-the-server-cant-search-for-text = Сервер не может искать текст в этом алфавите.

sync-imap-ext-the-server-only-accepts-utf-8 = Сервер принимает только сеансы UTF-8 и отказался включить его.

sync-imap-ext-the-server-only-accepts-utf-8-2 = Сервер принимает только сеансы UTF-8 и не включил его.

sync-imap-ext-invalid-imap-sequence-set = Недопустимый набор последовательностей IMAP

sync-imap-ext-invalid-imap-uid-0 = Недопустимый UID IMAP 0

sync-imap-ext-the-servers-search-result-is-too = Результат поиска сервера слишком велик

sync-imap-ext-invalid-imap-search = Недопустимый поиск IMAP

sync-imap-ext-invalid-imap-uid-in-search-response = Недопустимый UID IMAP в ответе на поиск

sync-imap-ext-invalid-imap-sort-response = Недопустимый ответ IMAP SORT

sync-imap-ext-invalid-imap-thread-response = Недопустимый ответ IMAP THREAD

sync-imap-ext-invalid-metadata-entry = Недопустимая запись METADATA

sync-imap-ext-the-server-didnt-describe-this-messages = Сервер не описал части этого сообщения.

sync-imap-ext-invalid-imap-section = Недопустимый раздел IMAP

sync-imap-ext-this-part-is-larger-than-picacho = Эта часть больше, чем Picacho загружает ({ $megabytes } МБ).

sync-imap-ext-the-message-no-longer-exists-on = Сообщения больше нет на сервере

sync-imap-ext-the-server-named-an-invalid-transfer = Сервер указал недопустимую кодировку передачи.

sync-imap-ext-this-connection-cant-send-text-with = Это подключение не может отправлять текст с диакритическими знаками в поиск сервера.

sync-imap-extra-this-connection-cant-send-this-note = Это подключение не может отправить на сервер заметку из нескольких строк или с диакритическими знаками.

sync-jmap-the-jmap-server-sent-picacho-on = Сервер JMAP перенаправил Picacho на { $target } без https://, поэтому переход не выполнен.

sync-jmap-the-jmap-server-sent-picacho-on-2 = Сервер JMAP перенаправил Picacho на { $target }; введите его вместо этого как сервер.

sync-jmap-jmap-failed = { $what ->
        [sign-in] Не удался вход JMAP
        [download] Не удалась загрузка JMAP
        [upload] Не удалась выгрузка JMAP
        [event-stream] Не удался поток событий JMAP
       *[request] Не удался запрос JMAP
    }

sync-jmap-the-jmap-server-answered = Сервер JMAP ответил { $status }: { $detail }

sync-jmap-enter-your-password-or-api-token = Введите пароль или токен API.

sync-jmap-your-sign-in-expired-reconnect-the = Срок действия вашего входа истёк. Подключите учётную запись заново.

sync-jmap-the-jmap-server-redirected-without-saying = Сервер JMAP выполнил перенаправление, не сказав куда.

sync-jmap-the-jmap-server-didnt-accept-the = Сервер JMAP не принял вход. Проверьте пароль или используйте токен API, если сервер его требует.

sync-jmap-doesnt-offer-jmap-no-well-known = { $host } не предоставляет JMAP (нет /.well-known/jmap).

sync-jmap-couldnt-read-the-jmap-servers-session = Не удалось прочитать сеанс сервера JMAP.

sync-jmap-the-jmap-servers-session-isnt-json = Сеанс сервера JMAP — не JSON, который Picacho может прочитать.

sync-jmap-the-jmap-server-redirected-too-many = Сервер JMAP перенаправлял слишком много раз.

sync-jmap-this-jmap-server-doesnt-offer-mail = Этот сервер JMAP не предоставляет почту.

sync-jmap-this-jmap-account-has-no-mail = В этой учётной записи JMAP нет почты.

sync-jmap-this-shared-mail-account-is-no = Эта общая почтовая учётная запись больше не предоставлена вам.

sync-jmap-the-jmap-session-has-no = В сеансе JMAP нет { $key }.

sync-jmap-the-jmap-sessions-isnt-an-address = { $key } в сеансе JMAP не является адресом.

sync-jmap-the-jmap-servers-doesnt-use-https = { $key } сервера JMAP не использует https://.

sync-jmap-this-jmap-server-takes-only-method = { $max_calls ->
        [one] Этот сервер JMAP принимает одновременно только { $max_calls } вызов метода.
        [few] Этот сервер JMAP принимает одновременно только { $max_calls } вызова методов.
        [many] Этот сервер JMAP принимает одновременно только { $max_calls } вызовов методов.
       *[other] Этот сервер JMAP принимает одновременно только { $max_calls } вызова методов.
    }

sync-jmap-this-request-is-larger-than-the = Этот запрос больше, чем принимает сервер JMAP (не более { $max_request } байт).

sync-jmap-the-jmap-server-no-longer-accepts = Сервер JMAP больше не принимает вход.

sync-jmap-couldnt-read-the-jmap-servers-reply = Не удалось прочитать ответ сервера JMAP.

sync-jmap-the-jmap-servers-reply-isnt-json = Ответ сервера JMAP — не JSON.

sync-jmap-the-jmap-servers-reply-has-no = В ответе сервера JMAP нет ответов на методы.

sync-jmap-the-jmap-server-didnt-answer = Сервер JMAP не ответил на { $name }.

sync-jmap-the-jmap-servers-mailboxes-arent-in = Почтовые ящики сервера JMAP представлены не в том виде, который Picacho может прочитать.

sync-jmap-this-server-takes-folder-names-of = Этот сервер принимает названия папок длиной до { $max_size_mailbox_name } байт.

sync-jmap-this-server-makes-new-folders-only = Этот сервер создаёт новые папки только внутри других.

sync-jmap-you-may-not-make-folders-inside = Вам нельзя создавать папки внутри «{ $name }».

sync-jmap-this-server-takes-folders-only-deep = Этот сервер принимает папки вложенностью не более { $most }.

sync-jmap-the-server-didnt-make-the-folder = Сервер не создал папку: { $error }

sync-jmap-the-server-didnt-say-which-folder = Сервер не сообщил, какую папку он создал.

sync-jmap-you-may-not-the-folder = { $what ->
        [rename] Вам нельзя переименовывать папку «{ $name }».
        [move] Вам нельзя перемещать папку «{ $name }».
       *[subscribe] Вам нельзя подписываться на папку «{ $name }».
    }

sync-jmap-the-server-didnt-the-folder = { $what ->
        [rename] Сервер не переименовал папку: { $error }
        [move] Сервер не переместил папку: { $error }
       *[subscribe] Сервер не оформил подписку на папку: { $error }
    }

sync-jmap-you-may-not-delete-the-folder = Вам нельзя удалять папку «{ $name }».

sync-jmap-the-folder-still-has-mail-in = В папке ещё есть почта. Сначала переместите или удалите её.

sync-jmap-the-folder-has-folders-inside-it = Внутри папки есть папки. Сначала удалите их.

sync-jmap-the-server-didnt-delete-the-folder = Сервер не удалил папку: { $error }

sync-jmap-the-jmap-server-didnt-answer-the = Сервер JMAP не ответил на запрос.

sync-jmap-the-jmap-servers-messages-arent-in = Сообщения сервера JMAP представлены не в том виде, который Picacho может прочитать.

sync-jmap-you-may-not-put-messages-in = Вам нельзя помещать сообщения в папку «{ $name }».

sync-jmap-the-server-didnt-change = Сервер не изменил сообщения ({ $count }): { $reasons }

sync-jmap-the-server-didnt-delete = Сервер не удалил сообщения ({ $count }): { $reasons }

sync-jmap-message-no-longer-exists-on-the = Сообщения больше нет на сервере

sync-jmap-message-exceeds-the-download-limit = Сообщение превышает ограничение на загрузку.

sync-jmap-jmap-download-failed = Не удалась загрузка JMAP

sync-jmap-the-jmap-download-address-isnt-an = Адрес загрузки JMAP не является адресом.

sync-jmap-the-jmap-server-redirected-the-download = Сервер JMAP перенаправил загрузку, не сказав куда.

sync-jmap-the-jmap-server-redirected-the-download-2 = Сервер JMAP перенаправил загрузку на адрес, не использующий https://.

sync-jmap-the-jmap-server-redirected-the-download-3 = Сервер JMAP перенаправлял загрузку слишком много раз.

sync-jmap-the-message-is-larger-than-the = Сообщение больше, чем принимает сервер.

sync-jmap-couldnt-read-the-jmap-servers-answer = Не удалось прочитать ответ сервера JMAP на выгрузку.

sync-jmap-the-jmap-uploads-reply-isnt-json = Ответ на выгрузку JMAP — не JSON.

sync-jmap-the-jmap-server-didnt-say-where = Сервер JMAP не сообщил, куда попала выгрузка.

sync-jmap-this-server-keeps-a-message-in = { $most ->
        [one] Этот сервер хранит сообщение не более чем в { $most } папке.
       *[other] Этот сервер хранит сообщение не более чем в { $most } папках.
    }

sync-jmap-the-attachments-are-larger-than-this = Вложения больше, чем отправляет этот сервер (не более { $megabytes } МБ).

sync-jmap-this-jmap-server-doesnt-send-mail = Этот сервер JMAP не отправляет почту.

sync-jmap-the-jmap-servers-identities-arent-in = Профили отправителя сервера JMAP представлены не в том виде, который Picacho может прочитать.

sync-jmap-this-jmap-server-cant-promise-this = Этот сервер JMAP не может гарантировать, что это сообщение останется зашифрованным на всём пути (он не поддерживает REQUIRETLS), поэтому оно не отправлено. Выключите «Требовать шифрование при передаче» («Настройки → Отправка»), чтобы всё равно отправить его.

sync-jmap-this-jmap-server-cant-hold-a = Этот сервер JMAP не может так долго держать сообщение перед отправкой.

sync-jmap-the-time-to-send-is-out = Время отправки вне допустимого диапазона.

sync-jmap-the-account-has-neither-a-drafts = В учётной записи нет ни черновиков, ни отправленных, откуда можно отправлять.

sync-jmap-the-jmap-server-didnt-answer-the-2 = Сервер JMAP не ответил на отправку.

sync-jmap-the-server-didnt-send-the-message = Сервер не отправил сообщение.

sync-jmap-the-server-didnt-send-the-message-2 = Сервер не отправил сообщение: { $error }

sync-jmap-the-server-didnt-say-whether-it = Сервер не сообщил, отправил ли он сообщение.

sync-jmap-the-server-kept-its-record-of = Сервер сохранил запись об отправке: { $error }

sync-jmap-the-server-couldnt-take-the-message = Сервер не смог отозвать сообщение: { $error }

sync-jmap-the-server-didnt-change-the-sending = Сервер не изменил адрес отправителя: { $error }

sync-jmap-the-server-doesnt-let-this-account = Сервер не позволяет этой учётной записи отправлять от имени { $email }.

sync-jmap-the-server-didnt-add-the-sending = Сервер не добавил адрес отправителя: { $error }

sync-jmap-the-server-didnt-say-which-sending = Сервер не сообщил, какой адрес отправителя он добавил.

sync-jmap-the-server-didnt-remove-the-sending = Сервер не удалил адрес отправителя: { $error }

sync-jmap-the-jmap-servers-reading-of-the = Разбор сообщения сервером JMAP представлен не в том виде, который Picacho может прочитать.

sync-jmap-the-server-didnt-take-the-data = Сервер не принял данные: { $error }

sync-jmap-the-server-didnt-say-where-it = Сервер не сообщил, где он сохранил данные.

sync-jmap-the-servers-data-isnt-base64 = Данные сервера не в формате base64.

sync-jmap-the-servers-data-doesnt-match-its = Данные сервера не совпадают с их контрольной суммой; они были изменены по пути.

sync-jmap-this-jmap-server-cant-send-read = Этот сервер JMAP не может отправлять уведомления о прочтении.

sync-jmap-the-server-didnt-send-the-read = Сервер не отправил уведомление о прочтении: { $error }

sync-jmap-the-jmap-servers-away-reply-isnt = Автоответ сервера JMAP на время отсутствия представлен не в том виде, который Picacho может прочитать.

sync-jmap-this-jmap-server-doesnt-offer-an = Этот сервер JMAP не предоставляет автоматический ответ на время отсутствия.

sync-jmap-the-server-didnt-save-the-away = Сервер не сохранил автоответ: { $error }

sync-jmap-this-jmap-server-doesnt-push-changes = Этот сервер JMAP не присылает изменения.

sync-jmap-the-jmap-event-stream-answered = Поток событий JMAP ответил { $status }.

sync-jmap-the-jmap-event-stream-sent-more = Поток событий JMAP прислал больше, чем может быть в одном событии.

sync-jmap-this-jmap-server-doesnt-offer-server = Этот сервер JMAP не предоставляет серверные фильтры (JMAP for Sieve Scripts).

sync-jmap-the-jmap-servers-filter-scripts-arent = Скрипты фильтров сервера JMAP представлены не в том виде, который Picacho может прочитать.

sync-jmap-these-filters-are-larger-than-the = Эти фильтры больше, чем хранит сервер (не более { $most } байт). Удалите несколько правил.

sync-jmap-this-server-takes-filter-names-of = Этот сервер принимает названия фильтров длиной до { $most } байт.

sync-jmap-the-filter-server-rejected-the-filters = Сервер фильтров отклонил фильтры: { $error }

sync-jmap-the-server-keeps-at-most-filter = Сервер хранит не более { $most } скриптов фильтров, и столько уже есть. Сначала удалите один.

sync-jmap-the-server-didnt-save-the-filters = Сервер не сохранил фильтры: { $error }

sync-jmap-the-server-didnt-take-the-message = Сервер не принял сообщение: { $error }

sync-jmap-the-server-didnt-say-where-the = Сервер не сообщил, куда попало сообщение.

sync-jmap-the-jmap-server-didnt-answer-2 = Сервер JMAP не ответил на { $method }.

sync-jmap-another-server = другой сервер

sync-jmap-couldnt-reach-the-jmap-server = Не удалось связаться с сервером JMAP: { $error }

sync-jmap-the-server-didnt-copy-message = Сервер не скопировал сообщение { $id }: { $error }

sync-jmap-the-jmap-event-stream-went-silent = Поток событий JMAP замолчал.

sync-jmap-the-jmap-server-is-limiting-requests = Сервер JMAP ограничивает запросы ({ $status }); фоновая синхронизация некоторое время ждёт.

sync-jmap-the-jmap-server-refused-the-request = Сервер JMAP отклонил запрос

sync-jmap-the-jmap-server-refused-method = Сервер JMAP отклонил { $method }

sync-jmap-this-account-is-shared-with-you = Эта учётная запись предоставлена вам только для чтения, поэтому её нельзя изменить ({ $method }).

sync-jmap-the-jmap-server-cant-say-what = Сервер JMAP не может сообщить, что изменилось ({ $method }), поэтому всё читается заново.

sync-jscal-this-jmap-server-has-no-calendars = На этом сервере JMAP нет календарей.

sync-jscal-this-jmap-server-doesnt-keep-those = Этот сервер JMAP их не хранит.

sync-jscal-only-calendars-and-address-books-are = Таким способом предоставляется доступ только к календарям, спискам задач и адресным книгам.

sync-jscal-the-server-didnt-share-it = Сервер не предоставил доступ: { $error }

sync-jscal-this-jmap-server-has-no-directory = На этом сервере JMAP нет каталога людей.

sync-jscal-this-jmap-server-doesnt-share = Этот сервер JMAP не предоставляет доступ к календарям, спискам задач и адресным книгам: у него нет каталога людей.

sync-jscal-not-an-id-the-server-gave = Это не идентификатор, выданный этим сервером.

sync-jscal-address-books-have-no-free-busy = Адресные книги предоставляются для чтения или для чтения и записи; «свободен/занят» относится к календарям.

sync-jscal-the-server-no-longer-has-it = Сервер больше его не хранит. Прочитайте календари или адресные книги снова.

sync-jscal-its-yours-already = Он уже ваш: предоставьте доступ кому-то другому.

sync-jscal-the-server-didnt-change-the-event = Сервер не изменил событие: { $error }

sync-jscal-the-server-didnt-add-the-event = Сервер не добавил событие: { $error }

sync-jscal-the-server-didnt-say-which-event = Сервер не сообщил, какое событие он добавил.

sync-jscal-the-server-didnt-remove-the-event = Сервер не удалил событие.

sync-jscal-the-server-didnt-make-the-calendar = Сервер не создал календарь: { $error }

sync-jscal-no-calendar-id = Нет идентификатора календаря.

sync-jscal-this-jmap-server-has-no-contacts = На этом сервере JMAP нет контактов.

sync-jscal-the-server-didnt-change-the-contact = Сервер не изменил контакт: { $error }

sync-jscal-no-address-book-on-the-server = Ни одна адресная книга на сервере не может принимать новые контакты.

sync-jscal-the-server-didnt-add-the-contact = Сервер не добавил контакт: { $error }

sync-jscal-no-contact-id = Нет идентификатора контакта.

sync-jscal-this-contact-isnt-on-the-jmap = Этого контакта нет на сервере JMAP.

sync-jscal-the-server-didnt-remove-the-contact = Сервер не удалил контакт.

sync-jscal-the-server-didnt-make-the-address = Сервер не создал адресную книгу: { $error }

sync-jscal-no-address-book-id = Нет идентификатора адресной книги.

sync-jscal-your-calendar-server-cant-say-when = Ваш сервер календаря не может сообщить, когда свободны другие.

sync-jscal-the-server-didnt-rename-the-calendar = Сервер не переименовал календарь: { $error }

sync-jscal-the-server-didnt-delete-the-calendar = Сервер не удалил календарь: { $error }

sync-jscal-the-server-didnt-rename-the-address = Сервер не переименовал адресную книгу: { $error }

sync-jscal-the-server-didnt-delete-the-address = Сервер не удалил адресную книгу: { $error }

sync-jscal-this-jmap-server-doesnt-offer-calendars = Этот сервер JMAP не предоставляет календари.

sync-jscal-this-jmap-server-doesnt-offer-contacts = Этот сервер JMAP не предоставляет контакты.

sync-jscal-someone = Кто-то

sync-jscal-a-calendar = календарь

sync-jscal-stopped-sharing-with-you = { $who } больше не предоставляет вам { $name }.

sync-jscal-shared-with-you = { $who } предоставляет вам { $name }.

sync-jscal-changed-what-you-may-do-with = { $who } изменяет то, что вам разрешено делать с { $name }.

sync-jscal-an-event = событие

sync-jscal-added = { $who } добавляет { $title }.

sync-jscal-removed = { $who } удаляет { $title }.

sync-jscal-changed = { $who } изменяет { $title }.

sync-jscal-refused = отказано

sync-jscal-this-jmap-server-has-no-tasks = На этом сервере JMAP нет задач.

sync-jscal-the-server-didnt-make-the-task-list = Сервер не создал список задач: { $error }

sync-jscal-the-server-didnt-rename-the-task-list = Сервер не переименовал список задач: { $error }

sync-jscal-the-server-didnt-delete-the-task-list = Сервер не удалил список задач: { $error }

sync-jscal-no-task-list-id = Нет идентификатора списка задач.

sync-jscal-the-server-didnt-change-the-task = Сервер не изменил задачу: { $error }

sync-jscal-the-server-didnt-add-the-task = Сервер не добавил задачу: { $error }

sync-jscal-the-server-didnt-say-which-task = Сервер не сообщил, какую задачу он добавил.

sync-jscal-the-server-didnt-remove-the-task = Сервер не удалил задачу.

sync-jscal-you-may-not-make-task-lists = Эта учётная запись не позволяет создавать списки задач.

sync-jscal-a-task = задачу

sync-keys-the-key-found-is-too-large = Найденный ключ слишком велик.

sync-keys-keys-openpgp-org-couldnt-be-reached = Не удалось связаться с keys.openpgp.org.

sync-keys-keys-openpgp-org-answered = keys.openpgp.org ответил { $status }.

sync-keys-enter-a-keyserver-address = Введите адрес сервера ключей.

sync-keys-that-isnt-a-valid-keyserver-address = Это недопустимый адрес сервера ключей.

sync-keys-keyservers-must-use-https-or-hkps = Серверы ключей должны использовать HTTPS (или hkps://).

sync-keys-keyserver-address-has-no-host = В адресе сервера ключей нет хоста.

sync-keys-couldnt-be-reached = Не удалось связаться с { $host }.

sync-keys-answered = { $host } ответил { $status }.

sync-keys-no-email-addresses-on-your-keys = Ни один адрес электронной почты на ваших ключах не удалось экспортировать для WKD.

sync-keys-keys-openpgp-org-answered-2 = keys.openpgp.org ответил { $status }: { $why }

sync-keys-keys-openpgp-org-didnt-answer-as = keys.openpgp.org ответил не так, как ожидалось.

sync-keys-keys-openpgp-org-couldnt-send-the = keys.openpgp.org не смог отправить письмо с подтверждением ({ $status }).

sync-keys-a-whole-fingerprint-is-needed-to = Для поиска ключа нужен отпечаток целиком.

sync-keys-the-addresss-own-domain-wkd = собственный домен адреса (WKD)

sync-keys-the-addresss-domains-dnssec-signed-dns = подписанный DNSSEC DNS домена адреса (OPENPGPKEY)

sync-keys-the-addresss-domains-dns-openpgpkey-unverified = DNS домена адреса (OPENPGPKEY, не проверено)

sync-keys-it-refused-the-key = он отклонил ключ

sync-mime-end-to-end-encryption = Сквозное шифрование

sync-mime-encrypted-but-not-decrypted-here = Зашифровано, но здесь не расшифровано

sync-mime-standard-encryption-tls = Стандартное шифрование (TLS)

sync-mime-not-encrypted-in-transit = Не зашифровано при передаче

sync-mime-not-recorded = Не записано

sync-mime-attachment-deleted-note = Вложение «{ $name }» ({ $size }, { $kind }) удалено из этого сообщения { $date }.

sync-mime-attachment-detached-note = Вложение «{ $name }» ({ $size }, { $kind }) отсоединено от этого сообщения { $date } и сохранено как: { $path }

sync-mime-choose-attachments-to-remove = Выберите вложения для удаления.

sync-mime-the-attachment-is-no-longer-in = Вложения больше нет в этом сообщении. Откройте сообщение снова.

sync-mime-only-attachments-can-be-removed = Из сообщения можно удалять только вложения, а не его текст.

sync-mime-the-message-couldnt-be-rewritten = Сообщение не удалось переписать без вложений; оно оставлено как было.

sync-mime-still-holds-files = { $name } содержит также { $files }. Удалите и их или оставьте этот файл.

sync-mime-formatted-version-differs = { $name } различается в текстовой и форматированной версиях, поэтому удалить его нельзя.

sync-mime-line-endings-cant-be-kept = При удалении изменился бы другой файл этого сообщения, поэтому ничего не удалено.

sync-mime-saved-file-is-incomplete = В сохранённом файле чего-то не хватало бы, поэтому этот остаётся в сообщении. Его всё равно можно сохранить или удалить.

sync-models-couldnt-reach-the-model-download = Не удалось связаться с источником загрузки модели

sync-models-the-model-download-answered = Источник загрузки модели ответил { $status }

sync-models-the-model-download-is-larger-than = Загрузка модели больше ожидаемой

sync-models-the-model-download-was-interrupted = Загрузка модели прервана

sync-msg-this-msg-file-couldnt-be-read = Этот файл .msg не удалось прочитать.

sync-msg-this-msg-file-is-too-large = Этот файл .msg слишком велик, чтобы его открыть.

sync-msg-embedded-msg-files-are-nested-too = Встроенные файлы .msg вложены слишком глубоко.

sync-msg-unexpected-end-of-msg-file = Неожиданный конец файла .msg

sync-msg-not-a-valid-outlook-msg-file = Это не допустимый файл Outlook .msg (нет заголовка OLE2).

sync-msg-unsupported-msg-sector-size = Неподдерживаемый размер сектора .msg.

sync-msg-unsupported-msg-mini-sector-size = Неподдерживаемый размер мини-сектора .msg.

sync-msg-empty-msg-directory = Пустой каталог .msg.

sync-msg-missing-msg-stream = Отсутствует поток .msg

sync-msg-this-msg-file-is-larger-than = Этот файл .msg больше, чем в нём указано.

sync-msg-sector-overflow = Переполнение сектора

sync-msg-truncated-msg-sector = Усечённый сектор .msg

sync-msg-mini-sector-overflow = Переполнение мини-сектора

sync-msg-an-embedded-message-in-this-msg = Встроенное сообщение в этом файле .msg ссылается само на себя.

sync-msg-truncated-compressed-rtf = Усечённый сжатый RTF

sync-msg-compressed-rtf-too-large = Сжатый RTF слишком велик

sync-msg-unsupported-compressed-rtf-magic = Неподдерживаемая сигнатура сжатого RTF

sync-mta-sts-the-policy-gives-twice = в политике { $key } указан дважды

sync-mta-sts-unknown-policy-mode = неизвестный режим политики { $mode }

sync-mta-sts-max-age-isnt-a-number = max_age не является числом

sync-mta-sts-not-an-stsv1-policy = это не политика STSv1

sync-mta-sts-the-policy-has-no-mode = в политике нет режима

sync-mta-sts-the-policy-names-no-mail-servers = в политике не названы почтовые серверы

sync-mta-sts-the-policy-has-no-max-age = в политике нет max_age

sync-mta-sts-the-policys-max-age-is-too = max_age в политике слишком велик

sync-mta-sts-isnt-a-domain-name-that-can = { $domain } не является доменным именем, которое может публиковать политику

sync-mta-sts-couldnt-fetch = не удалось получить { $url }

sync-mta-sts-answered = { $url } ответил { $status }

sync-mta-sts-isnt-plain-text = { $url } не является простым текстом

sync-mta-sts-couldnt-read = не удалось прочитать { $url }

sync-mta-sts-is-too-large = { $url } слишком велик

sync-mta-sts-isnt-a-domain-name = { $domain } не является доменным именем

sync-oauth-the-servers-sign-in-keys-jwks = Ключи входа сервера (jwks_uri) передаются не по https.

sync-oauth-the-servers-sign-in-doesnt-support = Вход сервера не поддерживает PKCE с S256, который требует Picacho.

sync-oauth-the-servers-sign-in-settings-have = В настройках входа сервера нет конечной точки авторизации по https.

sync-oauth-the-servers-sign-in-settings-have-2 = В настройках входа сервера нет конечной точки токена по https.

sync-oauth-doesnt-offer-browser-sign-in-for = { $host } не предлагает вход через браузер для почтовых приложений{ $detail }. Используйте пароль или токен API.

sync-oauth-the-sign-in-services-address-isnt = Адрес службы входа недействителен.

sync-oauth-the-sign-in-services-address-must = Адрес службы входа должен начинаться с https://.

sync-oauth-its-sign-in-settings-are-for = её настройки входа относятся к { $named }, а не к { $issuer }

sync-oauth-isnt-a-sign-in-service-picacho = { $issuer } не является службой входа, которую может использовать Picacho{ $detail }. Проверьте адрес в своей организации.

sync-oauth-its-sign-in-settings-name-no = в её настройках входа не назван издатель

sync-oauth-its-sign-in-settings-are-for-2 = её настройки входа относятся к { $issuer }, а не к { $origin }

sync-oauth-the-server-registered-picacho-without-a = Сервер зарегистрировал Picacho без идентификатора клиента.

sync-oauth-couldnt-reach-the-server-to-register = Не удалось связаться с сервером, чтобы зарегистрировать Picacho для входа.

sync-oauth-the-server-didnt-register-picacho-for = Сервер не зарегистрировал Picacho для входа через браузер.

sync-oauth-tokens-are-only-given-up-over = Токены выдаются только по https.

sync-oauth-unexpected-profile-picture-address = Неожиданный адрес изображения профиля

sync-oauth-could-not-open-the-system-browser = Не удалось открыть системный браузер

sync-oauth-sign-in-cancelled = Вход отменён.

sync-oauth-sign-in-timed-out-please-try = Время входа истекло. Повторите попытку.

sync-oauth-the-sign-in-answered-for-another = Вход ответил от имени другого сервера ({ $given }); никто не вошёл.

sync-oauth-the-sign-ins-id-token-couldnt = Токен ID входа не удалось прочитать.

sync-oauth-the-sign-ins-id-token-came = Токен ID входа пришёл от другого сервера ({ $issuer }).

sync-oauth-the-sign-ins-id-token-was = Токен ID входа выдан другому приложению.

sync-oauth-the-sign-ins-id-token-doesnt = В токене ID входа не указано, какому из его приложений он выдан.

sync-oauth-the-sign-ins-id-token-has = У токена ID входа нет срока действия.

sync-oauth-the-sign-ins-id-token-has-2 = Срок действия токена ID входа истёк. Проверьте часы этого устройства.

sync-oauth-the-sign-ins-id-token-doesnt-2 = Токен ID входа не относится к этому входу.

sync-oauth-the-sign-ins-id-token-names = В токене ID входа не назван ни один аккаунт.

sync-oauth-only-google-accounts-are-asked-for = Таким способом дополнительный доступ запрашивается только у учётных записей Google и учётных записей Outlook с Microsoft Graph.

sync-oauth-doesnt-let-mail-apps-sign-in = { $host } не позволяет почтовым приложениям входить через браузер без предварительной регистрации. Используйте пароль или токен API.

sync-oauth-your-organizations-sign-in-doesnt-let = Вход вашей организации не позволяет почтовым приложениям регистрироваться самим. Попросите у администратора идентификатор клиента для Picacho (публичный клиент с перенаправлением на http://127.0.0.1) и введите его в «Настройки сервера».

sync-oauth-the-sign-in-didnt-allow-everything = Вход не разрешил всё, что запросил Picacho ({ $scopes } не предоставлено). Войдите снова и разрешите это.

sync-oauth-could-not-reach-pinal-accounts-check = Не удалось связаться с Pinal Accounts. Проверьте подключение.

sync-oauth-pinal-accounts-is-not-answering-sign = Pinal Accounts не отвечает на запросы входа.

sync-oauth-pinal-accounts-is-misconfigured = Pinal Accounts настроен неверно

sync-oauth-pinal-accounts-returned-an-unexpected-sign = Pinal Accounts вернул неожиданный адрес входа.

sync-oauth-pinal-accounts-answered-for-another-account = Pinal Accounts ответил от имени другой учётной записи.

sync-oauth-has-no-pinal-mail-address-pinal = У { $account } нет адреса Pinal Mail. Pinal Mail предназначен для учётных записей, созданных с адресом @{ $domain }.

sync-oauth-pinal-did-not-let-picacho-stay = Pinal не позволил Picacho оставаться в системе. Повторите попытку.

sync-oauth-sign-in-failed-at-the-token = Вход не удался на шаге токена ({ $status }: { $code }{ $aadsts }). Повторите попытку.

sync-oauth-provider-did-not-return-an-access = Провайдер не вернул токен доступа

sync-oauth-the-sign-in-issued-a-token = Вход выдал { $kind ->
        [untyped] токен без типа
       *[other] токен типа { $kind }
    }, который Picacho использовать не может; ему нужен токен-носитель (bearer).

sync-oauth-your-sign-in-expired-reconnect-the = Срок действия вашего входа истёк. Подключите учётную запись заново.

sync-oauth-no-issuer = нет издателя

sync-oauth-sign-in-was-cancelled = Вход был отменён.

sync-oauth-sign-in-was-declined = Вход отклонён: { $error }

sync-oauth-sign-in-complete-you-can-return = Вход выполнен. Вернитесь в Picacho.

sync-oauth-sign-in-could-not-be-completed = Вход не удался. Вернитесь в Picacho и повторите попытку.

sync-oauth-none-named = не названы

sync-oauth-this-pinal-account = Эта учётная запись Pinal

sync-pop-incomplete-or-oversized-pop3-status = Неполный или слишком большой статус POP3

sync-pop-invalid-pop3-status = Недопустимый статус POP3

sync-pop-invalid-pop3-message-number = Недопустимый номер сообщения POP3

sync-pop-invalid-pop3-command = Недопустимая команда POP3

sync-pop-the-server-refused-the-token = Сервер отклонил токен ({ $reason })

sync-pop-invalid-pop3-sign-in-reply = Недопустимый ответ на вход POP3

sync-pop-pop3-connection-closed-unexpectedly = Соединение POP3 неожиданно закрыто

sync-pop-incomplete-pop3-response-line = Неполная строка ответа POP3

sync-pop-pop3-response-exceeds-the-download-limit = Ответ POP3 превышает ограничение на загрузку

sync-pop-invalid-pop3-stat-reply = Недопустимый ответ POP3 STAT

sync-pop-invalid-pop3-uidl-encoding = Недопустимая кодировка POP3 UIDL

sync-pop-invalid-pop3-uidl = Недопустимый POP3 UIDL

sync-pop-invalid-pop3-uidl-entry = Недопустимая запись POP3 UIDL

sync-pop-invalid-pop3-uidl-identity = Недопустимый идентификатор POP3 UIDL

sync-pop-duplicate-pop3-uidl-identity-or-message = Повторяющийся идентификатор POP3 UIDL или номер сообщения

sync-pop-doesnt-offer-encryption-stls-on-port = { $host } не предлагает шифрование (STLS) на порту { $port }; Picacho не будет входить на него. Используйте порт 995 с TLS с самого начала.

sync-pop-the-pop3-server-refused-to-start = Сервер POP3 отказался начать шифрование (STLS); ваш пароль не отправлялся

sync-pop-unexpected-data-from-the-pop3-server = Неожиданные данные от сервера POP3 до начала шифрования

sync-pop-pop3-tls-handshake-failed = Не удалось выполнить рукопожатие POP3 TLS: { $error }

sync-pop-doesnt-take-sign-in-tokens-sasl = { $host } не принимает токены входа (SASL OAUTHBEARER или XOAUTH2). Спросите свою организацию, поддерживает ли её сервер POP3 единый вход.

sync-pop-doesnt-offer-kerberos-sign-in-sasl = { $host } не предлагает вход через Kerberos (SASL GSSAPI). Выключите Kerberos для этой учётной записи, чтобы использовать пароль.

sync-pop-offers-no-sign-in-method-picacho = { $host } не предлагает способа входа, который поддерживает Picacho.

sync-pop-cant-take-a-sign-in-name = { $host } не принимает имя для входа или пароль с символами не из ASCII (POP3 UTF8 USER).

sync-pop-the-pop3-mailbox-is-in-use = Почтовый ящик POP3 используется другим сеансом

sync-pop-the-pop3-server-limits-how-often-this = Сервер POP3 ограничивает частоту входов этой учётной записи

sync-pop-the-pop3-server-has-a-temporary = У сервера POP3 временная проблема

sync-pop-the-pop3-server-has-a-lasting = У сервера POP3 постоянная проблема

sync-pop-the-pop3-server-cant-handle-utf-8 = Сервер POP3 здесь не обрабатывает UTF-8

sync-pop-pop3-server-rejected-the-request = Сервер POP3 отклонил запрос

sync-proton-proton-ended-this-session-sign-in = Proton завершил этот сеанс. Войдите снова, чтобы продолжать использовать эту учётную запись.

sync-proton-this-build-has-no-pass-registration = Эта копия Picacho собрана без регистрации Proton Pass (PICACHO_PROTON_PASS_APP_TOKEN).

sync-proton-proton-wants-to-check-that-its = Proton хочет убедиться, что это вы, и проверка не пройдена. Попробуйте ещё раз, чтобы её увидеть.

sync-proton-proton-didnt-accept-this-app-proton = Proton не принял это приложение ({ $message }). Proton Mail Bridge с этой учётной записью по-прежнему работает.

sync-proton-proton-refused-this-sign-in-start = Proton отклонил этот вход { $step } ({ $error }). Начните заново с пароля.

sync-proton-protons-check-was-closed-before-it = Проверка Proton закрыта до завершения. Войдите снова, чтобы пройти её ещё раз.

sync-proton-proton-wants-to-check-that-its-2 = Proton хочет убедиться, что это вы, а для этого нужен Microsoft Edge WebView2. Установите его с go.microsoft.com/fwlink/p/?LinkId=2124703 и войдите снова.

sync-proton-couldnt-find-picacho-to-show-protons = Не удалось найти Picacho, чтобы показать проверку Proton

sync-proton-couldnt-open-a-window-for-protons = Не удалось открыть окно для проверки Proton

sync-proton-sign-in-cancelled = Вход отменён.

sync-proton-proton-wants-to-check-that-its-3 = Proton хочет убедиться, что это вы, но проверку не удалось показать здесь. Используйте Proton Mail Bridge либо один раз войдите на account.proton.me и повторите попытку.

sync-proton-proton-still-asks-to-check-that = Proton всё ещё просит подтвердить, что это вы, после { $checks } попыток. Подождите некоторое время и войдите снова.

sync-proton-proton-didnt-accept-this-email-address = Proton не принял этот адрес электронной почты и пароль.

sync-proton-protons-sign-in-couldnt-be-verified = Вход Proton не удалось проверить ({ $why }). Ничего не отправлялось; повторите попытку.

sync-proton-couldnt-sign-in-to-proton = Не удалось войти в Proton

sync-proton-enter-the-code-from-your-authenticator = Введите код из приложения-аутентификатора.

sync-proton-proton-didnt-accept-that-code-enter = Proton не принял этот код. Введите текущий из приложения-аутентификатора.

sync-proton-proton-didnt-accept-that-security-key = Proton не принял этот ключ безопасности или ключ доступа. Используйте зарегистрированный в этой учётной записи.

sync-proton-enter-the-mailbox-password = Введите пароль почтового ящика.

sync-proton-sign-in-to-proton-again = Войдите в Proton снова.

sync-proton-this-accounts-keys-changed-at-proton = Ключи этой учётной записи изменились в Proton (новый пароль?). Войдите снова.

sync-proton-this-message-is-no-longer-at = Этого сообщения больше нет в Proton.

sync-proton-the-keys-of-the-address-this = Ключи адреса, на который отправлено это сообщение, заблокированы или утрачены.

sync-proton-that-attachment-is-no-longer-at = Этого вложения больше нет в Proton.

sync-proton-proton-sent-an-attachment-key-that = Proton прислал ключ вложения, который не удалось прочитать.

sync-proton-that-folder-no-longer-exists-at = Этой папки больше нет в Proton.

sync-proton-this-proton-account-has-no-address = У этой учётной записи Proton нет адреса, с которого можно писать.

sync-proton-the-message-couldnt-be-read-to = Сообщение не удалось прочитать, чтобы сохранить его в Proton.

sync-proton-proton-didnt-say-whether-it-kept = Proton не сообщил, сохранил ли он сообщение.

sync-proton-isnt-one-of-this-proton-accounts = { $from } не является одним из адресов этой учётной записи Proton.

sync-proton-couldnt-reach-proton = Не удалось связаться с Proton: { $why }

sync-proton-proton-said-http-code = Proton отклонил этот вход { $step }. Proton сообщил: «{ $message }» (HTTP { $status }, код { $code }). Начните заново с пароля.

sync-proton-http-code = Proton отклонил этот вход { $step } (HTTP { $status }, код { $code }). Начните заново с пароля.

sync-proton-at-the-password = на шаге пароля

sync-proton-at-the-authenticator-code = на шаге кода аутентификатора

sync-proton-at-the-security-key = на шаге ключа безопасности

sync-proton-that-mailbox-password-didnt-unlock-this = Этот пароль почтового ящика не разблокировал ключи этой учётной записи.

sync-proton-the-password-signed-in-but-didnt = Пароль выполнил вход, но не разблокировал ключи этой учётной записи.

sync-proton-while-unlocking-the-account = при разблокировке учётной записи

sync-proton-this-sign-in-has-ended = Этот вход завершён. Начните заново с пароля.

sync-proton-push-this-copy-of-picacho-has-no = В этой копии Picacho нет проекта Firebase для push.

sync-proton-push-couldnt-make-the-push-device-key = Не удалось создать ключ push-устройства: { $error }

sync-proton-push-couldnt-start-receiving-pushes = Не удалось начать получение push-уведомлений: { $error }

sync-public-net-the-address-leads-to-a-local = Адрес ведёт в локальную сеть.

sync-public-net-the-servers-answer-is-too-large = Ответ сервера слишком велик.

sync-sasl-the-server-kept-asking-for-more = Сервер продолжал запрашивать ещё при входе.

sync-sasl-the-connections-channel-binding-isnt-known = Привязка канала соединения неизвестна.

sync-sasl-the-servers-kerberos-sign-in-didnt = Вход Kerberos сервера не предложил свои уровни безопасности.

sync-sasl-the-servers-kerberos-security-layer-offer = Предложение уровня безопасности Kerberos от сервера неверно сформировано.

sync-sasl-the-server-requires-a-kerberos-security = Сервер требует уровень безопасности Kerberos, который Picacho не использует (без него он ничего не предлагает).

sync-sasl-the-servers-scram-reply-isnt-text = Ответ SCRAM сервера не является текстом.

sync-sasl-the-server-refused-the-sign-in = Сервер отклонил вход ({ $error }).

sync-sasl-the-servers-scram-reply-has-no = В ответе SCRAM сервера нет подписи.

sync-sasl-the-servers-scram-signature-isnt-base64 = Подпись SCRAM сервера не в формате base64.

sync-sasl-the-server-couldnt-prove-it-knows = Сервер не смог доказать, что знает ваш пароль (несовпадение подписи SCRAM); вход не выполнен.

sync-sasl-the-server-sent-an-unexpected-challenge = Сервер прислал неожиданный запрос { $name }.

sync-sasl-the-server-didnt-prove-it-knows = Сервер не доказал, что знает ваш пароль (нет подписи SCRAM); вход не выполнен.

sync-sasl-the-server-accepted-the-kerberos-sign = Сервер принял вход через Kerberos, не доказав, кто он; вход не выполнен.

sync-sasl-the-server-accepted-before-the-sign-in-ended = Сервер принял вход до его завершения, не доказав, кто он; вход не выполнен.

sync-sasl-kerberos-made-a-malformed-first-token = Kerberos создал неверно сформированный первый токен.

sync-sasl-the-servers-scram-challenge-isnt-text = Запрос SCRAM сервера не является текстом.

sync-sasl-the-server-refused-the-sign-in-2 = Сервер отклонил вход ({ $error }).

sync-sasl-the-server-asked-for-a-scram = Сервер запросил расширение SCRAM, которого Picacho не знает.

sync-sasl-the-servers-scram-challenge-has-no = В запросе SCRAM сервера нет nonce.

sync-sasl-the-servers-scram-nonce-doesnt-extend = Nonce SCRAM сервера не продолжает nonce Picacho; вход не выполнен.

sync-sasl-the-servers-scram-challenge-has-no-2 = В запросе SCRAM сервера нет соли.

sync-sasl-the-servers-scram-salt-isnt-base64 = Соль SCRAM сервера не в формате base64.

sync-sasl-the-servers-scram-challenge-has-no-3 = В запросе SCRAM сервера нет числа итераций.

sync-sasl-the-servers-scram-iteration-count-isnt = Число итераций SCRAM сервера не является числом.

sync-sasl-the-server-asked-for-scram-iterations = Сервер запросил итераций SCRAM: { $iterations }; Picacho допускает до { $max_iterations }.

sync-sasl-the-password-has-a-character-scram = В пароле есть символ, который вход через SCRAM использовать не может.

sync-sasl-the-servers-sign-in-challenge-isnt = Запрос входа от сервера не в формате base64.

sync-sasl-it-needs = { $status }; нужно: { $scope }

sync-sieve-the-server-named-a-filter-script = Сервер назвал скрипт фильтров с переводом строки в названии.

sync-sieve-this-server-cant-run-another-script = Этот сервер не может выполнять другой скрипт помимо скрипта Picacho.

sync-sieve-this-server-cant-send-vacation-replies = Этот сервер не может отправлять автоответы на время отсутствия.

sync-sieve-write-the-vacation-replys-message = Напишите сообщение автоответа на время отсутствия.

sync-sieve-enter-dates-like-2026-12-24 = Введите даты в виде 2026-12-24.

sync-sieve-this-server-cant-limit-vacation-replies = Этот сервер не может ограничивать автоответы датами.

sync-sieve-enter-the-time-zone-like-0100 = Введите часовой пояс в виде +0100.

sync-sieve-this-server-cant-send-vacation-replies-2 = Этот сервер не может отправлять автоответы чаще, чем раз в день.

sync-sieve-enter-the-address-the-vacation-reply = Введите адрес, от которого приходит автоответ.

sync-sieve-this-server-cant-keep-copies-of = Этот сервер не может хранить копии автоответов.

sync-sieve-each-filter-needs-something-to-look = Каждому фильтру нужно что-то искать.

sync-sieve-this-server-cant-match-patterns-in = Этот сервер не может сопоставлять шаблоны в фильтрах.

sync-sieve-this-server-cant-filter-on = Этот сервер не может фильтровать по «{ $label }» ({ $ext }).

sync-sieve-enter-a-size-in-kilobytes-such = Введите размер в килобайтах, например 5000.

sync-sieve-name-the-header-the-filter-looks = Укажите заголовок, который проверяет фильтр.

sync-sieve-this-server-cant-file-mail-into = Этот сервер не может раскладывать почту по папкам.

sync-sieve-isnt-a-folder-filters-can-use = «{ $folder }» — не папка, которую могут использовать фильтры.

sync-sieve-this-server-cant-mark-mail-read = Этот сервер не может помечать почту прочитанной из фильтра.

sync-sieve-this-server-cant-star-mail-from = Этот сервер не может помечать почту звёздочкой из фильтра.

sync-sieve-enter-the-one-address-mail-is = Введите один адрес, на который пересылается почта.

sync-sieve-this-server-cant-send-a-copy = Этот сервер не может отправить копию и при этом сохранить сообщение.

sync-sieve-this-server-cant-refuse-mail-from = Этот сервер не может отклонять почту из фильтра.

sync-sieve-this-server-cant-label-mail-from = Этот сервер не может ставить метки на почту из фильтра.

sync-sieve-the-filter-server-closed-the-connection = Сервер фильтров закрыл соединение.

sync-sieve-the-filter-servers-reply-is-too = Ответ сервера фильтров слишком длинный.

sync-sieve-the-filter-server-sent-too-much = Сервер фильтров прислал слишком много.

sync-sieve-the-filter-server-refused-to = { $what ->
        [start-encryption] Сервер фильтров отказался начать шифрование: { $explain }
        [list-scripts] Сервер фильтров отказался перечислить скрипты фильтров: { $explain }
        [read-filters] Сервер фильтров отказался прочитать фильтры Picacho: { $explain }
        [turn-off] Сервер фильтров отказался выключить фильтры: { $explain }
        [remove] Сервер фильтров отказался удалить фильтры: { $explain }
       *[turn-on] Сервер фильтров отказался включить фильтры: { $explain }
    }

sync-sieve-offers-no-filter-server-managesieve-on = { $host } не предоставляет сервер фильтров (ManageSieve) на порту { $port }

sync-sieve-the-filter-server-refused-the-connection = Сервер фильтров отклонил подключение: { $text }

sync-sieve-s-filter-server-doesnt-offer-encryption = Сервер фильтров { $host } не предлагает шифрование (STARTTLS); Picacho не будет входить на него.

sync-sieve-unexpected-data-from-the-filter-server = Неожиданные данные от сервера фильтров до начала шифрования.

sync-sieve-tls-with-s-filter-server-failed = Не удалось установить TLS с сервером фильтров { $host }: { $error }

sync-sieve-the-filter-server-failed-after-starttls = Сервер фильтров дал сбой после STARTTLS: { $text }

sync-sieve-the-filter-server-offers-no-sign = Сервер фильтров не предлагает способа входа, который поддерживает Picacho.

sync-sieve-the-filter-server-is-busy-try = Сервер фильтров занят; повторите попытку позже.

sync-sieve-the-filter-server-refused-the-sign = Сервер фильтров отклонил вход: { $reply }

sync-sieve-the-filter-server-isnt-answering = Сервер фильтров не отвечает: { $explain }

sync-sieve-the-filter-server-sends-this-account = Сервер фильтров направляет эту учётную запись на { $host }, за пределы её домена; Picacho не будет входить туда.

sync-sieve-this-accounts-filters-are-kept-on = Фильтры этой учётной записи хранятся на { $authority }; задайте его как сервер фильтров.

sync-sieve-the-filter-server-didnt-say-what = Сервер фильтров не сообщил, что умеют его фильтры.

sync-sieve-the-filter-server-cant-take-the = Сервер фильтров не может принять фильтры: { $explain }

sync-sieve-the-filter-server-rejected-the-filters = Сервер фильтров отклонил фильтры: { $explain }

sync-sieve-the-filter-server-refused-to-save = Сервер фильтров отказался сохранить фильтры: { $explain }

sync-sieve-from = От

sync-sieve-to = Кому

sync-sieve-to-or-cc = Кому или копия

sync-sieve-cc = Копия

sync-sieve-bcc = Скрытая копия

sync-sieve-subject = Тема

sync-sieve-mailing-list = Список рассылки

sync-sieve-text = Текст

sync-sieve-larger-than-kb = Больше (КБ)

sync-sieve-header = Заголовок

sync-sieve-delivered-to = Доставлено на

sync-sieve-contains = содержит

sync-sieve-is = равно

sync-sieve-matches = соответствует

sync-sieve-matches-the-pattern = соответствует шаблону

sync-sieve-address-book = адресная книга

sync-sieve-this-server-cant-look-in-lists = Этот сервер не может искать в адресных книгах и списках для этого фильтра.

sync-sieve-isnt-a-list-filters-can-use = «{ $list }» — не список, который могут использовать фильтры.

sync-sieve-this-server-cant-notify = Этот сервер не может никого уведомлять из фильтра.

sync-sieve-this-server-cant-leave-out-failure-notices = Этот сервер не может отключить уведомления о недоставке для писем, которые пересылает фильтр.

sync-sieve-enter-the-address-notified = Введите один адрес для уведомлений.

sync-sieve-the-account-has-no-room-for = в учётной записи нет места для новых фильтров

sync-sieve-the-server-is-busy-try-again = сервер занят; повторите попытку позже

sync-sieve-the-script-doesnt-exist = скрипта не существует

sync-sieve-a-script-by-that-name-already = скрипт с таким названием уже существует

sync-sieve-the-script-is-in-use = скрипт используется

sync-sieve-the-accounts-filters-are-kept-on = фильтры учётной записи хранятся на другом сервере ({ $server })

sync-sieve-the-accounts-filters-are-kept-on-unnamed = фильтры учётной записи хранятся на другом сервере (не назван)

sync-sieve-parse-a-comment-in-the-script-isnt = Комментарий в скрипте не закрыт.

sync-sieve-parse-a-string-in-the-script-isnt = Строка в скрипте не закрыта.

sync-sieve-parse-a-text-string-in-the-script = Строка text: в скрипте не закрыта.

sync-sieve-parse-the-script-has-a-character-sieve = В скрипте есть символ, который Sieve не использует: { $character }

sync-sieve-parse-the-script-nests-too-deeply = Скрипт вложен слишком глубоко.

sync-sieve-parse-line = Строка { $line }

sync-sieve-parse-require-comes-first = «require» стоит перед всеми остальными командами, вне любого блока.

sync-sieve-parse-require-names-extensions = «require» принимает названия расширений, которые использует скрипт, в виде строки или списка строк.

sync-sieve-parse-this-server-doesnt-have = У этого сервера нет расширения «{ $extension }».

sync-sieve-parse-comes-only-after-an-if = «{ $command }» может стоять только сразу после «if» или «elsif».

sync-sieve-parse-needs-a-test-and-a-block = «{ $command }» записана не так, как в Sieve: «if» и «elsif» принимают условие и блок, «else» — только блок.

sync-sieve-parse-takes-no-test = «{ $command }» не принимает условие: не пропущена ли «;» в её конце?

sync-sieve-parse-needs-the-extension = Для «{ $command }» нужно расширение «{ $extension }» в «require».

sync-sieve-parse-ihave-names-extensions = «ihave» принимает названия расширений в виде строки или списка строк.

sync-sieve-parse-error-takes-a-message = «error» принимает одно сообщение.

sync-sieve-parse-environment-takes = «environment» принимает название параметра и значения для сравнения.

sync-sieve-parse-convert-takes = «convert» принимает исходный тип, конечный тип и список параметров.

sync-sieve-parse-argument-doesnt-fit = У «{ $command }» здесь не может быть «{ $argument }».

sync-sieve-parse-write-it-like = Пишите «{ $argument }» так: { $example }

sync-sieve-parse-needs-a-time-limit = Для «{ $argument }» нужен также «:bytimerelative» или «:bytimeabsolute».

sync-sieve-the-script-is-too-long = Скрипт слишком длинный: Picacho загружает скрипты до { $kb } КБ.

sync-sieve-the-script-has-a-control-character = В скрипте есть управляющий символ, который Sieve не допускает.

sync-sieve-parse-the-script-has-something-where-a = В скрипте есть что-то на месте, где должна быть команда.

sync-sieve-parse-a-block-in-the-script-isnt = Блок в скрипте не закрыт.

sync-sieve-parse-a-command-in-the-script-doesnt = Команда в скрипте не заканчивается на ; или блоком.

sync-sieve-parse-a-list-in-the-script-isnt = Список в скрипте записан неверно.

sync-sieve-parse-a-test-list-in-the-script = Список условий в скрипте записан неверно.

sync-sieve-parse-the-script-has-something-where-a-2 = В скрипте есть что-то на месте, где должно быть условие.

sync-sieve-parse-the-script-has-an-unmatched-closing = В скрипте есть закрывающая скобка без пары.

sync-smtp-the-address-this-message-is-from = Адрес, от которого это сообщение, удалён из { $email } («Настройки → Отправка»). Выберите другой в поле «От».

sync-smtp-the-address-in-from-isnt-valid = Адрес в поле «От» недействителен.

sync-smtp-add-at-least-one-recipient = Добавьте хотя бы одного получателя.

sync-smtp-isnt-a-valid-address = «{ $to }» не является допустимым адресом.

sync-smtp-enter-a-valid-reply-to-address = Введите допустимый адрес для ответа (Reply-To).

sync-smtp-the-picture-cant-be-read = Изображение { $path } не удаётся прочитать.

sync-smtp-attachments-are-too-large-to-send = Вложения слишком велики для отправки по электронной почте. Поделитесь ими по ссылке.

sync-smtp-the-attachment-cant-be-read = Вложение { $path } не удаётся прочитать.

sync-smtp-the-outgoing-server-closed-the-connection = Сервер исходящей почты закрыл соединение.

sync-smtp-the-outgoing-server-sent-an-invalid = Сервер исходящей почты прислал недопустимый ответ.

sync-smtp-invalid-smtp-command = Недопустимая команда SMTP

sync-smtp-offers-no-sign-in-method-picacho = { $host } не предлагает способа входа, который поддерживает Picacho.

sync-smtp-offers-no-sign-in-method-it-offers = { $host } не предлагает способа входа, который поддерживает Picacho (он предлагает { $methods }).

sync-smtp-no-reply-to-the-message = Нет ответа на сообщение

sync-smtp-tls-with-failed = Не удалось установить TLS с { $host }: { $error }

sync-smtp-refused-the-connection = { $host } отклонил подключение: { $explained }

sync-smtp-doesnt-offer-starttls-on-port-picacho = { $host } не предлагает STARTTLS на порту { $port }; Picacho отправляет только по зашифрованным соединениям. Если этот сервер использует TLS с самого начала, включите для него «TLS с самого начала».

sync-smtp-refused-starttls = { $host } отклонил STARTTLS: { $explained }

sync-smtp-unexpected-data-from-before-encryption-started = Неожиданные данные от { $host } до начала шифрования; ничего не отправлено.

sync-smtp-the-message-went-to-its-other = Сообщение ушло остальным получателям, но не на { $address }.

sync-smtp-this-message-is-with-its-attachments = Это сообщение с вложениями занимает { $size }; { $host } принимает до { $limit }. Удалите вложение или поделитесь им по ссылке.

sync-smtp-cant-promise-this-message-stays-encrypted = { $host } не может гарантировать, что это сообщение останется зашифрованным на всём пути (он не поддерживает REQUIRETLS), поэтому оно не отправлено. Выключите «Требовать шифрование при передаче» («Настройки → { $email } → Отправка»), чтобы всё равно отправить его.

sync-smtp-cant-send-to-or-from-addresses = { $host } не может отправлять на адреса и с адресов с диакритическими знаками или нелатинскими буквами (нет SMTPUTF8).

sync-smtp-the-message-went-to-some-recipients = Сообщение ушло только некоторым получателям.

sync-smtp-refused-to-start-another-message = { $host } отказался начать другое сообщение: { $explained }

sync-smtp-the-server-refused-the-recipient = Сервер отклонил получателя { $to }.

sync-smtp-the-message-went-to-some-recipients-2 = Сообщение ушло некоторым получателям, но сервер отклонил { $to }.

sync-smtp-took-none-of-this-messages-recipients = { $host } не принял ни одного получателя этого сообщения (их слишком много).

sync-smtp-isnt-a-valid-address-2 = «{ $address }» не является допустимым адресом.

sync-smtp-cant-promise-this-message-stays-encrypted-2 = { $host } не может гарантировать, что это сообщение останется зашифрованным на всём пути (нет REQUIRETLS), поэтому оно не отправлено.

sync-smtp-this-message-is-accepts-up-to = Это сообщение занимает { $size }; { $host } принимает до { $limit }.

sync-smtp-cant-send-to-this-address-no = { $host } не может отправлять на этот адрес (нет SMTPUTF8).

sync-smtp-cant-take-this-messages-8-bit = { $host } не может принять 8-битное содержимое этого сообщения (нет 8BITMIME).

sync-smtp-isnt-a-valid-address-3 = «{ $address }» не является допустимым адресом.

sync-smtp-the-server-refused-to-send-from = Сервер отказался отправлять с { $address }: { $explained }

sync-smtp-the-server-refused-the-recipient-2 = Сервер отклонил получателя { $address }: { $explained }

sync-smtp-enter-valid-recipient-email-addresses-separated = Введите допустимые адреса электронной почты получателей через запятую

sync-smtp-the-outgoing-server-cant-hold-this = Сервер исходящей почты не может удерживать это сообщение до назначенного времени.

sync-smtp-mb = { $megabytes } МБ

sync-smtp-that-mailbox-doesnt-exist = Такого почтового ящика не существует

sync-smtp-that-domain-doesnt-exist-or-takes = Такого домена не существует, или он не принимает почту

sync-smtp-that-address-isnt-valid = Этот адрес недействителен

sync-smtp-that-person-has-moved-and-no = Этот человек переехал и больше не получает там почту

sync-smtp-the-server-wont-send-from-this = Сервер не будет отправлять с этого адреса

sync-smtp-that-domain-takes-no-mail-null = Этот домен не принимает почту (null MX)

sync-smtp-that-mailbox-isnt-taking-mail-now = Этот почтовый ящик сейчас не принимает почту

sync-smtp-that-mailbox-is-full = Этот почтовый ящик переполнен

sync-smtp-the-message-is-too-large = Сообщение слишком велико

sync-smtp-the-servers-storage-is-full = Хранилище сервера заполнено

sync-smtp-the-recipients-server-couldnt-be-reached = Не удалось связаться с сервером получателя

sync-smtp-the-recipients-domain-couldnt-be-routed = Не удалось определить маршрут до домена получателя

sync-smtp-too-many-recipients-for-one-message = Слишком много получателей для одного сообщения

sync-smtp-the-server-cant-take-this-messages = Сервер не может принять формат этого сообщения

sync-smtp-the-server-refused-this-by-its = Сервер отклонил это по своей политике

sync-smtp-the-sign-in-wasnt-accepted = Вход не принят

sync-smtp-this-account-is-disabled = Эта учётная запись отключена

sync-smtp-spf-says-this-server-may-not = SPF сообщает, что этому серверу нельзя отправлять от имени этого адреса

sync-smtp-the-message-failed-the-receiving-servers = Сообщение не прошло проверки отправителя принимающего сервера

sync-smtp-the-server-cant-keep-the-message = Сервер не может сохранить сообщение зашифрованным на всём пути

sync-smtp-the-server-cant-take-this-now = Сервер сейчас не может принять это; возможно, сможет позже

sync-smtp-the-outgoing-server-refused-ehlo = Сервер исходящей почты отклонил EHLO: { $explained }

sync-smtp-refused-the-sign-in-with = { $host } отклонил вход через { $name }: { $why }

sync-smtp-the-server-refused-the-message = Сервер отклонил сообщение: { $explained }

sync-smtp-the-server-couldnt-fetch-the-message = Серверу не удалось получить сообщение для отправки: { $explained }

sync-smtp-smtp-delivery-failed-your-draft-has = Не удалась отправка по SMTP. Черновик сохранён; проверьте настройки сервера и учётной записи.

sync-smtp-the-server-refused-to-send-from-2 = Сервер отказался отправлять с { $from }: { $explained }

sync-smtp-encrypted-mail-with-bcc-cant-be = Зашифрованную почту со скрытой копией нельзя отправить через { $service }, не показав, кто получил скрытую копию. Отправьте им отдельно или выключите шифрование.

sync-stream-mail-server-response-exceeds-the-32 = Ответ почтового сервера превышает ограничение в 32 МБ для команд сеанса


sync-stream-compressed-imap-stream = Сжатый поток IMAP: { $error }

sync-stream-the-server-ended-compression = сервер завершил сжатие

sync-websocket-the-jmap-server-agreed-to-more = Сервер JMAP согласился более чем на одно расширение WebSocket.

sync-websocket-the-jmap-server-turned-on-a = Сервер JMAP включил расширение WebSocket, которое не запрашивалось.

sync-websocket-the-jmap-server-asked-for-a = Сервер JMAP запросил окно сжатия меньше, чем использует Picacho.

sync-websocket-the-jmap-server-agreed-to-websocket = Сервер JMAP согласился на сжатие WebSocket с параметром, которого Picacho не знает.

sync-websocket-the-jmap-server-agreed-to-websocket-2 = Сервер JMAP согласился на сжатие WebSocket без того, что запрашивалось.

sync-websocket-the-jmap-server-sent-a-websocket = Сервер JMAP прислал сообщение WebSocket, которое не распаковывается.

sync-websocket-the-jmap-server-sent-too-large = Сервер JMAP прислал слишком большое сообщение WebSocket.

sync-websocket-the-websocket-address-isnt-valid = Адрес WebSocket недействителен.

sync-websocket-the-websocket-address-doesnt-use-wss = Адрес WebSocket не использует wss://.

sync-websocket-the-websocket-address-has-no-host = В адресе WebSocket нет хоста.

sync-websocket-tls-with-failed = Не удалось установить TLS с { $host }: { $error }

sync-websocket-the-jmap-servers-websocket-address-isnt = Адрес WebSocket сервера JMAP недействителен.

sync-websocket-the-jmap-server-no-longer-accepts = Сервер JMAP больше не принимает вход.

sync-websocket-the-jmap-server-didnt-open-the = Сервер JMAP не открыл WebSocket: { $reply }

sync-websocket-the-jmap-servers-websocket-answer-is = Ответ WebSocket сервера JMAP слишком длинный.

sync-websocket-the-jmap-servers-answer-didnt-upgrade = Ответ сервера JMAP не перешёл на WebSocket.

sync-websocket-the-jmap-servers-websocket-answer-doesnt = Ответ WebSocket сервера JMAP не соответствует запросу.

sync-websocket-the-jmap-server-didnt-agree-to = Сервер JMAP не согласился использовать JMAP поверх WebSocket.

sync-websocket-the-jmap-server-sent-a-websocket-2 = Сервер JMAP прислал кадр WebSocket с установленными зарезервированными битами.

sync-websocket-the-jmap-server-sent-a-masked = Сервер JMAP прислал замаскированный кадр WebSocket.

sync-websocket-the-jmap-server-sent-an-invalid = Сервер JMAP прислал недопустимый управляющий кадр WebSocket.

sync-websocket-the-jmap-server-sent-a-websocket-3 = Сервер JMAP прислал продолжение WebSocket без сообщения.

sync-websocket-the-jmap-server-started-a-websocket = Сервер JMAP начал сообщение WebSocket внутри другого.

sync-websocket-the-jmap-server-sent-a-binary = Сервер JMAP прислал двоичное сообщение WebSocket.

sync-websocket-the-jmap-server-sent-text-that = Сервер JMAP прислал текст не в UTF-8.

sync-websocket-the-jmap-server-sent-an-unknown = Сервер JMAP прислал неизвестный кадр WebSocket.

sync-wire-mail-server-response-exceeds-the-32 = Ответ почтового сервера превышает ограничение в 32 МБ для команд сеанса

sync-wire-mail-server-command-timed-out = Команда почтового сервера превысила время ожидания

sync-rest-it-no-longer-exists-at-the = Этого больше нет на сервере.

sync-rest-your-sign-in-expired-reconnect-the = Срок действия вашего входа истёк. Подключите учётную запись заново в настройках.

sync-rest-the-server-pointed-elsewhere = { $service } указал в другое место; запрос не отправлен.

sync-rest-couldnt-reach = Не удалось связаться с { $service }. Проверьте подключение.

sync-rest-didnt-accept-the-sign-in = { $service } не принял вход: { $message }

sync-rest-is-limiting-requests = { $service } ограничивает запросы ({ $status }); Picacho повторит попытку позже.

sync-rest-answered = { $service } ответил { $status }: { $message }

sync-rest-the-answer-was-too-large = Ответ сервера был слишком велик.

sync-gmail-gmail-left-a-request-unanswered = Gmail оставил часть запроса без ответа. Повторите попытку.

sync-gmail-gmail-sent-no-source = Gmail не прислал исходник сообщения.

sync-gmail-gmail-answered-a-batch-in-a = Gmail ответил в виде, который Picacho не читает.

sync-graph-signed-or-encrypted-mail-this-large = Подписанную или зашифрованную почту такого размера нельзя отправить через Microsoft 365 целиком: выключите форматирование (тогда она уйдёт как встроенный PGP), отправьте файлы отдельно либо выключите подпись и шифрование.

sync-graph-microsoft-gave-nowhere-to-upload = Microsoft 365 не дал места для загрузки вложения.

sync-graph-the-message-is-too-large-to = Сообщение слишком велико, чтобы сохранить его целиком в Microsoft 365.

sync-ews-couldnt-reach-the-exchange-server = Не удалось связаться с сервером Exchange по адресу { $url }. Проверьте подключение.

sync-ews-exchange-didnt-accept-the-sign-in = Exchange не принял вход. Проверьте имя пользователя (DOMAIN\name или name@domain) и пароль.

sync-ews-this-server-accepts-only-basic-sign-in = Этот сервер Exchange принимает только обычный вход, который отправляет сам пароль вместо доказательства его знания. Если вы доверяете серверу, включите «Разрешить обычный вход» и повторите попытку.

sync-ews-basic-sign-in-is-only-sent-over-https = Обычный вход отправляет сам пароль, поэтому Picacho использует его только с собственным сервером Exchange учётной записи по HTTPS.

sync-ews-exchange-wont-hold-the-stream-open = Exchange (или что-то на пути к нему) постоянно сразу прерывает ожидание новой почты; вместо этого входящие проверяются каждые полминуты.

sync-ews-exchange-answered = Exchange ответил { $status }: { $message }
sync-activesync-folders-changed = Папки на сервере изменились. Попробуйте ещё раз.
sync-activesync-device-not-allowed = Exchange не разрешил Picacho синхронизировать этот ящик. Возможно, вашей организации нужно разрешить это устройство.
sync-activesync-wipe-requested = Ваша организация запросила стереть это устройство. Picacho этого не сделал и прекратил синхронизацию этой учётной записи.
sync-activesync-policy-refused = Ваша организация требует пароль устройства или шифрование, которые Picacho не применяет.
# $status: a number the server answered with
sync-activesync-answered = Exchange ActiveSync ответил со статусом { $status }.
sync-activesync-not-offered = Этот сервер не предлагает Exchange ActiveSync.

sync-feed-isnt-a-calendar-address = { $url } не является адресом календаря: он начинается с webcal://, https:// или http://.

sync-feed-couldnt-reach = Не удалось связаться с { $host }

sync-feed-answered = { $host } ответил { $status }

sync-feed-is-too-large = Календарь на { $host } слишком велик для подписки.

sync-feed-isnt-a-calendar = То, что прислал { $host }, не является календарём.

sync-feed-proton-booking-page = Это страница записи Proton Calendar для записи на время в браузере, а не календарь для подписки. Публичная ссылка на календарь Proton заканчивается на calendar.ics.

sync-google-youre-not-a-guest-of-this-event = Google не указывает вас гостем этого события.

sync-google-photo-too-large = Фото этого контакта слишком велико, чтобы отправить его в Google. Используйте поменьше.

sync-google-photo-unreadable = Фото этого контакта — не изображение, которое может прочитать Picacho, поэтому оно не отправляется в Google.

sync-proton-pim-proton-answered = Proton ответил { $status } (код { $code }): { $message }

sync-proton-pim-this-contact-couldnt-be-read-whole = Часть этого контакта Proton не удалось прочитать или проверить здесь, поэтому он здесь не изменяется: сохранение потеряло бы эту часть. Измените его в Proton Mail.

sync-proton-pim-proton-didnt-take-the-contact = Proton не принял контакт: { $message }

sync-proton-pim-proton-didnt-take-the-event = Proton не принял событие: { $message }

sync-proton-pim-this-calendars-keys-couldnt-be = Ключи этого календаря не удалось разблокировать.

sync-proton-pim-this-proton-calendar-is-read-only = Этот календарь Proton доступен только для чтения.

sync-proton-pim-proton-didnt-delete-the-contact = Proton не удалил контакт.

sync-proton-calendar-not-a-proton-id = Proton ответил идентификатором, который Picacho не принимает.

sync-proton-calendar-name-too-long = Название календаря Proton — не более { $most } символов.

sync-proton-calendar-no-address-for-a-calendar = В этой учётной записи Proton нет адреса, для которого можно создать календарь.

sync-proton-calendar-not-an-address = Proton не принимает { $email } как адрес гостя.

sync-proton-calendar-too-many-guests = В событии Proton Calendar не более { $most } гостей.

sync-proton-calendar-uid-unusable = Идентификатор этого события нельзя сохранить в Proton Calendar.

sync-proton-calendar-not-an-answer = Proton Calendar принимает в качестве ответов «принять», «возможно» и «отклонить».

sync-proton-calendar-not-a-guest = Proton Calendar не указывает вас гостем этого события.

sync-proton-aliases-this-sign-in-has-no-pass-access = Proton не предоставил входу Picacho доступ к Proton Pass, где Proton хранит свои псевдонимы (отсутствует: { $missing }).

sync-proton-aliases-pass-has-an-extra-password = Proton отклонил Proton Pass для этого сеанса (код 9108): нужен дополнительный пароль Pass этой учётной записи (введите его вместе с учётной записью Proton в «Настройки → Пересылка») либо, если его нет, регистрация, которой Proton даёт доступ к Pass.

sync-proton-aliases-the-pass-extra-password-is-wrong = Proton не принял дополнительный пароль Proton Pass.

sync-proton-aliases-pass-is-locked = Proton Pass заблокирован PIN-кодом для этого сеанса. Разблокируйте его в Proton Pass и повторите попытку.

sync-proton-aliases-this-registration-has-no-pass-access = Proton не даёт сеансу, который Picacho использует для Proton Pass ({ $app }), доступа к Pass, а у учётной записи нет дополнительного пароля Pass, который его дал бы. Его области: { $scopes }.

sync-proton-aliases-sign-in-to-proton-pass = Войдите в Proton Pass, чтобы управлять этими псевдонимами.

sync-proton-aliases-proton-ended-the-pass-session = Proton завершил сеанс Proton Pass. Войдите в Proton Pass снова, чтобы управлять этими псевдонимами.

sync-proton-aliases-addresses-dont-have-that = { $email } — один из собственных адресов Proton этой учётной записи, у них этого нет; это есть только у псевдонимов Proton Pass.

sync-proton-aliases-proton-doesnt-let-this-account-delete-addresses = Proton не позволяет этой учётной записи удалять адреса. Отключите его вместо этого.

sync-proton-aliases-not-a-proton-alias = { $email } не является одним из псевдонимов этой учётной записи Proton.

sync-proton-aliases-not-a-proton-contact = Этот контакт не относится к псевдониму Proton.

sync-proton-aliases-not-a-proton-mailbox = Это не один из почтовых ящиков псевдонимов Proton.

sync-proton-aliases-a-pass-key-wouldnt-open = Ключ Proton Pass не удалось открыть ключами этой учётной записи.

sync-proton-aliases-proton-wont-make-more-aliases = Proton не создаст больше псевдонимов на этом тарифе.

sync-proton-aliases-proton-no-longer-offers-that-domain = Proton больше не предлагает этот домен. Выберите другой.

sync-proton-aliases-proton-has-no-mailbox-to-forward = В Proton нет почтового ящика, на который можно переслать псевдоним.

sync-proton-aliases-the-new-alias-was-made-but = Новый псевдоним создан, но ответ Proton не удалось прочитать. Обновите, чтобы увидеть его.

sync-proton-aliases-proton-didnt-give-a-reverse-alias = Proton не выдал адрес для написания { $contact }.

sync-sieve-smaller-than-kb = Меньше (КБ)

sync-sieve-has-attachments = Есть вложения

sync-dav-the-server-didnt-add-it = Сервер не добавил это.

sync-dav-the-server-didnt-say-where-it = Сервер не сообщил, куда он это поместил.

sync-dav-that-name-cant-be-used = Это название использовать нельзя.

sync-dav-the-server-didnt-change-the-binding = Сервер не переместил это и не создал ссылку.

sync-dav-that-would-put-a-collection-inside = Так коллекция оказалась бы внутри самой себя.

sync-dav-something-already-has-that-name = Что-то там уже носит это название.

sync-dav-acl-that-conflicts-with-access-the = Это противоречит доступу, который сервер держит неизменным.

sync-dav-acl-the-server-only-takes-simpler = Сервер принимает только более простой общий доступ.

sync-dav-acl-the-server-doesnt-offer-that = Сервер не предоставляет такой вид доступа.

sync-dav-acl-the-server-doesnt-know-that = Сервер не знает этого человека.

sync-dav-acl-the-server-requires-an-entry = Сервер требует доступа, который держит для себя.

sync-dav-acl-the-server-didnt-change-who = Сервер не изменил, у кого есть доступ.

sync-jcal-the-data-is-malformed = Данные календаря или контакта неверно сформированы.

sync-tzdist-the-answer-is-too-large = Ответ службы часовых поясов слишком велик.

sync-tzdist-the-address-isnt-valid = Адрес службы часовых поясов недействителен.

sync-tzdist-the-address-must-start-with-https = Адрес службы часовых поясов должен начинаться с https://.

sync-tzdist-the-service-pointed-elsewhere = Служба часовых поясов указала на другой сайт.

sync-tzdist-couldnt-reach-the-time-zone-service = Не удалось связаться со службой часовых поясов.

sync-tzdist-the-service-doesnt-have-that-zone = У службы часовых поясов нет такого часового пояса.

sync-tzdist-the-service-answered = Служба часовых поясов ответила { $status }.

sync-tzdist-the-services-answer-couldnt-be-read = Ответ службы часовых поясов не удалось прочитать.

sync-tzdist-the-service-doesnt-offer-time-zones = Служба часовых поясов не предоставляет часовые пояса.

sync-caldav-share-type-a-name-or-address = Введите имя или адрес.

sync-caldav-share-the-server-didnt-keep-your-hours = Сервер календаря не сохранил ваши рабочие часы.

sync-ical-participants = Участники

sync-ical-places = Места

sync-ical-resources = Ресурсы

sync-ical-links = Ссылки

sync-ical-about = О событии

sync-ical-in-the-calendar = { $calendar ->
    [hebrew] по еврейскому календарю
    [chinese] по китайскому календарю
    [dangi] по корейскому календарю
    [ethiopic] по эфиопскому календарю
    [ethioaa] по эфиопскому календарю
    [coptic] по коптскому календарю
    [persian] по персидскому календарю
    [indian] по индийскому национальному календарю
    [buddhist] по буддийскому календарю
    [japanese] по японскому календарю
    [roc] по календарю Миньго
    [julian] по юлианскому календарю
    [islamic] по исламскому календарю
    [islamic-civil] по исламскому календарю
    [islamic-tbla] по исламскому календарю
    [islamic-rgsa] по исламскому календарю
    [islamic-umalqura] по исламскому календарю (Умм аль-Кура)
   *[other] по календарю { $calendar }
}

sync-caldav-this-calendar-cant-repeat-events-in = Этот календарь не может повторять события по календарю { $calendar }.

sync-webpush-the-push-message-is-malformed = Push-сообщение от сервера неверно сформировано.

sync-webpush-the-push-message-couldnt-be-decrypted = Push-сообщение от сервера не удалось расшифровать.

sync-jmap-push-the-push-address-isnt-valid = Адрес push не является допустимым адресом https://.

sync-jmap-push-the-server-refused-the-subscription = Сервер JMAP отклонил push-подписку: { $reason }

sync-imap-extra-that-filter-name-cant-be-used = Это название использовать нельзя.

sync-imap-extra-the-server-didnt-sign-out = Сервер IMAP не завершил сеанс.

sync-imap-extra-the-server-wont-run-scripts-for = Сервер не будет выполнять фильтры для этой папки.

sync-imap-this-accounts-mail-is-on = Почта этой учётной записи находится на { $host }. Измените сервер входящей почты на него.

sync-imap-that-folder-is-kept-on-another = Эта папка хранится на другом сервере.

sync-smtp-thats-not-a-domain-name = Это не доменное имя.

sync-smtp-the-server-cant-start-delivering-queued = { $host } нельзя попросить доставить ожидающую почту (нет ETRN).

sync-smtp-the-server-refused-to-deliver-queued = Сервер отказался доставить ожидающую почту: { $explained }

sync-smtp-odmr-doesnt-relay-mail-on-demand = { $host } не ретранслирует почту по требованию (нет ATRN).

sync-smtp-odmr-the-relay-refused = Ретранслятор отказался передать почту: { $explained }

sync-smtp-odmr-the-relay-closed-the-connection = Ретранслятор закрыл соединение.

sync-smtp-odmr-a-relayed-message-is-too-large = Ретранслированное сообщение слишком велико.

sync-smtp-odmr-the-relay-sent-too-many-messages = Ретранслятор прислал слишком много сообщений сразу.

sync-ical-related-to = Связано с

sync-ical-related = { $kind } { $target }

sync-ical-related-with-gap = { $kind } { $target } ({ $minutes } мин)

sync-ical-groups = Группы

sync-ical-data = Данные

sync-smtp-mtqp-not-a-tracking-server = Сервер не ответил как сервер отслеживания сообщений.

sync-smtp-mtqp-the-server-closed-the-connection = Сервер отслеживания закрыл соединение.

sync-smtp-mtqp-the-answer-is-too-long = Ответ сервера отслеживания слишком длинный.

sync-smtp-mtqp-refused = { $host } отказался отслеживать почту: { $explained }

sync-smtp-mtqp-wouldnt-say = { $host } не сообщил, что стало с сообщением: { $explained }

sync-smtp-mtqp-data-before-encryption = { $host } прислал данные до начала шифрования.

sync-smtp-mtqp-couldnt-find = Не удалось найти сервер отслеживания { $host }.

sync-smtp-mtqp-couldnt-connect = Не удалось подключиться к серверу отслеживания { $host }: { $error }

sync-smtp-mtqp-not-tracked = Это сообщение не отправлялось с отслеживанием.

sync-ldap-the-directory-sent-an-answer = Каталог прислал ответ, который не удалось прочитать.

sync-ldap-an-answer-from-the-directory-was-too-large = Ответ каталога был слишком велик для чтения.

sync-ldap-isnt-a-search-filter = «{ $filter }» — не поисковый фильтр, например (objectClass=person).

sync-ldap-isnt-an-ldap-address = «{ $url }» — не адрес каталога, например ldaps://ldap.example.com/dc=example,dc=com.

sync-ldap-the-address-asks-for-an-extension = Адрес каталога требует расширение { $name }, которое Picacho не поддерживает.

sync-ldap-the-directory-didnt-accept-the-user = Каталог не принял имя пользователя или пароль.

sync-ldap-the-directory-wants-a-stronger-sign = Каталог требует более надёжного входа, чем пароль по этому соединению.

sync-ldap-the-directory-has-no-entry = В каталоге нет записи { $base }. Проверьте базовое DN в его адресе.

sync-ldap-the-directory-doesnt-let-this-user = Каталог не позволяет этому пользователю читать своих людей.

sync-ldap-the-directory-sent-picacho-to-another = Каталог перенаправил Picacho на другой сервер ({ $to }). Используйте вместо этого адрес того сервера.

sync-ldap-the-directory-is-busy-or-unavailable = Каталог занят или недоступен: { $message }

sync-ldap-the-directory-answered = Каталог ответил ошибкой { $code }: { $message }

sync-ldap-the-directory-closed-the-connection = Каталог закрыл соединение. { $message }

sync-ldap-couldnt-connect-securely-to-the-directory = Не удалось безопасно подключиться к каталогу: { $error }

sync-ldap-a-client-certificate-needs-tls = Для входа с клиентским сертификатом нужно зашифрованное соединение: адрес ldaps:// или каталог, предлагающий StartTLS.

sync-ldap-the-directory-doesnt-offer-starttls = Каталог не предлагает StartTLS, поэтому его соединение нельзя зашифровать. Используйте адрес ldaps://, если он есть. { $message }

sync-ldap-sign-in-with-both-a-user-and = Укажите и пользователя (DN или user@domain для Active Directory), и пароль либо ничего, чтобы читать каталог без входа.

sync-ldap-the-directory-didnt-say-where-its = Каталог не сообщил, где его люди. Добавьте базовое DN в его адрес, например ldaps://ldap.example.com/dc=example,dc=com.

sync-ldap-type-part-of-a-name-or-address = Введите часть имени или адреса, чтобы искать в каталоге.

sync-ldap-no-directory-server-was-found = Сервер каталога не найден.

sync-ldap-name-the-directorys-server-or-its = Назовите сервер каталога (ldaps://ldap.example.com) либо укажите базовое DN с его доменом (ldap:///dc=example,dc=com) или войдите как user@domain, чтобы его можно было найти.

sync-ldap-the-current-password-is-wrong = Текущий пароль неверен.

sync-ldap-the-directory-refused-the-new-password = { $said ->
        [nothing] Каталог отклонил новый пароль.
       *[why] Каталог отклонил новый пароль: { $message }
    }

sync-ldap-the-directory-doesnt-let-you-change = Каталог не позволяет вам изменить этот пароль.

sync-ldap-changing-the-password-needs-encryption = Пароль можно изменить только по зашифрованному соединению.

sync-ldap-the-directory-doesnt-change-passwords = Каталог не предлагает смену паролей.

sync-ldap-the-directory-didnt-say-whether-the-password = Каталог не сообщил, изменён ли пароль. Если старый перестанет работать, используйте новый.

sync-ldap-write-a-new-password = Введите новый пароль.

sync-google-share-not-someone-to-share-with = Это не тот, кому можно предоставить доступ: введите его адрес.

sync-google-share-its-yours-already = Он уже ваш; предоставьте доступ кому-то другому.

sync-google-share-anyone = Все (публично)

sync-google-share-everyone-at = Все с { $domain }

sync-google-share-contacts-arent-delegated = Google не позволяет этой учётной записи делегировать свои контакты: Google Workspace позволяет это только учётным записям, которым разрешили администраторы, а другие учётные записи Google не могут.

sync-graph-share-exchange-doesnt-allow-that-access = Exchange не разрешает им такой доступ.

sync-graph-share-your-organization = Ваша организация

sync-graph-share-its-yours-already = Он уже ваш; предоставьте доступ кому-то другому.

sync-graph-share-not-an-address = Введите адрес человека, которому нужно предоставить доступ.

sync-ews-share-only-calendars-have-free-busy = Как «свободен/занят» предоставляются только календари; предоставьте это для чтения или для чтения и записи.

sync-ews-share-no-such-folder = Exchange не нашёл эту папку.

sync-ews-share-this-folder-isnt-shared = Отсюда предоставляется доступ только к календарям и папкам контактов.

sync-ews-share-too-many-entries = Доступ к этой папке предоставлен более чем { $most } людям и группам; изменяйте её общий доступ в Outlook.

sync-ews-share-an-entry-names-no-one = Exchange перечислил кого-то, кому предоставлен доступ к этой папке, не сказав кого, поэтому её общий доступ здесь не изменяется; измените его в Outlook.

sync-ews-share-everyone-in-your-organization = Все в вашей организации

sync-ews-share-people-outside-your-organization = Люди вне вашей организации

sync-ews-share-its-yours-already = Он уже ваш; предоставьте доступ кому-то другому.

sync-ews-share-not-an-address = Введите адрес человека, которому нужно предоставить доступ.

sync-oauth-dropbox-port-busy = Другое приложение использует порт { $port }, на который Dropbox возвращает вход. Закройте его и повторите попытку.

sync-oauth-dropbox-not-registered = В этой сборке Picacho нет ключа приложения Dropbox (PICACHO_DROPBOX_APP_KEY в «Настройки → Разработчик → Конфигурация»).

sync-proton-drive-no-access = Proton не даёт сеансу, с которым вошёл Picacho ({ $app }), доступа к Proton Drive. Его области: { $scopes }.

# src/sync/fido_secret.rs: security keys' hmac-secret.

fido-secret-this-security-key-isnt-set-up = Этот ключ безопасности не настроен для этого. Используйте другой или настройте этот в разделе «Настройки → Конфиденциальность».

fido-secret-this-security-key-has-no-hmac-secret = Этот ключ безопасности не может хранить секрет для Picacho (у него нет расширения FIDO2 hmac-secret). Оно есть у большинства ключей FIDO2, но не у старых ключей только с U2F.

fido-secret-this-security-key-no-longer-verifies = Этот ключ безопасности был настроен с PIN-кодом, но сейчас его нет (ключ сбросили?). Снова задайте на нём PIN-код или используйте другой ключ.

fido-secret-the-security-key-didnt-answer = Ключ безопасности не ответил. Повторите попытку.

sync-smtp-the-plus-address-tag-isnt-valid = «{ $tag }» не может быть меткой плюс-адреса: используйте буквы, цифры, «-», «_» или «.», до 40, для адреса без собственного «+».

sync-dav-server-collections-made-elsewhere = Календари, списки задач, блокноты и адресные книги создаются в Picacho или в их аккаунте.
sync-dav-server-collections-deleted-elsewhere = Календари, списки задач, блокноты и адресные книги удаляются в Picacho или в их аккаунте.
sync-dav-server-read-only = Для этого приложения эта коллекция доступна только для чтения.
sync-dav-server-utf8 = Элементы отправляются как текст UTF-8.
sync-dav-server-wrong-kind = Это не элемент того типа, что в этой коллекции.
sync-dav-server-report-of-collection = Отчёты запрашиваются у календаря или адресной книги.
sync-dav-server-report-not-offered = Этот отчёт не поддерживается.
sync-dav-server-this-device-only = Подключаться могут только приложения на этом устройстве.
sync-dav-server-no-web-pages = Веб-страницы не могут подключаться.
sync-dav-server-sign-in = Войдите с именем пользователя и паролем приложения, которые Picacho выдал этому приложению.
sync-dav-server-too-large = Слишком большой объём.
sync-dav-server-wrong-password = Это не пароль приложения от Picacho, или он отозван.
sync-dav-server-not-answered = Не удалось ответить на запрос.

sync-tuta-tuta-ended-this-session-sign-in = Tuta завершила этот сеанс. Войдите снова.
sync-tuta-couldnt-reach-tuta = Не удалось связаться с Tuta: { $why }
sync-tuta-tuta-doesnt-accept-this-version = Tuta не принимает эту версию Picacho. Обновите Picacho.
sync-tuta-tuta-says-this-account-cant = По словам Tuta, этот аккаунт сейчас нельзя использовать.
sync-tuta-tuta-didnt-accept-that-email = Tuta не приняла этот адрес и пароль.
sync-tuta-this-sign-in-has-ended = Этот вход завершён. Начните заново.
sync-tuta-enter-the-code-from-your = Введите код из приложения-аутентификатора.
sync-tuta-tuta-didnt-accept-that-code = Tuta не приняла этот код. Введите текущий.
sync-tuta-this-tuta-account-has-no = У этого аккаунта Tuta нет почтового ящика.
sync-tuta-that-folder-no-longer-exists = Этой папки больше нет в Tuta.
sync-tuta-that-attachment-is-no-longer = Этого вложения больше нет в Tuta.
sync-tuta-the-message-couldnt-be-read = Не удалось прочитать сообщение.
sync-tuta-isnt-one-of-this-tuta = { $from } не является адресом этого аккаунта Tuta.
sync-tuta-these-addresses-dont-exist = Этих адресов не существует: { $addresses }
sync-tuta-this-message-is-no-longer = Этого сообщения больше нет в Tuta.

sync-proton-unavailable = В этой копии Picacho нет регистрации приложения Proton, поэтому Proton Mail подключается только через Proton Mail Bridge. Её можно добавить в Настройки → Разработчик.
sync-tuta-unavailable = В этой копии Picacho нет версии клиента Tuta, поэтому Tuta Mail нельзя добавить. Её можно задать в Настройки → Разработчик.

sync-tuta-the-contact-couldnt-be-read = Не удалось прочитать контакт.
sync-tuta-that-calendar-no-longer-exists = Этого календаря больше нет в Tuta.
sync-tuta-the-event-couldnt-be-read = Не удалось прочитать событие.

sync-tuta-only-shares-with-tuta-users = { $address } — не адрес Tuta. Tuta делится календарями только с пользователями Tuta.

sync-fido-use-a-security-key-here = Используйте здесь ключ безопасности.

sync-ical-travel-time = Время в пути

sync-ical-travel-minutes = { $minutes } мин

sync-ical-location-reminders = Напоминания в месте

sync-ical-on-arriving = По прибытии: { $places }

sync-ical-on-leaving = При выходе: { $places }

sync-ical-on-connecting = При подключении к автомобилю

sync-ical-on-disconnecting = При выходе из автомобиля

sync-ical-reminder = Напоминание

sync-ical-formatted-notes = Заметки с форматированием

sync-ical-not-a-description = По этому адресу нет описания, которое можно показать.

sync-imap-preauth-before-starttls = Сервер IMAP пропустил STARTTLS (PREAUTH), поэтому Picacho закрыла незашифрованное соединение

sync-imap-context-no-result = Сервер IMAP не прислал результат для поиска, который он поддерживает в актуальном состоянии

sync-imap-context-invalid-update = Недопустимое обновление поиска IMAP

sync-jmap-this-server-cant-sort-mail-so = Этот сервер не умеет так сортировать почту.

sync-jmap-this-folder-is-no-longer-on = Этой папки на сервере больше нет.

sync-jmap-this-jmap-server-doesnt-share-folders = Этот сервер JMAP не открывает папки другим: у него нет справочника людей.

sync-jmap-the-server-didnt-share-the-folder = Сервер не открыл доступ к папке: { $error }

sync-jmap-this-jmap-server-takes-no-uploads = Этот сервер JMAP не принимает загрузки.

sync-jmap-this-jmap-server-offers-no-downloads = Этот сервер JMAP не предлагает скачивание.

sync-jmap-this-jmap-server-keeps-no-files = Этот сервер JMAP не хранит файлы.

sync-jmap-the-server-didnt-keep-the-file = Сервер не сохранил файл: { $error }

sync-jmap-the-server-has-no-place-for-files = На сервере нет папки, в которую Picacho может помещать файлы.

sync-jmap-the-file-is-too-large-to-attach = Файл слишком большой, чтобы его вложить.

sync-jmap-this-jmap-server-doesnt-snooze = Этот сервер JMAP сам не откладывает письма.

sync-jmap-the-server-didnt-snooze = Сервер не отложил сообщение: { $error }

sync-jmap-it-changed-on-the-server-meanwhile = Тем временем оно изменилось на сервере. Посмотрите на него ещё раз и повторите попытку.

sync-jscal-task-lists-have-no-free-busy = Списки задач открываются для чтения или для чтения и записи; свободное/занятое время — только у календарей.

sync-jscal-enter-an-email-address = Введите адрес электронной почты.

sync-jscal-the-server-didnt-add-the-invitation-address = Сервер не добавил адрес: { $error }

sync-jscal-the-server-didnt-change-the-invitation-address = Сервер не изменил адрес: { $error }

sync-jscal-the-server-didnt-remove-the-invitation-address = Сервер не удалил адрес: { $error }

sync-jscal-a-shared-calendar-cant-be-the-default = Календарь, к которому вам открыт доступ, нельзя сделать календарём по умолчанию на сервере.

sync-jscal-the-server-didnt-keep-the-default = Сервер не сохранил значение по умолчанию: { $error }

sync-oauth-dav-the-servers-sign-in-settings-must-be-https = Настройки входа сервера нужно читать по https.

sync-oauth-dav-the-servers-sign-in-settings-are-for-another = Настройки входа сервера относятся к другому серверу.

sync-oauth-dav-the-server-doesnt-take-tokens-picacho-sends = Сервер не принимает токены входа в том виде, в каком их отправляет Picacho.

sync-oauth-dav-doesnt-offer-browser-sign-in = { $host } не поддерживает вход через браузер. Используйте пароль.

sync-oauth-dav-doesnt-let-apps-register = Вход на сервер не позволяет регистрировать приложения. Введите ID клиента, который его администратор выдал для Picacho, или используйте пароль.

sync-oauth-dav-sign-in-to-the-server-again = Срок действия входа истёк. Войдите на сервер снова.

sync-proton-kt-data-old = Данные Key Transparency в этой сборке от { $date }, они слишком старые для проверки. Обновите Picacho.

sync-proton-kt-recipient-failed = { $count ->
    [one] Не отправлено: Key Transparency не смогла проверить ключи, выданные Proton для { $address } ({ $why }).
   *[other] Не отправлено: Key Transparency не смогла проверить ключи, выданные Proton для { $address } и ещё { $count } получателей ({ $why }).
}

sync-proton-pin-mismatch = { $host } ответил сертификатом, который не принадлежит Proton, поэтому Picacho не стала подключаться. Возможно, что-то в этой сети читает ваши соединения. ({ $why })

sync-sasl-no-sign-in-can-act-as = { $host } не предлагает способа входа, который позволял бы действовать от имени { $name }.

sync-proton-calendar-not-a-repeat = В это время событие не повторяется.

sync-proton-share-not-an-address = { $address } — не адрес электронной почты.

sync-proton-share-purpose-too-long = Метка должна быть не длиннее { $most } символов.

sync-proton-share-only-your-own = Делиться и создавать ссылки можно только для собственных календарей Proton.

sync-proton-share-not-with-yourself = Это один из ваших собственных адресов.

sync-proton-share-too-many = Календарём Proton можно поделиться не более чем с { $most } людьми.

sync-proton-share-not-a-proton-user = { $address } не пользователь Proton. Календарями Proton можно делиться только с пользователями Proton.

sync-proton-share-too-many-links = У календаря Proton может быть не более { $most } ссылок.

sync-proton-share-invitation-gone = Этого приглашения больше нет.

sync-proton-share-not-your-address = Доступ к этому календарю дан адресу, который не принадлежит этой учётной записи.

sync-proton-share-not-verified = Подпись приглашения не совпадает с ключом, закреплённым для { $from }, поэтому оно не принято.

sync-proton-meet-not-made = Proton Meet не создал встречу.

sync-proton-busy-bad-range = Запрошенный период заканчивается раньше, чем начинается.

sync-proton-group-needs-a-name = Дайте группе название.

sync-proton-group-name-too-long = Название группы должно быть не длиннее { $most } символов.

sync-proton-group-not-a-contact = Proton хранит группы отдельно от контактов. Создайте новый контакт для группы.

sync-proton-group-gone = В Proton этой группы больше нет. Обновите контакты.

sync-proton-group-exists = Группа с названием «{ $name }» уже есть.

sync-proton-group-only-proton-contacts = В группе Proton могут быть только ваши контакты Proton.

sync-proton-group-not-changed = Proton не изменил группу: { $message }

sync-ical-numbered-month = { $leap ->
    [yes] високосный месяц { $month }
   *[no] месяц { $month }
}

sync-ical-skip = { $skip ->
    [backward] (раньше, если такой даты нет)
   *[forward] (позже, если такой даты нет)
}

sync-dav-server-not-kept = Свойства здесь не сохраняются.

sync-dav-server-gone = Этого элемента больше нет.

sync-dav-server-not-bound = Здесь элемент нельзя поместить более чем в одну коллекцию.

sync-dav-server-sharing-off = Приложениям нельзя делиться коллекциями. Включите это в настройках Picacho.

sync-dav-server-no-free-busy = Запросы свободного и занятого времени здесь не обрабатываются.

sync-dav-server-no-attachments = Файлы для элементов здесь не хранятся.

sync-dav-server-items-only = Копируются, перемещаются и привязываются только элементы. Календари и адресные книги остаются на месте.

sync-tuta-no-security-key-picacho-can-use = Ни один из ключей безопасности этого аккаунта здесь использовать нельзя. Подтвердите вход на другом устройстве.

sync-tuta-tuta-didnt-accept-that-security-key = Tuta не приняла этот ключ безопасности.

sync-tuta-not-approved-in-time = Вход не подтвердили вовремя. Повторите попытку.

sync-tuta-the-sign-in-was-declined = Вход отклонён или завершён. Начните заново.

sync-tuta-shared-folder-fixed = Собственные папки общего почтового ящика нельзя переименовать или удалить.

sync-tuta-too-many-rules = Tuta хранит не более { $most } правил для входящих.

sync-tuta-cant-leave-own-calendar = Это ваш календарь. Лучше удалите его.

sync-tuta-list-not-an-address = { $address } — не адрес электронной почты.

sync-tuta-list-too-long = В списке контактов может быть не более { $most } адресов.

sync-tuta-list-name-it = Дайте списку контактов название.

sync-tuta-list-gone = Этого списка контактов больше нет.

sync-tuta-list-read-only = Этот список контактов открыт вам только для чтения.

sync-tuta-template-name-it = Задайте заголовок.

sync-tuta-template-too-long = Слишком длинное, чтобы хранить в Tuta.

sync-tuta-template-tag = Сокращение не может содержать пробелы и должно быть не длиннее 64 символов.

sync-tuta-template-language = Используйте коды языков вроде en или de, каждый один раз.

sync-tuta-template-write-it = Сначала введите текст.

sync-tuta-template-gone = В Tuta этого больше нет.

sync-tuta-template-group-gone = Этой группы шаблонов больше нет.

sync-tuta-template-read-only = Эта группа шаблонов открыта вам только для чтения.

sync-tuta-template-not-yours-to-share = Поделиться этой группой шаблонов может только её владелец или тот, кому он это разрешил.

sync-proton-address-invalid = Это недопустимый адрес.

sync-proton-already-sent = Proton уже отправил это сообщение.

sync-proton-color-invalid = Выберите цвет вроде #3366ff.

sync-proton-domain-invalid = Это недопустимое имя домена.

sync-proton-eo-too-large = Это защищённое паролем сообщение слишком велико, чтобы открыть его здесь.

sync-proton-eo-unreadable = Не удалось прочитать это защищённое паролем сообщение.

sync-proton-expiration-too-soon = Выберите срок действия не раньше чем через 15 минут.

sync-proton-hint-too-long = Подсказка к паролю должна быть короче { $most } символов.

sync-proton-import-host-invalid = Это недопустимое имя сервера.

sync-proton-import-refused = Proton не начал импорт.

sync-proton-no-such-recipient = { $address } не существует.

sync-proton-password-too-short = Используйте пароль не короче { $least } символов.

sync-proton-reply-too-long = Автоответ слишком длинный.

sync-proton-schedule-in-the-past = Выберите время в будущем.

sync-proton-signature-too-long = Подпись слишком длинная.

sync-proton-undo-too-late = Отменить уже поздно: сообщение отправлено.

sync-proton-wrong-password = Неверный пароль.

sync-proton-eo-reply-empty = Сначала напишите ответ.

sync-proton-eo-reply-too-long = Этот ответ слишком длинный.

sync-proton-eo-too-many-replies = Proton больше не принимает ответы на это сообщение.

sync-proton-sieve-problem = Строка { $line }, столбец { $column }: { $message }

sync-proton-security-needs-password = Для этого Proton запрашивает ваш пароль. Введите его в поле пароля и повторите попытку.

sync-proton-security-wrong-password = Proton не принял этот пароль.

sync-proton-security-needs-code = Для этого Proton запрашивает код из приложения-аутентификатора. Введите его рядом с паролем и повторите попытку.

sync-proton-security-no-such-level = Это не параметр журнала входов.

sync-proton-security-not-this-session = Это собственный сеанс Picacho. Чтобы завершить его, удалите аккаунт.

sync-proton-security-no-such-session = Этого сеанса больше нет.

sync-proton-security-no-such-address = Этот адрес больше не относится к этому аккаунту.

sync-proton-security-key-not-usable = Picacho не может использовать этот ключ. Сначала разблокируйте его в настройках Proton.

sync-proton-security-compromised-not-primary = Ключ, помеченный как скомпрометированный, не может быть основным.

sync-proton-security-primary-stays = Основной ключ нельзя пометить или удалить. Сначала сделайте основным другой ключ.

sync-proton-security-not-a-private-key = Вставьте закрытый ключ OpenPGP в формате armored.

sync-proton-security-key-passphrase-wrong = Эта парольная фраза не разблокирует ключ.

sync-proton-security-key-unreadable = Не удалось прочитать ключ: { $why }

sync-proton-security-encryption-fixed = Proton не позволяет менять шифрование для этого адреса.

sync-proton-aliases-pass-has-no-pgp = У псевдонимов Proton Pass нет настройки PGP: их почта хранится в зашифрованном виде в вашем почтовом ящике Proton.

sync-proton-drive-no-such-item = Этого элемента больше нет в Proton Drive.

sync-proton-drive-bad-name = Это название нельзя использовать в Proton Drive.

sync-proton-drive-not-a-file = Загружать можно только файлы.

sync-proton-drive-download-failed = Не удалось скачать.

sync-proton-drive-damaged = Файл пришёл повреждённым, поэтому не сохранён.

sync-proton-pass-vault = Хранилище

sync-proton-pass-username = Имя пользователя

sync-proton-pass-email = Электронная почта

sync-proton-pass-password = Пароль

sync-proton-pass-passkeys = Passkey

sync-proton-pass-cardholder = Владелец карты

sync-proton-pass-card-number = Номер карты

sync-proton-pass-expires = Срок действия

sync-proton-pass-security-code = Код безопасности

sync-proton-pass-pin = PIN

sync-proton-pass-full-name = Полное имя

sync-proton-pass-phone = Телефон

sync-proton-pass-birthdate = Дата рождения

sync-proton-pass-organization = Организация

sync-proton-pass-address = Адрес

sync-proton-pass-postal-code = Почтовый индекс

sync-proton-pass-city = Город

sync-proton-pass-region = Область или регион

sync-proton-pass-country = Страна

sync-proton-pass-company = Компания

sync-proton-pass-job-title = Должность

sync-proton-pass-website = Сайт

sync-proton-pass-social-security = Номер социального страхования

sync-proton-pass-passport = Номер паспорта

sync-proton-pass-license = Номер лицензии

sync-proton-pass-public-key = Открытый ключ

sync-proton-pass-private-key = Закрытый ключ

sync-proton-pass-network = Сеть

sync-proton-pass-alias = Псевдоним

sync-proton-pass-too-long = Слишком длинное, чтобы сохранить.

sync-proton-pass-needs-title = Задайте название.

sync-proton-pass-no-such-item = Этого элемента больше нет в Proton Pass.

sync-proton-pass-change-in-pass = Элементы такого типа меняйте в Proton Pass.

sync-tuta-bad-calendar-address = Это не адрес календаря, который Picacho может прочитать.

sync-tuta-calendar-name-too-long = Дайте календарю более короткое название.

sync-tuta-too-many-reminders = У календаря может быть не более 10 напоминаний по умолчанию.

sync-tuta-not-a-domain = { $domain } — не имя домена.

sync-tuta-not-an-alias = Адрес не может начинаться с «{ $local }». Используйте буквы, цифры, точки, дефисы и подчёркивания.

sync-tuta-alias-not-available = { $address } недоступен.

sync-tuta-no-more-aliases = В вашем тарифе Tuta больше нет свободных псевдонимов.

sync-tuta-primary-stays = Основной адрес нельзя отключить.

sync-tuta-name-too-long = Используйте более короткое имя.

sync-tuta-name-the-signature = Дайте подписи название.

sync-tuta-signature-too-long = Эта подпись слишком длинная.

sync-tuta-choose-a-signature = Выберите подпись для новых писем.

sync-tuta-bad-reminder = Tuta хранит напоминания в целых минутах до начала.

sync-tuta-password-too-short = Используйте пароль не короче { $least } символов.

sync-tuta-password-too-long = Этот пароль слишком длинный.

sync-tuta-recipient-keys-changed = Ничего не отправлено. Ключи этих получателей изменились с момента вашей проверки: { $addresses }

sync-tuta-message-too-large = Это сообщение слишком велико для Tuta.

sync-tuta-too-many-failed-sends = Слишком много неудачных отправок. Повторите позже.

sync-tuta-no-passwords-from-shared = Общий почтовый ящик не может отправлять письма под паролем. Уберите пароль или отправьте с собственного адреса.

sync-tuta-too-late-to-take-back = Слишком поздно: Tuta уже отправила его.

sync-tuta-wrong-external-password = Tuta не приняла этот пароль.

sync-tuta-link-outdated = Эта ссылка устарела. Откройте самую новую из полученных.

sync-tuta-not-a-protected-link = Это не ссылка на сообщение Tuta, защищённое паролем.

sync-tuta-reply-empty = Сначала напишите ответ.

sync-tuta-reply-too-long = Этот ответ слишком длинный.

sync-reply-too-many-files = В ответе может быть не больше { $most } файлов.

sync-reply-files-too-large = Файлы ответа в сумме занимают не больше { $most } МБ.

sync-tuta-cant-reply-from-here = На это сообщение нельзя ответить из его ящика Tuta.

sync-tuta-drive-none = У этого аккаунта Tuta нет Tuta Drive.

sync-tuta-drive-unreadable = Не удалось расшифровать папки Tuta Drive.

sync-tuta-drive-link-gone = Этот файл больше не передаётся из Tuta Drive.

sync-tuta-drive-link-password-empty = Введите пароль для ссылок.

sync-tuta-drive-link-password-invalid = Используйте более короткий пароль ссылки, без табуляций и переносов строк.

sync-proton-kt-key-failed = Key Transparency не смогла проверить ключи, выданные Proton для { $address } ({ $why }).

sync-proton-drive-cant-move-there = Элементы можно перемещать только в другую папку того же диска.

sync-proton-pass-totp = Секрет одноразового кода

sync-proton-pass-bad-date = Введите дату в формате ГГГГ-ММ-ДД.

sync-proton-pass-bad-totp = Это не секрет одноразового кода и не адрес otpauth://.

sync-proton-pass-file-too-large = Этот файл слишком велик, чтобы скачать его здесь.

sync-tuta-label-name = Введите название метки без «/».

sync-tuta-not-a-label = Это папка, а не метка.

sync-tuta-label-exists = Метка «{ $name }» уже есть.

sync-tuta-other-mailbox = Папку можно перемещать только внутри её почтового ящика.

sync-tuta-folder-holds-no-folders = В эту папку нельзя вкладывать другие папки.

sync-tuta-unsubscribe-link = Эта ссылка для отписки — не защищённая веб-ссылка.

sync-tuta-too-many-reported = Сообщайте о меньшем числе сообщений за раз.

sync-tuta-this-session = Это собственный сеанс Picacho. Чтобы завершить его, удалите аккаунт.

sync-tuta-wrong-password = Неверный пароль.

sync-tuta-code-doesnt-match = Код не совпадает. Проверьте ключ в приложении и повторите попытку.

sync-tuta-identity-key-not-made = Tuta не сохранила новый ключ идентификации. Повторите попытку.

sync-tuta-not-an-address = Введите один адрес электронной почты.

sync-tuta-fingerprint-changed = Ключ изменился, пока вы его сравнивали. Найдите его заново.

sync-tuta-no-identity-key = У Tuta нет ключа идентификации для { $address }.

sync-caldav-journal-not-repeating = Эта заметка не повторяется.

sync-dav-sharing-the-server-didnt-share-it = Сервер не изменил список тех, с кем он поделился.

sync-dav-sharing-invitation-gone = Этого приглашения на сервере больше нет.

sync-dav-sharing-the-server-didnt-take-the-answer = Сервер не принял ваш ответ.

sync-dav-sharing-invited = { $name } (приглашён)

sync-dav-sharing-declined = { $name } (отклонил)

sync-dav-sharing-unknown = { $name } (неизвестен серверу)

sync-dav-sharing-free-busy-isnt-shared-here = Этот сервер открывает календари для чтения или изменения, а не только для свободного/занятого времени.

sync-dav-push-the-push-couldnt-be-read = Не удалось прочитать push-уведомление календарного сервера.

sync-dav-push-the-server-didnt-subscribe = Сервер не оформил подписку на push-уведомления.

sync-caldav-proxy-the-server-has-no-delegates = На этом календарном сервере нет делегатов.

sync-caldav-proxy-not-your-own-delegate = Нельзя быть собственным делегатом.

sync-caldav-proxy-the-server-didnt-change-it = Сервер не изменил ваших делегатов.

sync-dav-edit-that-collection-has-it-already = Он уже там.

sync-fido-the-key-made-an-odd-credential = Не удалось прочитать ответ ключа. Попробуйте другой ключ.

sync-fido-the-key-made-a-credential-for-another-site = Ключ ответил для другого сайта.

sync-fido-the-key-cant-make-the-kind-of = Tuta нужен ключ P-256, а этот ключ создал ключ другого типа.

sync-tuta-new-key-not-asked-for = Tuta не запрашивала новый ключ.

sync-tuta-new-key-removed = Ключ не сохранён, так как с ним не удалось войти: { $why }

sync-tuta-new-key-not-removed = С ключом не удалось войти, и убрать его тоже не удалось. Уберите его в разделе «Двухэтапный вход». { $why }

sync-dav-out-of-time = Не хватило времени, чтобы дочитать сервер.

sync-dns-address-invalid = Это не адрес DNS через HTTPS.

sync-dns-address-not-https = Адрес должен начинаться с https://.

sync-dns-not-found = Имя не найдено.

sync-dns-address-not-tls = Укажите имя сервиса, например dns.example, или адрес tls://.

sync-dns-tls-address-invalid = Это не адрес DNS поверх TLS.

sync-dns-address-not-quic = Укажите имя сервиса, например dns.example, или адрес quic://.

sync-dns-quic-address-invalid = Это не адрес DNS поверх QUIC.

sync-dns-quic-port-refused = DNS поверх QUIC не может использовать порт 53.

sync-dns-service-without-quic = Этот сервис не поддерживает DNS поверх QUIC.

sync-dns-encrypted-unavailable = Не удаётся использовать сервис зашифрованного DNS.

sync-dns-encrypted-timed-out = Сервис зашифрованного DNS не ответил вовремя.
sync-dns-service-records-unavailable = Сервис зашифрованного DNS не смог узнать, как подключиться к { $host }.

sync-oauth-signed-request-needs-key = Этот вход принимает только подписанные запросы. Укажите закрытый ключ приложения вместо секрета клиента.

sync-oauth-exchange-not-an-access-token = Сервер входа не выдал токен доступа для этого сервера.

sync-oauth-key-kind-unsupported = Picacho принимает ключи RSA от 2048 бит, а также ключи P-256, Ed25519 и Ed448.

sync-oauth-key-alg-not-taken = Служба входа не принимает ключи { $alg }. Попросите у администратора ключ RSA или P-256.

sync-oauth-token-bound-to-another-certificate = Служба входа привязала свой токен к другому сертификату.

sync-oauth-key-unreadable = В файле нет закрытого ключа, который Picacho может прочитать. Ключи с парольной фразой не поддерживаются.

sync-oauth-pushed-request-refused = Служба входа не приняла запрос на вход.

sync-oauth-service-account-unreadable = Это не файл ключа сервисного аккаунта.

sync-oauth-service-account-google-only = Ключи сервисных аккаунтов работают только с аккаунтами Google.

sync-oauth-service-account-needs-address = Введите адрес, от имени которого действует сервисный аккаунт.

sync-oauth-device-unreadable = Служба входа прислала код, который Picacho не может использовать.

sync-oauth-device-expired = Срок действия кода истёк. Попробуйте ещё раз.

sync-oauth-device-not-offered = Этот аккаунт не может войти на другом устройстве.

sync-oauth-step-up-sign-in-again = Сервер требует более свежего или надёжного входа. Войдите снова.

sync-oauth-step-up-still-refused = Сервер по-прежнему не принимает этот вход. Спросите у его администратора, что требуется.

sync-oauth-step-up-unmet = Служба входа не может выполнить вход так, как требует сервер. Обратитесь к администратору.

sync-sieve-this-server-cant-add-invitations = Этот сервер не может добавлять приглашения в календарь из фильтра.

sync-sieve-only-one-filter-can-add = Добавлять приглашения в календарь может только один фильтр.

sync-sieve-a-filter-that-refuses-mail = Фильтры не могут одновременно отклонять почту и добавлять приглашения в календарь.

sync-sieve-enter-the-time-mail-comes-back = Введите время, когда письма вернутся, например 08:00.

sync-sieve-this-server-cant-snooze = Этот сервер не может откладывать письма фильтром.

sync-sieve-a-filter-cant-refuse-and-snooze = Фильтр не может одновременно отклонять и откладывать письма.

sync-sieve-parse-snooze-takes-times = Для «snooze» нужен один список времени.
