developer-title = Desarrollo
app-config-title = Configuración
app-config-explained = Registros de inicio de sesión, servidores y claves de servicio que normalmente se compilan al crear Picacho (desde .env). Cada campo empieza con el valor de la compilación, o el del entorno donde Picacho lo lee; lo que guardes aquí se usa en su lugar, y Usar predeterminado vuelve a él.
app-config-applies = Los nuevos inicios de sesión y solicitudes usan de inmediato lo guardado. Las cuentas ya añadidas conservan el registro con el que iniciaron sesión hasta que vuelvan a iniciarla.
app-config-secrets = Lo que se guarda aquí se conserva en el llavero del sistema, no en la base de datos de Picacho, y no se incluye en las copias de seguridad.

## Cambiado fuera de Picacho

app-config-outside-notice = La configuración de desarrollo se cambió fuera de Picacho. No se usará hasta que la revises en Ajustes → Desarrollo.
app-config-outside-warning = La configuración de desarrollo del llavero se cambió fuera de Picacho. Hasta que elijas, Picacho usa los valores predeterminados. Usa estos valores solo si los cambiaste tú: deciden adónde se envían los inicios de sesión, los tokens y el correo.
app-config-outside-removed = Se quitó del llavero la configuración guardada.
app-config-outside-empty = (vacío)
app-config-outside-accept = Usar estos valores
app-config-outside-discard = Descartar

## Grupos

app-config-group-google = Google
app-config-group-microsoft = Microsoft
app-config-group-fastmail = Fastmail
app-config-group-dropbox = Dropbox (adjuntos grandes)
app-config-group-pinal = Pinal
app-config-group-push-relay = Relé push (autoalojado)
app-config-group-proton = Proton Mail
app-config-group-proton-push = Notificaciones push de Proton
app-config-group-proton-pass = Proton Pass
app-config-group-firebase = Firebase (push de Proton)
app-config-group-translation = Servicios de traducción
app-config-group-local-ai = Modelos de IA local

## Valores

app-config-google-client-id = ID de cliente OAuth
app-config-google-client-secret = Secreto de cliente OAuth
app-config-microsoft-client-id = ID de aplicación (cliente) de Entra
app-config-fastmail-client-id = ID de cliente OAuth
app-config-dropbox-app-key = Clave de app
app-config-pinal-accounts = Servidor de Pinal Accounts
app-config-pinal-client-id = ID de cliente OAuth
app-config-pinal-mail-domains = Dominios de correo (separados por comas)
app-config-pinal-imap = Servidor IMAP (host:puerto)
app-config-pinal-smtp = Servidor SMTP (host:puerto)
app-config-pinal-mail-api = API de correo para el correo de acceso cero (dirección)
app-config-push-relay = Relé push para notificaciones instantáneas (dirección)
app-config-proton-app-token = Token del nombre de la aplicación
app-config-proton-app-version = Versión de la aplicación
app-config-proton-app-platform = Plataforma forzada
app-config-proton-push-app-token = Token del nombre de la aplicación
app-config-proton-push-app-version = Versión de la aplicación
app-config-proton-push-app-platform = Plataforma
app-config-proton-pass-app-token = Token del nombre de la aplicación
app-config-proton-pass-app-version = Versión de la aplicación
app-config-proton-pass-app-platform = Plataforma
app-config-fcm-api-key = Clave de API web
app-config-fcm-app-id = ID de la aplicación Android
app-config-fcm-project-id = ID del proyecto
app-config-fcm-sender-id = ID del remitente (número del proyecto)
app-config-fcm-package = Nombre del paquete Android
app-config-fcm-cert-sha1 = SHA-1 del certificado de firma
app-config-fcm-vapid-key = Clave VAPID de web push
app-config-deepl-api-key = Clave de API de DeepL
app-config-libretranslate-api-key = Clave de API de LibreTranslate (no hace falta para un servidor propio sin claves)
app-config-libretranslate-url = Servidor de LibreTranslate
app-config-models-url = Descargar modelos de (comprobados como los archivos publicados)
app-config-local-models = Carpeta de modelos sin publicar

app-config-local-fonts = Carpeta de fuentes de emojis sin publicar

## De dónde viene cada valor

