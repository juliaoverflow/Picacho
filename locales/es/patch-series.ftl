patch-series-title = Enviar parches

patch-series-palette = Enviar parches…

patch-series-palette-keywords = git send-email format-patch parche serie carta de presentación

patch-series-explained = Cada parche va en un mensaje propio, numerado y en hilo bajo el primero, como los envía git send-email.

patch-series-choose-files = Elegir archivos de parche…

patch-series-choose-repository = Elegir repositorio…

patch-series-choose-repository-first = Elige primero un repositorio.

patch-series-range = Commits

patch-series-range-placeholder = origin/main.. o -3

patch-series-load = Cargar

patch-series-reading = Leyendo parches…

patch-series-from = De { $address }

patch-series-to = Para

patch-series-to-placeholder = Direcciones, separadas por comas

patch-series-cc = Cc

patch-series-cc-placeholder = Direcciones, separadas por comas

patch-series-answer = En respuesta a «{ $subject }»

patch-series-answer-caption = Pone la serie en el hilo de este mensaje, como la carta de presentación de la versión anterior.

patch-series-prefix = Prefijo

patch-series-version = Versión

patch-series-cover = Carta de presentación

patch-series-cover-caption = Se envía primero y presenta la serie.

patch-series-cover-subject = Asunto de la carta de presentación

patch-series-cover-placeholder = Qué hace la serie y por qué

patch-series-count =
    { $count ->
        [one] { $count } parche
       *[other] { $count } parches
    }

patch-series-send =
    { $count ->
        [one] Enviar
       *[other] Enviar { $count } mensajes
    }

patch-series-sending = Enviando…

patch-series-sent =
    { $count ->
        [one] Parche enviado.
       *[other] { $count } mensajes enviados.
    }

patch-series-stopped =
    { $sent ->
        [0] No se envió nada: { $error }
       *[other] Se detuvo tras { $sent } de { $count }: { $error }
    }

patch-series-no-account = Añade una cuenta desde la que enviar parches.

patch-series-nothing-to-send = Elige primero los parches que enviar.

patch-series-add-recipient = Añade al menos una dirección en Para.

patch-series-version-invalid = La versión debe ser un número desde 1.

patch-series-cover-needs-subject = Ponle un asunto a la carta de presentación.

patch-series-not-a-patch = No son parches de git format-patch.

patch-series-file-not-a-patch = { $name } no es un parche de git format-patch.

patch-series-not-utf8 = Los parches no son texto UTF-8.

patch-series-file-not-utf8 = { $name } no es texto UTF-8.

patch-series-cant-read = No se puede leer { $name }.

patch-series-too-large = Los parches son demasiado grandes para enviarlos.

patch-series-too-many = Una serie puede tener como máximo { $most } parches.

patch-series-range-invalid = Escribe los commits como los acepta Git, como origin/main.. o -3.

patch-series-range-empty = No hay commits en ese rango.

patch-series-not-a-repository = No se puede abrir esa carpeta.

patch-series-no-git = Git no está instalado o Picacho no lo encuentra.

patch-series-git-failed = No se pudo ejecutar Git.

patch-series-git-too-long = Git tardó demasiado y se detuvo.

patch-series-git-said = Git no pudo escribir los parches: { $error }

patch-series-sending-soon =
    { $count ->
        [one] Enviando el parche…
       *[other] Enviando { $count } mensajes…
    }

patch-series-canceled = Parches no enviados.

patch-series-send-rest =
    { $count ->
        [one] Enviar el último
       *[other] Enviar los otros { $count }
    }

patch-series-partly-sent = Se enviaron { $sent } de { $count }. Enviar sigue con el resto tal como se crearon, en el mismo hilo.

patch-series-sign = Firmar cada parche

patch-series-sign-caption = Firmado con tu clave OpenPGP o certificado S/MIME, en un adjunto que git am pasa por alto.
