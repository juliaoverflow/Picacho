# Picacho in French: a community translation of locales/en/organize.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

organize-mark-read = Marquer comme lu

organize-star = Suivre

organize-archive = Archiver

organize-spam = Indésirable

organize-trash = Corbeille

organize-move-to-folder = Déplacer vers un dossier

organize-label = Étiqueter

organize-text-to-look-for-as-newsletter = Texte à rechercher, comme newsletter@boutique.example

organize-folder-or-label-name = Nom du dossier ou de l'étiquette

organize-copy-to-folder = Copier vers un dossier

organize-forward = Transférer

organize-redirect = Rediriger

organize-reply-with-template = Répondre avec un modèle

organize-delete-permanently = Supprimer définitivement

organize-play-sound = Jouer un son

organize-run-command = Exécuter une commande

organize-addresses-to-send-to = Adresses, comme ana@example.com, equipe@example.com

organize-command-to-run = Commande, comme notify-send "Nouvelle facture"

organize-command-not-allowed-here = Sa commande ne s'exécute pas sur cet ordinateur tant que vous ne l'avez pas autorisée

organize-allow-command = Autoriser la commande

organize-when-mail-arrives = À l'arrivée du courrier

organize-after-sending = Après l'envoi

organize-no-templates-yet = Rédigez d'abord un modèle dans Réglages → Rédaction, puis choisissez-le ici.

organize-forward-caption = Envoyé depuis le compte comme un transfert, avec son texte et ses pièces jointes. Le courrier chiffré reste chiffré, ou n'est pas transféré.

organize-redirect-caption = Renvoyé tel quel, comme s'il leur avait été remis. Lorsque le compte envoie via l'API de son fournisseur (Gmail, Outlook, Exchange, Proton, JMAP), il est transféré en pièce jointe à la place.

organize-reply-caption = Chaque expéditeur la reçoit une fois par semaine au maximum. Les listes de diffusion, le courrier automatique et les adresses « no-reply » n'en reçoivent jamais.

organize-delete-caption = Supprimé définitivement, et non déplacé vers la corbeille. Gmail ne supprime que depuis la corbeille ; il y va donc dans la corbeille.

organize-command-caption = S'exécute sans interpréteur de commandes. La source du message est sur son entrée, et PICACHO_FROM, PICACHO_TO, PICACHO_SUBJECT, PICACHO_MESSAGE_ID, PICACHO_DATE, PICACHO_ACCOUNT et PICACHO_DIRECTION dans son environnement. Elle est arrêtée au bout d'une minute.

organize-copy-caption = Une copie est placée dans le dossier ; le message reste où il est.

organize-address-or-domain-to-block = Adresse ou @domaine à bloquer

organize-already-in-all-mail = Déjà dans Tous les messages

organize-started-in-drafts =
    { $n ->
        [one] { $n } brouillon créé dans les brouillons
       *[other] { $n } brouillons créés dans les brouillons
    }

organize-moving-to =
    { $n ->
        [one] Déplacement de { $n } message vers { $name }…
       *[other] Déplacement de { $n } messages vers { $name }…
    }

organize-unpin = Désépingler

organize-pin-to-top = Épingler en haut

organize-unmute-conversation = Réactiver la conversation

organize-mute-conversation = Mettre la conversation en sourdine

organize-watch-conversation = Surveiller la conversation

organize-stop-watching-conversation = Ne plus surveiller la conversation

organize-watched-conversation = Conversation surveillée

organize-print = Imprimer…

organize-unblock = Débloquer { $from }

organize-block = Bloquer { $from }

organize-group-by-conversation = Grouper par conversation

organize-comfortable-rows = Lignes confortables

organize-compact-rows = Lignes compactes

organize-reader-beside-list = Lecteur à côté de la liste

organize-reader-below-list = Lecteur sous la liste

organize-conversation-unmuted = Conversation réactivée

organize-conversation-muted-new-messages-in-it = Conversation mise en sourdine : ses nouveaux messages sont marqués comme lus et non signalés

organize-conversation-watched-new-messages-in-it = Conversation surveillée : ses nouveaux messages sont mis en évidence et toujours signalés

organize-stopped-watching-conversation = Conversation plus surveillée

organize-blocked-their-mail-goes-to-trash = { $from } bloqué : son courrier va dans la corbeille

organize-unblocked = { $from } débloqué

organize-type-an-address-or-and-a = Saisissez une adresse, ou @ suivi d'un domaine

organize-saved-its-in-the-sidebar-under = Enregistré : il est dans la barre latérale sous Recherches enregistrées

organize-type-the-folder-or-labels-name = Saisissez le nom du dossier ou de l'étiquette

organize-a-rule-couldnt-be-applied = Une règle n'a pas pu être appliquée : { $e }

organize-add-a-rule-or-block-a = Ajoutez d'abord une règle ou bloquez un expéditeur

organize-no-mail-in-your-inboxes-matches = Aucun message de vos boîtes de réception ne correspond aux règles

organize-rules-applied-to-1-message = Règles appliquées à 1 message

