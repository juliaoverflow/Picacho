# Picacho auf Deutsch (übersetzt aus locales/en; dort stehen die Kommentare
# zu jeder Nachricht).

junk-section = Junk-E-Mail

junk-filter-on-this-computer = Junk auf diesem Computer filtern

junk-filter-on-this-computer-caption = Lernt aus den E-Mails, die Sie in den Spam-Ordner und aus ihm heraus verschieben, und verschiebt neue E-Mails, die sicher Junk sind, in den Spam-Ordner. Es lernt auch, wenn es ausgeschaltet ist.

junk-sensitivity = Empfindlichkeit

junk-sensitivity-caption = Wie sicher er sein muss, bevor er E-Mails als Junk einstuft.

junk-sensitivity-cautious = Vorsichtig

junk-sensitivity-balanced = Ausgewogen

junk-sensitivity-aggressive = Aggressiv

junk-spare-known = E-Mails von bekannten Personen nie als Junk einstufen

junk-spare-known-caption = Personen in Ihrem Adressbuch und Personen, denen Sie geschrieben haben.

junk-mark-read = Junk als gelesen markieren

junk-reading-what-it-learned = Gelerntes wird gelesen …

junk-taught = Bisher { $spam } Junk- und { $ham } gute Nachrichten gelernt.

junk-needs-more = Er beginnt zu urteilen, sobald er { $spam } weitere Junk- und { $ham } weitere gute Nachrichten zum Lernen hat.

junk-learning = Lernt aus den E-Mails hier …

junk-checking = Ihre Posteingänge werden nach Junk durchsucht …

junk-forgetting = Gelerntes wird vergessen …

junk-learn-from-mail-here = Aus E-Mails hier lernen

junk-check-inboxes-now = Posteingänge jetzt prüfen

junk-forget-what-it-learned = Gelerntes vergessen …

junk-forget-for-good = Endgültig vergessen

junk-keep-it = Behalten

junk-learn-caption = „Aus E-Mails hier lernen“ nimmt den Spam-Ordner jedes Kontos als Junk und die gelesenen E-Mails im Posteingang als gut. Was er lernt, bleibt auf diesem Computer, gespeichert als verschlüsselte Fingerabdrücke statt als Wörter.

junk-trained = { $total ->
    [0] Nichts Neues zu lernen: Aus den E-Mails hier wurde bereits gelernt.
   *[other] Aus { $spam } Junk- und { $ham } guten Nachrichten gelernt.
}

junk-couldnt-learn = Der Junk-Filter konnte nicht lernen: { $e }

junk-swept = { $count ->
    [0] Kein Junk in Ihren Posteingängen gefunden.
    [one] 1 Nachricht in den Spam-Ordner verschoben.
   *[other] { $shown } Nachrichten in den Spam-Ordner verschoben.
}

junk-couldnt-check = Junk konnte nicht überall verschoben werden: { $e }

junk-forgotten = Der Junk-Filter hat alles Gelernte vergessen.

junk-couldnt-forget = Der Junk-Filter konnte nicht vergessen: { $e }

junk-accounts = Konten, die der Junk-Filter beurteilt

junk-server-headers = Spam-Header der Server

junk-server-headers-caption = Mailserver mit Spamfilter (SpamAssassin, Rspamd, Microsoft 365) schreiben ihr Urteil in jede Nachricht. Vertrauen Sie ihm nur bei Servern, von denen Sie wissen, dass sie einen betreiben: Jeder kann solche Header schreiben. Ein Server, der E-Mails als kein Spam einstuft, hält sie nie aus dem Spam-Ordner heraus.

junk-trust-server = E-Mails, die sein Spamfilter als Spam einstuft, in den Spam-Ordner verschieben

junk-score = Junk ab Bewertung

junk-score-caption = Ihr eigener Schwellenwert für die Bewertungen von SpamAssassin, Rspamd und anderen. Microsofts Spam Confidence Level folgt seinem eigenen.

junk-score-servers-own = Urteil des Servers

junk-score-at-least = { $score } und höher

junk-engine-spamassassin = SpamAssassin

junk-engine-rspamd = Rspamd

junk-engine-microsoft = Microsoft 365 und Exchange

junk-engine-other = Andere Spam-Markierungen

junk-server-says-spam = { $engine } auf dem Server hat diese Nachricht als Spam markiert.

junk-server-says-spam-score = { $engine } auf dem Server hat diese Nachricht als Spam markiert (Bewertung { $score }).
