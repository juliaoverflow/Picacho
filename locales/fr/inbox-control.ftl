# Picacho in French: a community translation of locales/en/inbox-control.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

inbox-control-inbox-control = CONTRÔLE DE LA BOÎTE DE RÉCEPTION

inbox-control-vip = VIP

inbox-control-vips = VIP

inbox-control-screener = Filtre des nouveaux expéditeurs

inbox-control-notifications = Notifications

inbox-control-quiet-hours = Heures calmes

inbox-control-vip-placeholder = Adresse ou @domaine, comme patron@travail.example

inbox-control-starts-placeholder = De, par ex. 22:00

inbox-control-ends-placeholder = Jusqu'à, par ex. 07:00

inbox-control-day-mon = Lun

inbox-control-day-tue = Mar

inbox-control-day-wed = Mer

inbox-control-day-thu = Jeu

inbox-control-day-fri = Ven

inbox-control-day-sat = Sam

inbox-control-day-sun = Dim

inbox-control-every-day = Tous les jours

inbox-control-weekdays = Jours ouvrés

inbox-control-weekends = Week-ends

inbox-control-no-days = Aucun jour

inbox-control-notify-everything = Tout

inbox-control-notify-primary-and-vips = Principal et VIP

inbox-control-notify-vips-only = VIP uniquement

inbox-control-add-to-vips = Ajouter l'expéditeur aux VIP

inbox-control-remove-from-vips = Retirer l'expéditeur des VIP

inbox-control-approve-sender = Approuver l'expéditeur

inbox-control-route-to-category = Approuver dans une catégorie…

inbox-control-block-sender = Bloquer l'expéditeur

inbox-control-now-a-vip = { $from } est un VIP : son courrier est marqué et toujours signalé

inbox-control-no-longer-a-vip = { $from } n'est plus un VIP

inbox-control-approved = { $from } approuvé : son courrier arrive dans votre boîte de réception

inbox-control-approved-several =
    { $count ->
        [one] { $count } expéditeur approuvé
       *[other] { $count } expéditeurs approuvés
    } : leur courrier arrive dans votre boîte de réception

inbox-control-blocked-several =
    { $count ->
        [one] { $count } expéditeur bloqué
       *[other] { $count } expéditeurs bloqués
    } : leur courrier va dans la corbeille

inbox-control-enter-times-like = Saisissez des heures comme 22:00 et 07:00

inbox-control-choose-a-day = Choisissez les jours concernés

inbox-control-paused-until = Notifications suspendues jusqu'à { $time }

inbox-control-back-to-inbox = Retour à la boîte de réception

inbox-control-waiting-in-screener =
    { $count ->
        [one] { $count } message d'une personne nouvelle attend dans le filtre des nouveaux expéditeurs
       *[other] { $count } messages de personnes nouvelles pour vous attendent dans le filtre des nouveaux expéditeurs
    }

inbox-control-review = Examiner

inbox-control-vips-about = Le courrier de vos VIP

inbox-control-screener-empty = Personne de nouveau n'attend : le courrier des expéditeurs inconnus s'affiche ici jusqu'à ce que vous décidiez

inbox-control-first-time-sender =
    { $count ->
        [one] Premier e-mail de cet expéditeur
       *[other] { $count } e-mails de cet expéditeur inconnu
    }

inbox-control-approve = Approuver

inbox-control-category = Catégorie

inbox-control-block = Bloquer

inbox-control-remove = Retirer

inbox-control-vips-caption = Le courrier des VIP est marqué d'une couronne, regroupé sous VIP dans la barre latérale et signalé quels que soient les réglages de notification ci-dessous.

inbox-control-add-vip = Ajouter un VIP

inbox-control-screen-new-senders = Filtrer les nouveaux expéditeurs

inbox-control-screen-new-senders-caption = Le courrier d'une personne absente de vos contacts et à qui vous n'avez jamais écrit attend dans le filtre, sans notification, jusqu'à ce que vous l'approuviez, la bloquiez ou l'orientiez. Rien ne bouge sur le serveur.

inbox-control-none-approved = Aucun expéditeur approuvé pour l'instant

inbox-control-approved-sender = { $from } est autorisé

inbox-control-forget = Oublier

inbox-control-alert-for = Alerter pour

inbox-control-alert-for-caption = Quels nouveaux messages Picacho signale. Les VIP sont toujours signalés.

inbox-control-alert-category = Alerter pour { $category }

inbox-control-quiet-hours-caption = Rien n'est signalé pendant ces plages ; le courrier arrive tout de même.

inbox-control-window = { $start } – { $end }

inbox-control-add-quiet-time = Ajouter une plage calme

inbox-control-add = Ajouter

inbox-control-vips-break-through = Laisser passer les VIP

inbox-control-vips-break-through-caption = Signaler le courrier des VIP pendant les heures calmes

inbox-control-resume = Reprendre

inbox-control-pause-notifications = Suspendre les notifications

inbox-control-for-an-hour = Pendant une heure

inbox-control-until-tomorrow = Jusqu'à demain matin

inbox-control-delivery = Distribution

inbox-control-scheduled-delivery = Distribuer le courrier à heures fixes

inbox-control-scheduled-delivery-caption = Le nouveau courrier attend, sans notification ni décompte, et arrive ensemble dans votre boîte de réception aux heures ci-dessous. Rien ne change sur le serveur, et la recherche le trouve toujours.

inbox-control-delivery-times = Distribuer à

inbox-control-no-delivery-times = Aucune heure de distribution : le courrier arrive au fil de l’eau

inbox-control-delivery-placeholder = Heure, comme 09:00

inbox-control-add-delivery-time = Ajouter une heure

inbox-control-remove-delivery-time = Retirer { $time }

inbox-control-delivery-days = Jours de distribution

inbox-control-deliver-vips-at-once = Distribuer aussitôt le courrier des VIP

inbox-control-deliver-vips-at-once-caption = Le courrier des VIP arrive au fil de l’eau et est annoncé comme d’habitude

inbox-control-next-delivery = Prochaine distribution à { $time }

inbox-control-no-delivery-scheduled = Aucune distribution prévue : choisissez une heure et un jour

inbox-control-waiting-count = { $count ->
        [one] { $count } message en attente
       *[other] { $count } messages en attente
    }

inbox-control-waiting-for-delivery = { $count ->
        [one] { $count } message attend la distribution de { $time }
       *[other] { $count } messages attendent la distribution de { $time }
    }

inbox-control-waiting-for-delivery-now = { $count ->
        [one] { $count } message attend la distribution
       *[other] { $count } messages attendent la distribution
    }

inbox-control-deliver-now = Distribuer maintenant

inbox-control-deliver-mail-now = Distribuer le courrier maintenant

inbox-control-delivered = { $count ->
        [one] { $count } message distribué
       *[other] { $count } messages distribués
    }

inbox-control-enter-a-time-like = Saisissez une heure comme 09:00

inbox-control-too-many-delivery-times = Au plus { $count } heures de distribution
