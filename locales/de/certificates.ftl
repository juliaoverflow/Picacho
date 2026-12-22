# Picacho auf Deutsch (übersetzt aus locales/en; dort stehen die Kommentare
# zu jeder Nachricht).

trust-not-a-certificate = Dies ist kein Zertifikat, das Picacho lesen kann.

trust-no-certificates-in-file = In dieser Datei wurden keine Zertifikate gefunden (PEM, DER oder PKCS#7).

trust-too-many-in-file = Eine Datei kann höchstens { $n } Zertifikate enthalten.

trust-file-too-large = { $file } ist zu groß für eine Zertifikatsdatei.

trust-not-an-authority = „{ $name }“ ist keine Zertifizierungsstelle. Um das eigene Zertifikat eines Servers zu akzeptieren, prüfen Sie den Server unten und vertrauen Sie seinem Zertifikat.

trust-authority-expired = „{ $name }“ ist abgelaufen und kann daher für nichts bürgen.

trust-too-many-authorities = Picacho vertraut höchstens { $n } eigenen Zertifizierungsstellen.

trust-too-many-exceptions = Picacho speichert höchstens { $n } Serverausnahmen.

trust-invalid-host = Geben Sie den Namen oder die IP-Adresse des Servers ein.

trust-invalid-port = Geben Sie einen Port zwischen 1 und 65535 ein.

trust-hint-settings = um ihm zu vertrauen, siehe Einstellungen → Netzwerk → Zertifikate

trust-exception-mismatch = { $host }:{ $port } hat ein anderes Zertifikat gezeigt als das, dem Sie dafür vertraut haben (SHA-256 { $found }). Falls das Zertifikat des Servers ersetzt wurde, prüfen Sie es unter Einstellungen → Netzwerk → Zertifikate erneut.

trust-exception-unverifiable-with-client-certificate = Ihr Client-Zertifikat geht nur an einen zuvor verifizierten Server, und das per Ausnahme vertraute Zertifikat von { $host } kann nicht eigenständig verifiziert werden (es ist abgelaufen oder nicht selbstsigniert); nicht verbunden. Fordern Sie ein verifizierbares Zertifikat an oder fügen Sie die ausstellende Stelle unter Einstellungen → Netzwerk → Zertifikate hinzu.

trust-no-certificate = Der Server hat kein Zertifikat gezeigt.
trust-encrypted-hello-refused = { $host } hat die Verbindung abgelehnt, die seinen Namen verbirgt (Encrypted Client Hello).

trust-certificate-changed = { $host } hat bei einer zweiten Verbindung ein anderes Zertifikat gezeigt; versuchen Sie es erneut

trust-unknown-destination = Picacho konnte nicht feststellen, zu welchem Server diese Verbindung geht

trust-handshake-failed = Die sichere Verbindung konnte nicht aufgebaut werden: { $error }

trust-starttls-refused = Der Server hat die Verschlüsselung nicht gestartet: { $said }

trust-starttls-garbled = Die Antwort des Servers vor der Verschlüsselung war keine, die Picacho versteht.

trust-data-before-tls = Der Server hat vor Beginn der Verschlüsselung unerwartete Daten gesendet.

trust-upgrade = Verschlüsselung

trust-upgrade-none = TLS

trust-upgrade-imap = IMAP STARTTLS

trust-upgrade-pop = POP3 STLS

trust-upgrade-smtp = SMTP STARTTLS

trust-upgrade-sieve = Sieve STARTTLS

trust-upgrade-ldap = LDAP StartTLS

trust-problem-expired = Das Zertifikat ist abgelaufen.

trust-problem-not-yet-valid = Das Zertifikat ist noch nicht gültig.

trust-problem-self-signed = Das Zertifikat bürgt für sich selbst (selbstsigniert); keine vertrauenswürdige Stelle bürgt dafür.

trust-problem-unknown-issuer = Das Zertifikat wurde von einer nicht vertrauenswürdigen Stelle ausgestellt, oder der Server hat die Zwischenstellen nicht gesendet.

trust-problem-name-mismatch = Das Zertifikat gilt für andere Namen als den dieses Servers.

trust-problem-other = Das Zertifikat lässt sich nicht verifizieren: { $error }

trust-authorities = Zertifizierungsstellen

trust-authorities-explained = Stellen, denen Picacho zusätzlich zu denen des Systems vertraut, etwa die eigene Stammzertifizierungsstelle Ihres Unternehmens. Jeder kann für Serververbindungen, für S/MIME-Signaturen oder beides vertraut werden. Der Zertifikatspeicher des Systems wird nicht geändert.

trust-no-authorities = Keine: Picacho vertraut den Stellen, denen das System vertraut.

trust-add-authority = Zertifizierungsstelle hinzufügen …

trust-authority-caption = Ausgestellt von { $issuer } · bis { $until } · { $fingerprint }…

trust-for-connections = Verbindungen

trust-for-smime = S/MIME

trust-show-details = Details

trust-hide-details = Details ausblenden

trust-remove = Entfernen

trust-remove-authority-title = Dieser Stelle nicht mehr vertrauen?

trust-remove-authority-body = Server und S/MIME-Signierende, für die nur „{ $name }“ bürgt, werden nicht mehr als vertrauenswürdig angesehen.

trust-authorities-added =
    { $n ->
        [0] Diesen Stellen wurde bereits vertraut.
        [one] Einer Stelle wird jetzt vertraut.
       *[other] { $n } Stellen wird jetzt vertraut.
    }

trust-authority-added = „{ $name }“ wird jetzt als Zertifizierungsstelle vertraut.

trust-authority-removed = Der Stelle wird nicht mehr vertraut.

trust-saved = Gespeichert.

trust-saving = Wird gespeichert …

trust-exceptions = Serverausnahmen

trust-exceptions-explained = Server, deren Zertifikat Picacho akzeptiert, obwohl es sich nicht verifizieren lässt, etwa ein selbstsigniertes. Jede Ausnahme gilt für einen Server und Port und genau dieses Zertifikat: Zeigt der Server ein anderes, verweigert Picacho die Verbindung.

trust-no-exceptions = Keine.

trust-exception-caption = { $name } · bis { $until } · SHA-256 { $fingerprint }

trust-remove-exception-title = Diese Ausnahme entfernen?

trust-remove-exception-body = Picacho verifiziert das Zertifikat von { $host }:{ $port } wieder wie üblich.

trust-exception-added = Picacho akzeptiert dieses Zertifikat für { $host }:{ $port }.

trust-exception-removed = Die Ausnahme wurde entfernt.

trust-examine-title = Zertifikat eines Servers prüfen

trust-recent-explained = Kürzlich wegen ihres Zertifikats abgelehnt:

trust-examine-explained = Sehen Sie, welches Zertifikat ein Server zeigt und warum ihm nicht vertraut wird, bevor Sie ihm vertrauen. An den Server wird nur gesendet, was zum Starten der Verschlüsselung nötig ist.

trust-host = Server

trust-host-placeholder = mail.example.com

trust-port = Port

trust-examine = Prüfen

trust-examining = Verbindung wird hergestellt …

trust-dismiss = Verwerfen

trust-close = Schließen

trust-accepted-verified = Picacho vertraut diesem Zertifikat: Es lässt sich verifizieren.

trust-accepted-exception = Picacho akzeptiert dieses Zertifikat: Sie haben eine Ausnahme dafür gemacht.

trust-refused = Picacho vertraut diesem Zertifikat nicht: { $error }

trust-chain = Ausgestellt über: { $names }

trust-this-certificate = Diesem Zertifikat für diesen Server vertrauen

trust-its-authority = Seiner Stelle „{ $name }“ vertrauen

trust-before-trusting = Vertrauen Sie nur einem Zertifikat, dessen SHA-256-Fingerabdruck Ihnen der Administrator des Servers bestätigt hat. Andernfalls könnte sich jemand im Netzwerk als der Server ausgeben, um Ihre E-Mails und Ihr Passwort mitzulesen.

trust-subject = Ausgestellt für

trust-issuer = Ausgestellt von

trust-names = Namen

trust-valid = Gültig

trust-valid-range = { $from } bis { $until }

trust-serial = Seriennummer

trust-and-more = , und { $n } weitere

trust-managed-connections = Von Ihrer Organisation für Verbindungen als vertrauenswürdig eingestuft

trust-managed-smime = Von Ihrer Organisation für S/MIME als vertrauenswürdig eingestuft

trust-managed-both = Von Ihrer Organisation für Verbindungen und S/MIME als vertrauenswürdig eingestuft

trust-dane-mismatch = { $host }:{ $port } hat ein Zertifikat vorgelegt, das seine DANE-Einträge nicht nennen; keine Verbindung hergestellt.

trust-dane-records-bogus = Die DANE-Einträge für { $host }:{ $port } haben die DNSSEC-Prüfung nicht bestanden; keine Verbindung hergestellt.
