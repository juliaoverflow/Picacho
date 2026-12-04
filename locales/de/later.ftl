# Picacho auf Deutsch (übersetzt aus locales/en; dort stehen die Kommentare
# zu jeder Nachricht).

later-snoozing-needs-mail-kept-on-the = Zurückstellen erfordert E-Mails, die auf dem Server gespeichert sind (IMAP).

later-snooze-until = Zurückstellen bis

later-snoozed-messages-until = { $count ->
        [1] Zurückgestellt bis { $when }
       *[other] { $count } Nachrichten zurückgestellt bis { $when }
    }

later-couldnt-snooze = Zurückstellen fehlgeschlagen: { $e }

later-back-from-snooze = Zurück aus der Zurückstellung: { $subject }

later-snoozed-messages-are-back-in-the = { $count } zurückgestellte Nachrichten sind wieder im Posteingang

later-couldnt-bring-back-snoozed-mail = Zurückgestellte E-Mails konnten nicht zurückgeholt werden: { $e }

later-unsnooze = Zurückstellung aufheben

later-snooze-until-another-time = @Bis zu einer anderen Zeit zurückstellen

later-snoozed-until-it-comes-back-to = Zurückgestellt bis { $when }. Sie kommt ungelesen in den Posteingang zurück.

later-searching-on-the-server = { $mailbox_label } wird auf dem Server durchsucht …

later-try-again = Erneut versuchen

later-the-newest-of-matches-on-the = { $count ->
        [one] Die neuesten { $newest } von { $total } Treffer auf dem Server
       *[other] Die neuesten { $newest } von { $total } Treffern auf dem Server
    }

later-no-matches-on-the-server = Keine Treffer auf dem Server

later-matches-on-the-server = { $count ->
        [one] { $shown } Treffer auf dem Server
       *[other] { $shown } Treffer auf dem Server
    }

later-show-local-matches = Lokale Treffer anzeigen

later-only-mail-on-this-computer-is = Es werden nur E-Mails auf diesem Gerät durchsucht.

later-search-gmail = Gmail durchsuchen · ↩

later-search-the-server = Server durchsuchen · ↩

later-show-all-mail = Alle E-Mails anzeigen

later-searches-on-the-server-look-in-an-accounts-folders = Auf dem Server gespeicherte Suchen durchsuchen die Ordner eines Kontos: Öffnen Sie zuerst einen davon oder „Alle E-Mails“ des Kontos.

later-running-a-search-kept-on-the-server = „{ $name }“ wird in { $mailbox_label } auf dem Server ausgeführt …

later-a-search-kept-on-the-server-found-nothing = „{ $name }“ auf dem Server findet hier nichts

later-the-newest-a-search-kept-on-the-server-found = { $count ->
        [one] Die neuesten { $newest } von { $total } Nachricht, die „{ $name }“ auf dem Server findet
       *[other] Die neuesten { $newest } von { $total } Nachrichten, die „{ $name }“ auf dem Server findet
    }

later-what-a-search-kept-on-the-server-found = { $count ->
        [one] { $shown } Nachricht, die „{ $name }“ auf dem Server findet
       *[other] { $shown } Nachrichten, die „{ $name }“ auf dem Server findet
    }

later-dont-send = Nicht senden

later-send-receipt = Bestätigung senden

later-asks-to-be-told-when-youve = { $sender } bittet um Benachrichtigung, wenn Sie diese Nachricht gelesen haben.

later-asks-that-be-told-when-youve = { $sender } bittet darum, dass { $receipt_to } benachrichtigt wird, wenn Sie diese Nachricht gelesen haben.

later-read-receipt-sent = Lesebestätigung gesendet

later-the-read-receipt-wasnt-sent = Die Lesebestätigung wurde nicht gesendet: { $e }

later-the-originals-attachments-couldnt-be-added = Die Anhänge des Originals konnten nicht hinzugefügt werden: { $e }
