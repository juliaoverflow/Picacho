patch-series-title = Patches senden

patch-series-palette = Patches senden…

patch-series-palette-keywords = git send-email format-patch Patch Serie Anschreiben

patch-series-explained = Jeder Patch geht als eigene Nachricht, nummeriert und unter der ersten eingeordnet, wie git send-email sie sendet.

patch-series-choose-files = Patch-Dateien wählen…

patch-series-choose-repository = Repository wählen…

patch-series-choose-repository-first = Wähle zuerst ein Repository.

patch-series-range = Commits

patch-series-range-placeholder = origin/main.. oder -3

patch-series-load = Laden

patch-series-reading = Patches werden gelesen…

patch-series-from = Von { $address }

patch-series-to = An

patch-series-to-placeholder = Adressen, durch Kommas getrennt

patch-series-cc = Cc

patch-series-cc-placeholder = Adressen, durch Kommas getrennt

patch-series-answer = Als Antwort auf „{ $subject }“

patch-series-answer-caption = Ordnet die Serie unter dieser Nachricht ein, etwa dem Anschreiben der letzten Version.

patch-series-prefix = Präfix

patch-series-version = Version

patch-series-cover = Anschreiben

patch-series-cover-caption = Geht zuerst und stellt die Serie vor.

patch-series-cover-subject = Betreff des Anschreibens

patch-series-cover-placeholder = Was die Serie tut, und warum

patch-series-count =
    { $count ->
        [one] { $count } Patch
       *[other] { $count } Patches
    }

patch-series-send =
    { $count ->
        [one] Senden
       *[other] { $count } Nachrichten senden
    }

patch-series-sending = Wird gesendet…

patch-series-sent =
    { $count ->
        [one] Patch gesendet.
       *[other] { $count } Nachrichten gesendet.
    }

patch-series-stopped =
    { $sent ->
        [0] Nichts wurde gesendet: { $error }
       *[other] Nach { $sent } von { $count } angehalten: { $error }
    }

patch-series-no-account = Füge ein Konto hinzu, um Patches zu senden.

patch-series-nothing-to-send = Wähle zuerst die Patches aus.

patch-series-add-recipient = Gib unter An mindestens eine Adresse ein.

patch-series-version-invalid = Die Version muss eine Zahl ab 1 sein.

patch-series-cover-needs-subject = Gib dem Anschreiben einen Betreff.

patch-series-not-a-patch = Das sind keine Patches von git format-patch.

patch-series-file-not-a-patch = { $name } ist kein Patch von git format-patch.

patch-series-not-utf8 = Die Patches sind kein UTF-8-Text.

patch-series-file-not-utf8 = { $name } ist kein UTF-8-Text.

patch-series-cant-read = { $name } kann nicht gelesen werden.

patch-series-too-large = Die Patches sind zu groß zum Senden.

patch-series-too-many = Eine Serie kann höchstens { $most } Patches haben.

patch-series-range-invalid = Gib die Commits so ein, wie Git sie nimmt, etwa origin/main.. oder -3.

patch-series-range-empty = In diesem Bereich gibt es keine Commits.

patch-series-not-a-repository = Dieser Ordner kann nicht geöffnet werden.

patch-series-no-git = Git ist nicht installiert, oder Picacho findet es nicht.

patch-series-git-failed = Git konnte nicht ausgeführt werden.

patch-series-git-too-long = Git hat zu lange gebraucht und wurde angehalten.

patch-series-git-said = Git konnte die Patches nicht schreiben: { $error }

patch-series-sending-soon =
    { $count ->
        [one] Patch wird gesendet…
       *[other] { $count } Nachrichten werden gesendet…
    }

patch-series-canceled = Patches nicht gesendet.

patch-series-send-rest =
    { $count ->
        [one] Den letzten senden
       *[other] Die übrigen { $count } senden
    }

patch-series-partly-sent = { $sent } von { $count } sind gesendet. Senden macht mit dem Rest weiter, so wie er erstellt wurde, im selben Verlauf.

patch-series-sign = Jeden Patch signieren

patch-series-sign-caption = Mit deinem OpenPGP-Schlüssel oder S/MIME-Zertifikat signiert, in einem Anhang, den git am übergeht.
