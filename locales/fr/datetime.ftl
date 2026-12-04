# Picacho in French: a community translation of locales/en/datetime.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

datetime-type-a-time-tmrw-at-6 = Saisissez une heure : demain à 6 h, vendredi prochain à 9 h, dans 2 h…

datetime-the-first-time-of-a-repeating = { $when } · la première occurrence d'une heure récurrente ({ $repeat })

datetime-not-a-time-picacho-can-read = Picacho ne comprend pas cette heure. Essayez « demain à 6 h ».

datetime-choose-a-time-in-the-future = Choisissez une heure dans le futur.

datetime-that-time-doesnt-exist-here-the = Cette heure n'existe pas ici (changement d'heure). Choisissez-en une autre.

datetime-mo = Lu

datetime-tu = Ma

datetime-we = Me

datetime-th = Je

datetime-fr = Ve

datetime-sa = Sa

datetime-su = Di

datetime-cancel = Annuler

datetime-repeat =
    { $unit ->
        [minute]
            { $interval ->
                [1] toutes les minutes
               *[other] toutes les { $interval } minutes
            }
        [hour]
            { $interval ->
                [1] toutes les heures
               *[other] toutes les { $interval } heures
            }
        [day]
            { $interval ->
                [1] tous les jours
               *[other] tous les { $interval } jours
            }
        [week]
            { $interval ->
                [1] toutes les semaines
               *[other] toutes les { $interval } semaines
            }
        [month]
            { $interval ->
                [1] tous les mois
               *[other] tous les { $interval } mois
            }
       *[year]
            { $interval ->
                [1] tous les ans
               *[other] tous les { $interval } ans
            }
    }

datetime-repeat-on-days = { $repeat } le { $days }
