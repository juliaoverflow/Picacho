# Picacho in French: a community translation of locales/en/local-ai.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

local-ai-hide-code = Masquer le code

local-ai-show-code = Afficher le code

local-ai-copy-code = Copier le code

local-ai-this-messages-sign-in-code-is = Le code de connexion de ce message est affiché.

local-ai-this-messages-sign-in-code-is-2 = Le code de connexion de ce message est masqué.

local-ai-code-copied = Code copié

local-ai-code-copied-cleared-after =
    { $minutes ->
        [one] Code copié. Il sera effacé du presse-papiers dans { $minutes } minute.
       *[other] Code copié. Il sera effacé du presse-papiers dans { $minutes } minutes.
    }

local-ai-code-not-copied = Cela ne ressemble pas à un code de connexion ; il n'a donc pas été copié. Affichez le code pour le copier vous-même.

local-ai-the-code-model-isnt-ready = Le modèle de codes de connexion n'est pas encore prêt ; le code ne peut donc pas être repéré. Affichez le code pour le copier vous-même.

local-ai-picacho-forgot-which-replies-you-chose = Picacho a oublié les réponses que vous avez choisies et écartées

local-ai-deleted-the = Supprimé : { $to_lowercase }

local-ai-try-again = Réessayer

local-ai-local-ai = IA locale

local-ai-turning-this-off-deletes-every-model = La désactiver supprime tous les modèles qu'elle a téléchargés.

local-ai-features = Fonctionnalités

local-ai-hide-sign-in-codes = Masquer les codes de connexion

local-ai-find-two-factor-verification-and-sign = Afficher les codes de connexion sous la forme { $b }{ $b }{ $b }{ $b }{ $b }{ $b } dans les objets et les notifications. Téléchargement de { $size }.

local-ai-understand-typed-dates = Comprendre les dates saisies

local-ai-type-when-to-snooze-a-message = Mettez en attente ou programmez un envoi avec des mots comme « demain à 6 h ». Téléchargement de { $size }.

local-ai-find-tracking-numbers = Repérer les numéros de suivi

local-ai-confirm-the-tracking-numbers-found-in = Repérer les numéros de suivi plus fiablement. Téléchargement de { $size }.

local-ai-suggest-replies = Suggérer des réponses

local-ai-offer-a-few-short-replies-under = Proposer de courtes réponses sous les messages reçus. Téléchargement de { $size }.

local-ai-picacho-remembers-which-suggested-replies-you = Picacho se souvient des réponses suggérées que vous choisissez.

local-ai-picacho-remembers-which-suggested-replies-you-2 = Picacho se souvient des réponses suggérées que vous choisissez, et de { $hidden } que vous avez écartées.

local-ai-forget = Oublier

local-ai-models = Modèles

local-ai-on-this-computer = { $size } sur cet appareil.

local-ai-installing = Installation…

local-ai-downloading-of = Téléchargement… { $percent } % de { $size }

local-ai-installed = Installé · { $size }

local-ai-not-installed-download = Non installé · téléchargement de { $size }

local-ai-used-by = { $detail } · Utilisé par { $features }

local-ai-delete-model = @Supprimer le modèle

local-ai-delete-the = Supprimer { $model } ({ $size }) ?

local-ai-deleting-it-turns-off-these-features =
    { $count ->
        [one] Le supprimer désactive cette fonctionnalité :
       *[other] Le supprimer désactive ces fonctionnalités :
    }

local-ai-turning-the-feature-on-again-downloads = Réactiver la fonctionnalité télécharge de nouveau le modèle.

local-ai-cancel = Annuler

local-ai-delete = Supprimer

local-ai-delete-model-2 = Supprimer le modèle

local-ai-mb = { $mb } Mo

local-ai-sort-the-inbox = Trier la boîte de réception

local-ai-sort-the-inbox-caption = Un modèle de { $size } lit l'expéditeur, l'objet et l'aperçu de chaque message pour choisir sa catégorie là où les règles hésitent, et apprend du courrier que vous déplacez

local-ai-semantic-search = Recherche par le sens

local-ai-semantic-search-caption = Un modèle de { $size } trouve le courrier qui parle de ce que vous cherchez, pas seulement celui qui contient ses mots : « confirmation de vol de l'automne dernier » trouve la réservation de la compagnie aérienne d'octobre. L'objet et le texte de chaque message sont lus une seule fois, en arrière-plan

local-ai-semantic-ready = { $count ->
        [one] { $shown } message peut être retrouvé par le sens.
       *[other] Les { $shown } messages peuvent être retrouvés par le sens.
    }

local-ai-semantic-indexing = { $count ->
        [one] Lecture des messages pour la recherche par le sens : { $done } sur { $shown }…
       *[other] Lecture des messages pour la recherche par le sens : { $done } sur { $shown }…
    }

local-ai-picacho-learned-from-messages-you-moved =
    { $count ->
        [one] Picacho a appris de { $count } message que vous avez déplacé vers une autre catégorie.
       *[other] Picacho a appris de { $count } messages que vous avez déplacés vers une autre catégorie.
    }

local-ai-picacho-forgot-how-you-sorted = Picacho a oublié ce qu'il avait appris du courrier que vous avez déplacé.

local-ai-translation = Traduction

local-ai-ocr-text-in-pictures = Texte dans les images

local-ai-ocr-read-text-in-pictures = Lire le texte des images et des numérisations

local-ai-ocr-read-text-in-pictures-caption = Les pièces jointes qui sont des images, et les PDF qui sont des numérisations, sont lus par Tesseract sur cet ordinateur afin que la recherche trouve leurs mots. Rien n'est téléchargé et rien ne quitte l'ordinateur ; le courrier déjà présent est lu en arrière-plan.

local-ai-ocr-looking = Recherche de Tesseract…

local-ai-ocr-found = Tesseract { $version }, lecture de { $languages }.

local-ai-ocr-not-found = Tesseract n'est pas installé. Installez-le avec votre gestionnaire de paquets (tesseract-ocr), Homebrew (brew install tesseract) ou son installeur Windows, puis redémarrez Picacho, ou indiquez le programme dans { $variable }.

local-ai-writing-help = Aide à la rédaction

local-ai-writing-help-me-write = M'aider à écrire

local-ai-writing-help-me-write-caption = Dans l'éditeur, suggère des réponses, développe des notes en message complet, change le ton d'un brouillon et le corrige. Fonctionne sur cet appareil : rien de ce que vous écrivez n'est envoyé ni conservé. Rien ne s'exécute tant que vous ne le demandez pas.

local-ai-writing-who = Qui aide

local-ai-writing-checking = Vérification de ce que cet appareil propose…

local-ai-writing-ready = { $service } aide à écrire en { $language }.

local-ai-writing-plan-download = Téléchargez { $model } ci-dessous pour obtenir de l'aide à écrire en { $language }.

local-ai-writing-unavailable = Rien sur cet appareil n'aide à écrire en { $language }.

local-ai-writing-replies-on-open = Suggérer des réponses dès le début d'une rédaction

local-ai-writing-replies-on-open-caption = Quand vous répondez à un message sans avoir encore rien écrit, suggère quelques réponses courtes. Chaque suggestion exécute le modèle sur cet appareil.
