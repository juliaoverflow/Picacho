# Picacho auf Deutsch (übersetzt aus locales/en; dort stehen die Kommentare
# zu jeder Nachricht).

manage-backup-exported = { $accounts ->
        [one] 1 Konto
       *[other] { $accounts } Konten
    } und { $settings ->
        [one] 1 Einstellung
       *[other] { $settings } Einstellungen
    } gesichert.

manage-backup-imported = { $accounts ->
        [one] 1 Konto
       *[other] { $accounts } Konten
    } und { $settings ->
        [one] 1 Einstellung
       *[other] { $settings } Einstellungen
    } wiederhergestellt.

manage-backup-with-credentials = { $count ->
        [one] 1 Passwort oder Schlüssel wurde mitgenommen.
       *[other] { $count } Passwörter und Schlüssel wurden mitgenommen.
    }

manage-backup-accounts-kept = { $count ->
        [one] 1 Konto war bereits vorhanden und wurde gelassen, wie es war.
       *[other] { $count } Konten waren bereits vorhanden und wurden gelassen, wie sie waren.
    }

manage-backup-damaged = Dieses Backup ist beschädigt oder unvollständig.

manage-backup-unsealed-credentials = Dieses Backup enthält Passwörter und Schlüssel ohne schützende Passphrase, was Picacho nie schreibt; es wurde nicht gelesen.

manage-backup-credentials-need-passphrase = Ein Backup mit Passwörtern braucht eine Passphrase.

manage-backup-passphrase-too-short = Die Passphrase braucht mindestens { $min } Zeichen.

manage-backup-couldnt-seal = Das Backup konnte nicht verschlüsselt werden.

manage-backup-too-large = Diese Datei ist zu groß für ein Picacho-Backup.

manage-backup-not-one = Dies ist kein Picacho-Backup.

manage-backup-newer-version = Dieses Backup wurde von einem neueren Picacho ({ $version }) erstellt. Aktualisieren Sie Picacho, um es wiederherzustellen.

manage-backup-needs-passphrase = Dieses Backup ist verschlüsselt. Geben Sie seine Passphrase ein.

manage-backup-wrong-passphrase = Diese Passphrase öffnet dieses Backup nicht.

manage-importers-files = E-Mail-Dateien

manage-importers-ost-unsupported = Die Offline-Dateien von Outlook (.ost) können nicht gelesen werden. Exportieren Sie die E-Mails aus Outlook in eine PST-Datei (Datei › Öffnen und exportieren › Importieren/Exportieren) und importieren Sie diese.

manage-importers-nothing-found = In { $path } wurden keine E-Mails, Konten, Adressbücher oder Kalender gefunden.

manage-importers-no-folder = Der Ordner für importierte E-Mails konnte auf dem Server nicht erstellt werden.

manage-importers-imported-mail = { $count ->
        [one] 1 Nachricht
       *[other] { $count } Nachrichten
    } aus { $mailboxes ->
        [one] 1 Postfach
       *[other] { $mailboxes } Postfächern
    } importiert.

manage-importers-skipped = { $count ->
        [one] 1 Nachricht wurde ausgelassen.
       *[other] { $count } Nachrichten wurden ausgelassen.
    }

manage-importers-failed = Manche konnten nicht importiert werden: { $error }

manage-importers-in-local-folders = Sie liegen in den lokalen Ordnern, in „{ $folder }“.

manage-importers-already = { $count ->
        [one] 1 Nachricht war bereits vorhanden und wurde nicht erneut importiert.
       *[other] { $count } Nachrichten waren bereits vorhanden und wurden nicht erneut importiert.
    }

manage-importers-marked-deleted = { $count ->
        [one] 1 in der anderen App als gelöscht markierte Nachricht wurde behalten.
       *[other] { $count } in der anderen App als gelöscht markierte Nachrichten wurden behalten.
    }

manage-importers-personal-address-book = Persönliches Adressbuch

manage-importers-collected-addresses = Gesammelte Adressen

manage-importers-apple-full-disk-access = Der Ordner von Apple Mail konnte nicht gelesen werden. Um daraus zu importieren, erlauben Sie Picacho den vollen Festplattenzugriff unter Systemeinstellungen › Datenschutz & Sicherheit und suchen Sie dann erneut.

