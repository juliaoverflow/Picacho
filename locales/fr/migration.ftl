# Picacho in French: a community translation of locales/en/migration.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

manage-backup-exported =
    { $accounts ->
        [one] 1 compte
       *[other] { $accounts } comptes
    } et { $settings ->
        [one] 1 réglage sauvegardés.
       *[other] { $settings } réglages sauvegardés.
    }

manage-backup-imported =
    { $accounts ->
        [one] 1 compte
       *[other] { $accounts } comptes
    } et { $settings ->
        [one] 1 réglage restaurés.
       *[other] { $settings } réglages restaurés.
    }

manage-backup-with-credentials =
    { $count ->
        [one] 1 mot de passe ou clé les accompagnait.
       *[other] { $count } mots de passe et clés les accompagnaient.
    }

manage-backup-accounts-kept =
    { $count ->
        [one] 1 compte était déjà là et a été laissé tel quel.
       *[other] { $count } comptes étaient déjà là et ont été laissés tels quels.
    }

manage-backup-damaged = Cette sauvegarde est endommagée, ou incomplète.

manage-backup-unsealed-credentials = Cette sauvegarde contient des mots de passe et des clés sans phrase secrète pour les protéger, ce que Picacho n'écrit jamais ; elle n'a pas été lue.

manage-backup-credentials-need-passphrase = Une sauvegarde contenant des mots de passe nécessite une phrase secrète.

manage-backup-passphrase-too-short = La phrase secrète doit comporter au moins { $min } caractères.

manage-backup-couldnt-seal = Impossible de chiffrer la sauvegarde.

manage-backup-too-large = Ce fichier est trop volumineux pour être une sauvegarde Picacho.

manage-backup-not-one = Ce n'est pas une sauvegarde Picacho.

manage-backup-newer-version = Cette sauvegarde a été créée par une version plus récente de Picacho ({ $version }). Mettez Picacho à jour pour la restaurer.

manage-backup-needs-passphrase = Cette sauvegarde est chiffrée. Saisissez sa phrase secrète.

manage-backup-wrong-passphrase = Cette phrase secrète n'ouvre pas cette sauvegarde.

manage-importers-files = Fichiers de courrier

manage-importers-ost-unsupported = Les fichiers hors connexion d'Outlook (.ost) ne peuvent pas être lus. Exportez le courrier vers un fichier PST depuis Outlook (Fichier › Ouvrir et exporter › Importer/Exporter), puis importez celui-ci.

manage-importers-nothing-found = Aucun courrier, compte, carnet d'adresses ou agenda n'a été trouvé dans { $path }.

manage-importers-no-folder = Le dossier du courrier importé n'a pas pu être créé sur le serveur.

manage-importers-imported-mail =
    { $count ->
        [one] 1 message importé
       *[other] { $count } messages importés
    } depuis { $mailboxes ->
        [one] 1 boîte aux lettres.
       *[other] { $mailboxes } boîtes aux lettres.
    }

manage-importers-skipped =
    { $count ->
        [one] 1 message a été ignoré.
       *[other] { $count } messages ont été ignorés.
    }

manage-importers-failed = Certains n'ont pas pu être importés : { $error }

manage-importers-in-local-folders = Ils sont dans les dossiers locaux, dans « { $folder } ».

manage-importers-already =
    { $count ->
        [one] 1 message était déjà là et n'a pas été importé de nouveau.
       *[other] { $count } messages étaient déjà là et n'ont pas été importés de nouveau.
    }

manage-importers-marked-deleted =
    { $count ->
        [one] 1 message marqué comme supprimé dans l'autre app a été conservé.
       *[other] { $count } messages marqués comme supprimés dans l'autre app ont été conservés.
    }

manage-importers-personal-address-book = Carnet d'adresses personnel

manage-importers-collected-addresses = Adresses collectées

