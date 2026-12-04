# Picacho по-русски (перевод locales/en; там же комментарии к каждому
# сообщению).

retention-archive-single = Одна папка

retention-archive-yearly = По годам

retention-archive-monthly = По месяцам

retention-disposal-trash = Переместить в корзину

retention-disposal-delete = Удалить навсегда

retention-no-date = Для этого сообщения нет папки с датой.

retention-folder-not-made = Сервер не создал папку { $name }.

retention-not-for-this-mailbox = Для этого почтового ящика нельзя задать правила очистки.

retention-archiving = Архивация

retention-file-archived-mail = Раскладывать архивную почту

retention-file-archived-mail-caption = По годам или месяцам, в папках внутри папки «Архив» (Archive/2026/2026-11), либо в «Архивах», если папка «Архив» не принимает вложенные папки, как у Gmail.

retention-on-closing = При закрытии Picacho

retention-on-closing-caption = Очищается при закрытии окна, ожидание не дольше { $seconds } с. Всё, что не успеет, ждёт следующего раза.

retention-empty-trash-of = Очищать корзину { $account }

retention-empty-spam-of = Очищать спам { $account }

retention-cleanup = Очистка папок

retention-cleanup-caption = Правила удаляют старую почту из папки каждые несколько часов, запрашивая у сервера всю почту, а не только ту, что есть здесь. Для других папок выберите «Правило очистки…» в меню папки на боковой панели.

retention-cleanup-rule = Правило очистки…

retention-rule-title = { $mailbox } · { $account }

retention-edit = Изменить

retention-remove = Удалить

retention-add-rule-for = Добавить правило для { $account }

retention-clean-up-now = Очистить сейчас

retention-cleaning-up = Очистка…

retention-editing = Правило очистки для { $mailbox } · { $account }

retention-older-than = Удалять почту старше

retention-keep-newest = Оставлять только самые новые

retention-never = Никогда

retention-keep-all = Все

retention-days = { $count ->
    [one] { $count } день
    [few] { $count } дня
    [many] { $count } дней
   *[other] { $count } дня
}

retention-years = { $count ->
    [one] { $count } год
    [few] { $count } года
    [many] { $count } лет
   *[other] { $count } года
}

retention-removed-mail = Удалённая почта

retention-delete-caption = Удаляется на сервере навсегда: это нельзя отменить.

retention-deleted-for-good-here = Почта, удалённая отсюда, удаляется навсегда.

retention-spare-starred = Никогда не удалять почту со звёздочкой

retention-spare-unread = Никогда не удалять непрочитанную почту

retention-removes-nothing = Это правило ничего не удаляет: при сохранении правило папки будет удалено.

retention-save = Сохранить правило

retention-cancel = Отмена

retention-too-many-rules = Правил очистки может быть не более { $count }.

retention-summary-older = Старше { $days ->
    [one] { $days } дня
    [few] { $days } дней
    [many] { $days } дней
   *[other] { $days } дня
}

retention-summary-keep = Оставляет самые новые: { $shown }

retention-summary-deleted = удаляется навсегда

retention-summary-trashed = перемещается в корзину

retention-summary-spares-starred = щадит помеченные звёздочкой

retention-summary-spares-unread = щадит непрочитанные

retention-not-run-yet = Ещё не запускалось.

retention-last-run = Последний запуск { $when }: { $count ->
    [0] удалять нечего.
   *[other] удалено сообщений: { $shown }.
}

retention-last-failed = Последний запуск { $when }: { $e }

retention-cleaned-up = { $count ->
    [0] Очищать нечего.
   *[other] Удалено сообщений: { $shown }.
}

retention-some-failed = { $count ->
    [one] Правило очистки не удалось выполнить. Причина указана в его состоянии.
    [few] { $count } правила очистки не удалось выполнить. Причина указана в их состоянии.
    [many] { $count } правил очистки не удалось выполнить. Причина указана в их состоянии.
   *[other] { $count } правила очистки не удалось выполнить. Причина указана в их состоянии.
}
