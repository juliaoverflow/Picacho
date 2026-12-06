local-ai-hide-code = Ocultar código

local-ai-show-code = Mostrar código

local-ai-copy-code = Copiar código

local-ai-this-messages-sign-in-code-is = Se muestra el código de inicio de sesión de este mensaje.

local-ai-this-messages-sign-in-code-is-2 = El código de inicio de sesión de este mensaje está oculto.

local-ai-code-copied = Código copiado

local-ai-code-copied-cleared-after = { $minutes ->
        [one] Código copiado. Se borrará del portapapeles dentro de { $minutes } minuto.
       *[other] Código copiado. Se borrará del portapapeles dentro de { $minutes } minutos.
    }

local-ai-code-not-copied = Esto no parece un código de inicio de sesión, así que no se copió. Muestra el código para copiarlo tú.

local-ai-the-code-model-isnt-ready = El modelo de códigos de inicio de sesión aún no está listo, así que no se puede extraer el código. Muestra el código para copiarlo tú.

local-ai-picacho-forgot-which-replies-you-chose = Picacho olvidó qué respuestas elegiste y cuáles descartaste

local-ai-deleted-the = Se eliminó: { $to_lowercase }

local-ai-try-again = Reintentar

local-ai-local-ai = IA local

local-ai-turning-this-off-deletes-every-model = Al desactivar esto se eliminan todos los modelos que descargó.

local-ai-features = Funciones

local-ai-hide-sign-in-codes = Ocultar códigos de inicio de sesión

local-ai-find-two-factor-verification-and-sign = Muestra los códigos de inicio de sesión como { $b }{ $b }{ $b }{ $b }{ $b }{ $b } en asuntos y notificaciones. Descarga de { $size }.

local-ai-understand-typed-dates = Entender fechas escritas

local-ai-type-when-to-snooze-a-message = Pospón o envía más tarde con palabras como «mañana a las 6». Descarga de { $size }.

local-ai-find-tracking-numbers = Encontrar números de seguimiento

local-ai-confirm-the-tracking-numbers-found-in = Detecta los números de seguimiento con más fiabilidad. Descarga de { $size }.

local-ai-suggest-replies = Sugerir respuestas

local-ai-offer-a-few-short-replies-under = Ofrece respuestas cortas bajo el correo recibido. Descarga de { $size }.

local-ai-picacho-remembers-which-suggested-replies-you = Picacho recuerda las respuestas sugeridas que eliges.

local-ai-picacho-remembers-which-suggested-replies-you-2 = Picacho recuerda las respuestas sugeridas que eliges y { $hidden } que descartaste.

local-ai-forget = Olvidar

local-ai-models = Modelos

local-ai-on-this-computer = { $size } en este dispositivo.

local-ai-installing = Instalando…

local-ai-downloading-of = Descargando… { $percent } % de { $size }

local-ai-installed = Instalado · { $size }

local-ai-not-installed-download = No instalado · descarga de { $size }

local-ai-used-by = { $detail } · Lo usa: { $features }

local-ai-delete-model = @Eliminar modelo

local-ai-delete-the = ¿Eliminar { $model } ({ $size })?

local-ai-deleting-it-turns-off-these-features = { $count ->
        [one] Al eliminarlo se desactiva esta función:
       *[other] Al eliminarlo se desactivan estas funciones:
    }

local-ai-turning-the-feature-on-again-downloads = Al volver a activar la función se descarga de nuevo el modelo.

local-ai-cancel = Cancelar

local-ai-delete = Eliminar

local-ai-delete-model-2 = Eliminar modelo

local-ai-mb = { $mb } MB

local-ai-sort-the-inbox = Clasificar la bandeja de entrada

local-ai-sort-the-inbox-caption = Un modelo de { $size } lee el remitente, el asunto y la vista previa de cada mensaje para elegir su categoría cuando las reglas no están seguras, y aprende del correo que mueves

local-ai-semantic-search = Buscar por significado

local-ai-semantic-search-caption = Un modelo de { $size } encuentra correo sobre lo que buscas, y no solo correo con esas palabras: «confirmación de vuelo del otoño pasado» encuentra la reserva de la aerolínea de octubre. El asunto y el texto de cada mensaje se leen una sola vez, en segundo plano

local-ai-semantic-ready = { $count ->
        [one] Se puede encontrar por significado { $shown } mensaje.
       *[other] Se pueden encontrar por significado los { $shown } mensajes.
    }

local-ai-semantic-indexing = { $count ->
        [one] Leyendo mensajes para la búsqueda por significado: { $done } de { $shown }…
       *[other] Leyendo mensajes para la búsqueda por significado: { $done } de { $shown }…
    }

local-ai-picacho-learned-from-messages-you-moved = { $count ->
        [one] Picacho aprendió de { $count } mensaje que moviste a otra categoría.
       *[other] Picacho aprendió de { $count } mensajes que moviste a otra categoría.
    }

local-ai-picacho-forgot-how-you-sorted = Picacho olvidó lo que aprendió del correo que moviste.

local-ai-translation = Traducción

local-ai-ocr-text-in-pictures = Texto en imágenes

local-ai-ocr-read-text-in-pictures = Leer el texto de imágenes y escaneos

local-ai-ocr-read-text-in-pictures-caption = Los adjuntos que son imágenes, y los PDF que son escaneos, los lee Tesseract en este ordenador para que la búsqueda encuentre sus palabras. No se descarga nada y nada sale del ordenador; el correo que ya está aquí se lee en segundo plano.

local-ai-ocr-looking = Buscando Tesseract…

local-ai-ocr-found = Tesseract { $version }, leyendo { $languages }.

local-ai-ocr-not-found = Tesseract no está instalado. Instálalo con tu gestor de paquetes (tesseract-ocr), Homebrew (brew install tesseract) o su instalador para Windows y reinicia Picacho, o indica el programa en { $variable }.

local-ai-writing-help = Ayuda para escribir

local-ai-writing-help-me-write = Ayúdame a escribir

local-ai-writing-help-me-write-caption = En el editor, sugiere respuestas, convierte notas en un mensaje completo, cambia el tono de un borrador y lo revisa. Se ejecuta en este dispositivo: nada de lo que escribes se envía ni se guarda. Nada se ejecuta hasta que lo pides.

local-ai-writing-who = Quién ayuda

local-ai-writing-checking = Comprobando qué hay en este dispositivo…

local-ai-writing-ready = { $service } ayuda a escribir en { $language }.

local-ai-writing-plan-download = Descarga { $model } abajo para recibir ayuda para escribir en { $language }.

local-ai-writing-unavailable = Nada en este dispositivo ayuda a escribir en { $language }.

local-ai-writing-replies-on-open = Sugerir respuestas al empezar una

local-ai-writing-replies-on-open-caption = Cuando respondes a un mensaje y aún no has escrito nada, sugiere unas cuantas respuestas breves. Cada sugerencia ejecuta el modelo en este dispositivo.
