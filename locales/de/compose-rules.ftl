# Picacho auf Deutsch (übersetzt aus locales/en; dort stehen die Kommentare
# zu jeder Nachricht).

compose-rules-method-any = OpenPGP oder S/MIME

compose-rules-applies-internal = Innerhalb der Organisation

compose-rules-applies-external = Außerhalb der Organisation

compose-rules-applies-everyone = Alle

compose-rules-and-more = { $names } und { $more } weitere

compose-rules-no-own-openpgp-key = du hast keinen eigenen OpenPGP-Schlüssel (Einstellungen → Verschlüsselung)

compose-rules-key-missing = für { $address } ist hier kein OpenPGP-Schlüssel vorhanden

compose-rules-key-expired-on = der OpenPGP-Schlüssel von { $address } ist am { $date } abgelaufen

compose-rules-key-expired = der OpenPGP-Schlüssel von { $address } ist abgelaufen

compose-rules-key-revoked = der OpenPGP-Schlüssel von { $address } wurde widerrufen

compose-rules-key-unsupported = der OpenPGP-Schlüssel von { $address } nutzt eine Verschlüsselung, die Picacho nicht unterstützt

compose-rules-key-not-for-encryption = an den OpenPGP-Schlüssel von { $address } kann nicht verschlüsselt werden

compose-rules-certificate-missing = für { $address } ist hier kein S/MIME-Zertifikat vorhanden

compose-rules-certificate-expired-on = das S/MIME-Zertifikat von { $address } ist am { $date } abgelaufen

compose-rules-certificate-expired = das S/MIME-Zertifikat von { $address } ist abgelaufen

compose-rules-certificate-revoked = das S/MIME-Zertifikat von { $address } wurde widerrufen

compose-rules-key-expires-before-sending = Der OpenPGP-Schlüssel von { $address } läuft am { $date } ab, bevor diese Nachricht gesendet wird: Sie geht nur raus, wenn der Schlüssel vorher verlängert wird.

compose-rules-certificate-expires-before-sending = Das S/MIME-Zertifikat von { $address } läuft am { $date } ab, bevor diese Nachricht gesendet wird: Sie geht nur raus, wenn das Zertifikat vorher erneuert wird.

compose-rules-blocked = Nicht gesendet: Die Regel „{ $rule }“ verlangt Verschlüsselung für { $who }, aber { $reasons }. Nichts wurde unverschlüsselt gesendet.

compose-rules-blocked-conflict = Die Regel „{ $openpgp_rule }“ verlangt OpenPGP für { $openpgp_address } und die Regel „{ $smime_rule }“ verlangt S/MIME für { $smime_address }: Eine Nachricht kann nicht beides sein. Schicke ihnen getrennte Nachrichten.

composer-rules-encryption-required = Die Verschlüsselung bleibt an: Die Regel „{ $rule }“ verlangt sie für { $who }.

composer-rules-kind-required = Die Regel „{ $rule }“ verlangt Verschlüsselung mit { $kind }.

composer-rules-plain-doubt = Die Regel „{ $rule }“ verlangt für diese Empfänger reinen Text, aber die Nachricht ist formatiert.

composer-rules-looking-up-keys = Die OpenPGP-Schlüssel der Empfänger werden gesucht …

composer-rules-cant-encrypt = Die Regel „{ $rule }“ verlangt Verschlüsselung für { $who }, aber { $reasons }. Bis dahin kann sie nicht gesendet werden.

composer-rules-encrypted = Mit { $kind } verschlüsselt, wie es die Regel „{ $rule }“ für { $who } verlangt.

composer-rules-encrypted-preferred = Verschlüsselt, wie es die Regel „{ $rule }“ bevorzugt.

composer-rules-prefers-encryption = Die Regel „{ $rule }“ bevorzugt Verschlüsselung, aber nicht für jeden Empfänger ist hier ein Schlüssel oder Zertifikat vorhanden.

composer-rules-formatted = Formatiert (Regel „{ $rule }“)

composer-rules-plain = Nur Text (Regel „{ $rule }“)

composer-rules-signature = Signatur aus der Regel „{ $rule }“

composer-rules-no-signature = Keine Signatur (Regel „{ $rule }“)

recipient-rules-title = Empfängerregeln