manage-importers-apple-full-disk-access = Le dossier d'Apple Mail n'a pas pu être lu. Pour en importer, autorisez Picacho à accéder à tout le disque dans Réglages Système › Confidentialité et sécurité, puis recherchez de nouveau.

manage-importers-on-my-mac = Sur mon Mac

manage-importers-apple-account = Compte { $n }

manage-importers-apple-contacts = Contacts

manage-importers-pst-unreadable = Ce fichier n'a pas pu être lu comme un fichier de données Outlook (PST) : { $error }

manage-importers-pst-folder-gone = Ce dossier n'est plus dans le fichier de données Outlook.

manage-importers-archive-unreadable = Cette archive n'a pas pu être lue : { $error }

manage-importers-archive-encrypted = Cette archive est chiffrée par un mot de passe, que Picacho ne peut pas ouvrir. Décompressez-la d'abord avec le mot de passe, puis choisissez le dossier qu'elle a créé.

manage-importers-archive-entry-gone = Ce fichier n'est plus dans l'archive.

manage-importers-archive-entry-too-large = Un fichier de l'archive est trop volumineux pour être importé.

manage-importers-olm-unreadable = Ce fichier n'a pas pu être lu comme une archive Outlook pour Mac (.olm) : { $error }

manage-importers-olm-on-my-computer = Sur mon ordinateur

manage-importers-evolution-on-this-computer = Sur cet ordinateur

manage-importers-evolution-personal = Personnel

manage-importers-evolution-old-address-book = Les carnets d'adresses d'Evolution proviennent d'une version antérieure à la 3.8, dont les fichiers ne peuvent pas être lus. Exportez-les en fichiers vCard depuis Evolution (Fichier › Enregistrer le carnet d'adresses en vCard), puis importez-les dans Contacts.

manage-importers-kmail-local-folders = Dossiers locaux

manage-importers-kmail-akonadi = KMail conserve le courrier des comptes IMAP dans la base de données d'Akonadi, qui n'est pas lue : il revient depuis le serveur une fois le compte configuré ici.

manage-importers-takeout-gmail = Gmail

manage-importers-takeout-tasks = Tâches

manage-importers-takeout-unreadable = Cette boîte aux lettres Google Takeout n'a pas pu être lue : { $error }

manage-importers-thunderbird-calendar = Agenda

manage-importers-thunderbird-calendar-old = Cet agenda Thunderbird provient d'une version antérieure à Thunderbird 3, dont les agendas ne peuvent pas être lus. Ouvrez-le d'abord dans un Thunderbird plus récent, ou exportez-le en fichier .ics et importez-le dans l'agenda.

manage-importers-thunderbird-keys-unreadable = Les clés OpenPGP de Thunderbird n'ont pas pu être lues.

manage-importers-thunderbird-primary-password = Les clés de Thunderbird sont protégées par son mot de passe principal. Saisissez-le, puis importez de nouveau les clés.

manage-importers-imported-calendars =
    { $events ->
        [one] 1 événement importé
       *[other] { $events } événements importés
    } et { $tasks ->
        [one] 1 tâche.
       *[other] { $tasks } tâches.
    }

manage-importers-calendar-already =
    { $count ->
        [one] 1 était déjà dans l'agenda et a été laissé tel quel.
       *[other] { $count } étaient déjà dans l'agenda et ont été laissés tels quels.
    }

manage-importers-calendar-left-out =
    { $count ->
        [one] 1 élément n'a pas pu être lu et a été ignoré.
       *[other] { $count } éléments n'ont pas pu être lus et ont été ignorés.
    }

manage-importers-calendar-failed =
    { $count ->
        [one] L'agenda n'a pas accepté 1 élément.
       *[other] L'agenda n'a pas accepté { $count } éléments.
    }

manage-importers-imported-rules =
    { $count ->
        [one] 1 règle ajoutée.
       *[other] { $count } règles ajoutées.
    }

manage-importers-rules-already =
    { $count ->
        [one] 1 était déjà là.
       *[other] { $count } étaient déjà là.
    }