manage-importers-on-my-mac = Auf meinem Mac

manage-importers-apple-account = Konto { $n }

manage-importers-apple-contacts = Kontakte

manage-importers-pst-unreadable = Diese Datei konnte nicht als Outlook-Datendatei (PST) gelesen werden: { $error }

manage-importers-pst-folder-gone = Dieser Ordner ist nicht mehr in der Outlook-Datendatei.

manage-importers-archive-unreadable = Dieses Archiv konnte nicht gelesen werden: { $error }

manage-importers-archive-encrypted = Dieses Archiv ist mit einem Passwort verschlüsselt, das Picacho nicht öffnen kann. Entpacken Sie es zuerst mit dem Passwort und wählen Sie dann den entstandenen Ordner.

manage-importers-archive-entry-gone = Diese Datei ist nicht mehr im Archiv.

manage-importers-archive-entry-too-large = Eine Datei im Archiv ist zu groß zum Importieren.

manage-importers-olm-unreadable = Diese Datei konnte nicht als Outlook-für-Mac-Archiv (.olm) gelesen werden: { $error }

manage-importers-olm-on-my-computer = Auf meinem Computer

manage-importers-evolution-on-this-computer = Auf diesem Computer

manage-importers-evolution-personal = Persönlich

manage-importers-evolution-old-address-book = Die Adressbücher von Evolution stammen aus einer Version vor 3.8, deren Dateien nicht gelesen werden können. Exportieren Sie sie aus Evolution als vCard-Dateien (Datei › Adressbuch als vCard speichern) und importieren Sie diese unter Kontakte.

manage-importers-kmail-local-folders = Lokale Ordner

manage-importers-kmail-akonadi = KMail speichert die E-Mails von IMAP-Konten in der Akonadi-Datenbank, die nicht gelesen wird: Sie kommen vom Server zurück, sobald das Konto hier eingerichtet ist.

manage-importers-takeout-gmail = Gmail

manage-importers-takeout-tasks = Aufgaben

manage-importers-takeout-unreadable = Dieses Google-Takeout-Postfach konnte nicht gelesen werden: { $error }

manage-importers-thunderbird-calendar = Kalender

manage-importers-thunderbird-calendar-old = Dieser Thunderbird-Kalender stammt aus einer Version vor Thunderbird 3, deren Kalender nicht gelesen werden können. Öffnen Sie ihn zuerst in einem neueren Thunderbird, oder exportieren Sie ihn als .ics-Datei und importieren Sie diese in den Kalender.

manage-importers-thunderbird-keys-unreadable = Die OpenPGP-Schlüssel von Thunderbird konnten nicht gelesen werden.

manage-importers-thunderbird-primary-password = Die Schlüssel von Thunderbird sind mit dessen Hauptpasswort geschützt. Geben Sie es ein und importieren Sie die Schlüssel dann erneut.

manage-importers-imported-calendars = { $events ->
        [one] 1 Termin
       *[other] { $events } Termine
    } und { $tasks ->
        [one] 1 Aufgabe
       *[other] { $tasks } Aufgaben
    } importiert.

manage-importers-calendar-already = { $count ->
        [one] 1 war bereits im Kalender und wurde gelassen, wie er war.
       *[other] { $count } waren bereits im Kalender und wurden gelassen, wie sie waren.
    }

manage-importers-calendar-left-out = { $count ->
        [one] 1 Eintrag konnte nicht gelesen werden und wurde ausgelassen.
       *[other] { $count } Einträge konnten nicht gelesen werden und wurden ausgelassen.
    }

manage-importers-calendar-failed = { $count ->
        [one] Der Kalender hat 1 Eintrag nicht angenommen.
       *[other] Der Kalender hat { $count } Einträge nicht angenommen.
    }

manage-importers-imported-rules = { $count ->
        [one] 1 Regel hinzugefügt.
       *[other] { $count } Regeln hinzugefügt.
    }

manage-importers-rules-already = { $count ->
        [one] 1 war bereits vorhanden.
       *[other] { $count } waren bereits vorhanden.
    }

