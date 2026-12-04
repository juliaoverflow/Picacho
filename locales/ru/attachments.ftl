# Picacho по-русски (перевод locales/en; там же комментарии к каждому
# сообщению).

attachments-attachments = Вложения

attachments-browse-attachments = Обзор вложений

attachments-search = Поиск по названиям, отправителям и содержимому

attachments-all-accounts = Все учётные записи

attachments-every-mailbox = Все почтовые ящики

attachments-with-person = С { $person }

attachments-all-kinds = Все

attachments-kind-images = Изображения

attachments-kind-pdfs = PDF

attachments-kind-documents = Документы

attachments-kind-spreadsheets = Таблицы

attachments-kind-presentations = Презентации

attachments-kind-archives = Архивы

attachments-kind-audio = Аудио

attachments-kind-video = Видео

attachments-kind-calendar = Приглашения и визитки

attachments-kind-emails = Письма

attachments-kind-other = Другое

attachments-newest-first = Сначала новые

attachments-oldest-first = Сначала старые

attachments-largest-first = Сначала большие

attachments-by-name = По названию

attachments-loading = Загрузка…

attachments-loading-preview = Загрузка просмотра…

attachments-count = { $count ->
        [one] { $shown } вложение · { $size }
        [few] { $shown } вложения · { $size }
        [many] { $shown } вложений · { $size }
       *[other] { $shown } вложения · { $size }
    }

attachments-unlisted = { $count ->
        [one] Ещё у { $shown } сообщения есть вложения, которые появятся в списке после загрузки.
        [few] Ещё у { $shown } сообщений есть вложения, которые появятся в списке после загрузки.
        [many] Ещё у { $shown } сообщений есть вложения, которые появятся в списке после загрузки.
       *[other] Ещё у { $shown } сообщения есть вложения, которые появятся в списке после загрузки.
    }

attachments-none = Здесь нет вложений

attachments-none-match = Подходящих вложений нет

attachments-pick = Выбрать

attachments-pick-all = Выбрать все

attachments-pick-none = Снять выделение

attachments-picked = Выбрано: { $shown }

attachments-save-picked = Сохранить в папку…

attachments-saving-short = Сохранение…

attachments-save-here = Сохранить здесь

attachments-delete-picked = Удалить из сообщений…

attachments-deleting-short = Удаление…

attachments-delete-picked-title = { $count ->
        [one] Удалить { $shown } вложение из сообщения?
        [few] Удалить { $shown } вложения из сообщений?
        [many] Удалить { $shown } вложений из сообщений?
       *[other] Удалить { $shown } вложения из сообщений?
    }

attachments-delete-picked-body = { $count ->
        [one] { $size } будет безвозвратно удалено из { $shown } сообщения, в том числе на сервере; вместо каждого вложения останется короткая заметка. Это нельзя отменить, поэтому сначала сохраните всё, что хотите оставить.
        [few] { $size } будет безвозвратно удалено из { $shown } сообщений, в том числе на сервере; вместо каждого вложения останется короткая заметка. Это нельзя отменить, поэтому сначала сохраните всё, что хотите оставить.
        [many] { $size } будет безвозвратно удалено из { $shown } сообщений, в том числе на сервере; вместо каждого вложения останется короткая заметка. Это нельзя отменить, поэтому сначала сохраните всё, что хотите оставить.
       *[other] { $size } будет безвозвратно удалено из { $shown } сообщения, в том числе на сервере; вместо каждого вложения останется короткая заметка. Это нельзя отменить, поэтому сначала сохраните всё, что хотите оставить.
    }

attachments-delete-picked-button = Удалить

attachments-deleted-some = Не удалось удалить вложения в сообщениях: { $shown }. «{ $subject }»: { $e }

attachments-saving = Сохранение вложений: { $shown }…

attachments-saved = Сохранено вложений: { $shown }

attachments-saved-some = Сохранено вложений: { $saved } из { $shown }. Не удалось сохранить { $name }: { $e }

attachments-show-message = Показать сообщение

attachments-preview = Просмотр

attachments-close-preview = @Закрыть просмотр

attachments-no-preview = Для этого типа файлов просмотр недоступен
