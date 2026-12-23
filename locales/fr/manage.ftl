# Picacho in French: a community translation of locales/en/manage.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

manage-applock-a-passcode-needs-at-least-characters = Un code d'accès doit comporter au moins { $min_passcode } caractères.

manage-applock-a-passcode-cant-begin-or-end = Un code d'accès ne peut pas commencer ni finir par une espace.

manage-archive-the-export-was-stopped = L'exportation a été arrêtée.

manage-archive-mail-cant-be-imported-into-this = Le courrier ne peut pas être importé dans cette boîte aux lettres. Choisissez la boîte de réception, Archives ou l'un de vos dossiers.

manage-archive-the-import-was-stopped = L'importation a été arrêtée.

manage-archive-these-messages-are-already-in-this = Ces messages sont déjà dans ce compte.

manage-archive-message-belongs-to-another-account = Le message appartient à un autre compte

manage-archive-mail-cant-be-moved-into-this = Le courrier ne peut pas être déplacé dans cette boîte aux lettres.

manage-archive-exported =
    { $count ->
        [one] { $count } message exporté
       *[other] { $count } messages exportés
    }

manage-archive-imported =
    { $count ->
        [one] { $count } message importé
       *[other] { $count } messages importés
    }

manage-archive-moved-to =
    { $count ->
        [one] { $count } message déplacé
       *[other] { $count } messages déplacés
    } vers { $name }

manage-archive-and = { $notice } ; { $more }

manage-archive-skipped =
    { $count ->
        [one] { $count } message n'a pas pu l'être
       *[other] { $count } messages n'ont pas pu l'être
    }

manage-archive-marked-deleted =
    { $count ->
        [one] { $count } marqué comme supprimé dans le fichier a été conservé
       *[other] { $count } marqués comme supprimés dans le fichier ont été conservés
    }

manage-automation-too-many-settings = Trop de dossiers sont gardés hors de portée des programmes pour pouvoir l'enregistrer. Gardez plutôt hors de portée un dossier qui les contient.

manage-avatar-this-image-could-not-be-read = Cette image n'a pas pu être lue.

manage-backend-the-server-didnt-allow-this-account = Le serveur n'a pas autorisé ce compte à { $what } : { $why }

manage-backend-couldnt = Impossible de { $what }

manage-backend-sign-in-to-proton-with-its = Connectez-vous à Proton avec ses propres étapes.

manage-backend-choose-the-same-email-address-to = Choisissez la même adresse e-mail pour reconnecter cette boîte aux lettres.

manage-backend-enter-your-password-or-app-password = Saisissez votre mot de passe ou mot de passe d'application.

manage-backend-this-sign-in-can-no-longer = Cette connexion ne peut plus être retentée. Reconnectez-vous.

manage-backend-the-server-didnt-say-which-address = Le serveur n'a pas indiqué quelle adresse s'est connectée. Saisissez votre adresse e-mail et réessayez.

manage-backend-is-already-added = { $email } est déjà ajouté.

manage-backend-sign-in-cancelled = Connexion annulée.

manage-backend-microsoft-signed-you-in-but-outlooks = Microsoft vous a connecté, mais le serveur de messagerie d'Outlook a refusé { $email }. Outlook.com désactive IMAP pour les nouveaux comptes : sur outlook.live.com, ouvrez Paramètres → Courrier → Transfert et IMAP, activez IMAP, enregistrez, puis choisissez Réessayer. Si vous vous connectez à Microsoft avec une adresse différente de votre adresse Outlook, faites de l'adresse Outlook votre alias principal. Les comptes professionnels et scolaires dont IMAP est désactivé peuvent être ajoutés avec « Utiliser Microsoft Graph » à la place.

manage-backend-the-account-this-one-was-shared = Le compte avec lequel celui-ci était partagé n'existe plus. Supprimez celui-ci.

manage-backend-the-account-was-removed = Le compte a été supprimé.

manage-backend-already-sends-as = { $email } envoie déjà sous { $address }.

manage-backend-enter-the-password-for-its-outgoing = Saisissez le mot de passe de son serveur d'envoi.

manage-backend-couldnt-sign-in-to = Impossible de se connecter à { $host }

manage-backend-remove-first-with-this-accounts-sign = Supprimez d'abord { $accounts } : { $count ->
        [one] il était partagé
       *[other] ils étaient partagés
    } avec la connexion de ce compte.

manage-backend-this-account-has-no-saved-password = Ce compte n'a pas de mot de passe enregistré. Reconnectez-vous avec le mot de passe pour cesser d'utiliser Kerberos.

manage-backend-client-certificates-are-for-imap-pop3 = Les certificats clients sont destinés aux comptes IMAP, POP3, JMAP et Exchange.

manage-backend-this-account-signs-in-as-sign = Ce compte se connecte en tant que { $owner } : reconnectez-vous là-bas.

manage-backend-this-accounts-mail-is-not-encrypted = Le courrier de ce compte n'est pas chiffré.

manage-backend-this-message-is-encrypted-remove-this = Ce message est chiffré. Supprimez ce compte Pinal et ajoutez-le de nouveau pour que Picacho reçoive vos clés de chiffrement.

manage-backend-the-server-omitted-requested-headers-cached = Le serveur n'a pas envoyé certains en-têtes ; le courrier ici est conservé. Actualisez pour réessayer.

manage-backend-the-server-reset-this-mailboxs-message = Le serveur a réinitialisé les identités des messages de cette boîte aux lettres. Actualisez cette boîte aux lettres.


manage-backend-duplicate-imap-header-response = Réponse IMAP d'en-têtes en double

manage-backend-this-message-isnt-from-this-pop3 = Ce message ne provient pas de ce compte POP3.

manage-backend-this-message-is-no-longer-on = Ce message n'est plus sur le serveur POP3.

manage-backend-a-download-failed = Un téléchargement a échoué.

manage-backend-the-original-message-is-not-available = Le message d'origine n'est pas disponible hors connexion.

manage-backend-message-no-longer-exists-on-the = Le message n'existe plus sur le serveur

manage-backend-message-exceeds-the-download-limit = Le message dépasse la limite de téléchargement.

manage-backend-this-accounts-folders-arent-kept-on = Les dossiers de ce compte ne sont pas conservés sur le serveur.

manage-backend-message-belongs-to-another-account = Le message appartient à un autre compte

manage-backend-gmail-deletes-mail-for-good-only = Gmail ne supprime définitivement le courrier que depuis la corbeille et les indésirables. Déplacez-le d'abord vers la corbeille.

manage-backend-only-trash-and-spam-can-be = Seules la corbeille et les indésirables peuvent être vidés.

manage-backend-the-pop3-server-didnt-confirm-deleting = Le serveur POP3 n'a pas confirmé la suppression du courrier téléchargé ; il est revérifié la prochaine fois.

manage-backend-the-folder-is-no-longer-on = Le dossier « { $folder } » n'est plus sur le serveur.

manage-backend-this-server-doesnt-allow-new-labels = Ce serveur n'autorise pas de nouvelles étiquettes dans « { $folder } ».

manage-backend-could-not-download-messages-from-their = Impossible de télécharger les messages depuis leur boîte aux lettres. Actualisez d'abord cette boîte aux lettres.

manage-backend-this-sender-offers-no-way-to = Cet expéditeur ne propose aucun moyen de se désabonner.

manage-backend-sends-only-as-its-aliases-settings = { $email } n'envoie que sous ses alias (Réglages → Transfert). Choisissez un alias dans De.

manage-backend-autocrypt-reset-not-an-address = « { $email } » n'est pas une adresse e-mail.

manage-backend-the-message-has-no-sender = Le message n'a pas d'expéditeur.

manage-backend-the-server-didnt-say-where-it = Le serveur n'a pas indiqué où il a classé le message.

manage-backend-the-server-didnt-keep-the-uploaded = Le serveur n'a pas conservé le brouillon téléversé.

manage-backend-a-draft-on-the-server-is = Un brouillon sur le serveur est chiffré pour un certificat que cet appareil n'a pas.

manage-backend-a-draft-on-the-server-couldnt = Un brouillon sur le serveur n'a pas pu être déchiffré.

manage-backend-a-draft-on-the-server-is-2 = Un brouillon sur le serveur est chiffré pour une clé que cet appareil n'a pas.

manage-backend-open-this-message-first = Ouvrez d'abord ce message

manage-backend-attachment-not-found = Pièce jointe introuvable

manage-attachments-couldnt-read = Impossible de lire le texte de cette pièce jointe

manage-backend-the-folder-no-longer-exists-on = Le dossier « { $name } » n'existe plus sur le serveur.

manage-backend-the-account-it-was-shared-with = le compte avec lequel il était partagé

manage-backend-make-folders = créer des dossiers

manage-backend-create = créer « { $label } »

manage-backend-rename-the-folder = renommer le dossier

manage-backend-rename = renommer « { $label } »

manage-backend-delete-the-folder = supprimer le dossier

manage-backend-delete = supprimer « { $label } »

manage-backend-delete-messages = supprimer des messages

manage-backend-put-messages = placer des messages

manage-backend-move-messages-out = déplacer des messages hors de là

manage-backend-change-labels = modifier les étiquettes

manage-backend-change-messages = modifier des messages

manage-backend-remove-messages = supprimer des messages

manage-backend-mark-messages-read = marquer des messages comme lus

manage-backend-star-messages = suivre des messages

manage-backend-a-copy-wasnt-saved-in-sent = Une copie n'a pas été enregistrée dans Envoyés : { $error }

manage-backend-a-copy-couldnt-be-saved-in = Une copie n'a pas encore pu être enregistrée dans Envoyés ({ $error }) ; Picacho réessaiera à la prochaine vérification du courrier.

manage-backend-its-larger-than-the-server-keeps = il est plus volumineux que ce que le serveur conserve ({ $kb } Ko)

manage-backend-it-was-encrypted-to-keys-found =
    { $count ->
        [one] Il a été chiffré pour une clé trouvée automatiquement pour { $addresses }. Comparez son empreinte avec son propriétaire dans Réglages → Chiffrement.
       *[other] Il a été chiffré pour des clés trouvées automatiquement pour { $addresses }. Comparez chaque empreinte avec leurs propriétaires dans Réglages → Chiffrement.
    }

manage-backend-it-may-bounce-at =
    { $count ->
        [one] Il risque d'être rejeté chez { $domains } : un chiffrement de bout en bout était exigé, et ce domaine ne publie ni politique MTA-STS ni enregistrements DANE permettant aux serveurs de l'imposer.
       *[other] Il risque d'être rejeté chez { $domains } : un chiffrement de bout en bout était exigé, et ces domaines ne publient ni politique MTA-STS ni enregistrements DANE permettant aux serveurs de l'imposer.
    }

manage-backend-cant-request-delivery-receipts = { $host } ne peut pas demander d'accusés de remise ; aucun n'a donc été demandé.

manage-background-its-account-was-removed = Son compte a été supprimé.

manage-calendar-files-is-read-only = { $name } est en lecture seule.

manage-calendar-files-too-large = { $path } est trop volumineux pour être un agenda.

manage-calendar-files-no-events = Aucun événement n'a été trouvé dans ce fichier.

manage-calendar-the-calendar-servers-password-is-missing = Le mot de passe du serveur d'agenda est manquant. Configurez-le de nouveau.

manage-calendar-no-calendar-server-is-set-up = Aucun serveur d'agenda n'est configuré.

manage-calendar-this-jmap-server-doesnt-say-which = Ce serveur JMAP n'indique pas sous laquelle de vos adresses il envoie les invitations ; Picacho continue donc de les envoyer par e-mail.