manage-importers-rules-waiting = { $count ->
        [one] 1 ist für ein Konto, das noch nicht eingerichtet ist: Richten Sie es ein und importieren Sie die Filter dann erneut.
       *[other] { $count } sind für Konten, die noch nicht eingerichtet sind: Richten Sie sie ein und importieren Sie die Filter dann erneut.
    }

manage-importers-rules-left-out = { $count ->
        [one] 1 Filter prüft oder tut etwas, was Regeln nicht können, und wurde ausgelassen.
       *[other] { $count } Filter prüfen oder tun etwas, was Regeln nicht können, und wurden ausgelassen.
    }

manage-settings-sync-no-account = Dieses Konto ist nicht mehr in Picacho.

manage-settings-sync-account-cant = Einstellungen können nicht auf dem Server von { $email } gespeichert werden: Wählen Sie ein Konto, das nicht POP3 ist.

manage-settings-sync-choose-account-first = Wählen Sie zuerst das Konto, über das Einstellungen synchronisiert werden.

manage-settings-sync-needs-passphrase = Synchronisierte Einstellungen sind verschlüsselt. Geben Sie die Synchronisierungs-Passphrase ein, die Sie auf Ihrem anderen Computer festgelegt haben, um sie hier zu synchronisieren.

manage-settings-sync-wrong-passphrase = Synchronisierte Einstellungen sind mit einer anderen Passphrase verschlüsselt: Sie wurde möglicherweise auf einem anderen Computer geändert. Geben Sie sie hier ein, um weiter zu synchronisieren.

manage-settings-sync-damaged = Synchronisierte Einstellungen auf dem Server konnten nicht entschlüsselt werden: Sie wurden dort geändert. Nichts wurde übernommen oder überschrieben.

manage-settings-sync-passphrase-too-short = Die Synchronisierungs-Passphrase braucht mindestens { $min } Zeichen.

manage-settings-sync-passphrase-too-long = Diese Synchronisierungs-Passphrase ist zu lang.

manage-settings-sync-couldnt-seal = Synchronisierte Einstellungen konnten nicht verschlüsselt werden.

manage-shared-list-too-long = Was Picacho auf dem Server speichert, ist zu lang zum Lesen.

manage-shared-list-unreadable = Was Picacho auf dem Server speichert, konnte nicht gelesen werden; es stammt möglicherweise von einer neueren Version von Picacho.

manage-shared-remove-old-notes = nicht mehr benötigte Notizen entfernen

manage-maildir-bad-reference = Eine gespeicherte Nachricht verweist auf eine Datei außerhalb des Maildir-Ordners von Picacho.

manage-maildir-file-missing = Die Nachrichtendatei { $path } fehlt.

manage-maildir-couldnt-write = In { $path } konnte keine Nachrichtendatei geschrieben werden.

manage-maildir-not-while-encrypted = Der Maildir-Speicher bewahrt Nachrichten als lesbare Dateien auf und ist daher nicht verfügbar, solange die Datenbank verschlüsselt ist.

migration-profiles = Profile

migration-profiles-caption = Jedes Profil hat eigene Konten, Einstellungen und E-Mails auf diesem Computer und öffnet sich als eigenes Picacho. Picacho kann auch mit dem Namen eines Profils gestartet werden: picacho --profile Arbeit.

migration-profile-name = Profilname

migration-profile-made = Profil „{ $name }“ erstellt.

migration-profile-opening = „{ $name }“ wird geöffnet …

migration-profile-is-this-one = Dies ist das jetzt geöffnete Profil. Öffnen Sie ein anderes Profil, um dieses zu entfernen.

migration-this-profile = { $name } (dieses)

migration-open = Öffnen

migration-save-name = Namen speichern

migration-add-existing = Ordner hinzufügen …

migration-cancel = Abbrechen

migration-ask-caption = Zeigt die Profilverwaltung, bevor Picacho öffnet. Ein Start von Picacho mit -P zeigt sie einmal.

migration-backup = Backup

migration-backup-caption = Ein Backup enthält Ihre Einstellungen, Regeln, Signaturen, die hier gespeicherten Kontakte und Kalender sowie Ihre Konten, damit ein anderer Computer oder ein anderes Profil dort anfangen kann, wo dieses steht. E-Mails sind nicht enthalten: Sie kommen von Ihren Servern zurück.

