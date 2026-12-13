# Picacho auf Deutsch (übersetzt aus locales/en/ask.ftl; dort stehen die Kommentare zu jeder Nachricht).

ask-turn-on-first = Schalte zuerst „Postfach fragen“ unter Einstellungen → Lokale KI ein.

ask-type-a-question = Gib eine Frage ein.

ask-no-model = Hier kann noch kein Modell antworten. Richte einen Modellserver ein oder lade Qwen3 unter Zusammenfassungen herunter.

ask-empty-answer = { $model } hat keine Antwort gegeben.

ask-server-bad-address = Das ist keine Serveradresse. Verwende http:// oder https:// mit einem Host, etwa http://127.0.0.1:11434.

ask-server-off = Deine Organisation erlaubt nicht, E-Mails an Modellserver zu senden.

ask-server-internet = Dieser Server ist im Internet. Nur Server auf diesem Gerät oder in deinem eigenen Netzwerk sind möglich.

ask-server-not-this-computer = Hier ist nur ein Modellserver auf diesem Gerät möglich.

ask-server-unresolved = Der Name dieses Servers wurde nicht gefunden.

ask-server-unreachable = Der Modellserver ist nicht erreichbar.

ask-server-answered = Der Modellserver antwortete { $status }.

ask-server-unreadable = Die Antwort des Modellservers ist nicht lesbar.

ask-server-choose-a-model = Wähle ein Modell.

ask-server-bad-key = Dieser Schlüssel kann nicht verwendet werden.

ask-server-kind-other = Anderer Server

ask-policy-sets-no-model-servers = E-Mails werden nie an Modellserver gesendet.

ask-policy-sets-model-servers-here = Nur Modellserver auf diesem Gerät sind möglich.

ask-policy-invalid-model-servers = Die Richtlinie { $key } ist ungültig, daher wird nichts an Modellserver gesendet.

ask-inbox-ask-your-inbox = Postfach fragen

ask-inbox-palette-keywords = Frage Antwort KI suchen E-Mail

ask-inbox-placeholder = Frag etwas zu deinen E-Mails, etwa „Wann verlängert sich meine Autoversicherung?“

ask-inbox-ask = Fragen

ask-inbox-stop = Stopp

ask-inbox-caption = Antworten stammen aus E-Mails, Anhängen, Terminen und Notizen auf diesem Gerät, mit einem Link zur Quelle jeder Angabe.

ask-inbox-searching = Durchsuche deine E-Mails …

ask-inbox-writing = { $model } schreibt die Antwort …

ask-inbox-writing-plain = Antwort wird geschrieben …

ask-inbox-nothing-found = Nichts auf diesem Gerät passt. Versuch es mit anderen Wörtern.

ask-inbox-uncited = Diese Antwort nennt keine Quelle. Prüfe sie, bevor du dich darauf verlässt.

ask-inbox-sources = Quellen

ask-inbox-page = Seite { $page }

ask-inbox-answered-by = { $count ->
    [one] Beantwortet von { $model } aus 1 Element auf diesem Gerät.
   *[other] Beantwortet von { $model } aus { $count } Elementen auf diesem Gerät.
}

ask-inbox-check = E-Mails können versuchen, ein Modell zu täuschen. Prüfe Wichtiges in den Quellen.

ask-inbox-withheld = { $count ->
    [one] 1 verschlüsseltes Element wurde dem Modellserver nicht gegeben.
   *[other] { $count } verschlüsselte Elemente wurden dem Modellserver nicht gegeben.
}

ask-inbox-switch-caption = Beantwortet Fragen aus E-Mails, Anhängen, Terminen und Notizen auf diesem Gerät, mit Links zur Quelle jeder Antwort.

ask-inbox-who = Eine Frage stellen

ask-inbox-who-caption = Ein Modellserver antwortet, wenn einer eingerichtet ist, sonst Apples Modell, Gemini Nano oder Qwen3, wenn es auf diesem Gerät ist. Auch in der Befehlspalette.

ask-inbox-open = „Postfach fragen“ öffnen

ask-inbox-use-a-server = Einen Modellserver verwenden

ask-inbox-server-caption = Ollama, llama.cpp, LM Studio oder ein anderer Server mit OpenAI-kompatibler API, auf diesem Gerät oder in deinem eigenen Netzwerk. Verschlüsselte E-Mails gehen nur an einen auf diesem Gerät.

ask-inbox-server-caption-here = Ollama, llama.cpp, LM Studio oder ein anderer Server mit OpenAI-kompatibler API, auf diesem Gerät.

ask-inbox-server-kind = Server

ask-inbox-address = Adresse

ask-inbox-address-caption = Leer lassen für die übliche Adresse des Servers auf diesem Gerät. Ein Server in deinem Netzwerk oder Tailnet: seine Adresse dort, etwa http://192.168.1.20:11434.

ask-inbox-model = Modell

ask-inbox-find-models = Modelle suchen

ask-inbox-no-models = Der Server nennt keine Modelle.

ask-inbox-key = Schlüssel

ask-inbox-key-caption = Nur wenn der Server einen verlangt. Wird im Schlüsselbund des Systems gespeichert.

ask-inbox-key-kept = Ein Schlüssel ist im Schlüsselbund des Systems gespeichert. Gib einen anderen ein, um ihn zu ersetzen.

ask-inbox-key-placeholder = Schlüssel

ask-inbox-forget-key = Schlüssel vergessen

ask-inbox-context = Kontext

ask-inbox-context-caption = Wie viel das Modell auf einmal liest. Mehr findet mehr, wenn der Server dafür eingerichtet ist.

ask-inbox-context-k = { $size }K

ask-inbox-save = Sichern

ask-inbox-saving = Wird gesichert …

ask-inbox-server-saved = Gesichert.

ask-server-service-name = Dein Modellserver

ask-server-private = Verschlüsselte E-Mails gehen an keinen Modellserver auf einem anderen Computer, und nichts auf diesem Gerät fasst sie zusammen.

ask-inbox-server-summaries = Für Zusammenfassungen verwenden

ask-inbox-server-summaries-caption = Neue E-Mails werden beim Eintreffen zum Zusammenfassen an den Server gesendet. Verschlüsselte nur an einen Server auf diesem Gerät.

ask-inbox-server-writing = Für die Schreibhilfe verwenden

ask-inbox-server-writing-caption = Dein Entwurf und die Nachricht, auf die du antwortest, gehen an den Server, wenn du Hilfe anforderst. Verschlüsselte E-Mails nur an einen Server auf diesem Gerät.
