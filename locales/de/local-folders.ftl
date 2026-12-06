# Picacho auf Deutsch (übersetzt aus locales/en; dort stehen die Kommentare
# zu jeder Nachricht).

local-folders-enter-a-name = Geben Sie einen Ordnernamen ein.

local-folders-name-too-long = Ein Ordnername darf höchstens { $max } Byte lang sein.

local-folders-name-characters = Ein Ordnername darf / \ : * ? " < > | oder Steuerzeichen nicht enthalten.

local-folders-name-dots = Ein Ordnername darf nicht mit einem Punkt beginnen oder enden.

local-folders-name-reserved = „{ $name }“ ist ein Name, den dieser Computer für sich reserviert; wählen Sie einen anderen.

local-folders-too-deep = Ordner können höchstens { $max } Ebenen tief verschachtelt werden.

local-folders-folder-exists = Hier gibt es bereits einen Ordner namens „{ $name }“.

local-folders-folder-missing = Der lokale Ordner { $path } ist nicht mehr vorhanden.

local-folders-cant-move-into-itself = Ein Ordner kann nicht in sich selbst oder einen seiner Unterordner verschoben werden.

local-folders-already-there = Diese Nachrichten sind bereits in diesem Ordner.

local-folders-cant-remove-from-mailbox = E-Mails können aus diesem Postfach archiviert, aber nicht vom Server entfernt werden: Seine Nachrichten werden in anderen Ordnern aufbewahrt.

local-folders-message-missing = Diese Nachricht ist nicht mehr in ihrem lokalen Ordner.

local-folders-message-too-large = Diese Nachricht ist zu groß zum Öffnen.

local-folders-couldnt-write = In { $path } konnte nicht geschrieben werden.

local-folders-couldnt-delete = { $path } konnte nicht gelöscht werden.

local-folders-location-unavailable = Der Speicherort der lokalen Ordner, { $path }, ist nicht verfügbar. Schließen Sie das Laufwerk an oder wählen Sie einen anderen Speicherort.

local-folders-location-not-absolute = Wählen Sie einen Ordner über seinen vollständigen Pfad.

local-folders-location-not-a-folder = Das ist kein Ordner.

local-folders-location-overlaps = Lokale Ordner können dort nicht gespeichert werden: Wählen Sie einen Ordner außerhalb der Daten von Picacho und kein ganzes Laufwerk.

local-folders-location-not-empty = Wählen Sie einen leeren Ordner oder einen, der nur Maildir-Ordner enthält: Lokale Ordner behandeln jeden Ordner darin als E-Mails.

local-folders-synced = Von einer anderen App synchron gehalten (mbsync, offlineimap)

local-folders-synced-on = Die Dateien der lokalen Ordner bleiben für die App, die sie synchronisiert, unverschlüsselt, und ihre Änderungen erscheinen hier sofort.

local-folders-synced-off = Die Dateien der lokalen Ordner werden wieder verschlüsselt, solange die Daten von Picacho es sind.

local-folders-synced-needs-location = Nur ein von Ihnen gewählter Speicherort kann von einer anderen App synchron gehalten werden.

local-folders-layout-nested = Ordner in Ordnern (mbsync „Verbatim“)

local-folders-layout-maildir-plus = Maildir++: Posteingang oben, .Ordner.Unterordner

local-folders-layout-flat = Flach: Ordner.Unterordner (offlineimap)

local-folders-name-dots-flat = Ordnernamen dürfen hier keinen Punkt enthalten: Dieser Speicherort trennt Ordner mit Punkten.

local-folders-inbox-is-the-root = An einem Maildir++-Speicherort ist der Posteingang der Speicherort selbst: Er enthält keine Ordner, und kein anderer Ordner darf INBOX heißen.

local-folders-synced-zero-access = Die eigene Verschlüsselung dieser Nachricht kann nicht in einem Ordner aufbewahrt werden, den eine andere App synchronisiert: Sie würde lesbar beim Server dieser App ankommen.

local-folders-title = Lokale Ordner

local-folders-more = Mehr

local-folders-search = Absender, Empfänger und Betreffzeilen durchsuchen

local-folders-folder-name = Ordnername

local-folders-new-folder = Neuer lokaler Ordner …

local-folders-new-folder-inside = Neuer Ordner darin …

local-folders-move-folder = Ordner verschieben nach …

local-folders-to-the-top = Nach ganz oben

local-folders-show-in-files = Im Dateimanager anzeigen

local-folders-change-location = Speicherort ändern …

local-folders-default-location = Im Datenordner von Picacho speichern

local-folders-choose = Auswählen

local-folders-location-set = Lokale Ordner werden jetzt in { $path } gespeichert.

local-folders-none = Noch keine lokalen Ordner. Erstellen Sie einen, um E-Mails auf diesem Computer zu speichern, unabhängig von jedem Konto.

local-folders-intro = Wählen Sie einen Ordner. Hier gespeicherte E-Mails gehören zu keinem Konto: Archivieren Sie ein Postfach über sein Menü hierher, oder kopieren Sie Nachrichten über deren Menü hierher.