manage-importers-rules-waiting =
    { $count ->
        [one] 1 concerne un compte qui n'est pas encore configuré : configurez-le, puis importez de nouveau les filtres.
       *[other] { $count } concernent des comptes qui ne sont pas encore configurés : configurez-les, puis importez de nouveau les filtres.
    }

manage-importers-rules-left-out =
    { $count ->
        [one] 1 filtre teste ou fait ce que les règles ne peuvent pas, et a été ignoré.
       *[other] { $count } filtres testent ou font ce que les règles ne peuvent pas, et ont été ignorés.
    }

manage-settings-sync-no-account = Ce compte n'est plus dans Picacho.

manage-settings-sync-account-cant = Les réglages ne peuvent pas être conservés sur le serveur de { $email } : choisissez un compte qui n'est pas POP3.

manage-settings-sync-choose-account-first = Choisissez d'abord le compte par lequel les réglages sont synchronisés.

manage-settings-sync-needs-passphrase = Les réglages synchronisés sont chiffrés. Saisissez la phrase secrète de synchronisation que vous avez définie sur votre autre ordinateur pour les synchroniser ici.

manage-settings-sync-wrong-passphrase = Les réglages synchronisés sont chiffrés avec une autre phrase secrète : elle a peut-être été modifiée sur un autre ordinateur. Saisissez-la ici pour continuer à synchroniser.

manage-settings-sync-damaged = Les réglages synchronisés sur le serveur n'ont pas pu être déchiffrés : ils ont été modifiés là-bas. Rien n'a été pris ni écrasé.

manage-settings-sync-passphrase-too-short = La phrase secrète de synchronisation doit comporter au moins { $min } caractères.

manage-settings-sync-passphrase-too-long = Cette phrase secrète de synchronisation est trop longue.

manage-settings-sync-couldnt-seal = Les réglages synchronisés n'ont pas pu être chiffrés.

manage-shared-list-too-long = Ce que Picacho conserve sur le serveur est trop long pour être lu.

manage-shared-list-unreadable = Ce que Picacho conserve sur le serveur n'a pas pu être lu ; cela provient peut-être d'une version plus récente de Picacho.

manage-shared-remove-old-notes = supprimer les notes dont il n'a plus besoin

manage-maildir-bad-reference = Un message enregistré désigne un fichier en dehors du dossier Maildir de Picacho.

manage-maildir-file-missing = Le fichier du message { $path } est introuvable.

manage-maildir-couldnt-write = Impossible d'écrire un fichier de message dans { $path }.

manage-maildir-not-while-encrypted = Le stockage Maildir conserve les messages sous forme de fichiers lisibles ; il n'est donc pas disponible tant que la base de données est chiffrée.

migration-profiles = Profils

migration-profiles-caption = Chaque profil conserve ses propres comptes, réglages et courrier sur cet ordinateur, et s'ouvre comme un Picacho à part. Picacho peut aussi être lancé avec le nom d'un profil : picacho --profile Travail.

migration-profile-name = Nom du profil

migration-profile-made = Profil « { $name } » créé.

migration-profile-opening = Ouverture de « { $name } »…

migration-profile-is-this-one = C'est le profil ouvert actuellement. Ouvrez un autre profil pour supprimer celui-ci.

migration-this-profile = { $name } (celui-ci)

migration-open = Ouvrir

migration-save-name = Enregistrer le nom

migration-add-existing = Ajouter un dossier…

migration-cancel = Annuler

migration-ask-caption = Affiche le gestionnaire de profils avant l'ouverture de Picacho. Lancer Picacho avec -P l'affiche une fois.

migration-backup = Sauvegarde

migration-backup-caption = Une sauvegarde contient vos réglages, règles, signatures, contacts et agendas conservés ici, et vos comptes, afin qu'un autre ordinateur ou profil puisse reprendre là où celui-ci en est. Le courrier n'y est pas : il revient depuis vos serveurs.

