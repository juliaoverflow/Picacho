security-keys-no-reader = No hay ningún lector de tarjetas inteligentes ni llave de seguridad conectados.

security-keys-no-pcsc-service = El servicio de tarjetas inteligentes no se está ejecutando (pcscd en Linux).

security-keys-no-card-in-reader = No hay ninguna tarjeta en el lector.

security-keys-pcsc-error = El servicio de tarjetas inteligentes respondió { $code }.

security-keys-no-pcsc-library = El servicio de tarjetas inteligentes no está instalado ({ $error }). En Linux, instala pcsc-lite e inicia pcscd; en un Flatpak, Picacho necesita acceso a él.

security-keys-not-on-this-device = Las llaves de seguridad por USB no están disponibles en este dispositivo.

security-keys-no-pinpad = No se admiten lectores con su propio teclado para el PIN.

security-keys-insert-the-card = Conecta la llave de seguridad { $ident }.

security-keys-insert-the-token = Conecta la llave de seguridad o inserta la tarjeta inteligente.

security-keys-enter-the-pin = Introduce el PIN de la llave de seguridad.

security-keys-wrong-pin = { $tries ->
        [0] El PIN es incorrecto y la llave lo ha bloqueado. Desbloquéalo con su PUK o su PIN de administración.
        [one] El PIN es incorrecto. Queda un intento antes de que la llave lo bloquee.
       *[other] El PIN es incorrecto. Quedan { $tries } intentos antes de que la llave lo bloquee.
    }

security-keys-the-card-refused-the-pin = La llave de seguridad rechazó el PIN. Vuelve a desbloquearla.

security-keys-the-token-refused-the-pin = El PIN es incorrecto. Cada intento fallido cuenta para bloquearlo.

security-keys-the-pin-is-blocked = El PIN está bloqueado. Desbloquéalo con las herramientas propias de la llave.

security-keys-unlock-to-use = Desbloquea la llave de seguridad { $name } para usarla.

security-keys-the-card-doesnt-sign = Esta llave de seguridad no tiene clave de firma.

security-keys-the-card-holds-another-key = La llave de seguridad contiene otra clave distinta de la añadida. Quítala y vuelve a añadirla.

security-keys-the-certificate-isnt-the-cards = Ese certificado no corresponde a las claves de esta llave de seguridad.

security-keys-no-module-there = No hay ningún módulo PKCS#11 en { $path }.

security-keys-module-wont-load = No se pudo cargar el módulo PKCS#11: { $error }

security-keys-no-identity-on-the-token = La llave de seguridad no contiene ningún certificado S/MIME para una dirección de correo con su clave privada.

security-keys-the-key-isnt-on-the-token = La clave privada ya no está en la llave de seguridad.

security-keys-paste-the-certificate = Picacho no encontró el certificado de esta clave (su clave pública) aquí, en la URL de la clave ni en keys.openpgp.org. Impórtalo con Importar claves (exportado desde GnuPG o la aplicación de tu llave) y vuelve a añadir la llave de seguridad.

security-keys-no-longer-added = Esa llave de seguridad ya no está añadida.

security-keys-title = Llaves de seguridad

security-keys-none-yet = Aún no hay llaves de seguridad. Tus claves en una YubiKey, Nitrokey o tarjeta inteligente firman y descifran allí, y nunca salen de ella.

security-keys-pin = PIN

security-keys-pin-caption = El PIN de la llave de seguridad, para desbloquearla o añadirla. Solo se guarda en memoria, hasta que pasan 30 minutos sin usarlo o Picacho se bloquea; los PIN incorrectos cuentan para bloquear la llave.

security-keys-pin-placeholder = PIN

security-keys-openpgp-cards = Tarjetas OpenPGP

security-keys-openpgp-cards-caption = YubiKey, Nitrokey, Gnuk y otras tarjetas OpenPGP, a través del servicio de tarjetas inteligentes. El certificado de tu clave se busca aquí, en la URL de la tarjeta o en keys.openpgp.org.

security-keys-find-cards = Buscar llaves de seguridad

security-keys-looking = Buscando…

