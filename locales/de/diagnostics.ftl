# Picacho auf Deutsch (übersetzt aus locales/en; dort stehen die Kommentare
# zu jeder Nachricht).

diagnostics-title = Synchronisationsdiagnose
diagnostics-intro = Wie die Verbindungen von Picacho zu den Servern jedes Kontos verliefen: was die Server nach eigener Angabe können (und die RFCs, die das festlegen), wie die Verbindungen gesichert waren und wie die letzten Synchronisationen verliefen.
diagnostics-no-accounts = Fügen Sie ein Konto hinzu, um seine Diagnose zu sehen.
diagnostics-loading = Wird geladen …
diagnostics-refresh = Aktualisieren
diagnostics-copy-summary = Zusammenfassung kopieren
diagnostics-summary-copied = Zusammenfassung kopiert, ohne Passwörter, Tokens oder Ihre Adressen
diagnostics-overview = Überblick
diagnostics-provider = Anbieter
diagnostics-sign-in = Anmeldung
diagnostics-sign-in-password = Passwort
diagnostics-sign-in-oauth = Anmeldung im Browser (OAuth)
diagnostics-sign-in-kerberos = Kerberos
diagnostics-sign-in-certificate = Client-Zertifikat
diagnostics-sign-in-app-password = App-Passwort
diagnostics-last-success = Letzte erfolgreiche Synchronisation
diagnostics-never = Nie
diagnostics-last-error = Letzter Fehler
diagnostics-none = Keiner
diagnostics-runs = Letzte Synchronisationen und Sendungen
diagnostics-failures = Fehlgeschlagen
diagnostics-failing-now = Nacheinander fehlgeschlagen
diagnostics-median = Übliche Synchronisationsdauer
diagnostics-slowest = Langsamste Synchronisation
diagnostics-servers = Server
diagnostics-role-incoming = Eingehende E-Mails
diagnostics-role-outgoing = Ausgehende E-Mails
diagnostics-role-api = E-Mail-API
diagnostics-role-identity = Ausgehende E-Mails für { $address }
diagnostics-role-other = Ebenfalls erreicht
diagnostics-security-tls = TLS
diagnostics-security-starttls = STARTTLS
diagnostics-last-connection = Letzte Verbindung
diagnostics-not-connected-yet = Noch keine Verbindung gesehen. Sie wird beim nächsten Verbinden von Picacho erfasst.
diagnostics-handshake-failed = Der TLS-Handshake ist fehlgeschlagen: { $error }
diagnostics-verified = Zertifikat überprüft
diagnostics-by-exception = Durch eine Zertifikatsausnahme akzeptiert
diagnostics-client-certificate = Ihr Client-Zertifikat wurde vorgelegt
diagnostics-seen = Gesehen am { $when }
diagnostics-certificate = Zertifikat
diagnostics-issued-by = Ausgestellt von { $issuer }
diagnostics-valid-until = Gültig bis { $date }
diagnostics-expired = Abgelaufen am { $date }
diagnostics-capabilities = Fähigkeiten
diagnostics-not-heard-yet = Noch nicht bekannt. Sie werden bei der nächsten Anmeldung von Picacho erfasst.
diagnostics-sasl = Angebotene Anmeldeverfahren
diagnostics-detail-greeting = Begrüßung
diagnostics-detail-before-sign-in = Nur vor der Anmeldung
diagnostics-detail-software = Server-Software
diagnostics-detail-push = Push
diagnostics-recent-syncs = Letzte Synchronisationen
diagnostics-no-runs = Noch keine Synchronisationen erfasst.
diagnostics-run-sync = Synchronisation
diagnostics-run-send = Senden
diagnostics-run-ok = Erledigt
diagnostics-run-retried = zweimal versucht
diagnostics-checks = Sicherheitsprüfungen
diagnostics-checks-caption = Verbindet sich mit jedem Server, um sein TLS und sein Zertifikat zu prüfen, und fragt im DNS nach seinen DANE-Einträgen sowie den MX-, MTA-STS- und TLS-RPT-Einträgen Ihrer E-Mail-Domain. Es wird nur gesendet, was dafür nötig ist: kein Passwort und keine E-Mails.
diagnostics-run-checks = Prüfen
diagnostics-checking = Wird geprüft …
diagnostics-checked-at = Geprüft am { $when }
diagnostics-refused = Abgelehnt: { $error }
diagnostics-problems = Probleme
diagnostics-chain = Vom Server gezeigte Zertifikate
diagnostics-dnssec-secure = Mit DNSSEC signiert
diagnostics-dnssec-insecure = Nicht mit DNSSEC signiert
diagnostics-dnssec-bogus = DNSSEC-Validierung fehlgeschlagen
diagnostics-dane-none = Keine TLSA-Einträge
diagnostics-dane-unsigned = TLSA-Einträge vorhanden, aber nicht mit DNSSEC signiert, daher zählen sie nicht
diagnostics-dane-bogus = Die TLSA-Einträge bestehen die DNSSEC-Validierung nicht
diagnostics-dane-matched = Passt zum Zertifikat des Servers ({ $record })
diagnostics-dane-mismatch = Kein TLSA-Eintrag passt zum Zertifikat des Servers
diagnostics-dane-unusable = Keiner der TLSA-Einträge ist von einer Art, die DANE festlegt
diagnostics-dane-not-compared = Das Zertifikat des Servers war zum Vergleichen nicht zu sehen
diagnostics-domain = E-Mail-Domain { $domain }
diagnostics-domain-caption = Wie andere Server Ihnen E-Mails zustellen.
diagnostics-mx = Mailserver (MX)
diagnostics-mx-none = Keine MX-Einträge
diagnostics-mta-sts-none = Keine MTA-STS-Richtlinie veröffentlicht
diagnostics-mta-sts-no-policy = Der MTA-STS-Eintrag ist veröffentlicht, aber seine Richtlinie wurde nicht gefunden
diagnostics-mta-sts-enforce = Erzwungen
diagnostics-mta-sts-testing = Nur im Test
diagnostics-mta-sts-off = Ausgeschaltet
diagnostics-mta-sts-covers-all = Die Richtlinie nennt alle MX-Hosts
diagnostics-mta-sts-uncovered = Die Richtlinie nennt diese MX-Hosts nicht: { $hosts }
diagnostics-tls-rpt-none = Fordert keine TLS-Berichte an
diagnostics-mx-dane-usable = Durch DANE geschützt
diagnostics-mx-dane-none = Keine verwendbaren DANE-Einträge
diagnostics-rejections = Kürzlich abgelehnte Zertifikate
diagnostics-export-title = Diagnosepaket
diagnostics-export-caption = Eine ZIP-Datei zum Anhängen an einen Fehlerbericht: was diese Seite für jedes Konto zeigt, Ihre durchgeführten Prüfungen und die eigenen Protokollmeldungen von Picacho. Passwörter, Tokens, Ihre Adressen und Namen, die Namen Ihrer Ordner und sämtliche E-Mails bleiben außen vor.
diagnostics-export = Bereinigtes Diagnosepaket exportieren
diagnostics-exported = Diagnosepaket gespeichert
diagnostics-clear-title = Erfasste Diagnose löschen
diagnostics-clear-caption = Vergisst die erfassten Synchronisationen jedes Kontos und was über seine Server bekannt wurde. Künftige Synchronisationen werden wieder erfasst.
diagnostics-clear-body = Die erfassten Synchronisationen jedes Kontos, seine Fehler und was über seine Server bekannt wurde, werden vergessen. Ihre E-Mails und Einstellungen bleiben unverändert.
diagnostics-clear = Löschen
diagnostics-cleared = Erfasste Diagnose gelöscht