migration-passphrase = Phrase secrète

migration-passphrase-caption = Chiffre la sauvegarde. Nécessaire pour la restaurer ; conservez-la donc précieusement.

migration-include-credentials = Inclure les mots de passe et les clés

migration-include-credentials-caption = Les mots de passe et connexions de vos comptes, les clés OpenPGP et S/MIME, et les mots de passe des agendas et carnets d'adresses, pour que rien n'ait besoin d'une nouvelle connexion. Nécessite une phrase secrète.

migration-export = Sauvegarder…

migration-restore = Restaurer…

migration-restore-from = Restaurer { $name }

migration-restore-caption = Les comptes déjà présents sont conservés tels quels ; les réglages de la sauvegarde remplacent ceux-ci.

migration-restore-settings = Réglages, règles et listes

migration-restore-accounts = Comptes

migration-restore-credentials = Mots de passe et clés

migration-restore-now = Restaurer

migration-working = En cours…

migration-other-apps = Importer depuis une autre app

migration-other-apps-caption = Importe les comptes, le courrier conservé sur cet ordinateur, les carnets d'adresses, agendas et tâches de Thunderbird, Apple Mail, Outlook (fichiers PST), Outlook pour Mac (archives .olm), Evolution et KMail, le courrier, les contacts, agendas et tâches d'un téléchargement Google Takeout, ainsi que les filtres de Thunderbird, Evolution et KMail et les clés OpenPGP de Thunderbird. Rien n'est modifié dans l'autre app.

migration-scan = Rechercher des apps de messagerie

migration-looking = Recherche…

migration-choose = Choisir un dossier ou un fichier…

migration-nothing-found = Aucun profil Thunderbird, Apple Mail, Outlook, Evolution ou KMail n'a été trouvé. Choisissez plutôt un dossier de profil, un fichier PST ou .olm, un téléchargement Google Takeout ou des fichiers de courrier à importer.

migration-set-up = Configurer…

migration-account-added = Ajouté

migration-mailboxes = Boîtes aux lettres conservées sur cet ordinateur

migration-mailboxes-caption = Chacune va dans le dossier de même nom sur le serveur (Boîte de réception, Envoyés, Corbeille et similaires dans les leurs), les autres dans « Imported ».

migration-mailboxes-local-caption = Chacune va dans un dossier de même nom à l'intérieur de « Imported » dans les dossiers locaux, conservé dans la même arborescence que dans l'autre app.

migration-messages =
    { $count ->
        [one] 1 message
       *[other] { $count } messages
    }

migration-size = { $size } Mo

migration-toggle-all = Tout sélectionner ou ne rien sélectionner

migration-into = Dans

migration-into-caption = L'endroit où le courrier importé est conservé : le serveur d'un compte, ou les dossiers locaux de cet ordinateur, qui n'appartiennent à aucun compte.

migration-into-local-folders = Dossiers locaux

migration-import-mail = Importer le courrier

migration-importing = Importation de la boîte aux lettres { $at } sur { $total }…

migration-stop = Arrêter

migration-choose-account = Choisissez un compte ou les dossiers locaux dans lesquels importer le courrier.

migration-choose-mailboxes = Choisissez au moins une boîte aux lettres à importer.

migration-contacts =
    { $count ->
        [one] 1 contact
       *[other] { $count } contacts
    }

migration-import-contacts = Importer les contacts

migration-contacts-imported =
    { $count ->
        [one] 1 contact importé.
       *[other] { $count } contacts importés.
    }

migration-calendars =
    { $events ->
        [one] 1 événement
       *[other] { $events } événements
    } et { $tasks ->
        [one] 1 tâche
       *[other] { $tasks } tâches
    }

migration-where-new-ones-go = Où vont les nouveaux

migration-events-into = Événements dans