organize-rules-applied-to-messages =
    { $count ->
        [one] Règles appliquées à { $shown } message
       *[other] Règles appliquées à { $shown } messages
    }

organize-rules-couldnt-be-applied-everywhere = Les règles n'ont pas pu être appliquées partout : { $e }

organize-searching-message-text = Recherche dans le texte des messages…

organize-includes-mail-similar-in-meaning = Inclut le courrier de sens proche

organize-asking-the-server-about-mail-not = Interrogation du serveur sur le courrier pas encore téléchargé…

organize-save-search = Enregistrer la recherche

organize-search-all-mail-on-this-computer = Rechercher dans tout le courrier de cet appareil

organize-search-in-folder = Rechercher dans { $folder }

organize-back-to-where-you-were = @Retour à l'endroit où vous étiez

organize-results-on-this-computer = Résultats sur cet appareil

organize-no-messages-found-in-every-accounts = Aucun message trouvé dans le courrier de tous les comptes

organize-1-message-from-every-accounts-mail = 1 message, issu du courrier de tous les comptes

organize-messages-from-every-accounts-mail =
    { $count ->
        [one] { $shown } message, issu du courrier de tous les comptes
       *[other] { $shown } messages, issus du courrier de tous les comptes
    }

organize-saved-searches = RECHERCHES ENREGISTRÉES

organize-open = Ouvrir

organize-remove-saved-search = Supprimer la recherche enregistrée

organize-comfortable = Confortable

organize-compact = Compact

organize-beside-the-list = À côté de la liste

organize-below-the-list = Sous la liste

organize-layout = Disposition

organize-rows = Lignes

organize-reader = Lecteur

organize-group-by-conversation-2 = Grouper par conversation

organize-saved-searches-2 = Recherches enregistrées

organize-search-then-choose-save-search-beside = Recherchez, puis choisissez Enregistrer la recherche à côté du champ de recherche.

organize-blocked-senders = Expéditeurs bloqués

organize-unblock-2 = Débloquer

organize-block-2 = Bloquer

organize-rules = Règles

organize-remove-rule = @Supprimer la règle

organize-when = Quand

organize-applying = Application…

organize-apply-rules-now = Appliquer les règles maintenant

organize-add-rule = Ajouter la règle

organize-dont-notify = Ne pas notifier

organize-header-name = En-tête, comme X-Mailer

organize-then-stop = Les règles suivantes ne s'appliquent pas à ce qu'elle reconnaît

organize-being-changed-below = En cours de modification ci-dessous

organize-move-up = @Monter

organize-edit-rule = Modifier

organize-remove-part = Supprimer « { $part } »

organize-attachment-condition = Courrier avec pièces jointes (activez « Ne correspond pas » pour le courrier sans)

organize-new-rule = Nouvelle règle

organize-change-rule = Modifier la règle

organize-all-conditions = Toutes les conditions

organize-any-condition = Une condition quelconque

organize-doesnt-match = Ne correspond pas

organize-add-condition = Ajouter une condition

organize-then = puis

organize-add-action = Ajouter une action

organize-stop-other-rules = S'arrêter après cette règle

organize-stop-other-rules-caption = Les règles suivantes ne s'appliquent pas au courrier que celle-ci reconnaît

organize-cancel = Annuler

organize-save-rule = Enregistrer la règle

organize-favorites = FAVORIS

organize-favorites-label = Dossiers favoris

organize-add-to-favorites = Ajouter aux favoris

organize-remove-from-favorites = Retirer des favoris

organize-too-many-favorites = Vous pouvez garder jusqu'à { $n } dossiers favoris.

organize-sidebar-move-up = Monter

organize-sidebar-move-down = Descendre

organize-new-virtual-folder = Nouveau dossier virtuel…

organize-new-virtual-folder-with-this = Nouveau dossier virtuel avec ce dossier…

organize-new-virtual-folder-title = Nouveau dossier virtuel

organize-edit-virtual-folder = Modifier le dossier virtuel

organize-edit-saved-search = Modifier…

organize-virtual-folder-name = Nom (facultatif)

organize-virtual-folder-name-label = Nom

organize-virtual-folder-query = Laissez vide pour tout ce qui est dans les dossiers

organize-virtual-folder-query-label = Recherche

organize-virtual-folder-query-caption = Ce qu'il faut lister parmi les dossiers choisis, tel que saisi dans le champ de recherche : is:unread, from:ana, has:attachment…

organize-virtual-folder-folders = Dossiers

organize-virtual-folder-folders-caption = Choisissez les dossiers où chercher. Ils peuvent appartenir à différents comptes.

organize-virtual-folder-folders-chosen =
    { $n ->
        [one] 1 dossier choisi
       *[other] { $n } dossiers choisis
    }

organize-virtual-folder-save = Enregistrer le dossier virtuel

organize-virtual-folder-choose-folders = Choisissez au moins un dossier où le dossier virtuel doit chercher.

organize-virtual-folder-too-many-folders = Un dossier virtuel peut chercher dans { $n } dossiers au plus.

organize-virtual-folder-folders-gone = Les dossiers où ce dossier virtuel cherchait n'existent plus.

