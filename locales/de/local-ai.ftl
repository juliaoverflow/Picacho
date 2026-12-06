# Picacho auf Deutsch (übersetzt aus locales/en; dort stehen die Kommentare
# zu jeder Nachricht).

local-ai-hide-code = Code ausblenden

local-ai-show-code = Code anzeigen

local-ai-copy-code = Code kopieren

local-ai-this-messages-sign-in-code-is = Der Anmeldecode dieser Nachricht wird angezeigt.

local-ai-this-messages-sign-in-code-is-2 = Der Anmeldecode dieser Nachricht ist ausgeblendet.

local-ai-code-copied = Code kopiert

local-ai-code-copied-cleared-after = { $minutes ->
        [one] Code kopiert. Er wird in { $minutes } Minute aus der Zwischenablage gelöscht.
       *[other] Code kopiert. Er wird in { $minutes } Minuten aus der Zwischenablage gelöscht.
    }

local-ai-code-not-copied = Dies sieht nicht wie ein Anmeldecode aus und wurde daher nicht kopiert. Zeigen Sie den Code an, um ihn selbst zu kopieren.

local-ai-the-code-model-isnt-ready = Das Modell für Anmeldecodes ist noch nicht bereit, daher kann der Code nicht erkannt werden. Zeigen Sie den Code an, um ihn selbst zu kopieren.

local-ai-picacho-forgot-which-replies-you-chose = Picacho hat vergessen, welche Antworten Sie gewählt und abgelehnt haben

local-ai-deleted-the = Gelöscht: { $to_lowercase }

local-ai-try-again = Erneut versuchen

local-ai-local-ai = Lokale KI

local-ai-turning-this-off-deletes-every-model = Beim Ausschalten werden alle heruntergeladenen Modelle gelöscht.

local-ai-features = Funktionen

local-ai-hide-sign-in-codes = Anmeldecodes ausblenden

local-ai-find-two-factor-verification-and-sign = Anmeldecodes in Betreffzeilen und Benachrichtigungen als { $b }{ $b }{ $b }{ $b }{ $b }{ $b } anzeigen. { $size } Download.

local-ai-understand-typed-dates = Eingegebene Daten verstehen

local-ai-type-when-to-snooze-a-message = Mit Wörtern wie „morgen um 6“ zurückstellen oder später senden. { $size } Download.

local-ai-find-tracking-numbers = Sendungsnummern finden

local-ai-confirm-the-tracking-numbers-found-in = Sendungsnummern zuverlässiger erkennen. { $size } Download.

local-ai-suggest-replies = Antworten vorschlagen

local-ai-offer-a-few-short-replies-under = Kurze Antworten unter empfangenen E-Mails anbieten. { $size } Download.

local-ai-picacho-remembers-which-suggested-replies-you = Picacho merkt sich die vorgeschlagenen Antworten, die Sie wählen.

local-ai-picacho-remembers-which-suggested-replies-you-2 = Picacho merkt sich die vorgeschlagenen Antworten, die Sie wählen, und { $hidden }, die Sie abgelehnt haben.

local-ai-forget = Vergessen

local-ai-models = Modelle

local-ai-on-this-computer = { $size } auf diesem Gerät.

local-ai-installing = Wird installiert …

local-ai-downloading-of = Wird heruntergeladen … { $percent } % von { $size }

local-ai-installed = Installiert · { $size }

local-ai-not-installed-download = Nicht installiert · { $size } Download

local-ai-used-by = { $detail } · Verwendet von { $features }

local-ai-delete-model = @Modell löschen

local-ai-delete-the = { $model } ({ $size }) löschen?

local-ai-deleting-it-turns-off-these-features = { $count ->
        [one] Durch das Löschen wird diese Funktion ausgeschaltet:
       *[other] Durch das Löschen werden diese Funktionen ausgeschaltet:
    }

local-ai-turning-the-feature-on-again-downloads = Wenn Sie die Funktion wieder einschalten, wird das Modell erneut heruntergeladen.

local-ai-cancel = Abbrechen

local-ai-delete = Löschen

local-ai-delete-model-2 = Modell löschen

