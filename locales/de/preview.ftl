# Picacho auf Deutsch (übersetzt aus locales/en; dort stehen die Kommentare
# zu jeder Nachricht).

preview-view = Ansehen
preview-pages = Seiten
preview-text = Text
preview-table = Tabelle
preview-source = Quelltext
preview-zoom-out = Verkleinern
preview-zoom-in = Vergrößern
preview-fit = An Breite anpassen
preview-wrap = Zeilen umbrechen
preview-summary-pdf = { $pages ->
        [one] PDF · { $pages } Seite
       *[other] PDF · { $pages } Seiten
    }
preview-summary-table = { $rows ->
        [one] { $rows } Zeile
       *[other] { $rows } Zeilen
    } × { $columns ->
        [one] { $columns } Spalte
       *[other] { $columns } Spalten
    }
preview-summary-text = { $encoding } · { $lines ->
        [one] { $lines } Zeile
       *[other] { $lines } Zeilen
    }
preview-summary-document = Aus dem Dokument gelesener Text (ohne sein Layout)
preview-pdf-no-pages = { $error } Stattdessen wird sein Text angezeigt.
preview-more-pages = { $count ->
        [one] { $count } weitere Seite wird nicht angezeigt.
       *[other] { $count } weitere Seiten werden nicht angezeigt.
    }
preview-truncated = Diese Datei ist lang: Nur ihr Anfang wird angezeigt.
preview-bidi = { $count ->
        [one] Dieser Text enthält ein Zeichen, das die Reihenfolge ändert, in der Text angezeigt wird. Es wird als sein Code angezeigt (etwa ⟨U+202E⟩), damit es den Text nicht verschleiern kann.
       *[other] Dieser Text enthält { $count } Zeichen, die die Reihenfolge ändern, in der Text angezeigt wird. Sie werden als ihre Codes angezeigt (etwa ⟨U+202E⟩), damit sie den Text nicht verschleiern können.
    }
preview-loading = { $name } wird geöffnet …
preview-pdf-text-loading = Der Text des PDFs wird gelesen …
preview-page-of = Seite { $page } von { $count }
preview-read-only = Schreibgeschützte Vorschau: Nichts in dieser Datei wird ausgeführt, und nichts, worauf sie verweist, wird geladen.
preview-copy-text = Text kopieren
preview-copied = Der Text wurde in die Zwischenablage kopiert.
preview-open-elsewhere = In anderer App öffnen
preview-file-too-large = Diese Datei ist zu groß für die Vorschau. Öffne sie in einer anderen App oder sichere sie.
preview-not-text = Diese Datei ist kein Text und kann daher nicht als Text angezeigt werden.
preview-no-text = Aus dieser Datei konnte kein Text gelesen werden.
preview-pdf-invalid = Dies ist kein PDF, das Picacho lesen kann, oder es ist beschädigt.
preview-pdf-encrypted = Dieses PDF ist mit einem Passwort geschützt, daher können seine Seiten nicht angezeigt werden.
preview-pdf-no-such-page = Diese Seite ist nicht im PDF.
preview-pdf-page-size-invalid = Die Größe dieser Seite ist ungültig.
preview-pdf-page-unreadable = Diese Seite konnte nicht gezeichnet werden.
preview-pdf-too-slow = Das Zeichnen dieser Seite hat zu lange gedauert und wurde abgebrochen.
preview-pdf-renderer-stopped = Die Seiten des PDFs konnten nicht gezeichnet werden: Das Zeichnen wurde beendet, vielleicht weil die Datei zu viel Speicher braucht.
