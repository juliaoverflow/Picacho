# Picacho in French: a community translation of locales/en/overview.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

overview-good-morning = Bonjour

overview-good-afternoon = Bon après-midi

overview-good-evening = Bonsoir

overview-brief-unread =
    { $count ->
        [one] Un message non lu
       *[other] { $count } messages non lus
    }

overview-brief-needs =
    { $count ->
        [one] une chose qui a besoin de vous
       *[other] { $count } choses qui ont besoin de vous
    }

overview-brief-inbox =
    { $count ->
        [one] { $unread } attend dans votre boîte de réception.
       *[other] { $unread } attendent dans votre boîte de réception.
    }

overview-brief-inbox-and-needs =
    { $count ->
        [one] { $unread } attend dans votre boîte de réception, et la dernière synthèse a trouvé { $needs }.
       *[other] { $unread } attendent dans votre boîte de réception, et la dernière synthèse a trouvé { $needs }.
    }

overview-brief-read-but-needs = Vous êtes à jour, même si la dernière synthèse a trouvé { $needs }.

overview-brief-all-read = Tout ce qui est dans votre { $inbox } est lu.

overview-brief-inbox-word = boîte de réception

overview-brief-all-quiet = Vous êtes à jour. Rien ne vous attend aujourd'hui.

overview-brief-replies =
    { $count ->
        [one] une réponse
       *[other] { $count } réponses
    }

overview-brief-overdue =
    { $count ->
        [one]
            { $all ->
                [one] elle est en retard
               *[other] une est en retard
            }
       *[other] { $count } sont en retard
    }

overview-brief-waiting = Vous attendez { $replies }.

overview-brief-waiting-overdue = Vous attendez { $replies }, et { $overdue }.

overview-brief-next-event = Prochain événement : { $event }.

overview-brief-event = { $title } { $when }

overview-brief-packages =
    { $count ->
        [one] Un colis
       *[other] { $count } colis
    }

overview-brief-on-the-way =
    { $count ->
        [one] { $packages } est en route.
       *[other] { $packages } sont en route.
    }

overview-brief-on-the-way-due =
    { $count ->
        [one] { $packages } est en route, livraison prévue { $when }.
       *[other] { $packages } sont en route, la première livraison prévue { $when }.
    }

overview-brief-snoozed-link =
    { $count ->
        [one] Un message en attente
       *[other] { $count } messages en attente
    }

overview-brief-snoozed =
    { $count ->
        [one] { $snoozed } revient { $when }.
       *[other] { $snoozed } reviennent cette semaine, le premier { $when }.
    }

overview-brief-spent =
    { $count ->
        [one] Vous avez dépensé { $amount } ce mois-ci, sur un reçu.
       *[other] Vous avez dépensé { $amount } ce mois-ci, sur { $count } reçus.
    }

overview-brief-trip-starts = { $trip } commence { $when }.

overview-brief-trip-under-way = { $trip } a commencé.

overview-brief-trip-to = Votre voyage à { $place }

overview-brief-next-trip = Votre prochain voyage

overview-brief-when-at = à { $time }

overview-brief-when-today = aujourd'hui

overview-brief-when-tomorrow = demain

overview-brief-when-tomorrow-at = demain à { $time }

overview-brief-when-on = le { $date }

overview-brief-when-on-at = le { $date } à { $time }

overview-coming-up = À venir

overview-nothing-scheduled = Rien dans votre agenda pour les deux prochaines semaines.

overview-all-day = Toute la journée

overview-tomorrow = Demain

overview-back-soon = De retour de la mise en attente

overview-open-calendar = Ouvrir l'agenda

overview-waiting-for-replies = En attente de réponses

overview-waiting-meta =
    { $count ->
        [one] 1 message
       *[other] { $count } messages
    }

overview-waiting-meta-overdue =
    { $count ->
        [one] 1 message
       *[other] { $count } messages
    } · { $overdue } en retard

overview-to-sent = À { $to } · envoyé { $sent }

overview-overdue-tag = En retard

overview-remind = Rappel { $when }

overview-more =
    { $count ->
        [one] 1 de plus
       *[other] { $count } de plus
    }

overview-open-waiting = Ouvrir En attente de réponse

overview-inbox-activity = Activité de la boîte de réception

overview-last-two-weeks = 14 derniers jours

overview-this-week =
    { $count ->
        [one] message au cours des 7 derniers jours
       *[other] messages au cours des 7 derniers jours
    }

overview-vs-last-week = { $percent } % par rapport à la semaine dernière

overview-day-count =
    { $day } : { $count ->
        [one] 1 message
       *[other] { $count } messages
    }

overview-top-senders = Qui a le plus écrit

overview-no-mail-lately = Aucun nouveau message au cours des deux dernières semaines.
