# Picacho auf Deutsch (übersetzt aus locales/en; dort stehen die Kommentare
# zu jeder Nachricht).

filters-text-to-look-for = Gesuchter Text

filters-header-name = Name des Headers

filters-address-reason-or-label = Adresse, Grund oder Label

filters-out-of-office = Abwesend

filters-im-away-until-monday-and-will = Ich bin bis Montag nicht erreichbar und antworte, sobald ich zurück bin.

filters-2026-12-20-optional = 2026-12-20 (optional)

filters-2026-12-31-optional = 2026-12-31 (optional)

filters-type-what-the-filter-looks-for = Geben Sie ein, wonach der Filter sucht.

filters-choose-what-the-filter-does = Wählen Sie, was der Filter tut.

filters-name-the-header-the-filter-looks = Geben Sie den Header an, den der Filter prüft.

filters-enter-the-address-mail-is-sent = Geben Sie die Adresse ein, an die E-Mails weitergesendet werden.

filters-write-why-mail-is-refused = Schreiben Sie, warum E-Mails abgelehnt werden.

filters-name-the-label = Geben Sie das Label an.

filters-filters-saved-on-the-server = Auf dem Server gespeicherte Filter

filters-from-the-server = Vom Server: { $t }

filters-server-administrator = Serveradministrator: { $t }

filters-this-server-also-offers-this-mailbox = Dieser Server bietet dieses Postfach auch über JMAP an ({ $host }), was schneller synchronisiert und Änderungen per Push erhält.

filters-made-while-offline-will-reach-the = { $count ->
        [one] Eine offline vorgenommene Änderung erreicht
       *[other] { $shown } offline vorgenommene Änderungen erreichen
    } den Server bei der nächsten Verbindung.

filters-asking-the-server = Der Server wird gefragt …

filters-asking-the-server-for-its-filters = Der Server wird nach seinen Filtern gefragt …

filters-this-server-doesnt-offer-filters-managesieve = Dieser Server bietet keine Filter an (ManageSieve).

filters-try-again = Erneut versuchen

filters-archive = Archiv

filters-spam = Spam

filters-trash = Papierkorb

filters-keep-in-the-inbox = im Posteingang behalten

filters-move-to = nach { $folder } verschieben

filters-mark-as-read = als gelesen markieren

filters-send-a-copy-to = eine Kopie an { $to } senden

filters-send-on-to = an { $to } weitersenden

filters-label = Label „{ $l }“

filters-header = Header { $header }

filters-has-picacho-can-show = „{ $other }“ hat { $n ->
        [one] { $n } Filter
       *[other] { $n } Filter
    }, die Picacho anzeigen kann{ $left_out ->
        [0] {""}
       *[other] , und { $left_out } weitere, die es nicht kann
    }.

filters-edit-them-here = Hier bearbeiten

filters-keep-running = „{ $other }“ weiter ausführen

filters-another-apps-filters-are-on-picachos = Die Filter einer anderen App sind aktiv. Die Filter von Picacho können sie zuerst ausführen, sodass beide gelten.

filters-another-apps-filters-are-on-this = Die Filter einer anderen App („{ $other }“) sind aktiv. Dieser Server kann nur einen Satz ausführen, daher schaltet das Speichern der Filter von Picacho diese aus.

filters-no-filters-yet-mail-arriving-on = Noch keine Filter. E-Mails, die auf dem Server ankommen, werden danach sortiert, auch wenn Picacho geschlossen ist.

filters-then-stop = Dann anhalten

filters-then-continue = Dann fortfahren

filters-remove-filter = @Filter entfernen

filters-filters = Filter

filters-delete = Löschen

filters-star = Markieren

filters-mark-read = Als gelesen markieren

filters-label-2 = Label

filters-send-on = Weitersenden

filters-refuse = Ablehnen

filters-move-to-folder = In Ordner verschieben

filters-new-filter-when = Neuer Filter: wenn

filters-make-a-folder-in-the-sidebar = Erstellen Sie zuerst einen Ordner in der Seitenleiste; Filter verschieben E-Mails in die eigenen Ordner des Kontos.

filters-add-filter = Filter hinzufügen

filters-vacation-reply = Abwesenheitsnotiz

filters-the-server-answers-mail-to-this = Der Server beantwortet E-Mails an dieses Konto, während Sie weg sind, einmal pro Absender.

