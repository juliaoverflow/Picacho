# Picacho auf Deutsch (übersetzt aus locales/en; dort stehen die Kommentare
# zu jeder Nachricht).

sync-proxy-connection-failed = die Verbindung ist fehlgeschlagen: { $error }

sync-proxy-auth-required = der Proxy verlangt Benutzername und Passwort

sync-proxy-auth-rejected = der Proxy hat Benutzername und Passwort nicht akzeptiert

sync-proxy-refused = der Proxy hat abgelehnt: { $reason }

sync-proxy-garbled = die Antwort des Proxys war keine, die Picacho versteht

sync-proxy-unsendable = der Name des Servers oder die Zugangsdaten können nicht an den Proxy gesendet werden

sync-proxy-closed-early = der Proxy hat die Verbindung geschlossen

sync-proxy-timed-out = Zeitüberschreitung

sync-proxy-proxy-unresolved = der Name des Proxys konnte nicht aufgelöst werden

sync-proxy-unresolved = { $host } konnte nicht aufgelöst werden

sync-proxy-inside = { $host } führt zu diesem Computer oder seinem Netzwerk, das diese Verbindung nicht erreichen darf

sync-proxy-could-not-connect = Verbindung mit { $host }:{ $port } fehlgeschlagen: { $error }

sync-proxy-proxied-inside = { $host } wurde nicht über den Proxy angefragt, der diesen Computer oder sein Netzwerk erreichen könnte (siehe Einstellungen → Lesen)

sync-proxy-through-failed = Verbindung mit { $host }:{ $port } über den Proxy { $proxy } fehlgeschlagen: { $error }

sync-proxy-unsupported = Der Proxy { $proxy } wird über TLS erreicht, was E-Mail-Verbindungen nicht nutzen können

sync-proxy-socks-general-failure = allgemeiner Fehler

sync-proxy-socks-not-allowed = durch seine Regeln nicht erlaubt

sync-proxy-socks-network-unreachable = Netzwerk nicht erreichbar

sync-proxy-socks-host-unreachable = Server nicht erreichbar

sync-proxy-socks-connection-refused = Verbindung vom Server abgelehnt

sync-proxy-socks-ttl-expired = die Verbindung ist unterwegs abgelaufen

sync-proxy-socks-command-not-supported = er unterstützt keine Verbindungen

sync-proxy-socks-address-not-supported = er unterstützt diese Art von Adresse nicht

sync-proxy-socks-code = Antwort { $code }

sync-proxy-pac-bad-url = Die Adresse der PAC-Datei muss mit http://, https:// oder file:// beginnen.

sync-proxy-pac-too-large = Die PAC-Datei ist größer als 1 MB.

sync-proxy-pac-unreadable = Die PAC-Datei ist kein gültiges JavaScript: { $error }

sync-proxy-pac-no-function = Die PAC-Datei hat keine Funktion FindProxyForURL.

sync-proxy-pac-too-slow = Die PAC-Datei hat zu lange für eine Antwort gebraucht.

sync-proxy-pac-timed-out = Die PAC-Datei hat nicht rechtzeitig geantwortet.

sync-proxy-pac-busy = Die PAC-Datei ist mit anderen Anfragen beschäftigt.

sync-proxy-pac-wedged = Die PAC-Datei antwortet nicht mehr.

sync-proxy-pac-stopped = Der Worker der PAC-Datei wurde beendet.

sync-proxy-pac-failed = Die PAC-Datei konnte nicht verwendet werden: { $error }

sync-proxy-problem-host = Geben Sie den Servernamen oder die Adresse des Proxys ein.

sync-proxy-problem-port = Geben Sie den Port des Proxys ein (1–65535).

sync-proxy-problem-user = Der Benutzername ist zu lang oder enthält Zeichen, die der Proxy nicht annimmt (der eines HTTP-Proxys darf keinen Doppelpunkt enthalten).

sync-proxy-problem-password = Das Passwort ist zu lang (höchstens 255 Byte) oder enthält Zeilenumbrüche.

sync-proxy-problem-tor-host = Geben Sie die Adresse ein, auf der Tor lauscht, etwa 127.0.0.1.

sync-proxy-problem-tor-port = Geben Sie den SOCKS-Port von Tor ein: 9050, oder 9150 für den Tor Browser.

sync-proxy-problem-pac-url = Geben Sie die Adresse der PAC-Datei ein, beginnend mit http://, https:// oder file://.

sync-proxy-problem-bypass = Die Liste der direkt zu erreichenden Server ist zu lang oder enthält Zeilenumbrüche oder andere Steuerzeichen.

sync-proxy-test-through = Mit { $server } über { $proxy } verbunden.