migration-passphrase = Passphrase

migration-passphrase-caption = Verschlüsselt das Backup. Zum Wiederherstellen nötig, bewahren Sie sie also sicher auf.

migration-include-credentials = Passwörter und Schlüssel einschließen

migration-include-credentials-caption = Die Passwörter und Anmeldungen Ihrer Konten, OpenPGP- und S/MIME-Schlüssel sowie Kalender- und Adressbuchpasswörter, damit nichts erneut angemeldet werden muss. Erfordert eine Passphrase.

migration-export = Sichern …

migration-restore = Wiederherstellen …

migration-restore-from = { $name } wiederherstellen

migration-restore-caption = Bereits vorhandene Konten bleiben, wie sie sind; die Einstellungen des Backups ersetzen diese.

migration-restore-settings = Einstellungen, Regeln und Listen

migration-restore-accounts = Konten

migration-restore-credentials = Passwörter und Schlüssel

migration-restore-now = Wiederherstellen

migration-working = Wird bearbeitet …

migration-other-apps = Aus einer anderen App importieren

migration-other-apps-caption = Übernimmt Konten, auf diesem Computer gespeicherte E-Mails, Adressbücher, Kalender und Aufgaben aus Thunderbird, Apple Mail, Outlook (PST-Dateien), Outlook für Mac (.olm-Archive), Evolution und KMail, E-Mails, Kontakte, Kalender und Aufgaben aus einem Google-Takeout-Download sowie die Filter von Thunderbird, Evolution und KMail und die OpenPGP-Schlüssel von Thunderbird. In der anderen App wird nichts geändert.

migration-scan = Nach E-Mail-Apps suchen

migration-looking = Wird gesucht …

migration-choose = Ordner oder Datei wählen …

migration-nothing-found = Es wurden keine Profile von Thunderbird, Apple Mail, Outlook, Evolution oder KMail gefunden. Wählen Sie stattdessen einen Profilordner, eine PST- oder .olm-Datei, einen Google-Takeout-Download oder E-Mail-Dateien zum Importieren.

migration-set-up = Einrichten …

migration-account-added = Hinzugefügt

migration-mailboxes = Auf diesem Computer gespeicherte Postfächer

migration-mailboxes-caption = Jedes kommt in den gleichnamigen Ordner auf dem Server (Posteingang, Gesendet, Papierkorb und Ähnliche in ihre eigenen), der Rest in „Importiert“.

migration-mailboxes-local-caption = Jedes kommt in einen gleichnamigen Ordner in „Importiert“ in den lokalen Ordnern, in derselben Struktur wie in der anderen App.

migration-messages = { $count ->
        [one] 1 Nachricht
       *[other] { $count } Nachrichten
    }

migration-size = { $size } MB

migration-toggle-all = Alle oder keine auswählen

migration-into = In

migration-into-caption = Wo die importierten E-Mails gespeichert werden: auf dem Server eines Kontos oder in den lokalen Ordnern auf diesem Computer, die zu keinem Konto gehören.

migration-into-local-folders = Lokale Ordner

migration-import-mail = E-Mails importieren

migration-importing = Postfach { $at } von { $total } wird importiert …

migration-stop = Anhalten

migration-choose-account = Wählen Sie ein Konto oder die lokalen Ordner, in die die E-Mails importiert werden sollen.

migration-choose-mailboxes = Wählen Sie mindestens ein zu importierendes Postfach.

migration-contacts = { $count ->
        [one] 1 Kontakt
       *[other] { $count } Kontakte
    }

migration-import-contacts = Kontakte importieren

migration-contacts-imported = { $count ->
        [one] 1 Kontakt importiert.
       *[other] { $count } Kontakte importiert.
    }

migration-calendars = { $events ->
        [one] 1 Termin
       *[other] { $events } Termine
    } und { $tasks ->
        [one] 1 Aufgabe
       *[other] { $tasks } Aufgaben
    }

migration-where-new-ones-go = Wohin neue kommen

migration-events-into = Termine in

