# Picacho по-русски (перевод locales/en; там же комментарии к каждому
# сообщению).

diagnostics-title = Диагностика синхронизации
diagnostics-intro = Как прошли подключения Picacho к серверам каждой учётной записи: что, по словам серверов, они умеют (и какие RFC это определяют), как были защищены подключения и как прошли последние синхронизации.
diagnostics-no-accounts = Добавьте учётную запись, чтобы увидеть её диагностику.
diagnostics-loading = Загрузка…
diagnostics-refresh = Обновить
diagnostics-copy-summary = Скопировать сводку
diagnostics-summary-copied = Сводка скопирована без паролей, токенов и ваших адресов
diagnostics-overview = Обзор
diagnostics-provider = Поставщик
diagnostics-sign-in = Вход
diagnostics-sign-in-password = Пароль
diagnostics-sign-in-oauth = Вход в браузере (OAuth)
diagnostics-sign-in-kerberos = Kerberos
diagnostics-sign-in-certificate = Сертификат клиента
diagnostics-sign-in-app-password = Пароль приложения
diagnostics-last-success = Последняя успешная синхронизация
diagnostics-never = Никогда
diagnostics-last-error = Последняя ошибка
diagnostics-none = Нет
diagnostics-runs = Последние синхронизации и отправки
diagnostics-failures = С ошибкой
diagnostics-failing-now = Ошибок подряд
diagnostics-median = Обычное время синхронизации
diagnostics-slowest = Самая долгая синхронизация
diagnostics-servers = Серверы
diagnostics-role-incoming = Входящая почта
diagnostics-role-outgoing = Исходящая почта
diagnostics-role-api = Почтовый API
diagnostics-role-identity = Исходящая почта для { $address }
diagnostics-role-other = Также подключались
diagnostics-security-tls = TLS
diagnostics-security-starttls = STARTTLS
diagnostics-last-connection = Последнее подключение
diagnostics-not-connected-yet = Подключений пока не было. Оно будет записано при следующем подключении Picacho.
diagnostics-handshake-failed = Согласование TLS не удалось: { $error }
diagnostics-verified = Сертификат проверен
diagnostics-by-exception = Принят по исключению для сертификата
diagnostics-client-certificate = Ваш сертификат клиента был предъявлен
diagnostics-seen = Записано { $when }
diagnostics-certificate = Сертификат
diagnostics-issued-by = Выдан: { $issuer }
diagnostics-valid-until = Действителен до { $date }
diagnostics-expired = Истёк { $date }
diagnostics-capabilities = Возможности
diagnostics-not-heard-yet = Пока неизвестны. Они будут записаны при следующем входе Picacho.
diagnostics-sasl = Предлагаемые способы входа
diagnostics-detail-greeting = Приветствие
diagnostics-detail-before-sign-in = Только до входа
diagnostics-detail-software = Программа сервера
diagnostics-detail-push = Push-уведомления
diagnostics-recent-syncs = Последние синхронизации
diagnostics-no-runs = Синхронизаций пока не записано.
diagnostics-run-sync = Синхронизация
diagnostics-run-send = Отправка
diagnostics-run-ok = Готово
diagnostics-run-retried = со второй попытки
diagnostics-checks = Проверки безопасности
diagnostics-checks-caption = Подключается к каждому серверу, чтобы посмотреть его TLS и сертификат, и запрашивает в DNS его записи DANE, а также записи MX, MTA-STS и TLS-RPT домена вашей почты. Отправляется только необходимое для этого: ни пароля, ни писем.
diagnostics-run-checks = Проверить
diagnostics-checking = Проверка…
diagnostics-checked-at = Проверено { $when }
diagnostics-refused = Отклонено: { $error }
diagnostics-problems = Проблемы
diagnostics-chain = Сертификаты, показанные сервером
diagnostics-dnssec-secure = Подписано DNSSEC
diagnostics-dnssec-insecure = Не подписано DNSSEC
diagnostics-dnssec-bogus = Проверка DNSSEC не пройдена
diagnostics-dane-none = Записей TLSA нет
diagnostics-dane-unsigned = Записи TLSA есть, но они не подписаны DNSSEC, поэтому не учитываются
diagnostics-dane-bogus = Записи TLSA не проходят проверку DNSSEC
diagnostics-dane-matched = Совпадает с сертификатом сервера ({ $record })
diagnostics-dane-mismatch = Ни одна запись TLSA не совпадает с сертификатом сервера
diagnostics-dane-unusable = Ни одна из записей TLSA не относится к типам, которые определяет DANE
diagnostics-dane-not-compared = Не удалось увидеть сертификат сервера для сравнения
diagnostics-domain = Почтовый домен { $domain }
diagnostics-domain-caption = Как другие серверы доставляют вам почту.
diagnostics-mx = Почтовые серверы (MX)
diagnostics-mx-none = Записей MX нет
diagnostics-mta-sts-none = Политика MTA-STS не опубликована
diagnostics-mta-sts-no-policy = Запись MTA-STS опубликована, но её политика не найдена
diagnostics-mta-sts-enforce = Обязательная
diagnostics-mta-sts-testing = Только тестирование
diagnostics-mta-sts-off = Выключена
diagnostics-mta-sts-covers-all = Политика называет все узлы MX
diagnostics-mta-sts-uncovered = Политика не называет эти узлы MX: { $hosts }
diagnostics-tls-rpt-none = Отчёты TLS не запрашиваются
diagnostics-mx-dane-usable = Защищено DANE
diagnostics-mx-dane-none = Пригодных записей DANE нет
diagnostics-rejections = Недавно отклонённые сертификаты
diagnostics-export-title = Пакет диагностики
diagnostics-export-caption = ZIP-файл для отчёта об ошибке: то, что эта страница показывает для каждой учётной записи, выполненные вами проверки и собственные сообщения журнала Picacho. Пароли, токены, ваши адреса и имена, названия ваших папок и вся почта в него не попадают.
diagnostics-export = Экспортировать обезличенный пакет диагностики
diagnostics-exported = Пакет диагностики сохранён
diagnostics-clear-title = Очистить записанную диагностику
diagnostics-clear-caption = Забывает записанные синхронизации каждой учётной записи и то, что стало известно о её серверах. Дальнейшие синхронизации снова будут записываться.
diagnostics-clear-body = Записанные синхронизации каждой учётной записи, их ошибки и то, что стало известно о её серверах, будут забыты. Ваша почта и настройки не изменятся.
diagnostics-clear = Очистить
diagnostics-cleared = Записанная диагностика очищена