migration-events-into-caption = L'agenda dans lequel vont les événements. Un événement déjà présent est remplacé ; importer de nouveau n'ajoute donc rien en double ; personne ne reçoit d'invitation.

migration-tasks-into = Tâches dans

migration-tasks-into-caption = La liste de tâches dans laquelle vont les tâches ; les terminées vont dans Terminées.

migration-import-calendars = Importer les agendas

migration-importing-calendar = Importation de l'agenda { $at } sur { $total }…

migration-rules =
    { $count ->
        [one] 1 filtre sous forme de règle
       *[other] { $count } filtres sous forme de règles
    }

migration-import-rules = Importer les filtres

migration-keys =
    Clés OpenPGP : { $own ->
        [one] 1 à vous
       *[other] { $own } à vous
    } et { $others ->
        [one] 1 d'autres personnes
       *[other] { $others } d'autres personnes
    }

migration-keys-caption = Vos clés et celles des personnes à qui vous écrivez. Les clés que Thunderbird a acceptées sont approuvées ; les autres sont conservées comme non vérifiées.

migration-keys-caption-protected = Vos clés sont ouvertes avec la phrase secrète que Thunderbird conserve pour elles. Si Thunderbird demande un mot de passe principal, ou si une clé a sa propre phrase secrète, saisissez-le ici.

migration-key-password = Mot de passe principal ou phrase secrète

migration-import-keys = Importer les clés

migration-keys-imported =
    { $own ->
        [one] 1 de vos clés importée
       *[other] { $own } de vos clés importées
    } et { $others ->
        [one] 1 clé d'autres personnes.
       *[other] { $others } clés d'autres personnes.
    }

migration-keys-undecided =
    { $count ->
        [one] 1 n'avait pas encore été acceptée dans Thunderbird et est conservée comme non vérifiée.
       *[other] { $count } n'avaient pas encore été acceptées dans Thunderbird et sont conservées comme non vérifiées.
    }

migration-keys-rejected =
    { $count ->
        [one] 1 clé rejetée dans Thunderbird a été ignorée.
       *[other] { $count } clés rejetées dans Thunderbird ont été ignorées.
    }

migration-keys-need-primary-password =
    { $count ->
        [one] 1 de vos clés nécessite le mot de passe principal de Thunderbird : saisissez-le, puis importez de nouveau.
       *[other] { $count } de vos clés nécessitent le mot de passe principal de Thunderbird : saisissez-le, puis importez de nouveau.
    }

migration-keys-locked =
    { $count ->
        [one] 1 de vos clés a sa propre phrase secrète : saisissez-la, puis importez de nouveau.
       *[other] { $count } de vos clés ont leurs propres phrases secrètes : saisissez-les une à une, en important de nouveau après chacune.
    }

migration-keys-unreadable =
    { $count ->
        [one] 1 clé n'a pas pu être lue.
       *[other] { $count } clés n'ont pas pu être lues.
    }

migration-settings-sync = Synchronisation des réglages

migration-sync-caption = Garde les réglages de Picacho identiques sur chacun de vos ordinateurs, via l'un de vos comptes : ils sont conservés en privé sur son serveur, où seul votre Picacho les lit.

migration-sync-through = Synchroniser les réglages via

migration-sync-through-caption = Choisissez le même compte sur chaque ordinateur.

migration-sync-off-choice = Désactivée

migration-sync-appearance = Apparence

migration-sync-appearance-caption = Clair ou sombre, le thème et l'accentuation, les animations et le contraste, les barres d'outils et la taille du texte.

migration-sync-reading = Lecture et confidentialité

migration-sync-reading-caption = Langue, tri, nettoyage des liens et avertissements, logos des expéditeurs, sites de confiance, réglages de lecture par défaut et options d'impression.

migration-sync-organizing = Règles et contrôle de la boîte de réception

migration-sync-organizing-caption = Règles, expéditeurs bloqués, recherches enregistrées, VIP, filtre des nouveaux expéditeurs, catégories de la boîte de réception et Garder le contact.

