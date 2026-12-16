# Picacho in French: a community translation of locales/en/notify.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

notify-new-messages =
    { $count ->
        [1] Nouveau message
       *[other] { $count } nouveaux messages
    }

notify-a-snoozed-message-is-back-in = Un message en attente est de retour dans la boîte de réception

notify-snoozed-messages-are-back-in-the = { $count } messages en attente sont de retour dans la boîte de réception

notify-back-from-snooze = De retour de la mise en attente

notify-scheduled-message-sent = Message programmé envoyé

notify-no-reply-yet = Pas encore de réponse

notify-a-message-without-a-reply = Un message dont vous attendez la réponse n'en a pas

notify-messages-without-a-reply = { $count } messages dont vous attendez la réponse n'ont pas de réponse

notify-to = { $subject } — à { $to }

notify-a-scheduled-message-wasnt-sent = Un message programmé n'a pas été envoyé

notify-its-in-drafts = Il est dans les brouillons.

notify-its-in-drafts-2 = { $subject } : { $error } Il est dans les brouillons.

notify-no-subject = (Sans objet)

notify-upcoming-event = Événement à venir

notify-calendar = Agenda

notify-open = Ouvrir

notify-actions = Actions

notify-mark-as-read = Marquer comme lu

notify-archive = Archiver

notify-delete = Supprimer

notify-reply = Répondre
notify-join-meeting = Rejoindre la réunion

notify-mark-all-as-read = Tout marquer comme lu

notify-archive-all = Tout archiver

notify-delete-all = Tout supprimer

notify-the-account-is-gone = Le compte n'existe plus

notify-digest-title = Votre synthèse · { $day }

notify-digest-ready =
    { $count ->
        [one] Votre synthèse de 1 conversation ou message est prête.
       *[other] Votre synthèse de { $count } conversations et messages est prête.
    }

notify-digest-ready-needs =
    { $needs ->
        [one] Votre synthèse de { $count } conversations et messages est prête ; 1 a besoin de vous.
       *[other] Votre synthèse de { $count } conversations et messages est prête ; { $needs } ont besoin de vous.
    }

notify-outbox-message-sent = Message de la boîte d'envoi envoyé

notify-an-outbox-message-wasnt-sent = Un message de la boîte d'envoi n'a pas pu être envoyé

notify-its-in-the-outbox = Il attend dans la boîte d'envoi.

notify-its-in-the-outbox-2 = { $subject } : { $error } Il attend dans la boîte d'envoi.

notify-picacho-is-locked-with-a-security-key = Picacho est verrouillé par une clé de sécurité

notify-open-picacho-and-unlock-it = Le courrier n'est pas relevé tant que vous n'ouvrez pas Picacho pour le déverrouiller avec votre clé de sécurité.

notify-keep-in-touch = Garder le contact
notify-keep-in-touch-one = Il est temps d'écrire à { $name }
notify-keep-in-touch-many = { $count } personnes à recontacter
notify-keep-in-touch-someone = Il est temps d'écrire à quelqu'un avec qui vous gardez le contact
notify-contacts = Contacts

notify-dismiss = Ignorer

notify-snooze-minutes = Reporter de 10 minutes