manage-calendar-this-calendar-server-doesnt-send-invitations = Ce serveur d'agenda n'envoie pas lui-même les invitations (il n'offre pas calendar-auto-schedule) ; Picacho continue donc de les envoyer par e-mail.

manage-calendar-only-jmap-accounts-keep-calendars-this = Seuls les comptes JMAP conservent les agendas de cette façon.

manage-calendar-the-account-your-calendars-come-from = Le compte d'où viennent vos agendas a été supprimé. Configurez de nouveau un agenda.

manage-calendar-not-a-jmap-calendar = Ce n'est pas un agenda JMAP.

manage-calendar-give-the-calendar-a-name = Donnez un nom à l'agenda.

manage-calendar-set-up-a-calendar-server-in = Configurez d'abord un serveur d'agenda dans Réglages → Agenda.

manage-calendar-this-task-is-no-longer-on = Cette tâche n'est plus dans votre liste. Relisez-la.

manage-calendar-give-the-task-a-name = Donnez un nom à la tâche.

manage-calendar-none-of-your-calendars-can-take = Aucun de vos agendas ne peut recevoir de nouvelles tâches.

manage-calendar-this-jmap-server-doesnt-keep-tasks = Ce serveur JMAP ne conserve pas de tâches.

manage-calendar-tasks = Tâches

manage-calendar-add-someone-to-see-when-theyre = Ajoutez quelqu'un pour voir quand il est libre.

manage-calendar-attach-files-to-events-on-a = Joignez des fichiers aux événements d'un agenda CalDAV.

manage-calendar-this-event-is-no-longer-in = Cet événement n'est plus dans votre agenda. Relisez-le.

manage-calendar-reminders-unreadable = Les rappels partagés par vos autres appareils n’ont pas pu être lus.

manage-calendar-attachments-are-kept-on-caldav-calendars = Les pièces jointes sont conservées sur les agendas CalDAV.

manage-calendar-give-the-event-a-title = Donnez un titre à l'événement.

manage-calendar-the-event-ends-before-it-starts = L'événement se termine avant de commencer.

manage-calendar-none-of-your-calendars-can-take-2 = Aucun de vos agendas ne peut recevoir de nouveaux événements.

manage-calendar-this-message-has-no-invitation = Ce message n'a pas d'invitation.

manage-calendar-this-event-was-cancelled = Cet événement a été annulé.

manage-calendar-this-invitation-doesnt-say-who-to = Cette invitation n'indique pas à qui répondre.

manage-calendar-this-message-has-no-answer-to = Ce message n'a pas de réponse à une invitation.

manage-calendar-this-message-isnt-an-answer-to = Ce message n'est pas une réponse à une invitation.

manage-calendar-the-answer-doesnt-say-who-its = La réponse n'indique pas de qui elle vient.

manage-calendar-this-answer-is-for-but-came = Cette réponse est destinée à { $email }, mais vient de { $from } ; elle n'a pas été appliquée.

manage-calendar-the-event-this-answers-isnt-in = L'événement auquel cela répond n'est pas dans votre agenda.

manage-calendar-isnt-a-guest-of-this-event = { $email } n'est pas invité à cet événement.

manage-calendar-this-message-proposes-no-time = Ce message ne propose aucun horaire.

manage-calendar-this-proposal-is-for-but-came = Cette proposition est destinée à { $guest }, mais vient de { $from }.

manage-calendar-this-proposal-isnt-from-a-guest = Cette proposition, de { $from }, ne vient pas d'un invité de l'événement ; elle n'a pas été appliquée.

manage-calendar-the-event-this-proposal-is-for = L'événement visé par cette proposition n'est pas dans votre agenda.

manage-calendar-the-proposal-doesnt-say-who-its = La proposition n'indique pas de qui elle vient.

manage-calendar-this-update-is-from-not-the = Cette mise à jour vient de { $from }, et non de l'organisateur de l'événement { $email } ; elle n'a pas été appliquée.

manage-calendar-sender-isnt-vouched-for = Le domaine de { $from } ne garantit pas ce message (DMARC : { $result }) ; il pourrait donc venir de n'importe qui. Votre agenda n'a pas été modifié.

manage-calendar-this-event-is-already-in-your-calendar = Cet événement est déjà dans votre agenda.

manage-calendar-this-update-would-replace-your-own = Cette mise à jour concerne un événement qui est le vôtre, pas un événement auquel vous avez été invité ; elle n'a pas été appliquée.

manage-calendar-this-update-is-older-than-the = Cette mise à jour est plus ancienne que l'événement de votre agenda ; elle n'a pas été appliquée.

manage-calendar-this-message-asks-for-no-event = Ce message ne demande aucun événement.

manage-calendar-the-event-they-ask-about-isnt = L'événement dont ils parlent n'est pas dans votre agenda.

manage-calendar-isnt-a-guest-of-this-event-2 = { $from } n'est pas invité à cet événement.

manage-calendar-this-message-adds-nothing = Ce message n'ajoute rien.

manage-calendar-the-event-this-adds-to-isnt = L'événement auquel cela s'ajoute n'est pas dans votre agenda ; demandez-le à l'organisateur.

manage-calendar-this-addition-isnt-from-the-events = Cet ajout ne vient pas de l'organisateur de l'événement ; il n'a pas été appliqué.

manage-calendar-this-cancellation-isnt-from-the-events = Cette annulation ne vient pas de l'organisateur de l'événement ; elle n'a pas été appliquée.

manage-calendar-this-event-is-no-longer-in-2 = Cet événement n'est plus dans votre agenda.

manage-calendar-edits-that-calendar-is-no-longer-here = Cet agenda n'existe plus. Relisez vos agendas.

manage-calendar-edits-that-calendar-cant-take-events = Cet agenda ne peut pas recevoir d'événements.

manage-calendar-edits-this-is-the-only-calendar = C'est le seul agenda où se trouve l'événement. Supprimez plutôt l'événement.

manage-calendar-only-the-organizer-sends-the-invitations = Seul l'organisateur envoie les invitations.

manage-calendar-only-the-organizer-can-send-this = Seul l'organisateur peut envoyer les invitations de cet événement.

manage-calendar-this-event-has-no-guests-to = Cet événement n'a aucun invité à convier.

manage-calendar-isnt-a-valid-address = « { $to } » n'est pas une adresse valide.

manage-calendar-the-answer-was-sent-but-the = La réponse a été envoyée, mais l'agenda n'a pas été modifié : { $error }

manage-calendar-guest-answered =
    { $answer ->
        [accepted] { $who } a accepté { $event }.
        [declined] { $who } a refusé { $event }.
        [tentative] { $who } viendra peut-être à { $event }.
       *[other] { $who } a répondu à { $event }.
    }

manage-calendar-invited-you = { $who } vous a invité à { $event }.

manage-calendar-someone-invited-you = Quelqu'un vous a invité à { $event }.

manage-calendar-was-cancelled = { $event } a été annulé.

manage-compose-assist-turn-on-first = Activez d'abord l'aide à la rédaction.

manage-compose-assist-unavailable = Rien sur cet appareil n'aide à écrire dans cette langue.

manage-compose-assist-download-first = Téléchargez d'abord le modèle de rédaction (Réglages → IA locale → Aide à la rédaction).

manage-compose-assist-nothing-written = Écrivez d'abord quelque chose, ou sélectionnez le texte à traiter.

manage-compose-assist-no-message = Il n'y a aucun message auquel suggérer des réponses.

manage-compose-assist-too-long = Ce texte est trop long pour être traité d'un coup. Sélectionnez-en une partie et réessayez.

manage-compose-assist-empty = { $service } n'a rien écrit d'utilisable.

manage-compose-assist-system-failed = { $service } n'a pas pu aider avec ce texte.

manage-compose-assist-system-refused = { $service } a refusé d'aider avec ce texte.

manage-compose-assist-system-too-long = Ce texte est trop long pour { $service }. Sélectionnez-en une partie et réessayez.

manage-composing-later-today = Plus tard aujourd'hui

manage-composing-tomorrow-morning = Demain matin

manage-composing-tomorrow-afternoon = Demain après-midi

manage-composing-monday-morning = Lundi matin

manage-composing-this-evening = Ce soir

manage-composing-tomorrow = Demain

manage-composing-this-weekend = Ce week-end

manage-composing-next-week = La semaine prochaine

manage-composing-today-at = aujourd'hui à { $time }

manage-composing-tomorrow-at = demain à { $time }

manage-composing-at = { $day } à { $time }

manage-composing-later = plus tard

manage-custom-headers-name-missing = Un en-tête personnalisé a besoin d'un nom avant son deux-points.

manage-custom-headers-name-invalid = « { $name } » n'est pas un nom d'en-tête : utilisez des lettres, des chiffres et des tirets, sans espaces.

manage-custom-headers-name-not-x = « { $name } » n'est pas un en-tête personnalisé : les en-têtes personnalisés commencent par « X- ».

manage-custom-headers-name-reserved = « { $name } » est un en-tête que Picacho définit lui-même.

manage-custom-headers-name-twice = « { $name } » apparaît plus d'une fois.

manage-custom-headers-value-control = La valeur de « { $name } » ne peut pas contenir de sauts de ligne ni de tabulations.

manage-custom-headers-value-too-long = La valeur de « { $name } » dépasse { $limit } caractères.

manage-custom-headers-too-many = Un message peut avoir au plus { $limit } en-têtes personnalisés.

manage-custom-headers-line-without-colon = « { $line } » a besoin d'un deux-points entre le nom de l'en-tête et sa valeur.

manage-connection-this-connection-cant-send-messages-that = Cette connexion ne peut pas envoyer de messages de cette façon.

manage-connection-the-server-cant-authorize-urls-no = Le serveur ne peut pas autoriser d'URL (pas de URLAUTH).

manage-connection-this-build-cant-read-the-servers = Cette version ne peut pas lire les autorisations d'URL du serveur.

manage-connection-the-server-didnt-authorize-the-url = Le serveur n'a pas autorisé l'URL.

manage-connection-the-server-has-no-folder-and = Le serveur n'a pas de dossier { $label } et n'en a pas créé.

manage-connection-this-account-doesnt-have-permission-to = Ce compte n'a pas la permission de { $what } dans « { $label } » (le serveur lui donne « { $rights } », sans « { $missing } »). Demandez au propriétaire ou à l'administrateur de la boîte aux lettres.

manage-connection-can-only-be-read-on-the = « { $folder } » ne peut être que lu sur le serveur ; Picacho ne peut donc pas { $what } là. Une autre app de messagerie ou les réglages du serveur le retiennent peut-être.

manage-connection-other-messages-in-this-folder-are = D'autres messages de ce dossier sont déjà marqués pour suppression, et ce serveur ne peut pas en retirer seulement quelques-uns (pas de UIDPLUS). Retirez-les ou décochez-les d'abord dans une autre app de messagerie.

manage-connection-cached-message-identity-is-invalid-refresh = L'identité du message en cache n'est pas valide. Actualisez cette boîte aux lettres.

manage-connection-the-server-reset-this-mailboxs-message = Le serveur a réinitialisé les identités des messages de cette boîte aux lettres. Actualisez avant d'ouvrir ou de modifier ce message.

manage-connection-the-mailbox-is-full-the-servers = La boîte aux lettres est pleine : le quota de stockage du serveur est épuisé. Supprimez ou archivez du courrier pour faire de la place.

manage-connection-remove-messages = supprimer des messages

manage-connection-message-from-your-mail-server = Message de votre serveur de messagerie

manage-contacts-the-contacts-servers-password-is-missing = Le mot de passe du serveur de contacts est manquant. Configurez-le de nouveau.

manage-contacts-only-jmap-accounts-keep-contacts-this = Seuls les comptes JMAP conservent les contacts de cette façon.

manage-contacts-the-account-your-contacts-come-from = Le compte d'où viennent vos contacts a été supprimé. Configurez de nouveau les contacts.

manage-contacts-give-the-address-book-a-name = Donnez un nom au carnet d'adresses.

manage-contacts-set-up-a-contacts-server-in = Configurez d'abord un serveur de contacts dans Réglages → Contacts.

manage-contacts-no-contacts-server-is-set-up = Aucun serveur de contacts n'est configuré.

manage-contacts-this-servers-contacts-are-all-read = Tous les contacts de ce serveur sont déjà lus.

manage-contacts-google-directory-workspace-only = Seul un compte Google Workspace a un annuaire à rechercher ; tous les contacts d'un compte Google personnel sont déjà lus.

manage-contacts-not-a-jmap-address-book = Ce n'est pas un carnet d'adresses JMAP.

manage-contacts-give-the-contact-a-name-or = Donnez un nom ou une adresse e-mail au contact.

manage-contacts-isnt-a-valid-email-address = « { $email } » n'est pas une adresse e-mail valide.

manage-contacts-is-too-large-to-be-an = { $path } est trop volumineux pour être un carnet d'adresses.

manage-contacts-no-contacts-were-found-in-that = Aucun contact n'a été trouvé dans ce fichier.

manage-contacts-merge-choose-two-or-more = Choisissez au moins deux contacts à fusionner.

manage-crl-files-that-isnt-a-certificate-revocation-list = Ce n'est pas une liste de révocation de certificats (.crl ou .pem).

manage-crl-files-theres-no-such-revocation-list = Cette liste de révocation n'existe pas.

manage-crl-files-its-issuers-certificate-isnt-here = { $who } : le certificat de son émetteur n'est pas ici

manage-crl-files-revoked-s-certificate-has-been-revoked = Révoqué : le certificat de { $who } a été révoqué.

manage-crl-files-revocation-couldnt-be-checked = La révocation n'a pas pu être vérifiée ({ $reasons }).

manage-crl-files-not-revoked-checked-with-the-certificates = Non révoqué : vérifié auprès de l'émetteur du certificat.

manage-crl-files-no-revocation-published = La révocation n'est pas vérifiée pour { $who } : le certificat indique que son émetteur ne la publie pas.

manage-crypto-these-key-settings-are-not-allowed = Ces réglages de clé ne sont pas autorisés.

manage-crypto-the-password-slot-has-no-key = L'emplacement du mot de passe n'a pas de réglages de clé.

manage-crypto-bad-salt = Sel incorrect.

manage-crypto-check-the-recovery-key-it-has = Vérifiez la clé de récupération. Elle comporte 56 lettres et chiffres.

manage-crypto-a-mail-key-could-not-be = Une clé de messagerie n'a pas pu être lue.

manage-crypto-a-mail-keys-public-half-could = La moitié publique d'une clé de messagerie n'a pas pu être lue.

manage-crypto-a-mail-key-does-not-match = Une clé de messagerie ne correspond pas à sa clé publique.

manage-crypto-this-message-is-too-large-to = Ce message est trop volumineux pour être ouvert.

manage-crypto-this-mail-is-encrypted-enter-your = Ce courrier est chiffré. Saisissez votre mot de passe Pinal pour le lire sur cet appareil.

manage-crypto-that-does-not-unlock-your-mail = Cela ne déverrouille pas votre courrier. Si vous avez changé votre mot de passe Pinal récemment, utilisez votre ancien mot de passe ou votre clé de récupération.

manage-dav-accounts-the-mail-account-your-calendars-or = Le compte de messagerie utilisé par vos agendas ou contacts a été supprimé. Choisissez-en un autre dans les Réglages.

manage-dav-accounts-this-accounts-provider-doesnt-offer-calendars = Le fournisseur de ce compte n'offre pas d'agendas aux autres apps.

manage-dav-accounts-this-accounts-provider-doesnt-offer-contacts = Le fournisseur de ce compte n'offre pas de contacts aux autres apps.

manage-dav-accounts-this-accounts-address-has-no-domain = L'adresse de ce compte n'a pas de domaine permettant de trouver un serveur.

manage-detach-this-message-has-no-attachments = Ce message n'a pas de pièces jointes.
manage-detach-inside-a-language-version = Les fichiers à l'intérieur d'une langue du message ne peuvent pas être supprimés.

manage-detach-message-changed = Le message a changé. Rouvrez-le et choisissez de nouveau les fichiers.

manage-detach-saved-copy-differs = La copie enregistrée ne correspond pas à la pièce jointe.

manage-saving-file-appeared = « { $path } » n'existait pas quand vous l'avez choisi, et existe maintenant. Choisissez un autre nom.

manage-saving-file-changed = « { $path } » a changé depuis que vous avez choisi de le remplacer. Choisissez un autre nom.

manage-detach-the-copy-wasnt-kept-whole = La copie sans pièces jointes n'a pas été gardée entière ; rien n'a donc été retiré.

manage-detach-the-copy-is-left-beside = Une copie sans pièces jointes a été ajoutée, mais elle est incomplète. L'original reste ; supprimez la copie vous-même.

manage-detach-copy-differs = La copie du serveur n'est pas ce qui a été envoyé.

manage-detach-copy-not-found = La copie sans pièces jointes est introuvable sur le serveur ; l'original reste donc.

manage-detach-service-wouldnt-keep-it-whole = { $service } ne garderait pas ce message entier sans ses pièces jointes ; elles ne peuvent donc pas être retirées.

manage-detach-move-it-out-of-trash = Sortez ce message de la corbeille pour retirer ses pièces jointes.

manage-detach-drafts-attachments-are-changed-in-the = Les pièces jointes d'un brouillon se modifient dans le compositeur. Ouvrez le brouillon pour les retirer.

manage-detach-this-message-is-too-large-to = Ce message est trop volumineux (plus de 200 Mo) pour que Picacho le réécrive sans ses pièces jointes.

manage-detach-attachments-cant-be-removed-from-encrypted = Les pièces jointes ne peuvent pas être retirées d'un message chiffré : elles sont scellées dans son chiffrement, et les en sortir reviendrait à conserver le message déchiffré.

manage-detach-choose-a-folder-for-several-attachments = Choisissez un dossier dans lequel détacher plusieurs pièces jointes.

manage-detach-the-folder-isnt-there = Le dossier choisi n'existe plus. Choisissez-en un autre.

manage-detach-couldnt-save-nothing-was-removed = « { $name } » n'a pas pu être enregistré ; rien n'a donc été retiré du message.

manage-detach-remove-attachments = retirer les pièces jointes

manage-detach-the-server-kept-the-original-message = Le serveur a conservé le message d'origine au lieu de la copie sans pièces jointes ; rien n'a donc été retiré.

manage-detach-the-copy-without-attachments-was-added = La copie sans pièces jointes a été ajoutée, mais l'original n'a pas pu être supprimé : les deux sont maintenant sur le serveur. Supprimez l'original vous-même.

manage-detach-this-message-isnt-from-this-account = Ce message ne provient pas de ce compte. Vérifiez le compte et réessayez.

manage-extras-the-sender-didnt-ask-for-a = L'expéditeur n'a pas demandé d'accusé de lecture.

manage-extras-the-read-receipts-address-isnt-valid = L'adresse de l'accusé de lecture « { $to } » n'est pas valide.

manage-extras-message-belongs-to-another-account = Le message appartient à un autre compte

manage-extras-this-account-has-no-domain = L'adresse de ce compte n'a pas de domaine.

manage-extras-this-message-is-too-large-to = Ce message est trop volumineux pour être transféré en entier. Transférez-le dans le corps du message, avec ses pièces jointes.

manage-extras-this-message-couldnt-be-decrypted-to = Ce message n'a pas pu être déchiffré ; il ne peut donc pas être modifié comme nouveau message.

manage-extras-this-mail-service-doesnt-offer-server = Ce service de messagerie n'offre pas de filtres serveur (ManageSieve).

manage-extras-this-server-runs-no-sieve-scripts = Les filtres de ce compte ne sont pas des scripts Sieve ; ils ne peuvent donc pas être écrits à la main.

manage-extras-only-imap-mailboxes-have-access-lists = Seules les boîtes aux lettres IMAP ont des listes d'accès ici.

manage-extras-this-server-doesnt-share-mailboxes-no = Ce serveur ne partage pas les boîtes aux lettres (pas de ACL).

manage-mailbox-acl-name-someone = Saisissez le nom de la personne ou du groupe avec qui partager.

manage-mailbox-acl-name-too-long = Ce nom est trop long ({ $most } caractères au plus).

manage-mailbox-acl-name-has-control-characters = Ce nom contient des caractères qui ne peuvent pas être envoyés au serveur.

manage-mailbox-acl-not-a-server-folder = Cette boîte aux lettres n'est pas un dossier du serveur ; elle ne peut donc pas être partagée.

manage-forwarding-proton-aliases-use-the-accounts-sign-in = Les alias de Proton (alias de masquage d'adresse, conservés dans Proton Pass) utilisent la connexion propre au compte Proton : pas de clé d'API.

manage-forwarding-proton-address = Adresse Proton

manage-forwarding-premium-address = Adresse Premium

manage-forwarding-external-address = Adresse externe

manage-forwarding-proton-aliases-need-a-proton-account = { $email } n'est pas connecté directement à Proton ; ses alias Proton ne peuvent donc pas être listés ici.

manage-forwarding-reading-the-aliass-activity-failed = La lecture de l'activité de l'alias a échoué

manage-forwarding-is-turned-off-at-turn-it = { $email } est désactivé chez { $label }. Activez-le dans les réglages de transfert, ou choisissez une autre adresse dans De.

manage-forwarding-is-not-an-email-address = { $alias } n'est pas une adresse e-mail

manage-forwarding-is-not-an-email-address-2 = { $recipient } n'est pas une adresse e-mail

manage-forwarding-mailboxes = Boîtes aux lettres

manage-forwarding-recipients = Destinataires

manage-forwarding-make-an-api-key-in-simplelogin = Créez une clé d'API dans SimpleLogin sous API Keys.

manage-forwarding-make-an-api-access-token-in = Créez un jeton d'accès à l'API dans addy.io sous Settings, API.

manage-forwarding-copy-the-api-key-from-the = Copiez la clé d'API en bas des réglages de Firefox Relay.

manage-forwarding-your-domain = Votre domaine

manage-forwarding-your-subdomain = Votre sous-domaine

manage-forwarding-premium = Premium

manage-forwarding-free = Gratuit

manage-forwarding-random-words = Mots aléatoires

manage-forwarding-random-characters = Caractères aléatoires

manage-forwarding-no-longer-exists-at = { $email } n'existe plus chez { $service }.

manage-forwarding-is-no-longer-an-alias-picacho = { $email } n'est plus un alias sous lequel Picacho peut envoyer.

manage-jmap-this-account-has-no-folder = Ce compte n'a pas de dossier { $label }.

manage-jmap-the-folder-no-longer-exists-on = Le dossier « { $name } » n'existe plus sur le serveur.

manage-jmap-mail-cant-be-moved-to = Le courrier ne peut pas être déplacé vers { $label }.

manage-jmap-only-jmap-accounts-are-shared-this = Seuls les comptes JMAP sont partagés de cette façon.

manage-jmap-only-a-jmap-accounts-own-sign = Seule la connexion propre d'un compte JMAP a des comptes partagés avec elle.

manage-jmap-this-shared-account-is-already-added = Ce compte partagé est déjà ajouté.

manage-jmap-this-message-isnt-from-this-jmap = Ce message ne provient pas de ce compte JMAP.

manage-jmap-add-at-least-one-recipient = Ajoutez au moins un destinataire.

manage-jmap-the-server-has-no-sending-identity = Le serveur n'a pas d'identité d'envoi pour { $from }. Ajoutez-la dans les réglages de votre service de messagerie.

manage-jmap-the-message-has-no-sender = Le message n'a pas d'expéditeur.

manage-jmap-the-message-went-to-its-other = Le message est parti vers ses autres destinataires, mais pas vers { $address }.

manage-jmap-only-jmap-servers-hold-messages-this = Seuls les serveurs JMAP conservent les messages de cette façon.

manage-jmap-only-jmap-servers-keep-threads = Seuls les serveurs JMAP conservent les fils de discussion.

manage-jmap-only-jmap-servers-report-this = Seuls les serveurs JMAP indiquent cela.

manage-jmap-only-jmap-servers-keep-identities = Seuls les serveurs JMAP conservent les identités.

manage-jmap-this-message-has-no-conversation-on = Ce message n'a pas de conversation sur le serveur.

manage-jmap-only-jmap-accounts-copy-between-themselves = Seuls les comptes JMAP se copient entre eux sur le serveur.

manage-jmap-these-accounts-dont-share-a-sign = Ces comptes ne partagent pas de connexion ; le serveur ne peut donc pas copier entre eux.

manage-jmap-the-account-to-copy-from-isnt = Le compte source de la copie est inconnu.

manage-jmap-attachment-not-found = Pièce jointe introuvable

manage-jmap-enter-a-folder-name-without = Saisissez un nom de dossier sans « / ».

manage-jmap-only-jmap-folders-are-moved-this = Seuls les dossiers JMAP et Tuta sont déplacés de cette façon.

manage-jmap-a-folder-cant-go-inside-itself = Un dossier ne peut pas aller dans lui-même.

manage-jmap-you-may-not-make-folders-inside = Vous n'avez pas le droit de créer des dossiers dans « { $folder } ».

manage-jmap-only-jmap-folders-are-subscribed-to = Seuls les dossiers IMAP et JMAP sont abonnés de cette façon.

manage-jmap-only-jmap-folders-are-listed-this = Seuls les dossiers IMAP et JMAP sont listés de cette façon.

manage-jmap-this-jmap-server-has-no-server = Ce serveur JMAP n'a pas de filtres serveur, seulement une réponse d'absence.

manage-jmap-this-jmap-server-doesnt-offer-server = Ce serveur JMAP n'offre pas de filtres serveur (JMAP for Sieve Scripts).

manage-large-invalid-download-folder = Dossier de téléchargement non valide

manage-large-this-message-is-larger-than-picacho = Ce message est plus volumineux que ce que Picacho télécharge en entier.

manage-large-message-no-longer-exists-on-the = Le message n'existe plus sur le serveur

manage-large-this-attachment-is-larger-than-picacho = Cette pièce jointe est plus volumineuse que ce que Picacho télécharge (1 Go).

manage-large-invalid-imap-section = Section IMAP non valide

manage-large-the-message-no-longer-exists-on = Le message n'existe plus sur le serveur

manage-large-this-attachment-is-too-large = Cette pièce jointe est trop volumineuse.

manage-large-the-attachments-encoding-is-damaged = L'encodage de la pièce jointe est endommagé

manage-local-ai-the-downloaded-model-isnt-the-published = Le modèle téléchargé n'est pas celui qui est publié ; il n'a donc pas été installé.

manage-local-ai-the-isnt-published-yet-and-isnt = Le modèle { $model } n'est pas encore publié, et { $path } n'est pas là pour l'installer (entraînez-le avec models/{ $id }/train.py)

manage-local-ai-isnt-installed = { $label } n'est pas installé.

manage-local-ai-the-model-has-no-threshold = Le modèle n'a pas de seuil

manage-local-ai-couldnt-delete = Impossible de supprimer { $path }

manage-local-ai-couldnt-delete-2 = Impossible de supprimer { $dir }

manage-local-ai-the-model-wont-load = Le modèle { $model } ne se charge pas : le fichier n'est pas un modèle que Picacho exécute. Supprimez-le et téléchargez-le de nouveau.

manage-local-ai-replies-the-reply-model-has-outputs-but = Le modèle de réponses a { $classes } sorties, mais { $count } réponses sont attendues

manage-local-ai-categories-the-model-has-outputs-but = Le modèle de catégories de la boîte de réception a { $classes } sorties, mais { $count } catégories sont attendues

manage-local-ai-runtime-couldnt-read = Impossible de lire { $path }

manage-local-ai-runtime-not-a-picacho-model = Ce n'est pas un modèle Picacho

manage-local-ai-runtime-the-models-dimensions-are-out-of = Les dimensions du modèle sont hors limites

manage-local-ai-runtime-the-model-file-is-incomplete = Le fichier du modèle est incomplet

manage-local-ai-runtime-the-model-has-invalid-weights = Le modèle a des poids non valides

manage-local-ai-runtime-not-a-picacho-tagger-model = Ce n'est pas un modèle d'étiquetage Picacho

manage-model-enter-a-valid-email-address = Saisissez une adresse e-mail valide.

manage-model-enter-a-name-without-line-breaks = Saisissez un nom sans sauts de ligne.

manage-model-enter-a-valid-reply-to-address = Saisissez une adresse Répondre à valide.

manage-model-enter-valid-automatic-cc-addresses = Saisissez jusqu'à 20 adresses Cc automatiques valides, séparées par des virgules.

manage-model-enter-valid-automatic-bcc-addresses = Saisissez jusqu'à 20 adresses Cci automatiques valides, séparées par des virgules.

manage-model-enter-a-valid-outgoing-server-hostname = Saisissez un nom d'hôte de serveur d'envoi valide.

manage-model-ports-must-be-between-1-and = Les ports doivent être compris entre 1 et 65535.

manage-model-enter-a-sign-in-name-without = Saisissez un nom de connexion sans sauts de ligne.

manage-model-enter-valid-incoming-and-smtp-server = Saisissez des noms d'hôte valides pour les serveurs de réception et SMTP.

manage-model-browser-sign-in-isnt-set-up = La connexion par le navigateur n'est pas configurée pour { $label } dans cette version.

manage-model-oauth-is-available-for-pinal-mail = OAuth est disponible pour Pinal Mail, Gmail, Outlook, les serveurs JMAP, et les serveurs IMAP, POP3 et Exchange avec la connexion d'une organisation.

manage-model-single-sign-on-needs-browser-sign = L'authentification unique nécessite la connexion par le navigateur.

manage-model-the-gmail-api-and-microsoft-graph = L'API Gmail et Microsoft Graph sont destinées aux comptes Gmail et Outlook avec connexion par le navigateur.

manage-model-single-sign-on-is-for-imap = L'authentification unique est destinée aux comptes IMAP, POP3 et Exchange Server.

manage-model-enter-the-exchange-server-to-sign-in = Saisissez le serveur Exchange pour vous connecter avec votre organisation : la connexion est pour ce serveur.

manage-model-choose-kerberos-or-single-sign-on = Choisissez Kerberos ou l'authentification unique, pas les deux.

manage-model-enter-the-sign-in-services-address = Saisissez l'adresse du service de connexion (son URL d'émetteur).

manage-model-the-sign-in-services-address-must = L'adresse du service de connexion doit commencer par https://.

manage-model-the-sign-in-scopes-cant-contain = Les portées de connexion ne peuvent pas contenir de sauts de ligne.

manage-model-starttls-is-only-used-for-imap = STARTTLS n'est utilisé que pour IMAP et POP3.

manage-model-the-sign-in-name-cant-contain = Le nom de connexion ne peut pas contenir de sauts de ligne.

manage-model-kerberos-sign-in-is-for-imap = La connexion Kerberos est destinée aux comptes IMAP et POP3.

manage-model-kerberos-sign-in-isnt-available-on = La connexion Kerberos n'est pas disponible sur les téléphones et les tablettes.

manage-model-basic-sign-in-is-for-exchange = La connexion Basic est destinée aux comptes Exchange qui se connectent avec un mot de passe.

manage-model-other = Autre

manage-model-api-token = jeton d'API

manage-model-app-password = mot de passe d'application

manage-model-app-password-2 = Mot de passe d'application

manage-model-app-specific-password = Mot de passe spécifique à l'application

manage-model-bridge-password = Mot de passe Bridge

manage-model-proton-password = Mot de passe Proton

manage-model-password = Mot de passe

manage-model-this-copy-of-picacho-was-built = Cette version de Picacho a été compilée sans connexion Google ; un mot de passe d'application est donc le seul moyen de connecter Gmail.

manage-model-this-copy-of-picacho-was-built-2 = Cette version de Picacho a été compilée sans connexion Microsoft ; un mot de passe d'application est donc le seul moyen de connecter Outlook.

manage-model-turn-on-2-step-verification-in = Activez la validation en deux étapes dans votre compte Google, puis créez un mot de passe d'application et collez-le ici. Les espaces sont ignorés.

manage-model-icloud-needs-an-app-specific-password = iCloud nécessite un mot de passe spécifique à l'application, créé dans votre compte Apple.

manage-model-picacho-talks-to-fastmail-over-jmap = Picacho dialogue avec Fastmail via JMAP. Créez un jeton d'API avec accès au courrier (et à l'envoi et aux filtres, pour les utiliser ici), puis collez-le ici.