migration-sync-last = Dernière synchronisation { $when }

migration-sync-not-yet = Pas encore synchronisé

migration-sync-now = Synchroniser maintenant

migration-sync-on = La synchronisation des réglages est activée.

migration-sync-off = La synchronisation des réglages est désactivée.

migration-synced = Réglages synchronisés.

migration-sync-encryption = Chiffrement

migration-sync-encryption-off-caption = Définissez une phrase secrète pour chiffrer les réglages synchronisés sur cet ordinateur avant qu'ils n'atteignent le serveur. Les espaces de travail, les règles de nettoyage des dossiers, ce que l'IA locale a appris et le filtre anti-indésirables peuvent alors aussi être synchronisés. Utilisez la même phrase secrète sur chaque ordinateur : elle ne peut pas être récupérée.

migration-sync-encryption-on-caption = Les réglages synchronisés sont chiffrés avec votre phrase secrète sur cet ordinateur : le serveur ne conserve que ce qu'il ne peut pas lire. Utilisez la même phrase secrète sur chaque ordinateur.

migration-sync-passphrase = Phrase secrète de synchronisation

migration-sync-encrypt = Chiffrer

migration-sync-change-passphrase = Changer la phrase secrète

migration-sync-turn-off-encryption = Désactiver le chiffrement

migration-sync-encrypted = La synchronisation des réglages est chiffrée.

migration-sync-passphrase-changed = La phrase secrète de synchronisation a été changée. Saisissez la nouvelle sur vos autres ordinateurs.

migration-sync-unencrypted = La synchronisation des réglages n'est plus chiffrée sur cet ordinateur.

migration-sync-workspaces = Espaces de travail

migration-sync-workspaces-caption = Les espaces de travail, leurs comptes (par adresse), agendas, notifications et horaires.

migration-sync-cleanup = Règles de nettoyage

migration-sync-cleanup-caption = Les règles de nettoyage des dossiers, le vidage de la corbeille et des indésirables à la fermeture, et l'archivage par date.

migration-sync-local-ai = Apprentissage de l'IA locale

migration-sync-local-ai-caption = La façon dont vous avez trié le courrier dans les catégories de la boîte de réception, et les réponses suggérées que vous avez choisies ou écartées.

migration-sync-junk = Filtre anti-indésirables

migration-sync-junk-caption = Les réglages du filtre anti-indésirables, et le courrier que vous avez marqué comme indésirable ou non : chaque ordinateur apprend de sa propre copie.

migration-sync-notebooks = Carnets

migration-sync-notebooks-caption = Les carnets de cet ordinateur et leurs notes, les plus récentes d'abord, autant qu'il en tient (2 Mo compressés). Les carnets sur des serveurs CalDAV ont leur serveur.

migration-sync-notebooks-left-out =
    { $count ->
        [one] Les carnets de cet ordinateur et leurs notes. 1 note plus ancienne ne tient pas (2 Mo compressés) et reste sur cet ordinateur.
       *[other] Les carnets de cet ordinateur et leurs notes. { $count } notes plus anciennes ne tiennent pas (2 Mo compressés) et restent sur cet ordinateur.
    }

migration-storage = Stockage

migration-maildir = Conserver le courrier téléchargé sous forme de fichiers Maildir

migration-maildir-caption = Chaque message est conservé sous forme de fichier dans un dossier Maildir, que mutt, notmuch et les outils de sauvegarde lisent, plutôt que dans la base de données de Picacho. La recherche et les listes de Picacho fonctionnent de la même façon.

migration-maildir-on = Le courrier téléchargé est désormais conservé sous forme de fichiers Maildir.

migration-maildir-off = Le courrier téléchargé est désormais conservé dans la base de données.

migration-maildir-moving-out =
    Déplacement de { $count ->
        [one] 1 message
       *[other] { $count } messages
    } vers des fichiers Maildir…

