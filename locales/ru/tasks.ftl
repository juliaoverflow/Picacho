# Picacho по-русски (перевод locales/en; там же комментарии к каждому
# сообщению).

manage-tasks-no-subject = (Без темы)

manage-tasks-from-email = От { $from }, { $when }

manage-tasks-microsoft-to-do = Microsoft To Do ({ $email })

manage-tasks-google-tasks = Google Tasks ({ $email })

manage-tasks-only-outlook-and-google = Службу задач можно добавить только для учётных записей Outlook с Microsoft Graph и учётных записей Google.

manage-tasks-this-account-keeps-only-tasks = Эта учётная запись хранит только задачи.

manage-tasks-not-a-task-list = Это не один из списков задач этой учётной записи.

manage-tasks-the-service-didnt-say-which-task = Служба задач не сообщила, какую задачу она создала.

manage-tasks-exchange-tasks = Задачи Exchange ({ $email })

manage-tasks-only-tasks-go-in-a-task-list = В список задач попадают только задачи.

manage-tasks-give-the-list-a-name = Дайте списку название.

manage-tasks-that-list-name-cant-be-used = Название списка — одна строка не длиннее 255 символов.

manage-tasks-this-list-doesnt-repeat-tasks = Задачи в этом списке не могут повторяться.

manage-tasks-repeat-needs-due = Чтобы задача повторялась, задайте ей срок.

manage-tasks-this-account-cant-make-task-lists = Ни одна из ваших служб задач не позволяет Picacho создавать списки задач. Это умеют Exchange, серверы JMAP, хранящие задачи, Microsoft To Do и Google Tasks.

manage-tasks-this-list-cant-be-changed = Этот список нельзя переименовать или удалить здесь: он собственный у службы или служба не позволяет Picacho изменять свои списки.

manage-tasks-the-service-didnt-say-which-list = Служба задач не сообщила, какой список она создала.

tasks-today = Сегодня

tasks-upcoming = Предстоящие

tasks-overdue = Просроченные

tasks-all = Все

tasks-completed = Завершённые

tasks-no-due-date = Без срока

tasks-priority = Приоритет

tasks-priority-none = Нет

tasks-priority-low = Низкий

tasks-priority-medium = Средний

tasks-priority-high = Высокий

tasks-add-a-task = Добавить задачу

tasks-due-placeholder = Срок: 2026-11-24, 2026-11-24 17:00 или «завтра в 5 вечера»

tasks-title = Задача

tasks-due = Срок

tasks-notes = Заметки

tasks-tags = Теги

tasks-lists = Списки

tasks-list = Список

tasks-write-the-due-date = Запишите срок как 2026-11-24 или 2026-11-24 17:00 либо словами («завтра в 5 вечера»).

tasks-deleted = Задача удалена

tasks-done = Задача выполнена

tasks-opened-again = «{ $summary }» снова к выполнению

tasks-history-cleared = История завершённых очищена

tasks-read = { $n ->
    [one] { $n } задача к выполнению
    [few] { $n } задачи к выполнению
    [many] { $n } задач к выполнению
   *[other] { $n } задачи к выполнению
}

tasks-read-from = { $n ->
    [one] { $n } задача к выполнению из { $email }
    [few] { $n } задачи к выполнению из { $email }
    [many] { $n } задач к выполнению из { $email }
   *[other] { $n } задачи к выполнению из { $email }
}

tasks-service-removed = Служба задач удалена

tasks-set-up-a-task-list-first = Сначала настройте, где хранить задачи: сервер календаря в «Настройки → Календарь» либо Microsoft To Do, Google Tasks или задачи учётной записи Exchange в «Задачах».

tasks-added-to-tasks = «{ $summary }» добавлено в задачи

tasks-reading = Чтение…

tasks-read-now = Прочитать сейчас

tasks-new-task = Новая задача

tasks-new-subtask = Новая подзадача для «{ $parent }»

tasks-add = Добавить

tasks-all-lists = Все списки

tasks-unnamed-list = Задачи

tasks-make-default-list = Новые задачи попадают в этот список

tasks-no-task-lists = Пока нигде не хранятся задачи. Подключите сервер календаря, хранящий задачи, в «Настройки → Календарь» либо добавьте ниже Microsoft To Do, Google Tasks или задачи учётной записи Exchange.

tasks-nothing-today = На сегодня ничего не запланировано.

tasks-nothing-upcoming = Ничего не предстоит.

tasks-nothing-overdue = Просроченных нет.

tasks-nothing-to-do = Делать нечего.

tasks-nothing-done = Недавно здесь ничего не выполнено.

tasks-mark-done = Отметить «{ $summary }» выполненной

tasks-open-email = Открыть письмо

tasks-open-link = Открыть ссылку

tasks-open-linked-email = Открыть письмо, из которого создана эта задача

tasks-add-subtask = Подзадача

tasks-done-on-in = Выполнено { $when } · { $list }

tasks-done-on = Выполнено { $when }

tasks-reopen = Снова к выполнению

tasks-clear-history = Очистить историю завершённых

tasks-task-services = Службы задач

tasks-service-read = Задачи к выполнению читаются из неё. Последнее чтение: { $synced }.

tasks-google-tasks-caption = Google Tasks со входом этой учётной записи. Google один раз запрашивает доступ к вашим задачам.

