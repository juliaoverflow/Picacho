retention-archive-single = Una carpeta

retention-archive-yearly = Por año

retention-archive-monthly = Por mes

retention-disposal-trash = Mover a la papelera

retention-disposal-delete = Eliminar definitivamente

retention-no-date = No hay carpeta con fecha para este mensaje.

retention-folder-not-made = El servidor no creó la carpeta { $name }.

retention-not-for-this-mailbox = No se pueden definir reglas de limpieza para este buzón.

retention-archiving = Archivado

retention-file-archived-mail = Clasificar el correo archivado

retention-file-archived-mail-caption = Por año o por mes, en carpetas dentro de la carpeta Archivo (Archivo/2026/2026-11), o en Archivos donde la carpeta Archivo no admite carpetas, como la de Gmail.

retention-on-closing = Al cerrar Picacho

retention-on-closing-caption = Se vacía al cerrarse la ventana, esperando como máximo { $seconds } segundos. Lo que no esté hecho para entonces espera a la próxima vez.

retention-empty-trash-of = Vaciar la papelera de { $account }

retention-empty-spam-of = Vaciar el spam de { $account }

retention-cleanup = Limpieza de carpetas

retention-cleanup-caption = Las reglas quitan el correo antiguo de una carpeta cada pocas horas, pidiéndole al servidor todo el correo, no solo el de aquí. Para otras carpetas, elige Regla de limpieza… en el menú de una carpeta de la barra lateral.

retention-cleanup-rule = Regla de limpieza…

retention-rule-title = { $mailbox } · { $account }

retention-edit = Editar

retention-remove = Quitar

retention-add-rule-for = Añadir una regla para { $account }

retention-clean-up-now = Limpiar ahora

retention-cleaning-up = Limpiando…

retention-editing = Regla de limpieza de { $mailbox } · { $account }

retention-older-than = Quitar el correo de más de

retention-keep-newest = Conservar solo los más recientes

retention-never = Nunca

retention-keep-all = Todos

retention-days = { $count ->
    [one] 1 día
   *[other] { $count } días
}

retention-years = { $count ->
    [one] 1 año
   *[other] { $count } años
}

retention-removed-mail = Correo quitado

retention-delete-caption = Se elimina definitivamente en el servidor: no se puede deshacer.

retention-deleted-for-good-here = El correo que se quita de aquí se elimina definitivamente.

retention-spare-starred = No quitar nunca el correo destacado

retention-spare-unread = No quitar nunca el correo sin leer

retention-removes-nothing = Esta regla no quita nada: al guardarla se quita la regla de la carpeta.

retention-save = Guardar regla

retention-cancel = Cancelar

retention-too-many-rules = Puedes tener hasta { $count } reglas de limpieza.

retention-summary-older = De más de { $days ->
    [one] 1 día
   *[other] { $days } días
}

retention-summary-keep = Conserva los { $shown } más recientes

retention-summary-deleted = se elimina definitivamente

retention-summary-trashed = se mueve a la papelera

retention-summary-spares-starred = respeta los destacados

retention-summary-spares-unread = respeta los no leídos

retention-not-run-yet = Aún no se ha ejecutado.

retention-last-run = Última ejecución { $when }: { $count ->
    [0] nada que quitar.
    [one] se quitó 1 mensaje.
   *[other] se quitaron { $shown } mensajes.
}

retention-last-failed = Última ejecución { $when }: { $e }

retention-cleaned-up = { $count ->
    [0] No hay nada que limpiar.
    [one] Se quitó 1 mensaje.
   *[other] Se quitaron { $shown } mensajes.
}

retention-some-failed = { $count ->
    [one] Una regla de limpieza no se pudo ejecutar. Su estado indica por qué.
   *[other] { $count } reglas de limpieza no se pudieron ejecutar. Su estado indica por qué.
    }