filters-the-server-answers-mail-to-this-2 = Der Server beantwortet E-Mails an die Adressen dieses Kontos, während Sie weg sind, einmal pro Absender in den unten gewählten Tagen.

filters-subject = Betreff

filters-message = Nachricht

filters-answer-each-sender-once-every = Jedem Absender einmal antworten alle

filters-day = Tag

filters-3-days = 3 Tage

filters-week = Woche

filters-2-weeks = 2 Wochen

filters-only-between = Nur zwischen

filters-leave-empty-to-answer-from-now = Leer lassen, um ab jetzt zu antworten, bis Sie es ausschalten.

filters-picachos-filters-are-on-for-this = Die Filter von Picacho sind für dieses Konto aktiv.

filters-save-to-turn-these-filters-on = Speichern, um diese Filter einzuschalten.

filters-saving = Wird gespeichert …

filters-save-filters = Filter speichern

filters-act-star = markieren

filters-act-delete = löschen

filters-act-refuse = ablehnen

filters-kept-as-they-are = { $n ->
        [one] { $n } anderswo erstellter Filter enthält mehr, als die Filter von Picacho ausdrücken können; er bleibt, wie er ist.
       *[other] { $n } anderswo erstellte Filter enthalten mehr, als die Filter von Picacho ausdrücken können; sie bleiben, wie sie sind.
    }

filters-test = { $field } { $negate ->
        [yes] { $matching ->
            [contains] enthält nicht
            [is] ist nicht gleich
            [matches] passt nicht auf
           *[pattern] passt nicht auf das Muster
        }
       *[no] { $matching ->
            [contains] enthält
            [is] ist
            [matches] passt auf
           *[pattern] passt auf das Muster
        }
    } „{ $text }“

filters-test-larger = { $negate ->
        [yes] nicht größer als { $kb } KB
       *[no] größer als { $kb } KB
    }

filters-test-smaller = { $negate ->
        [yes] nicht kleiner als { $kb } KB
       *[no] kleiner als { $kb } KB
    }

filters-test-attachment = { $negate ->
        [yes] hat keine Anhänge
       *[no] hat Anhänge
    }

filters-rule = { $tests }: { $what }

filters-and = und

filters-or = oder

filters-then = dann

filters-add-test = Bedingung hinzufügen

filters-add-action = Aktion hinzufügen

filters-all-tests = Alle Bedingungen treffen zu

filters-any-test = Eine Bedingung trifft zu

filters-remove-part = „{ $part }“ entfernen

filters-one-folder-per-filter = Ein Filter kann E-Mails nur in einen Ordner verschieben

filters-two-folders = E-Mails in zwei Ordner verschieben

filters-two-redirects = E-Mails an zwei Adressen weitersenden

filters-these-tests-together = diese Bedingungen zusammen

filters-any-of-these-tests = eine dieser Bedingungen

filters-write-filters-as = Filter schreiben als

filters-write-filters-as-caption = Regeln werden hier erstellt. Ein Skript ist von Hand geschriebenes Sieve, für das, was Regeln nicht ausdrücken können: Variablen, Benachrichtigungen, Spam-Bewertungen und die übrigen Erweiterungen des Servers.

filters-mode-rules = Regeln

filters-mode-script = Skript

filters-script = Skript

filters-script-caption = Sieve (RFC 5228). Picacho prüft die Grammatik und die benötigten Erweiterungen; der Server prüft den Rest beim Prüfen oder Speichern.

filters-script-placeholder = require "fileinto";

filters-server-extensions = Die Sieve-Erweiterungen dieses Servers: { $list }

filters-server-didnt-list-extensions = Dieser Server hat nicht angegeben, welche Sieve-Erweiterungen er hat.

filters-script-replaces-other = „{ $other }“ ist aktiv. Das Speichern dieses Skripts schaltet es aus, sofern das Skript es nicht einbindet.

filters-start-from = Von „{ $other }“ ausgehen

filters-check-script = Skript prüfen

filters-checking-script = Wird geprüft …

filters-script-checked = Der Server hat keine Fehler im Skript gefunden.

filters-script-checked-with-warnings = Der Server hat keine Fehler im Skript gefunden, mit Warnungen: { $warnings }

filters-script-checked-here = Picacho hat keine Fehler im Skript gefunden. Dieser Server kann Skripte nicht selbst prüfen; beim Speichern zeigt sich, was er daraus macht.