manage-model-turn-on-imap-in-zoho-mail = Activez IMAP dans les réglages de Zoho Mail, puis créez un mot de passe d'application.

manage-model-open-proton-mail-bridge-choose-your = Ouvrez Proton Mail Bridge, choisissez votre compte et copiez le mot de passe de sa boîte aux lettres. Bridge doit être en cours d'exécution, avec son certificat approuvé.

manage-model-picacho-signs-in-to-proton-directly = Picacho se connecte directement à Proton ; Proton Mail Bridge n'est pas nécessaire. Le courrier est déchiffré sur cet appareil avec vos clés, qui ne le quittent jamais.

manage-model-turn-on-two-step-verification-in = Activez la validation en deux étapes dans votre compte Microsoft, puis créez un mot de passe d'application et collez-le ici. Les comptes professionnels et scolaires ne peuvent en utiliser un que si leur administrateur l'autorise.

manage-model-inbox = Boîte de réception

manage-model-starred = Suivis

manage-model-sent = Envoyés

manage-model-drafts = Brouillons

manage-model-archive = Archives

manage-model-spam = Indésirables

manage-model-trash = Corbeille

manage-model-folder = Dossier

manage-model-all-mail = Tous les messages

manage-openpgp-the-openpgp-keyring-couldnt-be-read = Le trousseau OpenPGP n'a pas pu être lu.