sync-proxy-test-direct = Direkt mit { $server } verbunden (diese Einstellungen verwenden dafür keinen Proxy).

sync-proxy-test-reached = Proxy unter { $proxy } erreicht. Fügen Sie ein Konto hinzu, um eine vollständige Verbindung darüber zu testen.

sync-proxy-test-unreachable = Proxy unter { $proxy } nicht erreichbar: { $error }

sync-proxy-test-pac-loaded = Die PAC-Datei wurde geladen. Fügen Sie ein Konto hinzu, um eine vollständige Verbindung darüber zu testen.

sync-proxy-test-nothing = Diese Einstellungen verwenden keinen eigenen Proxy.

network-proxy = Proxy

network-explained = Die Verbindungen von Picacho zu Webdiensten und (sofern Sie das nicht ausschalten) zu Mailservern können über einen Proxy laufen. Server auf diesem Computer, etwa Proton Mail Bridge, werden immer direkt erreicht.

network-mode-system = System

network-mode-direct = Kein Proxy

network-mode-manual = Manuell

network-mode-tor = Tor

network-mode-pac = Automatisch (PAC)

network-system-web = Webanfragen verwenden den Proxy des Systems: { $proxy }.

network-system-web-none = Das System hat keinen Proxy für Webanfragen eingestellt.

network-system-mail = Mailserver verwenden den Proxy in ALL_PROXY: { $proxy }.

network-system-mail-none = Mailserver werden direkt erreicht: ALL_PROXY, die Einstellung für alle Protokolle, ist nicht gesetzt (HTTP_PROXY und HTTPS_PROXY gelten nur für Webanfragen).

network-direct-explained = Jeder Server wird direkt erreicht, unabhängig von den Proxy-Einstellungen des Systems.

network-kind = Typ

network-host = Server

network-host-placeholder = proxy.example.com

network-port = Port

network-user = Benutzername

network-password = Passwort

network-optional = Optional

network-password-kept = Ein Passwort ist gespeichert; lassen Sie dies leer, um es zu behalten.

network-password-forgotten = Das gespeicherte Passwort wird beim Speichern vergessen.

network-forget-password = Passwort vergessen

network-keep-password = Passwort behalten

network-remote-dns = Namen über den Proxy auflösen

network-remote-dns-caption = Der Proxy ermittelt die Adresse jedes Servers, sodass das DNS dieses Computers nicht erfährt, mit welchen Servern sich Picacho verbindet.

network-bypass = Direkt verbinden mit

network-bypass-caption = Server, die nicht über den Proxy laufen, durch Kommas getrennt: Namen (ein Name umfasst auch seine Subdomains), Adressen oder Bereiche wie 10.0.0.0/8, und <local> für Namen ohne Punkt.

network-bypass-placeholder = intranet.example.com, 10.0.0.0/8, <local>

network-mail-too = Für Mailserver verwenden

network-mail-too-caption = IMAP, POP3, SMTP und ManageSieve verbinden sich ebenfalls über den Proxy, nicht nur Webanfragen. Ein HTTP-Proxy muss CONNECT zu den Mail-Ports erlauben.

network-tor-explained = Tor muss auf diesem Computer laufen. Jede Verbindung läuft darüber, jeder Server über einen eigenen Circuit, und nichts geht daran vorbei: Läuft Tor nicht, verbindet sich nichts.

network-tor-host = Adresse von Tor

network-tor-port = SOCKS-Port

network-tor-port-caption = 9050 für den Tor-Dienst, 9150 für den Tor Browser.

network-tor-privacy = Mit Tor löst Picacho Namen nicht selbst auf und prüft daher keine DKIM-, SPF- und DMARC-Einträge von Absendern oder DANE-Einträge von Servern.

network-pac-url = Adresse der PAC-Datei

network-pac-url-caption = Die Proxy-Autokonfigurationsdatei Ihres Netzwerks (oft wpad.dat), unter einer http://-, https://- oder file://-Adresse. Sie wird immer direkt abgerufen.

network-pac-credentials = Für Proxys aus der PAC-Datei, die fragen, wer sich verbindet:

network-pac-last-error = Die PAC-Datei ist zuletzt fehlgeschlagen: { $error }. Picacho verbindet sich direkt, bis sie funktioniert.

network-test = Testen

network-testing = Wird getestet …

network-save = Speichern

network-saving = Wird gespeichert …

network-saved = Netzwerkeinstellungen gespeichert.




sync-proxy-kerberos-not-through-tor = Die Kerberos-Anmeldung kann nicht über Tor laufen: Das Kerberos des Systems kontaktiert die Server Ihres Realms selbst, was an Tor vorbeiginge. Wählen Sie unter Einstellungen → Netzwerk eine andere Einstellung oder melden Sie sich anders an.

