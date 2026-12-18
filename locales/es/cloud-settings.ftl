cloud-settings-explained = Los adjuntos demasiado grandes para tu servidor de salida se suben aquí y se envían como enlaces: a Nextcloud, a una carpeta WebDAV, a Google Drive, OneDrive, Proton Drive o Tuta Drive de una cuenta de correo, a Dropbox, a un bucket compatible con S3 o a iCloud Drive. Los mensajes cifrados nunca se comparten así.

cloud-settings-kind = Almacenamiento

cloud-settings-server-address = Dirección del servidor

cloud-settings-folder-address = Dirección de la carpeta

cloud-settings-user-name = Nombre de usuario

cloud-settings-app-password = Contraseña de aplicación

cloud-settings-password-kept = Guardada en el llavero; escribe una nueva para cambiarla

cloud-settings-folder = Carpeta

cloud-settings-folder-caption = Dónde van los archivos, los de cada mensaje en su propia carpeta

cloud-settings-public-address = Dirección pública

cloud-settings-public-address-caption = La dirección web en la que se ven los archivos de la carpeta, si no es su dirección WebDAV

cloud-settings-links-expire = Los enlaces dejan de funcionar tras

cloud-settings-never = Nunca

cloud-settings-days = { $days ->
        [one] { $days } día
       *[other] { $days } días
    }

cloud-settings-in-use = Los archivos grandes se comparten desde { $host }.

cloud-settings-not-set-up = Sin configurar: los adjuntos grandes se envían por correo.

cloud-settings-check = Comprobar

cloud-settings-checking = Comprobando…

cloud-settings-connected = Conectado.

cloud-settings-remove = Quitar

cloud-settings-save = Guardar

cloud-settings-saved = Almacenamiento en la nube guardado

cloud-settings-needs-address-and-user = Introduce la dirección del almacenamiento y tu nombre de usuario.

cloud-settings-account = Cuenta

cloud-settings-account-caption = Su propio almacenamiento, con la misma sesión que la cuenta. Picacho solo tiene acceso a los archivos que pone allí.

cloud-settings-no-google-account = Añade una cuenta de Gmail con sesión iniciada con Google para usar su Drive.

cloud-settings-no-graph-account = Añade una cuenta de Outlook que use Microsoft Graph para usar su OneDrive.

cloud-settings-choose-an-account = Elige la cuenta cuyo almacenamiento quieres usar.

cloud-settings-connect = Conectar

cloud-settings-connecting = Esperando el inicio de sesión en tu navegador…

cloud-settings-in-use-elsewhere = { $host } está configurado en un dispositivo de Apple: aquí los adjuntos grandes se envían por correo.

cloud-settings-needs-password = Escribe la contraseña o la clave secreta: la guardada era la de Dropbox.

cloud-settings-needs-endpoint-and-key = Escribe el endpoint del almacenamiento y tu ID de clave de acceso.

cloud-settings-endpoint = Endpoint

cloud-settings-endpoint-caption = Por ejemplo s3.eu-west-1.amazonaws.com, <cuenta>.r2.cloudflarestorage.com o s3.us-west-004.backblazeb2.com

cloud-settings-bucket = Bucket

cloud-settings-region = Región

cloud-settings-region-placeholder = Deducida del endpoint

cloud-settings-region-caption = Déjala vacía para AWS y Cloudflare R2; si no, como la nombre el servicio (us-east-1 si no tiene)

cloud-settings-access-key = ID de clave de acceso

cloud-settings-secret-key = Clave de acceso secreta

cloud-settings-s3-public-address-caption = Dónde se ven públicamente los archivos del bucket (un bucket público o una CDN), para enlaces que no caducan; vacía para enlaces firmados

cloud-settings-s3-links-expire-caption = Los enlaces firmados funcionan como mucho 7 días; con una dirección pública no caducan.

cloud-settings-dropbox-caption = Los archivos van a la carpeta de Picacho en tu Dropbox, cada uno con un enlace que puede ver quien lo tenga.