security-keys-no-new-cards = No hay conectada ninguna tarjeta OpenPGP que no se haya añadido ya.

security-keys-card-facts = { $ident } · { $tries ->
        [one] Queda 1 intento de PIN
       *[other] Quedan { $tries } intentos de PIN
    }

security-keys-add = Añadir

security-keys-added = Se añadió { $name }

security-keys-pkcs11 = Tokens PKCS#11 (S/MIME)

security-keys-pkcs11-caption = Un módulo PKCS#11, como el de OpenSC o el ykcs11 de Yubico, accede a los certificados S/MIME de una tarjeta inteligente o del PIV de una YubiKey.

security-keys-pkcs11-found = Un módulo PKCS#11, como el de OpenSC o el ykcs11 de Yubico, accede a los certificados S/MIME de una tarjeta inteligente o del PIV de una YubiKey. Encontrados aquí: { $modules }

security-keys-module-placeholder = Ruta del módulo PKCS#11

security-keys-add-from-token = Añadir certificados

security-keys-certificates-added = { $count ->
        [one] Se añadió 1 certificado
       *[other] Se añadieron { $count } certificados
    }

security-keys-kind-openpgp = Tarjeta OpenPGP

security-keys-kind-smime = Token S/MIME

security-keys-locked = Bloqueada

security-keys-unlocked = Desbloqueada

security-keys-unlock = Desbloquear

security-keys-unlock-named = Desbloquear { $name }

security-keys-lock = Bloquear

security-keys-remove = Quitar

security-keys-message-needs-key = Este mensaje está cifrado para tu llave de seguridad. Introduce su PIN para leerlo.

security-keys-on-key = En { $name }

security-keys-piv-pin-length = Un PIN de PIV tiene de 6 a 8 caracteres. No se envió, así que no se gastó ningún intento.

security-keys-piv-card-refused = La tarjeta PIV rechazó la operación ({ $code }).

security-keys-piv-unsupported-key = La clave de la tarjeta PIV es de un tipo que S/MIME no puede usar aquí (RSA de 1024 a 4096 bits, o EC P-256 o P-384).

security-keys-piv-yubikey = YubiKey { $serial }

security-keys-piv-card = Tarjeta PIV { $serial }

security-keys-already-added = Los certificados de las llaves de seguridad conectadas ya están añadidos. Para añadir otra llave, conéctala.

security-keys-no-answer = La llave de seguridad dejó de responder.

security-keys-connection-lost = Se perdió la conexión con la llave de seguridad. Vuelve a conectarla.

security-keys-reader-error = El lector de tarjetas informó de un error ({ $code }).

security-keys-reader-unsupported = Este lector de tarjetas no es compatible. Las llaves de seguridad como YubiKey o Nitrokey sí lo son.

security-keys-busy = La llave de seguridad está ocupada. Inténtalo de nuevo.

security-keys-cancelled = Cancelado.

security-keys-hold-to-device = Acerca tu llave de seguridad a la parte superior del iPhone.

security-keys-none-found = No se encontró ninguna llave de seguridad. Acércala al teléfono o conéctala, y vuelve a intentarlo.

security-keys-none-found-nfc-off = No se encontró ninguna llave de seguridad. Conéctala, o activa NFC y acércala al teléfono.

security-keys-waiting-hold = Apoya la llave de seguridad en la parte trasera del teléfono, o conéctala.

security-keys-waiting-plug-in = Conecta tu llave de seguridad.

security-keys-cancel = Cancelar

security-keys-openpgp-cards-caption-phone = YubiKey, Nitrokey y otras tarjetas OpenPGP, conectadas o acercadas al teléfono. El certificado de tu clave se busca aquí, en la URL de la tarjeta o en keys.openpgp.org.

security-keys-piv = Certificados S/MIME (PIV)

security-keys-piv-caption-phone = Certificados S/MIME en el PIV de una YubiKey u otra tarjeta PIV, conectada o acercada al teléfono.

security-keys-read-with-key = Leer con la llave de seguridad

security-keys-message-needs-tap = Este mensaje está cifrado para tu llave de seguridad. Conéctala o acércala al teléfono para leerlo.
