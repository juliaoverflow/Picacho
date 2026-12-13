# Picacho in French: a translation of locales/en/ask.ftl (see that file for each message's comments).

ask-turn-on-first = Activez d’abord Interroger la boîte dans Réglages → IA locale.

ask-type-a-question = Tapez une question.

ask-no-model = Aucun modèle ne peut encore répondre ici. Configurez un serveur de modèles ou téléchargez Qwen3 dans Résumés.

ask-empty-answer = { $model } n’a donné aucune réponse.

ask-server-bad-address = Ce n’est pas l’adresse d’un serveur. Utilisez http:// ou https:// avec un hôte, comme http://127.0.0.1:11434.

ask-server-off = Votre organisation n’autorise pas l’envoi de courriels à des serveurs de modèles.

ask-server-internet = Ce serveur est sur internet. Seuls les serveurs sur cet appareil ou sur votre propre réseau peuvent être utilisés.

ask-server-not-this-computer = Seul un serveur de modèles sur cet appareil peut être utilisé ici.

ask-server-unresolved = Le nom de ce serveur est introuvable.

ask-server-unreachable = Impossible de joindre le serveur de modèles.

ask-server-answered = Le serveur de modèles a répondu { $status }.

ask-server-unreadable = La réponse du serveur de modèles est illisible.

ask-server-choose-a-model = Choisissez un modèle.

ask-server-bad-key = Cette clé ne peut pas être utilisée.

ask-server-kind-other = Autre serveur

ask-policy-sets-no-model-servers = Le courrier n’est jamais envoyé à des serveurs de modèles.

ask-policy-sets-model-servers-here = Seuls les serveurs de modèles sur cet appareil peuvent être utilisés.

ask-policy-invalid-model-servers = Le réglage { $key } de la politique n’est pas valide, donc rien n’est envoyé aux serveurs de modèles.

ask-inbox-ask-your-inbox = Interroger la boîte

ask-inbox-palette-keywords = question réponse IA rechercher courrier

ask-inbox-placeholder = Posez une question sur votre courrier, comme « Quand mon assurance auto est-elle renouvelée ? »

ask-inbox-ask = Demander

ask-inbox-stop = Arrêter

ask-inbox-caption = Les réponses viennent des courriels, pièces jointes, événements et notes de cet appareil, avec un lien vers la source de chaque fait.

ask-inbox-searching = Recherche dans votre courrier…

ask-inbox-writing = { $model } rédige la réponse…

ask-inbox-writing-plain = Rédaction de la réponse…

ask-inbox-nothing-found = Rien sur cet appareil ne correspond. Essayez d’autres mots.

ask-inbox-uncited = Cette réponse ne cite rien. Vérifiez-la avant de vous y fier.

ask-inbox-sources = Sources

ask-inbox-page = page { $page }

ask-inbox-answered-by = { $count ->
    [one] Réponse de { $model } à partir de 1 élément de cet appareil.
   *[other] Réponse de { $model } à partir de { $count } éléments de cet appareil.
}

ask-inbox-check = Un courriel peut tenter de tromper un modèle. Vérifiez l’essentiel dans les sources.

ask-inbox-withheld = { $count ->
    [one] 1 élément chiffré a été écarté pour le serveur de modèles.
   *[other] { $count } éléments chiffrés ont été écartés pour le serveur de modèles.
}

ask-inbox-switch-caption = Répond aux questions à partir des courriels, pièces jointes, événements et notes de cet appareil, avec des liens vers la source de chaque réponse.

ask-inbox-who = Poser une question

ask-inbox-who-caption = Un serveur de modèles répond s’il est configuré, sinon le modèle d’Apple, Gemini Nano ou Qwen3 s’il est sur cet appareil. Aussi dans la palette de commandes.

ask-inbox-open = Ouvrir Interroger la boîte

ask-inbox-use-a-server = Utiliser un serveur de modèles

ask-inbox-server-caption = Ollama, llama.cpp, LM Studio ou un autre serveur avec une API compatible OpenAI, sur cet appareil ou votre propre réseau. Le courrier chiffré ne va qu’à un serveur sur cet appareil.

ask-inbox-server-caption-here = Ollama, llama.cpp, LM Studio ou un autre serveur avec une API compatible OpenAI, sur cet appareil.

ask-inbox-server-kind = Serveur

ask-inbox-address = Adresse

ask-inbox-address-caption = Laissez vide pour l’adresse habituelle du serveur sur cet appareil. Pour un serveur sur votre réseau ou tailnet, son adresse là-bas, comme http://192.168.1.20:11434.

ask-inbox-model = Modèle

ask-inbox-find-models = Trouver les modèles

ask-inbox-no-models = Le serveur ne liste aucun modèle.

ask-inbox-key = Clé

ask-inbox-key-caption = Seulement si le serveur en demande une. Conservée dans le trousseau du système.

ask-inbox-key-kept = Une clé est conservée dans le trousseau du système. Tapez-en une autre pour la remplacer.

ask-inbox-key-placeholder = Clé

ask-inbox-forget-key = Oublier la clé

ask-inbox-context = Contexte

ask-inbox-context-caption = Ce que le modèle lit d’un coup. Plus grand trouve davantage, si le serveur est réglé pour.

ask-inbox-context-k = { $size }K

ask-inbox-save = Enregistrer

ask-inbox-saving = Enregistrement…

ask-inbox-server-saved = Enregistré.

ask-server-service-name = Votre serveur de modèles

ask-server-private = Le courrier chiffré n’est pas envoyé à un serveur de modèles sur un autre ordinateur, et rien sur cet appareil ne le résume.

ask-inbox-server-summaries = L’utiliser pour les résumés

ask-inbox-server-summaries-caption = Le nouveau courrier est envoyé au serveur pour être résumé dès son arrivée. Le courrier chiffré, seulement à un serveur sur cet appareil.

ask-inbox-server-writing = L’utiliser pour l’aide à la rédaction

ask-inbox-server-writing-caption = Votre brouillon et le message auquel vous répondez sont envoyés au serveur quand vous demandez de l’aide. Le courrier chiffré, seulement à un serveur sur cet appareil.
