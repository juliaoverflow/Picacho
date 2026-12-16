# Picacho auf Deutsch (übersetzt aus locales/en; dort stehen die Kommentare
# zu jeder Nachricht).

storage-title = Speicher

storage-caption = Was deine E-Mails auf ihren Servern und auf diesem Gerät belegen und was du zuerst aufräumen solltest. Entfernen nimmt Anhänge aus einer Nachricht, auch auf ihrem Server, und lässt an ihrer Stelle jeweils einen kurzen Hinweis; Abtrennen speichert sie vorher in einer Datei.

storage-refresh = Aktualisieren

storage-measuring = Wird gemessen …

storage-measured = Gemessen am { $when }

storage-couldnt-measure = Der Speicher konnte nicht gemessen werden: { $e }

storage-mailboxes = Postfächer

storage-account-here = { $count ->
        [one] { $shown } Nachricht hier, { $size }
       *[other] { $shown } Nachrichten hier, { $size }
    }

storage-account-attachments = { $size } in Nachrichten mit Anhängen

storage-deleted-storage = { $size } davon sind gelöschte E-Mails, die der Server noch aufbewahrt.

storage-server-folders = Auf dem Server: { $folders }

storage-show-for = Listen anzeigen für

storage-all-accounts = Alle Konten

storage-on-this-device = Auf diesem Gerät

storage-device-total = Picacho belegt { $size } auf diesem Gerät

storage-database = E-Mail-Datenbank

storage-database-caption = Listen, Text und Einstellungen, davon { $size } heruntergeladene Nachrichten.

storage-database-free = { $size } davon ist freier Platz, der zurückgegeben werden kann.

storage-database-free-on-quit = { $size } davon ist freier Platz, der beim Beenden von Picacho zurückgegeben wird.

storage-give-back = Freien Platz zurückgeben

storage-giving-back = Wird zurückgegeben …

storage-space-given-back = Die E-Mail-Datenbank ist { $size } kleiner.

storage-nothing-to-give-back = Es gab noch keinen freien Platz zurückzugeben. Er wird beim Beenden von Picacho zurückgegeben.

storage-maildir = Maildir-Speicher

storage-maildir-caption = Heruntergeladene Nachrichten als Dateien, wie sie der Maildir-Speicher unter Sicherung & Sync aufbewahrt.

storage-local-folders-caption = E-Mails, die auf diesem Gerät getrennt von jedem Konto aufbewahrt werden.

storage-models-caption = Modelle für Anmeldecodes, Termine, Kategorien und Zusammenfassungen.

storage-translation-models = Übersetzungsmodelle

storage-translation-models-caption = Die Sprachen von Envoy Translate, um E-Mails auf diesem Gerät zu übersetzen.

storage-opened = Geöffnete Anhänge

storage-opened-caption = Kopien zum Öffnen von Anhängen in anderen Apps, bei Bedarf neu erstellt.

storage-clear = Leeren

storage-clearing = Wird geleert …

storage-opened-cleared = { $size } an Kopien geöffneter Anhänge gelöscht.

storage-partials = Unvollständige Downloads

storage-partials-caption = Teile großer Nachrichten, die noch heruntergeladen werden. Sie werden eine Woche nach dem Abbruch entfernt.

storage-manage = Verwalten

storage-open = Öffnen

storage-at-least = mindestens { $size }

storage-top-senders = Größte Absender

storage-senders-caption = Wessen E-Mails den meisten Platz belegen, wie die Server ihn messen.

storage-unknown-sender = Kein Absender

storage-messages = { $count ->
        [one] { $shown } Nachricht
       *[other] { $shown } Nachrichten
    }

storage-show-mail = E-Mails anzeigen

storage-largest-messages = Größte Nachrichten

storage-largest-attachments = Größte Anhänge

storage-strip-caption = Entfernen und Abtrennen fragen zuerst nach. Die Nachricht wird ohne ihre Anhänge neu geschrieben und mit ihren Markierungen und ihrem Datum wieder an ihren Platz gelegt, bevor das Original verschwindet.

storage-largest-local = Größte in Lokalen Ordnern

storage-nothing-here = Hier ist noch nichts.

storage-strip = Entfernen

storage-detach = Abtrennen …

storage-local-detach-body = { $names } werden dort gespeichert, wo du es als Nächstes wählst, und dann aus der Datei dieser Nachricht entfernt. Ein Hinweis in der Nachricht sagt, wo jeder gespeichert wurde. Das kann nicht rückgängig gemacht werden. Ist die Nachricht signiert, wird auch ihre Signatur entfernt.

storage-local-delete-body = { $names } werden endgültig aus der Datei dieser Nachricht entfernt, an ihrer Stelle bleibt jeweils ein kurzer Hinweis. Das kann nicht rückgängig gemacht werden, speichere also vorher, was du behalten möchtest. Ist die Nachricht signiert, wird auch ihre Signatur entfernt.

storage-local-changed = Die Datei der Nachricht hat sich geändert, während ihre Anhänge entfernt wurden, daher wurde nichts entfernt. Versuche es noch einmal.

storage-deleted-messages = { $count ->
        [one] { $shown } Nachricht auf dem Server ist als gelöscht markiert.
       *[other] { $shown } Nachrichten auf dem Server sind als gelöscht markiert.
    }