local-folders-all-folders = Alle Ordner

local-folders-folder-actions = Ordneraktionen

local-folders-message-actions = Nachrichtenaktionen

local-folders-close-preview = Vorschau schließen

local-folders-count = { $count ->
        [one] { $shown } Nachricht
       *[other] { $shown } Nachrichten
    }

local-folders-picked = { $count ->
        [one] { $shown } ausgewählt
       *[other] { $shown } ausgewählt
    }

local-folders-none-match = Keine Nachrichten entsprechen der Suche.

local-folders-folder-empty = Dieser Ordner ist leer.

local-folders-unknown-sender = Unbekannter Absender

local-folders-from = Von

local-folders-to = An

local-folders-cc = Cc

local-folders-date = Datum

local-folders-move = Verschieben nach …

local-folders-restore = In Konto verschieben …

local-folders-stop = Anhalten

local-folders-stopped = vor dem Rest angehalten

local-folders-busy = Warten Sie, bis dies erledigt ist: { $job }

local-folders-save-file = Als Datei sichern …

local-folders-saved-file = { $path } gesichert

local-folders-copy-to-local = { $count ->
        [one] In lokalen Ordner kopieren …
       *[other] In lokalen Ordner kopieren …
    }

local-folders-move-to-local = { $count ->
        [one] In lokalen Ordner verschieben …
       *[other] In lokalen Ordner verschieben …
    }

local-folders-move-to-folder = { $count ->
        [one] In Ordner verschieben …
       *[other] Ausgewählte in Ordner verschieben …
    }

local-folders-copy-to-folder = { $count ->
        [one] In Ordner kopieren …
       *[other] Ausgewählte in Ordner kopieren …
    }

local-folders-copy-to-account = { $count ->
        [one] In Konto kopieren …
       *[other] Ausgewählte in Konto kopieren …
    }

local-folders-move-to-account = { $count ->
        [one] In Konto verschieben …
       *[other] Ausgewählte in Konto verschieben …
    }

local-folders-archive-mailbox = In lokale Ordner archivieren …

local-folders-new-named = Neuer Ordner { $folder }

local-folders-new-folder-title = Neuer lokaler Ordner

local-folders-rename-title = Lokalen Ordner umbenennen

local-folders-create = Erstellen

local-folders-new-at-top = Ein Ordner ganz oben in den lokalen Ordnern.

local-folders-new-inside = Ein Ordner in { $folder }.

local-folders-new-for-messages = { $count ->
        [one] Ein Ordner für diese Nachricht, ganz oben in den lokalen Ordnern.
       *[other] Ein Ordner für diese { $shown } Nachrichten, ganz oben in den lokalen Ordnern.
    }

local-folders-rename-caption = Ein neuer Name für { $folder }.

local-folders-delete-folder-body = { $count ->
        [one] { $folder }, seine { $shown } Nachricht und die Ordner darin werden endgültig von diesem Computer gelöscht.
       *[other] { $folder }, seine { $shown } Nachrichten und die Ordner darin werden endgültig von diesem Computer gelöscht.
    }

local-folders-delete-body = { $count ->
        [one] Diese Nachricht wird endgültig von diesem Computer gelöscht. Sie ist nirgendwo sonst gespeichert, außer Sie haben sie kopiert.
       *[other] Diese { $shown } Nachrichten werden endgültig von diesem Computer gelöscht. Sie sind nirgendwo sonst gespeichert, außer Sie haben sie kopiert.
    }

local-folders-move-title = In lokalen Ordner verschieben

local-folders-move-body = { $count ->
        [one] Diese Nachricht wird in { $folder } auf diesem Computer gespeichert und dann von ihrem Server gelöscht (bei Gmail in den Papierkorb verschoben).
       *[other] Diese { $shown } Nachrichten werden in { $folder } auf diesem Computer gespeichert und dann von ihren Servern gelöscht (bei Gmail in den Papierkorb verschoben).
    }

local-folders-move-confirm = Verschieben

local-folders-archive-title = In lokale Ordner archivieren

local-folders-archive-intro = Speichert { $mailbox } von { $account } auf diesem Computer, jede Nachricht genau so, wie sie zugestellt wurde, in einem lokalen Ordner, der zu keinem Konto gehört.

local-folders-into = In

local-folders-which = Nachrichten

local-folders-all-mail = Alle

local-folders-older-than = { $days ->
        [30] Älter als ein Monat
        [90] Älter als 3 Monate
        [365] Älter als ein Jahr
        [730] Älter als 2 Jahre
       *[other] Älter als { $days } Tage
    }

local-folders-remove-from-server = Vom Server entfernen

local-folders-remove-caption = Jede Nachricht wird vom Server gelöscht, sobald sie hier gespeichert ist (bei Gmail in den Papierkorb verschoben). Nachrichten, die bereits im Ordner sind, gelten als gespeichert.

