# Tasks: the Tasks view, tasks made from email, and task services
# (Microsoft To Do, Google Tasks, Exchange).

manage-tasks-no-subject = (No subject)
manage-tasks-from-email = From { $from }, { $when }
manage-tasks-microsoft-to-do = Microsoft To Do ({ $email })
manage-tasks-google-tasks = Google Tasks ({ $email })
manage-tasks-only-outlook-and-google = Only Outlook accounts that use Microsoft Graph and Google accounts have a task service to add.
manage-tasks-this-account-keeps-only-tasks = This account keeps only tasks.
manage-tasks-not-a-task-list = That isn't one of this account's task lists.
manage-tasks-the-service-didnt-say-which-task = The task service didn't say which task it made.
manage-tasks-exchange-tasks = Exchange tasks ({ $email })
manage-tasks-only-tasks-go-in-a-task-list = Only tasks go in a task list.
manage-tasks-give-the-list-a-name = Give the list a name.
manage-tasks-that-list-name-cant-be-used = A list's name is one line of at most 255 characters.
manage-tasks-this-list-doesnt-repeat-tasks = Tasks in this list can't repeat.
manage-tasks-repeat-needs-due = Give the task a due date to repeat it.
manage-tasks-this-account-cant-make-task-lists = None of your task services lets Picacho make task lists. Exchange, JMAP servers that keep tasks, Microsoft To Do and Google Tasks do.
manage-tasks-this-list-cant-be-changed = This list can't be renamed or deleted here: it's the service's own list, or the service doesn't let Picacho change its lists.

manage-tasks-this-list-isnt-shared-from-here = This list isn't shared from here.
manage-tasks-the-service-didnt-say-which-list = The task service didn't say which list it made.

## The Tasks view.

tasks-today = Today
tasks-upcoming = Upcoming
tasks-overdue = Overdue
tasks-all = All
tasks-completed = Completed
tasks-no-due-date = No due date
tasks-priority = Priority
tasks-priority-none = None
tasks-priority-low = Low
tasks-priority-medium = Medium
tasks-priority-high = High
tasks-add-a-task = Add a task
tasks-due-placeholder = Due: 2026-11-24, 2026-11-24 17:00 or “tomorrow 5pm”
tasks-title = Task
tasks-due = Due
tasks-notes = Notes
tasks-tags = Tags
tasks-lists = Lists
tasks-list = List
tasks-write-the-due-date = Write the due date as 2026-11-24 or 2026-11-24 17:00, or in words (“tomorrow 5pm”).
tasks-deleted = Task deleted
tasks-done = Task done
tasks-opened-again = “{ $summary }” is to do again
tasks-history-cleared = The completed history is cleared
tasks-read = { $n ->
    [one] One task to do
   *[other] { $n } tasks to do
}
tasks-read-from = { $n ->
    [one] One task to do from { $email }
   *[other] { $n } tasks to do from { $email }
}
tasks-service-removed = Task service removed
tasks-set-up-a-task-list-first = Set up somewhere to keep tasks first: a calendar server in Settings → Calendar, or Microsoft To Do, Google Tasks or an Exchange account's tasks in Tasks.
tasks-added-to-tasks = Added “{ $summary }” to Tasks
tasks-reading = Reading…
tasks-read-now = Read now
tasks-new-task = New task
tasks-new-subtask = New subtask of “{ $parent }”
tasks-add = Add
tasks-all-lists = All lists
tasks-unnamed-list = Tasks
tasks-make-default-list = New tasks go to this list
tasks-no-task-lists = Nowhere keeps tasks yet. Connect a calendar server that keeps tasks in Settings → Calendar, or add Microsoft To Do, Google Tasks or an Exchange account's tasks below.
tasks-nothing-today = Nothing is due today.
tasks-nothing-upcoming = Nothing is coming up.
tasks-nothing-overdue = Nothing is overdue.
tasks-nothing-to-do = Nothing to do.
tasks-nothing-done = No tasks were done here lately.
tasks-mark-done = Mark “{ $summary }” done
tasks-open-email = Open email
tasks-open-link = Open link
tasks-open-linked-email = Open the email this task was made from
tasks-add-subtask = Subtask
tasks-done-on-in = Done { $when } · { $list }
tasks-done-on = Done { $when }
tasks-reopen = To do again
tasks-clear-history = Clear the completed history
tasks-task-services = Task services
tasks-service-read = Tasks to do are read from it. Last read: { $synced }.
tasks-google-tasks-caption = Google Tasks, with this account’s sign-in. Google asks once for access to your tasks.
tasks-microsoft-to-do-caption = Microsoft To Do, with this account’s sign-in. Microsoft asks once for access to your tasks.
tasks-add-google-tasks = Add Google Tasks
tasks-add-microsoft-to-do = Add Microsoft To Do
tasks-exchange-tasks-caption = Exchange's tasks, with this account’s sign-in: its Tasks folder and the task folders in it, repeating tasks too.
tasks-add-exchange-tasks = Add Exchange tasks
tasks-repeat = Repeat
tasks-repeat-never = Never
tasks-repeat-daily = Daily
tasks-repeat-weekly = Weekly
tasks-repeat-monthly = Monthly
tasks-repeat-yearly = Yearly
tasks-repeats = Repeats
tasks-new-list = New list
tasks-rename-list = Rename list
tasks-delete-list = Delete list
tasks-list-name = List name
tasks-list-made = Made the list “{ $name }”
tasks-list-renamed = Renamed the list “{ $name }”
tasks-list-deleted = List deleted
tasks-delete-list-title = Delete List
tasks-delete-list-body = “{ $name }” and its tasks will be deleted on the service it's kept on. Exchange keeps them in Deleted Items.

