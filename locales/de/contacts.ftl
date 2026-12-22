# Picacho auf Deutsch (übersetzt aus locales/en; dort stehen die Kommentare
# zu jeder Nachricht).

contacts-contacts = Kontakte

contacts-in-your-address-book-the-composer = { $count ->
        [0] Keine Adressen gespeichert.
        [one] { $count } Adresse gespeichert.
       *[other] { $count } Adressen gespeichert.
    }

contacts-contacts-server-carddav = Kontaktserver (CardDAV oder LDAP)

contacts-signed-in-as-read-read-again = { $how ->
        [account] { $user }, über Ihr Konto { $email } · Gelesen { $synced }
        [anonymous] Ohne Anmeldung · Gelesen { $synced }
        [kerberos] Mit Kerberos · Gelesen { $synced }
        [browser] Mit Browser angemeldet · Gelesen { $synced }
       *[password] { $user } · Gelesen { $synced }
    }

contacts-reading = Wird gelesen …

contacts-read-now = Jetzt lesen

contacts-disconnect = Trennen

contacts-new-address-book = Neues Adressbuch

contacts-make-address-book = Adressbuch erstellen

contacts-read-and-edit-your-address-books = Fastmail, iCloud, Nextcloud, Radicale oder ein anderer CardDAV-Server, oder ein LDAP-Verzeichnis wie Active Directory oder OpenLDAP.

contacts-server = Server

contacts-user-name = Benutzername

contacts-password = Passwort

contacts-client-id = Client-ID

contacts-connecting = Verbindung wird hergestellt …

contacts-connect = Verbinden

contacts-files = Dateien

contacts-vcard-files = vCard-, CSV- und LDIF-Dateien

contacts-files-hint = Der Import liest vCard- (2.1, 3.0 und 4.0), CSV- (von Google, Outlook oder Thunderbird) und LDIF-Dateien.

contacts-import = Importieren …

contacts-export = Exportieren …

contacts-export-csv = CSV exportieren …

contacts-export-ldif = LDIF exportieren …

contacts-remove-those-on-this-computer = Die auf diesem Gerät entfernen

contacts-read-contacts = { $n ->
        [one] { $n } Kontakt gelesen
       *[other] { $n } Kontakte gelesen
    }

contacts-import-2 = Importieren

contacts-imported-contacts = { $n ->
        [one] { $n } Kontakt importiert
       *[other] { $n } Kontakte importiert
    }

contacts-contacts-vcf = Kontakte.vcf

contacts-contacts-csv = Kontakte.csv

contacts-contacts-ldif = Kontakte.ldif

contacts-exported-contacts = { $n ->
        [one] { $n } Kontakt exportiert
       *[other] { $n } Kontakte exportiert
    }

contacts-read-contacts-from = { $n ->
        [one] { $n } Kontakt von { $email } gelesen
       *[other] { $n } Kontakte von { $email } gelesen
    }

contacts-the-server-has-no-one-else = Der Server hat niemand anderen unter diesem Namen.

contacts-found-1-more-on-the-server = 1 weitere Person auf dem Server gefunden

contacts-found-more-on-the-server = { $n } weitere auf dem Server gefunden

contacts-write-the-new-name-in-the = Schreiben Sie zuerst den neuen Namen in das Feld.

contacts-renamed-the-address-book = Adressbuch in { $name } umbenannt

contacts-deleted-the-address-book = Adressbuch gelöscht

contacts-made-the-address-book = Adressbuch { $name } erstellt

contacts-saved = { $name } gespeichert

contacts-address-books = Adressbücher

contacts-rename-or-delete-the-servers-address = Die Adressbücher des Servers umbenennen oder löschen.

contacts-show = Anzeigen

contacts-new-contacts-go-here = { $name } (neue Kontakte kommen hierher)

contacts-rename = Umbenennen

contacts-delete = Löschen

contacts-the-server-keeps-mb-of-yours = { $used } MB belegt, { $left } MB frei.

contacts-rename-uses-the-name-written-in = „Umbenennen“ verwendet den Namen im Feld oben.

contacts-new-contact = Neuer Kontakt

contacts-edit-contact = Kontakt bearbeiten

contacts-new-contact-2 = Neuer Kontakt

contacts-edit-contact-2 = Kontakt bearbeiten

contacts-name = Name

contacts-email-addresses = E-Mail-Adressen

contacts-phone-numbers = Telefonnummern

contacts-organization = Organisation

contacts-note = Notiz

contacts-postal-addresses = Postanschriften

contacts-birthday = Geburtstag