cloud-settings-dropbox-connected = Conectado como { $account }. Conecta de nuevo para usar otra cuenta.

cloud-settings-dropbox-not-connected = Sin conectar: Conectar abre Dropbox en tu navegador.

cloud-settings-dropbox-not-registered = Esta compilación de Picacho no tiene clave de app de Dropbox (Ajustes → Desarrollador → Configuración).

cloud-settings-dropbox-links-expire-caption = Los enlaces que caducan necesitan un plan de pago de Dropbox; si no, no caducan.

cloud-settings-icloud-explained = Los archivos se guardan en la carpeta de Picacho en iCloud Drive, e iCloud crea un enlace desde el que cualquiera puede descargar una copia cuando los ha subido. iCloud decide cuánto duran los enlaces.

cloud-settings-no-proton-account = Añade una cuenta de Proton (con inicio de sesión directo en Proton, no a través de Bridge) para usar su Proton Drive.

cloud-settings-proton-account-caption = Su propio Proton Drive, con el inicio de sesión de la cuenta. Los archivos se cifran en este dispositivo antes de subirse; los enlaces llevan su contraseña tras el #.

cloud-settings-not-allowed = { $host } está configurado, pero tu organización no lo permite: los archivos adjuntos grandes se envían por correo.

cloud-settings-turned-off-by-organization = Tu organización no permite compartir archivos adjuntos grandes desde el almacenamiento en la nube.

cloud-settings-limited-by-organization = Tu organización solo permite los almacenamientos que se indican aquí.

cloud-settings-no-tuta-account = Añade una cuenta de Tuta para usar su Tuta Drive.

cloud-settings-tuta-account-caption = Su propio Tuta Drive, con el inicio de sesión de la cuenta. Los archivos se cifran en este dispositivo antes de subirse; los enlaces llevan su clave después del #.

cloud-settings-link-password-on = Los enlaces necesitan contraseña

cloud-settings-link-password-on-caption = Dile la contraseña a los destinatarios por otro medio. Desactivado: cualquiera con el enlace puede abrir su archivo.

cloud-settings-link-password = Contraseña del enlace

cloud-settings-needs-link-password = Escribe una contraseña para los enlaces.

cloud-settings-links = Enlaces enviados

cloud-settings-links-caption = Copia, cambia o termina los enlaces a archivos que enviaste desde Tuta Drive.

cloud-settings-links-show = Mostrar

cloud-settings-links-refresh = Actualizar

cloud-settings-links-loading = Cargando…

cloud-settings-links-none = Aún no has enviado enlaces.

cloud-settings-links-more = { $count ->
        [one] No se muestra { $count } enlace más antiguo.
       *[other] No se muestran { $count } enlaces más antiguos.
    }

cloud-settings-link-sent = Enviado el { $date }

cloud-settings-link-ends = Caduca el { $date }

cloud-settings-link-no-end = No caduca

cloud-settings-link-protected = Pide la contraseña

cloud-settings-link-copy = Copiar enlace

cloud-settings-link-copied = Enlace copiado

cloud-settings-link-new-end = Deja de funcionar tras

cloud-settings-link-add-password = Añadir contraseña

cloud-settings-link-remove-password = Quitar contraseña

cloud-settings-link-password-title = ¿Cambiar el enlace?

cloud-settings-link-password-body = { $name } recibe un enlace nuevo y el anterior deja de funcionar. Picacho copia el nuevo enlace para que lo envíes.

cloud-settings-link-new-copied = Enlace nuevo copiado. El anterior ya no funciona.

cloud-settings-link-changed = Enlace cambiado

cloud-settings-link-stop = Dejar de compartir

cloud-settings-link-stop-title = ¿Dejar de compartir { $name }?

cloud-settings-link-stop-body = El enlace deja de funcionar. El archivo sigue en Tuta Drive.

cloud-settings-link-stopped = Enlace terminado
