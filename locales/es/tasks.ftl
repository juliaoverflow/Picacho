manage-tasks-no-subject = (Sin asunto)
manage-tasks-from-email = De { $from }, { $when }
manage-tasks-microsoft-to-do = Microsoft To Do ({ $email })
manage-tasks-google-tasks = Google Tasks ({ $email })
manage-tasks-only-outlook-and-google = Solo las cuentas de Outlook que usan Microsoft Graph y las cuentas de Google tienen un servicio de tareas que añadir.
manage-tasks-this-account-keeps-only-tasks = Esta cuenta solo guarda tareas.
manage-tasks-not-a-task-list = Esa no es una de las listas de tareas de esta cuenta.
manage-tasks-the-service-didnt-say-which-task = El servicio de tareas no indicó qué tarea creó.
manage-tasks-exchange-tasks = Tareas de Exchange ({ $email })
manage-tasks-only-tasks-go-in-a-task-list = En una lista de tareas solo van tareas.
manage-tasks-give-the-list-a-name = Ponle un nombre a la lista.
manage-tasks-that-list-name-cant-be-used = El nombre de una lista es una línea de 255 caracteres como máximo.
manage-tasks-this-list-doesnt-repeat-tasks = Las tareas de esta lista no pueden repetirse.

manage-tasks-repeat-needs-due = Pon una fecha de vencimiento a la tarea para repetirla.
manage-tasks-this-account-cant-make-task-lists = Ninguno de tus servicios de tareas permite a Picacho crear listas de tareas. Exchange, los servidores JMAP que guardan tareas, Microsoft To Do y Google Tasks sí lo permiten.
manage-tasks-this-list-cant-be-changed = Esta lista no se puede renombrar ni eliminar aquí: es la lista propia del servicio, o el servicio no permite a Picacho cambiar sus listas.
manage-tasks-the-service-didnt-say-which-list = El servicio de tareas no indicó qué lista creó.

## La vista Tareas.

tasks-today = Hoy
tasks-upcoming = Próximas
tasks-overdue = Vencidas
tasks-all = Todas
tasks-completed = Completadas
tasks-no-due-date = Sin fecha de vencimiento
tasks-priority = Prioridad
tasks-priority-none = Ninguna
tasks-priority-low = Baja
tasks-priority-medium = Media
tasks-priority-high = Alta
tasks-add-a-task = Añadir una tarea
tasks-due-placeholder = Vence: 2026-11-24, 2026-11-24 17:00 o «mañana a las 5 de la tarde»
tasks-title = Tarea
tasks-due = Vence
tasks-notes = Notas
tasks-tags = Etiquetas
tasks-lists = Listas
tasks-list = Lista
tasks-write-the-due-date = Escribe la fecha de vencimiento como 2026-11-24 o 2026-11-24 17:00, o con palabras («mañana a las 5 de la tarde»).
tasks-deleted = Tarea eliminada
tasks-done = Tarea hecha
tasks-opened-again = «{ $summary }» vuelve a estar pendiente
tasks-history-cleared = Se borró el historial de completadas
tasks-read = { $n ->
    [one] Una tarea pendiente
   *[other] { $n } tareas pendientes
}
tasks-read-from = { $n ->
    [one] Una tarea pendiente de { $email }
   *[other] { $n } tareas pendientes de { $email }
}
tasks-service-removed = Servicio de tareas quitado
tasks-set-up-a-task-list-first = Configura primero un lugar donde guardar tareas: un servidor de calendario en Ajustes → Calendario, o Microsoft To Do, Google Tasks o las tareas de una cuenta de Exchange en Tareas.
tasks-added-to-tasks = Se añadió «{ $summary }» a Tareas
tasks-reading = Leyendo…
tasks-read-now = Leer ahora
tasks-new-task = Nueva tarea
tasks-new-subtask = Nueva subtarea de «{ $parent }»
tasks-add = Añadir
tasks-all-lists = Todas las listas
tasks-unnamed-list = Tareas
tasks-make-default-list = Las tareas nuevas van a esta lista
tasks-no-task-lists = Aún no hay dónde guardar tareas. Conecta un servidor de calendario que guarde tareas en Ajustes → Calendario, o añade Microsoft To Do, Google Tasks o las tareas de una cuenta de Exchange abajo.
tasks-nothing-today = No vence nada hoy.
tasks-nothing-upcoming = No hay nada próximo.
tasks-nothing-overdue = No hay nada vencido.
tasks-nothing-to-do = No hay nada pendiente.
tasks-nothing-done = Últimamente no se ha hecho ninguna tarea aquí.
tasks-mark-done = Marcar «{ $summary }» como hecha
tasks-open-email = Abrir correo
tasks-open-link = Abrir enlace
tasks-open-linked-email = Abrir el correo a partir del que se creó esta tarea
tasks-add-subtask = Subtarea
tasks-done-on-in = Hecha { $when } · { $list }
tasks-done-on = Hecha { $when }
tasks-reopen = Volver a pendiente
tasks-clear-history = Borrar el historial de completadas
tasks-task-services = Servicios de tareas
tasks-service-read = Las tareas pendientes se leen de aquí. Última lectura: { $synced }.
tasks-google-tasks-caption = Google Tasks, con el inicio de sesión de esta cuenta. Google pide una vez acceso a tus tareas.
tasks-microsoft-to-do-caption = Microsoft To Do, con el inicio de sesión de esta cuenta. Microsoft pide una vez acceso a tus tareas.
tasks-add-google-tasks = Añadir Google Tasks
tasks-add-microsoft-to-do = Añadir Microsoft To Do
tasks-exchange-tasks-caption = Las tareas de Exchange, con el inicio de sesión de esta cuenta: su carpeta Tareas y las carpetas de tareas que contiene, también las tareas periódicas.
tasks-add-exchange-tasks = Añadir tareas de Exchange
tasks-repeat = Repetir
tasks-repeat-never = Nunca
tasks-repeat-daily = Cada día
tasks-repeat-weekly = Cada semana
tasks-repeat-monthly = Cada mes
tasks-repeat-yearly = Cada año
tasks-repeats = Se repite
tasks-new-list = Nueva lista
tasks-rename-list = Renombrar lista
tasks-delete-list = Eliminar lista
tasks-list-name = Nombre de la lista
tasks-list-made = Se creó la lista «{ $name }»
tasks-list-renamed = Se renombró la lista «{ $name }»
tasks-list-deleted = Lista eliminada
tasks-delete-list-title = Eliminar lista
tasks-delete-list-body = «{ $name }» y sus tareas se eliminarán en el servicio donde se guardan. Exchange las conserva en Elementos eliminados.

