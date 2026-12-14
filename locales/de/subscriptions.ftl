# Picacho auf Deutsch (übersetzt aus locales/en; dort stehen die Kommentare
# zu jeder Nachricht).

subscriptions-mark-all-as-read = Alle als gelesen markieren

subscriptions-mark-all-as-unread = Alle als ungelesen markieren

subscriptions-move-all-to-inbox = Alle in den Posteingang verschieben

subscriptions-archive-all = Alle archivieren

subscriptions-move-all-to-spam = Alle in Spam verschieben

subscriptions-move-all-to-trash = Alle in den Papierkorb verschieben

subscriptions-move-all-to-folder = Alle in Ordner verschieben …

subscriptions-message = { $count ->
        [one] { $shown } Nachricht
       *[other] { $shown } Nachrichten
    }

subscriptions-marked-from-as-read = { $messages } von { $who } als gelesen markiert

subscriptions-marked-from-as-unread = { $messages } von { $who } als ungelesen markiert

subscriptions-moved-from-to = { $messages } von { $who } nach { $to } verschoben

subscriptions-couldnt-change-s-mail = E-Mails von { $who } konnten nicht geändert werden: { $e }

subscriptions-add-this-mailboxs-account-to-unsubscribe = Fügen Sie das Konto dieses Postfachs hinzu, um sich abzumelden.

subscriptions-checking-how-to-unsubscribe-from = Es wird geprüft, wie Sie sich von { $who } abmelden können …

subscriptions-couldnt-unsubscribe = Abmelden fehlgeschlagen: { $e }

subscriptions-email-to-unsubscribe = E-Mail an { $to } senden, um sich abzumelden?

subscriptions-a-message-saying-unsubscribe-with-the = Eine Nachricht mit dem Text „unsubscribe“ und dem Betreff „{ $subject }“ wird von { $email } an { $to } gesendet.

subscriptions-send = Senden

subscriptions-open-s-unsubscribe-page = Abmeldeseite von { $who } öffnen?

subscriptions-will-open-in-your-browser = { $url } wird in Ihrem Browser geöffnet.

subscriptions-open = Öffnen

subscriptions-the-senders-signature-doesnt-cover-this =
    {""}
    Die Signatur des Absenders deckt diese Anfrage nicht ab, sie stammt also möglicherweise nicht von { $address }.

subscriptions-cancel = Abbrechen

subscriptions-unsubscribed-from = Von { $who } abgemeldet

subscriptions-picacho-only-opens-web-and-email = Picacho öffnet nur Web- und E-Mail-Links.

subscriptions-finish-unsubscribing-from-on-the-page = Schließen Sie die Abmeldung von { $who } auf der geöffneten Seite ab

subscriptions-unsubscribed = Abgemeldet

subscriptions-unsubscribing = Wird abgemeldet …

subscriptions-unsubscribe = Abmelden

subscriptions-this-message-is-from-a-mailing = Diese Nachricht stammt von einer Mailingliste oder einem Abonnement.

subscriptions-subscriptions = Abonnements

subscriptions-choose-a-subscription-to-see-its = Wählen Sie ein Abonnement, um seine E-Mails zu sehen

subscriptions-subscribed = Abonniert · { $shown }

subscriptions-unsubscribed-2 = Abgemeldet · { $shown }

subscriptions-senders-whose-mail-offers-to-unsubscribe = Absender, deren E-Mails eine Abmeldung anbieten

subscriptions-sender-message-unread = { $senders ->
        [one] { $senders_shown } Absender
       *[other] { $senders_shown } Absender
    } · { $messages ->
        [one] { $messages_shown } Nachricht
       *[other] { $messages_shown } Nachrichten
    } · { $unread } ungelesen

subscriptions-loading = Wird geladen …

subscriptions-you-havent-unsubscribed-from-anything-yet = Sie haben sich noch von nichts abgemeldet

subscriptions-no-subscriptions-found = Keine Abonnements gefunden

subscriptions-more-actions = @Weitere Aktionen

subscriptions-unread = { $count ->
        [one] { $shown } ungelesen
       *[other] { $shown } ungelesen
    }

subscriptions-message-2 = { $count ->
        [one] { $shown } Nachricht
       *[other] { $shown } Nachrichten
    }

subscriptions-selected = { $count ->
       *[other] { $shown } ausgewählt
    }

subscriptions-mark-as-read = @Als gelesen markieren

subscriptions-move-to-trash = @In den Papierkorb verschieben

subscriptions-done = Fertig

subscriptions-back-to-subscriptions = @Zurück zu den Abonnements

subscriptions-message-unread = { $address } · { $count ->
        [one] { $shown } Nachricht
       *[other] { $shown } Nachrichten
    } · { $unread } ungelesen

subscriptions-no-messages = Keine Nachrichten

subscriptions-back-to-the-list = @Zurück zur Liste

subscriptions-subscriptions-2 = Abonnements › { $name }

subscriptions-last-email = Letzte E-Mail { $date }

# The stream of newsletters from the Inbox, read one article at a time
subscriptions-reading = Lesen

# Button over the subscriptions that opens Reading
subscriptions-read = Lesen

subscriptions-read-newsletters = Newsletter lesen

subscriptions-back-to-reading = @Zurück zu Lesen

subscriptions-reading-archive = @Archivieren

subscriptions-reading-nothing = Keine Newsletter im Posteingang

subscriptions-reading-no-subject = (Kein Betreff)

subscriptions-reading-articles = { $count ->
        [one] { $shown } Artikel
       *[other] { $shown } Artikel
    } · { $unread } ungelesen

# Switch in Reading and in Settings → Rules & Layout; off at first
subscriptions-reading-hide-inbox = Newsletter im Posteingang ausblenden

subscriptions-reading-hide-inbox-caption = Newsletter von abonnierten Absendern erscheinen nur unter Lesen.
