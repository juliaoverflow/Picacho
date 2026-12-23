compose-rules-method-any = OpenPGP o S/MIME

compose-rules-applies-internal = Dentro de la organización

compose-rules-applies-external = Fuera de la organización

compose-rules-applies-everyone = Todos

compose-rules-and-more = { $names } y { $more } más

compose-rules-no-own-openpgp-key = no tienes una clave OpenPGP propia (Ajustes → Cifrado)

compose-rules-key-missing = { $address } no tiene una clave OpenPGP aquí

compose-rules-key-expired-on = la clave OpenPGP de { $address } caducó el { $date }

compose-rules-key-expired = la clave OpenPGP de { $address } caducó

compose-rules-key-revoked = la clave OpenPGP de { $address } fue revocada

compose-rules-key-unsupported = la clave OpenPGP de { $address } usa un cifrado que Picacho no admite

compose-rules-key-not-for-encryption = no se puede cifrar para la clave OpenPGP de { $address }

compose-rules-certificate-missing = { $address } no tiene un certificado S/MIME aquí

compose-rules-certificate-expired-on = el certificado S/MIME de { $address } caducó el { $date }

compose-rules-certificate-expired = el certificado S/MIME de { $address } caducó

compose-rules-certificate-revoked = el certificado S/MIME de { $address } fue revocado

compose-rules-key-expires-before-sending = La clave OpenPGP de { $address } caduca el { $date }, antes de que se envíe este mensaje: no se enviará a menos que la clave se renueve antes.

compose-rules-certificate-expires-before-sending = El certificado S/MIME de { $address } caduca el { $date }, antes de que se envíe este mensaje: no se enviará a menos que el certificado se renueve antes.

compose-rules-blocked = No se envió: la regla «{ $rule }» exige cifrado para { $who }, pero { $reasons }. No se envió nada sin cifrar.

compose-rules-blocked-conflict = La regla «{ $openpgp_rule }» exige OpenPGP para { $openpgp_address } y la regla «{ $smime_rule }» exige S/MIME para { $smime_address }: un mismo mensaje no puede ser ambas cosas. Envíales mensajes separados.

composer-rules-encryption-required = El cifrado sigue activado: la regla «{ $rule }» lo exige para { $who }.

composer-rules-kind-required = La regla «{ $rule }» exige cifrado { $kind }.

composer-rules-plain-doubt = La regla «{ $rule }» pide texto sin formato para estos destinatarios, pero el mensaje tiene formato.

composer-rules-looking-up-keys = Buscando las claves OpenPGP de los destinatarios…

composer-rules-cant-encrypt = La regla «{ $rule }» exige cifrado para { $who }, pero { $reasons }. No se puede enviar hasta entonces.

composer-rules-encrypted = Cifrado con { $kind }, como exige la regla «{ $rule }» para { $who }.

composer-rules-encrypted-preferred = Cifrado, como prefiere la regla «{ $rule }».

composer-rules-prefers-encryption = La regla «{ $rule }» prefiere el cifrado, pero no todos los destinatarios tienen aquí una clave o un certificado.

composer-rules-formatted = Con formato (regla «{ $rule }»)

composer-rules-plain = Texto sin formato (regla «{ $rule }»)

composer-rules-signature = Firma de la regla «{ $rule }»

composer-rules-no-signature = Sin firma (regla «{ $rule }»)

recipient-rules-title = Reglas por destinatario

recipient-rules-explained = Elige el formato, la firma o el cifrado para personas, dominios o remitentes concretos. Para cada destinatario decide la primera regla que diga algo; un mensaje a varios las sigue todas: texto sin formato si alguna regla lo pide, cifrado si alguna lo exige.

recipient-rules-add = Añadir regla

recipient-rules-new-rule = Nueva regla

recipient-rules-edit-rule = Editar regla

recipient-rules-name-placeholder = Nombre (opcional), p. ej., Listas del kernel

recipient-rules-patterns-placeholder = Direcciones y dominios, p. ej., lists.kernel.org, legal@example.com

recipient-rules-patterns-caption = Un dominio incluye también sus subdominios. Sepáralos con comas o espacios.

recipient-rules-organization-caption = Dentro significa en los dominios de la organización (Envío, arriba), o en el dominio de tu dirección si no hay ninguno.

recipient-rules-everyone-caption = Con un remitente elegido abajo, esto da a ese buzón sus propios valores predeterminados.

recipient-rules-applies-to = Se aplica a

recipient-rules-applies-listed = Estas direcciones y dominios

recipient-rules-from = De

recipient-rules-every-sender = Todos los buzones

recipient-rules-removed-account = Una cuenta eliminada

recipient-rules-as-usual = Como siempre

recipient-rules-format-plain = Texto sin formato

recipient-rules-format-formatted = Con formato

recipient-rules-signature-none = Sin firma

recipient-rules-signature-own = Esta firma

recipient-rules-signature-placeholder = La firma, en Markdown o HTML

recipient-rules-encryption = Cifrado

recipient-rules-encryption-prefer = Cuando sea posible

recipient-rules-encryption-require = Siempre

recipient-rules-encryption-prefer-caption = Se cifra siempre que estén aquí la clave o el certificado de cada destinatario; si no, se envía como siempre.

recipient-rules-encryption-require-caption = Nunca se envía sin cifrar: mientras falte la clave de un destinatario, o esté caducada o revocada, el mensaje no se puede enviar.

recipient-rules-method = Tipo

recipient-rules-cancel = Cancelar

recipient-rules-save = Guardar regla

recipient-rules-saved = Se guardó la regla «{ $name }»

recipient-rules-edit = @Editar regla

recipient-rules-remove = @Quitar regla

recipient-rules-move-up = @Subir

recipient-rules-move-down = @Bajar

recipient-rules-turned-on = Regla activada

recipient-rules-too-many = Puede haber como máximo { $most } reglas

recipient-rules-not-addresses = Esto no son direcciones ni dominios: { $words }

recipient-rules-needs-recipients = Añade al menos una dirección o un dominio

recipient-rules-needs-signature = Escribe la firma que da esta regla

recipient-rules-does-nothing = Elige un formato, una firma o un cifrado para esta regla

recipient-rules-effect-prefers = Cifrado con { $kind } cuando sea posible

recipient-rules-effect-requires = Siempre cifrado con { $kind }

recipient-rules-effect-from = De { $sender }

compose-rules-revocation-unchecked = no se pudo comprobar el certificado S/MIME de { $address } con la lista de revocación de su emisor ({ $why })

composer-rules-revocation-checked-when-sent = El certificado S/MIME de { $address } se comprueba con la lista de revocación de su emisor al enviar el mensaje: no se enviará si no se puede comprobar.

composer-rules-revocation-unknown = Aún no hay aquí ninguna lista de revocación que cubra el certificado S/MIME de { $address } ({ $why }): la lista de su emisor se descarga al enviar el mensaje.

recipient-rules-check-revocation = Solo si se puede comprobar la revocación

recipient-rules-check-revocation-caption = Con S/MIME: se envía solo cuando se sabe, por la lista de revocación vigente de su emisor, que el certificado de cada destinatario no está revocado.

recipient-rules-effect-revocation = Revocación comprobada
