## Lectura de certificados

trust-not-a-certificate = Esto no es un certificado que Picacho pueda leer.
trust-no-certificates-in-file = No se encontraron certificados en este archivo (PEM, DER o PKCS#7).
trust-too-many-in-file = Un archivo puede contener como máximo { $n } certificados.
trust-file-too-large = { $file } es demasiado grande para ser un archivo de certificados.
trust-not-an-authority = «{ $name }» no es una autoridad de certificación. Para aceptar el certificado propio de un servidor, examina el servidor abajo y confía en su certificado.
trust-authority-expired = «{ $name }» ha caducado, así que no puede avalar nada.
trust-too-many-authorities = Picacho confía como máximo en { $n } autoridades propias.
trust-too-many-exceptions = Picacho guarda como máximo { $n } excepciones de servidor.
trust-invalid-host = Introduce el nombre o la dirección IP del servidor.
trust-invalid-port = Introduce un puerto entre 1 y 65535.

## Conexión

trust-hint-settings = para confiar en él, consulta Ajustes → Red → Certificados
trust-exception-mismatch = { $host }:{ $port } mostró un certificado distinto del que aceptaste para él (SHA-256 { $found }). Si se sustituyó el certificado del servidor, vuelve a examinarlo en Ajustes → Red → Certificados.
trust-exception-unverifiable-with-client-certificate = Tu certificado de cliente solo se envía a un servidor verificado antes, y el certificado de { $host }, aceptado por una excepción, no se puede verificar por sí solo (ha caducado o no es autofirmado); no se conectó. Pide un certificado que se verifique o añade la autoridad que lo emitió en Ajustes → Red → Certificados.
trust-no-certificate = El servidor no mostró ningún certificado.
trust-encrypted-hello-refused = { $host } rechazó la conexión que oculta su nombre (Encrypted Client Hello).
trust-certificate-changed = { $host } mostró un certificado distinto en una segunda conexión; vuelve a intentarlo
trust-unknown-destination = Picacho no pudo saber a qué servidor va esta conexión
trust-handshake-failed = No se pudo establecer la conexión segura: { $error }
trust-starttls-refused = El servidor no inició el cifrado: { $said }
trust-starttls-garbled = La respuesta del servidor antes del cifrado no es una que Picacho entienda.
trust-data-before-tls = El servidor envió datos inesperados antes de que empezara el cifrado.

## Cómo se llega a un servidor

trust-upgrade = Cifrado
trust-upgrade-none = TLS
trust-upgrade-imap = IMAP STARTTLS
trust-upgrade-pop = POP3 STLS
trust-upgrade-smtp = SMTP STARTTLS
trust-upgrade-sieve = Sieve STARTTLS
trust-upgrade-ldap = LDAP StartTLS

## Qué le pasa a un certificado

trust-problem-expired = El certificado ha caducado.
trust-problem-not-yet-valid = El certificado aún no es válido.
trust-problem-self-signed = El certificado se avala a sí mismo (autofirmado); ninguna autoridad de confianza lo avala.
trust-problem-unknown-issuer = El certificado lo emitió una autoridad que no es de confianza, o el servidor no envió las autoridades intermedias.
trust-problem-name-mismatch = El certificado es para nombres distintos del de este servidor.
trust-problem-other = El certificado no se puede verificar: { $error }

## Ajustes

trust-authorities = Autoridades de certificación
trust-authorities-explained = Autoridades en las que Picacho confía además de las del sistema, como la raíz propia de tu empresa. Cada una puede ser de confianza para conexiones a servidores, para firmas S/MIME o para ambas. El almacén de confianza del sistema no se modifica.
trust-no-authorities = Ninguna: Picacho confía en las autoridades en las que confía el sistema.
trust-add-authority = Añadir autoridad…
trust-authority-caption = Emitido por { $issuer } · hasta { $until } · { $fingerprint }…
trust-for-connections = Conexiones
trust-for-smime = S/MIME
trust-show-details = Detalles
trust-hide-details = Ocultar detalles
trust-remove = Quitar
trust-remove-authority-title = ¿Dejar de confiar en esta autoridad?
trust-remove-authority-body = Los servidores y firmantes S/MIME avalados solo por «{ $name }» dejarán de ser de confianza.
trust-authorities-added =
    { $n ->
        [0] Ya se confiaba en estas autoridades.
        [one] Se confió en una autoridad.
       *[other] Se confió en { $n } autoridades.
    }
trust-authority-added = Se confió en «{ $name }» como autoridad.
trust-authority-removed = La autoridad ya no es de confianza.
trust-saved = Guardado.
trust-saving = Guardando…

trust-exceptions = Excepciones de servidor
trust-exceptions-explained = Servidores cuyo certificado Picacho acepta aunque no se pueda verificar, como uno autofirmado. Cada excepción es para un servidor y un puerto y ese certificado exacto: si el servidor muestra otro, Picacho se niega a conectarse.
trust-no-exceptions = Ninguna.
trust-exception-caption = { $name } · hasta { $until } · SHA-256 { $fingerprint }
trust-remove-exception-title = ¿Quitar esta excepción?
trust-remove-exception-body = Picacho volverá a verificar el certificado de { $host }:{ $port } como de costumbre.
trust-exception-added = Picacho acepta este certificado para { $host }:{ $port }.
trust-exception-removed = Se quitó la excepción.

trust-examine-title = Examinar el certificado de un servidor
trust-recent-explained = Rechazados hace poco por sus certificados:
trust-examine-explained = Mira qué certificado muestra un servidor y por qué no es de confianza antes de confiar en él. No se envía al servidor nada más que lo necesario para iniciar el cifrado.
trust-host = Servidor
trust-host-placeholder = mail.example.com
trust-port = Puerto
trust-examine = Examinar
trust-examining = Conectando…
trust-dismiss = Descartar
trust-close = Cerrar
trust-accepted-verified = Picacho confía en este certificado: se puede verificar.
trust-accepted-exception = Picacho acepta este certificado: hiciste una excepción para él.
trust-refused = Picacho no confía en este certificado: { $error }
trust-chain = Emitido a través de: { $names }
trust-this-certificate = Confiar en este certificado para este servidor
trust-its-authority = Confiar en su autoridad, «{ $name }»
trust-before-trusting = Confía solo en un certificado cuya huella SHA-256 te haya confirmado el administrador del servidor. Si no, alguien en la red podría estar suplantando al servidor para leer tu correo y tu contraseña.
trust-subject = Emitido para
trust-issuer = Emitido por
trust-names = Nombres
trust-valid = Válido
trust-valid-range = Del { $from } al { $until }
trust-serial = Número de serie
trust-and-more = , y { $n } más

trust-managed-connections = De confianza para tu organización en las conexiones

trust-managed-smime = De confianza para tu organización en S/MIME

trust-managed-both = De confianza para tu organización en las conexiones y en S/MIME

trust-dane-mismatch = { $host }:{ $port } mostró un certificado que no figura en sus registros DANE; no se conectó.

trust-dane-records-bogus = Los registros DANE de { $host }:{ $port } no pasaron las comprobaciones DNSSEC; no se conectó.