manage-openpgp-paste-or-choose-an-armored-openpgp = Collez ou choisissez une clé OpenPGP au format ASCII.

manage-openpgp-that-secret-key-couldnt-be-read = Cette clé secrète n'a pas pu être lue.

manage-openpgp-that-keys-signatures-dont-check-out = Les signatures de cette clé ne sont pas valides.

manage-openpgp-that-public-key-couldnt-be-read = Cette clé publique n'a pas pu être lue.

manage-openpgp-no-openpgp-keys-were-found-keys = Aucune clé OpenPGP n'a été trouvée. Les clés commencent par -----BEGIN PGP PUBLIC KEY BLOCK----- ou -----BEGIN PGP PRIVATE KEY BLOCK-----.

manage-openpgp-no-usable-key-for-was-found = Aucune clé utilisable n'a été trouvée pour { $email }.

manage-openpgp-paste-the-whole-fingerprint = Collez l'empreinte entière ({ $count } caractères) ; un identifiant de clé court peut être falsifié.

manage-openpgp-that-fingerprint-doesnt-match-this-key = Cette empreinte ne correspond pas à cette clé. N'utilisez pas la clé tant que vous ne savez pas pourquoi : ce n'est peut-être pas la leur.

manage-openpgp-this-key-has-a-passphrase-enter = Cette clé a une phrase secrète. Saisissez-la pour importer la clé.

manage-openpgp-the-passphrase-is-wrong = La phrase secrète est incorrecte.

manage-openpgp-the-key-couldnt-be-unlocked = La clé n'a pas pu être déverrouillée.

manage-openpgp-a-subkey-couldnt-be-unlocked = Une sous-clé n'a pas pu être déverrouillée.

manage-openpgp-theres-no-openpgp-key-of-yours = Vous n'avez aucune clé OpenPGP pour { $from }. Importez-en une dans Réglages → Chiffrement, ou désactivez Signer.

manage-openpgp-v5-keys-dont-sign = Seul GnuPG pourrait vérifier une signature de votre clé de version 5. Désactivez Signer ou utilisez une autre clé.

manage-openpgp-v5-keys-arent-changed = Picacho ne peut pas modifier les clés de version 5. Utilisez GnuPG.

manage-openpgp-v5-keys-arent-published = Les clés de version 5 ne sont pas publiées : peu d’applications à part GnuPG les lisent.

manage-openpgp-key-version-unsupported = Picacho ne peut pas lire les clés de version { $version }.

manage-openpgp-key-algorithm-unsupported = Picacho ne peut pas utiliser cette clé : { $algorithm } n’est pas pris en charge.

manage-openpgp-your-key-doesnt-sign = Votre clé OpenPGP { $key } ne sert pas à signer. Créez-en ou importez-en une autre dans Réglages → Chiffrement, ou désactivez Signer.

manage-openpgp-theres-no-openpgp-key-for-import = Il n'y a aucune clé OpenPGP pour { $addresses }. Importez la leur dans Réglages → Chiffrement, ou désactivez Chiffrer.

manage-openpgp-cant-be-encrypted = Impossible de chiffrer : { $reasons }.

manage-openpgp-your-key-cant-be-encrypted-to = Votre propre clé OpenPGP pour { $email } ne permet pas de chiffrer : vous ne pourriez pas lire la copie dans Envoyés. Renouvelez-la ou créez-en une autre dans Réglages → Chiffrement, ou désactivez Chiffrer.

manage-openpgp-inline-pgp-sends-plain-text-only = Le PGP intégré n'envoie que du texte brut. Désactivez la mise en forme, ou passez à PGP/MIME.

manage-openpgp-enter-the-address-the-key-is = Saisissez l'adresse pour laquelle la clé est destinée.

manage-openpgp-the-key-couldnt-be-made = La clé n'a pas pu être créée.

manage-openpgp-this-isnt-an-autocrypt-setup-message = Ce n'est pas un message de configuration Autocrypt.

manage-openpgp-enter-the-setup-codes-36-digits = Saisissez les 36 chiffres du code de configuration.

manage-openpgp-the-setup-message-cant-be-read = Le message de configuration ne peut pas être lu.

manage-openpgp-that-setup-code-doesnt-open-it = Ce code de configuration ne l'ouvre pas.

manage-openpgp-warning-the-sender-inside-the-message = Attention : l'expéditeur à l'intérieur du message ({ $protected }) n'est pas l'expéditeur affiché ({ $outer }), et aucune signature ne le prouve

manage-openpgp-not-signed = Non signé

manage-openpgp-files-not-signed = Attention : la signature ne couvre pas ces fichiers, que n'importe qui aurait pu ajouter : { $files }

manage-openpgp-files-not-encrypted = Attention : ces fichiers n'ont pas été chiffrés avec le message, et n'importe qui aurait pu les ajouter : { $files }

manage-openpgp-an-unnamed-file = un fichier sans nom

manage-openpgp-signed-by = Signé par { $who }

manage-openpgp-signed-by-who-isnt-the-sender = Signé par { $who }, qui n'est pas l'expéditeur affiché

manage-openpgp-signed-by-unconfirmed-key = Signé par { $who }, avec une clé qui n'est arrivée que dans son courrier et n'a pas été vérifiée

manage-openpgp-signed-by-a-key-you-havent = Signé, par une clé que vous n'avez pas importée

manage-openpgp-the-signature-doesnt-match-the-message = La signature ne correspond pas : le message a peut-être été modifié

manage-openpgp-keys-the-revocation-couldnt-be-made = La révocation n'a pas pu être créée.

manage-openpgp-keys-a-self-signature-on-the-key = Une auto-signature de la clé ne peut pas être lue.

manage-openpgp-keys-choose-a-time-between-a-second = Choisissez une durée comprise entre une seconde et 136 ans après la création de la clé.

manage-openpgp-keys-the-key-couldnt-be-re-signed = La clé n'a pas pu être re-signée.

manage-openpgp-keys-this-key-has-no-self-signature = Cette clé n'a pas d'auto-signature sur laquelle définir son expiration.

manage-openpgp-keys-that-isnt-one-of-your-keys = Ce n'est pas l'une de vos clés.

manage-organize-from = De

manage-organize-to-or-cc = À ou Cc

manage-organize-subject = Objet

manage-organize-anywhere = N'importe où

manage-organize-mark-as-read = Marquer comme lu

manage-organize-star = Suivre

manage-organize-archive = Archiver

manage-organize-move-to-spam = Déplacer vers les indésirables

manage-organize-move-to-trash = Déplacer vers la corbeille

manage-organize-move-to = Déplacer vers « { $folder } »

manage-organize-label = Étiqueter « { $label } »

manage-parcels-order = Commande { $order }

manage-parcels-ordered = Commandé

manage-parcels-shipped = Expédié

manage-parcels-in-transit = En transit

manage-parcels-out-for-delivery = En cours de livraison

manage-parcels-ready-for-pickup = Prêt à être retiré

manage-parcels-delivered = Livré

manage-parcels-delayed-or-a-problem = Retardé ou problème

manage-parcels-returned = Retourné

manage-parcels-cancelled = Annulé

manage-parcels-summary-probably-delivered = Probablement livré

manage-proton-the-proton-account-its-aliases-come = Le compte Proton d'où viennent ces alias n'est plus dans Picacho.

manage-proton-choose-one-of-the-accounts-folders = Choisissez l'un des dossiers du compte.

manage-proton-the-folder-no-longer-exists-at = Le dossier « { $name } » n'existe plus chez Proton.

manage-proton-enter-your-proton-password = Saisissez votre mot de passe Proton.

manage-proton-sign-in-cancelled = Connexion annulée.

manage-proton-this-sign-in-has-ended-start = Cette connexion est terminée. Recommencez avec votre mot de passe.

manage-proton-that-proton-account-doesnt-have-sign = Ce compte Proton n'a pas { $email }. Connectez-vous au compte auquel il appartient.

manage-proton-is-already-added = { $email } est déjà ajouté.

manage-proton-this-message-isnt-from-proton = Ce message ne provient pas de Proton.

manage-proton-message-exceeds-the-download-limit = Le message dépasse la limite de téléchargement.

manage-proton-proton-doesnt-move-mail-to = Proton ne déplace pas le courrier vers { $label }.

manage-proton-a-draft-at-proton-is-too = Un brouillon chez Proton est trop volumineux pour être ouvert ici.

manage-proton-add-at-least-one-recipient = Ajoutez au moins un destinataire.

manage-remote-search-pop3-servers-cant-search-only-mail = Les serveurs POP3 ne peuvent pas effectuer de recherche ; seul le courrier de cet appareil est recherché.

manage-remote-search-drafts-are-searched-on-this-computer = Les brouillons sont recherchés sur cet appareil.

manage-remote-search-type-something-to-search-for = Saisissez quelque chose à rechercher.

