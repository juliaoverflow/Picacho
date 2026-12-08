# Picacho auf Deutsch (übersetzt aus locales/en; dort stehen die Kommentare
# zu jeder Nachricht).

redirect-title = Nachricht umleiten

redirect-menu = Umleiten …

redirect-send = Umleiten

redirect-to-placeholder = An: Adressen, durch Kommas getrennt

redirect-explained = Die Nachricht geht unverändert weiter: von { $sender }, mit Betreff, Text und Anhängen wie bisher. Die neuen Empfänger können sehen, dass Sie sie umgeleitet haben, und Antworten gehen an { $sender }.

redirect-service-cant = { $service } kann Nachrichten nicht unverändert umleiten, daher wird diese als Anhang einer neuen Nachricht von Ihnen gesendet.

redirect-stays-encrypted = Diese Nachricht ist für Sie verschlüsselt: Unverändert umgeleitet, können die neuen Empfänger sie nicht lesen.

redirect-account-gone = Das Konto dieser Nachricht ist nicht mehr in Picacho.

redirect-redirecting = { $count ->
        [1] Wird an { $to } umgeleitet
       *[other] Wird an { $count } Adressen umgeleitet: { $to }
    }

redirect-sent = { $count ->
        [1] An { $to } umgeleitet
       *[other] An { $count } Adressen umgeleitet: { $to }
    }

redirect-sent-as-attachment = { $count ->
        [1] Als Anhang an { $to } gesendet
       *[other] Als Anhang an { $count } Adressen gesendet: { $to }
    }

redirect-canceled = Umleiten abgebrochen

redirect-failed = Umleiten fehlgeschlagen: { $error }

redirect-sent-encrypted = { $count ->
        [1] An { $to } als Anhang einer verschlüsselten Nachricht gesendet, wie eine Empfängerregel es verlangt
       *[other] An { $count } Adressen als Anhang einer verschlüsselten Nachricht gesendet, wie eine Empfängerregel es verlangt: { $to }
    }
