# Picacho in French: a community translation of locales/en/composer.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

composer-recipients = Destinataires

composer-cc = Cc

composer-bcc = Cci

composer-where-replies-go = Où vont les réponses

composer-subject = Objet

composer-find-an-address = Trouver une adresse

composer-write-your-message = Écrivez votre message…

composer-forward = Transférer

composer-reply = Répondre

composer-new-message = Nouveau message

composer-pasted-image = Image collée.{ $extension }

composer-paste-without-formatting = Coller sans la mise en forme

composer-paste-with-formatting = Coller avec la mise en forme

composer-choose-a-time-in-the-future = Choisissez une heure dans le futur.

composer-sends-only-as-its-aliases-choose = { $email } n'envoie que sous ses alias. Choisissez un alias dans De.

composer-add-at-least-one-recipient = Ajoutez au moins un destinataire.

composer-reply-to = Répondre à : { $e }

composer-send-unencrypted = Envoyer sans chiffrement ?

composer-send-without-the-quote = Envoyer sans la citation

composer-keep-editing = Continuer la rédaction

composer-this-message-has-no-subject = Ce message n'a pas d'objet.

composer-the-message-mentions-an-attachment-but = Le message mentionne une pièce jointe, mais rien n'est joint.

composer-recipients-outside-organization =
    { $count ->
        [one] 1 destinataire est extérieur à votre organisation : { $names }.
       *[other] { $count } destinataires sont extérieurs à votre organisation : { $names }.
    }

composer-recipients-outside-organization-more =
    { $count ->
        [one] 1 destinataire est extérieur à votre organisation : { $names } et { $more } de plus.
       *[other] { $count } destinataires sont extérieurs à votre organisation : { $names } et { $more } de plus.
    }

composer-reply-goes-to-many =
    { $count ->
        [one] Cette réponse est envoyée à 1 personne.
       *[other] Cette réponse est envoyée à { $count } personnes.
    }

composer-schedule-anyway = Programmer quand même ?

composer-send-anyway = Envoyer quand même ?

composer-schedule = Programmer

composer-send = Envoyer

composer-not-sent = Non envoyé { $when } : { $send_error }

composer-scheduled-to-send-it-waits-in = Envoi programmé { $when }. Il attend dans les brouillons jusque-là, tant que Picacho est ouvert.

composer-dont-send-later = Ne pas envoyer plus tard

composer-remind-me-if-no-reply = Me rappeler sans réponse

composer-reminds-you-if-no-reply =
    { $days ->
        [1] Si personne ne répond dans un jour, Picacho vous le rappelle.
        [7] Si personne ne répond dans une semaine, Picacho vous le rappelle.
        [14] Si personne ne répond dans deux semaines, Picacho vous le rappelle.
       *[other] Si personne ne répond dans { $days } jours, Picacho vous le rappelle.
    }

composer-remind-me-if-nobody-replies = ME RAPPELER SI PERSONNE NE RÉPOND

composer-dont-remind-me = Ne pas me rappeler

composer-rich-text = Texte enrichi

composer-send-later = Envoyer plus tard

composer-send-later-2 = ENVOYER PLUS TARD

composer-no-templates-yet-write-a-message = Aucun modèle pour l'instant. Rédigez un message que vous envoyez souvent, puis enregistrez-le ici.

composer-save-this-message-as-a-template = Enregistrer ce message comme modèle

composer-write-something-first-then-save-it = Écrivez d'abord quelque chose, puis enregistrez-le comme modèle

composer-template = Modèle

composer-attach = Joindre

composer-save-draft = Enregistrer le brouillon

composer-move-into-main-window = Déplacer dans la fenêtre principale

composer-restore = Restaurer

composer-minimize = Réduire

composer-exit-full-size = Quitter la pleine taille

composer-full-size = Pleine taille

composer-open-in-new-window = Ouvrir dans une nouvelle fenêtre

composer-pop-out-reply = Détacher la réponse

composer-save-and-close = Enregistrer et fermer

composer-new-alias-for = Nouvel alias { $label } pour { $email }

composer-removed-address = Adresse supprimée

composer-this-address-was-removed-from-choose = Cette adresse a été supprimée de { $email }. Choisissez-en une autre.

composer-sent-through = Envoyé via { $host }.

composer-sent-through-s-server = Envoyé via le serveur de { $email }.

composer-choose-an-alias = Choisir un alias

composer-sends-only-as-its-aliases-settings = { $email } n'envoie que sous ses alias (Réglages → Transfert).

composer-no-longer-exists-choose-another-address = { $send_as } n'existe plus. Choisissez une autre adresse.