tasks-microsoft-to-do-caption = Microsoft To Do со входом этой учётной записи. Microsoft один раз запрашивает доступ к вашим задачам.

tasks-add-google-tasks = Добавить Google Tasks

tasks-add-microsoft-to-do = Добавить Microsoft To Do

tasks-exchange-tasks-caption = Задачи Exchange со входом этой учётной записи: её папка задач и вложенные в неё папки задач, в том числе повторяющиеся задачи.

tasks-add-exchange-tasks = Добавить задачи Exchange

tasks-repeat = Повтор

tasks-repeat-never = Никогда

tasks-repeat-daily = Ежедневно

tasks-repeat-weekly = Еженедельно

tasks-repeat-monthly = Ежемесячно

tasks-repeat-yearly = Ежегодно

tasks-repeats = Повторяется

tasks-new-list = Новый список

tasks-rename-list = Переименовать список

tasks-delete-list = Удалить список

tasks-list-name = Название списка

tasks-list-made = Список «{ $name }» создан

tasks-list-renamed = Список переименован: «{ $name }»

tasks-list-deleted = Список удалён

tasks-delete-list-title = Удалить список

tasks-delete-list-body = «{ $name }» и его задачи будут удалены в службе, где они хранятся. Exchange хранит их в удалённых элементах.

tasks-add-to-tasks = Добавить в задачи

tasks-add-to-tasks-button = @Добавить в задачи

tasks-add-selection-to-tasks = Добавить выделенное в задачи

sync-todo-steps-have-no-steps = Microsoft To Do хранит шаги только под задачами, а не под другими шагами.

sync-ews-tasks-exchange-cant-repeat-so = Exchange не умеет повторять задачу таким образом. Он повторяет задачи ежедневно, еженедельно в выбранные дни, ежемесячно или ежегодно в определённый день месяца или день недели («второй вторник») до даты или определённое число раз.

sync-ews-tasks-a-repeating-task-needs-a-due-date = Повторяющейся задаче нужен срок.

sync-ews-tasks-exchange-has-no-tasks-folder = Exchange не сообщил, где этот почтовый ящик хранит задачи.

sync-ews-tasks-exchange-didnt-say-which-folder = Exchange не сообщил, какую папку он создал.

tasks-status = Статус
tasks-status-not-started = Не начата
tasks-status-in-progress = В работе
tasks-status-waiting = Ожидание
tasks-status-failed = Не выполнена
tasks-estimate-minutes = ~{ $minutes } мин
tasks-estimate-hours = ~{ $hours } ч
tasks-estimate-hours-minutes = ~{ $hours } ч { $minutes } мин
tasks-estimate = Оценка времени
tasks-estimate-none = Нет
tasks-layout = Показывать задачи как
tasks-layout-list = Список
tasks-layout-board = Доска
tasks-board-group-by = Группировать по
tasks-board-by-status = Статусу
tasks-board-no-priority = Без приоритета
tasks-board-drop-here = Перетащите задачи сюда
tasks-board-nothing-here = Нет задач
tasks-board-show-all = Показать все ({ $n })
tasks-board-column = { $column }, { $n ->
    [one] { $n } задача
    [few] { $n } задачи
    [many] { $n } задач
   *[other] { $n } задачи
}
tasks-board-card-done = { $summary }, выполнена
tasks-subtask-of = Подзадача «{ $parent }»
tasks-subtasks = { $n ->
    [one] { $n } подзадача
    [few] { $n } подзадачи
    [many] { $n } подзадач
   *[other] { $n } подзадачи
}
tasks-move-task = Переместить «{ $summary }»
tasks-moved = «{ $summary }» перемещена в «{ $column }»
tasks-put-back = «{ $summary }» снова на прежнем месте
tasks-board-still-saving = Последние перемещённые задачи ещё сохраняются. Переместите эту чуть позже.

tasks-extract-action-items = Выделить пункты действий

tasks-added-action-items = { $count ->
    [one] В «Задачи» добавлен один пункт действий
    [few] В «Задачи» добавлено { $count } пункта действий
    [many] В «Задачи» добавлено { $count } пунктов действий
   *[other] В «Задачи» добавлено { $count } пункта действий
}

tasks-added-action-items-but = { $count ->
    [one] В «Задачи» добавлен один пункт действий; остальные добавить не удалось: { $error }
    [few] В «Задачи» добавлено { $count } пункта действий; остальные добавить не удалось: { $error }
    [many] В «Задачи» добавлено { $count } пунктов действий; остальные добавить не удалось: { $error }
   *[other] В «Задачи» добавлено { $count } пункта действий; остальные добавить не удалось: { $error }
}

tasks-action-items-already-tasks = Пункты действий этой цепочки уже есть в «Задачах»

tasks-no-action-items-found = В этой цепочке не найдено сроков или пунктов действий

tasks-action-items-encrypted = Пункты действий не найдены; зашифрованные сообщения пропущены, чтобы их слова не попали в ваши задачи

tasks-action-items-removed = { $count ->
    [one] Задача удалена
    [few] Удалено { $count } задачи
    [many] Удалено { $count } задач
   *[other] Удалено { $count } задачи
}

tasks-reading-action-items = Чтение этой цепочки в поисках пунктов действий…

manage-tasks-this-list-isnt-shared-from-here = Этот список нельзя открыть для общего доступа отсюда.
