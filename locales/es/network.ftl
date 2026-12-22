## Conexión a través de un proxy

sync-proxy-connection-failed = la conexión falló: { $error }
sync-proxy-auth-required = el proxy pide un nombre de usuario y una contraseña
sync-proxy-auth-rejected = el proxy no aceptó el nombre de usuario y la contraseña
sync-proxy-refused = el proxy se negó: { $reason }
sync-proxy-garbled = la respuesta del proxy no es una que Picacho entienda
sync-proxy-unsendable = el nombre del servidor o las credenciales no se pueden enviar al proxy
sync-proxy-closed-early = el proxy cerró la conexión
sync-proxy-timed-out = se agotó el tiempo de espera
sync-proxy-proxy-unresolved = no se pudo resolver el nombre del proxy
sync-proxy-unresolved = no se pudo resolver { $host }
sync-proxy-inside = { $host } lleva a este ordenador o a su red, a los que esta conexión no puede llegar
sync-proxy-could-not-connect = No se pudo conectar con { $host }:{ $port }: { $error }
sync-proxy-proxied-inside = { $host } no se pidió a través del proxy, que podría llegar a este ordenador o a su red (consulta Ajustes → Lectura)
sync-proxy-through-failed = No se pudo conectar con { $host }:{ $port } a través del proxy { $proxy }: { $error }
sync-proxy-unsupported = Al proxy { $proxy } se llega por TLS, que las conexiones de correo no pueden usar

## Respuestas SOCKS (RFC 1928)

sync-proxy-socks-general-failure = fallo general
sync-proxy-socks-not-allowed = no lo permiten sus reglas
sync-proxy-socks-network-unreachable = red inaccesible
sync-proxy-socks-host-unreachable = servidor inaccesible
sync-proxy-socks-connection-refused = el servidor rechazó la conexión
sync-proxy-socks-ttl-expired = la conexión caducó por el camino
sync-proxy-socks-command-not-supported = no admite conectar
sync-proxy-socks-address-not-supported = no admite ese tipo de dirección
sync-proxy-socks-code = respuesta { $code }

## Archivos de configuración automática de proxy (PAC)

sync-proxy-pac-bad-url = La dirección del archivo PAC debe empezar por http://, https:// o file://.
sync-proxy-pac-too-large = El archivo PAC ocupa más de 1 MB.
sync-proxy-pac-unreadable = El archivo PAC no es JavaScript válido: { $error }
sync-proxy-pac-no-function = El archivo PAC no tiene la función FindProxyForURL.
sync-proxy-pac-too-slow = El archivo PAC tardó demasiado en responder.
sync-proxy-pac-timed-out = El archivo PAC no respondió a tiempo.
sync-proxy-pac-busy = El archivo PAC está ocupado respondiendo otras solicitudes.
sync-proxy-pac-wedged = El archivo PAC ha dejado de responder.
sync-proxy-pac-stopped = El proceso del archivo PAC se ha detenido.
sync-proxy-pac-failed = No se pudo usar el archivo PAC: { $error }

## Comprobaciones de Ajustes

sync-proxy-problem-host = Introduce el nombre o la dirección del servidor proxy.
sync-proxy-problem-port = Introduce el puerto del proxy (1–65535).
sync-proxy-problem-user = El nombre de usuario es demasiado largo o tiene caracteres que el proxy no admite (el de un proxy HTTP no puede tener dos puntos).
sync-proxy-problem-password = La contraseña es demasiado larga (255 bytes como máximo) o tiene saltos de línea.
sync-proxy-problem-tor-host = Introduce la dirección en la que escucha Tor, como 127.0.0.1.
sync-proxy-problem-tor-port = Introduce el puerto SOCKS de Tor: 9050, o 9150 para Tor Browser.
sync-proxy-problem-pac-url = Introduce la dirección del archivo PAC, empezando por http://, https:// o file://.
sync-proxy-problem-bypass = La lista de servidores a los que conectar directamente es demasiado larga o tiene saltos de línea u otros caracteres de control.

## Prueba de Ajustes