organize-too-many-saved-searches = Il y a trop de recherches enregistrées. Supprimez-en une pour en enregistrer une autre.

organize-virtual-folder-and-more = { $names } et { $n } de plus

organize-virtual-folder-tip = { $query }, dans { $folders }

organize-virtual-folder-tip-all = Tout dans { $folders }

organize-virtual-folder-in = Dans { $folders }

organize-virtual-folder-everything = Tout

organize-saved-search-everywhere = Dans le courrier de tous les comptes

organize-saved-search-found-nothing = Aucun message trouvé

organize-saved-search-found =
    { $count ->
        [one] { $shown } message
       *[other] { $shown } messages
    }

organize-favorites-2 = Dossiers favoris

organize-favorites-empty = Choisissez Ajouter aux favoris dans le menu d'un dossier pour le garder en haut de la barre latérale.

organize-favorite-not-here = Non affiché : son compte ou son dossier n'est pas ici, ou n'est pas dans cet espace de travail

organize-favorite-move-down = @Descendre

organize-run-extension = Envoyer à l'extension

organize-no-extensions-yet = Aucune extension n'est encore installée sur cet ordinateur : voir Extensions ci-dessous.

organize-extension-caption = L'extension reçoit l'expéditeur, les destinataires, l'objet et la date du message, ainsi que ce que son extension.json lui permet de lire. Sa réponse peut seulement marquer, marquer d'une étoile, étiqueter ou ajouter une note, comme son extension.json l'autorise.

organize-extension-not-installed-here = Son extension n'est pas installée sur cet ordinateur

organize-extension-not-allowed-here = Son extension ne s'exécute pas sur cet ordinateur tant que vous ne l'autorisez pas
organize-run-plugin = Envoyer à un plugin
organize-no-plugin-rules = Aucun plugin autorisé ne propose encore d'action pour les règles : voir Réglages → Plugins.
organize-plugin-caption = Le plugin reçoit l'expéditeur, les destinataires, l'objet et la date du message, et ce que Réglages → Plugins lui permet de lire. Sa réponse peut seulement marquer, suivre d'une étoile, ajouter un libellé ou une note, comme vous l'avez autorisé.
organize-plugin-not-installed-here = Son plugin n'est pas installé sur cet appareil
organize-plugin-not-allowed-here = Son plugin n'est pas autorisé sur cet appareil : voir Réglages → Plugins

organize-extensions-title = Extensions

organize-extensions-none = Aucune extension pour l'instant. Une extension est un dossier dans { $path } contenant un extension.json qui désigne son programme et ce qu'il peut lire et faire : une app de notes, un outil de suivi de tickets ou un CRM peuvent alors recevoir des messages depuis les règles et depuis le menu d'un message, sous forme de JSON typé.

organize-extensions-intro = Les extensions sont des dossiers dans { $path }. Chacune ne s'exécute qu'une fois autorisée ici, et redemande l'autorisation si son extension.json modifie ce qu'elle exécute ou peut faire.

organize-extensions-confined = Sur cet ordinateur, une extension n'écrit que dans son propre dossier et ceux que son extension.json nomme, et n'utilise le réseau que si son extension.json indique "network": true.

organize-extensions-confined-files = Sur cet ordinateur, une extension n'écrit que dans son propre dossier et ceux que son extension.json nomme ; ce système ne peut pas lui interdire le réseau.

organize-extensions-not-confined = Ce système ne peut pas cantonner une extension à ses propres dossiers ni lui interdire le réseau : elle s'exécute avec vos droits, comme tout programme que vous installez.

organize-extensions-uses-network = Utilise le réseau.

organize-extensions-writes-to = Écrit dans { $places }.

organize-extensions-show-folder = Afficher le dossier

organize-extensions-not-allowed = Non autorisée sur cet ordinateur : les règles et les menus ne l'exécutent pas.

organize-extensions-reads-envelope = l'expéditeur, les destinataires, l'objet et la date

organize-extensions-reads-text = le texte du message

organize-extensions-reads-source = le message entier

organize-extensions-writes-mark = marquer comme lu ou non lu

organize-extensions-writes-star = marquer d'une étoile

organize-extensions-writes-label = ajouter des étiquettes

organize-extensions-writes-note = ajouter à la note

organize-extensions-permissions = Reçoit { $reads }. Peut { $writes }.

organize-extensions-permissions-read-only = Reçoit { $reads }. Ne change rien.

organize-extensions-send-to = Envoyer à { $name }

organize-extensions-sending = Envoi à { $name }…

organize-extensions-answered = { $name } : { $log }

organize-extensions-sent = { $count ->
    [one] Envoyé à { $name }.
   *[other] { $count } messages envoyés à { $name }.
}

organize-extensions-refused = { $count ->
    [one] Elle a demandé une chose qui n'est pas autorisée, laissée de côté.
   *[other] Elle a demandé { $count } choses qui ne sont pas autorisées, laissées de côté.
}

# A conversation's row in the message list, shown as a tree of its replies
organize-open-conversation = Ouvrir la conversation

organize-close-conversation = Fermer la conversation