local-ai-mb = { $mb } MB

local-ai-sort-the-inbox = Posteingang sortieren

local-ai-sort-the-inbox-caption = Ein { $size } großes Modell liest Absender, Betreff und Vorschau jeder Nachricht, um ihre Posteingangskategorie zu wählen, wo die Regeln unsicher sind, und lernt aus den E-Mails, die Sie verschieben

local-ai-semantic-search = Nach Bedeutung suchen

local-ai-semantic-search-caption = Ein { $size } großes Modell findet E-Mails zu dem, wonach Sie suchen, nicht nur E-Mails mit denselben Wörtern: „Flugbestätigung vom letzten Herbst“ findet die Buchung der Fluggesellschaft vom Oktober. Betreff und Text jeder Nachricht werden einmal im Hintergrund gelesen

local-ai-semantic-ready = { $count ->
        [one] { $shown } Nachricht kann nach Bedeutung gefunden werden.
       *[other] Alle { $shown } Nachrichten können nach Bedeutung gefunden werden.
    }

local-ai-semantic-indexing = { $count ->
        [one] Nachrichten für die Suche nach Bedeutung werden gelesen: { $done } von { $shown } …
       *[other] Nachrichten für die Suche nach Bedeutung werden gelesen: { $done } von { $shown } …
    }

local-ai-picacho-learned-from-messages-you-moved = { $count ->
        [one] Picacho hat aus { $count } Nachricht gelernt, die Sie in eine andere Kategorie verschoben haben.
       *[other] Picacho hat aus { $count } Nachrichten gelernt, die Sie in eine andere Kategorie verschoben haben.
    }

local-ai-picacho-forgot-how-you-sorted = Picacho hat vergessen, was es aus den von Ihnen verschobenen E-Mails gelernt hat.

local-ai-translation = Übersetzung

local-ai-ocr-text-in-pictures = Text in Bildern

local-ai-ocr-read-text-in-pictures = Text in Bildern und Scans lesen

local-ai-ocr-read-text-in-pictures-caption = Anhänge, die Bilder sind, und PDFs, die Scans sind, werden von Tesseract auf diesem Computer gelesen, damit die Suche ihre Wörter findet. Nichts wird heruntergeladen und nichts verlässt den Computer; bereits vorhandene E-Mails werden im Hintergrund gelesen.

local-ai-ocr-looking = Tesseract wird gesucht …

local-ai-ocr-found = Tesseract { $version }, liest { $languages }.

local-ai-ocr-not-found = Tesseract ist nicht installiert. Installieren Sie es mit Ihrem Paketmanager (tesseract-ocr), Homebrew (brew install tesseract) oder seinem Windows-Installationsprogramm und starten Sie Picacho dann neu, oder geben Sie das Programm in { $variable } an.

local-ai-writing-help = Schreibhilfe

local-ai-writing-help-me-write = Beim Schreiben helfen

local-ai-writing-help-me-write-caption = Im Verfassen-Fenster Antworten vorschlagen, aus Notizen eine ganze Nachricht schreiben, den Ton eines Entwurfs ändern und ihn Korrektur lesen. Läuft auf diesem Gerät: Nichts, was Sie schreiben, wird irgendwohin gesendet oder gespeichert. Nichts läuft, bevor Sie darum bitten.

local-ai-writing-who = Wer hilft

local-ai-writing-checking = Es wird geprüft, was dieses Gerät kann …

local-ai-writing-ready = { $service } hilft beim Schreiben auf { $language }.

local-ai-writing-plan-download = Laden Sie unten { $model } herunter, um Schreibhilfe auf { $language } zu erhalten.

local-ai-writing-unavailable = Nichts auf diesem Gerät hilft beim Schreiben auf { $language }.

local-ai-writing-replies-on-open = Antworten vorschlagen, sobald Sie eine beginnen

local-ai-writing-replies-on-open-caption = Wenn Sie auf eine Nachricht antworten und noch nichts geschrieben haben, werden ein paar kurze Antworten vorgeschlagen. Jeder Vorschlag lässt das Modell auf diesem Gerät laufen.
