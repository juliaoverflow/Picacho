# Picacho по-русски (перевод locales/en; там же комментарии к каждому
# сообщению).

trust-not-a-certificate = Picacho не может прочитать этот сертификат.

trust-no-certificates-in-file = В этом файле не найдено сертификатов (PEM, DER или PKCS#7).

trust-too-many-in-file = В файле может быть не более { $n } сертификатов.

trust-file-too-large = Файл { $file } слишком велик для файла сертификата.

trust-not-an-authority = «{ $name }» не является центром сертификации. Чтобы принять собственный сертификат одного сервера, изучите сервер ниже и доверьтесь его сертификату.

trust-authority-expired = Срок действия «{ $name }» истёк, поэтому он ни за что не может поручиться.

trust-too-many-authorities = Picacho доверяет не более чем { $n } собственным центрам сертификации.

trust-too-many-exceptions = Picacho хранит не более { $n } исключений для серверов.

trust-invalid-host = Введите имя или IP-адрес сервера.

trust-invalid-port = Введите порт от 1 до 65535.

trust-hint-settings = чтобы доверять ему, откройте «Настройки → Сеть → Сертификаты»

trust-exception-mismatch = { $host }:{ $port } показал другой сертификат, не тот, которому вы доверились (SHA-256 { $found }). Если сертификат сервера заменили, изучите его снова в «Настройки → Сеть → Сертификаты».

trust-exception-unverifiable-with-client-certificate = Ваш клиентский сертификат передаётся только заранее проверенному серверу, а сертификат { $host }, которому доверяет исключение, нельзя проверить самостоятельно (он просрочен или не самоподписанный); подключение не выполнено. Попросите сертификат, который можно проверить, или добавьте выдавший его центр сертификации в «Настройки → Сеть → Сертификаты».

trust-no-certificate = Сервер не показал сертификат.
trust-encrypted-hello-refused = { $host } отклонил соединение, скрывающее его имя (Encrypted Client Hello).

trust-certificate-changed = { $host } показал другой сертификат при втором подключении; повторите попытку

trust-unknown-destination = Picacho не удалось определить, к какому серверу это подключение

trust-handshake-failed = Не удалось установить защищённое соединение: { $error }

trust-starttls-refused = Сервер не начал шифрование: { $said }

trust-starttls-garbled = Picacho не понял ответ сервера перед шифрованием.

trust-data-before-tls = Сервер прислал неожиданные данные до начала шифрования.

trust-upgrade = Шифрование

trust-upgrade-none = TLS

trust-upgrade-imap = IMAP STARTTLS

trust-upgrade-pop = POP3 STLS

trust-upgrade-smtp = SMTP STARTTLS

trust-upgrade-sieve = Sieve STARTTLS

trust-upgrade-ldap = LDAP StartTLS

trust-problem-expired = Срок действия сертификата истёк.

trust-problem-not-yet-valid = Сертификат ещё не действителен.

trust-problem-self-signed = Сертификат поручается сам за себя (самоподписанный); ни один доверенный центр сертификации за него не ручается.

trust-problem-unknown-issuer = Сертификат выдан центром сертификации, которому не доверяют, или сервер не прислал промежуточные центры.

trust-problem-name-mismatch = Сертификат выдан на другие имена, не на имя этого сервера.

trust-problem-other = Сертификат не проходит проверку: { $error }

trust-authorities = Центры сертификации

trust-authorities-explained = Центры сертификации, которым Picacho доверяет в дополнение к системным, например корневой сертификат вашей компании. Каждому можно доверять для подключений к серверам, для подписей S/MIME или для того и другого. Системное хранилище доверия не меняется.

trust-no-authorities = Нет: Picacho доверяет центрам, которым доверяет система.

trust-add-authority = Добавить центр сертификации…

trust-authority-caption = Выдан: { $issuer } · до { $until } · { $fingerprint }…

trust-for-connections = Подключения

trust-for-smime = S/MIME

trust-show-details = Подробности

trust-hide-details = Скрыть подробности

trust-remove = Удалить

trust-remove-authority-title = Перестать доверять этому центру сертификации?

trust-remove-authority-body = Серверы и отправители S/MIME, за которых ручается только «{ $name }», больше не будут считаться доверенными.

trust-authorities-added =
    { $n ->
        [0] Этим центрам сертификации уже доверяли.
        [one] Добавлен { $n } доверенный центр сертификации.
        [few] Добавлено { $n } доверенных центра сертификации.
        [many] Добавлено { $n } доверенных центров сертификации.
       *[other] Добавлено { $n } доверенного центра сертификации.
    }

trust-authority-added = «{ $name }» теперь доверенный центр сертификации.

trust-authority-removed = Этому центру сертификации больше не доверяют.

trust-saved = Сохранено.

trust-saving = Сохранение…

trust-exceptions = Исключения для серверов

trust-exceptions-explained = Серверы, чей сертификат Picacho принимает, хотя он не проходит проверку, например самоподписанный. Каждое исключение относится к одному серверу и порту и к именно этому сертификату: если сервер покажет другой, Picacho откажется подключаться.

trust-no-exceptions = Нет.

trust-exception-caption = { $name } · до { $until } · SHA-256 { $fingerprint }

trust-remove-exception-title = Удалить это исключение?

trust-remove-exception-body = Picacho снова будет проверять сертификат { $host }:{ $port } как обычно.

trust-exception-added = Picacho принимает этот сертификат для { $host }:{ $port }.

trust-exception-removed = Исключение удалено.

trust-examine-title = Изучить сертификат сервера

trust-recent-explained = Недавно отклонённые из-за сертификатов:

trust-examine-explained = Узнайте, какой сертификат показывает сервер и почему ему не доверяют, прежде чем довериться. Серверу отправляется только то, что нужно для начала шифрования.

trust-host = Сервер

trust-host-placeholder = mail.example.com

trust-port = Порт

trust-examine = Изучить

trust-examining = Подключение…

trust-dismiss = Скрыть

trust-close = Закрыть

trust-accepted-verified = Picacho доверяет этому сертификату: он проходит проверку.

trust-accepted-exception = Picacho принимает этот сертификат: для него сделано исключение.

trust-refused = Picacho не доверяет этому сертификату: { $error }

trust-chain = Цепочка выдачи: { $names }

trust-this-certificate = Доверять этому сертификату для этого сервера

trust-its-authority = Доверять его центру сертификации «{ $name }»

trust-before-trusting = Доверяйте только тому сертификату, отпечаток SHA-256 которого вам подтвердил администратор сервера. Иначе кто-то в сети может выдавать себя за сервер, чтобы прочитать вашу почту и пароль.

trust-subject = Выдан

trust-issuer = Кем выдан

trust-names = Имена

trust-valid = Действителен

trust-valid-range = с { $from } по { $until }

trust-serial = Серийный номер

trust-and-more = , и ещё { $n }

trust-managed-connections = Доверенный вашей организацией для подключений

trust-managed-smime = Доверенный вашей организацией для S/MIME

trust-managed-both = Доверенный вашей организацией для подключений и S/MIME

trust-dane-mismatch = { $host }:{ $port } предъявил сертификат, которого нет в его записях DANE; соединение не установлено.

trust-dane-records-bogus = Записи DANE для { $host }:{ $port } не прошли проверку DNSSEC; соединение не установлено.