diagnostics-health-mx-null = Не принимает почту (нулевая MX)
diagnostics-health-spf-none = Нет записи SPF: получатели не могут знать, каким серверам разрешено отправлять от имени домена
diagnostics-health-spf-lookups-ok = Запросов DNS: { $n } из 10, которые выполняют получатели
diagnostics-health-spf-lookups = Запросов DNS: { $n }; получатели выполняют 10, остальное считают сбоем
diagnostics-health-spf-neutral-all = Оканчивается на «?all»: письма с других серверов нейтральны, а не отклонены
diagnostics-health-spf-several = Несколько записей SPF: получатели считают сбоем их все
diagnostics-health-spf-ptr = Использует «ptr», на который получателей просят не полагаться
diagnostics-health-spf-no-all = Нет «-all» или «~all» в конце: письма с других серверов нейтральны
diagnostics-health-spf-pass-all = «+all» пропускает любой сервер
diagnostics-health-spf-missing-include = Включён домен { $domain }, но у него нет записи SPF
diagnostics-health-spf-unknown = Получатели не могут прочитать «{ $term }»
diagnostics-health-dkim-none = Ключ DKIM не найден (проверено селекторов: { $n } — из ваших писем, их отчётов DMARC и распространённых)
diagnostics-health-dkim-broken = { $selector }: ключ не читается
diagnostics-health-dkim-revoked = { $selector }: отозван (пустой ключ)
diagnostics-health-dkim-testing = { $selector }: тестовый режим (t=y), подписи считаются отсутствующими
diagnostics-health-dkim-short = { $selector }: RSA длиной { $bits } бит слаб; используйте 2048
diagnostics-health-dkim-key = { $selector }: { $kind }, { $bits } бит
diagnostics-health-dkim-reports = Отчёты о непройденных подписях отправляются на { $to } ({ $percent }% таких подписей)
diagnostics-health-dkim-reports-no-address = В записи _report._domainkey не указан адрес (ra=), поэтому отчёты не отправляются
diagnostics-health-dkim-reports-unusable = Запись _report._domainkey не читается или их несколько, поэтому отчёты не отправляются
diagnostics-health-dmarc-none = Нет политики DMARC: получатели сами решают, что делать с письмами, не прошедшими проверку
diagnostics-health-dmarc-invalid = В записи DMARC нет допустимой политики (p=)
diagnostics-health-dmarc-policy = Политика «{ $policy }» для { $percent }% писем, не прошедших проверку, опубликована на { $at }
diagnostics-health-dmarc-policy-at = Политика «{ $policy }», опубликована на { $at }
diagnostics-health-dmarc-testing = Тестовый режим (t=y): получатели применяют политику на ступень мягче
diagnostics-health-dmarc-pct = pct={ $percent } больше не входит в DMARC: для проверки политики используйте t=y
diagnostics-health-dmarc-monitor = «p=none» только наблюдает: поднимите до quarantine или reject, когда отчёты будут в порядке
diagnostics-health-dmarc-no-reports = Сводные отчёты (rua) не запрашиваются
diagnostics-health-dmarc-reports = Сводные отчёты отправляются на { $to }
diagnostics-health-dmarc-unauthorized = { $to } не согласился принимать отчёты этого домена, поэтому получатели их туда не отправляют
diagnostics-health-tls-rpt = Отчёты отправляются на { $to }
diagnostics-health-bimi-none = Нет записи BIMI
diagnostics-health-bimi-not-eligible = Логотипы показываются только при политике DMARC quarantine или reject для 100% писем
diagnostics-health-bimi-location = Адрес логотипа должен быть HTTPS-ссылкой на файл SVG
diagnostics-health-bimi-no-certificate = Нет сертификата знака (a=): без него Gmail и Apple Mail не показывают логотип
diagnostics-health-bimi-verified = Сертификат проверенного знака (VMC) для { $holder }, действует до { $until }
diagnostics-health-bimi-common = Сертификат общего знака (CMC) для { $holder }, действует до { $until }
diagnostics-health-bimi-certificate-failed = Сертификат знака не прошёл проверку: { $error }
diagnostics-health-wkd-advanced = расширенный способ
diagnostics-health-wkd-direct = прямой способ
diagnostics-health-wkd-key = Отдаёт ключ { $fingerprint } для { $email } ({ $method })
diagnostics-health-wkd-no-key = Каталог ключей настроен ({ $method }), но не отдаёт пригодного ключа для { $email }
diagnostics-health-wkd-none = Нет каталога ключей (WKD): собеседники не найдут ваш ключ OpenPGP через ваш домен
diagnostics-health-dnsbl-listed = { $subject } в списке { $list }: серверы, которые им пользуются, отклоняют его почту или считают её спамом
diagnostics-health-dnsbl-clear = Нет в { $lists }
diagnostics-health-dnsbl-checked = Проверено: { $subjects }
diagnostics-health-dnsbl-unusable = { $lists } не ответили правильно через ваш DNS-сервер и не проверены
diagnostics-health-dnsbl-nothing = Нет публичных адресов для проверки
diagnostics-tab = Диагностика синхронизации
diagnostics-record = Записывать диагностику синхронизации
diagnostics-record-caption-off = Выключено: ничего о ваших серверах, подключениях и синхронизациях не записывается. Включите, чтобы с этого момента видеть, что умеют ваши серверы, как защищены подключения и как проходят синхронизации, и экспортировать пакет для отчёта об ошибке.
diagnostics-record-caption-on = Включено: Picacho записывает, как проходят его подключения и синхронизации, только на этом компьютере (никогда не синхронизируется). Выключение забывает всё записанное.
diagnostics-pim = Календари и контакты
diagnostics-pinned = Сертификат проверен и совпадает с закреплённым
diagnostics-run-drafts = Черновики
diagnostics-run-calendar = Календарь
diagnostics-run-contacts = Контакты
diagnostics-dns-reason =
    { $code ->
        [0] Другая ошибка
        [1] Неподдерживаемый тип ключа DNSSEC
        [2] Неподдерживаемый тип хеша DNSSEC
        [3] Устаревший ответ
        [4] Ответ заменён по правилу
        [5] Не удалось проверить DNSSEC
        [6] Проверка DNSSEC не пройдена
        [7] Подпись DNSSEC истекла
        [8] Подпись DNSSEC ещё не действует
        [9] Нет ключа DNSSEC
        [10] Нет подписей DNSSEC
        [11] Ключ DNSSEC не предназначен для зон
        [12] Нет доказательства DNSSEC
        [13] Запомненная ошибка
        [14] Сервер не готов
        [15] Заблокировано владельцем сервера
        [16] Заблокировано по внешнему требованию
        [17] Заблокировано фильтром, который вы выбрали
        [18] Этот сервер запрещено спрашивать
        [19] Устаревший ответ, что имени нет
        [20] Сервер не отвечает за этот домен
        [21] Запрос не поддерживается
        [22] Серверы имён домена недоступны
        [23] Ошибка сети
        [24] Данные домена непригодны
        [25] Подпись DNSSEC истекает раньше, чем начинает действовать
        [26] Запрос пришёл слишком рано
        [27] Неподдерживаемое число итераций NSEC3
        [28] Невозможно выполнить запрошенное правило
        [29] Ответ создан сервером
        [30] Недопустимый тип записи
        [31] Слишком много запросов
        [32] Квота исчерпана
        [33] DNSSEC отключён для домена
        [34] Домену нужен более новый DNS
        [35] Заблокировано другим DNS-сервером
       *[other] Неизвестная причина
    }
diagnostics-dns-says = DNS-сервер сообщает: { $reason } (код { $code })
diagnostics-dns-says-more = DNS-сервер сообщает: { $reason } (код { $code }), «{ $text }»

diagnostics-health-caa-none = Нет записи CAA «issuemail»: любой центр сертификации может выпускать сертификаты S/MIME для адресов домена

# $issuers: certificate authorities, by domain; $at: the domain whose record it is
diagnostics-health-caa-issuers = Согласно { $at }, сертификаты S/MIME для адресов домена может выпускать только { $issuers }

diagnostics-health-caa-nobody = Согласно { $at }, ни один центр сертификации не может выпускать сертификаты S/MIME для адресов домена