filters-script-saved-with-warnings = Der Server hat das Skript gespeichert, mit Warnungen: { $warnings }

filters-script-cant-be-read-as-rules = Das Skript kann nicht als Regeln gelesen werden. Beim Wechsel zu Regeln beginnt es ohne.

filters-script-parts-would-be-lost = { $n ->
        [one] Ein Teil des Skripts kann nicht als Regel angezeigt werden und geht verloren.
       *[other] { $n } Teile des Skripts können nicht als Regeln angezeigt werden und gehen verloren.
    }

filters-keep-the-script = Skript behalten

filters-switch-anyway = Trotzdem wechseln

filters-not-made-from-what-was-done-offline = Nicht übernommen von dem, was offline getan wurde:

filters-dismiss = Verwerfen

filters-filters-will-be-saved-on-the-server = Filter werden bei der nächsten Verbindung auf dem Server gespeichert

filters-switch-to-jmap = Auf JMAP umstellen

filters-server-reply = Auf dem Server eingerichtete Abwesenheitsnotiz

filters-server-reply-on = Aktiv.

filters-server-reply-between = Aktiv vom { $from } bis { $until }.

filters-server-reply-until = Aktiv bis { $until }.

filters-server-reply-subject = Betreff: { $subject }

filters-server-reply-edit-here = Hier bearbeiten

filters-server-reply-turn-off = Ausschalten

filters-vacation-formatted = Formatierte Fassung

filters-vacation-formatted-caption = Wird statt des Textes von Mail-Apps gesendet, die Formatierung anzeigen. Ändern Sie nur den Text, wird diese Fassung daraus neu erstellt; leeren Sie sie, um nur den Text zu senden.

filters-vacation-html-placeholder = <p>Ich bin bis Montag nicht da.</p>

filters-add-to-calendar = In Kalender übernehmen

filters-act-calendar = Einladungen in den Kalender übernehmen

filters-act-calendar-with = Einladungen in den Kalender übernehmen ({ $options })

filters-act-calendar-updates-only = nur vorhandene Termine

filters-act-calendar-public-events = auch Termine ohne Einladung

filters-act-calendar-delete-cancelled = abgesagte Termine entfernt

filters-calendar-updates-only = Nur vorhandene Termine aktualisieren

filters-calendar-public-events = Auch Termine ohne Einladung

filters-calendar-delete-cancelled = Abgesagte Termine entfernen

filters-calendar-caption = Nur für vertrauenswürdige Absender: Der Server ändert deinen Kalender, ohne zu fragen.

filters-test-address-book = { $negate ->
        [yes] { $field } steht nicht im Adressbuch
       *[no] { $field } steht im Adressbuch
    }

filters-test-list = { $negate ->
        [yes] { $field } steht nicht in der Liste „{ $list }“
       *[no] { $field } steht in der Liste „{ $list }“
    }

filters-address-book-caption = Das Adressbuch, das Ihr Mailserver für dieses Konto führt. Es kann von den Kontakten in Picacho abweichen.

filters-notify = Benachrichtigen

filters-act-notify = { $to } benachrichtigen

filters-act-notify-with = { $to } mit „{ $text }“ benachrichtigen

filters-notify-subject = Betreff (optional)

filters-notify-caption = Der Server sendet dieser Adresse für jede Nachricht eine kurze E-Mail. Ohne eigenen Betreff trägt sie den der Nachricht.

filters-no-failure-notices = Keine Fehlermeldungen

filters-no-failure-notices-caption = Kann eine Mail an diese Adresse nicht zugestellt werden, erfährt es niemand.

filters-act-without-failure-notices = { $action }, ohne Fehlermeldungen

# A filter's action, on a button
filters-snooze = Zurückstellen

filters-snooze-time = Uhrzeit, etwa 08:00

filters-snooze-caption = E-Mails warten unter „Zurückgestellt“ bis zu dieser Uhrzeit an einem der gewählten Tage, ohne Auswahl an jedem Tag. Ist auch ein Ordner gewählt, kommen sie dorthin zurück.

# Lowercase: part of a sentence describing a filter. $time: a time of day, "08:00"
filters-act-snooze = bis { $time } zurückstellen

# $days: short weekday names, "Mon, Tue"
filters-act-snooze-days = bis { $time } zurückstellen ({ $days })
