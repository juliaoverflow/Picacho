# Picacho auf Deutsch (übersetzt aus locales/en; dort stehen die Kommentare
# zu jeder Nachricht).

manage-translate-not-agreed = Picacho sendet keine E-Mails an { $service }, bis Sie es erlauben.

manage-translate-unavailable = Nichts auf diesem Gerät übersetzt zwischen diesen Sprachen.

manage-translate-incomplete = { $service } hat nicht die ganze Nachricht übersetzt.

manage-translate-couldnt-reach = { $service } war nicht erreichbar.

manage-translate-key-refused = { $service } hat seinen API-Schlüssel abgelehnt.

manage-translate-key-needed = { $service } verlangt einen API-Schlüssel: Setzen Sie { $variable } unter Einstellungen → Entwickler.

manage-translate-quota = Der API-Schlüssel für { $service } hat sein Kontingent vorerst aufgebraucht.

manage-translate-busy = { $service } erhält gerade zu viele Anfragen. Versuchen Sie es später erneut.

manage-translate-answered = { $service } antwortete mit Fehler { $status }.

manage-translate-answered-with = { $service } antwortete mit Fehler { $status }: { $message }

manage-translate-system-failed = { $service } konnte die Nachricht nicht übersetzen.

manage-translate-model-wont-load = Das Übersetzungsmodell { $model } lässt sich nicht laden. Löschen Sie es und laden Sie es erneut herunter.

translate-this-message-is-in = Diese Nachricht ist auf { $language }.

translate-translate = Übersetzen

translate-always-translate = { $language } immer übersetzen

translate-never-translate = { $language } nie übersetzen

translate-translating-from = Übersetzung aus dem { $language } …

translate-allow = { $service } erlauben

translate-download-instead = Stattdessen ein Modell herunterladen ({ $size })

translate-sends-to = Zum Übersetzen wird diese Nachricht auf { $language } an { $service } ({ $host }) gesendet.

translate-needs-download = Um { $language } auf diesem Gerät zu übersetzen, wird das zugehörige Envoy-Translate-Modell benötigt ({ $size } Download).

translate-download = Herunterladen

translate-downloading = Das Übersetzungsmodell für { $language } wird heruntergeladen … { $percent } %

translate-original-in = Das Original wird angezeigt, auf { $language }.

translate-translated-from = Aus dem { $language } übersetzt von { $service }.

translate-show-translation = Übersetzung anzeigen

translate-show-original = Original anzeigen

translate-couldnt = Diese Nachricht auf { $language } konnte nicht übersetzt werden: { $error }

translate-try-again = Erneut versuchen

translate-nothing-translates = Diese Nachricht ist auf { $language }, was noch nichts auf diesem Gerät übersetzt.

translate-nothing-translates-keys = Diese Nachricht ist auf { $language }. Picacho hat dafür noch kein Übersetzungsmodell, und kein Übersetzungsdienst ist eingerichtet: Setzen Sie { $variables } unter Einstellungen → Entwickler (oder in der Umgebung von Picacho), um einen zu verwenden.

translate-translation = Übersetzung

translate-translate-mail = E-Mails übersetzen

translate-translate-mail-caption = Anbieten, Nachrichten in Sprachen zu übersetzen, die Sie nicht lesen. Beim Ausschalten werden die von Picacho heruntergeladenen Übersetzungsmodelle gelöscht.

translate-into = Übersetzen in

translate-into-system = Die Sprache Ihres Systems

translate-target-system = Systemsprache ({ $language })

translate-always-title = Immer übersetzen

translate-always-caption = Nachrichten in diesen Sprachen werden übersetzt, sobald sie geöffnet werden.

translate-never-title = Keine Übersetzung anbieten

translate-never-caption = Sprachen, die Sie neben { $language } lesen.

translate-add = Hinzufügen

translate-services = Wer übersetzt

translate-services-caption = In dieser Reihenfolge versucht: Der erste, der die Sprache der Nachricht kennt, übersetzt sie. Verschlüsselte E-Mails werden nie irgendwohin gesendet.

translate-pill-on-device = Auf diesem Gerät

translate-pill-sends = Sendet E-Mails an { $host }

translate-asks-first = Fragt zuerst

translate-stop-allowing = Nicht mehr erlauben

translate-services-need-keys = Setzen Sie { $variables } unter Einstellungen → Entwickler (oder in der Umgebung von Picacho), um mit weiteren Diensten zu übersetzen.

translate-models = Envoy Translate

translate-own-models = Zuerst diese verwenden

translate-own-models-caption = Mit Envoy Translate auf diesem Gerät übersetzen, vor der Übersetzung des Systems und den Diensten.

translate-models-caption = Jede heruntergeladene Sprache übersetzt ins { $language }, etwa 80 MB.

translate-download-language = Sprache herunterladen

translate-language-size = { $language } · { $size }

translate-none-downloaded = Noch keine Sprachen heruntergeladen.

translate-no-models-into = Envoy Translate übersetzt noch nicht ins { $language }.

translate-no-models-here = Dieser Build von Picacho hat noch keine Envoy-Translate-Modelle zum Herunterladen.

translate-model-downloading = Wird heruntergeladen … { $percent } %

translate-delete = Löschen

translate-models-credit = Die eigenen Übersetzungsmodelle von Picacho, auf diesem Gerät. Erstellt aus den Modellen von Helsinki-NLPs OPUS-MT (Apache-2.0) und des HPLT-Projekts (CC-BY-4.0), von Picacho auf 8 Bit konvertiert.

translate-local-ai-link = Einstellungen für lokale KI

translate-mb = { $mb } MB

translate-local-ai-off = Aus. Envoy Translate, die eigenen Übersetzungsmodelle von Picacho, übersetzt E-Mails auf diesem Gerät, pro Sprache heruntergeladen.

translate-local-ai-none = Keine Envoy-Translate-Sprachen heruntergeladen.

translate-local-ai-downloaded = { $count ->
    [one] 1 Sprache heruntergeladen, { $size } MB
   *[other] { $count } Sprachen heruntergeladen, { $size } MB
}

translate-open-settings = Übersetzungseinstellungen
