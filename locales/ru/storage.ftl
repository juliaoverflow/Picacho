# Picacho по-русски (перевод locales/en; там же комментарии к каждому
# сообщению).

storage-title = Хранилище

storage-caption = Сколько места занимает ваша почта на серверах и на этом устройстве и что стоит почистить в первую очередь. «Убрать» удаляет вложения из письма, в том числе на сервере, оставляя вместо каждого короткую заметку; «Отсоединить» сначала сохраняет их в файл.

storage-refresh = Обновить

storage-measuring = Измерение…

storage-measured = Измерено { $when }

storage-couldnt-measure = Не удалось измерить хранилище: { $e }

storage-mailboxes = Почтовые ящики

storage-account-here = Писем здесь: { $shown }, { $size }

storage-account-attachments = { $size } в письмах с вложениями

storage-deleted-storage = Из них { $size } — удалённая почта, которую сервер ещё хранит.

storage-server-folders = На сервере: { $folders }

storage-show-for = Показывать списки для

storage-all-accounts = Все учётные записи

storage-on-this-device = На этом устройстве

storage-device-total = Picacho занимает { $size } на этом устройстве

storage-database = База данных почты

storage-database-caption = Списки, текст и настройки, из них { $size } — загруженные письма.

storage-database-free = Из них { $size } — свободное место, которое можно вернуть.

storage-database-free-on-quit = Из них { $size } — свободное место, которое возвращается при закрытии Picacho.

storage-give-back = Вернуть свободное место

storage-giving-back = Возврат…

storage-space-given-back = База данных почты стала меньше на { $size }.

storage-nothing-to-give-back = Свободного места для возврата пока не было. Оно возвращается при закрытии Picacho.

storage-maildir = Хранилище Maildir

storage-maildir-caption = Загруженные письма в виде файлов, как их хранит хранилище Maildir в разделе «Резервное копирование и синхронизация».

storage-local-folders-caption = Почта, хранящаяся на этом устройстве отдельно от учётных записей.

storage-models-caption = Модели для кодов входа, дат, категорий и сводок.

storage-translation-models = Модели перевода

storage-translation-models-caption = Языки Envoy Translate для перевода почты на этом устройстве.

storage-opened = Открытые вложения

storage-opened-caption = Копии, сделанные для открытия вложений в других приложениях; создаются заново при необходимости.

storage-clear = Очистить

storage-clearing = Очистка…

storage-opened-cleared = Удалено копий открытых вложений: { $size }.

storage-partials = Незавершённые загрузки

storage-partials-caption = Части больших писем, которые ещё загружаются. Они удаляются через неделю после остановки.

storage-manage = Управление

storage-open = Открыть

storage-at-least = не менее { $size }

storage-top-senders = Главные отправители

storage-senders-caption = Чья почта занимает больше всего места по измерениям серверов.

storage-unknown-sender = Без отправителя

storage-messages = Писем: { $shown }

storage-show-mail = Показать почту

storage-largest-messages = Самые большие письма

storage-largest-attachments = Самые большие вложения

storage-strip-caption = «Убрать» и «Отсоединить» сначала спрашивают. Письмо переписывается без вложений и возвращается на место со своими отметками и датой, прежде чем исходное удаляется.

storage-largest-local = Самые большие в локальных папках

storage-nothing-here = Здесь пока ничего нет.

storage-strip = Убрать

storage-detach = Отсоединить…

storage-local-detach-body = { $names } будут сохранены туда, куда вы укажете дальше, а затем удалены из файла этого письма. Заметка в письме укажет, куда сохранено каждое. Это нельзя отменить. Если письмо подписано, подпись тоже будет удалена.

storage-local-delete-body = { $names } будут навсегда удалены из файла этого письма, вместо каждого останется короткая заметка. Это нельзя отменить, поэтому сначала сохраните то, что хотите оставить. Если письмо подписано, подпись тоже будет удалена.

storage-local-changed = Файл письма изменился во время удаления вложений, поэтому ничего не удалено. Попробуйте ещё раз.

storage-deleted-messages = { $count ->
        [one] { $shown } сообщение на сервере помечено как удалённое.
        [few] { $shown } сообщения на сервере помечены как удалённые.
        [many] { $shown } сообщений на сервере помечено как удалённые.
       *[other] { $shown } сообщения на сервере помечены как удалённые.
    }