## Tareas creadas a partir de correo.

tasks-add-to-tasks = Añadir a Tareas
tasks-add-to-tasks-button = @Añadir a tareas
tasks-add-selection-to-tasks = Añadir la selección a Tareas

tasks-extract-action-items = Extraer acciones pendientes

tasks-added-action-items = { $count ->
    [one] Se añadió una acción pendiente a Tareas
   *[other] Se añadieron { $count } acciones pendientes a Tareas
}

tasks-added-action-items-but = { $count ->
    [one] Se añadió una acción pendiente a Tareas; el resto no se pudo añadir: { $error }
   *[other] Se añadieron { $count } acciones pendientes a Tareas; el resto no se pudo añadir: { $error }
}

tasks-action-items-already-tasks = Las acciones pendientes de esta conversación ya están en Tareas

tasks-no-action-items-found = No se encontraron plazos ni acciones pendientes en esta conversación

tasks-action-items-encrypted = No se encontraron acciones pendientes; los mensajes cifrados se omitieron para que sus palabras no pasen a tus tareas

tasks-action-items-removed = { $count ->
    [one] Tarea eliminada
   *[other] { $count } tareas eliminadas
}

## Servicios de tareas.

sync-todo-steps-have-no-steps = Microsoft To Do solo guarda pasos dentro de tareas, no dentro de otros pasos.

## Tareas de Exchange (EWS).

sync-ews-tasks-exchange-cant-repeat-so = Exchange no puede repetir una tarea así. Repite tareas cada día, cada semana en los días elegidos, cada mes o cada año en un día del mes o un día de la semana («el segundo martes»), hasta una fecha o un número de veces.
sync-ews-tasks-a-repeating-task-needs-a-due-date = Una tarea periódica necesita fecha de vencimiento.
sync-ews-tasks-exchange-has-no-tasks-folder = Exchange no indicó dónde guarda las tareas este buzón.
sync-ews-tasks-exchange-didnt-say-which-folder = Exchange no indicó qué carpeta creó.

tasks-status = Estado
tasks-status-not-started = Sin empezar
tasks-status-in-progress = En curso
tasks-status-waiting = En espera
tasks-status-failed = Fallida
tasks-estimate-minutes = ~{ $minutes } min
tasks-estimate-hours = ~{ $hours } h
tasks-estimate-hours-minutes = ~{ $hours } h { $minutes } min
tasks-estimate = Duración estimada
tasks-estimate-none = Ninguna
tasks-layout = Mostrar las tareas como
tasks-layout-list = Lista
tasks-layout-board = Tablero
tasks-board-group-by = Agrupar por
tasks-board-by-status = Estado
tasks-board-no-priority = Sin prioridad
tasks-board-drop-here = Suelta tareas aquí
tasks-board-nothing-here = Sin tareas
tasks-board-show-all = Mostrar las { $n }
tasks-board-column = { $column }, { $n ->
    [one] una tarea
   *[other] { $n } tareas
}
tasks-board-card-done = { $summary }, hecha
tasks-subtask-of = Subtarea de { $parent }
tasks-subtasks = { $n ->
    [one] Una subtarea
   *[other] { $n } subtareas
}
tasks-move-task = Mover «{ $summary }»
tasks-moved = «{ $summary }» movida a { $column }
tasks-put-back = «{ $summary }» vuelve a estar donde estaba
tasks-board-still-saving = Aún se están guardando las últimas tareas movidas. Vuelve a mover esta en un momento.

tasks-reading-action-items = Leyendo esta conversación en busca de acciones pendientes…

manage-tasks-this-list-isnt-shared-from-here = Esta lista no se comparte desde aquí.