migration-maildir-moving-in =
    Retour de { $count ->
        [one] 1 message
       *[other] { $count } messages
    } dans la base de données…

migration-maildir-kept =
    { $count ->
        [one] 1 message est conservé sous forme de fichier Maildir.
       *[other] { $count } messages sont conservés sous forme de fichiers Maildir.
    }

migration-maildir-in-database = Le courrier téléchargé est conservé dans la base de données de Picacho.

migration-show-folder = Afficher le dossier

migration-restore-or-import = Restaurer une sauvegarde ou importer depuis une autre app

manage-archive-folder-name = Archive Picacho

manage-archive-calendar = Agenda

manage-archive-untitled-note = Note sans titre

manage-archive-readme = Cette archive a été créée par Picacho. Le courrier est dans « Mail », un dossier par compte, chaque dossier de courrier étant un fichier mbox (ses sous-dossiers dans un dossier de même nom à côté), que Thunderbird, Apple Mail, mutt et Picacho peuvent importer. « Local Folders » contient le courrier conservé sur cet ordinateur, de la même façon. Les agendas et les tâches sont des fichiers iCalendar (.ics), les contacts des fichiers vCard (.vcf), et les notes des fichiers de journal iCalendar et des fichiers Markdown. « settings.picacho-backup » restaure les réglages et les comptes dans Réglages → Sauvegarde et synchronisation. « manifest.json » indique ce qui se trouve où.

manage-archive-made =
    { $messages ->
        [one] 1 message archivé
       *[other] { $messages } messages archivés
    } dans { $mailboxes ->
        [one] 1 boîte aux lettres
       *[other] { $mailboxes } boîtes aux lettres
    }, { $events ->
        [one] 1 événement ou tâche
       *[other] { $events } événements et tâches
    }, { $contacts ->
        [one] 1 contact
       *[other] { $contacts } contacts
    } et { $notes ->
        [one] 1 note.
       *[other] { $notes } notes.
    }

manage-archive-left-out =
    { $count ->
        [one] 1 message n'a pas pu être lu et a été ignoré.
       *[other] { $count } messages n'ont pas pu être lus et ont été ignorés.
    }

manage-archive-not-listed =
    { $count ->
        [one] Le serveur n'a pas pu lister 1 message, qui n'est pas dans l'archive.
       *[other] Les serveurs n'ont pas pu lister { $count } messages, qui ne sont pas dans l'archive.
    }

manage-archive-offline =
    { $count ->
        [one] Le serveur de 1 compte n'a pas pu être joint : le courrier de cet ordinateur a été archivé.
       *[other] Les serveurs de { $count } comptes n'ont pas pu être joints : le courrier de cet ordinateur a été archivé.
    }

manage-archive-not-sealed-archive = Ce n'est pas une archive Picacho chiffrée.

manage-archive-damaged = Cette archive est endommagée, ou incomplète.

manage-archive-newer-version = Cette archive a été créée par une version plus récente de Picacho ({ $version }). Mettez Picacho à jour pour l'ouvrir.

manage-archive-needs-passphrase = Saisissez d'abord la phrase secrète de l'archive dans Phrase secrète.

manage-archive-wrong-passphrase = Cette phrase secrète n'ouvre pas cette archive.

manage-backup-schedule-off = Désactivées

manage-backup-schedule-daily = Tous les jours

manage-backup-schedule-weekly = Toutes les semaines

manage-backup-schedule-settings = Réglages et comptes

manage-backup-schedule-everything = Tout

manage-backup-schedule-needs-passphrase = Les sauvegardes planifiées sont chiffrées : enregistrez d'abord une phrase secrète pour elles.

manage-backup-schedule-choose-folder = Choisissez un dossier pour les sauvegardes.

manage-backup-schedule-folder-unwritable = Le dossier des sauvegardes n'est pas accessible en écriture.

