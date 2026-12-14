# Picacho in French: a community translation of locales/en/subscriptions.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

subscriptions-mark-all-as-read = Tout marquer comme lu

subscriptions-mark-all-as-unread = Tout marquer comme non lu

subscriptions-move-all-to-inbox = Tout déplacer vers la boîte de réception

subscriptions-archive-all = Tout archiver

subscriptions-move-all-to-spam = Tout déplacer vers les indésirables

subscriptions-move-all-to-trash = Tout déplacer vers la corbeille

subscriptions-move-all-to-folder = Tout déplacer vers un dossier…

subscriptions-message =
    { $count ->
        [one] { $shown } message
       *[other] { $shown } messages
    }

subscriptions-marked-from-as-read = { $messages } de { $who } marqué(s) comme lu(s)

subscriptions-marked-from-as-unread = { $messages } de { $who } marqué(s) comme non lu(s)

subscriptions-moved-from-to = { $messages } de { $who } déplacé(s) vers { $to }

subscriptions-couldnt-change-s-mail = Impossible de modifier le courrier de { $who } : { $e }

subscriptions-add-this-mailboxs-account-to-unsubscribe = Ajoutez le compte de cette boîte aux lettres pour vous désabonner.

subscriptions-checking-how-to-unsubscribe-from = Recherche de la façon de se désabonner de { $who }…

subscriptions-couldnt-unsubscribe = Impossible de se désabonner : { $e }

subscriptions-email-to-unsubscribe = Envoyer un e-mail à { $to } pour se désabonner ?

subscriptions-a-message-saying-unsubscribe-with-the = Un message disant « unsubscribe », avec l'objet « { $subject } », sera envoyé depuis { $email } à { $to }.

subscriptions-send = Envoyer

subscriptions-open-s-unsubscribe-page = Ouvrir la page de désabonnement de { $who } ?

subscriptions-will-open-in-your-browser = { $url } s'ouvrira dans votre navigateur.

subscriptions-open = Ouvrir

subscriptions-the-senders-signature-doesnt-cover-this =
    {""}
    La signature de l'expéditeur ne couvre pas cette demande ; elle ne vient donc peut-être pas de { $address }.

subscriptions-cancel = Annuler

subscriptions-unsubscribed-from = Désabonné de { $who }

subscriptions-picacho-only-opens-web-and-email = Picacho n'ouvre que les liens web et e-mail.

subscriptions-finish-unsubscribing-from-on-the-page = Terminez le désabonnement de { $who } sur la page qui s'est ouverte

subscriptions-unsubscribed = Désabonné

subscriptions-unsubscribing = Désabonnement…

subscriptions-unsubscribe = Se désabonner

subscriptions-this-message-is-from-a-mailing = Ce message provient d'une liste de diffusion ou d'un abonnement.

subscriptions-subscriptions = Abonnements

subscriptions-choose-a-subscription-to-see-its = Choisissez un abonnement pour voir son courrier

subscriptions-subscribed = Abonnés · { $shown }

subscriptions-unsubscribed-2 = Désabonnés · { $shown }

subscriptions-senders-whose-mail-offers-to-unsubscribe = Expéditeurs dont le courrier propose de se désabonner

subscriptions-sender-message-unread =
    { $senders ->
        [one] { $senders_shown } expéditeur
       *[other] { $senders_shown } expéditeurs
    } · { $messages ->
        [one] { $messages_shown } message
       *[other] { $messages_shown } messages
    } · { $unread } non lus

subscriptions-loading = Chargement…

subscriptions-you-havent-unsubscribed-from-anything-yet = Vous ne vous êtes encore désabonné de rien

subscriptions-no-subscriptions-found = Aucun abonnement trouvé

subscriptions-more-actions = @Autres actions

subscriptions-unread =
    { $count ->
        [one] { $shown } non lu
       *[other] { $shown } non lus
    }

subscriptions-message-2 =
    { $count ->
        [one] { $shown } message
       *[other] { $shown } messages
    }

subscriptions-selected =
    { $count ->
       *[other] { $shown } sélectionnés
    }

subscriptions-mark-as-read = @Marquer comme lu

subscriptions-move-to-trash = @Déplacer vers la corbeille

subscriptions-done = Terminé

subscriptions-back-to-subscriptions = @Retour aux abonnements

subscriptions-message-unread =
    { $address } · { $count ->
        [one] { $shown } message
       *[other] { $shown } messages
    } · { $unread } non lus

subscriptions-no-messages = Aucun message

subscriptions-back-to-the-list = @Retour à la liste

subscriptions-subscriptions-2 = Abonnements › { $name }

subscriptions-last-email = Dernier e-mail { $date }

# The stream of newsletters from the Inbox, read one article at a time
subscriptions-reading = Lecture

# Button over the subscriptions that opens Reading
subscriptions-read = Lire

subscriptions-read-newsletters = Lire les newsletters

subscriptions-back-to-reading = @Retour à Lecture

subscriptions-reading-archive = @Archiver

subscriptions-reading-nothing = Aucune newsletter dans la boîte de réception

subscriptions-reading-no-subject = (Sans objet)

subscriptions-reading-articles = { $count ->
        [one] { $shown } article
       *[other] { $shown } articles
    } · { $unread } non lus

# Switch in Reading and in Settings → Rules & Layout; off at first
subscriptions-reading-hide-inbox = Masquer les newsletters de la boîte de réception

subscriptions-reading-hide-inbox-caption = Les newsletters des expéditeurs auxquels vous êtes abonné n'apparaissent que dans Lecture.
