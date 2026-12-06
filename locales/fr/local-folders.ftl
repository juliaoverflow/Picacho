# Picacho in French: a community translation of locales/en/local-folders.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

## Vérification des noms et des emplacements

local-folders-enter-a-name = Saisissez un nom de dossier.

local-folders-name-too-long = Un nom de dossier peut faire au plus { $max } octets.

local-folders-name-characters = Un nom de dossier ne peut pas contenir / \ : * ? " < > | ni de caractères de contrôle.

local-folders-name-dots = Un nom de dossier ne peut pas commencer ni finir par un point.

local-folders-name-reserved = « { $name } » est un nom que cet ordinateur garde pour lui ; choisissez-en un autre.

local-folders-too-deep = Les dossiers peuvent être imbriqués sur { $max } niveaux au plus.

local-folders-folder-exists = Il y a déjà un dossier nommé « { $name } » ici.

local-folders-folder-missing = Le dossier local { $path } n'existe plus.

local-folders-cant-move-into-itself = Un dossier ne peut pas être déplacé dans lui-même ni dans l'un de ses propres dossiers.

local-folders-already-there = Ces messages sont déjà dans ce dossier.

local-folders-cant-remove-from-mailbox = Le courrier de cette boîte aux lettres peut être archivé, mais pas retiré du serveur : ses messages sont conservés dans d'autres dossiers.

local-folders-message-missing = Ce message n'est plus dans son dossier local.

local-folders-message-too-large = Ce message est trop volumineux pour être ouvert.

local-folders-couldnt-write = Impossible d'écrire dans { $path }.

local-folders-couldnt-delete = Impossible de supprimer { $path }.

## Où les dossiers sont conservés

local-folders-location-unavailable = L'emplacement des dossiers locaux, { $path }, n'est pas disponible. Connectez son disque, ou choisissez un autre emplacement.

local-folders-location-not-absolute = Choisissez un dossier par son chemin complet.

local-folders-location-not-a-folder = Ce n'est pas un dossier.

local-folders-location-overlaps = Les dossiers locaux ne peuvent pas être conservés là : choisissez un dossier en dehors des données de Picacho, et pas un disque entier.

local-folders-location-not-empty = Choisissez un dossier vide, ou qui ne contient que des dossiers Maildir : les dossiers locaux considèrent chaque dossier qu'il contient comme du courrier.

## Synchronisés par une autre app (mbsync, isync, offlineimap)

local-folders-synced = Synchronisés par une autre app (mbsync, offlineimap)

local-folders-synced-on = Les fichiers des dossiers locaux restent en clair pour l'app qui les synchronise, et les changements qu'elle y fait apparaissent ici au fur et à mesure.

local-folders-synced-off = Les fichiers des dossiers locaux sont de nouveau chiffrés tant que les données de Picacho le sont.

local-folders-synced-needs-location = Seul un emplacement que vous avez choisi peut être synchronisé par une autre app.

local-folders-layout-nested = Dossiers dans des dossiers (« Verbatim » de mbsync)

local-folders-layout-maildir-plus = Maildir++ : boîte de réception en haut, .Dossier.Sous-dossier

local-folders-layout-flat = À plat : Dossier.Sous-dossier (offlineimap)

local-folders-name-dots-flat = Les noms de dossier ne peuvent pas contenir de point ici : cet emplacement sépare les dossiers par des points.

local-folders-inbox-is-the-root = Dans un emplacement Maildir++, la boîte de réception est l'emplacement lui-même : elle ne contient aucun dossier, et aucun autre dossier ne peut s'appeler INBOX.

local-folders-synced-zero-access = Le chiffrement propre à ce message ne peut pas être conservé dans un dossier qu'une autre app synchronise : il arriverait lisible sur le serveur de cette app.

## La page

local-folders-title = Dossiers locaux

local-folders-more = Plus

local-folders-search = Rechercher des expéditeurs, destinataires et objets

local-folders-folder-name = Nom du dossier

local-folders-new-folder = Nouveau dossier local…

local-folders-new-folder-inside = Nouveau dossier à l'intérieur…

local-folders-move-folder = Déplacer le dossier vers…

local-folders-to-the-top = À la racine

local-folders-show-in-files = Afficher dans le gestionnaire de fichiers

local-folders-change-location = Changer l'emplacement…

local-folders-default-location = Conserver dans le dossier de données de Picacho

local-folders-choose = Choisir

local-folders-location-set = Les dossiers locaux sont désormais conservés dans { $path }.

local-folders-none = Aucun dossier local pour l'instant. Créez-en un pour conserver du courrier sur cet ordinateur, indépendamment de tout compte.

