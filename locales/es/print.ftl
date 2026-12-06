print-preview-title = Vista previa de impresión

print-paper = Papel

print-paper-automatic = Automático

print-paper-letter = Carta

print-paper-legal = Legal

print-orientation = Orientación

print-portrait = Vertical

print-landscape = Horizontal

print-margins = Márgenes

print-margins-narrow = Estrechos

print-margins-normal = Normales

print-margins-wide = Anchos

print-scale = Escala

print-headers = Cabeceras

print-header-full = Completas

print-header-compact = Compactas

print-header-none = Ninguna

print-footer = Pie de página

print-page-numbers = Números de página

print-title-and-date = Título y fecha de impresión

print-messages = Mensajes

print-each-on-a-new-page = Empezar cada mensaje en una página nueva

print-page-of = Página { $page } de { $count }

print-messages-title = { $count ->
        [one] { $count } mensaje
       *[other] { $count } mensajes
    }

print-message-count = { $count ->
        [one] { $count } mensaje
       *[other] { $count } mensajes
    }

print-summary = { $count ->
        [one] { $count } mensaje
       *[other] { $count } mensajes
    } · { $pages ->
        [one] { $pages } página
       *[other] { $pages } páginas
    }

print-laying-out = Maquetando las páginas…

print-updating = Actualizando…

print-more-pages-not-shown = { $count ->
        [one] Se imprime { $count } página más, que no se muestra aquí
       *[other] Se imprimen { $count } páginas más, que no se muestran aquí
    }

print-too-many-pages = Demasiadas páginas: lo que no cabe en 5000 páginas (o 500 para un solo mensaje) se omite, y las páginas lo indican.

print-nothing-to-print = No hay nada que imprimir.

print-save-as = Guardar como

print-text = Texto

print-print = Imprimir…

print-save-as-html = Guardar como HTML…

print-save-as-text = Guardar como texto…

print-print-selected = Imprimir los mensajes seleccionados

print-select-messages-to-print = Selecciona primero los mensajes que quieres imprimir.

print-only-the-first = { $count ->
        [one] Solo se imprime el primer mensaje a la vez.
       *[other] Solo se imprimen los primeros { $count } mensajes a la vez.
    }

print-some-couldnt-be-read = { $count ->
        [one] { $count } mensaje no se pudo descargar completo: se imprime su vista previa.
       *[other] { $count } mensajes no se pudieron descargar completos: se imprimen sus vistas previas.
    }

print-saving = Guardando…

print-saved-as-html = Guardado como HTML

print-saved-as-text = Guardado como texto

print-couldnt-save = No se pudo guardar el archivo: { $e }

print-conversation-title = { $subject } ({ $count ->
        [one] { $count } mensaje
       *[other] { $count } mensajes
    })

print-print-conversation = Imprimir conversación…

print-save-conversation-as-pdf = Guardar conversación como PDF…

print-message-id = Message-ID

print-message-of = Mensaje { $number } de { $count }

print-only-the-preview = Solo se pudo imprimir la vista previa de este mensaje: no se pudo descargar completo.

print-date-span = { $first } – { $last }

print-people = Personas: { $people }

print-people-and-more = Personas: { $people } y { $count ->
        [one] { $count } más
       *[other] { $count } más
    }

print-printed-on = Impreso el { $date }

print-subject = Asunto

print-page = Página

print-contents = Contenido

print-contents-page = Empezar con una página de contenido

print-archival = PDF de archivo (PDF/A-2b) al guardar

print-message-cut-short = Este mensaje continúa más allá del máximo de páginas que se imprimen para un mensaje: el resto se omite.

print-messages-left-out = { $count ->
        [one] No se imprimió { $count } mensaje más: lo que se imprime de una vez se detiene en { $pages } páginas.
       *[other] No se imprimieron { $count } mensajes más: lo que se imprime de una vez se detiene en { $pages } páginas.
    }

print-laying-out-messages = Maquetando el mensaje { $done } de { $count }…

print-progress = Preparando el mensaje { $done } de { $count }…

print-saved-not-archival = Guardado como PDF; no se pudo hacer de archivo (PDF/A), así que es un PDF normal.

print-finding-conversation = Buscando el resto de la conversación…

print-conversation-not-completed = No se pudo contactar con el servidor: solo se incluyen los mensajes de la conversación que hay en este dispositivo.

print-saved-archival-outlined = Guardado como PDF de archivo (PDF/A). Parte del texto se dibuja como formas, así que no se puede buscar: su fuente no permite incrustarse.