network-kerberos-tor = Konten mit Kerberos-Anmeldung verbinden sich nicht über Tor: Das Kerberos des Systems würde die Server Ihres Realms daran vorbei kontaktieren.

network-kerberos-direct = Die Kerberos-Anmeldung fragt die Server Ihres Realms so, wie das Kerberos des Systems eingerichtet ist (krb5.conf oder die Windows-Domäne), nicht über diesen Proxy; die Mailserver selbst schon.

sync-proxy-pac-stopped-running = Die PAC-Datei wurde beendet: Sie lief zu lange oder brauchte zu viel Speicher.

sync-proxy-pac-no-process = Es konnte kein Prozess zum Ausführen der PAC-Datei gestartet werden: { $error }

## Eigene Netzwerkeinstellungen eines Kontos

network-applies-to = Einstellungen für
network-applies-to-profile = Alle Konten (das Profil)
network-account-own = { $account } (eigene Einstellungen)
network-account-explained = { $account } kann sich auf eigenem Weg statt wie im Profil verbinden: über Tor oder einen eigenen Proxy, oder direkt zu seinen Servern, während die anderen Konten die Einstellungen des Profils behalten.
network-accounts-own = Konten mit eigenen Einstellungen: { $accounts }.
network-mode-profile = Wie Profil
network-account-follows = { $account } folgt den Einstellungen des Profils ({ $mode }).
network-account-everything = Jede Verbindung dieses Kontos geht diesen Weg: zu seinen Mailservern und seine Webanfragen.
network-proton-push-tor = Push-Benachrichtigungen von Proton Mail kommen nicht über Tor: Sie kommen über Firebases eigene Verbindung, die an Tor vorbeiginge. Picacho sieht stattdessen nach neuen E-Mails.
sync-proxy-proton-push-not-through-tor = Push-Benachrichtigungen von Proton Mail können nicht über Tor gehen: Sie kommen über Firebases eigene Verbindung, die an Tor vorbeiginge. Picacho sieht stattdessen nach neuen E-Mails.
sync-proxy-webview-cannot-follow = Proton möchte prüfen, dass Sie es sind, aber die Prüfung kann mit diesen Netzwerkeinstellungen hier nicht angezeigt werden: Ihr Fenster kann keinen Proxy verwenden, der ein Passwort verlangt, und auf diesem System gar keinen Proxy. Wählen Sie zum Anmelden unter Einstellungen → Netzwerk eine andere Einstellung und danach wieder diese.

network-set-by-organization = Ihre Organisation legt fest, wie sich Picacho verbindet; diese Einstellungen können hier nicht geändert werden.

network-organization-default = Ihre Organisation schlägt diese Einstellungen vor; wenn Sie Ihre eigenen speichern, ersetzen diese sie.

network-doh-explained = Servernamen über einen verschlüsselten Dienst nachschlagen, damit Ihr Netzwerk nicht sieht, mit welchen Servern sich Picacho verbindet.

network-doh-service = Dienst

network-doh-off = Aus (System-DNS)

network-doh-custom = Eigener

network-doh-address = Adresse

network-doh-address-caption = Die https-Adresse des Dienstes, etwa https://dns.example/dns-query.

network-doh-tor = Mit Tor schlägt Tor die Namen selbst nach.

network-encrypted-dns = Verschlüsseltes DNS

network-dns-protocol = Protokoll

network-dns-over-https = DNS über HTTPS

network-dns-over-tls = DNS über TLS

network-dot-address-caption = Der Name des Dienstes, mit Port, wenn er nicht 853 ist, etwa dns.example oder dns.example:853.

network-dns-over-quic = DNS über QUIC

network-doh-network = DNS-Server meines Netzwerks

network-doh-network-caption = Verschlüsselt, wenn der DNS-Server Ihres Netzwerks das anbietet, sonst wie bei „Aus“.

network-dns-now-checking = Es wird geprüft, was Ihr Netzwerk anbietet …

network-dns-now-encrypted = Jetzt verschlüsselt, mit { $protocol }, durch den DNS-Server Ihres Netzwerks ({ $resolver }).

network-dns-now-not-offered = Jetzt nicht verschlüsselt: Der DNS-Server Ihres Netzwerks bietet keine verschlüsselte Verbindung, die Picacho nutzen kann.

network-dns-now-unverified = Jetzt nicht verschlüsselt: Der DNS-Server Ihres Netzwerks bietet es an, aber Picacho konnte nicht bestätigen, dass der Server zu ihm gehört.

network-dns-now-local = Jetzt nicht von Picacho verschlüsselt: Ein DNS-Server auf diesem Computer antwortet, und Picacho kann nicht erkennen, ob er verschlüsselt.
