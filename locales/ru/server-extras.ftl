# Picacho по-русски (перевод locales/en; там же комментарии к каждому
# сообщению).

server-extras-show = Показать

server-extras-save = Сохранить

server-extras-remove = Удалить

server-extras-cancel = Отмена

server-extras-edit = Изменить

server-extras-check = Проверить

server-extras-folder-notes = Заметки о папках

server-extras-folder-notes-caption = Заметки, которые сервер хранит о папках этой учётной записи, написанные здесь или в других почтовых приложениях.

server-extras-no-folder-has-a-note = Ни у одной папки нет заметки.

server-extras-junk-filter = Фильтр для почты, перемещаемой в спам

server-extras-junk-filter-caption = Фильтр на сервере (по его названию), выполняемый при каждом перемещении почты в спам, например такой, который обучает спам-фильтр сервера.

server-extras-junk-filter-now = Сервер выполняет «{ $script }» при каждом перемещении почты в спам.

server-extras-filter-name = Название фильтра

server-extras-write-the-filters-name = Сначала напишите название фильтра.

server-extras-junk-filter-saved = Теперь фильтр выполняется для почты, перемещаемой в спам.

server-extras-junk-filter-removed = Теперь ни один фильтр не выполняется для почты, перемещаемой в спам.

server-extras-saved-searches-on-the-server = Сохранённые поиски на сервере

server-extras-saved-searches-caption = Поиски, хранящиеся на сервере этой учётной записи, где их находят и другие почтовые приложения: скопируйте туда свои сохранённые поиски и запускайте любой из них для папки из меню фильтров списка сообщений.

server-extras-copy-to-server = Скопировать на сервер

server-extras-copied-searches = { $n ->
        [one] На сервер скопирован { $n } поиск.
        [few] На сервер скопировано { $n } поиска.
        [many] На сервер скопировано { $n } поисков.
       *[other] На сервер скопировано { $n } поиска.
    }

server-extras-mail-waiting-at-a-relay = Почта, ожидающая на ретрансляторе

server-extras-relay-caption = Для домена, чей собственный почтовый сервер подключён не всегда: его почта ждёт на сервере исходящей почты этой учётной записи. Напишите домены через запятую.

server-extras-relay-domains-now = Почта для { $domains } ждёт на сервере исходящей почты этой учётной записи.

server-extras-relay-domains-saved = Домены ретранслятора сохранены.

server-extras-ask-to-send-it = Попросить отправить

server-extras-take-it-now = Забрать сейчас

server-extras-the-relay-is-sending-it = Ретранслятор пересылает ожидающую почту.

server-extras-took-relayed-mail = { $n ->
        [0] Почта не ожидала.
        [one] Во входящие принято { $n } сообщение.
        [few] Во входящие принято { $n } сообщения.
        [many] Во входящие принято { $n } сообщений.
       *[other] Во входящие принято { $n } сообщения.
    }

server-extras-add-note = Добавить заметку

server-extras-note = Заметка

server-extras-the-server-kept-no-note = Сервер не сохранил заметку.

server-extras-read-again = Прочитать снова

server-extras-no-searches-are-kept-on-the-server = На сервере этой учётной записи пока не хранится ни одного поиска.

server-extras-kept-search-in-menu = На сервере: { $name }

server-extras-shared-search-in-menu = Общий на сервере: { $name }

server-extras-shared-with-everyone = Доступно всем

server-extras-the-server-kept-the-search = Сервер не удалил поиск.

server-extras-search-removed-from-the-server = «{ $name }» удалён с сервера.

server-extras-domain-health-for = Состояние домена { $domain }
server-extras-domain-health-caption = Проверяет записи DNS, благодаря которым другие почтовые серверы доверяют письмам вашего домена и безопасно доставляют ему почту: SPF, DKIM, DMARC, MX, MTA-STS, DANE, TLS-RPT, BIMI и ваш каталог ключей (WKD).
server-extras-health-check = Проверка
server-extras-health-result = Результат
server-extras-health-details = Подробности
server-extras-health-good = Хорошо
server-extras-health-weak = Можно усилить
server-extras-health-bad = Требует внимания
server-extras-health-absent = Не настроено
server-extras-health-unknown = Не удалось проверить

server-extras-links-to-your-mail = Ссылки на вашу почту

server-extras-links-caption = Ссылки, которые сервер создал, чтобы другие серверы могли читать ваши сообщения, например при отправке больших вложений. Отзыв отключает все.

server-extras-revoke-links = Отозвать ссылки

server-extras-links-revoked = Все ссылки на вашу почту отозваны.

server-extras-storage-limits = Лимиты хранилища

server-extras-storage-limits-caption = Сколько почты сервер хранит для этого аккаунта. Введите новый лимит в МБ или оставьте поле пустым, чтобы снять ограничение.

server-extras-no-storage-limits = У сервера нет лимитов хранилища для этого аккаунта.

server-extras-whole-account = Весь аккаунт

server-extras-storage-limit-now = { $used } из { $limit }

server-extras-no-storage-limit = Без ограничений

server-extras-set-limit = Задать лимит

server-extras-write-a-limit-in-mb = Введите лимит целым числом МБ.

server-extras-storage-limit-set = Лимит хранилища изменён.