local-folders-intro = Choisissez un dossier. Le courrier conservé ici n'appartient à aucun compte : archivez-y une boîte aux lettres depuis son menu, ou copiez-y des messages depuis ces boîtes.

local-folders-all-folders = Tous les dossiers

local-folders-folder-actions = Actions du dossier

local-folders-message-actions = Actions du message

local-folders-close-preview = Fermer l'aperçu

local-folders-count =
    { $count ->
        [one] { $shown } message
       *[other] { $shown } messages
    }

local-folders-picked =
    { $count ->
        [one] { $shown } sélectionné
       *[other] { $shown } sélectionnés
    }

local-folders-none-match = Aucun message ne correspond à la recherche.

local-folders-folder-empty = Ce dossier est vide.

local-folders-unknown-sender = Expéditeur inconnu

local-folders-from = De

local-folders-to = À

local-folders-cc = Cc

local-folders-date = Date

local-folders-move = Déplacer vers…

local-folders-restore = Déplacer vers un compte…

local-folders-stop = Arrêter

local-folders-stopped = arrêté avant la fin

local-folders-busy = Attendez la fin de l'opération : { $job }

local-folders-save-file = Enregistrer sous forme de fichier…

local-folders-saved-file = { $path } enregistré

## Menus

local-folders-copy-to-local =
    { $count ->
        [one] Copier vers un dossier local…
       *[other] Copier vers un dossier local…
    }

local-folders-move-to-local =
    { $count ->
        [one] Déplacer vers un dossier local…
       *[other] Déplacer vers un dossier local…
    }

local-folders-move-to-folder =
    { $count ->
        [one] Déplacer vers un dossier…
       *[other] Déplacer la sélection vers un dossier…
    }

local-folders-copy-to-folder =
    { $count ->
        [one] Copier vers un dossier…
       *[other] Copier la sélection vers un dossier…
    }

local-folders-copy-to-account =
    { $count ->
        [one] Copier vers un compte…
       *[other] Copier la sélection vers un compte…
    }

local-folders-move-to-account =
    { $count ->
        [one] Déplacer vers un compte…
       *[other] Déplacer la sélection vers un compte…
    }

local-folders-archive-mailbox = Archiver dans les dossiers locaux…

local-folders-new-named = Nouveau dossier { $folder }

## Boîtes de dialogue

local-folders-new-folder-title = Nouveau dossier local

local-folders-rename-title = Renommer le dossier local

local-folders-create = Créer

local-folders-new-at-top = Un dossier à la racine des dossiers locaux.

local-folders-new-inside = Un dossier à l'intérieur de { $folder }.

local-folders-new-for-messages =
    { $count ->
        [one] Un dossier pour ce message, à la racine des dossiers locaux.
       *[other] Un dossier pour ces { $shown } messages, à la racine des dossiers locaux.
    }

local-folders-rename-caption = Un nouveau nom pour { $folder }.

local-folders-delete-folder-body =
    { $count ->
        [one] { $folder }, son { $shown } message et les dossiers qu'il contient seront supprimés définitivement de cet ordinateur.
       *[other] { $folder }, ses { $shown } messages et les dossiers qu'il contient seront supprimés définitivement de cet ordinateur.
    }

local-folders-delete-body =
    { $count ->
        [one] Ce message sera supprimé définitivement de cet ordinateur. Il n'est conservé nulle part ailleurs, sauf si vous l'avez copié.
       *[other] Ces { $shown } messages seront supprimés définitivement de cet ordinateur. Ils ne sont conservés nulle part ailleurs, sauf si vous les avez copiés.
    }

local-folders-move-title = Déplacer vers un dossier local

local-folders-move-body =
    { $count ->
        [one] Ce message est enregistré dans { $folder } sur cet ordinateur, puis supprimé de son serveur (sur Gmail, déplacé vers la corbeille).
       *[other] Ces { $shown } messages sont enregistrés dans { $folder } sur cet ordinateur, puis supprimés de leurs serveurs (sur Gmail, déplacés vers la corbeille).
    }

local-folders-move-confirm = Déplacer

local-folders-archive-title = Archiver dans les dossiers locaux

local-folders-archive-intro = Enregistre { $mailbox } de { $account } sur cet ordinateur, chaque message exactement tel qu'il a été remis, dans un dossier local qui n'appartient à aucun compte.

local-folders-into = Dans

local-folders-which = Messages

local-folders-all-mail = Tous

local-folders-older-than =
    { $days ->
        [30] Plus anciens qu'un mois
        [90] Plus anciens que 3 mois
        [365] Plus anciens qu'un an
        [730] Plus anciens que 2 ans
       *[other] Plus anciens que { $days } jours
    }

local-folders-remove-from-server = Retirer du serveur

