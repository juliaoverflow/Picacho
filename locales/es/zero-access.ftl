## Datos sellados

zero-access-cant-be-opened = Esto no se puede abrir con las claves de este dispositivo: se modificó o se selló con otras claves.
zero-access-not-an-encrypted-file = Esto no es un archivo cifrado de Pinal.
zero-access-unknown-key-version = Esto se selló con la versión { $version } de la clave de Pinal Mail, que este dispositivo no recibió. Vuelve a iniciar sesión en Pinal Mail para obtenerla.
zero-access-not-a-sealed-message = Esto no es un mensaje sellado de Pinal Mail.
zero-access-not-a-sealed-object = Esto no es un elemento de calendario ni un contacto sellado de Pinal.
zero-access-index-too-large = El índice de un mensaje sellado es más grande de lo que podría ser el de cualquier mensaje.

## Concesiones de claves

zero-access-grant-signature-invalid = La concesión de claves de Pinal Accounts no está firmada con la clave de identidad de tu cuenta.
zero-access-grant-malformed = La concesión de claves de Pinal Accounts está mal formada ({ $field }).
zero-access-grant-unsupported = Pinal Accounts envió una concesión de claves que esta versión de Picacho no sabe leer. Actualiza Picacho.
zero-access-grant-for-another-sign-in = Pinal Accounts envió una concesión de claves hecha para otro inicio de sesión.
zero-access-grant-for-another-account = Pinal Accounts envió una concesión de claves para otra cuenta.
zero-access-identity-key-changed = La clave de identidad de tu cuenta de Pinal no es la que conoce este dispositivo, así que no se aceptaron sus claves. Si restableciste las claves de tu cuenta en Pinal Accounts, quita esta cuenta de Picacho y vuelve a añadirla.
zero-access-grant-unknown-mode = Pinal Accounts indica que Mail está en un modo que Picacho no conoce ({ $mode }). Actualiza Picacho.
zero-access-grant-key-mismatch = Una clave de la concesión de Pinal Accounts no es la clave que publica tu cuenta.
zero-access-couldnt-reach-pinal-accounts = No se pudo conectar con Pinal Accounts para obtener tus claves de correo. Comprueba tu conexión y vuelve a iniciar sesión.
zero-access-grant-refused = Pinal Accounts no dio tus claves de correo a este inicio de sesión. Vuelve a iniciar sesión.
zero-access-pinal-accounts-answered = Pinal Accounts respondió { $status } al pedirle tus claves de correo.

## La API de Pinal Mail

zero-access-not-zero-access = Esta cuenta de Pinal Mail ya no es de acceso cero. Vuelve a iniciar sesión para leerla por IMAP.
zero-access-start-over = Pinal Mail ya no sabe dónde se quedó esta lista; se vuelve a leer desde el principio.
zero-access-changed-elsewhere = Mientras tanto se modificó en otro lugar. Se vuelve a leer; repite tu cambio si aún hace falta.
zero-access-not-sealed-yet = Pinal Mail aún está sellando lo que guardaba antes de activar el acceso cero. Vuelve a intentarlo pronto.
zero-access-unexpected-answer = Pinal Mail envió una respuesta que Picacho no esperaba.
zero-access-answer-too-large = La respuesta de Pinal Mail era más grande de lo que podría ser cualquiera.
zero-access-couldnt-reach-pinal-mail = No se pudo conectar con Pinal Mail. Comprueba tu conexión.
zero-access-sign-in-again-for-access = Este inicio de sesión no lo permite. Vuelve a iniciar sesión en Pinal Mail y permite el acceso a calendarios y contactos.
zero-access-add-a-recipient = Añade al menos un destinatario.

## Inicio de sesión

zero-access-confirmation-code = Pinal mostrará el código { $code }. Permítelo solo si es el mismo código.
zero-access-calendar-access-refused = Pinal no dio a este inicio de sesión acceso a tus calendarios y contactos.
zero-access-no-keys = Este dispositivo no tiene tus claves de Pinal Mail. Vuelve a iniciar sesión en Pinal Mail para obtenerlas.
zero-access-keys-rotated = Tus claves de Pinal Mail cambiaron. Vuelve a iniciar sesión en Pinal Mail para obtener las nuevas.

## Correo

zero-access-no-such-mailbox = Pinal Mail no tiene ningún buzón { $name }.
zero-access-not-from-this-account = Este mensaje no es de esta cuenta de Pinal Mail.
zero-access-not-listed-yet = Este mensaje aún no se ha listado desde Pinal Mail. Comprueba si hay correo y vuelve a intentarlo.
zero-access-message-too-large = Este mensaje es más grande de lo que Picacho abre.
zero-access-label-not-allowed = Pinal Mail no puede guardar la etiqueta "{ $label }": usa letras, dígitos y signos de puntuación sin espacios ni comillas.
zero-access-folder-name-not-allowed = Los nombres de carpeta no pueden estar vacíos ni contener "/".
zero-access-unopenable-subject = (Este mensaje no se puede abrir con las claves de este dispositivo)