## The Board: tasks in columns by status or priority.

tasks-status = Status
tasks-status-not-started = Not started
tasks-status-in-progress = In progress
tasks-status-waiting = Waiting
# A task that wasn't done and won't be as things stand
tasks-status-failed = Failed
# How long a task should take, short, beside its due date
tasks-estimate-minutes = ~{ $minutes } min
tasks-estimate-hours = ~{ $hours } h
tasks-estimate-hours-minutes = ~{ $hours } h { $minutes } min
tasks-estimate = Estimate
tasks-estimate-none = None
tasks-layout = Show tasks as
tasks-layout-list = List
tasks-layout-board = Board
tasks-board-group-by = Group by
tasks-board-by-status = Status
tasks-board-no-priority = No priority
tasks-board-drop-here = Drop tasks here
tasks-board-nothing-here = No tasks
tasks-board-show-all = Show all { $n }
tasks-board-column = { $column }, { $n ->
    [one] one task
   *[other] { $n } tasks
}
tasks-board-card-done = { $summary }, done
tasks-subtask-of = Subtask of { $parent }
tasks-subtasks = { $n ->
    [one] One subtask
   *[other] { $n } subtasks
}
tasks-move-task = Move “{ $summary }”
tasks-moved = Moved “{ $summary }” to { $column }
tasks-put-back = “{ $summary }” is back where it was
tasks-board-still-saving = Still saving the tasks moved last. Move this one again in a moment.

## Tasks made from email.

tasks-add-to-tasks = Add to Tasks
tasks-add-to-tasks-button = @Add to tasks
tasks-add-selection-to-tasks = Add selection to Tasks
tasks-extract-action-items = Extract Action Items
tasks-added-action-items = { $count ->
    [one] Added one action item to Tasks
   *[other] Added { $count } action items to Tasks
}
tasks-added-action-items-but = { $count ->
    [one] Added one action item to Tasks; the rest couldn't be added: { $error }
   *[other] Added { $count } action items to Tasks; the rest couldn't be added: { $error }
}
tasks-action-items-already-tasks = This conversation's action items are in Tasks already
tasks-reading-action-items = Reading this conversation for action items…
tasks-no-action-items-found = No deadlines or action items found in this conversation
tasks-action-items-encrypted = No action items found; encrypted messages were left out, so their words stay out of your tasks
tasks-action-items-removed = { $count ->
    [one] Task removed
   *[other] { $count } tasks removed
}

## Task services.

sync-todo-steps-have-no-steps = Microsoft To Do keeps steps only under tasks, not under other steps.

## Exchange's tasks (EWS).

sync-ews-tasks-exchange-cant-repeat-so = Exchange can't repeat a task that way. It repeats tasks daily, weekly on chosen days, monthly or yearly on a day of the month or a weekday (“the second Tuesday”), until a date or a number of times.
sync-ews-tasks-a-repeating-task-needs-a-due-date = A repeating task needs a due date.
sync-ews-tasks-exchange-has-no-tasks-folder = Exchange didn't say where this mailbox keeps tasks.
sync-ews-tasks-exchange-didnt-say-which-folder = Exchange didn't say which folder it made.