migration-events-into-caption = Der Kalender, in den die Termine kommen. Ein bereits vorhandener Termin wird ersetzt, sodass ein erneuter Import nichts doppelt hinzufügt; niemand erhält Einladungen.

migration-tasks-into = Aufgaben in

migration-tasks-into-caption = Die Aufgabenliste, in die die Aufgaben kommen; erledigte kommen zu „Erledigt“.

migration-import-calendars = Kalender importieren

migration-importing-calendar = Kalender { $at } von { $total } wird importiert …

migration-rules = { $count ->
        [one] 1 Filter als Regel
       *[other] { $count } Filter als Regeln
    }

migration-import-rules = Filter importieren

migration-keys = OpenPGP-Schlüssel: { $own ->
        [one] 1 eigener
       *[other] { $own } eigene
    } und { $others ->
        [one] 1 von anderen Personen
       *[other] { $others } von anderen Personen
    }

migration-keys-caption = Ihre Schlüssel und die Schlüssel der Personen, denen Sie schreiben. Von Thunderbird akzeptierten Schlüsseln wird vertraut; andere werden als nicht verifiziert gespeichert.

migration-keys-caption-protected = Ihre Schlüssel werden mit der Passphrase geöffnet, die Thunderbird für sie speichert. Wenn Thunderbird nach einem Hauptpasswort fragt oder ein Schlüssel eine eigene Passphrase hat, geben Sie es hier ein.

migration-key-password = Hauptpasswort oder Passphrase

migration-import-keys = Schlüssel importieren

migration-keys-imported = { $own ->
        [one] 1 Ihrer Schlüssel
       *[other] { $own } Ihrer Schlüssel
    } und { $others ->
        [one] 1 Schlüssel anderer Personen
       *[other] { $others } Schlüssel anderer Personen
    } importiert.

migration-keys-undecided = { $count ->
        [one] 1 wurde in Thunderbird noch nicht akzeptiert und wird als nicht verifiziert gespeichert.
       *[other] { $count } wurden in Thunderbird noch nicht akzeptiert und werden als nicht verifiziert gespeichert.
    }

migration-keys-rejected = { $count ->
        [one] 1 in Thunderbird abgelehnter Schlüssel wurde ausgelassen.
       *[other] { $count } in Thunderbird abgelehnte Schlüssel wurden ausgelassen.
    }

migration-keys-need-primary-password = { $count ->
        [one] 1 Ihrer Schlüssel braucht das Hauptpasswort von Thunderbird: Geben Sie es ein und importieren Sie dann erneut.
       *[other] { $count } Ihrer Schlüssel brauchen das Hauptpasswort von Thunderbird: Geben Sie es ein und importieren Sie dann erneut.
    }

migration-keys-locked = { $count ->
        [one] 1 Ihrer Schlüssel hat eine eigene Passphrase: Geben Sie sie ein und importieren Sie dann erneut.
       *[other] { $count } Ihrer Schlüssel haben eigene Passphrasen: Geben Sie sie einzeln ein und importieren Sie nach jeder erneut.
    }

migration-keys-unreadable = { $count ->
        [one] 1 Schlüssel konnte nicht gelesen werden.
       *[other] { $count } Schlüssel konnten nicht gelesen werden.
    }

migration-settings-sync = Einstellungssynchronisierung

migration-sync-caption = Hält die Einstellungen von Picacho auf jedem Ihrer Computer gleich, über eines Ihrer Konten: Sie werden privat auf dessen Server gespeichert, wo nur Ihr Picacho sie liest.

migration-sync-through = Einstellungen synchronisieren über

migration-sync-through-caption = Wählen Sie auf jedem Computer dasselbe Konto.

migration-sync-off-choice = Aus

migration-sync-appearance = Erscheinungsbild

migration-sync-appearance-caption = Hell oder dunkel, Design und Akzent, Bewegung und Kontrast, Symbolleisten und Textgröße.

migration-sync-reading = Lesen & Datenschutz

migration-sync-reading-caption = Sprache, Sortierung, Linkbereinigung und Warnungen, Absenderlogos, vertrauenswürdige Websites, Lesestandards und Druckoptionen.

migration-sync-organizing = Regeln & Posteingangskontrolle

