# Picacho по-русски (перевод locales/en; там же комментарии к каждому
# сообщению).

sync-proxy-connection-failed = не удалось подключиться: { $error }

sync-proxy-auth-required = прокси запрашивает имя пользователя и пароль

sync-proxy-auth-rejected = прокси не принял имя пользователя и пароль

sync-proxy-refused = прокси отказал: { $reason }

sync-proxy-garbled = Picacho не понял ответ прокси

sync-proxy-unsendable = имя сервера или учётные данные нельзя отправить прокси

sync-proxy-closed-early = прокси закрыл соединение

sync-proxy-timed-out = время ожидания истекло

sync-proxy-proxy-unresolved = не удалось определить адрес прокси по имени

sync-proxy-unresolved = не удалось определить адрес { $host }

sync-proxy-inside = { $host } ведёт на этот компьютер или в его сеть, куда это подключение обращаться не может

sync-proxy-could-not-connect = Не удалось подключиться к { $host }:{ $port }: { $error }

sync-proxy-proxied-inside = { $host } не запрашивался через прокси, который мог бы обратиться к этому компьютеру или его сети (см. «Настройки → Чтение»)

sync-proxy-through-failed = Не удалось подключиться к { $host }:{ $port } через прокси { $proxy }: { $error }

sync-proxy-unsupported = К прокси { $proxy } подключаются по TLS, а почтовые подключения этого не поддерживают

sync-proxy-socks-general-failure = общий сбой

sync-proxy-socks-not-allowed = не разрешено его правилами

sync-proxy-socks-network-unreachable = сеть недоступна

sync-proxy-socks-host-unreachable = сервер недоступен

sync-proxy-socks-connection-refused = соединение отклонено сервером

sync-proxy-socks-ttl-expired = соединение истекло по пути

sync-proxy-socks-command-not-supported = он не поддерживает подключение

sync-proxy-socks-address-not-supported = он не поддерживает такой тип адреса

sync-proxy-socks-code = ответ { $code }

sync-proxy-pac-bad-url = Адрес файла PAC должен начинаться с http://, https:// или file://.

sync-proxy-pac-too-large = Файл PAC больше 1 МБ.

sync-proxy-pac-unreadable = Файл PAC не является допустимым JavaScript: { $error }

sync-proxy-pac-no-function = В файле PAC нет функции FindProxyForURL.

sync-proxy-pac-too-slow = Файл PAC слишком долго отвечал.

sync-proxy-pac-timed-out = Файл PAC не ответил вовремя.

sync-proxy-pac-busy = Файл PAC занят ответами на другие запросы.

sync-proxy-pac-wedged = Файл PAC перестал отвечать.

sync-proxy-pac-stopped = Рабочий процесс файла PAC остановлен.

sync-proxy-pac-failed = Не удалось использовать файл PAC: { $error }

sync-proxy-problem-host = Введите имя или адрес сервера прокси.

sync-proxy-problem-port = Введите порт прокси (1–65535).

sync-proxy-problem-user = Имя пользователя слишком длинное или содержит символы, которые прокси не принимает (в имени пользователя HTTP-прокси не может быть двоеточия).

sync-proxy-problem-password = Пароль слишком длинный (не более 255 байт) или содержит переводы строк.

sync-proxy-problem-tor-host = Введите адрес, который слушает Tor, например 127.0.0.1.

sync-proxy-problem-tor-port = Введите порт SOCKS Tor: 9050 или 9150 для Tor Browser.

sync-proxy-problem-pac-url = Введите адрес файла PAC, начинающийся с http://, https:// или file://.

sync-proxy-problem-bypass = Список серверов для прямого подключения слишком длинный или содержит переводы строк и другие управляющие символы.

sync-proxy-test-through = Подключено к { $server } через { $proxy }.

sync-proxy-test-direct = Подключено к { $server } напрямую (эти настройки не используют для него прокси).