app-config-source-default = { $variable } · predeterminado
app-config-source-default-none = { $variable } · sin definir
app-config-source-fallback = { $variable } · sin definir, así que { $fallback }
app-config-source-settings = { $variable } · definido aquí
app-config-source-off = { $variable } · desactivado aquí
app-config-use-default = Usar predeterminado

## Guardar

app-config-save = Guardar
app-config-saving = Guardando…
app-config-saved = Configuración guardada
app-config-unchanged = No ha cambiado nada
app-config-invalid-text = no puede contener saltos de línea ni otros caracteres de control.
app-config-invalid-url = no es una dirección http o https.
app-config-invalid-server = no es un host y un puerto, como mail.example.com:993.
app-config-invalid-push-relay = no es una dirección https sin nada después del host (http solo para este dispositivo).

app-config-invalid-dropbox-app-key = no es una clave de app de Dropbox (letras y dígitos).
app-config-invalid-libretranslate-url = no es una dirección https (http solo para este equipo), o contiene un usuario, contraseña, consulta o fragmento.
app-config-unknown = no es un valor que definan los Ajustes.

## Desarrollo: diagnóstico

developer-diagnostics-title = Diagnóstico
developer-diagnostics = Resumen de diagnóstico
developer-diagnostics-caption = La versión, la compilación y la plataforma de Picacho, y de dónde viene cada valor de Configuración, sin los valores, direcciones ni carpetas: para pegarlo en un informe de errores.
developer-copy-diagnostics = Copiar
developer-diagnostics-copied = Diagnóstico copiado
developer-logs = Registros
developer-logs-caption = Las últimas líneas que escribieron la ventana y el proceso en segundo plano. Los registros solo se guardan cuando Picacho no se inicia desde un terminal.
developer-refresh-logs = Actualizar
developer-open-folder = Abrir
developer-log-none = Aún no hay registro.
developer-log-empty = El registro está vacío.
developer-couldnt-open-folder = No se pudo abrir la carpeta: { $error }

## Desarrollo: ubicación de los datos

developer-locations-title = Ubicación de los datos
developer-location-data = Datos (cuentas, la caché de correo, la base de datos)
developer-location-settings = Ajustes (settings.json, atajos, temas)
developer-location-state = Estado de la ventana (state.json)
developer-location-cache = Caché (se puede eliminar sin problema)
developer-location-models = Modelos de IA local
developer-location-logs = Registros
developer-location-profiles = Otros perfiles
developer-location-keychain = Servicio del llavero
developer-location-keychain-caption = Las contraseñas, los tokens y la configuración de desarrollo se guardan en el llavero del sistema con este nombre.

## Desarrollo: vista previa de la disposición de teléfono

developer-preview-title = Vista previa de la disposición de teléfono
developer-preview = Mostrar la disposición de teléfono
developer-preview-caption-set = Elegido aquí. Se aplica la próxima vez que se inicie Picacho.
developer-preview-caption-env-on = Activado de forma predeterminada (PICACHO_MOBILE). Se aplica la próxima vez que se inicie Picacho.
developer-preview-caption-env-off = Desactivado de forma predeterminada (PICACHO_MOBILE). Se aplica la próxima vez que se inicie Picacho.
developer-preview-top = Espacio arriba (puntos)
developer-preview-bottom = Espacio abajo (puntos)
developer-preview-inset-caption = Vacío: { $points }, el predeterminado.
developer-preview-saved = Guardado. Se aplica la próxima vez que se inicie Picacho.
developer-preview-bad-inset = El espacio de arriba y de abajo debe ser cada uno un número de puntos entre 0 y 200.

## Desarrollo: subpestañas

developer-tab-general = General
developer-tab-logs = Registros
developer-logs-title = Registros

app-config-group-tuta = Tuta Mail
app-config-tuta-client-version = Versión del cliente
app-config-tuta-client-name = Nombre del cliente
app-config-tuta-platform = Plataforma alternativa
app-config-tuta-api = Servidor de la API
app-config-tuta-mail-namespace = Espacio de nombres del correo
app-config-tuta-system-sender = Remitente del sistema
app-config-invalid-mail-namespace = no son solo letras minúsculas.
app-config-invalid-address = no es una dirección de correo.
app-config-invalid-tuta-platform = no es linux, macos, windows, android, ios ni web.