migration-sync-organizing-caption = Regeln, blockierte Absender, gespeicherte Suchen, VIPs, der Filter für neue Absender, Posteingangskategorien und In-Kontakt-bleiben-Erinnerungen.

migration-sync-last = Zuletzt synchronisiert { $when }

migration-sync-not-yet = Noch nicht synchronisiert

migration-sync-now = Jetzt synchronisieren

migration-sync-on = Die Einstellungssynchronisierung ist an.

migration-sync-off = Die Einstellungssynchronisierung ist aus.

migration-synced = Einstellungen synchronisiert.

migration-sync-encryption = Verschlüsselung

migration-sync-encryption-off-caption = Legen Sie eine Passphrase fest, um synchronisierte Einstellungen auf diesem Computer zu verschlüsseln, bevor sie den Server erreichen. Dann können auch Arbeitsbereiche, Ordnerbereinigungsregeln, das von der lokalen KI Gelernte und der Junk-Filter synchronisiert werden. Verwenden Sie auf jedem Computer dieselbe Passphrase: Sie kann nicht wiederhergestellt werden.

migration-sync-encryption-on-caption = Synchronisierte Einstellungen werden auf diesem Computer mit Ihrer Passphrase verschlüsselt: Der Server speichert nur, was er nicht lesen kann. Verwenden Sie auf jedem Computer dieselbe Passphrase.

migration-sync-passphrase = Synchronisierungs-Passphrase

migration-sync-encrypt = Verschlüsseln

migration-sync-change-passphrase = Passphrase ändern

migration-sync-turn-off-encryption = Verschlüsselung ausschalten

migration-sync-encrypted = Die Einstellungssynchronisierung ist verschlüsselt.

migration-sync-passphrase-changed = Die Synchronisierungs-Passphrase wurde geändert. Geben Sie die neue auf Ihren anderen Computern ein.

migration-sync-unencrypted = Die Einstellungssynchronisierung ist auf diesem Computer nicht mehr verschlüsselt.

migration-sync-workspaces = Arbeitsbereiche

migration-sync-workspaces-caption = Arbeitsbereiche, ihre Konten (nach Adresse), Kalender, Benachrichtigungen und Zeitpläne.

migration-sync-cleanup = Aufräumregeln

migration-sync-cleanup-caption = Ordnerbereinigungsregeln, das Leeren von Papierkorb und Spam beim Schließen und die Archivierung nach Datum.

migration-sync-local-ai = Lernen der lokalen KI

migration-sync-local-ai-caption = Wie Sie E-Mails in Posteingangskategorien sortiert haben, und die vorgeschlagenen Antworten, die Sie gewählt oder abgelehnt haben.

migration-sync-junk = Junk-Filter

migration-sync-junk-caption = Die Einstellungen des Junk-Filters und die E-Mails, die Sie als Junk markiert haben oder nicht: Jeder Computer lernt aus seiner eigenen Kopie.

migration-sync-notebooks = Notizbücher

migration-sync-notebooks-caption = Die Notizbücher auf diesem Computer und ihre Notizen, die neuesten zuerst, so viele wie passen (2 MB komprimiert). Notizbücher auf CalDAV-Servern haben ihren Server.

migration-sync-notebooks-left-out = { $count ->
        [one] Die Notizbücher auf diesem Computer und ihre Notizen. 1 ältere Notiz passt nicht (2 MB komprimiert) und bleibt auf diesem Computer.
       *[other] Die Notizbücher auf diesem Computer und ihre Notizen. { $count } ältere Notizen passen nicht (2 MB komprimiert) und bleiben auf diesem Computer.
    }

migration-storage = Speicher

migration-maildir = Heruntergeladene E-Mails als Maildir-Dateien speichern

migration-maildir-caption = Jede Nachricht wird als Datei in einem Maildir-Ordner gespeichert, den mutt, notmuch und Backup-Werkzeuge lesen, statt in der Datenbank von Picacho. Suche und Listen von Picacho funktionieren genauso.

migration-maildir-on = Heruntergeladene E-Mails werden jetzt als Maildir-Dateien gespeichert.

migration-maildir-off = Heruntergeladene E-Mails werden jetzt in der Datenbank gespeichert.

