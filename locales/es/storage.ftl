storage-title = Almacenamiento

storage-caption = Lo que ocupa tu correo en sus servidores y en este dispositivo, y qué limpiar primero. Quitar saca los adjuntos de un mensaje, también en su servidor, y deja una nota breve en lugar de cada uno; Separar los guarda antes en un archivo.

storage-refresh = Actualizar

storage-measuring = Midiendo…

storage-measured = Medido el { $when }

storage-couldnt-measure = No se pudo medir el almacenamiento: { $e }

storage-mailboxes = Buzones

storage-account-here = { $count ->
        [one] { $shown } mensaje aquí, { $size }
       *[other] { $shown } mensajes aquí, { $size }
    }

storage-account-attachments = { $size } en mensajes con adjuntos

storage-deleted-storage = { $size } es correo eliminado que el servidor aún guarda.

storage-server-folders = En el servidor: { $folders }

storage-show-for = Mostrar las listas de

storage-all-accounts = Todas las cuentas

storage-on-this-device = En este dispositivo

storage-device-total = Picacho ocupa { $size } en este dispositivo

storage-database = Base de datos del correo

storage-database-caption = Listas, texto y ajustes, con { $size } de mensajes descargados.

storage-database-free = { $size } es espacio libre que se puede devolver.

storage-database-free-on-quit = { $size } es espacio libre, que se devuelve cuando Picacho se cierra.

storage-give-back = Devolver espacio libre

storage-giving-back = Devolviendo…

storage-space-given-back = La base de datos del correo ocupa { $size } menos.

storage-nothing-to-give-back = Aún no había espacio libre que devolver. Se devuelve cuando Picacho se cierra.

storage-maildir = Almacenamiento Maildir

storage-maildir-caption = Mensajes descargados guardados como archivos, como los guarda el almacenamiento Maildir de Copia y sincronización.

storage-local-folders-caption = Correo guardado en este dispositivo, aparte de cualquier cuenta.

storage-models-caption = Modelos para códigos de inicio de sesión, fechas, categorías y resúmenes.

storage-translation-models = Modelos de traducción

storage-translation-models-caption = Los idiomas de Envoy Translate, para traducir correo en este dispositivo.

storage-opened = Adjuntos abiertos

storage-opened-caption = Copias hechas para abrir adjuntos en otras apps; se vuelven a hacer cuando hace falta.

storage-clear = Borrar

storage-clearing = Borrando…

storage-opened-cleared = Se borraron { $size } de copias de adjuntos abiertos.

storage-partials = Descargas sin terminar

storage-partials-caption = Partes de mensajes grandes que aún se descargan. Se eliminan una semana después de detenerse.

storage-manage = Administrar

storage-open = Abrir

storage-at-least = al menos { $size }

storage-top-senders = Principales remitentes

storage-senders-caption = El correo de quién ocupa más espacio, según lo miden los servidores.

storage-unknown-sender = Sin remitente

storage-messages = { $count ->
        [one] { $shown } mensaje
       *[other] { $shown } mensajes
    }

storage-show-mail = Mostrar correo

storage-largest-messages = Mensajes más grandes

storage-largest-attachments = Adjuntos más grandes

storage-strip-caption = Quitar y Separar preguntan primero. El mensaje se reescribe sin sus adjuntos y se vuelve a poner donde estaba, con sus marcas y su fecha, antes de que se vaya el original.

storage-largest-local = Lo más grande en Carpetas locales

storage-nothing-here = Aún no hay nada aquí.

storage-strip = Quitar

storage-detach = Separar…

storage-local-detach-body = { $names } se guardarán donde elijas a continuación y luego se quitarán del archivo de este mensaje. Una nota en el mensaje dirá dónde se guardó cada uno. No se puede deshacer. Si el mensaje está firmado, también se quita su firma.

storage-local-delete-body = { $names } se quitarán para siempre del archivo de este mensaje, y quedará una nota breve en lugar de cada uno. No se puede deshacer, así que guarda antes lo que quieras conservar. Si el mensaje está firmado, también se quita su firma.

storage-local-changed = El archivo del mensaje cambió mientras se quitaban sus adjuntos, así que no se quitó nada. Inténtalo de nuevo.

storage-deleted-messages = { $count ->
        [one] { $shown } mensaje del servidor está marcado como eliminado.
       *[other] { $shown } mensajes del servidor están marcados como eliminados.
    }
