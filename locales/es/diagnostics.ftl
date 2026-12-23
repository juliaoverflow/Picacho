# Picacho en español (traducido de locales/en/diagnostics.ftl; allí están
# los comentarios de cada mensaje).

diagnostics-title = Diagnóstico de sincronización
diagnostics-intro = Cómo fueron las conexiones de Picacho con los servidores de cada cuenta: lo que los servidores dicen que pueden hacer (y los RFC que lo definen), cómo se protegieron las conexiones y cómo fueron las sincronizaciones recientes.
diagnostics-no-accounts = Añade una cuenta para ver su diagnóstico.
diagnostics-loading = Cargando…
diagnostics-refresh = Actualizar
diagnostics-copy-summary = Copiar resumen
diagnostics-summary-copied = Resumen copiado, sin contraseñas, tokens ni tus direcciones
diagnostics-overview = Resumen
diagnostics-provider = Proveedor
diagnostics-sign-in = Inicio de sesión
diagnostics-sign-in-password = Contraseña
diagnostics-sign-in-oauth = Inicio de sesión en el navegador (OAuth)
diagnostics-sign-in-kerberos = Kerberos
diagnostics-sign-in-certificate = Certificado de cliente
diagnostics-sign-in-app-password = Contraseña de aplicación
diagnostics-last-success = Última sincronización correcta
diagnostics-never = Nunca
diagnostics-last-error = Último error
diagnostics-none = Ninguno
diagnostics-runs = Sincronizaciones y envíos recientes
diagnostics-failures = Fallidos
diagnostics-failing-now = Fallos seguidos
diagnostics-median = Tiempo habitual de sincronización
diagnostics-slowest = Sincronización más lenta
diagnostics-servers = Servidores
diagnostics-role-incoming = Correo entrante
diagnostics-role-outgoing = Correo saliente
diagnostics-role-api = API de correo
diagnostics-role-identity = Correo saliente de { $address }
diagnostics-role-other = También contactado
diagnostics-security-tls = TLS
diagnostics-security-starttls = STARTTLS
diagnostics-last-connection = Última conexión
diagnostics-not-connected-yet = Aún no se ha visto ninguna conexión. Se registra la próxima vez que Picacho se conecte.
diagnostics-handshake-failed = Falló la negociación TLS: { $error }
diagnostics-verified = Certificado verificado
diagnostics-by-exception = Aceptado por una excepción de certificado
diagnostics-client-certificate = Se presentó tu certificado de cliente
diagnostics-seen = Visto el { $when }
diagnostics-certificate = Certificado
diagnostics-issued-by = Emitido por { $issuer }
diagnostics-valid-until = Válido hasta el { $date }
diagnostics-expired = Caducó el { $date }
diagnostics-capabilities = Capacidades
diagnostics-not-heard-yet = Aún no se conocen. Se registran la próxima vez que Picacho inicie sesión.
diagnostics-sasl = Métodos de inicio de sesión ofrecidos
diagnostics-detail-greeting = Saludo
diagnostics-detail-before-sign-in = Solo antes de iniciar sesión
diagnostics-detail-software = Software del servidor
diagnostics-detail-push = Notificaciones push
diagnostics-recent-syncs = Sincronizaciones recientes
diagnostics-no-runs = Aún no hay sincronizaciones registradas.
diagnostics-run-sync = Sincronización
diagnostics-run-send = Envío
diagnostics-run-ok = Hecho
diagnostics-run-retried = se intentó dos veces
diagnostics-checks = Comprobaciones de seguridad
diagnostics-checks-caption = Se conecta a cada servidor para revisar su TLS y su certificado, y consulta en el DNS sus registros DANE y los registros MX, MTA-STS y TLS-RPT del dominio de tu correo. No se envía nada más que lo necesario: ni contraseñas ni correo.
diagnostics-run-checks = Comprobar
diagnostics-checking = Comprobando…
diagnostics-checked-at = Comprobado el { $when }
diagnostics-refused = Rechazado: { $error }
diagnostics-problems = Problemas
diagnostics-chain = Certificados que mostró el servidor
diagnostics-dnssec-secure = Firmado con DNSSEC
diagnostics-dnssec-insecure = Sin firma DNSSEC
diagnostics-dnssec-bogus = Falló la validación DNSSEC
diagnostics-dane-none = Sin registros TLSA
diagnostics-dane-unsigned = Hay registros TLSA, pero no están firmados con DNSSEC, así que no cuentan
diagnostics-dane-bogus = Los registros TLSA no superan la validación DNSSEC
diagnostics-dane-matched = Coincide con el certificado del servidor ({ $record })
diagnostics-dane-mismatch = Ningún registro TLSA coincide con el certificado del servidor
diagnostics-dane-unusable = Ninguno de los registros TLSA es de un tipo que DANE defina
diagnostics-dane-not-compared = No se pudo ver el certificado del servidor para compararlo
diagnostics-domain = Dominio de correo { $domain }
diagnostics-domain-caption = Cómo te entregan el correo otros servidores.
diagnostics-mx = Servidores de correo (MX)
diagnostics-mx-none = Sin registros MX
diagnostics-mta-sts-none = No publica ninguna política MTA-STS
diagnostics-mta-sts-no-policy = El registro MTA-STS está publicado, pero no se encontró su política
diagnostics-mta-sts-enforce = Obligatoria
diagnostics-mta-sts-testing = Solo en pruebas
diagnostics-mta-sts-off = Desactivada
diagnostics-mta-sts-covers-all = La política nombra todos los hosts MX
diagnostics-mta-sts-uncovered = La política no nombra estos hosts MX: { $hosts }
diagnostics-tls-rpt-none = No pide informes TLS
diagnostics-mx-dane-usable = Protegido por DANE
diagnostics-mx-dane-none = Sin registros DANE utilizables
diagnostics-rejections = Certificados rechazados últimamente
diagnostics-export-title = Paquete de diagnóstico
diagnostics-export-caption = Un archivo ZIP para adjuntar a un informe de error: lo que muestra esta página de cada cuenta, las comprobaciones que hiciste y los mensajes del propio registro de Picacho. Se omiten las contraseñas, los tokens, tus direcciones y nombres, los nombres de tus carpetas y todo el correo.
diagnostics-export = Exportar paquete de diagnóstico censurado
diagnostics-exported = Paquete de diagnóstico guardado
diagnostics-clear-title = Borrar el diagnóstico registrado
diagnostics-clear-caption = Olvida las sincronizaciones registradas de cada cuenta y lo que se supo de sus servidores. Las sincronizaciones a partir de ahora se vuelven a registrar.
diagnostics-clear-body = Se olvidan las sincronizaciones registradas de cada cuenta, sus errores y lo que se supo de sus servidores. Tu correo y tus ajustes no cambian.
diagnostics-clear = Borrar
diagnostics-cleared = Diagnóstico registrado borrado