manage-smime-the-s-mime-certificates-couldnt-be = Les certificats S/MIME n'ont pas pu être lus.

manage-smime-that-isnt-a-pkcs-12-file = Ce n'est pas un fichier PKCS#12 (.p12 ou .pfx).

manage-smime-the-password-is-wrong-or-the = Le mot de passe est incorrect, ou le fichier est endommagé.

manage-smime-the-file-has-no-certificate = Le fichier ne contient aucun certificat.

manage-smime-the-file-has-no-private-key = Le fichier ne contient aucune clé privée.

manage-smime-the-files-key-doesnt-belong-to = La clé du fichier n'appartient pas à son certificat.

manage-smime-the-certificate-names-no-email-address = Le certificat ne désigne aucune adresse e-mail.

manage-smime-that-isnt-a-certificate-pem-crt = Ce n'est pas un certificat (.pem, .crt ou .cer).

manage-smime-theres-no-s-mime-certificate-of = Vous n'avez aucun certificat S/MIME pour { $from }. Importez-en un dans Réglages → Chiffrement, ou désactivez Signer.

manage-smime-theres-no-s-mime-certificate-for = Il n'y a aucun certificat S/MIME pour { $addresses }. Ils doivent d'abord vous envoyer du courrier signé, ou vous pouvez importer le leur dans Réglages → Chiffrement.

manage-smime-the-message-couldnt-be-encrypted-with = Le message n'a pas pu être chiffré avec S/MIME.

manage-smime-a-revocation-lists-path-cant-be = Le chemin d'une liste de révocation ne peut pas être lu : { $file }

manage-smime-isnt-a-revocation-list-pem = { $file } n'est pas une liste de révocation (PEM).

manage-smime-the-signers-certificate-names-no-address = Le certificat du signataire ne désigne aucune adresse.

manage-smime-not-signed = Non signé

manage-smime-signed-by-s-mime = Signé par { $who } (S/MIME)

manage-smime-signed-by-s-mime-with-a = Signé par { $who } (S/MIME), avec un certificat qu'aucune autorité approuvée ne garantit

manage-smime-signed-by-s-mime-weak-key = Signé par { $who } (S/MIME), avec une clé trop courte pour être fiable

manage-smime-signed-by-s-mime-on-behalf = Signé par { $who } (S/MIME), qui l'a envoyé pour l'expéditeur affiché

manage-smime-signed-by-s-mime-on-behalf-untrusted = Signé par { $who } (S/MIME), qui l'a envoyé pour l'expéditeur affiché, avec un certificat qu'aucune autorité approuvée ne garantit

manage-smime-signed-by-s-mime-who-isnt = Signé par { $who } (S/MIME), qui n'est pas l'expéditeur affiché

manage-smime-signed-by-s-mime-whose-certificate = Signé par { $who } (S/MIME), dont le certificat a été révoqué

manage-smime-signed-with-s-mime-by-a = Signé avec S/MIME, par un certificat que le message n'inclut pas : il n'a pas pu être vérifié

manage-smime-the-s-mime-signature-doesnt-match = La signature S/MIME ne correspond pas : le message a peut-être été modifié

manage-smime-an-unknown-signer = un signataire inconnu

manage-smime-revocation-isnt-a-valid-address = { $url } n'est pas une adresse valide.

manage-smime-revocation-revocation-is-fetched-over-http-only = La révocation n'est récupérée que via HTTP, pas via { $scheme }.

manage-smime-revocation-names-no-server = { $url } ne désigne aucun serveur.

manage-smime-revocation-is-on-a-local-network = { $url } est sur un réseau local.

manage-smime-revocation-the-revocation-servers-answer-is-too = La réponse du serveur de révocation est trop volumineuse.

manage-smime-revocation-answered = { $url } a répondu { $status }.

manage-smime-revocation-couldnt-fetch = Impossible de récupérer { $url }.

manage-smime-revocation-couldnt-ask = Impossible d'interroger { $url }.

manage-smime-revocation-the-revocation-servers-answer-isnt-a = La réponse du serveur de révocation n'est pas une liste de révocation.

manage-smime-revocation-its-certificate-names-no-revocation-list = Son certificat ne désigne aucune liste de révocation.

manage-smime-revocation-its-revocation-list-hasnt-been-fetched = Sa liste de révocation n'a pas été récupérée.

manage-smime-revocation-no-revocation-list-could-be-fetched = Aucune liste de révocation n'a pu être récupérée.

manage-smime-revocation-gave-a-list-its-issuer-didnt = { $url } a fourni une liste que son émetteur n'a pas signée, ou une liste périmée.

manage-smime-revocation-list-doesnt-apply = { $url } a fourni une liste qui ne couvre pas ce certificat : { $why }

manage-smime-revocation-list-unreadable = elle n'a pas pu être lue

manage-smime-revocation-list-indirect = elle est émise pour le compte d'une autre autorité

manage-smime-revocation-list-delta = elle ne liste que les changements depuis une autre liste

manage-smime-revocation-list-unsupported = elle a une limite que Picacho ne comprend pas

manage-smime-revocation-list-for-other-certificates = elle concerne d'autres certificats

manage-smime-revocation-list-only-some-reasons = { $url } a fourni une liste de certificats révoqués pour certains motifs seulement, qui ne désigne pas celui-ci.

manage-smime-revocation-list-after-it-ended = { $url } a fourni une liste postérieure à la fin du certificat, qui peut l'omettre.

manage-smime-revocation-the-request-couldnt-be-made = la requête n'a pas pu être faite

manage-smime-revocation-the-answer-isnt-an-ocsp-response = la réponse n'est pas une réponse OCSP

manage-smime-revocation-the-responder-couldnt-answer = le répondeur n'a pas pu répondre

manage-smime-revocation-the-answer-is-incomplete = la réponse est incomplète

manage-smime-revocation-the-answer-isnt-signed-by-the = la réponse n'est pas signée par l'émetteur du certificat

manage-smime-revocation-the-answer-isnt-about-this-certificate = la réponse ne concerne pas ce certificat

manage-smime-revocation-the-answer-is-out-of-date = la réponse est périmée

manage-smime-revocation-answer-after-it-ended = le certificat a pris fin et la réponse ne remonte pas si loin

manage-smime-revocation-the-responder-doesnt-know-this-certificate = le répondeur ne connaît pas ce certificat

manage-follow-up-in-a-day = Dans un jour

manage-follow-up-in-days = Dans { $count } jours

manage-follow-up-in-a-week = Dans une semaine

manage-follow-up-in-two-weeks = Dans deux semaines

manage-follow-up-tomorrow = Demain

manage-follow-up-no-message-id = Ce message n'a pas d'identifiant Message-ID : les réponses ne peuvent donc pas être reconnues.

manage-follow-up-another-account = Le message appartient à un autre compte

manage-follow-up-choose-a-time-in-the-future = Choisissez une heure dans le futur.

manage-follow-up-already-replied = { $sender } a déjà répondu.

manage-follow-up-not-noted = Aucun rappel n'a été défini pour lui : { $error }

manage-snooze-snoozing-needs-mail-kept-on-the = La mise en attente nécessite que le courrier soit conservé sur le serveur.

manage-snooze-choose-a-time-in-the-future = Choisissez une heure dans le futur.

manage-snooze-choose-messages-to-snooze = Choisissez des messages à mettre en attente.

manage-snooze-message-belongs-to-another-account = Le message appartient à un autre compte

manage-snooze-this-message-has-no-message-id = Ce message n'a pas d'identifiant Message-ID ; il n'a donc pas pu être retrouvé pour le réveiller.

manage-snooze-proton-didnt-keep-the-new-folder = Proton n'a pas conservé le nouveau dossier.

manage-snooze-the-server-didnt-keep-the-new = Le serveur n'a pas conservé le nouveau dossier.

manage-snooze-create-the-folder = créer le dossier « { $label } »

manage-snooze-move-snoozed-mail-back = ramener le courrier mis en attente

manage-status-waiting-for-your-browser = En attente de votre navigateur…

manage-status-signed-in-finishing-up = Connecté. Finalisation…

manage-status-connecting-to-your-mailbox = Connexion à votre boîte aux lettres…

manage-status-finish-protons-check-in-the-window = Terminez la vérification de Proton dans la fenêtre qui s'est ouverte…

manage-status-cannot-access-saved-credentials = Impossible de lire les informations de connexion enregistrées

manage-status-sign-in-needs-attention = La connexion demande votre attention

manage-status-proton-didnt-register-this-device-for = Proton n'a pas enregistré cet appareil pour les notifications push

manage-status-checking-mail = Vérification du courrier

manage-status-downloading-messages = Téléchargement des messages

manage-status-opening-a-message = Ouverture d'un message

manage-status-updating-messages = Mise à jour des messages

manage-status-sending-mail = Envoi du courrier

manage-status-push-notifications = Notifications push

manage-status-this-mailbox-gets-no-new-mail = Cette boîte aux lettres ne reçoit aucune notification de nouveau courrier tant que Proton n'a pas accepté cet appareil : avec les notifications push activées, les vérifications du nouveau courrier ne le signalent pas. Choisissez Réessayer, ou désactivez les notifications push pour que les vérifications signalent de nouveau le nouveau courrier.

manage-status-your-draft-has-been-kept-check = Votre brouillon est conservé. Vérifiez votre connexion, les destinataires et le serveur d'envoi, puis renvoyez-le.

manage-status-the-server-is-limiting-how-much = Le serveur limite ce que ce compte peut télécharger, comme Gmail après une utilisation intensive. Les vérifications et téléchargements se suspendent et reprennent d'eux-mêmes ; le courrier ici et l'ouverture des messages fonctionnent toujours.

manage-status-allow-picacho-to-access-your-system = Autorisez Picacho à utiliser le trousseau du système, puis choisissez Réessayer. Si les informations de connexion enregistrées manquent, reconnectez-vous. Les vérifications sont suspendues pour cette boîte aux lettres.

manage-status-the-server-could-not-accept-your = Le serveur a refusé votre connexion. Reconnectez-vous ou mettez à jour votre mot de passe d'application. Les vérifications sont suspendues pour cette boîte aux lettres.

manage-status-check-your-connection-and-server-settings = Vérifiez votre connexion et les réglages du serveur, puis réessayez. Le courrier ici reste lisible, et les vérifications continuent selon le calendrier de cette boîte aux lettres.

manage-status-todays-background-download-allowance = Le quota de téléchargement en arrière-plan de ce compte pour aujourd'hui est épuisé ; il reprend à { $local }

manage-status-the-server-is-limiting-this-account = Le serveur limite ce compte ; la synchronisation en arrière-plan reprend à { $local }

manage-store-couldnt-copy-the-local-database = Impossible de copier la base de données locale

manage-store-couldnt-replace-the-local-database = Impossible de remplacer la base de données locale

manage-store-couldnt-open-the-local-database-again = Impossible de rouvrir la base de données locale

manage-sealed-files-couldnt-encrypt-a-file = Impossible de chiffrer le fichier d'un brouillon.

manage-sealed-files-an-encrypted-file-is-damaged = Le fichier chiffré d'un brouillon est endommagé et ne peut pas être lu.

manage-sealed-files-this-file-is-encrypted-with-a-key = Le fichier de ce brouillon est chiffré avec la clé de la base de données locale, qui n'est plus là.

manage-sealed-files-some-files-couldnt-follow =
    { $count ->
        [one] Un fichier de brouillon n'a pas pu
       *[other] { $count } fichiers de brouillon n'ont pas pu
    } être convertis pour suivre le chiffrement de la base de données locale. Picacho conserve la clé dont ils ont besoin et réessaiera.

manage-sealed-files-couldnt-keep-track = Impossible de suivre la conversion des fichiers des brouillons

manage-store-the-server-did-not-supply-a = Le serveur n'a pas fourni de UIDVALIDITY valide

manage-store-invalid-mailbox-snapshot = Instantané de boîte aux lettres non valide

manage-store-couldnt-compact-the-mail-cache = Impossible de compacter le cache du courrier

manage-store-invalid-mailbox-update = Mise à jour de boîte aux lettres non valide

manage-store-couldnt-save-this-setting = Impossible d'enregistrer ce réglage : { $why }

manage-store-couldnt-save-this-setting-the-cache = Impossible d'enregistrer ce réglage : le cache est resté occupé

manage-store-a-saved-message-source-is-damaged = La source d'un message enregistré est endommagée

manage-store-a-saved-message-source-is-damaged-2 = La source d'un message enregistré est endommagée : elle se décompresse au-delà de { $limit } octets

manage-store-cannot-access-the-system-keychain = Impossible d'accéder au trousseau du système

manage-store-cannot-access-the-system-keychain-2 = Impossible d'accéder au trousseau du système : { $error }

manage-store-the-keychain-entry-is-missing-locked = L'entrée du trousseau est manquante, verrouillée, ou l'accès a été refusé

manage-store-saved-credentials-could-not-be-read = Les informations de connexion enregistrées n'ont pas pu être lues

manage-store-a-part-of-a-keychain-entry = Une partie d'une entrée du trousseau est manquante

manage-store-the-keychain-entry-is-locked-or = L'entrée du trousseau est verrouillée, ou l'accès a été refusé

manage-store-could-not-securely-save-to-the = Impossible d'enregistrer dans le trousseau du système

manage-store-could-not-remove-a-keychain-entry = Impossible de supprimer une entrée du trousseau

manage-store-could-not-securely-save-credentials-to = Impossible d'enregistrer les informations de connexion dans le trousseau du système