sync-proxy-test-through = Conectado a { $server } a través de { $proxy }.
sync-proxy-test-direct = Conectado a { $server } directamente (estos ajustes no usan proxy para él).
sync-proxy-test-reached = Se llegó al proxy en { $proxy }. Añade una cuenta para probar una conexión completa a través de él.
sync-proxy-test-unreachable = No se pudo llegar al proxy en { $proxy }: { $error }
sync-proxy-test-pac-loaded = El archivo PAC se cargó. Añade una cuenta para probar una conexión completa a través de él.
sync-proxy-test-nothing = Estos ajustes no usan un proxy propio.

## Ajustes → Red

network-proxy = Proxy
network-explained = Las conexiones de Picacho, a servicios web y (salvo que lo desactives) a servidores de correo, pueden pasar por un proxy. A los servidores de este ordenador, como Proton Mail Bridge, siempre se llega directamente.
network-mode-system = Sistema
network-mode-direct = Sin proxy
network-mode-manual = Manual
network-mode-tor = Tor
network-mode-pac = Automático (PAC)
network-system-web = Las solicitudes web usan el proxy del sistema: { $proxy }.
network-system-web-none = El sistema no tiene ningún proxy configurado para las solicitudes web.
network-system-mail = Los servidores de correo usan el proxy de ALL_PROXY: { $proxy }.
network-system-mail-none = A los servidores de correo se llega directamente: ALL_PROXY, el ajuste para todos los protocolos, no está definido (HTTP_PROXY y HTTPS_PROXY son solo para solicitudes web).
network-direct-explained = A todos los servidores se llega directamente, digan lo que digan los ajustes de proxy del sistema.
network-kind = Tipo
network-host = Servidor
network-host-placeholder = proxy.example.com
network-port = Puerto
network-user = Nombre de usuario
network-password = Contraseña
network-optional = Opcional
network-password-kept = Hay una contraseña guardada; deja esto vacío para conservarla.
network-password-forgotten = La contraseña guardada se olvidará al guardar.
network-forget-password = Olvidar la contraseña
network-keep-password = Conservar la contraseña
network-remote-dns = Resolver nombres a través del proxy
network-remote-dns-caption = El proxy busca la dirección de cada servidor, así que el DNS de este ordenador no sabe a qué servidores se conecta Picacho.
network-bypass = Conectar directamente a
network-bypass-caption = Servidores que no pasan por el proxy, separados por comas: nombres (un nombre también cubre sus subdominios), direcciones o rangos como 10.0.0.0/8, y <local> para nombres sin punto.
network-bypass-placeholder = intranet.example.com, 10.0.0.0/8, <local>
network-mail-too = Usar para servidores de correo
network-mail-too-caption = IMAP, POP3, SMTP y ManageSieve también se conectan a través del proxy, no solo las solicitudes web. Un proxy HTTP debe permitir CONNECT a los puertos de correo.
network-tor-explained = Tor debe estar ejecutándose en este ordenador. Todas las conexiones pasan por él, cada servidor por su propio circuito, y nada lo rodea: si Tor no se está ejecutando, no se conecta nada.
network-tor-host = Dirección de Tor
network-tor-port = Puerto SOCKS
network-tor-port-caption = 9050 para el servicio Tor, 9150 para Tor Browser.
network-tor-privacy = Con Tor, Picacho no resuelve nombres por sí mismo, así que no comprueba los registros DKIM, SPF y DMARC de los remitentes ni los registros DANE de los servidores.
network-pac-url = Dirección del archivo PAC
network-pac-url-caption = El archivo de configuración automática de proxy que usa tu red (a menudo wpad.dat), en una dirección http://, https:// o file://. Siempre se obtiene directamente.
network-pac-credentials = Para los proxies que nombra el archivo PAC y que preguntan quién se conecta:
network-pac-last-error = El archivo PAC falló la última vez: { $error }. Picacho se conecta directamente hasta que funcione.
network-test = Probar
network-testing = Probando…
network-save = Guardar
network-saving = Guardando…
network-saved = Ajustes de red guardados.

