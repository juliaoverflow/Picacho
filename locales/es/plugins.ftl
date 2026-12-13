# Picacho en español (traducido de locales/en/plugins.ftl; allí están los
# comentarios de cada mensaje).

plugins-title = Complementos
plugins-intro = Los complementos añaden una pestaña junto al mensaje, distintivos a los mensajes y botones al redactor. Cada uno funciona aislado de tus archivos y apps, y solo recibe lo que pide abajo.
plugins-none = Aún no hay complementos. Instala uno desde su archivo .zip o pon su carpeta en { $path }.
plugins-none-phone = Aún no hay complementos. Instala uno desde su archivo .zip.
plugins-install = Instalar complemento…
plugins-show-folder = Mostrar carpeta
plugins-installed = { $name } está instalado. Permítelo abajo para usarlo.
plugins-problems = No instalados
plugins-cant-read = { $id }: { $why }
plugins-adds = Añade { $slots }.
plugins-adds-panel = una pestaña junto a los mensajes
plugins-adds-badges = distintivos en los mensajes
plugins-adds-buttons = { $count ->
        [one] un botón en el redactor
       *[other] { $count } botones en el redactor
    }
plugins-newer-manifest = Hecho para un Picacho más reciente (versión de manifiesto { $version }).
plugins-needs-newer-picacho = Necesita Picacho { $version } o posterior.
plugins-adds-rules = { $count ->
        [one] una acción para reglas
       *[other] { $count } acciones para reglas
    }
plugins-optional = Opcional
plugins-ask-title = ¿Permitir más a { $name }?
plugins-ask-body = Pide: { $asks }.
plugins-ask-allow = Permitir
plugins-version = Versión { $version }.
plugins-by = De { $author }.
plugins-version-by = Versión { $version }, de { $author }.
plugins-changed = Se actualizó o pide más desde que lo permitiste. Vuelve a permitirlo para usarlo.
plugins-permissions = Permisos
plugins-asks-nothing = Nada más allá de lo que añade.
plugins-sees-envelope = Ver de quién y para quién son los mensajes, sus asuntos y fechas
plugins-reads-text = Leer el texto del mensaje que abres
plugins-reads-draft = Leer lo que escribes cuando pulsas sus botones
plugins-writes-mark = Marcar mensajes como leídos o no leídos
plugins-writes-star = Destacar mensajes
plugins-writes-label = Añadir etiquetas a los mensajes
plugins-writes-note = Añadir a las notas de los mensajes
plugins-writes-compose = Escribir en el mensaje que redactas
plugins-connects-to = Conectarse a { $hosts }
plugins-accounts = Cuentas que ve
plugins-settings = Ajustes
plugins-edit-settings = Editar ajustes
plugins-save = Guardar
plugins-cancel = Cancelar
plugins-settings-saved = Ajustes guardados.
plugins-secret-saved = Guardado
plugins-not-set = Sin definir
plugins-setting-too-long = Ese ajuste es demasiado largo.
plugins-remove = Quitar
plugins-remove-title = ¿Quitar { $name }?
plugins-remove-body = También se borran sus ajustes y lo que guardó en este dispositivo.
plugins-panel-empty = Nada que mostrar para este mensaje.
plugins-try-again = Reintentar
plugins-turned-off = Tu organización desactivó los complementos.
plugins-not-installed = No hay ningún complemento { $id } instalado.
plugins-not-allowed = { $name } no está permitido en este dispositivo.
plugins-not-for-account = { $name } no tiene permiso para ver el correo de esta cuenta.
plugins-changed-while-read = { $name } cambió mientras se leía. Inténtalo de nuevo.
plugins-bad-answer = { $name } respondió algo que Picacho no puede usar.
plugins-too-much-work = { $name } tardó demasiado y se detuvo.
plugins-failed = { $name } se detuvo con un error.
plugins-not-a-package = Eso no es un paquete de complemento. Necesita un plugin.json y un plugin.wasm.
plugins-package-too-large = Ese complemento es demasiado grande.
plugins-bad-manifest = Su plugin.json no se puede usar: { $why }
plugins-bad-module = Su plugin.wasm no se puede ejecutar: { $why }
