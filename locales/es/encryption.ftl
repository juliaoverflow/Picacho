encryption-never = Nunca

encryption-1-year = 1 año

encryption-years = { $n ->
        [one] { $n } año
       *[other] { $n } años
    }

encryption-good = Correcta

encryption-untrusted-no-trusted-authority-vouches-for = No es de confianza: ninguna autoridad de confianza avala el certificado

encryption-weak-a-key-in-its-chain-is-too-short = Débil: una clave de su cadena de certificados es demasiado corta para fiarse de ella

encryption-unverified-the-message-doesnt-include-the = Sin verificar: el mensaje no incluye el certificado

encryption-revoked-the-certificate-was-withdrawn = Revocado: el certificado se retiró

encryption-bad-the-signature-doesnt-match = Incorrecta: la firma no coincide

encryption-expired = caducó el { $date }

encryption-expires = caduca el { $date }

encryption-your-key = tu clave

encryption-public-key = clave pública

encryption-revoked = revocada

encryption-no-name = (sin nombre)

encryption-revoked-2 = Revocada

encryption-your-key-2 = Tu clave

encryption-found-automatically-checked-by-you = Encontrada automáticamente, comprobada por ti

encryption-found-automatically-not-checked-compare-the = Encontrada automáticamente, sin comprobar: compara la huella con su propietario

encryption-public-key-2 = Clave pública

encryption-remove-expiry = Quitar la caducidad

encryption-renew = Renovar…

encryption-show = Mostrar

encryption-fingerprint = Huella

encryption-check = Comprobar…

encryption-remove = Quitar

encryption-no-keys-yet = Aún no hay claves.

encryption-openpgp-keys = Claves OpenPGP

encryption-import-keys = Añadir claves

encryption-new-and-renewed-keys-expire = Las claves nuevas y renovadas caducan:

encryption-import-keys-2 = Importar claves…

encryption-create-a-key = Crear una clave

encryption-share-your-public-key = Comparte tu clave pública

encryption-save-public-keys = Guardar claves públicas…

encryption-publish-on-keys-openpgp-org = Publicar en keys.openpgp.org

encryption-export-for-wkd = Exportar para WKD…

encryption-publish-on-keyserver = Publicar en un servidor de claves…

encryption-ask-for-encrypted-replies = Pedir respuestas cifradas ({ $email })

encryption-find-keys = Buscar claves

encryption-looking = Buscando…

encryption-find-key = Buscar clave

encryption-import-certificates = Importar certificados

encryption-your-own-p12-pfx-with-the = .p12 o .pfx (con la frase de contraseña de arriba), .pem, .crt o .cer.

encryption-import-certificates-2 = Importar certificados…

encryption-signers = Firmantes

encryption-certificates-in-this-message = Certificados de este mensaje

encryption-this-message-carries-certificates = { $count ->
        [one] Este mensaje incluye { $count } certificado
       *[other] Este mensaje incluye { $count } certificados
    }

encryption-imported-they-let-you-write-to = Una vez importados, te permiten escribir cifrado a sus propietarios. Importarlos no avala nada: cualquiera puede enviar un certificado, y la firma de uno solo es de confianza cuando lo emitió una autoridad en la que confía tu sistema.

encryption-import-certificates-3 = Importar certificados

encryption-revocation-lists-crl = Listas de revocación (CRL)

encryption-lists-of-withdrawn-certificates-as-your = Certificados retirados con los que comprobar las firmas (.crl o .pem).

encryption-revocation-lists = Listas de revocación

encryption-revoked-3 = { $revoked } revocados

encryption-an-unnamed-issuer = Un emisor sin nombre

encryption-add-revocation-lists = Añadir listas de revocación…

encryption-save-revocation-certificate = Guardar certificado de revocación…

encryption-keep-it-somewhere-safe-away-from = Guárdalo en un lugar seguro, lejos de este dispositivo. Al importarlo, aquí o en cualquier aplicación, esta clave se revoca definitivamente: úsalo solo si pierdes la clave o alguien más puede tenerla.

encryption-autocrypt-setup-message = Mensaje de configuración de Autocrypt

encryption-your-encryption-key-from-another-mail = Tu clave de cifrado, de otra aplicación de correo

encryption-type-the-setup-code-that-app = Escribe el código de configuración que te mostró esa aplicación (36 dígitos) para usar aquí la misma clave.

encryption-import-key = Importar clave

encryption-import = Importar

encryption-isnt-an-armored-key-file = { $path } no es un archivo de clave con armadura ASCII.

encryption-imported-keys = { $n ->
        [one] Se importó { $n } clave
       *[other] Se importaron { $n } claves
    }

encryption-your-key-from-the-other-app = Tu clave de la otra aplicación está lista para usarse

encryption-add-an-account-first-the-key = Añade primero una cuenta: la clave es para su dirección.

encryption-your-new-key-is-ready-save = Tu nueva clave está lista. Guarda tu clave pública para compartirla.

encryption-renewed-share-your-public-key-again = Renovada. Vuelve a compartir tu clave pública para que los demás vean la nueva fecha.

encryption-the-fingerprints-match-the-key-is = Las huellas coinciden: la clave está comprobada