manage-subscriptions-the-senders-request-to-unsubscribe-couldnt = La demande de désabonnement de l'expéditeur n'a pas pu être vérifiée.

manage-subscriptions-the-senders-unsubscribe-address-isnt-valid = L'adresse de désabonnement de l'expéditeur n'est pas valide.

manage-subscriptions-the-senders-unsubscribe-address-is-on = L'adresse de désabonnement de l'expéditeur est sur un réseau local.

manage-subscriptions-the-senders-redirect-had-no-address = La redirection de l'expéditeur n'avait pas d'adresse.

manage-subscriptions-the-sender-redirected-the-request-to = L'expéditeur a redirigé la demande vers une adresse qui n'est pas en HTTPS.

manage-subscriptions-the-sender-redirected-the-request-to-2 = L'expéditeur a redirigé la demande vers une adresse d'un réseau local.

manage-subscriptions-the-sender-refused-the-request = L'expéditeur a refusé la demande ({ $status }).

manage-subscriptions-the-sender-redirected-the-request-too = L'expéditeur a redirigé la demande trop de fois.

manage-summarize-turn-on-first = Activez d'abord les résumés.

manage-summarize-stopped = Le résumé a été arrêté.

manage-summarize-unavailable = Rien sur cet appareil ne résume le courrier dans votre langue.

manage-summarize-download-first = Téléchargez d'abord le modèle de résumé (Réglages → IA locale → Résumés).

manage-summarize-empty = { $service } n'a rien écrit pour ce courrier.

manage-summarize-system-failed = { $service } n'a pas pu résumer ce courrier.

manage-summarize-system-refused = { $service } a refusé de résumer ce courrier.

manage-summarize-too-long = Ce courrier est trop long pour { $service }.

manage-summarize-system-language = { $service } n'écrit pas dans votre langue.

manage-summarize-system-unavailable = { $service } n'est pas encore prêt. Réessayez plus tard.

manage-summarize-system-busy = { $service } est occupé. Réessayez dans un instant.

manage-undo-only-moves-of-this-accounts-mail = Seuls les déplacements du courrier de ce compte peuvent être annulés.

manage-undo-move-messages-back = remettre les messages à leur place

manage-vault-couldnt-move-the-unreadable-database-aside = Impossible de mettre de côté la base de données illisible

manage-vault-couldnt-read-the-local-database = Impossible de lire la base de données locale

manage-vault-couldnt-read-which-keychain-entry-has = Impossible de lire quelle entrée du trousseau contient la clé de la base de données

manage-vault-picachos-local-database-is-encrypted-and = La base de données locale de Picacho est chiffrée, et le trousseau du système n'a pas fourni sa clé. Déverrouillez le trousseau, ou autorisez Picacho à l'utiliser, et réessayez.

manage-vault-couldnt-save-the-database-key-in = Impossible d'enregistrer la clé de la base de données dans le trousseau du système

manage-vault-the-system-keychain-didnt-keep-the = Le trousseau du système n'a pas conservé la clé de la base de données ; la base de données n'a donc pas été chiffrée.

manage-vault-picachos-local-database-is-encrypted-but = La base de données locale de Picacho est chiffrée, mais sa clé n'est pas dans le trousseau du système. Si le trousseau a été réinitialisé, ou si ce dossier vient d'un autre ordinateur ou compte, la base de données ne peut pas être lue.

manage-vault-picachos-local-database-couldnt-be-decrypted = La base de données locale de Picacho n'a pas pu être déchiffrée avec la clé du trousseau du système.

manage-watch-protons-events-failed = Les événements de Proton ont échoué

manage-watch-jmaps-events-failed = Les événements de JMAP ont échoué

manage-watch-idle-failed = IDLE a échoué

manage-widgets-details-hidden = Détails masqués

manage-widgets-account-number = Compte { $number }

manage-widgets-workspace-number = Espace de travail { $number }

manage-widgets-event = Événement

manage-widgets-package = Colis

manage-widgets-refund = Remboursement

manage-widgets-purchase = Achat

manage-widgets-trip = Voyage

manage-widgets-no-title = (Sans titre)

manage-widgets-picacho-open-to-sign-in = Picacho — ouvrir pour se connecter

manage-widgets-picacho-all-caught-up = Picacho — Tout est à jour

manage-widgets-picacho-unread-messages =
    Picacho — { $count ->
        [one] { $count } message non lu
       *[other] { $count } messages non lus
    }

manage-widgets-unknown = (Inconnu)

manage-widgets-no-subject = (Sans objet)

manage-widgets-upcoming = À venir :

manage-widgets-workspace = Espace de travail : { $name }

manage-gmail-this-message-isnt-from-this-gmail = Ce message ne provient pas de ce compte.

manage-gmail-gmail-doesnt-move-mail-to = Le courrier ne peut pas être déplacé vers { $label } ici.

manage-gmail-a-draft-at-gmail-is-too-large = Un brouillon sur le serveur est trop volumineux pour être ouvert ici.

manage-connection-this-isnt-available-for-accounts = Ce n'est pas disponible pour les comptes { $service } qui utilisent l'API propre à { $service } au lieu d'IMAP.

manage-api-filters-cant-do-this = Les filtres de { $service } ne peuvent pas faire cela : { $what }.

manage-calendar-exchange-always-sends-invitations = Exchange envoie toujours lui-même les invitations pour les événements avec invités.

manage-calendar-not-an-exchange-calendar = Ce n'est pas un agenda Exchange.

manage-calendar-only-accounts-that-use-microsoft = Seuls les comptes Outlook qui utilisent Microsoft Graph conservent ici les agendas Exchange.

manage-contacts-only-accounts-that-use-microsoft = Seuls les comptes Outlook qui utilisent Microsoft Graph conservent ici les contacts Exchange.

manage-contacts-exchange-contacts-have-one-address-book = Les contacts Exchange sont conservés dans un seul carnet d'adresses ici.

manage-contacts-contacts = Contacts

manage-contacts-on-this-computer = Sur cet ordinateur

manage-backend-it-went-as-inline-pgp = Il est parti en PGP intégré, chaque fichier protégé séparément : Microsoft 365 ne peut pas accepter en entier du courrier signé ou chiffré aussi volumineux.

manage-model-the-exchange-address-must-start-with = L'adresse Exchange (EWS) doit commencer par https://.

manage-calendar-only-exchange-accounts = Seuls les comptes Exchange conservent ici les agendas et contacts de cette façon.

manage-calendar-not-a-google-calendar = Ce n'est pas l'un de vos agendas Google.

manage-calendar-not-a-proton-calendar = Ce n'est pas l'un de vos agendas Proton.

manage-calendar-only-google-accounts = Seuls les comptes Google connectés avec Google conservent ici les agendas et contacts de cette façon.

manage-calendar-only-proton-accounts = Seuls les comptes Proton connectés sans Bridge conservent ici les agendas et contacts de cette façon.

manage-calendar-proton-calendar-doesnt-send-invitations = Les serveurs de Proton n'envoient pas d'invitations : Picacho les envoie par e-mail depuis l'adresse de l'agenda, comme le font les apps de Proton.

manage-calendar-proton-keeps-the-series-answer = Votre agenda Proton n’a pas cette occurrence ; l’organisateur a la réponse que vous avez envoyée.

manage-calendar-subscribed-calendars-are-read-only = Un agenda auquel on est abonné est en lecture seule : ses événements appartiennent à son éditeur.

manage-calendar-this-calendar-cant-say-when-people = Cet agenda ne peut pas indiquer quand les gens sont occupés.

manage-calendar-this-calendar-is-no-longer-on = Cet agenda n'existe plus ; relisez vos agendas.

manage-pim-sources-couldnt-read = Impossible de lire { $source }

manage-organize-text = Texte

manage-organize-header = En-tête

manage-organize-mailing-list = Liste de diffusion

manage-organize-size-kb = Taille (Ko)

manage-organize-attachments = Pièces jointes

manage-organize-category = Catégorie

manage-organize-op-contains = contient

manage-organize-op-is = est

manage-organize-op-starts-with = commence par

manage-organize-op-ends-with = finit par

manage-organize-op-matches-pattern = correspond au motif

manage-organize-op-over = dépasse

manage-organize-op-under = est inférieur à

manage-organize-condition = { $field } { $op } « { $value } »

manage-organize-condition-not = Non : { $field } { $op } « { $value } »

manage-organize-has-attachments = A des pièces jointes

manage-organize-has-no-attachments = N'a pas de pièces jointes

manage-organize-and = et

manage-organize-or = ou

manage-organize-rule = Quand { $conditions } → { $actions }

manage-organize-dont-notify = Ne pas notifier

manage-organize-each-condition-needs-a-value = Saisissez ce que la condition recherche

manage-organize-name-the-header = Indiquez l'en-tête que la condition examine, comme X-Mailer

manage-organize-enter-a-size-in-kilobytes = Saisissez une taille en kilo-octets, comme 500

manage-organize-choose-a-category = Choisissez une catégorie

manage-organize-the-pattern-isnt-valid = Le motif n'est pas une expression régulière valide

manage-organize-name-the-folder-or-label = Saisissez le nom du dossier ou de l'étiquette

manage-organize-add-a-condition = Ajoutez une condition à la règle

manage-organize-add-an-action = Ajoutez une action à la règle

manage-organize-a-rule-moves-mail-once = Une règle ne peut déplacer le courrier qu'à un seul endroit

manage-organize-forward-to = Transférer à { $to }

manage-organize-redirect-to = Rediriger vers { $to }

manage-organize-auto-reply = Répondre avec « { $template } »

manage-organize-copy-to = Copier vers « { $folder } »

manage-organize-delete-forever = Supprimer définitivement

manage-organize-play-sound = Jouer « { $sound } »

manage-organize-run-command = Exécuter « { $command } »

manage-organize-choose-a-template = Choisissez le modèle avec lequel répondre

manage-organize-commands-arent-run-here = Les règles ne peuvent pas exécuter de commandes sur cet appareil

manage-organize-the-command-isnt-valid = La commande n'est pas complète : vérifiez ses guillemets

manage-organize-run-extension = Envoyer à l'extension « { $extension } »

manage-organize-choose-an-extension = Choisissez l'extension à laquelle l'envoyer

manage-organize-type-valid-addresses = Saisissez les adresses auxquelles envoyer, séparées par des virgules

manage-organize-too-many-addresses = Une règle envoie à 10 adresses au plus

manage-organize-not-after-sending = Après l'envoi, une règle ne peut pas répondre, utiliser Indésirable ou Ne pas notifier, ni examiner les catégories

manage-organize-rule-sent = Après l'envoi, quand { $conditions } → { $actions }

manage-composing-image-size-actual = Taille réelle

manage-composing-image-size-large = Grande (2048 px)

manage-composing-image-size-medium = Moyenne (1280 px)

manage-composing-image-size-small = Petite (640 px)

manage-merge-too-many-rows = La feuille de calcul a plus de { $max } lignes.

manage-merge-the-file-is-empty = Le fichier est vide.

manage-merge-no-rows-below-the-headings = Le fichier n'a aucune ligne sous ses en-têtes.

manage-merge-too-large = Le fichier est trop volumineux pour un publipostage.

manage-outgoing-cloud-couldnt-share = { $name } n'a pas pu être partagé sous forme de lien

manage-outgoing-cloud-full = Le stockage cloud est plein.

manage-outgoing-cloud-no-link = Le stockage cloud n'a pas fourni de lien vers le fichier.

manage-outgoing-cloud-not-set-up = Le stockage cloud n'est pas configuré.

manage-outgoing-cloud-server-answered = Le stockage cloud a répondu avec l'erreur { $status }.

manage-outgoing-cloud-sign-in-failed = Le stockage cloud n'a pas accepté le nom d'utilisateur et le mot de passe.

manage-outgoing-cloud-the-address-isnt-valid = L'adresse du stockage cloud n'est pas valide.

manage-backend-shared-as-links =
    { $count ->
        [one] { $names } a été partagé sous forme de lien.
       *[other] { $names } ont été partagés sous forme de liens.
    }

manage-outgoing-cloud-server-said = Le stockage cloud a indiqué : { $message }

manage-outgoing-cloud-sign-in-again = Le stockage n'a pas accepté la connexion du compte : reconnectez-le dans Réglages → Rédaction → Grosses pièces jointes.

manage-outgoing-cloud-account-gone = Le compte vers le stockage duquel vont les grosses pièces jointes a été supprimé. Choisissez-en un autre dans Réglages → Rédaction.

manage-outgoing-cloud-not-this-account = Ce compte ne peut pas partager de fichiers de cette façon.

manage-merge-interrupted = Picacho s'est arrêté pendant l'envoi ; il n'est peut-être pas parti

manage-system-search-isnt-allowed = Le courrier ne peut pas aller dans la recherche du système tant qu'il est masqué hors de Picacho ou que la base de données locale est chiffrée.

manage-system-search-stopped = L'ajout du courrier à la recherche du système s'est arrêté de façon inattendue. Il est retenté sous peu.

manage-system-search-no-subject = (Sans objet)

manage-system-search-no-folder = Il n'y a aucun dossier pour les fichiers de la recherche Windows.

manage-system-search-windows-search-off = La recherche Windows ne s'exécute pas sur cet ordinateur ; ces messages ne peuvent donc pas encore y être trouvés. Activez le service de recherche Windows, ou ajoutez « { $path } » dans Options d'indexation.

manage-system-search-windows-search-denied = La recherche Windows n'a pas laissé Picacho ajouter son dossier. Ajoutez « { $path } » dans Options d'indexation.