local-folders-remove-caption = Chaque message est supprimé du serveur une fois enregistré ici (sur Gmail, déplacé vers la corbeille). Les messages déjà présents dans le dossier comptent comme enregistrés.

local-folders-archive-whole = La boîte aux lettres entière est d'abord listée sur le serveur ; le courrier pas encore téléchargé sur cet ordinateur est donc archivé aussi.

local-folders-archive = Archiver

local-folders-archive-and-remove = Archiver et retirer

## Progression et résultats

local-folders-copying =
    { $count ->
        [one] Copie de { $shown } message vers { $place }…
       *[other] Copie de { $shown } messages vers { $place }…
    }

local-folders-moving =
    { $count ->
        [one] Déplacement de { $shown } message vers { $place }…
       *[other] Déplacement de { $shown } messages vers { $place }…
    }

local-folders-archiving = Archivage dans { $place }…

local-folders-archiving-removing = Archivage dans { $place } et retrait du serveur…

local-folders-importing = Importation dans { $place }…

local-folders-restoring =
    { $count ->
        [one] Déplacement de { $shown } message vers { $place }…
       *[other] Déplacement de { $shown } messages vers { $place }…
    }

local-folders-copied-to =
    { $count ->
        [one] { $shown } message copié vers { $place }
       *[other] { $shown } messages copiés vers { $place }
    }

local-folders-moved-to =
    { $count ->
        [one] { $shown } message déplacé vers { $place }
       *[other] { $shown } messages déplacés vers { $place }
    }

local-folders-restored-to =
    { $count ->
        [one] { $shown } message ajouté à { $place }
       *[other] { $shown } messages ajoutés à { $place }
    }

local-folders-imported-into =
    { $count ->
        [one] { $shown } message importé dans { $place }
       *[other] { $shown } messages importés dans { $place }
    }

local-folders-exported =
    { $count ->
        [one] { $shown } message exporté
       *[other] { $shown } messages exportés
    }

local-folders-already-kept =
    { $count ->
        [one] { $shown } y était déjà
       *[other] { $shown } y étaient déjà
    }

local-folders-deleted =
    { $count ->
        [one] { $shown } message supprimé
       *[other] { $shown } messages supprimés
    }

local-folders-deleted-folder =
    { $count ->
        [one] { $folder } et { $shown } message supprimés
       *[other] { $folder } et { $shown } messages supprimés
    }

## Chiffrement

local-folders-key-missing = La clé des dossiers locaux n'est pas dans le trousseau de cet ordinateur ; ses messages chiffrés ne peuvent donc pas être ouverts.

local-folders-key-not-saved = Impossible de conserver la clé des dossiers locaux dans le trousseau ; rien n'a donc été chiffré.

local-folders-other-key = Ce message a été chiffré sur un autre ordinateur ou profil, avec une clé que celui-ci n'a pas.

local-folders-converting = Passage des dossiers locaux au chiffrement de la base de données…

local-folders-converted = Les dossiers locaux suivent désormais le chiffrement de la base de données.

## Corbeille

local-folders-trash-stays = La corbeille des dossiers locaux ne peut être ni renommée, ni déplacée, ni supprimée ; videz-la plutôt.

local-folders-empty-trash-body = Tout ce que contient la corbeille des dossiers locaux est supprimé définitivement de cet ordinateur.

local-folders-emptied =
    { $count ->
        [one] Corbeille vidée : { $shown } message supprimé
       *[other] Corbeille vidée : { $shown } messages supprimés
    }

local-folders-to-trash-menu =
    { $count ->
        [one] Déplacer vers la corbeille
       *[other] Déplacer la sélection vers la corbeille
    }

local-folders-to-trash =
    { $count ->
        [one] { $shown } message déplacé vers la corbeille
       *[other] { $shown } messages déplacés vers la corbeille
    }

local-folders-folder-to-trash-menu = Déplacer le dossier vers la corbeille

local-folders-delete-folder-for-good = Supprimer le dossier définitivement…

local-folders-folder-to-trash =
    { $count ->
        [one] { $folder } et son { $shown } message déplacés vers la corbeille
       *[other] { $folder } et ses { $shown } messages déplacés vers la corbeille
    }

## Archivage depuis le serveur

local-folders-unlisted =
    { $count ->
        [one] { $shown } message du serveur n'a pas pu être listé et y est resté
       *[other] { $shown } messages du serveur n'ont pas pu être listés et y sont restés
    }

local-folders-offline = le serveur n'a pas pu être joint ; seul le courrier présent sur cet ordinateur a donc été archivé

## L'aperçu

local-folders-show-html = Afficher la mise en forme

local-folders-plain-text = Texte brut

local-folders-load-remote = Charger le contenu distant

local-folders-save-attachment = Enregistrer { $name }
