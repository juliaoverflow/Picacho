manage-translate-not-agreed = Picacho no enviará correo a { $service } hasta que lo permitas.

manage-translate-unavailable = Nada en este dispositivo traduce entre estos idiomas.

manage-translate-incomplete = { $service } no tradujo el mensaje completo.

manage-translate-couldnt-reach = No se pudo conectar con { $service }.

manage-translate-key-refused = { $service } rechazó su clave de API.

manage-translate-key-needed = { $service } pide una clave de API: define { $variable } en Ajustes → Desarrollo.

manage-translate-quota = La clave de API de { $service } ha agotado su cuota por ahora.

manage-translate-busy = { $service } está recibiendo demasiadas solicitudes ahora mismo. Inténtalo más tarde.

manage-translate-answered = { $service } respondió con el error { $status }.

manage-translate-answered-with = { $service } respondió con el error { $status }: { $message }

manage-translate-system-failed = { $service } no pudo traducir el mensaje.

manage-translate-model-wont-load = El modelo de traducción { $model } no se carga. Elimínalo y vuelve a descargarlo.

translate-this-message-is-in = Idioma de este mensaje: { $language }.

translate-translate = Traducir

translate-always-translate = Traducir siempre: { $language }

translate-never-translate = No traducir nunca: { $language }

translate-translating-from = Traduciendo ({ $language })…

translate-allow = Permitir { $service }

translate-download-instead = Descargar un modelo en su lugar ({ $size })

translate-sends-to = Para traducir este mensaje ({ $language }) se envía a { $service } ({ $host }).

translate-needs-download = Para traducir desde este idioma ({ $language }) en este dispositivo hace falta su modelo de Envoy Translate (descarga de { $size }).

translate-download = Descargar

translate-downloading = Descargando el modelo de traducción ({ $language })… { $percent } %

translate-original-in = Se muestra el original ({ $language }).

translate-translated-from = Traducido por { $service }. Idioma original: { $language }.

translate-show-translation = Mostrar traducción

translate-show-original = Mostrar original

translate-couldnt = No se pudo traducir este mensaje ({ $language }): { $error }

translate-try-again = Reintentar

translate-nothing-translates = Este mensaje está en un idioma ({ $language }) que nada en este dispositivo traduce todavía.

translate-nothing-translates-keys = Este mensaje está en un idioma ({ $language }) para el que Picacho aún no tiene modelo de traducción, y no hay ningún servicio de traducción configurado: define { $variables } en Ajustes → Desarrollo (o en el entorno de Picacho) para usar uno.

translate-translation = Traducción

translate-translate-mail = Traducir el correo

translate-translate-mail-caption = Ofrece traducir los mensajes escritos en idiomas que no lees. Al desactivarlo se eliminan los modelos de traducción que descargó Picacho.

translate-into = Idioma de destino

translate-into-system = Idioma del sistema

translate-target-system = Idioma del sistema ({ $language })

translate-always-title = Traducir siempre

translate-always-caption = Los mensajes en estos idiomas se traducen nada más abrirse.

translate-never-title = No ofrecer traducción

translate-never-caption = Idiomas que lees además del de destino ({ $language }).

translate-add = Añadir

translate-services = Quién traduce

translate-services-caption = Se prueban en este orden: el primero que conoce el idioma del mensaje lo traduce. El correo cifrado nunca se envía a ningún sitio.

translate-pill-on-device = En este dispositivo

translate-pill-sends = Envía el correo a { $host }

translate-asks-first = Pregunta antes

translate-stop-allowing = Dejar de permitir

translate-services-need-keys = Define { $variables } en Ajustes → Desarrollo (o en el entorno de Picacho) para traducir con más servicios.

translate-models = Envoy Translate

translate-own-models = Usarlos primero

translate-own-models-caption = Traduce en este dispositivo con Envoy Translate antes que con la traducción del sistema y los servicios.

translate-models-caption = Cada idioma descargado se traduce al idioma de destino ({ $language }), unos 80 MB.

translate-download-language = Descargar un idioma

translate-language-size = { $language } · { $size }

translate-none-downloaded = Aún no se ha descargado ningún idioma.

translate-no-models-into = Envoy Translate aún no traduce a este idioma: { $language }.

translate-no-models-here = Esta versión de Picacho aún no tiene modelos de Envoy Translate que descargar.

translate-model-downloading = Descargando… { $percent } %

translate-delete = Eliminar

translate-models-credit = Los modelos de traducción propios de Picacho, en este dispositivo. Creados a partir de los modelos OPUS-MT de Helsinki-NLP (Apache-2.0) y del proyecto HPLT (CC-BY-4.0), convertidos a 8 bits por Picacho.

translate-local-ai-link = Ajustes de IA local

translate-mb = { $mb } MB

translate-local-ai-off = Desactivado. Envoy Translate, los modelos de traducción propios de Picacho, traduce el correo en este dispositivo, descargado por idioma.

translate-local-ai-none = No se ha descargado ningún idioma de Envoy Translate.

translate-local-ai-downloaded = { $count ->
    [one] 1 idioma descargado, { $size } MB
   *[other] { $count } idiomas descargados, { $size } MB
}

translate-open-settings = Ajustes de traducción