recipient-rules-explained = Wähle Format, Signatur oder Verschlüsselung für bestimmte Personen, Domains oder Absender. Für jeden Empfänger entscheidet die erste Regel, die etwas festlegt; eine Nachricht an mehrere folgt allen: nur Text, wenn eine Regel es verlangt, verschlüsselt, wenn eine es vorschreibt.

recipient-rules-add = Regel hinzufügen

recipient-rules-new-rule = Neue Regel

recipient-rules-edit-rule = Regel bearbeiten

recipient-rules-name-placeholder = Name (optional), z. B. Kernel-Listen

recipient-rules-patterns-placeholder = Adressen und Domains, z. B. lists.kernel.org, legal@example.com

recipient-rules-patterns-caption = Eine Domain umfasst auch ihre Subdomains. Trenne sie mit Kommas oder Leerzeichen.

recipient-rules-organization-caption = Innerhalb heißt: bei den Domains der Organisation (Senden, oben), oder bei der Domain deiner Adresse, wenn keine angegeben sind.

recipient-rules-everyone-caption = Mit einem unten gewählten Absender erhält dieses Postfach damit eigene Voreinstellungen.

recipient-rules-applies-to = Gilt für

recipient-rules-applies-listed = Diese Adressen und Domains

recipient-rules-from = Von

recipient-rules-every-sender = Alle Postfächer

recipient-rules-removed-account = Ein entferntes Konto

recipient-rules-as-usual = Wie üblich

recipient-rules-format-plain = Nur Text

recipient-rules-format-formatted = Formatiert

recipient-rules-signature-none = Keine Signatur

recipient-rules-signature-own = Diese Signatur

recipient-rules-signature-placeholder = Die Signatur, in Markdown oder HTML

recipient-rules-encryption = Verschlüsselung

recipient-rules-encryption-prefer = Wenn möglich

recipient-rules-encryption-require = Immer

recipient-rules-encryption-prefer-caption = Verschlüsselt, sobald für jeden Empfänger ein Schlüssel oder Zertifikat vorhanden ist; sonst wie üblich gesendet.

recipient-rules-encryption-require-caption = Nie unverschlüsselt gesendet: Solange der Schlüssel eines Empfängers fehlt, abgelaufen oder widerrufen ist, kann die Nachricht nicht gesendet werden.

recipient-rules-method = Art

recipient-rules-cancel = Abbrechen

recipient-rules-save = Regel speichern

recipient-rules-saved = Regel „{ $name }“ gespeichert

recipient-rules-edit = @Regel bearbeiten

recipient-rules-remove = @Regel entfernen

recipient-rules-move-up = @Nach oben

recipient-rules-move-down = @Nach unten

recipient-rules-turned-on = Regel eingeschaltet

recipient-rules-too-many = Es kann höchstens { $most } Regeln geben

recipient-rules-not-addresses = Das sind keine Adressen oder Domains: { $words }

recipient-rules-needs-recipients = Gib mindestens eine Adresse oder Domain an

recipient-rules-needs-signature = Schreibe die Signatur, die diese Regel vergibt

recipient-rules-does-nothing = Wähle ein Format, eine Signatur oder eine Verschlüsselung für diese Regel

recipient-rules-effect-prefers = Wenn möglich mit { $kind } verschlüsselt

recipient-rules-effect-requires = Immer mit { $kind } verschlüsselt

recipient-rules-effect-from = Von { $sender }

compose-rules-revocation-unchecked = das S/MIME-Zertifikat von { $address } konnte nicht mit der Sperrliste seines Ausstellers geprüft werden ({ $why })

composer-rules-revocation-checked-when-sent = Das S/MIME-Zertifikat von { $address } wird beim Senden mit der Sperrliste seines Ausstellers geprüft: Die Nachricht geht nicht raus, wenn das nicht möglich ist.

composer-rules-revocation-unknown = Hier deckt noch keine Sperrliste das S/MIME-Zertifikat von { $address } ab ({ $why }): Die Liste seines Ausstellers wird beim Senden abgerufen.

recipient-rules-check-revocation = Nur wenn der Widerruf geprüft werden kann

recipient-rules-check-revocation-caption = Mit S/MIME: erst gesendet, wenn die aktuelle Sperrliste des Ausstellers bestätigt, dass das Zertifikat jedes Empfängers nicht widerrufen ist.

recipient-rules-effect-revocation = Widerruf geprüft