composer-sent-through-from-recipients-see = Envoyé via { $label } depuis { $email }. Les destinataires voient { $email2 }.

composer-from = De

composer-accounts = Comptes

composer-through = Via { $host }

composer-through-2 = Via { $email }

composer-aliases = Alias { $label }

composer-sends-through = Envoie via { $email }

composer-through-3 = { $note } · via { $email }

composer-no-address-matches = Aucune adresse ne correspond.

composer-to = À

composer-reply-to-2 = Répondre à

composer-bold = Gras

composer-italic = Italique

composer-underline = Souligné

composer-strikethrough = Barré

composer-code = Code

composer-heading = Titre

composer-bulleted-list = Liste à puces

composer-numbered-list = Liste numérotée

composer-quote = Citation

composer-link = Lien

composer-link-address = Adresse du lien

composer-remove-link = Supprimer le lien

composer-aligned-left-center = Aligné à gauche : centrer

composer-centered-align-right = Centré : aligner à droite

composer-aligned-right-align-left = Aligné à droite : aligner à gauche

composer-clear-formatting = Effacer la mise en forme

composer-no-spelling-suggestions = Aucune suggestion

composer-learn-spelling = Ajouter au dictionnaire

composer-ignore-spelling = Ignorer l'orthographe

composer-spelling-language = Langue du correcteur : { $language }

composer-spelling-automatic = Automatique

composer-spelling-automatic-hint = Les langues de l'app et du système

composer-check-spelling-in = Vérifier l'orthographe de ce message en

composer-spelling-looking = Recherche de dictionnaires…

composer-spelling-no-dictionaries = Aucun dictionnaire orthographique n'est installé

composer-spelling-missing = { $language } (aucun dictionnaire ici)

composer-cut = Couper

composer-copy = Copier

composer-paste = Coller

composer-select-all = Tout sélectionner

composer-preview = Aperçu

composer-remove = Retirer

composer-sending = Envoi…

composer-draft-saved = Brouillon enregistré

composer-editing = Modification…

composer-send-later-3 = Envoyer plus tard…

composer-attach-files-or-drop-them-here = Joindre des fichiers (ou les déposer ici)

composer-templates = Modèles

composer-templates-heading = MODÈLES

composer-formatting-on-sent-with-bold-lists = Mise en forme activée : envoyé avec gras, listes et liens

composer-plain-text-turn-formatting-on = Texte brut : activer la mise en forme

composer-signed-with-your-openpgp-key = Signé avec votre clé OpenPGP

composer-sign-with-your-openpgp-key = Signer avec votre clé OpenPGP

composer-signed-with-your-s-mime-certificate = Signé avec votre certificat S/MIME

composer-sign-with-your-s-mime-certificate = Signer avec votre certificat S/MIME

composer-normal-priority-mark-as-important = Priorité normale : marquer comme important

composer-high-priority-mark-as-low-priority = Priorité haute : marquer comme peu important

composer-low-priority-back-to-normal = Priorité basse : revenir à la normale

composer-encrypted-to-each-recipients-openpgp-key = Chiffré avec la clé OpenPGP de chaque destinataire

composer-encrypt-with-openpgp-picacho-looks-up = Chiffrer avec OpenPGP (Picacho recherche les clés des destinataires)

composer-encrypted-to-each-recipients-s-mime = Chiffré avec le certificat S/MIME de chaque destinataire

composer-encrypt-with-s-mime-recipients-must = Chiffrer avec S/MIME (les destinataires doivent vous avoir envoyé du courrier signé)

composer-the-subject-is-encrypted-too-others = L'objet est chiffré lui aussi (les autres voient « ... »)

composer-encrypt-the-subject-too = Chiffrer aussi l'objet

composer-using-s-mime-switch-to-openpgp = S/MIME utilisé : passer à OpenPGP

composer-using-openpgp-switch-to-s-mime = OpenPGP utilisé : passer à S/MIME

composer-sent-as-inline-pgp = Envoyé en PGP intégré (texte brut, pour les apps sans PGP/MIME) : passer à PGP/MIME

composer-sent-as-pgp-mime = Envoyé en PGP/MIME : passer au PGP intégré pour les apps qui ne lisent que celui-ci

composer-discard-draft = Abandonner le brouillon

composer-new-message-2 = Nouveau message

composer-slash-heading-1 = Titre 1

composer-slash-heading-1-detail = Un grand titre de section

composer-slash-heading-2 = Titre 2

composer-slash-heading-2-detail = Un titre de section

composer-slash-heading-3 = Titre 3

composer-slash-heading-3-detail = Un titre plus petit

