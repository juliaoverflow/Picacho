# Picacho in French: a community translation of locales/en/storage.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

storage-title = Stockage

storage-caption = Ce que votre courrier occupe sur ses serveurs et sur cet appareil, et ce qu’il faut nettoyer en premier. Retirer enlève les pièces jointes d’un message, sur son serveur aussi, en laissant une courte note à la place de chacune ; Détacher les enregistre d’abord dans un fichier.

storage-refresh = Actualiser

storage-measuring = Mesure en cours…

storage-measured = Mesuré le { $when }

storage-couldnt-measure = Impossible de mesurer le stockage : { $e }

storage-mailboxes = Boîtes aux lettres

storage-account-here = { $count ->
        [one] { $shown } message ici, { $size }
       *[other] { $shown } messages ici, { $size }
    }

storage-account-attachments = { $size } dans des messages avec pièces jointes

storage-deleted-storage = { $size } est du courrier supprimé que le serveur garde encore.

storage-server-folders = Sur le serveur : { $folders }

storage-show-for = Afficher les listes de

storage-all-accounts = Tous les comptes

storage-on-this-device = Sur cet appareil

storage-device-total = Picacho occupe { $size } sur cet appareil

storage-database = Base de données du courrier

storage-database-caption = Listes, texte et réglages, dont { $size } de messages téléchargés.

storage-database-free = { $size } est de l’espace libre qui peut être rendu.

storage-database-free-on-quit = { $size } est de l’espace libre, rendu quand Picacho se ferme.

storage-give-back = Rendre l’espace libre

storage-giving-back = Restitution…

storage-space-given-back = La base de données du courrier occupe { $size } de moins.

storage-nothing-to-give-back = Il n’y avait pas encore d’espace libre à rendre. Il est rendu quand Picacho se ferme.

storage-maildir = Stockage Maildir

storage-maildir-caption = Messages téléchargés conservés sous forme de fichiers, comme les garde le stockage Maildir de Sauvegarde et synchronisation.

storage-local-folders-caption = Courrier gardé sur cet appareil, à part de tout compte.

storage-models-caption = Modèles pour les codes de connexion, les dates, les catégories et les résumés.

storage-translation-models = Modèles de traduction

storage-translation-models-caption = Les langues d’Envoy Translate, pour traduire le courrier sur cet appareil.

storage-opened = Pièces jointes ouvertes

storage-opened-caption = Copies faites pour ouvrir des pièces jointes dans d’autres apps, refaites au besoin.

storage-clear = Effacer

storage-clearing = Effacement…

storage-opened-cleared = { $size } de copies de pièces jointes ouvertes effacés.

storage-partials = Téléchargements inachevés

storage-partials-caption = Parties de gros messages encore en téléchargement. Elles sont supprimées une semaine après leur arrêt.

storage-manage = Gérer

storage-open = Ouvrir

storage-at-least = au moins { $size }

storage-top-senders = Principaux expéditeurs

storage-senders-caption = Le courrier de qui occupe le plus de place, tel que les serveurs le mesurent.

storage-unknown-sender = Aucun expéditeur

storage-messages = { $count ->
        [one] { $shown } message
       *[other] { $shown } messages
    }

storage-show-mail = Afficher le courrier

storage-largest-messages = Plus gros messages

storage-largest-attachments = Plus grosses pièces jointes

storage-strip-caption = Retirer et Détacher demandent d’abord. Le message est réécrit sans ses pièces jointes et remis où il était, avec ses marques et sa date, avant que l’original ne disparaisse.

storage-largest-local = Les plus gros dans Dossiers locaux

storage-nothing-here = Rien ici pour l’instant.

storage-strip = Retirer

storage-detach = Détacher…

storage-local-detach-body = { $names } seront enregistrées à l’endroit que vous choisirez ensuite, puis retirées du fichier de ce message. Une note dans le message indiquera où chacune a été enregistrée. Cette action est irréversible. Si le message est signé, sa signature est aussi retirée.

storage-local-delete-body = { $names } seront définitivement retirées du fichier de ce message, avec une courte note à la place de chacune. Cette action est irréversible : enregistrez d’abord ce que vous voulez garder. Si le message est signé, sa signature est aussi retirée.

storage-local-changed = Le fichier du message a changé pendant le retrait de ses pièces jointes, donc rien n’a été retiré. Réessayez.

storage-deleted-messages = { $count ->
        [one] { $shown } message sur le serveur est marqué comme supprimé.
       *[other] { $shown } messages sur le serveur sont marqués comme supprimés.
    }
