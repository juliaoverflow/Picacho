# Picacho auf Deutsch (übersetzt aus locales/en; dort stehen die Kommentare
# zu jeder Nachricht).

outbox-title = Postausgang

outbox-caption = Offline gesendete Nachrichten warten hier und gehen raus, sobald eine Verbindung besteht. Öffnen Sie eine, um sie vorher zu ändern.

outbox-empty = Nichts wartet auf den Versand.

outbox-status = { $count ->
    [one] 1 Nachricht wartet auf den Versand
   *[other] { $count } Nachrichten warten auf den Versand
}

outbox-status-failed = { $failed ->
    [one] { $count } im Postausgang, 1 nicht gesendet
   *[other] { $count } im Postausgang, { $failed } nicht gesendet
}

outbox-to = An { $to }

outbox-waiting = Wartet seit { $since } auf eine Verbindung

outbox-waiting-tried = { $count ->
    [one] Wartet seit { $since }, einmal versucht: { $reason }
   *[other] Wartet seit { $since }, { $count }-mal versucht: { $reason }
}

outbox-sending = Wird gesendet …

outbox-failed = Nicht gesendet: { $error }

outbox-send-now = Jetzt senden

outbox-try-again = Erneut versuchen

outbox-send-all = Alle jetzt senden

outbox-edit = Bearbeiten

outbox-move-to-drafts = In Entwürfe verschieben

outbox-delete = Löschen

outbox-being-sent = Diese Nachricht wird gerade gesendet.

outbox-moved-to-drafts = In Entwürfe verschoben. Sie wird erst gesendet, wenn Sie sie erneut senden.

outbox-saved-offline = Keine Verbindung: Die Nachricht wartet im Postausgang und wird gesendet, sobald Sie wieder online sind.

outbox-message-sent = Nachricht aus dem Postausgang gesendet. { $notes }

outbox-couldnt-send = Eine Nachricht im Postausgang konnte nicht gesendet werden: { $error } Sie wartet dort, bis Sie das Problem beheben.

outbox-draft-waiting = Im Postausgang, wartet auf eine Verbindung · { $body }

outbox-draft-failed = Im Postausgang, nicht gesendet: { $send_error } · { $body }

outbox-banner-waiting = Im Postausgang: Sie wird gesendet, sobald eine Verbindung besteht, sofern sie hier nicht geöffnet ist.

outbox-banner-failed = Im Postausgang, nicht gesendet: { $send_error } Ändern Sie sie und senden Sie sie erneut.
