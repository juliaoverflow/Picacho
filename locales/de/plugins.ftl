# Picacho auf Deutsch (übersetzt aus locales/en; dort stehen die Kommentare
# zu jeder Nachricht).

plugins-title = Plugins
plugins-intro = Plugins fügen neben der Nachricht einen Tab hinzu, Kennzeichen an Nachrichten und Schaltflächen im Editor. Jedes läuft abgeschottet von deinen Dateien und Apps und bekommt nur, was es unten anfragt.
plugins-none = Noch keine Plugins. Installiere eines aus seiner .zip-Datei oder lege seinen Ordner in { $path }.
plugins-none-phone = Noch keine Plugins. Installiere eines aus seiner .zip-Datei.
plugins-install = Plugin installieren…
plugins-show-folder = Ordner anzeigen
plugins-installed = { $name } ist installiert. Erlaube es unten, um es zu nutzen.
plugins-problems = Nicht installiert
plugins-cant-read = { $id }: { $why }
plugins-adds = Fügt { $slots } hinzu.
plugins-adds-panel = einen Tab neben Nachrichten
plugins-adds-badges = Kennzeichen an Nachrichten
plugins-adds-buttons = { $count ->
        [one] eine Schaltfläche im Editor
       *[other] { $count } Schaltflächen im Editor
    }
plugins-newer-manifest = Für ein neueres Picacho gemacht (Manifest-Version { $version }).
plugins-needs-newer-picacho = Benötigt Picacho { $version } oder neuer.
plugins-adds-rules = { $count ->
        [one] eine Aktion für Regeln
       *[other] { $count } Aktionen für Regeln
    }
plugins-optional = Optional
plugins-ask-title = { $name } mehr erlauben?
plugins-ask-body = Es fragt nach: { $asks }.
plugins-ask-allow = Erlauben
plugins-version = Version { $version }.
plugins-by = Von { $author }.
plugins-version-by = Version { $version }, von { $author }.
plugins-changed = Seit du es erlaubt hast, wurde es aktualisiert oder fragt mehr an. Erlaube es erneut, um es zu nutzen.
plugins-permissions = Berechtigungen
plugins-asks-nothing = Nichts über das hinaus, was es hinzufügt.
plugins-sees-envelope = Sehen, von wem und an wen Nachrichten sind, ihre Betreffs und Daten
plugins-reads-text = Den Text der geöffneten Nachricht lesen
plugins-reads-draft = Lesen, was du schreibst, wenn du seine Schaltflächen drückst
plugins-writes-mark = Nachrichten als gelesen oder ungelesen markieren
plugins-writes-star = Nachrichten mit Stern markieren
plugins-writes-label = Nachrichten Labels hinzufügen
plugins-writes-note = Notizen zu Nachrichten ergänzen
plugins-writes-compose = In die Nachricht schreiben, die du verfasst
plugins-connects-to = Verbindung zu { $hosts }
plugins-accounts = Konten, die es sieht
plugins-settings = Einstellungen
plugins-edit-settings = Einstellungen bearbeiten
plugins-save = Speichern
plugins-cancel = Abbrechen
plugins-settings-saved = Einstellungen gespeichert.
plugins-secret-saved = Gespeichert
plugins-not-set = Nicht festgelegt
plugins-setting-too-long = Diese Einstellung ist zu lang.
plugins-remove = Entfernen
plugins-remove-title = { $name } entfernen?
plugins-remove-body = Seine Einstellungen und was es auf diesem Gerät gespeichert hat, werden mit entfernt.
plugins-panel-empty = Für diese Nachricht gibt es nichts anzuzeigen.
plugins-try-again = Erneut versuchen
plugins-turned-off = Ihre Organisation hat Plugins ausgeschaltet.
plugins-not-installed = Es ist kein Plugin { $id } installiert.
plugins-not-allowed = { $name } ist auf diesem Gerät nicht erlaubt.
plugins-not-for-account = { $name } darf die E-Mails dieses Kontos nicht sehen.
plugins-changed-while-read = { $name } hat sich beim Lesen geändert. Versuche es erneut.
plugins-bad-answer = { $name } hat etwas geantwortet, das Picacho nicht nutzen kann.
plugins-too-much-work = { $name } hat zu lange gebraucht und wurde gestoppt.
plugins-failed = { $name } wurde mit einem Fehler beendet.
plugins-not-a-package = Das ist kein Plugin-Paket. Es braucht eine plugin.json und eine plugin.wasm.
plugins-package-too-large = Dieses Plugin ist zu groß.
plugins-bad-manifest = Seine plugin.json ist nicht verwendbar: { $why }
plugins-bad-module = Seine plugin.wasm kann nicht ausgeführt werden: { $why }
