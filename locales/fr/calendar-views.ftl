# Picacho in French: a community translation of locales/en/calendar-views.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

calendar-views-last = Dernier

calendar-views-mon = Lun

calendar-views-tue = Mar

calendar-views-wed = Mer

calendar-views-thu = Jeu

calendar-views-fri = Ven

calendar-views-sat = Sam

calendar-views-sun = Dim

calendar-views-day = Jour

calendar-views-weekday = Jour de semaine

calendar-views-weekend-day = Jour de week-end

calendar-views-15-or-1-for-last-day = 15 (ou -1 pour le dernier jour)

calendar-views-say-how-many-times-it-repeats = Indiquez combien de fois il se répète

calendar-views-type-the-last-date-as-2027 = Saisissez la dernière date sous la forme 2027-06-30

calendar-views-type-day-numbers-from-1-to = Saisissez des numéros de jour de 1 à 31 (ou -1 pour le dernier jour)

calendar-views-custom-repeat = Répétition personnalisée…

calendar-views-daily = Tous les jours

calendar-views-weekly = Toutes les semaines

calendar-views-monthly = Tous les mois

calendar-views-yearly = Tous les ans

calendar-views-on-day-of-month = Un jour du mois

calendar-views-on-the-nth-weekday = Le n-ième jour de la semaine

calendar-views-never = Jamais

calendar-views-after-a-number-of-times = Après un certain nombre de fois

calendar-views-on-a-date = À une date

calendar-views-repeats = Répétition

calendar-views-every = Tous les

calendar-views-on = Le

calendar-views-in = En

calendar-views-day-s = Jour(s)

calendar-views-ends = Fin

calendar-views-use-this-repeat = Utiliser cette répétition

calendar-views-cancel = Annuler

calendar-views-agenda = Agenda

calendar-views-week = Semaine

calendar-views-month = Mois

calendar-views-multi-week = 4 semaines

calendar-views-year = Année

calendar-views-by-calendar = Par calendrier

calendar-views-today = Aujourd'hui

calendar-views-more = { $more } de plus

calendar-views-all-day = Toute la journée

calendar-views-calendar = Agenda

calendar-views-contacts = Contacts

calendar-views-tasks = Tâches

calendar-views-back-to-mail = @Retour au courrier

calendar-views-jan = janv.

calendar-views-feb = févr.

calendar-views-mar = mars

calendar-views-apr = avr.

calendar-views-may = mai

calendar-views-jun = juin

calendar-views-jul = juil.

calendar-views-aug = août

calendar-views-sep = sept.

calendar-views-oct = oct.

calendar-views-nov = nov.

calendar-views-dec = déc.

calendar-views-first = 1er

calendar-views-second = 2e

calendar-views-third = 3e

calendar-views-fourth = 4e

calendar-views-day-with-events =
    { $count ->
        [one] { $day }, 1 événement
       *[other] { $day }, { $count } événements
    }

## La barre d'outils et l'agenda.

calendar-views-previous = Précédent

calendar-views-next = Suivant

calendar-views-tomorrow = Demain

calendar-views-calendar-settings = Réglages de l'agenda

calendar-views-done = Terminé

calendar-views-connect-a-calendar = Connecter un agenda

calendar-views-calendars-shown = Agendas affichés

calendar-views-print = Imprimer

## Événements déplacés vers une autre heure ou un autre jour.

calendar-views-event-moved = Événement déplacé

calendar-views-event-moved-and-told =
    { $n ->
        [one] Événement déplacé, et 1 invité a été prévenu
       *[other] Événement déplacé, et { $n } invités ont été prévenus
    }

calendar-views-focus-on = Concentration : { $title }
calendar-views-focus-from-email = Temps de concentration pour un e-mail de { $from }, { $when }.
calendar-views-focus-for-task = Temps de concentration pour la tâche « { $task } ».
calendar-views-focus-too-far = Le temps de concentration ne peut être réservé que dans les cinq prochaines années.
calendar-views-focus-added = { $count ->
        [one] Temps de concentration réservé, { $when }
       *[other] { $count } blocs de concentration réservés, à partir de { $when }
    }
calendar-views-focus-gone = Cet e-mail ou cette tâche n’est plus là.
calendar-views-no-free-time = Aucun créneau libre dans vos heures de travail pendant les deux prochaines semaines.
calendar-views-no-calendar-for-focus = Connectez un calendrier où vous pouvez ajouter des événements pour réserver du temps.
calendar-views-task-gone = Cette tâche est terminée ou n’existe plus.
calendar-views-open-task = Ouvrir la tâche
calendar-views-block-time = Réserver du temps pour ceci
calendar-views-block-time-for = Réserver du temps pour { $title }
calendar-views-blocked = Réservé : { $when }
calendar-views-plan = Planifier
calendar-views-plan-tip = E-mails et tâches pour lesquels réserver du temps
calendar-views-to-schedule = À planifier
calendar-views-plan-mail = Suivis et non lus
calendar-views-plan-hint = Faites glisser un e-mail ou une tâche sur le calendrier pour y réserver du temps de concentration.
calendar-views-plan-hint-touch = Touchez le calendrier à côté d’un e-mail ou d’une tâche pour y réserver du temps de concentration.
calendar-views-plan-empty = Rien à planifier : suivez un e-mail ou ajoutez une tâche.
calendar-views-refresh-planner = Actualiser
calendar-views-hide-planner = Masquer le planificateur
calendar-views-time-zones = Fuseaux horaires
calendar-views-second-zone = Second fuseau horaire
calendar-views-second-zone-hint = Une ville ou un fuseau, comme Tokyo ou Europe/Berlin
calendar-views-second-zone-unknown = Ce fuseau horaire est inconnu. Saisissez une ville comme Tokyo ou un fuseau comme Asia/Tokyo.
calendar-views-second-zone-shown = { $zone } est affiché à côté de vos heures.
calendar-views-show-zone = Afficher
calendar-views-remove-zone = Retirer
calendar-views-zone-changes = Le décalage horaire change le { $day } ; les heures affichées sont celles du { $shown }.

calendar-views-travel = { $minutes } min de trajet

calendar-views-calendar-system = Calendrier

calendar-views-calendar-name = { $calendar ->
    [gregorian] Grégorien
    [chinese] Chinois
    [dangi] Coréen
    [hebrew] Hébraïque
    [islamic-civil] Islamique
    [islamic-umalqura] Islamique (Oumm al-Qura)
    [persian] Persan
    [ethiopic] Éthiopien
    [coptic] Copte
    [indian] Indien
    [julian] Julien
   *[other] { $calendar }
}

calendar-views-month-numbers-hint = 5, ou 5L pour un mois intercalaire

calendar-views-type-month-numbers = Saisissez des numéros de mois, comme 5 ou 5L

calendar-views-when-the-date-doesnt-exist = Quand la date n'existe pas

calendar-views-skip-it = Ignorer

calendar-views-day-before = Jour précédent

calendar-views-day-after = Jour suivant
