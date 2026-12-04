# Picacho in French: a community translation of locales/en/translate.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

manage-translate-not-agreed = Picacho n'enverra pas de courrier à { $service } tant que vous ne l'aurez pas autorisé.

manage-translate-unavailable = Rien sur cet appareil ne traduit entre ces langues.

manage-translate-incomplete = { $service } n'a pas traduit le message en entier.

manage-translate-couldnt-reach = Impossible de joindre { $service }.

manage-translate-key-refused = { $service } a refusé sa clé d'API.

manage-translate-key-needed = { $service } demande une clé d'API : définissez { $variable } dans Réglages → Développeur.

manage-translate-quota = La clé d'API de { $service } a épuisé son quota pour le moment.

manage-translate-busy = { $service } reçoit trop de requêtes en ce moment. Réessayez plus tard.

manage-translate-answered = { $service } a répondu avec l'erreur { $status }.

manage-translate-answered-with = { $service } a répondu avec l'erreur { $status } : { $message }

manage-translate-system-failed = { $service } n'a pas pu traduire le message.

manage-translate-model-wont-load = Le modèle de traduction { $model } ne se charge pas. Supprimez-le et téléchargez-le de nouveau.

translate-this-message-is-in = Ce message est en { $language }.

translate-translate = Traduire

translate-always-translate = Toujours traduire : { $language }

translate-never-translate = Ne jamais traduire : { $language }

translate-translating-from = Traduction depuis : { $language }…

translate-allow = Autoriser { $service }

translate-download-instead = Télécharger plutôt un modèle ({ $size })

translate-sends-to = Traduire ce message en { $language } l'envoie à { $service } ({ $host }).

translate-needs-download = Traduire le { $language } sur cet appareil nécessite son modèle Envoy Translate (téléchargement de { $size }).

translate-download = Télécharger

translate-downloading = Téléchargement du modèle de traduction { $language }… { $percent } %

translate-original-in = Affichage de l'original, en { $language }.

translate-translated-from = Traduit depuis : { $language } par { $service }.

translate-show-translation = Afficher la traduction

translate-show-original = Afficher l'original

translate-couldnt = Impossible de traduire ce message en { $language } : { $error }

translate-try-again = Réessayer

translate-nothing-translates = Ce message est en { $language }, que rien sur cet appareil ne traduit pour l'instant.

translate-nothing-translates-keys = Ce message est en { $language }. Picacho n'a pas encore de modèle de traduction pour cette langue, et aucun service de traduction n'est configuré : définissez { $variables } dans Réglages → Développeur (ou dans l'environnement de Picacho) pour en utiliser un.

translate-translation = Traduction

translate-translate-mail = Traduire le courrier

translate-translate-mail-caption = Proposer de traduire les messages écrits dans des langues que vous ne lisez pas. Désactiver cette option supprime les modèles de traduction téléchargés par Picacho.

translate-into = Traduire en

translate-into-system = La langue de votre système

translate-target-system = Langue du système ({ $language })

translate-always-title = Toujours traduire

translate-always-caption = Les messages dans ces langues sont traduits dès leur ouverture.

translate-never-title = Ne pas proposer de traduire

translate-never-caption = Les langues que vous lisez en plus de { $language }.

translate-add = Ajouter

translate-services = Qui traduit

translate-services-caption = Essayés dans cet ordre : le premier qui connaît la langue du message le traduit. Le courrier chiffré n'est jamais envoyé nulle part.

translate-pill-on-device = Sur cet appareil

translate-pill-sends = Envoie le courrier à { $host }

translate-asks-first = Demande d'abord

translate-stop-allowing = Ne plus autoriser

translate-services-need-keys = Définissez { $variables } dans Réglages → Développeur (ou dans l'environnement de Picacho) pour traduire avec d'autres services.

translate-models = Envoy Translate

translate-own-models = Les utiliser en premier

translate-own-models-caption = Traduire sur cet appareil avec Envoy Translate avant la traduction et les services du système.

translate-models-caption = Chaque langue téléchargée se traduit en { $language }, environ 80 Mo.

translate-download-language = Télécharger une langue

translate-language-size = { $language } · { $size }

translate-none-downloaded = Aucune langue téléchargée pour l'instant.

translate-no-models-into = Envoy Translate ne traduit pas encore vers { $language }.

translate-no-models-here = Cette version de Picacho n'a pas encore de modèle Envoy Translate à télécharger.

translate-model-downloading = Téléchargement… { $percent } %

translate-delete = Supprimer

translate-models-credit = Les propres modèles de traduction de Picacho, sur cet appareil. Construits à partir des modèles OPUS-MT de Helsinki-NLP (Apache-2.0) et de ceux du projet HPLT (CC-BY-4.0), convertis en 8 bits par Picacho.

translate-local-ai-link = Réglages de l'IA locale

translate-mb = { $mb } Mo

translate-local-ai-off = Désactivé. Envoy Translate, les propres modèles de traduction de Picacho, traduit le courrier sur cet appareil, téléchargé par langue.

translate-local-ai-none = Aucune langue Envoy Translate téléchargée.

translate-local-ai-downloaded =
    { $count ->
        [one] 1 langue téléchargée, { $size } Mo
       *[other] { $count } langues téléchargées, { $size } Mo
    }

translate-open-settings = Réglages de traduction