sync-proxy-test-reached = Прокси по адресу { $proxy } доступен. Добавьте учётную запись, чтобы проверить подключение целиком через него.

sync-proxy-test-unreachable = Не удалось связаться с прокси по адресу { $proxy }: { $error }

sync-proxy-test-pac-loaded = Файл PAC загружен. Добавьте учётную запись, чтобы проверить подключение целиком через него.

sync-proxy-test-nothing = Эти настройки не используют собственный прокси.

network-proxy = Прокси

network-explained = Подключения Picacho к веб-службам и (если не отключить) к почтовым серверам могут идти через прокси. Серверы на этом компьютере, например Proton Mail Bridge, всегда подключаются напрямую.

network-mode-system = Системный

network-mode-direct = Без прокси

network-mode-manual = Вручную

network-mode-tor = Tor

network-mode-pac = Автоматически (PAC)

network-system-web = Веб-запросы используют системный прокси: { $proxy }.

network-system-web-none = В системе не задан прокси для веб-запросов.

network-system-mail = Почтовые серверы используют прокси из ALL_PROXY: { $proxy }.

network-system-mail-none = Почтовые серверы подключаются напрямую: ALL_PROXY, настройка для всех протоколов, не задана (HTTP_PROXY и HTTPS_PROXY относятся только к веб-запросам).

network-direct-explained = Все серверы подключаются напрямую, независимо от системных настроек прокси.

network-kind = Тип

network-host = Сервер

network-host-placeholder = proxy.example.com

network-port = Порт

network-user = Имя пользователя

network-password = Пароль

network-optional = Необязательно

network-password-kept = Пароль сохранён; оставьте поле пустым, чтобы сохранить его.

network-password-forgotten = Сохранённый пароль будет забыт при сохранении.

network-forget-password = Забыть пароль

network-keep-password = Сохранить пароль

network-remote-dns = Определять имена через прокси

network-remote-dns-caption = Прокси находит адрес каждого сервера, поэтому DNS этого компьютера не узнаёт, к каким серверам подключается Picacho.

network-bypass = Подключаться напрямую к

network-bypass-caption = Серверы, к которым подключаются не через прокси, через запятую: имена (имя охватывает и его поддомены), адреса или диапазоны вроде 10.0.0.0/8 и <local> для имён без точки.

network-bypass-placeholder = intranet.example.com, 10.0.0.0/8, <local>

network-mail-too = Использовать для почтовых серверов

network-mail-too-caption = IMAP, POP3, SMTP и ManageSieve тоже подключаются через прокси, а не только веб-запросы. HTTP-прокси должен разрешать CONNECT к почтовым портам.

network-tor-explained = Tor должен быть запущен на этом компьютере. Все подключения идут через него, каждый сервер по собственной цепочке, и ничего не идёт в обход: если Tor не запущен, ничего не подключается.

network-tor-host = Адрес Tor

network-tor-port = Порт SOCKS

network-tor-port-caption = 9050 для службы Tor, 9150 для Tor Browser.

network-tor-privacy = С Tor Picacho сам не определяет имена, поэтому не проверяет записи DKIM, SPF и DMARC отправителей и записи DANE серверов.

network-pac-url = Адрес файла PAC

network-pac-url-caption = Файл автоматической настройки прокси, который использует ваша сеть (часто wpad.dat), по адресу http://, https:// или file://. Он всегда загружается напрямую.

network-pac-credentials = Для прокси, которые называет файл PAC и которые спрашивают, кто подключается:

network-pac-last-error = Файл PAC в последний раз завершился ошибкой: { $error }. Picacho подключается напрямую, пока он не заработает.

network-test = Проверить

network-testing = Проверка…

network-save = Сохранить

network-saving = Сохранение…

network-saved = Настройки сети сохранены.




sync-proxy-kerberos-not-through-tor = Вход через Kerberos не может идти через Tor: системный Kerberos сам обращается к серверам вашей области, что шло бы в обход Tor. Выберите другой вариант в «Настройки → Сеть» или войдите другим способом.