diagnostics-health-mx-null = No acepta correo (MX nulo)
diagnostics-health-spf-none = Sin registro SPF: los receptores no pueden saber qué servidores pueden enviar en nombre de este dominio
diagnostics-health-spf-lookups-ok = Consultas DNS: { $n } de las 10 que siguen los receptores
diagnostics-health-spf-lookups = Consultas DNS: { $n }; los receptores siguen 10 y dan por fallido el resto
diagnostics-health-spf-neutral-all = Termina en “?all”: el correo de otros servidores queda neutro, no fallido
diagnostics-health-spf-several = Más de un registro SPF: los receptores los dan todos por fallidos
diagnostics-health-spf-ptr = Usa “ptr”, en el que se pide a los receptores no confiar
diagnostics-health-spf-no-all = No termina en “-all” ni “~all”: el correo de otros servidores queda neutro
diagnostics-health-spf-pass-all = “+all” deja pasar a cualquier servidor
diagnostics-health-spf-missing-include = Se incluye { $domain }, pero no publica ningún registro SPF
diagnostics-health-spf-unknown = Los receptores no pueden leer “{ $term }”
diagnostics-health-dkim-none = No se encontró ninguna clave DKIM (selectores probados: { $n }, de tu correo, sus informes DMARC y los habituales)
diagnostics-health-dkim-broken = { $selector }: la clave no se puede leer
diagnostics-health-dkim-revoked = { $selector }: revocada (clave vacía)
diagnostics-health-dkim-testing = { $selector }: en pruebas (t=y), así que sus firmas cuentan como si no hubiera firma
diagnostics-health-dkim-short = { $selector }: RSA de { $bits } bits es débil; usa 2048
diagnostics-health-dkim-key = { $selector }: { $kind }, { $bits } bits
diagnostics-health-dkim-reports = Los informes de firmas fallidas van a { $to } ({ $percent } % de las firmas fallidas)
diagnostics-health-dkim-reports-no-address = El registro _report._domainkey no indica ninguna dirección (ra=), así que no se envían informes
diagnostics-health-dkim-reports-unusable = El registro _report._domainkey no se puede leer o hay varios, así que no se envían informes
diagnostics-health-dmarc-none = Sin política DMARC: los receptores deciden solos qué hacer con el correo que falla
diagnostics-health-dmarc-invalid = El registro DMARC no indica una política válida (p=)
diagnostics-health-dmarc-policy = Política “{ $policy }” para el { $percent }% del correo que falla, publicada en { $at }
diagnostics-health-dmarc-policy-at = Política “{ $policy }”, publicada en { $at }
diagnostics-health-dmarc-testing = En modo de prueba (t=y): los receptores aplican una política un nivel más suave
diagnostics-health-dmarc-pct = pct={ $percent } ya no forma parte de DMARC: usa t=y para probar una política
diagnostics-health-dmarc-monitor = “p=none” solo vigila: súbela a quarantine o reject cuando los informes estén bien
diagnostics-health-dmarc-no-reports = No pide informes agregados (rua)
diagnostics-health-dmarc-reports = Los informes agregados van a { $to }
diagnostics-health-dmarc-unauthorized = { $to } no ha aceptado recibir los informes de este dominio, así que los receptores no le envían ninguno
diagnostics-health-tls-rpt = Los informes van a { $to }
diagnostics-health-bimi-none = Sin registro BIMI
diagnostics-health-bimi-not-eligible = Los logotipos solo se muestran con una política DMARC de quarantine o reject para el 100% del correo
diagnostics-health-bimi-location = La dirección del logotipo debe ser un enlace HTTPS a un archivo SVG
diagnostics-health-bimi-no-certificate = Sin certificado de marca (a=): Gmail y Apple Mail no muestran el logotipo sin él
diagnostics-health-bimi-verified = Certificado de marca verificada (VMC) de { $holder }, válido hasta el { $until }
diagnostics-health-bimi-common = Certificado de marca común (CMC) de { $holder }, válido hasta el { $until }
diagnostics-health-bimi-certificate-failed = El certificado de marca no es válido: { $error }
diagnostics-health-wkd-advanced = método avanzado
diagnostics-health-wkd-direct = método directo
diagnostics-health-wkd-key = Sirve la clave { $fingerprint } de { $email } ({ $method })
diagnostics-health-wkd-no-key = Hay un directorio de claves web ({ $method }), pero no sirve ninguna clave válida de { $email }
diagnostics-health-wkd-none = Sin directorio de claves web: tus contactos no pueden encontrar tu clave OpenPGP desde tu dominio
diagnostics-health-dnsbl-listed = { $subject } está en { $list }: los servidores que la usan rechazan su correo o lo marcan como spam
diagnostics-health-dnsbl-clear = No está en { $lists }
diagnostics-health-dnsbl-checked = Comprobado: { $subjects }
diagnostics-health-dnsbl-unusable = { $lists } no respondió bien a través de tu servidor DNS, así que no se comprobó
diagnostics-health-dnsbl-nothing = No hay direcciones públicas que comprobar
diagnostics-tab = Diagnóstico de sincronización
diagnostics-record = Registrar el diagnóstico de sincronización
diagnostics-record-caption-off = Desactivado: no se registra nada de tus servidores, conexiones ni sincronizaciones. Actívalo para ver lo que pueden hacer tus servidores, cómo se protegieron las conexiones y cómo van las sincronizaciones a partir de ahora, y para exportar un paquete para un informe de error.
diagnostics-record-caption-on = Activado: Picacho registra cómo van sus conexiones y sincronizaciones, solo en este ordenador (nunca se sincroniza). Al desactivarlo se olvida todo lo registrado.
diagnostics-pim = Calendarios y contactos
diagnostics-pinned = Certificado verificado y anclado
diagnostics-run-drafts = Borradores
diagnostics-run-calendar = Calendario
diagnostics-run-contacts = Contactos
diagnostics-dns-reason =
    { $code ->
        [0] Otro error
        [1] Tipo de clave DNSSEC no compatible
        [2] Tipo de resumen DNSSEC no compatible
        [3] Respuesta desactualizada
        [4] Respuesta sustituida por una política
        [5] No se pudo comprobar DNSSEC
        [6] Error de validación DNSSEC
        [7] Firma DNSSEC caducada
        [8] Firma DNSSEC aún no válida
        [9] Falta la clave DNSSEC
        [10] Faltan las firmas DNSSEC
        [11] Clave DNSSEC no destinada a zonas
        [12] Falta la prueba DNSSEC
        [13] Error recordado
        [14] Servidor no preparado
        [15] Bloqueado por el operador del servidor
        [16] Bloqueado por orden externa
        [17] Bloqueado por un filtro que pediste
        [18] No se permite consultar este servidor
        [19] Respuesta desactualizada de que el nombre no existe
        [20] Servidor no responsable del dominio
        [21] Consulta no compatible
        [22] No se puede contactar con los servidores de nombres del dominio
        [23] Error de red
        [24] Los datos del dominio no se pueden usar
        [25] La firma DNSSEC caduca antes de empezar
        [26] Consulta demasiado temprana
        [27] Número de iteraciones NSEC3 no compatible
        [28] No se puede seguir la política pedida
        [29] Respuesta creada por el servidor
        [30] Tipo de registro no válido
        [31] Demasiadas consultas
        [32] Cuota agotada
        [33] DNSSEC desactivado para el dominio
        [34] El dominio necesita un DNS más reciente
        [35] Bloqueado por otro servidor DNS
       *[other] Motivo desconocido
    }
diagnostics-dns-says = El servidor DNS dice: { $reason } (código { $code })
diagnostics-dns-says-more = El servidor DNS dice: { $reason } (código { $code }), «{ $text }»

diagnostics-health-caa-none = Sin registro CAA «issuemail»: cualquier autoridad puede emitir certificados S/MIME para sus direcciones

# $issuers: certificate authorities, by domain; $at: the domain whose record it is
diagnostics-health-caa-issuers = Solo { $issuers } puede emitir certificados S/MIME para sus direcciones, según { $at }

diagnostics-health-caa-nobody = Ninguna autoridad puede emitir certificados S/MIME para sus direcciones, según { $at }