sync-proxy-kerberos-not-through-tor = El inicio de sesión con Kerberos no puede pasar por Tor: el Kerberos del sistema contacta él mismo con los servidores de tu dominio, lo que rodearía Tor. Elige otro ajuste en Ajustes → Red o inicia sesión de otra forma.
network-kerberos-tor = Las cuentas que inician sesión con Kerberos no se conectan a través de Tor: el Kerberos del sistema contactaría con los servidores de tu dominio rodeándolo.
network-kerberos-direct = El inicio de sesión con Kerberos consulta los servidores de tu dominio según esté configurado el Kerberos del sistema (krb5.conf o el dominio de Windows), no a través de este proxy; los servidores de correo sí pasan por él.
sync-proxy-pac-stopped-running = Se detuvo el archivo PAC: se ejecutó demasiado tiempo o usó demasiada memoria.
sync-proxy-pac-no-process = No se pudo iniciar un proceso para ejecutar el archivo PAC: { $error }

## Ajustes de red propios de una cuenta

network-applies-to = Ajustes para
network-applies-to-profile = Todas las cuentas (el perfil)
network-account-own = { $account } (ajustes propios)
network-account-explained = { $account } puede conectarse a su manera en lugar de la del perfil: a través de Tor o de un proxy propio, o directamente a sus servidores, mientras las demás cuentas mantienen los ajustes del perfil.
network-accounts-own = Cuentas con ajustes propios: { $accounts }.
network-mode-profile = Del perfil
network-account-follows = { $account } sigue los ajustes del perfil ({ $mode }).
network-account-everything = Todas las conexiones de esta cuenta van por aquí: a sus servidores de correo y sus solicitudes web.
network-proton-push-tor = Las notificaciones push de Proton Mail no llegan a través de Tor: llegan por la conexión propia de Firebase, que lo rodearía. Picacho busca correo nuevo en su lugar.
sync-proxy-proton-push-not-through-tor = Las notificaciones push de Proton Mail no pueden ir a través de Tor: llegan por la conexión propia de Firebase, que rodearía Tor. Picacho busca correo nuevo en su lugar.
sync-proxy-webview-cannot-follow = Proton quiere comprobar que eres tú, pero su comprobación no se puede mostrar con estos ajustes de red aquí: su ventana no puede usar un proxy que pida contraseña, ni ningún proxy en este sistema. Elige otro ajuste en Ajustes → Red para iniciar sesión y luego vuelve a elegir este.

network-set-by-organization = Tu organización establece cómo se conecta Picacho, así que estos ajustes no se pueden cambiar aquí.

network-organization-default = Tu organización sugiere estos ajustes; si guardas los tuyos, los reemplazan.

network-doh-explained = Busca los nombres de los servidores a través de un servicio cifrado, para que tu red no vea a qué servidores se conecta Picacho.

network-doh-service = Servicio

network-doh-off = Desactivado (DNS del sistema)

network-doh-custom = Personalizado

network-doh-address = Dirección

network-doh-address-caption = La dirección https del servicio, como https://dns.example/dns-query.

network-doh-tor = Con Tor activado, Tor busca los nombres en su lugar.

network-encrypted-dns = DNS cifrado

network-dns-protocol = Protocolo

network-dns-over-https = DNS sobre HTTPS

network-dns-over-tls = DNS sobre TLS

network-dot-address-caption = El nombre del servicio, con su puerto si no es 853, como dns.example o dns.example:853.

network-dns-over-quic = DNS sobre QUIC

network-doh-network = El de mi red

network-doh-network-caption = Cifrado si el servidor DNS de tu red lo ofrece; si no, se busca como con Desactivado.

network-dns-now-checking = Comprobando qué ofrece tu red…

network-dns-now-encrypted = Cifrado ahora, con { $protocol }, por el servidor DNS de tu red ({ $resolver }).

network-dns-now-not-offered = Sin cifrar ahora: el servidor DNS de tu red no ofrece ninguna conexión cifrada que Picacho pueda usar.

network-dns-now-unverified = Sin cifrar ahora: el servidor DNS de tu red lo ofrece, pero Picacho no pudo confirmar que el servidor sea suyo.

network-dns-now-local = Picacho no lo cifra ahora: responde un servidor DNS de este equipo y Picacho no puede saber si cifra.