network-kerberos-tor = Учётные записи, входящие через Kerberos, не подключаются через Tor: системный Kerberos обращался бы к серверам вашей области в обход него.

network-kerberos-direct = Вход через Kerberos обращается к серверам вашей области так, как настроен системный Kerberos (krb5.conf или домен Windows), а не через этот прокси; сами почтовые серверы по-прежнему подключаются через него.

sync-proxy-pac-stopped-running = Файл PAC остановлен: он работал слишком долго или использовал слишком много памяти.

sync-proxy-pac-no-process = Не удалось запустить процесс для выполнения файла PAC: { $error }

## Собственные сетевые настройки учётной записи

network-applies-to = Настройки для
network-applies-to-profile = Все учётные записи (профиль)
network-account-own = { $account } (свои настройки)
network-account-explained = { $account } может подключаться по-своему, а не как в профиле: через Tor или собственный прокси либо напрямую к своим серверам, а остальные учётные записи сохраняют настройки профиля.
network-accounts-own = Учётные записи со своими настройками: { $accounts }.
network-mode-profile = Как в профиле
network-account-follows = { $account } следует настройкам профиля ({ $mode }).
network-account-everything = Все подключения этой учётной записи идут этим путём: к её почтовым серверам и её веб-запросы.
network-proton-push-tor = Push-уведомления Proton Mail не приходят через Tor: они приходят по собственному подключению Firebase, которое шло бы в обход него. Вместо этого Picacho проверяет новую почту.
sync-proxy-proton-push-not-through-tor = Push-уведомления Proton Mail не могут идти через Tor: они приходят по собственному подключению Firebase, которое шло бы в обход Tor. Вместо этого Picacho проверяет новую почту.
sync-proxy-webview-cannot-follow = Proton хочет убедиться, что это вы, но его проверку нельзя показать здесь с этими сетевыми настройками: её окно не может использовать прокси, требующий пароль, а в этой системе — вообще никакой прокси. Чтобы войти, выберите другой вариант в «Настройки → Сеть», а затем снова этот.

network-set-by-organization = Ваша организация задаёт, как Picacho подключается, поэтому эти настройки здесь изменить нельзя.

network-organization-default = Ваша организация предлагает эти настройки; ваши собственные при сохранении их заменят.

network-doh-explained = Искать имена серверов через зашифрованную службу, чтобы ваша сеть не видела, к каким серверам подключается Picacho.

network-doh-service = Служба

network-doh-off = Выкл. (DNS системы)

network-doh-custom = Свой

network-doh-address = Адрес

network-doh-address-caption = https-адрес службы, например https://dns.example/dns-query.

network-doh-tor = Когда включён Tor, имена ищет Tor.

network-encrypted-dns = Зашифрованный DNS

network-dns-protocol = Протокол

network-dns-over-https = DNS поверх HTTPS

network-dns-over-tls = DNS поверх TLS

network-dot-address-caption = Имя сервиса и порт, если он не 853, например dns.example или dns.example:853.

network-dns-over-quic = DNS поверх QUIC

network-doh-network = DNS-сервер моей сети

network-doh-network-caption = Шифруется, если DNS-сервер вашей сети это поддерживает, иначе имена ищутся как при выключенном.

network-dns-now-checking = Проверяем, что поддерживает ваша сеть…

network-dns-now-encrypted = Сейчас шифруется: { $protocol }, DNS-сервер вашей сети ({ $resolver }).

network-dns-now-not-offered = Сейчас не шифруется: DNS-сервер вашей сети не предлагает зашифрованного подключения, подходящего для Picacho.

network-dns-now-unverified = Сейчас не шифруется: DNS-сервер вашей сети предлагает шифрование, но Picacho не удалось подтвердить, что сервер принадлежит ему.

network-dns-now-local = Сейчас Picacho не шифрует: отвечает DNS-сервер на этом компьютере, и Picacho не может узнать, шифрует ли он.