composer-slash-bulleted-list = Liste à puces

composer-slash-bulleted-list-detail = Une liste avec des puces

composer-slash-numbered-list = Liste numérotée

composer-slash-numbered-list-detail = Une liste avec des numéros

composer-slash-quote = Citation

composer-slash-quote-detail = Un texte mis à part comme cité

composer-slash-code-block = Bloc de code

composer-slash-code-block-detail = Du texte en police à chasse fixe, tel que saisi

composer-slash-table = Tableau

composer-slash-table-detail = Une grille de 2 lignes et 3 colonnes

composer-slash-divider = Séparateur

composer-slash-divider-detail = Une ligne à travers le message

composer-slash-emoji = Émoji

composer-slash-emoji-detail = Choisir un émoji

composer-slash-date = La date du jour

composer-slash-date-detail = La date, écrite en toutes lettres

composer-slash-time = L'heure

composer-slash-time-detail = L'heure actuelle

composer-slash-no-match = Aucune commande ne correspond

composer-slash-template = Modèle

composer-find = Rechercher

composer-replace-with = Remplacer par

composer-replaced =
    { $count ->
        [one] 1 occurrence remplacée
       *[other] { $count } occurrences remplacées
    }

composer-no-matches = Aucune occurrence

composer-match-of = { $current } sur { $count }

composer-previous-match = Précédente

composer-next-match = Suivante

composer-match-case = Respecter la casse

composer-replace = Remplacer

composer-replace-all = Tout remplacer

composer-close-find = Fermer la recherche

composer-find-and-replace = Rechercher et remplacer

composer-find-an-emoji = Trouver un émoji

composer-recently-used = Utilisés récemment

composer-no-emoji-found = Aucun émoji trouvé

composer-insert-emoji = Insérer un émoji

composer-text-style = Couleur, police et taille du texte

composer-automatic-color = Automatique

composer-no-highlight = Aucun surlignage

composer-default-font = La police du message

composer-normal-size = Normale

composer-text-color = Couleur du texte

composer-highlight = Surlignage

composer-size = Taille

composer-font = Police

composer-table = Tableau

composer-insert-table = Insérer un tableau

composer-table-size = Tableau de { $rows } × { $columns }

composer-insert-row-above = Insérer une ligne au-dessus

composer-insert-row-below = Insérer une ligne en dessous

composer-insert-column-left = Insérer une colonne à gauche

composer-insert-column-right = Insérer une colonne à droite

composer-widen-column = Élargir la colonne

composer-narrow-column = Rétrécir la colonne

composer-equal-columns = Colonnes de largeur égale

composer-delete-row = Supprimer la ligne

composer-delete-column = Supprimer la colonne

composer-delete-table = Supprimer le tableau

composer-drag-column-edges = Faites glisser les bords entre les colonnes pour les redimensionner.

composer-pictures-size = Images : { $size }

composer-pictures-size-tip = La taille d'envoi des images : les plus petites partent plus vite et occupent moins de place dans la boîte de chacun. Cliquez pour changer.

composer-too-large-encrypted = Ces pièces jointes sont peut-être trop volumineuses pour être envoyées, et un message chiffré ne peut pas les partager sous forme de liens.

composer-too-large-shared = Trop volumineux pour un envoi par e-mail : les fichiers les plus gros partent sous forme de liens depuis { $host }.

composer-too-large-set-up-cloud = Ces pièces jointes sont peut-être trop volumineuses pour être envoyées. Configurez un stockage cloud dans Réglages → Rédaction pour les partager sous forme de liens.

composer-more = Plus

composer-mail-merge = Publipostage

composer-mail-merge-2 = Publipostage…

composer-close-mail-merge = Fermer le publipostage

composer-merge-explained = Envoyez ce message à chaque personne d'une feuille de calcul enregistrée en CSV. Placez le champ d'une colonne dans l'objet ou le texte, et chaque message reçoit la valeur de cette personne.

composer-merge-choose = Choisir un fichier CSV…

composer-merge-other-file = Autre fichier…

composer-merge-file =
    { $file } : { $count ->
        [one] 1 ligne
       *[other] { $count } lignes
    }

composer-merge-addresses-from = Adresses issues de la colonne

composer-merge-next-column = Utiliser la colonne suivante