contacts-job-title = Position

contacts-nicknames = Spitznamen

contacts-web-and-chat = Web und Chat

contacts-anniversary = Jahrestag

contacts-members-makes-it-a-group = Mitglieder (macht daraus eine Gruppe)

contacts-saved-to-your-contacts-server = Auf Ihrem Kontaktserver gespeichert.

contacts-saved-on-this-computer = Auf diesem Gerät gespeichert.

contacts-save = Speichern

contacts-cancel = Abbrechen

contacts-no-contacts-yet = Noch keine Kontakte.

contacts-no-one-matches = Niemand passt.

contacts-search-the-server = Server durchsuchen

contacts-people = Personen

contacts-showing-200-of-type-to-narrow = 200 von { $total } werden angezeigt. Tippen Sie, um sie einzugrenzen.

contacts-never = nie

contacts-more-address-books = Weitere Adressbücher

contacts-add-another-account = Fügen Sie die Kontakte eines anderen Kontos neben diesen hinzu: den Anbieter eines E-Mail-Kontos, so angemeldet, wie es bereits ist, oder einen anderen Kontaktserver.

contacts-add-address-books = Adressbücher hinzufügen

contacts-address-book-removed = Adressbuch entfernt

contacts-remove = Entfernen

contacts-source-caption = { $kind ->
        [google] Google Kontakte · Gelesen { $synced }
        [proton] Proton Kontakte · Gelesen { $synced }
        [exchange] Exchange · Gelesen { $synced }
        [jmap] JMAP · Gelesen { $synced }
        [ldap] Verzeichnis (LDAP) · Gelesen { $synced }
       *[carddav] CardDAV · Gelesen { $synced }
    }

contacts-delete-address-book-title = Adressbuch löschen?

contacts-delete-address-book-body = „{ $name }“ und alle Kontakte darin werden vom Server gelöscht. Das kann nicht rückgängig gemacht werden.

contacts-delete-contact-title = Kontakt löschen?

contacts-delete-contact-body = „{ $name }“ wird aus Ihren Kontakten gelöscht. Das kann nicht rückgängig gemacht werden.

contacts-server-disconnected = Kontaktserver getrennt

contacts-imported-removed = Importierte Kontakte entfernt

contacts-contact-deleted = Kontakt gelöscht

contacts-contacts-settings = Kontakteinstellungen

contacts-optional = Optional

contacts-pronouns = Pronomen

contacts-grammatical-gender = Grammatisches Geschlecht

contacts-gender-placeholder = feminin, maskulin, neutral, utrum … (optional)

contacts-grammatical-gender-is-one-of = Das grammatische Geschlecht ist eines von animate, common, feminine, inanimate, masculine oder neuter.

contacts-language = Sprache

contacts-language-placeholder = en, de-CH … (optional)

contacts-contact-uris = Kontaktformulare

contacts-social-profiles = Soziale Profile

contacts-birthplace = Geburtsort

contacts-place-of-death = Sterbeort

contacts-date-of-death = Sterbedatum

contacts-address-book = Adressbuch

contacts-all-address-books = Alle

contacts-duplicates = Duplikate

contacts-duplicates-title = Doppelte Kontakte

contacts-duplicates-hint = Findet Personen, die mehr als einmal gespeichert sind, anhand einer gemeinsamen E-Mail-Adresse, Telefonnummer oder eines vollständigen Namens, in allen Adressbüchern.

contacts-find-duplicates = Duplikate suchen

contacts-no-duplicates = Niemand ist doppelt gespeichert.

contacts-duplicates-found = { $n ->
        [one] 1 Person ist mehr als einmal gespeichert. Sie wird in die zuerst angezeigte Karte zusammengeführt.
       *[other] { $n } Personen sind mehr als einmal gespeichert. Jede wird in die zuerst angezeigte Karte zusammengeführt.
    }

contacts-duplicates-close = Fertig

contacts-merge = Zusammenführen

contacts-merge-all = Alle zusammenführen

contacts-merge-all-title = Alle Duplikate zusammenführen?

contacts-merge-all-body = { $n ->
        [one] Die Karten von 1 Person werden zu einer Karte, und die anderen werden gelöscht.
       *[other] Die Karten von { $n } Personen werden jeweils zu einer Karte, und die anderen werden gelöscht.
    }

contacts-merged = { $n ->
        [one] In { $name } zusammengeführt
       *[other] { $n } Karten in { $name } zusammengeführt
    }

contacts-merged-all = { $n ->
        [one] Die Karten von 1 Person zusammengeführt
       *[other] Die Karten von { $n } Personen zusammengeführt
    }