local-folders-archive-whole = Das ganze Postfach wird zuerst auf dem Server aufgelistet, sodass auch noch nicht auf diesen Computer heruntergeladene E-Mails archiviert werden.

local-folders-archive = Archivieren

local-folders-archive-and-remove = Archivieren und entfernen

local-folders-copying = { $count ->
        [one] { $shown } Nachricht wird nach { $place } kopiert …
       *[other] { $shown } Nachrichten werden nach { $place } kopiert …
    }

local-folders-moving = { $count ->
        [one] { $shown } Nachricht wird nach { $place } verschoben …
       *[other] { $shown } Nachrichten werden nach { $place } verschoben …
    }

local-folders-archiving = Wird nach { $place } archiviert …

local-folders-archiving-removing = Wird nach { $place } archiviert und vom Server entfernt …

local-folders-importing = Wird in { $place } importiert …

local-folders-restoring = { $count ->
        [one] { $shown } Nachricht wird nach { $place } verschoben …
       *[other] { $shown } Nachrichten werden nach { $place } verschoben …
    }

local-folders-copied-to = { $count ->
        [one] { $shown } Nachricht nach { $place } kopiert
       *[other] { $shown } Nachrichten nach { $place } kopiert
    }

local-folders-moved-to = { $count ->
        [one] { $shown } Nachricht nach { $place } verschoben
       *[other] { $shown } Nachrichten nach { $place } verschoben
    }

local-folders-restored-to = { $count ->
        [one] { $shown } Nachricht zu { $place } hinzugefügt
       *[other] { $shown } Nachrichten zu { $place } hinzugefügt
    }

local-folders-imported-into = { $count ->
        [one] { $shown } Nachricht in { $place } importiert
       *[other] { $shown } Nachrichten in { $place } importiert
    }

local-folders-exported = { $count ->
        [one] { $shown } Nachricht exportiert
       *[other] { $shown } Nachrichten exportiert
    }

local-folders-already-kept = { $count ->
        [one] { $shown } war bereits vorhanden
       *[other] { $shown } waren bereits vorhanden
    }

local-folders-deleted = { $count ->
        [one] { $shown } Nachricht gelöscht
       *[other] { $shown } Nachrichten gelöscht
    }

local-folders-deleted-folder = { $count ->
        [one] { $folder } und { $shown } Nachricht gelöscht
       *[other] { $folder } und { $shown } Nachrichten gelöscht
    }

local-folders-key-missing = Der Schlüssel der lokalen Ordner ist nicht im Schlüsselbund dieses Computers, daher können ihre verschlüsselten Nachrichten nicht geöffnet werden.

local-folders-key-not-saved = Der Schlüssel der lokalen Ordner konnte nicht im Schlüsselbund gespeichert werden, daher wurde nichts verschlüsselt.

local-folders-other-key = Diese Nachricht wurde auf einem anderen Computer oder in einem anderen Profil verschlüsselt, mit einem Schlüssel, den dieser nicht hat.

local-folders-converting = Lokale Ordner werden an die Verschlüsselung der Datenbank angepasst …

local-folders-converted = Lokale Ordner folgen jetzt der Verschlüsselung der Datenbank.

local-folders-trash-stays = Der Papierkorb der lokalen Ordner kann nicht umbenannt, verschoben oder gelöscht werden; leeren Sie ihn stattdessen.

local-folders-empty-trash-body = Alles im Papierkorb der lokalen Ordner wird endgültig von diesem Computer gelöscht.

local-folders-emptied = { $count ->
        [one] Papierkorb geleert: { $shown } Nachricht gelöscht
       *[other] Papierkorb geleert: { $shown } Nachrichten gelöscht
    }

local-folders-to-trash-menu = { $count ->
        [one] In den Papierkorb verschieben
       *[other] Ausgewählte in den Papierkorb verschieben
    }

local-folders-to-trash = { $count ->
        [one] { $shown } Nachricht in den Papierkorb verschoben
       *[other] { $shown } Nachrichten in den Papierkorb verschoben
    }

local-folders-folder-to-trash-menu = Ordner in den Papierkorb verschieben

local-folders-delete-folder-for-good = Ordner endgültig löschen …

local-folders-folder-to-trash = { $count ->
        [one] { $folder } und seine { $shown } Nachricht in den Papierkorb verschoben
       *[other] { $folder } und seine { $shown } Nachrichten in den Papierkorb verschoben
    }

local-folders-unlisted = { $count ->
        [one] { $shown } Nachricht auf dem Server konnte nicht aufgelistet werden und wurde dort gelassen
       *[other] { $shown } Nachrichten auf dem Server konnten nicht aufgelistet werden und wurden dort gelassen
    }

local-folders-offline = der Server war nicht erreichbar, daher wurden nur E-Mails auf diesem Computer archiviert

local-folders-show-html = Formatierung anzeigen

local-folders-plain-text = Nur Text

local-folders-load-remote = Externe Inhalte laden

local-folders-save-attachment = { $name } sichern