diagnostics-health-mx-null = Nimmt keine E-Mails an (Null-MX)
diagnostics-health-spf-none = Kein SPF-Eintrag: Empfänger können nicht erkennen, welche Server im Namen dieser Domain senden dürfen
diagnostics-health-spf-lookups-ok = DNS-Abfragen: { $n } von den 10, denen Empfänger folgen
diagnostics-health-spf-lookups = DNS-Abfragen: { $n }; Empfänger folgen 10 und werten den Rest als Fehler
diagnostics-health-spf-neutral-all = Endet auf „?all“: E-Mails anderer Server sind neutral, nicht durchgefallen
diagnostics-health-spf-several = Mehr als ein SPF-Eintrag: Empfänger werten alle als Fehler
diagnostics-health-spf-ptr = Verwendet „ptr“, auf das sich Empfänger nicht verlassen sollen
diagnostics-health-spf-no-all = Kein „-all“ oder „~all“ am Ende: E-Mails anderer Server sind neutral
diagnostics-health-spf-pass-all = „+all“ lässt jeden Server bestehen
diagnostics-health-spf-missing-include = { $domain } wird eingebunden, veröffentlicht aber keinen SPF-Eintrag
diagnostics-health-spf-unknown = Empfänger können „{ $term }“ nicht lesen
diagnostics-health-dkim-none = Kein DKIM-Schlüssel gefunden (versuchte Selektoren: { $n }, aus Ihren E-Mails, deren DMARC-Berichten und gängigen)
diagnostics-health-dkim-broken = { $selector }: Der Schlüssel ist nicht lesbar
diagnostics-health-dkim-revoked = { $selector }: widerrufen (leerer Schlüssel)
diagnostics-health-dkim-testing = { $selector }: im Test (t=y), seine Signaturen gelten daher als nicht vorhanden
diagnostics-health-dkim-short = { $selector }: RSA mit { $bits } Bit ist schwach; verwenden Sie 2048
diagnostics-health-dkim-key = { $selector }: { $kind }, { $bits } Bit
diagnostics-health-dkim-reports = Berichte über fehlgeschlagene Signaturen gehen an { $to } ({ $percent } % der fehlgeschlagenen Signaturen)
diagnostics-health-dkim-reports-no-address = Der Eintrag _report._domainkey nennt keine Adresse (ra=), daher werden keine Berichte gesendet
diagnostics-health-dkim-reports-unusable = Der Eintrag _report._domainkey ist nicht lesbar oder mehrfach vorhanden, daher werden keine Berichte gesendet
diagnostics-health-dmarc-none = Keine DMARC-Richtlinie: Empfänger entscheiden allein, was mit durchgefallenen E-Mails geschieht
diagnostics-health-dmarc-invalid = Der DMARC-Eintrag nennt keine gültige Richtlinie (p=)
diagnostics-health-dmarc-policy = Richtlinie „{ $policy }“ für { $percent } % der durchgefallenen E-Mails, veröffentlicht unter { $at }
diagnostics-health-dmarc-policy-at = Richtlinie „{ $policy }“, veröffentlicht unter { $at }
diagnostics-health-dmarc-testing = Im Testmodus (t=y): Empfänger wenden eine Stufe mildere Richtlinie an
diagnostics-health-dmarc-pct = pct={ $percent } gehört nicht mehr zu DMARC: Richtlinien mit t=y testen
diagnostics-health-dmarc-monitor = „p=none“ beobachtet nur: Erhöhen Sie auf quarantine oder reject, sobald die Berichte stimmen
diagnostics-health-dmarc-no-reports = Fordert keine Sammelberichte an (rua)
diagnostics-health-dmarc-reports = Sammelberichte gehen an { $to }
diagnostics-health-dmarc-unauthorized = { $to } hat nicht zugestimmt, die Berichte dieser Domain anzunehmen, daher senden Empfänger keine dorthin
diagnostics-health-tls-rpt = Berichte gehen an { $to }
diagnostics-health-bimi-none = Kein BIMI-Eintrag
diagnostics-health-bimi-not-eligible = Logos erscheinen nur mit einer DMARC-Richtlinie quarantine oder reject für 100 % der E-Mails
diagnostics-health-bimi-location = Die Adresse des Logos muss ein HTTPS-Link auf eine SVG-Datei sein
diagnostics-health-bimi-no-certificate = Kein Markenzertifikat (a=): Gmail und Apple Mail zeigen ohne eines kein Logo
diagnostics-health-bimi-verified = Verified Mark Certificate für { $holder }, gültig bis { $until }
diagnostics-health-bimi-common = Common Mark Certificate für { $holder }, gültig bis { $until }
diagnostics-health-bimi-certificate-failed = Das Markenzertifikat ist nicht gültig: { $error }
diagnostics-health-wkd-advanced = erweiterte Methode
diagnostics-health-wkd-direct = direkte Methode
diagnostics-health-wkd-key = Stellt den Schlüssel { $fingerprint } für { $email } bereit ({ $method })
diagnostics-health-wkd-no-key = Ein Web Key Directory ist eingerichtet ({ $method }), stellt aber keinen brauchbaren Schlüssel für { $email } bereit
diagnostics-health-wkd-none = Kein Web Key Directory: Ihre Kontakte finden Ihren OpenPGP-Schlüssel nicht über Ihre Domain
diagnostics-health-dnsbl-listed = { $subject } steht auf { $list }: Empfänger, die sie nutzen, lehnen seine Mails ab oder stufen sie als Spam ein
diagnostics-health-dnsbl-clear = Nicht auf { $lists }
diagnostics-health-dnsbl-checked = Geprüft: { $subjects }
diagnostics-health-dnsbl-unusable = { $lists } hat über Ihren DNS-Server nicht richtig geantwortet und wurde nicht geprüft
diagnostics-health-dnsbl-nothing = Keine öffentlichen Adressen zu prüfen
diagnostics-tab = Synchronisationsdiagnose
diagnostics-record = Synchronisationsdiagnose aufzeichnen
diagnostics-record-caption-off = Aus: Über Ihre Server, Verbindungen und Synchronisationen wird nichts aufgezeichnet. Schalten Sie sie ein, um ab jetzt zu sehen, was Ihre Server können, wie Verbindungen gesichert waren und wie Synchronisationen verliefen, und um ein Paket für einen Fehlerbericht zu exportieren.
diagnostics-record-caption-on = Ein: Picacho zeichnet auf, wie seine Verbindungen und Synchronisationen verlaufen, nur auf diesem Computer (nie synchronisiert). Ausschalten vergisst alles Aufgezeichnete.
diagnostics-pim = Kalender und Kontakte
diagnostics-pinned = Zertifikat überprüft und angeheftet
diagnostics-run-drafts = Entwürfe
diagnostics-run-calendar = Kalender
diagnostics-run-contacts = Kontakte
diagnostics-dns-reason =
    { $code ->
        [0] Anderer Fehler
        [1] DNSSEC-Schlüsseltyp nicht unterstützt
        [2] DNSSEC-Hashtyp nicht unterstützt
        [3] Veraltete Antwort
        [4] Antwort durch eine Richtlinie ersetzt
        [5] DNSSEC konnte nicht geprüft werden
        [6] DNSSEC-Prüfung fehlgeschlagen
        [7] DNSSEC-Signatur abgelaufen
        [8] DNSSEC-Signatur noch nicht gültig
        [9] DNSSEC-Schlüssel fehlt
        [10] DNSSEC-Signaturen fehlen
        [11] DNSSEC-Schlüssel nicht für Zonen bestimmt
        [12] DNSSEC-Nachweis fehlt
        [13] Gemerkter Fehler
        [14] Server nicht bereit
        [15] Vom Betreiber des Servers gesperrt
        [16] Auf Anordnung von außen gesperrt
        [17] Von einem Filter gesperrt, den Sie gewünscht haben
        [18] Dieser Server darf nicht gefragt werden
        [19] Veraltete Antwort, dass es den Namen nicht gibt
        [20] Server nicht für die Domain zuständig
        [21] Anfrage nicht unterstützt
        [22] Die Nameserver der Domain sind nicht erreichbar
        [23] Netzwerkfehler
        [24] Die Daten der Domain sind unbrauchbar
        [25] DNSSEC-Signatur läuft ab, bevor sie gilt
        [26] Zu früh gefragt
        [27] NSEC3-Iterationszahl nicht unterstützt
        [28] Die gewünschte Richtlinie kann nicht befolgt werden
        [29] Antwort vom Server erzeugt
        [30] Ungültiger Eintragstyp
        [31] Zu viele Anfragen
        [32] Kontingent aufgebraucht
        [33] DNSSEC für die Domain ausgeschaltet
        [34] Die Domain braucht ein neueres DNS
        [35] Von einem anderen DNS-Server gesperrt
       *[other] Unbekannter Grund
    }
diagnostics-dns-says = Der DNS-Server meldet: { $reason } (Code { $code })
diagnostics-dns-says-more = Der DNS-Server meldet: { $reason } (Code { $code }), „{ $text }“

diagnostics-health-caa-none = Kein CAA-Eintrag „issuemail“: Jede Zertifizierungsstelle darf S/MIME-Zertifikate für die Adressen ausstellen

# $issuers: certificate authorities, by domain; $at: the domain whose record it is
diagnostics-health-caa-issuers = Nur { $issuers } darf S/MIME-Zertifikate für die Adressen ausstellen, laut { $at }

diagnostics-health-caa-nobody = Keine Zertifizierungsstelle darf S/MIME-Zertifikate für die Adressen ausstellen, laut { $at }