contacts-ldap-hint = Für ein Verzeichnis: ldaps://ldap.example.com/dc=example,dc=com (oder ldap://, das StartTLS verwendet), oder ldap:///dc=example,dc=com, um seine Server im DNS zu finden. Melden Sie sich als DN oder user@domain an, mit Kerberos, oder mit keinem von beiden, um es ohne Anmeldung zu lesen.

contacts-ldap-kept-offline = Auf diesem Gerät gespeicherte Personen

contacts-ldap-kept-offline-hint = Die Personen des Verzeichnisses mit einer Adresse, für Vorschläge beim Tippen. Durchsuchen Sie es nach allen anderen.

contacts-ldap-search-only = Nur suchen

contacts-ldap-people = { $n }

contacts-ldap-kerberos = Mit Kerberos anmelden

contacts-ldap-kerberos-hint = Für ein Verzeichnis: verwendet das Kerberos-Ticket dieses Computers (kinit oder eine Windows-Domänenanmeldung) statt eines Passworts.

contacts-ldap-live = Beim Tippen nachschlagen

contacts-ldap-live-hint = Das Verzeichnis beim Eingeben von Empfängern nach Personen fragen, neben den auf diesem Gerät gespeicherten.

contacts-ldap-live-on = Das Verzeichnis wird beim Tippen gefragt.

contacts-ldap-live-off = Das Verzeichnis wird beim Tippen nicht mehr gefragt.

contacts-ldap-signed-in-as = Angemeldet als { $who }

contacts-ldap-signed-in-as-no-one = Das Verzeichnis behandelt Sie als anonymen Benutzer.

contacts-ldap-password = Verzeichnispasswort

contacts-ldap-password-hint = Ändert es im Verzeichnis, für alles, was es verwendet.

contacts-ldap-change-password = Passwort ändern

contacts-ldap-current-password = Aktuelles Passwort

contacts-ldap-new-password = Neues Passwort

contacts-ldap-new-password-again = Neues Passwort wiederholen

contacts-ldap-passwords-differ = Die neuen Passwörter stimmen nicht überein.

contacts-ldap-password-changed = Passwort geändert

contacts-ldap-password-not-saved = Das Passwort wurde geändert, aber dieses Gerät konnte es nicht speichern. Notieren Sie es: Picacho vergisst es beim Beenden. { $error }

contacts-ldap-password-not-saved-for = Das neue Passwort konnte für { $directory } mit derselben Anmeldung nicht gespeichert werden. Notieren Sie es: Picacho vergisst es beim Beenden. { $error }

contacts-ldap-password-chosen = Das Verzeichnis hat ein anderes Passwort gewählt

contacts-ldap-password-chosen-hint = Das ist jetzt Ihr Passwort. Es wird nur hier angezeigt.

contacts-ldap-password-copy = Kopieren

contacts-ldap-password-done = Fertig

crm-people = Personen
crm-companies = Firmen
crm-keep-in-touch = In Kontakt bleiben
crm-keep-in-touch-due = In Kontakt bleiben · { $count } fällig
crm-cadence-7 = Wöchentlich
crm-cadence-14 = Alle 2 Wochen
crm-cadence-30 = Monatlich
crm-cadence-90 = Alle 3 Monate
crm-cadence-180 = Alle 6 Monate
crm-cadence-365 = Jährlich
crm-cadence-other = { $days ->
        [one] Täglich
       *[other] Alle { $days } Tage
    }
crm-off = Aus
crm-never-written = Noch nicht angeschrieben
crm-last-written = { $days ->
        [0] Zuletzt heute angeschrieben
        [1] Zuletzt gestern angeschrieben
       *[other] Zuletzt vor { $days } Tagen angeschrieben
    }
crm-due-today = Heute fällig
crm-overdue = { $days ->
        [one] { $days } Tag überfällig
       *[other] { $days } Tage überfällig
    }
crm-due-in = { $days ->
        [one] Fällig in { $days } Tag
       *[other] Fällig in { $days } Tagen
    }
crm-snooze = Eine Woche zurückstellen
crm-done = Als kontaktiert markieren
crm-stop = Nicht mehr in Kontakt bleiben
crm-keep-in-touch-empty = Noch niemand. Lege bei einem Kontakt fest, wie oft du dich meldest.
crm-no-companies = Noch keine Firmen. Gib eine Domain ein, um eine zu öffnen.
crm-open-domain = { $domain } öffnen
crm-people-count = { $count ->
        [one] { $count } Person
       *[other] { $count } Personen
    }