composer-merge-placeholders = Champs (insérés à l'emplacement du curseur)

composer-merge-preview = Message { $current } sur { $count }

composer-merge-to = À : { $to }

composer-merge-skipped =
    { $count ->
        [one] 1 ligne n'a pas d'adresse e-mail et est ignorée.
       *[other] { $count } lignes n'ont pas d'adresse e-mail et sont ignorées.
    }

composer-merge-no-copies = Cc et Cci ne sont pas utilisés : chaque message n'est envoyé qu'à l'adresse de sa ligne.

composer-merge-no-addresses = Aucune ligne n'a d'adresse e-mail dans la colonne choisie.

composer-merge-confirm =
    { $count ->
        [one] Envoyer 1 message personnalisé ?
       *[other] Envoyer { $count } messages personnalisés ?
    }

composer-merge-send =
    { $count ->
        [one] Envoyer 1 message
       *[other] Envoyer { $count } messages
    }

composer-merge-sending = Envoi de { $current } sur { $count }…

composer-snippets = Extraits

composer-snippet = Extrait

composer-save-selection-as-snippet = Enregistrer la sélection comme extrait

composer-select-text-for-a-snippet = Sélectionnez d'abord le texte à conserver comme extrait.

composer-ask-for-read-receipt = Demander un accusé de lecture

composer-ask-for-delivery-receipt = Demander des rapports de remise

composer-custom-headers = En-têtes personnalisés

composer-custom-headers-add = Ajouter des en-têtes personnalisés…

composer-custom-headers-edit =
    { $count ->
        [one] En-têtes personnalisés (1)…
       *[other] En-têtes personnalisés ({ $count })…
    }

composer-custom-headers-summary = En-têtes personnalisés : { $names }

composer-custom-headers-placeholder = X-Nom-De-L-En-Tete: valeur

composer-custom-headers-caption = Un par ligne, sous la forme « X-Nom: valeur ». Les noms commencent par « X- ».

composer-custom-headers-close = Fermer les en-têtes personnalisés

composer-edit-html = Modifier le HTML

composer-html-source-back = Retour à l'éditeur mis en forme

composer-html-source-notice = Modification du HTML : il est envoyé tel qu'écrit. Revenir à l'éditeur mis en forme peut simplifier ce qu'il ne sait pas afficher, comme certaines mises en page.

composer-autocrypt-tip-encrypt = Autocrypt suggère de chiffrer

composer-autocrypt-tip-discourage = Autocrypt le déconseille : certains destinataires pourraient ne pas lire le courrier chiffré

composer-autocrypt-tip-disable = Aucune clé n'est encore connue pour certains destinataires

composer-autocrypt-suggests-encrypting = Toutes les personnes à qui vous écrivez peuvent lire le courrier chiffré et le préfèrent (Autocrypt).

composer-autocrypt-suggests-encrypting-reply = Ceci répond à un message chiffré, et toutes les personnes à qui vous écrivez peuvent lire le courrier chiffré : chiffrer aussi la réponse ?

composer-autocrypt-encrypt = Chiffrer

composer-autocrypt-not-now = Pas maintenant

composer-autocrypt-discourages-encrypting = Certains destinataires pourraient ne pas pouvoir lire le courrier chiffré : leur clé est ancienne (leur courrier arrive sans elle depuis un moment) ou provient uniquement d'un message de quelqu'un d'autre.

composer-autocrypt-no-key-yet = Aucune clé n'est encore connue pour certains destinataires ; Picacho les recherche à l'envoi et indique ceux qui n'en ont pas.

composer-autocrypt-discouraged-doubt = Certains destinataires pourraient ne pas pouvoir lire le courrier chiffré : leur clé est ancienne ou provient uniquement d'un message de quelqu'un d'autre (Autocrypt).

composer-available-times = Insérer mes disponibilités…
composer-available-title = Insérer mes disponibilités
composer-available-close = Fermer les disponibilités
composer-available-explained = Vos créneaux libres pendant vos heures de travail, d’après le calendrier, écrits à l’emplacement du curseur.
composer-available-length = Durée de la réunion
composer-available-minutes = { $minutes } min
composer-available-within = Dans les
composer-available-days = { $days ->
        [one] 1 jour
       *[other] { $days } jours
    }
composer-available-also-in = Afficher aussi les heures en
composer-available-zone-hint = Sa ville ou son fuseau (facultatif)
composer-available-looking = Consultation de votre calendrier…
composer-available-none = Aucun créneau libre dans vos heures de travail sur cette période.
composer-available-no-calendar = Connectez un calendrier pour proposer vos disponibilités.
composer-available-insert = Insérer
composer-slash-available = Disponibilités
composer-slash-available-detail = Vos disponibilités d’après le calendrier

# Plus addressing (you+tag@domain) in From.
composer-plus-tag = +étiquette
composer-plus-tag-make = Envoyer depuis une adresse +étiquette, créée pour le destinataire
composer-plus-tag-another = Créer une autre étiquette
composer-plus-tag-remove = Envoyer depuis l’adresse sans étiquette
composer-plus-tag-placeholder = étiquette
composer-plus-tag-invalid = « { $tag } » ne peut pas être une étiquette : utilisez des lettres, chiffres, « - », « _ » ou « . », jusqu’à 40.

composer-assist = Aide à la rédaction

composer-assist-menu-caption = Agit sur ce que vous avez sélectionné, ou sur tout ce que vous avez écrit.

composer-assist-replies = Suggérer des réponses

composer-assist-expand = Rédiger en entier

composer-assist-professional = Rendre plus professionnel

composer-assist-friendly = Rendre plus amical

composer-assist-concise = Rendre plus concis

composer-assist-proofread = Corriger

composer-assist-slash-detail = Aide à la rédaction, sur cet appareil

composer-assist-working = Rédaction sur cet appareil…

composer-assist-stop = Arrêter

composer-assist-close = Fermer

composer-assist-try-again = Réessayer

composer-assist-replace = Remplacer

composer-assist-open-settings = Ouvrir les réglages

composer-assist-unchanged = Aucune correction nécessaire.

composer-assist-ready = Une suggestion est prête.

composer-assist-replies-ready = { $count ->
        [one] { $count } réponse suggérée.
       *[other] { $count } réponses suggérées.
    }

composer-assist-changes = { $count ->
        [one] { $count } modification
       *[other] { $count } modifications
    }

composer-assist-written-by = Rédigé par { $service }. Relisez-le avant de l'envoyer : il peut se tromper.

composer-assist-on-device = Fonctionne sur cet appareil. Rien n'est envoyé ni conservé.

composer-assist-not-in-html = L'aide à la rédaction agit sur le texte du message, pas sur du HTML écrit à la main.

composer-assist-select-text = Cette partie contient des images, des tableaux ou des lignes. Sélectionnez le texte à traiter.

composer-assist-changed = Le texte a changé depuis cette rédaction. Réessayez.

composer-plus-tag-refused-before = Le serveur de cette adresse a déjà refusé ses adresses plus

composer-tuta-templates = Modèles Tuta

composer-tuta-knowledge-base = Base de connaissances

composer-tuta-keys-changed = { $count ->
        [one] La clé de { $addresses } a changé. Tuta n'enverra rien tant que vous ne l'aurez pas acceptée.
       *[other] Les clés de { $addresses } ont changé. Tuta n'enverra rien tant que vous ne les aurez pas acceptées.
    }

composer-tuta-keys-accept = Accepter les nouvelles clés

composer-tuta-keys-accepting = Acceptation…

composer-proton-options = Mot de passe et expiration

composer-proton-password = Mot de passe pour les destinataires hors de Proton

composer-proton-hint = Indice du mot de passe

composer-proton-password-caption = Les destinataires pour qui Proton ne peut pas chiffrer lisent le message sur le site de Proton avec ce mot de passe. Communiquez-leur le mot de passe par un autre moyen.

composer-proton-expires = Supprimer pour tous après

composer-proton-expires-never = Jamais

composer-proton-expires-hour = 1 heure

composer-proton-expires-day = 1 jour

composer-proton-expires-week = 1 semaine

composer-proton-expires-four-weeks = 4 semaines

composer-proton-summary-both = Protégé par mot de passe et se supprime après l'envoi

composer-proton-summary-password = Protégé par mot de passe pour les destinataires hors de Proton

composer-proton-summary-expires = Se supprime pour tous après l'envoi

composer-tuta-options = Mot de passe pour les destinataires hors de Tuta

composer-tuta-password = Mot de passe pour les destinataires hors de Tuta

composer-tuta-password-caption = Les destinataires sans Tuta lisent le message chez Tuta avec ce mot de passe. Communiquez-leur le mot de passe par un autre moyen.

composer-tuta-summary-password = Protégé par mot de passe pour les destinataires hors de Tuta

composer-server-files-title = Joindre depuis les fichiers du serveur

composer-server-files-reading = Lecture des fichiers du serveur…

composer-server-files-none = Le serveur ne garde encore aucun fichier.

composer-server-files-attach = Joindre { $name }

composer-set-expiry-date = Définir une date d’expiration…

composer-change-expiry-date = Modifier la date d’expiration…

composer-expiry-date = Date d’expiration

composer-expiry-date-2 = DATE D’EXPIRATION

composer-set-expiry = Définir

composer-expires-on = Expire { $when }

composer-change-expiry = Modifier

composer-remove-expiry = Retirer
