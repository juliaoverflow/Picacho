# Picacho in French: a community translation of locales/en/attachments.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

attachments-attachments = Pièces jointes

attachments-browse-attachments = Parcourir les pièces jointes

attachments-search = Rechercher par nom, expéditeur ou contenu

attachments-all-accounts = Tous les comptes

attachments-every-mailbox = Toutes les boîtes aux lettres

attachments-with-person = Avec { $person }

attachments-all-kinds = Tous

attachments-kind-images = Images

attachments-kind-pdfs = PDF

attachments-kind-documents = Documents

attachments-kind-spreadsheets = Tableurs

attachments-kind-presentations = Présentations

attachments-kind-archives = Archives

attachments-kind-audio = Audio

attachments-kind-video = Vidéo

attachments-kind-calendar = Invitations et cartes

attachments-kind-emails = E-mails

attachments-kind-other = Autres

attachments-newest-first = Plus récentes d'abord

attachments-oldest-first = Plus anciennes d'abord

attachments-largest-first = Plus volumineuses d'abord

attachments-by-name = Par nom

attachments-loading = Chargement…

attachments-loading-preview = Chargement de l'aperçu…

attachments-count =
    { $count ->
        [one] { $shown } pièce jointe · { $size }
       *[other] { $shown } pièces jointes · { $size }
    }

attachments-unlisted =
    { $count ->
        [one] { $shown } autre message a des pièces jointes qui seront listées une fois téléchargé.
       *[other] { $shown } autres messages ont des pièces jointes qui seront listées une fois téléchargés.
    }

attachments-none = Aucune pièce jointe ici

attachments-none-match = Aucune pièce jointe ne correspond

attachments-pick = Sélectionner

attachments-pick-all = Tout sélectionner

attachments-pick-none = Effacer la sélection

attachments-picked =
    { $count ->
        [one] { $shown } sélectionnée
       *[other] { $shown } sélectionnées
    }

attachments-save-picked = Enregistrer dans un dossier…

attachments-saving-short = Enregistrement…

attachments-save-here = Enregistrer ici

attachments-delete-picked = Supprimer des messages…

attachments-deleting-short = Suppression…

attachments-delete-picked-title =
    { $count ->
        [one] Supprimer { $shown } pièce jointe de son message ?
       *[other] Supprimer { $shown } pièces jointes de leurs messages ?
    }

attachments-delete-picked-body =
    { $count ->
        [one] { $size } seront supprimés définitivement de { $shown } message, y compris sur le serveur, en laissant une courte note à la place de chaque pièce jointe. Cette action est irréversible : enregistrez d'abord ce que vous voulez garder.
       *[other] { $size } seront supprimés définitivement de { $shown } messages, y compris sur le serveur, en laissant une courte note à la place de chaque pièce jointe. Cette action est irréversible : enregistrez d'abord ce que vous voulez garder.
    }

attachments-delete-picked-button = Supprimer

attachments-deleted-some =
    { $count ->
        [one] Les pièces jointes de { $shown } message n'ont pas pu être supprimées. « { $subject } » : { $e }
       *[other] Les pièces jointes de { $shown } messages n'ont pas pu être supprimées. « { $subject } » : { $e }
    }

attachments-saving =
    { $count ->
        [one] Enregistrement de { $shown } pièce jointe…
       *[other] Enregistrement de { $shown } pièces jointes…
    }

attachments-saved =
    { $count ->
        [one] { $shown } pièce jointe enregistrée
       *[other] { $shown } pièces jointes enregistrées
    }

attachments-saved-some =
    { $count ->
        [one] { $saved } pièce jointe sur { $shown } enregistrée. Impossible d'enregistrer { $name } : { $e }
       *[other] { $saved } pièces jointes sur { $shown } enregistrées. Impossible d'enregistrer { $name } : { $e }
    }

attachments-show-message = Afficher le message

attachments-preview = Aperçu

attachments-close-preview = @Fermer l'aperçu

attachments-no-preview = Aucun aperçu pour ce type de fichier