migration-maildir-moving-out = { $count ->
        [one] 1 Nachricht wird
       *[other] { $count } Nachrichten werden
    } in Maildir-Dateien verschoben …

migration-maildir-moving-in = { $count ->
        [one] 1 Nachricht wird
       *[other] { $count } Nachrichten werden
    } zurück in die Datenbank verschoben …

migration-maildir-kept = { $count ->
        [one] 1 Nachricht wird als Maildir-Datei gespeichert.
       *[other] { $count } Nachrichten werden als Maildir-Dateien gespeichert.
    }

migration-maildir-in-database = Heruntergeladene E-Mails werden in der Datenbank von Picacho gespeichert.

migration-show-folder = Ordner anzeigen

migration-restore-or-import = Ein Backup wiederherstellen oder aus einer anderen App importieren

manage-archive-folder-name = Picacho-Archiv

manage-archive-calendar = Kalender

manage-archive-untitled-note = Notiz ohne Titel

manage-archive-readme = Dieses Archiv wurde von Picacho erstellt. E-Mails liegen in „Mail“, ein Ordner pro Konto, jeder E-Mail-Ordner eine mbox-Datei (seine Unterordner in einem gleichnamigen Ordner daneben), die Thunderbird, Apple Mail, mutt und Picacho importieren können. „Local Folders“ enthält die auf diesem Computer gespeicherten E-Mails, auf dieselbe Weise. Kalender und Aufgaben sind iCalendar-Dateien (.ics), Kontakte sind vCard-Dateien (.vcf), und Notizen sind iCalendar-Journaldateien und Markdown-Dateien. „settings.picacho-backup“ stellt die Einstellungen und Konten unter Einstellungen → Backup & Synchronisierung wieder her. „manifest.json“ sagt, was wo liegt.

manage-archive-made = { $messages ->
        [one] 1 Nachricht
       *[other] { $messages } Nachrichten
    } in { $mailboxes ->
        [one] 1 Postfach
       *[other] { $mailboxes } Postfächern
    }, { $events ->
        [one] 1 Termin oder Aufgabe
       *[other] { $events } Termine und Aufgaben
    }, { $contacts ->
        [one] 1 Kontakt
       *[other] { $contacts } Kontakte
    } und { $notes ->
        [one] 1 Notiz
       *[other] { $notes } Notizen
    } archiviert.

manage-archive-left-out = { $count ->
        [one] 1 Nachricht konnte nicht gelesen werden und wurde ausgelassen.
       *[other] { $count } Nachrichten konnten nicht gelesen werden und wurden ausgelassen.
    }

manage-archive-not-listed = { $count ->
        [one] Der Server konnte 1 Nachricht nicht auflisten, die nicht im Archiv ist.
       *[other] Die Server konnten { $count } Nachrichten nicht auflisten, die nicht im Archiv sind.
    }

manage-archive-offline = { $count ->
        [one] Der Server von 1 Konto war nicht erreichbar: Die E-Mails auf diesem Computer wurden archiviert.
       *[other] Die Server von { $count } Konten waren nicht erreichbar: Die E-Mails auf diesem Computer wurden archiviert.
    }

manage-archive-not-sealed-archive = Dies ist kein verschlüsseltes Picacho-Archiv.

manage-archive-damaged = Dieses Archiv ist beschädigt oder unvollständig.

manage-archive-newer-version = Dieses Archiv wurde von einem neueren Picacho ({ $version }) erstellt. Aktualisieren Sie Picacho, um es zu öffnen.

manage-archive-needs-passphrase = Geben Sie zuerst die Passphrase des Archivs unter „Passphrase“ ein.

manage-archive-wrong-passphrase = Diese Passphrase öffnet dieses Archiv nicht.

manage-backup-schedule-off = Aus

manage-backup-schedule-daily = Täglich

manage-backup-schedule-weekly = Wöchentlich

manage-backup-schedule-settings = Einstellungen und Konten

manage-backup-schedule-everything = Alles

manage-backup-schedule-needs-passphrase = Geplante Backups sind verschlüsselt: Speichern Sie zuerst eine Passphrase dafür.