manage-system-search-windows-search-failed = La recherche Windows n'a pas pu ajouter le dossier de Picacho ({ $e }). Ajoutez « { $path } » dans Options d'indexation.

manage-system-search-couldnt-make-folder = Impossible de créer le dossier « { $path } »

manage-system-search-couldnt-remove-folder = Impossible de supprimer le dossier « { $path } »

manage-system-search-spotlight-unavailable = Spotlight n'est pas disponible pour Picacho ici. Ouvrez Picacho depuis son paquet d'application.

manage-system-search-spotlight-said = Spotlight a indiqué : { $e }

manage-system-search-spotlight-didnt-answer = Spotlight n'a pas répondu.

manage-system-search-android-said = La recherche d'Android a indiqué : { $e }

manage-system-search-android-didnt-answer = La recherche d'Android n'a pas répondu.

manage-system-search-android-full =
    { $count ->
        [one] La recherche d'Android n'avait pas de place pour 1 message. Le courrier le plus récent est conservé.
       *[other] La recherche d'Android n'avait pas de place pour { $count } messages. Le courrier le plus récent est conservé.
    }

manage-system-search-from-on = { $from } · { $date }

manage-system-search-no-session-bus = La recherche du bureau ne peut pas joindre Picacho : { $e }

manage-connection-this-folder-is-kept-on = Ce dossier est conservé sur un autre serveur ({ $host }).

manage-jmap-push-no-such-account = Il n'y a aucun compte JMAP de ce nom pour le push.

manage-unified-push-description = Nouveau courrier dans Picacho

manage-extras-this-server-keeps-no-folder-notes = Ce serveur ne conserve pas de notes sur les dossiers.

manage-extras-this-server-doesnt-run-filters-for = Ce serveur n'exécute pas de filtres pour les dossiers.

manage-extras-this-server-cant-keep-searches = Ce serveur ne peut pas conserver de recherches.

manage-extras-this-server-cant-send-decoded-parts = Ce serveur ne peut pas envoyer de parties décodées par adresse.

manage-extras-relayed-mail-goes-to-an-imap = Le courrier relayé va dans la boîte de réception d'un compte IMAP.

manage-calendar-only-caldav-servers-keep-working-hours = Seuls les serveurs d'agenda CalDAV conservent les heures de travail ici.

manage-calendar-this-calendar-isnt-shared-from-here = Cet agenda n'est pas partagé d'ici : seuls vos propres agendas CalDAV, JMAP, Google, Microsoft 365 et Exchange le sont.

manage-calendar-not-someone-to-share-with = Ce n'est pas quelqu'un avec qui partager.

manage-contacts-these-address-books-arent-shared-from-here = Ces carnets d'adresses ne sont pas partagés d'ici : seuls ceux de CardDAV, JMAP, Exchange et Google Workspace le sont.

manage-contacts-microsoft-365-doesnt-share-address-books = Microsoft 365 ne permet pas aux apps de partager des carnets d'adresses ; partagez-les dans Outlook.

manage-pim-sharing-thats-too-long-to-search-for = C'est trop long pour être recherché.

manage-pim-sharing-google-delegates-contacts-whole = Google ne partage les contacts qu'en lecture et écriture : un délégué les lit et les modifie tous.

manage-pim-sharing-not-an-exchange-address-book = Ce n'est pas l'un des carnets d'adresses de la boîte aux lettres.

manage-contacts-a-directory-is-read-only = Un annuaire est en lecture seule : ses carnets d'adresses ne peuvent être ni créés, ni renommés, ni supprimés ici.

manage-contacts-directory = Annuaire

manage-contacts-no-directory-is-set-up = Aucun annuaire n'est configuré pour ces contacts.

manage-redirect-type-valid-addresses = Saisissez les adresses vers lesquelles rediriger, séparées par des virgules

manage-redirect-isnt-a-valid-address = « { $address } » n'est pas une adresse valide

manage-redirect-too-many-addresses = Un message peut être redirigé vers { $count } adresses au plus

manage-redirect-not-a-message = La source de ce message n'a pas pu être lue ; il ne peut donc pas être redirigé

manage-redirect-cant-redirect-a-draft = Un brouillon ne peut pas être redirigé : ouvrez-le et envoyez-le plutôt

manage-offline-the-folder-got-new-mail = Du courrier est arrivé dans { $folder } après sa suppression hors connexion ; il n'a donc pas été supprimé

manage-offline-too-many-changes-are-waiting = Trop de modifications faites hors connexion attendent une connexion : connectez-vous pour les envoyer d'abord

manage-offline-making-the-folder = Création du dossier { $folder }

manage-offline-renaming-the-folder = Renommage du dossier { $folder } en { $name }

manage-offline-moving-the-folder = Déplacement du dossier { $folder }

manage-offline-subscribing-to-the-folder =
    { $subscribed ->
        [yes] Abonnement au dossier { $folder }
       *[other] Désabonnement du dossier { $folder }
    }

manage-offline-deleting-the-folder = Suppression du dossier { $folder }

manage-offline-deleting-messages =
    { $count ->
        [one] Suppression définitive d'un message
       *[other] Suppression définitive de { $count } messages
    }

manage-offline-saving-the-filters = Enregistrement des filtres

manage-offline-saving =
    { $kind ->
        [task] Enregistrement de la tâche { $title }
        [event] Enregistrement de l'événement { $title }
       *[other] Enregistrement du contact { $title }
    }

manage-offline-deleting =
    { $kind ->
        [task] Suppression de la tâche { $title }
        [event] Suppression de l'événement { $title }
       *[other] Suppression du contact { $title }
    }

manage-offline-couldnt = { $what } (fait hors connexion) n'a pas fonctionné : { $error }

manage-offline-a-change-made-offline-wasnt-made = Une modification faite hors connexion n'a pas été effectuée

manage-offline-this-change-isnt-for-this-account = Cette modification ne peut pas être effectuée ici

manage-offline-the-server-is-another-now = elle a été faite pour un autre serveur que celui configuré maintenant

manage-cloud-file-changed = Le fichier a changé pendant son téléversement.

manage-cloud-clock-wrong = Le stockage a refusé la requête parce que l'horloge de cet appareil est incorrecte.

manage-cloud-too-many-requests = Le stockage reçoit trop de requêtes ; réessayez dans quelques minutes.

manage-cloud-s3-needs-bucket = Saisissez le nom du bucket.

manage-cloud-s3-bucket-isnt-valid = Le nom du bucket n'est pas valide.

manage-cloud-s3-region-isnt-valid = La région n'est pas valide : elle se compose de lettres, de chiffres et de tirets, comme eu-west-1.

manage-cloud-s3-key-refused = Le stockage n'a pas accepté l'ID de clé d'accès et la clé d'accès secrète.

manage-cloud-s3-access-denied = La clé d'accès n'est pas autorisée à déposer des fichiers dans ce bucket.

manage-cloud-s3-no-bucket = Il n'y a aucun bucket nommé { $bucket } là-bas.

manage-cloud-s3-wrong-region = Le bucket est dans une autre région : définissez sa région dans Réglages → Rédaction.

manage-cloud-s3-wrong-region-named = Le bucket est dans la région { $region } : définissez-la dans Réglages → Rédaction.

manage-cloud-s3-no-upload = Le stockage n'a pas accepté le téléversement d'un gros fichier.

manage-cloud-dropbox-no-token = Dropbox n'a pas donné l'accès à Picacho.

manage-cloud-dropbox-connect-again = Dropbox ne donne plus l'accès à Picacho : reconnectez-le dans Réglages → Rédaction → Grosses pièces jointes.

manage-cloud-icloud-only-on-apple = iCloud Drive ne peut être utilisé que sur un Mac, un iPhone ou un iPad.

manage-cloud-icloud-not-available-ios = iCloud Drive n'est pas disponible : connectez-vous à iCloud et activez iCloud Drive dans Réglages.

manage-cloud-icloud-not-entitled = Cette version de Picacho n'est pas signée avec son conteneur iCloud ; elle ne peut donc pas utiliser iCloud Drive.

manage-cloud-icloud-not-available = iCloud Drive n'est pas disponible : connectez-vous à iCloud et activez iCloud Drive dans Réglages Système.

manage-cloud-icloud-upload-failed = iCloud n'a pas pu téléverser le fichier : { $reason }

manage-cloud-icloud-upload-slow = iCloud met trop de temps à téléverser le fichier.

manage-cloud-icloud-no-link = iCloud n'a pas créé de lien vers le fichier : { $reason }

manage-cloud-proton-drive-upload-failed = Proton Drive n'a pas accepté le fichier

# src/manage/vault_keys.rs: the database key wrapped by security keys.

manage-vault-keys-the-local-database-is-locked-with = La base de données locale de Picacho est verrouillée par une clé de sécurité. Branchez-en une configurée pour elle, puis touchez-la.

manage-vault-keys-the-keychain-kept-its-copy = Le trousseau du système a gardé sa copie de la clé de la base de données ; elle n'est donc pas encore protégée par la seule clé de sécurité. Réessayez.

manage-vault-keys-the-file-is-damaged = Le fichier contenant la clé de la base de données protégée par vos clés de sécurité (mail.sqlite3.securitykeys) est endommagé.

manage-vault-keys-at-most = Au plus { $most } clés de sécurité peuvent être configurées.

manage-vault-keys-already-set-up = Cette clé de sécurité est déjà configurée.

manage-vault-keys-couldnt-wrap = Impossible de chiffrer la clé de la base de données avec la clé de sécurité.

manage-vault-keys-didnt-unwrap = Cette clé de sécurité n'a pas donné le secret qu'elle avait donné à sa configuration (a-t-elle été réinitialisée, ou son code PIN ajouté ou retiré ?). Utilisez une autre clé configurée pour Picacho.

manage-vault-keys-couldnt-read = Impossible de lire quelles clés de sécurité gardent la clé de la base de données.

manage-vault-keys-couldnt-save = Impossible d'enregistrer la clé de la base de données protégée par la clé de sécurité.

manage-vault-keys-couldnt-remove = Impossible de supprimer la clé de la base de données protégée par vos clés de sécurité.

manage-vault-keys-encrypt-first = Chiffrez d'abord la base de données locale.

manage-vault-keys-changed-meanwhile = Les clés de sécurité ont changé pendant la configuration de celle-ci. Réessayez.

manage-outgoing-cloud-not-allowed = Votre organisation n'autorise pas ce stockage cloud.

manage-delegation-send-as-denied = { $account } n'a pas le droit d'envoyer en tant que { $mailbox }. Demandez à son administrateur l'autorisation « Envoyer en tant que » sur cette boîte, ou choisissez « Envoyer de la part de » pour elle dans les réglages si c'est ce qui vous a été accordé.

manage-delegation-on-behalf-denied = { $account } n'a pas le droit d'envoyer de la part de { $mailbox }. Demandez à son administrateur l'autorisation « Envoyer de la part de » sur cette boîte, ou choisissez « Envoyer en tant que » pour elle dans les réglages si c'est ce qui vous a été accordé.

manage-delegation-send-as-caption = Boîte partagée · envoyé en son nom via { $email }

manage-delegation-on-behalf-caption = Déléguée · { $name } de la part de celle-ci

manage-delegation-on-behalf-line = { $name } de la part de { $mailbox }

manage-headless-drafts-couldnt-attach = « { $name } » n’a pas pu être joint au brouillon.

manage-compose-assist-strayed = { $service } a écrit autre chose que ce qui était demandé. Réessayez.

manage-delegation-copy-not-allowed = La copie de ce message est dans vos propres éléments envoyés : Microsoft n'a pas encore autorisé Picacho à conserver des copies dans ceux de { $mailbox }. Enregistrez à nouveau cette adresse dans les réglages pour l'autoriser.

manage-delegation-copy-unreachable = La copie de ce message est dans vos propres éléments envoyés : votre compte ne peut pas ouvrir les éléments envoyés de { $mailbox }. Son administrateur peut vous donner accès à cette boîte.
manage-activesync-not-offered = Exchange ActiveSync ne peut pas faire cela.
manage-activesync-cant-hold = Exchange ActiveSync ne peut pas retenir un message pour l'envoyer plus tard.

manage-delegation-copy-access-declined = Microsoft n'a pas donné à Picacho l'accès pour envoyer depuis des boîtes partagées ; leurs copies ne peuvent donc pas être conservées dans leurs propres éléments envoyés.

manage-delegation-no-shared-list = Seuls les comptes Exchange peuvent lister les boîtes partagées que vous pouvez ouvrir.

manage-subaddress-refused = Le serveur d’envoi a refusé d’envoyer depuis l’adresse plus { $address }.

manage-calendar-proton-first-list = Tâches
manage-calendar-proton-tasks-waiting = Les modifications de tâches faites ici n'ont pas encore atteint Proton Drive. Réessayez quand il sera joignable.
manage-calendar-proton-tasks-turned-off = Activez d'abord les Tâches pour ce compte Proton dans Réglages → Agenda.
manage-calendar-proton-task-too-large = La tâche est trop grande pour être conservée dans Proton Drive.

