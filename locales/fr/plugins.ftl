# Picacho in French: a translation of locales/en/plugins.ftl
# (see that file for each message's comments). Translated on Weblate:
# see docs/TRANSLATING.md.

plugins-title = Plugins
plugins-intro = Les plugins ajoutent un onglet à côté du message, des badges aux messages et des boutons à la fenêtre de rédaction. Chacun s'exécute isolé de vos fichiers et apps, et ne reçoit que ce qu'il demande ci-dessous.
plugins-none = Aucun plugin pour l'instant. Installez-en un depuis son fichier .zip, ou placez son dossier dans { $path }.
plugins-none-phone = Aucun plugin pour l'instant. Installez-en un depuis son fichier .zip.
plugins-install = Installer un plugin…
plugins-show-folder = Afficher le dossier
plugins-installed = { $name } est installé. Autorisez-le ci-dessous pour l'utiliser.
plugins-problems = Non installés
plugins-cant-read = { $id } : { $why }
plugins-adds = Ajoute { $slots }.
plugins-adds-panel = un onglet à côté des messages
plugins-adds-badges = des badges aux messages
plugins-adds-buttons = { $count ->
        [one] un bouton de rédaction
       *[other] { $count } boutons de rédaction
    }
plugins-newer-manifest = Conçu pour un Picacho plus récent (version de manifeste { $version }).
plugins-needs-newer-picacho = Nécessite Picacho { $version } ou une version ultérieure.
plugins-adds-rules = { $count ->
        [one] une action pour les règles
       *[other] { $count } actions pour les règles
    }
plugins-optional = Facultatif
plugins-ask-title = Autoriser davantage { $name } ?
plugins-ask-body = Il demande à : { $asks }.
plugins-ask-allow = Autoriser
plugins-version = Version { $version }.
plugins-by = Par { $author }.
plugins-version-by = Version { $version }, par { $author }.
plugins-changed = Mis à jour ou demande davantage depuis que vous l'avez autorisé. Autorisez-le à nouveau pour l'utiliser.
plugins-permissions = Autorisations
plugins-asks-nothing = Rien au-delà de ce qu'il ajoute.
plugins-sees-envelope = Voir l'expéditeur et les destinataires des messages, leurs objets et leurs dates
plugins-reads-text = Lire le texte du message ouvert
plugins-reads-draft = Lire ce que vous écrivez quand vous appuyez sur ses boutons
plugins-writes-mark = Marquer les messages comme lus ou non lus
plugins-writes-star = Suivre les messages d'une étoile
plugins-writes-label = Ajouter des libellés aux messages
plugins-writes-note = Compléter les notes des messages
plugins-writes-compose = Écrire dans le message en cours de rédaction
plugins-connects-to = Se connecter à { $hosts }
plugins-accounts = Comptes qu'il voit
plugins-settings = Réglages
plugins-edit-settings = Modifier les réglages
plugins-save = Enregistrer
plugins-cancel = Annuler
plugins-settings-saved = Réglages enregistrés.
plugins-secret-saved = Enregistré
plugins-not-set = Non défini
plugins-setting-too-long = Ce réglage est trop long.
plugins-remove = Supprimer
plugins-remove-title = Supprimer { $name } ?
plugins-remove-body = Ses réglages et ce qu'il a enregistré sur cet appareil seront aussi supprimés.
plugins-panel-empty = Rien à afficher pour ce message.
plugins-try-again = Réessayer
plugins-turned-off = Votre organisation a désactivé les plugins.
plugins-not-installed = Aucun plugin { $id } n'est installé.
plugins-not-allowed = { $name } n'est pas autorisé sur cet appareil.
plugins-not-for-account = { $name } n'est pas autorisé à voir le courrier de ce compte.
plugins-changed-while-read = { $name } a changé pendant sa lecture. Réessayez.
plugins-bad-answer = { $name } a répondu quelque chose que Picacho ne peut pas utiliser.
plugins-too-much-work = { $name } a pris trop de temps et a été arrêté.
plugins-failed = { $name } s'est arrêté sur une erreur.
plugins-not-a-package = Ce n'est pas un paquet de plugin. Il lui faut un plugin.json et un plugin.wasm.
plugins-package-too-large = Ce plugin est trop volumineux.
plugins-bad-manifest = Son plugin.json est inutilisable : { $why }
plugins-bad-module = Son plugin.wasm ne peut pas s'exécuter : { $why }