manage-backup-schedule-choose-folder = Wählen Sie einen Ordner für die Backups.

manage-backup-schedule-folder-unwritable = In den Ordner der Backups kann nicht geschrieben werden.

manage-backup-schedule-no-cloud = Es ist kein Cloudspeicher eingerichtet. Richten Sie einen unter Einstellungen → Verfassen → Große Anhänge ein.

manage-backup-schedule-cloud-unsupported = Dieser Cloudspeicher kann auf diesem Gerät nicht verwendet werden.

migration-archive = Vollständiges Archiv

migration-archive-caption = Alles in einer ZIP-Datei: alle E-Mails Ihrer Konten in jedem Ordner, in ihrer Struktur, mit den Anhängen, lokale Ordner, Kalender und Aufgaben, Kontakte, Notizen und Einstellungen. Noch nicht heruntergeladene E-Mails werden dafür heruntergeladen und nach dem Schreiben wieder freigegeben. Mit einer Passphrase wird das Archiv verschlüsselt und öffnet sich hier wieder zu seiner ZIP-Datei.

migration-archive-export = Archiv exportieren …

migration-archive-open = Verschlüsseltes Archiv öffnen …

migration-archive-opened = Das Archiv wurde zu einer ZIP-Datei geöffnet.

migration-archiving = Postfach { $at } von { $total } wird archiviert …

migration-schedule = Geplante Backups

migration-schedule-caption = Picacho sichert von selbst, verschlüsselt mit der hier gespeicherten Passphrase, solange es geöffnet ist oder im Hintergrund läuft, und behält die neuesten Backups.

migration-schedule-how-often = Wie oft

migration-schedule-what = Was

migration-schedule-settings-caption = Einstellungen, Regeln, Signaturen, die hier gespeicherten Kontakte und Kalender sowie Konten: klein und schnell.

migration-schedule-everything-caption = Ein vollständiges Archiv: alle E-Mails, Kalender, Kontakte, Notizen und Einstellungen. Es kann groß sein und eine Weile dauern.

migration-schedule-where = Wo

migration-schedule-folder = Ordner

migration-schedule-cloud = Cloudspeicher

migration-schedule-no-folder = Noch kein Ordner gewählt.

migration-schedule-device-folder = In Dateien › Auf meinem iPhone › Picacho › Backups.

migration-schedule-choose-folder = Ordner wählen …

migration-schedule-cloud-caption = Im Ordner „Backups“ von { $place }.

migration-schedule-cloud-none = Richten Sie zuerst einen Cloudspeicher unter Einstellungen → Verfassen → Große Anhänge ein.

migration-schedule-keep = Behalten

migration-schedule-keep-caption = Wie viele Backups behalten werden; ältere werden gelöscht.

migration-schedule-keep-all = Alle

migration-schedule-credentials-caption = Die Passwörter und Anmeldungen Ihrer Konten sowie Ihre Schlüssel, in jedem Backup.

migration-schedule-passphrase = Backup-Passphrase

migration-schedule-passphrase-kept = Eine Passphrase ist im Schlüsselbund dieses Computers gespeichert. Zum Wiederherstellen eines Backups ist sie nötig, bewahren Sie sie also auch anderswo sicher auf.

migration-schedule-passphrase-needed = Geplante Backups sind immer verschlüsselt. Speichern Sie die Passphrase, mit der sie verschlüsselt werden; zum Wiederherstellen ist sie nötig.

migration-schedule-save-passphrase = Passphrase speichern

migration-schedule-change-passphrase = Passphrase ändern

migration-schedule-forget-passphrase = Passphrase vergessen

migration-schedule-passphrase-saved = Die Passphrase ist für geplante Backups gespeichert.

migration-schedule-now = Jetzt sichern

migration-schedule-making = Wird gesichert …

migration-schedule-never = Noch kein Backup erstellt.

migration-schedule-last = Letztes Backup { $when }, nach { $place }.

migration-schedule-failed = Das Backup vom { $when } konnte nicht erstellt werden: { $error }

migration-schedule-made = Gesichert als { $name }, nach { $place }.

migration-schedule-already-running = Es wird bereits ein Backup erstellt.

migration-schedule-stopped = Das Backup wurde angehalten.
