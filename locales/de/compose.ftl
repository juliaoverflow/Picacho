# Picacho auf Deutsch (übersetzt aus locales/en; dort stehen die Kommentare
# zu jeder Nachricht).

compose-that-email-link-isnt-valid = Dieser E-Mail-Link ist ungültig.

compose-no-list-to-reply-to = Diese Nachricht stammt nicht von einer Mailingliste, die Antworten per E-Mail annimmt.

compose-this-scheduled-message-is-being-sent = Diese geplante Nachricht wird gerade gesendet.

compose-new-message = Neue Nachricht

compose-connect-an-account-before-sending-your = Verbinden Sie vor dem Senden ein Konto. Ihr Entwurf ist gespeichert.

compose-message-sent = Nachricht gesendet

compose-message-sent-waiting = Nachricht gesendet. Sie bleibt unter „Warten auf Antwort“, bis jemand antwortet.

compose-message-sent-2 = Nachricht gesendet. { $notes }

compose-scheduled-to-send = Versand geplant { $when }.

compose-handed-to-the-server-which-sends = An den Server übergeben, der sie { $when } sendet, auch wenn Picacho geschlossen ist.

compose-the-server-couldnt-take-it-picacho = Der Server konnte sie nicht annehmen ({ $e }); Picacho sendet sie { $when }.

compose-its-account-was-removed = Ihr Konto wurde entfernt.

compose-scheduled-message-sent = Geplante Nachricht gesendet. { $notes }

compose-a-scheduled-message-wasnt-sent-its = Eine geplante Nachricht wurde nicht gesendet: { $error } Sie liegt in den Entwürfen.

compose-from-was-reset-to = { $gone } „Von“ wurde auf { $from } zurückgesetzt.

compose-sending-messages = { $count ->
        [one] { $count } Nachricht wird gesendet …
       *[other] { $count } Nachrichten werden gesendet …
    }

compose-sending = Wird gesendet …

compose-undo = Rückgängig

compose-merge-sent = { $count ->
        [one] 1 Nachricht gesendet
       *[other] { $count } Nachrichten gesendet
    }

compose-merge-some-failed = { $sent } von { $count } gesendet. Nicht gesendet: { $failed }

compose-merge-already-sending = Es wird bereits ein Serienbrief gesendet; dieser kann folgen, sobald er fertig ist.

compose-merge-resuming = { $count ->
        [one] Die letzte Nachricht des Serienbriefs, die beim Beenden von Picacho übrig war, wird gesendet
       *[other] Die { $count } Nachrichten des Serienbriefs, die beim Beenden von Picacho übrig waren, werden gesendet
    }

compose-saved-to-drafts = In Entwürfen gespeichert

compose-this-message-cant-be-edited-as-new = Das Konto dieser Nachricht ist hier nicht eingerichtet, daher kann sie nicht als neue Nachricht bearbeitet werden.

compose-the-message-couldnt-be-opened-as-new = Die Nachricht konnte nicht als neue Nachricht geöffnet werden: { $e }

compose-plus-tag-refused = { $error } „Von“ ist wieder { $from }: erneut senden, um von dort zu senden. Antworten von { $from } gehen nun von dieser Adresse statt von ihren Plus-Adressen, bis eine Plus-Adresse davon gesendet wird.
