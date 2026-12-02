junk-section = Correo no deseado

junk-filter-on-this-computer = Filtrar el correo no deseado en este ordenador

junk-filter-on-this-computer-caption = Aprende del correo que mueves a Spam y sacas de allí, y mueve a Spam el correo nuevo que está seguro de que es no deseado. Aprende incluso desactivado.

junk-sensitivity = Sensibilidad

junk-sensitivity-caption = Cuánta seguridad necesita antes de considerar no deseado un correo.

junk-sensitivity-cautious = Prudente

junk-sensitivity-balanced = Equilibrada

junk-sensitivity-aggressive = Agresiva

junk-spare-known = No marcar nunca como no deseado el correo de personas que conoces

junk-spare-known-caption = Las personas de tu libreta de direcciones y aquellas a las que has escrito.

junk-mark-read = Marcar el correo no deseado como leído

junk-reading-what-it-learned = Leyendo lo que aprendió…

junk-taught = Hasta ahora ha aprendido { $spam } no deseados y { $ham } buenos.

junk-needs-more = Empieza a juzgar cuando tenga { $spam } no deseados y { $ham } buenos más de los que aprender.

junk-learning = Aprendiendo del correo de aquí…

junk-checking = Buscando correo no deseado en tus bandejas de entrada…

junk-forgetting = Olvidando lo aprendido…

junk-learn-from-mail-here = Aprender del correo de aquí

junk-check-inboxes-now = Revisar las bandejas de entrada ahora

junk-forget-what-it-learned = Olvidar lo aprendido…

junk-forget-for-good = Olvidar definitivamente

junk-keep-it = Conservarlo

junk-learn-caption = Aprender del correo de aquí toma el Spam de cada cuenta como no deseado y el correo leído de su bandeja de entrada como bueno. Lo que aprende se queda en este ordenador, guardado como huellas codificadas en lugar de palabras.

junk-trained = { $total ->
    [0] No hay nada nuevo que aprender: ya se aprendió del correo de aquí.
   *[other] Se aprendió de { $spam } mensajes no deseados y { $ham } buenos.
}

junk-couldnt-learn = El filtro de correo no deseado no pudo aprender: { $e }

junk-swept = { $count ->
    [0] No se encontró correo no deseado en tus bandejas de entrada.
    [one] Se movió 1 mensaje a Spam.
   *[other] Se movieron { $shown } mensajes a Spam.
}

junk-couldnt-check = No se pudo mover el correo no deseado en todas partes: { $e }

junk-forgotten = El filtro de correo no deseado olvidó todo lo que había aprendido.

junk-couldnt-forget = El filtro de correo no deseado no pudo olvidar: { $e }

junk-accounts = Cuentas que juzga el filtro de correo no deseado

junk-server-headers = Cabeceras de spam de los servidores

junk-server-headers-caption = Los servidores de correo que usan un filtro de spam (SpamAssassin, Rspamd, Microsoft 365) escriben su veredicto en cada mensaje. Confía en él solo con servidores que sepas que usan uno: cualquiera puede escribir esas cabeceras. Que un servidor diga que un correo no es spam nunca lo saca de Spam.

junk-trust-server = Mover a Spam el correo que su filtro de spam considera spam

junk-score = No deseado a partir de la puntuación

junk-score-caption = Tu propio umbral para las puntuaciones de SpamAssassin, Rspamd y otros. El nivel de confianza de spam de Microsoft sigue el suyo propio.

junk-score-servers-own = Veredicto del servidor

junk-score-at-least = { $score } o más

junk-engine-spamassassin = SpamAssassin

junk-engine-rspamd = Rspamd

junk-engine-microsoft = Microsoft 365 y Exchange

junk-engine-other = Otras marcas de spam

junk-server-says-spam = { $engine } en el servidor marcó este mensaje como spam.

junk-server-says-spam-score = { $engine } en el servidor marcó este mensaje como spam (puntuación { $score }).