manage-dav-server-policy = Votre organisation ne permet pas aux apps de se connecter à Picacho.
manage-dav-server-security-keys = Indisponible tant que la base de données ne s’ouvre qu’avec une clé de sécurité.
manage-dav-server-port = Choisissez un port entre 1024 et 65535.
manage-dav-server-no-such-collection = Cet agenda ou ce carnet d'adresses n'est pas servi.
manage-dav-server-app-name = Nommez l'app (une ligne, 64 caractères au plus).
manage-dav-server-off = Activez d'abord la connexion des apps.
manage-dav-server-too-many-apps = Picacho donne des mots de passe à 32 apps au plus. Révoquez-en un d'abord.
manage-dav-server-wrong-kind = Cette collection n'accepte pas ce type d'élément.
manage-dav-server-read-only = Cette app peut seulement lire.
manage-dav-server-uid-elsewhere = Un élément avec cet UID existe déjà sous un autre nom.
manage-dav-server-locked = Picacho est verrouillé. Déverrouillez-le pour que les apps se connectent.
manage-dav-server-port-taken = Les apps ne peuvent pas se connecter : le port n'a pas pu être utilisé ({ $error }). Choisissez-en un autre ci-dessous.
manage-dav-server-no-such-app = Cette app a été révoquée.
manage-dav-server-not-made = Le nouvel agenda ou carnet d'adresses est introuvable après sa création.
manage-android-bridge-off = Activez d'abord l'affichage dans les apps de ce téléphone.
manage-android-bridge-wrong-app = Cette app ne peut pas afficher cette collection.
manage-android-bridge-on-this-phone = Sur ce téléphone
manage-android-bridge-policy = Votre organisation ne l’autorise pas.
manage-ios-bridge-off = Activez d'abord l'affichage dans les apps de cet iPhone.
manage-ios-bridge-unavailable = iOS ne l’autorise pas pour le moment.
manage-pim-move-wrong-kind = Choisissez une collection du même type.
manage-pim-move-read-only = Cette collection est en lecture seule.

manage-model-tuta-password = Mot de passe Tuta
manage-model-picacho-signs-in-to-tuta = Picacho se connecte directement à Tuta. Les e-mails sont déchiffrés sur cet appareil.
manage-backend-sign-in-to-tuta-with-its = Connectez-vous à Tuta avec ses propres étapes.
manage-tuta-the-folder-no-longer-exists-at = Le dossier « { $name } » n'existe plus chez Tuta.
manage-tuta-enter-your-tuta-password = Saisissez votre mot de passe Tuta.
manage-tuta-that-tuta-account-doesnt-have = Ce compte Tuta n'a pas { $email }. Connectez-vous au compte auquel l'adresse appartient.
manage-tuta-this-message-isnt-from-tuta = Ce message ne vient pas de Tuta.

manage-reply-file-unreadable = Impossible de lire { $name }.
manage-tuta-tuta-doesnt-move-mail-to = Tuta ne déplace pas les e-mails vers { $label }.
manage-tuta-a-draft-at-tuta-is-too = Un brouillon chez Tuta est trop volumineux pour être ouvert ici.

manage-calendar-tuta-doesnt-send-invitations = Les serveurs de Tuta n'envoient pas d'invitations : Picacho les envoie depuis votre adresse Tuta.
manage-calendar-not-a-tuta-calendar = Ce n'est pas un calendrier Tuta.
manage-contacts-only-tuta-accounts = Seuls les comptes Tuta gardent ainsi leurs calendriers et contacts ici.

manage-calendar-tuta-shares-to-read-or-change = Tuta partage les calendriers en lecture ou en modification, pas la seule disponibilité.
manage-mail-move-stopped = Arrêté.
manage-mail-move-already-running = Ce déplacement est déjà en cours.
manage-mail-move-account-gone = Un des comptes de ce déplacement a été supprimé.
manage-mail-move-source-unsupported = Le courrier de ce type de compte ne peut pas être déplacé.
manage-mail-move-destination-keeps-nothing = Ce compte garde le courrier sur cet appareil, pas sur un serveur.
manage-mail-move-originals-stay = { $service } peut omettre des parties d'un message ; les originaux ne peuvent donc pas être supprimés. Copiez plutôt les messages.
manage-mail-move-no-folders = Choisissez au moins un dossier.
manage-mail-move-under-way = Un déplacement depuis ce compte n’est pas terminé. Reprenez-le ou oubliez-le d’abord.
manage-mail-move-nothing-kept = Aucun déplacement à reprendre.
manage-mail-move-filters-unsupported = L’un de ces comptes n’a pas de filtres sur le serveur.
manage-mail-move-filters-by-hand = Les filtres du nouveau compte sont écrits à la main. Ajoutez-y ces règles vous-même.
manage-mail-move-filters-other-app = Le nouveau compte utilise les filtres d’une autre app. Reprenez-les d’abord dans ses réglages de filtres.
manage-mail-move-filters-failed = Filtres : { $error }

manage-backend-subscribe = modifier l'abonnement à « { $label } »

manage-calendar-only-a-jmap-calendar-server = Seul un serveur d'agenda JMAP garde des adresses pour les invitations.

manage-calendar-edits-this-is-the-only-place-its-in = C'est le seul endroit où il se trouve. Supprimez-le plutôt.

manage-calendar-edits-that-address-book-is-no-longer-here = Ce carnet d'adresses n'est plus ici. Relisez vos contacts.

manage-calendar-edits-that-calendar-cant-take-tasks = Cet agenda ne peut pas accueillir de tâches.

manage-calendar-edits-this-contact-is-no-longer-here = Ce contact n'est plus ici.

manage-calendar-edits-this-note-is-no-longer-here = Cette note n'est plus ici.

manage-calendar-edits-this-server-cant-show-one-contact = Ce serveur ne peut pas afficher un même contact dans plusieurs carnets d'adresses.

manage-calendar-edits-this-cant-be-copied-here = Impossible de copier cet élément avant son enregistrement sur son serveur.

manage-imip-no-task = Ce message ne contient aucune tâche.

manage-imip-task-cancelled = Cette tâche a été annulée.

manage-imip-task-not-in-list = Cette tâche n'est pas dans votre liste de tâches.
manage-imip-task-not-yours = Vous n'organisez pas cette tâche.

manage-imip-answer-sent-task-not-changed = La réponse a été envoyée, mais la liste de tâches n'a pas changé : { $error }

manage-imip-no-note = Ce message ne contient aucune note.

manage-imip-note-cancelled = Cette note a été retirée.

manage-imip-note-not-kept = Cette note n'est pas dans vos notes.

manage-imip-no-free-busy = Ce message ne demande pas de disponibilités.

manage-imip-free-busy-not-from-asker = Cette demande vient de { $from } et non de { $email } ; aucune plage n'a donc été envoyée.

manage-calendar-tuta-was-updated = { $event } a été mis à jour par son organisateur.

manage-detach-tuta-copy-not-filed-yet = Tuta ajoute encore la copie sans pièces jointes, l'original a donc été conservé. Supprimez-le quand la copie apparaîtra.

manage-mailbox-acl-jmap-shares-with-people = Ce serveur partage des dossiers avec les personnes de son annuaire, pas avec tout le monde ni en retirant des droits.

manage-mailbox-acl-no-one-by-that-name = Personne dans l'annuaire du serveur ne s'appelle « { $name } ».

manage-mailbox-acl-more-than-one-by-that-name = Plusieurs personnes s'appellent « { $name } ». Saisissez son adresse.

manage-model-the-act-as-name-cant-contain = Le nom sous lequel agir est trop long ou contient des caractères de contrôle.

manage-contacts-tuta-list-unnamed = Liste sans nom

manage-contacts-tuta-shares-lists = Tuta partage des listes de contacts, pas vos contacts. Partagez plutôt une liste de contacts.

manage-backend-links-need-password = Les liens ont besoin du mot de passe de liens de votre Tuta Drive. Envoyez-le aux destinataires par un autre moyen.

manage-extras-this-server-cant-convert = Ce serveur ne peut pas convertir les pièces jointes.

manage-extras-not-an-imap-link = Ce n'est pas un lien vers une partie sur un serveur IMAP.

manage-extras-this-server-cant-revoke-links = Ce serveur ne peut pas révoquer les liens vers votre messagerie.

manage-extras-this-server-doesnt-let-limits-be-set = Ce serveur ne permet pas de définir des limites de stockage.

manage-extras-relayed-mail-waits = { $count ->
        [one] { $count } message relayé est conservé ici jusqu'à ce que votre boîte de réception le récupère
       *[other] { $count } messages relayés sont conservés ici jusqu'à ce que votre boîte de réception les récupère
    }

manage-cloud-tuta-link-password-missing = Les liens Tuta Drive demandent un mot de passe, mais aucun n'est enregistré. Définissez-le de nouveau dans Réglages → Rédaction → Grosses pièces jointes.

manage-cloud-tuta-links-not-tuta-drive = Les grandes pièces jointes ne sont pas partagées depuis Tuta Drive.

manage-calendar-drive-tasks-only = Les tâches dans Drive concernent les agendas d'un compte Proton ou Tuta.

manage-calendar-tuta-tasks-waiting = Les modifications de tâches faites ici ne sont pas encore arrivées dans Tuta Drive. Réessayez quand il sera joignable.

manage-calendar-tuta-tasks-turned-off = Activez d'abord les tâches pour ce compte Tuta dans Réglages → Agenda.

manage-calendar-tuta-task-too-large = La tâche est trop volumineuse pour être conservée dans Tuta Drive.

manage-dav-server-full = Picacho n'en garde pas davantage pour les applications. Supprimez-en d'abord quelques-uns.

manage-dav-server-no-color = Les carnets d’adresses n’ont pas de couleur.

manage-dav-server-no-calendars = Cette application ne voit aucun agenda.

manage-dav-server-no-such-item = Cet élément n'existe plus.

manage-dav-server-cant-bind = Cet élément ne peut pas aussi figurer dans cette collection.

manage-dav-server-sharing-off = Cette application n'a pas le droit de partager des collections. Activez le partage entre applications dans Réglages → Apps connectées.

manage-tuta-filters-not = un test qui ne correspond pas

manage-tuta-filters-long-value = une valeur de plus de 1 000 caractères

manage-tuta-filters-header = un en-tête sans nom

manage-calendar-tuta-birthdays = Anniversaires

manage-calendar-birthdays-read-only = Les anniversaires viennent de vos contacts. Modifiez-les là-bas.

manage-calendar-proton-shares-to-read-or-change = Proton partage les agendas en lecture ou en modification, pas seulement en disponibilité.

manage-calendar-proton-invited = { $email } (invité)

manage-calendar-tuta-invited = { $email } (invité)

manage-calendar-tuta-invitation-gone = Cette invitation n'existe plus chez Tuta.

manage-calendar-proton-declined = { $email } (a refusé)

manage-calendar-no-public-links = Seuls vos propres agendas Proton ont des liens publics.

manage-jmap-only-imap-accounts-move-to-jmap = Seuls les comptes IMAP passent à JMAP.

manage-jmap-kerberos-accounts-stay-on-imap = Un compte connecté avec Kerberos reste sur IMAP.

manage-jmap-changes-made-offline-wait-for-the-imap-server = Les modifications faites hors ligne attendent encore le serveur IMAP. Réessayez une fois qu'elles seront envoyées.

manage-jmap-the-imap-server-names-no-jmap-server = Le serveur IMAP n'indique aucun serveur JMAP pour cette boîte.

manage-jmap-the-jmap-server-is-elsewhere = Le serveur JMAP qu'il indique, { $host }, n'est pas dans le domaine du serveur IMAP ; votre mot de passe n'y sera donc pas envoyé. Ajoutez-le comme compte JMAP si vous lui faites confiance.

manage-proton-extras-proton-only = Cela ne fonctionne qu'avec les comptes Proton connectés sans Bridge.

manage-proton-extras-no-premium = Votre forfait Proton n'inclut pas de domaine court pour les adresses.

manage-proton-extras-not-eo = Ce n'est pas un lien vers un message Proton protégé par mot de passe.

manage-proton-extras-label-name = Saisissez un nom d'étiquette sans « / ».

manage-proton-extras-proton-place = C'est l'un des dossiers propres à Proton. Il ne peut pas être renommé ni supprimé.

manage-tuta-not-tuta = Cela ne fonctionne qu'avec les comptes Tuta.

manage-tuta-domain-lookup-failed = Tuta n'a pas pu rechercher { $domain }. Réessayez plus tard.

manage-tuta-domain-not-found = Tuta n'a trouvé aucun domaine { $domain }.

manage-tuta-domain-taken = { $domain } est déjà utilisé avec un autre compte Tuta.

manage-tuta-domain-verify = Ajoutez cet enregistrement TXT à { $domain }, puis ajoutez-le de nouveau : { $record }

manage-proton-kt-audit-failed-title = Key Transparency a trouvé un problème avec vos clés

manage-calendar-delegates-are-a-caldav-servers = Les délégués se définissent sur un serveur CalDAV.

manage-calendar-too-many-delegators = Affichez d'abord les agendas de moins de personnes.

manage-calendar-delegated-calendar-isnt-yours = Cet agenda appartient à quelqu'un qui a fait de vous son délégué. Lui seul peut le modifier.

manage-calendar-only-caldav-calendars-are-ordered = Seuls les agendas CalDAV peuvent être déplacés.

manage-calendar-this-calendar-isnt-there-anymore = Cet agenda n’existe plus.

manage-calendar-dav-shared-with-you = { $who } a partagé « { $name } » avec vous. Acceptez-le dans Réglages → Agenda.

manage-calendar-this-calendar-keeps-no-default-reminders = Le serveur de cet agenda ne garde pas de rappels par défaut.

manage-memos-the-server-didnt-keep-the-note = Le serveur n'a pas gardé la note.

manage-expiry-end-of-today = Fin de la journée

manage-expiry-end-of-tomorrow = Fin de demain

manage-expiry-end-of-the-week = Fin de la semaine

manage-expiry-in-a-week = Dans une semaine

manage-expiry-in-a-month = Dans un mois
manage-reactions-not-an-emoji = Une réaction doit être un seul emoji