encryption-key-marked-as-checked = Clave marcada como comprobada

encryption-key-removed = Clave quitada

encryption-public-key-saved = Clave pública guardada

encryption-revocation-certificate-saved-keep-it-somewhere = Certificado de revocación guardado. Guárdalo en un lugar seguro.

encryption-found-the-key-on-keys-openpgp = Se encontró la clave en keys.openpgp.org

encryption-enter-an-email-address-or-a = Introduce una dirección de correo o la huella de una clave para buscarla.

encryption-no-key-was-found-for = No se encontró ninguna clave para { $email }.

encryption-found-the-key-for-on = Se encontró la clave de { $email } en { $label }

encryption-found-another-key-for-on = Se encontró otra clave de { $email } en { $label }. Sustituye a la que tenías.

encryption-imported-certificates = { $n ->
        [one] Se importó { $n } certificado
       *[other] Se importaron { $n } certificados
    }

encryption-without-an-email-address-an-authoritys = { $skipped ->
        [one] se omitió { $skipped } certificado sin dirección de correo (de una autoridad)
       *[other] se omitieron { $skipped } certificados sin dirección de correo (de una autoridad)
    }

encryption-imported-and-left-out = { $imported }; { $left_out }

encryption-add = Añadir

encryption-couldnt-be-added = No se pudo añadir { $path }.

encryption-added-revocation = { $n ->
        [one] Se añadió { $n } lista de revocación
       *[other] Se añadieron { $n } listas de revocación
    }

encryption-revocation-list-removed = Lista de revocación quitada

encryption-certificate-removed = Certificado quitado

encryption-fingerprint-of = Huella de { $who }

encryption-your-fingerprint = Tu huella

encryption-check-2 = Comprobar { $who }

encryption-read-it-out-to-people-who = Léela en voz alta a quienes te escriben cifrado, o deja que escaneen el código, para que sepan que la clave que tienen es tuya.

encryption-ask-them-for-their-fingerprint-in = Pídele su huella (en persona, por teléfono o en cualquier sitio que no sea este correo) y compárala. Si te la pega, pégala abajo.

encryption-fingerprint-2 = Huella { $fingerprint }

encryption-qr-code-of-this-keys-fingerprint = Código QR de la huella de esta clave

encryption-compare = Comparar

encryption-they-match-compared-in-person = Coinciden (comparadas en persona)

encryption-no-certificates-yet = Aún no hay certificados.

encryption-expires-2 = { $who }, { $own ->
        [yes] tu certificado
       *[no] certificado
    }, caduca el { $expires }

encryption-issued-by-expires = { $kind } · emitido por { $issuer } · caduca el { $expires }

encryption-s-mime-certificates = Certificados S/MIME

encryption-standard-v4 = Estándar (v4)

encryption-modern-v6 = Moderna (v6)

encryption-post-quantum-keys-are-readable-by = Pocas aplicaciones de correo pueden leer aún las claves poscuánticas.

encryption-post-quantum = Poscuántica

encryption-cant-encrypt-to-it = No se puede cifrar para ella: { $algorithm }

encryption-key-type = Tipo de clave:

encryption-modern-keys-arent-yet-readable-by = Muchas aplicaciones de correo aún no pueden leer las claves modernas.

encryption-out-of-date-since-add-a = desactualizada desde { $d }: añade una más reciente

encryption-next-update = próxima actualización { $d }

encryption-your-certificate-2 = Tu certificado

encryption-certificate = Certificado

encryption-an-unnamed-issuer-2 = un emisor sin nombre

encryption-you-already-have-a-key-for = Ya tienes una clave para { $email }.

encryption-no-key-with-that-fingerprint-was = No se encontró ninguna clave con esa huella.

encryption-the-key-found-couldnt-be-read = No se pudo leer la clave encontrada.

encryption-you-already-have-a-key-for-2 = Ya tienes una clave para { $email } que importaste tú.

encryption-found-key-isnt-the-checked-one = La clave encontrada para { $email } no es la que tienes, que está comprobada. Si la suya cambió, elimina antes la anterior.

encryption-found-key-is-no-use = No se puede cifrar para la clave encontrada de { $email }, así que se queda la que tienes.

encryption-found-key-is-gnupgs = Pocas aplicaciones aparte de GnuPG leen la clave encontrada de { $email }, así que se queda la que tienes.

encryption-from-autocrypt = De Autocrypt

encryption-reset-autocrypt = Restablecer Autocrypt

encryption-reset-autocrypt-for = Restablecer Autocrypt para alguien

encryption-reset-autocrypt-caption = Olvida lo que las cabeceras Autocrypt de su correo le dijeron a Picacho: si prefiere correo cifrado y una clave que solo dio Autocrypt. Las claves que importaste, que se encontraron en su dominio o en un servidor de claves, o que comprobaste, se conservan. Su próximo mensaje empieza de cero.

encryption-enter-an-email-address-to-reset = Introduce la dirección de correo cuyo estado de Autocrypt quieres restablecer.

encryption-autocrypt-reset = Autocrypt restablecido para { $email }

encryption-autocrypt-nothing-to-reset = Autocrypt no había aprendido nada de { $email }