## Calendarios y contactos

zero-access-only-zero-access-accounts = Solo las cuentas de Pinal Mail de acceso cero guardan calendarios y contactos sellados.
zero-access-not-a-pinal-collection = Esto no es uno de los calendarios o libretas de direcciones sellados de Pinal Mail.
zero-access-object-too-large = Este elemento es demasiado grande para Pinal Mail.
zero-access-object-without-uid = Este elemento no tiene identificador (UID).
zero-access-app-passwords-need-open-mode = Pinal Mail no aceptó la contraseña de aplicación. Las contraseñas de aplicación solo funcionan en el modo abierto, que se activa en la pestaña Privacidad de Pinal.
zero-access-not-an-app-password = Eso no es una contraseña de aplicación de Pinal. Crea una en la pestaña Privacidad de Pinal: tiene este aspecto abcd2345-efgh6789-…

## Ajustes

zero-access-title = Correo de acceso cero
zero-access-off = El almacenamiento de acceso cero está desactivado
zero-access-off-about = Actívalo para Pinal Mail en tu cuenta de Pinal y vuelve a iniciar sesión aquí.
zero-access-mode-private = Modo privado: los servidores de Pinal no pueden leer tu correo, calendarios ni contactos; solo pueden las aplicaciones de Pinal, con tus claves.
zero-access-mode-open = Modo abierto: las aplicaciones de correo estándar también pueden iniciar sesión, con contraseñas de aplicación, mientras los servidores de Pinal guardan tus claves en memoria para ellas.
zero-access-read-sealed = Picacho lo lee sellado y lo abre en este dispositivo; las búsquedas se hacen aquí.
zero-access-read-with-app-password = Picacho lo lee por IMAP con una contraseña de aplicación, como otras aplicaciones de correo.
zero-access-privacy-tab = Ajustes de privacidad
zero-access-app-password = Usar una contraseña de aplicación en su lugar
zero-access-app-password-about = En el modo abierto, lee este buzón por IMAP y SMTP, como otras aplicaciones de correo, en lugar de abrirlo aquí. Crea la contraseña de aplicación en la pestaña Privacidad de Pinal.
zero-access-use-app-password = Usar contraseña de aplicación
zero-access-open-here-instead = Abrir el correo en este dispositivo en su lugar
zero-access-open-here-instead-about = Vuelve a iniciar sesión en Pinal para leer este buzón sellado, con tus claves en este dispositivo, como en el modo privado.

zero-access-sealed-name = (No se puede abrir el nombre)
zero-access-someone-elses-collection = Otra persona comparte esto contigo. Solo ella puede cambiarlo o compartirlo.
zero-access-shared-to-read = Se comparte contigo para leerlo, no para cambiarlo.
zero-access-shares-to-read-or-write = Pinal Mail comparte para leer, o para leer y escribir.
zero-access-their-key = Su clave: { $fingerprint }. Debe coincidir con la que aparece en sus ajustes.
zero-access-their-key-changed = Su clave ha cambiado a { $fingerprint }. Compruébala con esa persona y vuelve a elegir su acceso.
zero-access-shared-by = Compartido por { $address }
zero-access-leave-book-title = ¿Salir de la libreta de direcciones?
zero-access-leave-book-body = «{ $name }» se quita de tus libretas de direcciones. Sigue con su propietario, que puede volver a compartirla contigo.
zero-access-left-book = Has salido de la libreta de direcciones.
zero-access-key = Tu clave
zero-access-key-about = Quien comparta contigo un calendario o una libreta de direcciones puede compararla con la que ve.
zero-access-seal-names = Ocultar los nombres de calendarios y libretas
zero-access-seal-names-about = Sella los nombres y colores en este dispositivo para que los servidores de Pinal no puedan leerlos. Los nombres ya sellados siguen sellados al desactivarlo.
zero-access-names-sealed = Los nombres están sellados.
zero-access-names-readable = Los nombres nuevos no se sellan.
zero-access-publish-busy = Mostrar cuándo estoy ocupado
zero-access-publish-busy-about = Quien busque una hora para reunirse ve cuándo estás ocupado, nunca con qué. Los servidores de Pinal pueden leer estas horas.
zero-access-busy-published = Se muestran tus horas ocupadas.
zero-access-busy-withdrawn = No se muestran tus horas ocupadas.
