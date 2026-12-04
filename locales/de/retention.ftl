# Picacho auf Deutsch (übersetzt aus locales/en; dort stehen die Kommentare
# zu jeder Nachricht).

retention-archive-single = Ein Ordner

retention-archive-yearly = Nach Jahr

retention-archive-monthly = Nach Monat

retention-disposal-trash = In den Papierkorb verschieben

retention-disposal-delete = Endgültig löschen

retention-no-date = Kein datierter Ordner für diese Nachricht.

retention-folder-not-made = Der Server hat den Ordner { $name } nicht erstellt.

retention-not-for-this-mailbox = Für dieses Postfach können keine Aufräumregeln festgelegt werden.

retention-archiving = Archivierung

retention-file-archived-mail = Archivierte E-Mails ablegen

retention-file-archived-mail-caption = Nach Jahr oder Monat, in Ordnern innerhalb des Archivordners (Archiv/2026/2026-11), oder in „Archive“, wo der Archivordner keine Unterordner zulässt, etwa bei Gmail.

retention-on-closing = Beim Schließen von Picacho

retention-on-closing-caption = Wird beim Schließen des Fensters geleert, mit höchstens { $seconds } Sekunden Wartezeit. Was bis dahin nicht erledigt ist, wartet auf das nächste Mal.

retention-empty-trash-of = Papierkorb von { $account } leeren

retention-empty-spam-of = Spam von { $account } leeren

retention-cleanup = Ordnerbereinigung

retention-cleanup-caption = Regeln entfernen alle paar Stunden alte E-Mails aus einem Ordner und fragen den Server dabei nach allen, nicht nur nach den hier vorhandenen. Für andere Ordner wählen Sie im Menü eines Ordners in der Seitenleiste „Aufräumregel …“.

retention-cleanup-rule = Aufräumregel …

retention-rule-title = { $mailbox } · { $account }

retention-edit = Bearbeiten

retention-remove = Entfernen

retention-add-rule-for = Regel für { $account } hinzufügen

retention-clean-up-now = Jetzt aufräumen

retention-cleaning-up = Wird aufgeräumt …

retention-editing = Aufräumregel für { $mailbox } · { $account }

retention-older-than = E-Mails entfernen, die älter sind als

retention-keep-newest = Nur die neuesten behalten

retention-never = Nie

retention-keep-all = Alle

retention-days = { $count ->
    [one] 1 Tag
   *[other] { $count } Tage
}

retention-years = { $count ->
    [one] 1 Jahr
   *[other] { $count } Jahre
}

retention-removed-mail = Entfernte E-Mails

retention-delete-caption = Endgültig auf dem Server gelöscht: Das kann nicht rückgängig gemacht werden.

retention-deleted-for-good-here = Hier entfernte E-Mails werden endgültig gelöscht.

retention-spare-starred = Markierte E-Mails nie entfernen

retention-spare-unread = Ungelesene E-Mails nie entfernen

retention-removes-nothing = Diese Regel entfernt nichts: Beim Speichern wird die Regel des Ordners entfernt.

retention-save = Regel speichern

retention-cancel = Abbrechen

retention-too-many-rules = Sie können bis zu { $count } Aufräumregeln haben.

retention-summary-older = Älter als { $days ->
    [one] 1 Tag
   *[other] { $days } Tage
}

retention-summary-keep = Behält die neuesten { $shown }

retention-summary-deleted = endgültig gelöscht

retention-summary-trashed = in den Papierkorb verschoben

retention-summary-spares-starred = verschont markierte

retention-summary-spares-unread = verschont ungelesene

retention-not-run-yet = Wurde noch nicht ausgeführt.

retention-last-run = Zuletzt ausgeführt { $when }: { $count ->
    [0] nichts zu entfernen.
    [one] 1 Nachricht entfernt.
   *[other] { $shown } Nachrichten entfernt.
}

retention-last-failed = Zuletzt ausgeführt { $when }: { $e }

retention-cleaned-up = { $count ->
    [0] Nichts aufzuräumen.
    [one] 1 Nachricht entfernt.
   *[other] { $shown } Nachrichten entfernt.
}

retention-some-failed = { $count ->
    [one] Eine Aufräumregel konnte nicht ausgeführt werden. Ihr Status nennt den Grund.
   *[other] { $count } Aufräumregeln konnten nicht ausgeführt werden. Ihr Status nennt den Grund.
}