crm-everyone-at = Alle bei { $domain }
crm-all-companies = Alle Firmen
crm-conversations = Unterhaltungen
crm-meetings = Termine
crm-company-no-people = Noch niemand
crm-company-no-mail = Keine E-Mails mit ihnen
crm-company-no-attachments = Keine geteilten Anhänge
crm-company-no-meetings = Keine Termine mit ihnen

contacts-export-vcard21 = vCard 2.1 exportieren …

contacts-labels-hint = Beginnen Sie eine Zeile mit einer Bezeichnung, um sie zuzuordnen: work: …, home: …, cell: …, pref: … für die zuerst verwendete.

contacts-alt-names = Name in anderen Sprachen

contacts-alt-name-placeholder = sv: Ana Ek

contacts-alt-name-invalid = Schreiben Sie vor den Namen einen Sprachcode, etwa sv: { $text }

contacts-role = Funktion

contacts-sex = Geschlecht

contacts-sex-placeholder = M, F, O, N oder U; dann eigene Worte (optional)

contacts-categories = Schlagwörter

contacts-category-placeholder = Schlagwort

contacts-langs = Gesprochene Sprachen

contacts-language-invalid = { $text } ist kein Sprachcode wie en oder de-CH.

contacts-tz = Zeitzone

contacts-tz-placeholder = Europe/Stockholm oder +01:00 (optional)

contacts-geo = Position

contacts-geo-placeholder = 59.33, 18.07 (optional)

contacts-geo-invalid = Schreiben Sie die Position als Breitengrad, Längengrad.

contacts-keys = Schlüssel und Zertifikate

contacts-key-placeholder = Wo sein Schlüssel liegt: https://…

contacts-key-openpgp = OpenPGP-Schlüssel { $id }

contacts-key-smime = S/MIME-Zertifikat { $id }

contacts-key-other = Schlüssel

contacts-key-invalid = { $text } ist weder ein hier gespeicherter Schlüssel noch eine Adresse.

contacts-cal-uris = Kalender

contacts-fb-urls = Frei/Beschäftigt-Zeiten

contacts-cal-adr-uris = Wohin Einladungen gehen

contacts-address-placeholder = https://…

contacts-invitations-placeholder = name@example.com

contacts-address-invalid = { $text } ist keine Adresse.

contacts-expertise = Fachgebiete

contacts-expertise-placeholder = expert: Chemie (beginner, average oder expert)

contacts-hobbies = Hobbys

contacts-hobby-placeholder = high: Segeln (high, medium oder low)

contacts-interests = Interessen

contacts-interest-placeholder = medium: Jazz (high, medium oder low)

contacts-directories = Verzeichnisse

contacts-logo = Logo

contacts-sound = Ton

contacts-media-placeholder = Seine Adresse: https://…

contacts-embedded-image = Bild in der Karte gespeichert, { $size } KB

contacts-embedded-sound = Ton in der Karte gespeichert, { $size } KB

contacts-media-invalid = { $text } ist weder hier gespeichert noch eine Adresse.

contacts-pgp = Verschlüsselung über Proton

contacts-pgp-encrypt = Nachrichten an diese Person verschlüsseln

contacts-pgp-sign = Nachrichten an diese Person signieren

contacts-pgp-scheme = Format

contacts-pgp-default = Proton-Standard

contacts-pgp-always = Immer

contacts-pgp-never = Nie

contacts-pgp-mime = PGP/MIME

contacts-pgp-inline = Inline

contacts-pgp-pinned = Für diese Person ist ein öffentlicher Schlüssel festgehalten.

contacts-pgp-pins = Beim Verschlüsseln wird der öffentliche Schlüssel festgehalten, den Picacho von dieser Person hat.

contacts-pgp-for = Einstellungen für

contacts-pgp-all = Alle Adressen

contacts-pgp-mime-type = Senden als

contacts-pgp-mime-type-caption = Gilt, wenn Post an diese Person weder signiert noch verschlüsselt ist.

contacts-pgp-plain = Nur Text

contacts-pgp-html = HTML

contacts-tuta-shares-lists = Tuta teilt Kontaktlisten mit anderen Tuta-Nutzern, nicht Ihre Kontakte.

contacts-tuta-list-invitations = Mit Ihnen geteilte Kontaktlisten

contacts-tuta-list-accepted = Kontaktliste hinzugefügt.

contacts-write-the-servers-address = Geben Sie zuerst die Adresse des Servers ein.

contacts-sign-in-with-browser = Mit Browser anmelden
