# Picacho in French: a community translation of locales/en/outbox.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

outbox-title = Boîte d'envoi

outbox-caption = Les messages envoyés hors connexion attendent ici et partent dès qu'il y a une connexion. Ouvrez-en un pour le modifier avant son départ.

outbox-empty = Rien n'attend d'être envoyé.

outbox-status =
    { $count ->
        [one] 1 message en attente d'envoi
       *[other] { $count } messages en attente d'envoi
    }

outbox-status-failed =
    { $failed ->
        [one] { $count } dans la boîte d'envoi, 1 non envoyé
       *[other] { $count } dans la boîte d'envoi, { $failed } non envoyés
    }

outbox-to = À { $to }

outbox-waiting = En attente d'une connexion depuis { $since }

outbox-waiting-tried =
    { $count ->
        [one] En attente depuis { $since }, essayé une fois : { $reason }
       *[other] En attente depuis { $since }, essayé { $count } fois : { $reason }
    }

outbox-sending = Envoi…

outbox-failed = Non envoyé : { $error }

outbox-send-now = Envoyer maintenant

outbox-try-again = Réessayer

outbox-send-all = Tout envoyer maintenant

outbox-edit = Modifier

outbox-move-to-drafts = Déplacer vers les brouillons

outbox-delete = Supprimer

outbox-being-sent = Ce message est en cours d'envoi.

outbox-moved-to-drafts = Déplacé vers les brouillons. Il n'est envoyé que lorsque vous l'envoyez de nouveau.

outbox-saved-offline = Aucune connexion : le message attend dans la boîte d'envoi et sera envoyé quand vous serez de nouveau en ligne.

outbox-message-sent = Message de la boîte d'envoi envoyé. { $notes }

outbox-couldnt-send = Un message de la boîte d'envoi n'a pas pu être envoyé : { $error } Il y attend que vous le corrigiez.

outbox-draft-waiting = Dans la boîte d'envoi, en attente d'une connexion · { $body }

outbox-draft-failed = Dans la boîte d'envoi, non envoyé : { $send_error } · { $body }

outbox-banner-waiting = Dans la boîte d'envoi : il est envoyé dès qu'il y a une connexion, sauf s'il est ouvert ici.

outbox-banner-failed = Dans la boîte d'envoi, non envoyé : { $send_error } Modifiez-le et envoyez-le de nouveau.
