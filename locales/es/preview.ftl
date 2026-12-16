preview-view = Ver
preview-pages = Páginas
preview-text = Texto
preview-table = Tabla
preview-source = Código fuente
preview-zoom-out = Alejar
preview-zoom-in = Acercar
preview-fit = Ajustar al ancho
preview-wrap = Ajustar líneas
preview-summary-pdf = { $pages ->
        [one] PDF · { $pages } página
       *[other] PDF · { $pages } páginas
    }
preview-summary-table = { $rows ->
        [one] { $rows } fila
       *[other] { $rows } filas
    } × { $columns ->
        [one] { $columns } columna
       *[other] { $columns } columnas
    }
preview-summary-text = { $encoding } · { $lines ->
        [one] { $lines } línea
       *[other] { $lines } líneas
    }
preview-summary-document = Texto leído del documento (sin su diseño)
preview-pdf-no-pages = { $error } En su lugar se muestra su texto.
preview-more-pages = { $count ->
        [one] No se muestra { $count } página más.
       *[other] No se muestran { $count } páginas más.
    }
preview-truncated = Este archivo es largo: solo se muestra su comienzo.
preview-bidi = { $count ->
        [one] Este texto tiene un carácter que cambia el orden en que se muestra el texto. Se muestra como su código (por ejemplo ⟨U+202E⟩) para que no pueda disfrazar el texto.
       *[other] Este texto tiene { $count } caracteres que cambian el orden en que se muestra el texto. Se muestran como sus códigos (por ejemplo ⟨U+202E⟩) para que no puedan disfrazar el texto.
    }
preview-loading = Abriendo { $name }…
preview-pdf-text-loading = Leyendo el texto del PDF…
preview-page-of = Página { $page } de { $count }
preview-read-only = Vista previa de solo lectura: no se ejecuta nada de este archivo ni se carga nada a lo que enlace.
preview-copy-text = Copiar texto
preview-copied = Se copió el texto al portapapeles.
preview-open-elsewhere = Abrir en otra app
preview-file-too-large = Este archivo es demasiado grande para la vista previa. Ábrelo en otra app o guárdalo.
preview-not-text = Este archivo no es texto, así que no se puede mostrar como texto.
preview-no-text = No se pudo leer texto de este archivo.
preview-pdf-invalid = No es un PDF que Picacho pueda leer, o está dañado.
preview-pdf-encrypted = Este PDF está protegido con una contraseña, así que no se pueden mostrar sus páginas.
preview-pdf-no-such-page = Esta página no está en el PDF.
preview-pdf-page-size-invalid = El tamaño de esta página no es válido.
preview-pdf-page-unreadable = No se pudo dibujar esta página.
preview-pdf-too-slow = Esta página tardó demasiado en dibujarse, así que se detuvo.
preview-pdf-renderer-stopped = No se pudieron dibujar las páginas del PDF: el dibujo se detuvo, quizá porque el archivo necesita demasiada memoria.

preview-document = Documento
preview-summary-word = { $blocks ->
        [one] Documento · { $blocks } párrafo
       *[other] Documento · { $blocks } párrafos
    }
preview-summary-sheets = { $sheets ->
        [one] { $sheets } hoja
       *[other] { $sheets } hojas
    }
preview-sheet-number = Hoja { $n }
preview-pdf-encrypted-ask = Este PDF está protegido con una contraseña. Escríbela para mostrar sus páginas y su texto.
preview-pdf-password = Contraseña
preview-pdf-unlock = Abrir
preview-pdf-wrong-password = Esa contraseña no abre este PDF.
preview-pdf-password-kept = La contraseña solo se usa para abrir este PDF aquí, y se olvida al cerrar la vista previa.
preview-pdf-unsupported-encryption = Este PDF está cifrado de una forma que Picacho no puede leer.
preview-pdf-text-progress = Leyendo el texto del PDF: página { $page } de { $count }…
preview-pdf-no-text = Este PDF no tiene texto que se pueda leer: sus páginas pueden ser imágenes (un escaneo).

preview-server-couldnt-convert = El servidor de correo no pudo convertir este archivo para la vista previa.