manage-backup-schedule-no-cloud = Aucun stockage cloud n'est configuré. Configurez-en un dans Réglages → Rédaction → Grosses pièces jointes.

manage-backup-schedule-cloud-unsupported = Ce stockage cloud ne peut pas être utilisé sur cet appareil.

migration-archive = Archive complète

migration-archive-caption = Tout dans un seul fichier ZIP : le courrier de tous vos comptes dans chaque dossier, conservé dans son arborescence, avec les pièces jointes, les dossiers locaux, les agendas et les tâches, les contacts, les notes et les réglages. Le courrier pas encore téléchargé est téléchargé pour l'occasion, puis libéré une fois écrit. Avec une phrase secrète, l'archive est chiffrée, et se rouvre ici en son fichier ZIP.

migration-archive-export = Exporter l'archive…

migration-archive-open = Ouvrir une archive chiffrée…

migration-archive-opened = L'archive a été ouverte en un fichier ZIP.

migration-archiving = Archivage de la boîte aux lettres { $at } sur { $total }…

migration-schedule = Sauvegardes planifiées

migration-schedule-caption = Picacho sauvegarde de lui-même, chiffré avec la phrase secrète enregistrée ici, tant qu'il est ouvert ou s'exécute en arrière-plan, et conserve les sauvegardes les plus récentes.

migration-schedule-how-often = Fréquence

migration-schedule-what = Contenu

migration-schedule-settings-caption = Les réglages, règles, signatures, contacts et agendas conservés ici, et les comptes : petit et rapide.

migration-schedule-everything-caption = Une archive complète : tout le courrier, les agendas, contacts, notes et réglages. Elle peut être volumineuse et prendre du temps.

migration-schedule-where = Où

migration-schedule-folder = Dossier

migration-schedule-cloud = Stockage cloud

migration-schedule-no-folder = Aucun dossier choisi pour l'instant.

migration-schedule-device-folder = Dans Fichiers › Sur mon iPhone › Picacho › Backups.

migration-schedule-choose-folder = Choisir un dossier…

migration-schedule-cloud-caption = Dans le dossier « Backups » de { $place }.

migration-schedule-cloud-none = Configurez d'abord un stockage cloud dans Réglages → Rédaction → Grosses pièces jointes.

migration-schedule-keep = Conserver

migration-schedule-keep-caption = Combien de sauvegardes sont conservées ; les plus anciennes sont supprimées.

migration-schedule-keep-all = Toutes

migration-schedule-credentials-caption = Les mots de passe et connexions de vos comptes, et vos clés, dans chaque sauvegarde.

migration-schedule-passphrase = Phrase secrète de sauvegarde

migration-schedule-passphrase-kept = Une phrase secrète est enregistrée dans le trousseau de cet ordinateur. Restaurer une sauvegarde en a besoin ; conservez-la donc aussi en lieu sûr.

migration-schedule-passphrase-needed = Les sauvegardes planifiées sont toujours chiffrées. Enregistrez la phrase secrète avec laquelle elles sont chiffrées ; en restaurer une en a besoin.

migration-schedule-save-passphrase = Enregistrer la phrase secrète

migration-schedule-change-passphrase = Changer la phrase secrète

migration-schedule-forget-passphrase = Oublier la phrase secrète

migration-schedule-passphrase-saved = La phrase secrète est enregistrée pour les sauvegardes planifiées.

migration-schedule-now = Sauvegarder maintenant

migration-schedule-making = Sauvegarde en cours…

migration-schedule-never = Aucune sauvegarde créée pour l'instant.

migration-schedule-last = Dernière sauvegarde { $when }, vers { $place }.

migration-schedule-failed = La sauvegarde du { $when } n'a pas pu être créée : { $error }

migration-schedule-made = Sauvegardé sous { $name }, vers { $place }.

migration-schedule-already-running = Une sauvegarde est déjà en cours.

migration-schedule-stopped = La sauvegarde a été arrêtée.
