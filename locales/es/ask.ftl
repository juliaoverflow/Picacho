# Pregunta a tu bandeja (traducido de locales/en/ask.ftl; allí están los comentarios de cada mensaje).

ask-turn-on-first = Activa primero Pregunta a tu bandeja en Ajustes → IA local.

ask-type-a-question = Escribe una pregunta.

ask-no-model = Aún no hay ningún modelo que pueda responder aquí. Configura un servidor de modelos o descarga Qwen3 en Resúmenes.

ask-empty-answer = { $model } no dio ninguna respuesta.

ask-server-bad-address = Esa no es la dirección de un servidor. Usa http:// o https:// con un host, como http://127.0.0.1:11434.

ask-server-off = Tu organización no permite enviar correo a servidores de modelos.

ask-server-internet = Ese servidor está en internet. Solo se pueden usar servidores en este dispositivo o en tu propia red.

ask-server-not-this-computer = Aquí solo se puede usar un servidor de modelos en este dispositivo.

ask-server-unresolved = No se encontró el nombre de ese servidor.

ask-server-unreachable = No se pudo conectar con el servidor de modelos.

ask-server-answered = El servidor de modelos respondió { $status }.

ask-server-unreadable = No se pudo leer la respuesta del servidor de modelos.

ask-server-choose-a-model = Elige un modelo.

ask-server-bad-key = Esa clave no se puede usar.

ask-server-kind-other = Otro servidor

ask-policy-sets-no-model-servers = El correo nunca se envía a servidores de modelos.

ask-policy-sets-model-servers-here = Solo se pueden usar servidores de modelos en este dispositivo.

ask-policy-invalid-model-servers = El ajuste { $key } de la directiva no es válido, así que no se envía nada a servidores de modelos.

ask-inbox-ask-your-inbox = Pregunta a tu bandeja

ask-inbox-palette-keywords = pregunta respuesta IA buscar correo

ask-inbox-placeholder = Pregunta sobre tu correo, como «¿Cuándo se renueva el seguro del coche?»

ask-inbox-ask = Preguntar

ask-inbox-stop = Detener

ask-inbox-caption = Las respuestas salen del correo, los adjuntos, los eventos y las notas de este dispositivo, con un enlace a la fuente de cada dato.

ask-inbox-searching = Buscando en tu correo…

ask-inbox-writing = { $model } está escribiendo la respuesta…

ask-inbox-writing-plain = Escribiendo la respuesta…

ask-inbox-nothing-found = No hay nada en este dispositivo que coincida. Prueba con otras palabras.

ask-inbox-uncited = Esta respuesta no cita nada. Compruébala antes de fiarte.

ask-inbox-sources = Fuentes

ask-inbox-page = página { $page }

ask-inbox-answered-by = { $count ->
    [one] Respondido por { $model } a partir de 1 elemento de este dispositivo.
   *[other] Respondido por { $model } a partir de { $count } elementos de este dispositivo.
}

ask-inbox-check = El correo puede intentar engañar a un modelo. Comprueba lo importante en las fuentes.

ask-inbox-withheld = { $count ->
    [one] Se dejó fuera 1 elemento cifrado para el servidor de modelos.
   *[other] Se dejaron fuera { $count } elementos cifrados para el servidor de modelos.
}

ask-inbox-switch-caption = Responde preguntas a partir del correo, los adjuntos, los eventos y las notas de este dispositivo, con enlaces a la fuente de cada respuesta.

ask-inbox-who = Hacer una pregunta

ask-inbox-who-caption = Responde un servidor de modelos si hay uno configurado; si no, el modelo de Apple, Gemini Nano o Qwen3 si está en este dispositivo. También en la paleta de comandos.

ask-inbox-open = Abrir Pregunta a tu bandeja

ask-inbox-use-a-server = Usar un servidor de modelos

ask-inbox-server-caption = Ollama, llama.cpp, LM Studio u otro servidor con una API compatible con OpenAI, en este dispositivo o en tu propia red. El correo cifrado solo va a uno en este dispositivo.

ask-inbox-server-caption-here = Ollama, llama.cpp, LM Studio u otro servidor con una API compatible con OpenAI, en este dispositivo.

ask-inbox-server-kind = Servidor

ask-inbox-address = Dirección

ask-inbox-address-caption = Déjala vacía para usar la dirección habitual del servidor en este dispositivo. Para un servidor en tu red o tailnet, su dirección allí, como http://192.168.1.20:11434.

ask-inbox-model = Modelo

ask-inbox-find-models = Buscar modelos

ask-inbox-no-models = El servidor no tiene modelos.

ask-inbox-key = Clave

ask-inbox-key-caption = Solo si el servidor pide una. Se guarda en el llavero del sistema.

ask-inbox-key-kept = Hay una clave guardada en el llavero del sistema. Escribe otra para reemplazarla.

ask-inbox-key-placeholder = Clave

ask-inbox-forget-key = Olvidar clave

ask-inbox-context = Contexto

ask-inbox-context-caption = Cuánto lee el modelo de una vez. Más encuentra más, si el servidor está preparado para ello.

ask-inbox-context-k = { $size }K

ask-inbox-save = Guardar

ask-inbox-saving = Guardando…

ask-inbox-server-saved = Guardado.

ask-server-service-name = Tu servidor de modelos

ask-server-private = El correo cifrado no se envía a un servidor de modelos en otro equipo, y nada en este dispositivo lo resume.

ask-inbox-server-summaries = Usarlo para los resúmenes

ask-inbox-server-summaries-caption = El correo nuevo se envía al servidor para resumirlo cuando llega. El cifrado, solo a un servidor en este dispositivo.

ask-inbox-server-writing = Usarlo para la ayuda al escribir

ask-inbox-server-writing-caption = Tu borrador y el mensaje al que respondes se envían al servidor cuando pides ayuda. El correo cifrado, solo a un servidor en este dispositivo.
