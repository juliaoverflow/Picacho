# Picacho in French: a community translation of locales/en/filters.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

filters-text-to-look-for = Texte à rechercher

filters-header-name = Nom de l'en-tête

filters-address-reason-or-label = Adresse, motif ou étiquette

filters-out-of-office = Absence du bureau

filters-im-away-until-monday-and-will = Je suis absent jusqu'à lundi et répondrai à mon retour.

filters-2026-12-20-optional = 2026-12-20 (facultatif)

filters-2026-12-31-optional = 2026-12-31 (facultatif)

filters-type-what-the-filter-looks-for = Saisissez ce que le filtre recherche.

filters-choose-what-the-filter-does = Choisissez ce que fait le filtre.

filters-name-the-header-the-filter-looks = Indiquez l'en-tête que le filtre examine.

filters-enter-the-address-mail-is-sent = Saisissez l'adresse vers laquelle le courrier est redirigé.

filters-write-why-mail-is-refused = Écrivez pourquoi le courrier est refusé.

filters-name-the-label = Nommez l'étiquette.

filters-filters-saved-on-the-server = Filtres enregistrés sur le serveur

filters-from-the-server = Du serveur : { $t }

filters-server-administrator = Administrateur du serveur : { $t }

filters-this-server-also-offers-this-mailbox = Ce serveur propose aussi cette boîte aux lettres via JMAP ({ $host }), qui se synchronise plus vite et reçoit les changements en push.

filters-made-while-offline-will-reach-the =
    { $count ->
        [one] Une modification effectuée
       *[other] { $shown } modifications effectuées
    } hors connexion atteindra le serveur à la prochaine connexion.

filters-asking-the-server = Interrogation du serveur…

filters-asking-the-server-for-its-filters = Demande de ses filtres au serveur…

filters-this-server-doesnt-offer-filters-managesieve = Ce serveur ne propose pas de filtres (ManageSieve).

filters-try-again = Réessayer

filters-archive = Archives

filters-spam = Courrier indésirable

filters-trash = Corbeille

filters-keep-in-the-inbox = garder dans la boîte de réception

filters-move-to = déplacer vers { $folder }

filters-mark-as-read = marquer comme lu

filters-send-a-copy-to = envoyer une copie à { $to }

filters-send-on-to = rediriger vers { $to }

filters-label = étiqueter « { $l } »

filters-header = En-tête { $header }

filters-has-picacho-can-show = « { $other } » a { $n ->
        [one] { $n } filtre
       *[other] { $n } filtres
    } que Picacho peut afficher{ $left_out ->
        [0] {""}
       *[other] , et { $left_out } de plus qu'il ne peut pas afficher
    }.

filters-edit-them-here = Les modifier ici

filters-keep-running = Continuer d'exécuter « { $other } »

filters-another-apps-filters-are-on-picachos = Les filtres d'une autre app sont activés. Les filtres de Picacho peuvent les exécuter d'abord, de sorte que les deux s'appliquent.

filters-another-apps-filters-are-on-this = Les filtres d'une autre app (« { $other } ») sont activés. Ce serveur ne peut exécuter qu'un seul jeu de filtres : enregistrer ceux de Picacho désactive donc les autres.

filters-no-filters-yet-mail-arriving-on = Aucun filtre pour l'instant. Le courrier qui arrive sur le serveur est trié par eux, même quand Picacho est fermé.

filters-then-stop = Puis s'arrêter

filters-then-continue = Puis continuer

filters-remove-filter = @Supprimer le filtre

filters-filters = Filtres

filters-delete = Supprimer

filters-star = Suivre

filters-mark-read = Marquer comme lu

filters-label-2 = Étiqueter

filters-send-on = Rediriger

filters-refuse = Refuser

filters-move-to-folder = Déplacer vers un dossier

filters-new-filter-when = Nouveau filtre : quand

filters-make-a-folder-in-the-sidebar = Créez d'abord un dossier dans la barre latérale ; les filtres déplacent le courrier dans les dossiers propres au compte.

filters-add-filter = Ajouter le filtre

filters-vacation-reply = Réponse d'absence

filters-the-server-answers-mail-to-this = Le serveur répond au courrier de ce compte pendant votre absence, une fois par expéditeur.

filters-the-server-answers-mail-to-this-2 = Le serveur répond au courrier adressé à ce compte pendant votre absence, une fois par expéditeur sur la durée choisie ci-dessous.

filters-subject = Objet

filters-message = Message

filters-answer-each-sender-once-every = Répondre une fois à chaque expéditeur tous les

filters-day = Jour

filters-3-days = 3 jours

filters-week = Semaine

filters-2-weeks = 2 semaines

filters-only-between = Seulement entre le

filters-leave-empty-to-answer-from-now = Laissez vide pour répondre dès maintenant jusqu'à ce que vous le désactiviez.

filters-picachos-filters-are-on-for-this = Les filtres de Picacho sont activés pour ce compte.

filters-save-to-turn-these-filters-on = Enregistrez pour activer ces filtres.

filters-saving = Enregistrement…

filters-save-filters = Enregistrer les filtres

filters-act-star = suivre

filters-act-delete = supprimer

filters-act-refuse = refuser

filters-kept-as-they-are =
    { $n ->
        [one] { $n } filtre créé ailleurs contient plus que ce que les filtres de Picacho peuvent exprimer ; il est conservé tel quel.
       *[other] { $n } filtres créés ailleurs contiennent plus que ce que les filtres de Picacho peuvent exprimer ; ils sont conservés tels quels.
    }

filters-test =
    { $field } { $negate ->
        [yes]
            { $matching ->
                [contains] ne contient pas
                [is] n'est pas égal à
                [matches] ne correspond pas à
               *[pattern] ne correspond pas au motif
            }
       *[no]
            { $matching ->
                [contains] contient
                [is] est
                [matches] correspond à
               *[pattern] correspond au motif
            }
    } « { $text } »

filters-test-larger =
    { $negate ->
        [yes] pas plus grand que { $kb } Ko
       *[no] plus grand que { $kb } Ko
    }

filters-test-smaller =
    { $negate ->
        [yes] pas plus petit que { $kb } Ko
       *[no] plus petit que { $kb } Ko
    }

filters-test-attachment =
    { $negate ->
        [yes] n'a pas de pièces jointes
       *[no] a des pièces jointes
    }

filters-rule = { $tests } : { $what }

filters-and = et

filters-or = ou

filters-then = puis

filters-add-test = Ajouter un test

filters-add-action = Ajouter une action

filters-all-tests = Tous les tests correspondent

filters-any-test = Un test correspond

filters-remove-part = Supprimer « { $part } »

filters-one-folder-per-filter = Un filtre ne peut déplacer le courrier que vers un seul dossier

filters-two-folders = déplacer du courrier vers deux dossiers

filters-two-redirects = rediriger du courrier vers deux adresses

filters-these-tests-together = ces tests ensemble

filters-any-of-these-tests = l'un quelconque de ces tests

filters-write-filters-as = Écrire les filtres comme

filters-write-filters-as-caption = Les règles se créent ici. Un script est du Sieve écrit à la main, pour ce que les règles ne peuvent pas exprimer : variables, notifications, scores de spam et les autres extensions du serveur.

filters-mode-rules = Règles

filters-mode-script = Script

filters-script = Script

filters-script-caption = Sieve (RFC 5228). Picacho vérifie sa grammaire et les extensions qu'il exige ; le serveur vérifie le reste lors de la vérification ou de l'enregistrement.

filters-script-placeholder = require "fileinto";

filters-server-extensions = Extensions Sieve de ce serveur : { $list }

filters-server-didnt-list-extensions = Ce serveur n'a pas indiqué quelles extensions Sieve il possède.

filters-script-replaces-other = « { $other } » est activé. Enregistrer ce script le désactive, sauf si le script l'inclut.

filters-start-from = Partir de « { $other } »

filters-check-script = Vérifier le script

filters-checking-script = Vérification…

filters-script-checked = Le serveur n'a trouvé aucune erreur dans le script.

filters-script-checked-with-warnings = Le serveur n'a trouvé aucune erreur dans le script, avec des avertissements : { $warnings }

filters-script-checked-here = Picacho n'a trouvé aucune erreur dans le script. Ce serveur ne peut pas vérifier les scripts lui-même ; l'enregistrement montre ce qu'il en fait.

filters-script-saved-with-warnings = Le serveur a enregistré le script, avec des avertissements : { $warnings }

filters-script-cant-be-read-as-rules = Le script ne peut pas être lu comme des règles. Passer aux règles repart sans aucune.

filters-script-parts-would-be-lost =
    { $n ->
        [one] Une partie du script ne peut pas être affichée comme une règle et sera perdue.
       *[other] { $n } parties du script ne peuvent pas être affichées comme des règles et seront perdues.
    }

filters-keep-the-script = Garder le script

filters-switch-anyway = Passer quand même

filters-not-made-from-what-was-done-offline = Non effectué parmi ce qui avait été fait hors connexion :

filters-dismiss = Ignorer

filters-filters-will-be-saved-on-the-server = Les filtres seront enregistrés sur le serveur à la prochaine connexion

filters-switch-to-jmap = Passer à JMAP

filters-server-reply = Réponse d'absence définie sur le serveur

filters-server-reply-on = Activée.

filters-server-reply-between = Activée du { $from } au { $until }.

filters-server-reply-until = Activée jusqu'au { $until }.

filters-server-reply-subject = Objet : { $subject }

filters-server-reply-edit-here = Modifier ici

filters-server-reply-turn-off = Désactiver

filters-vacation-formatted = Version mise en forme

filters-vacation-formatted-caption = Envoyée à la place du texte par les applications de messagerie qui affichent la mise en forme. Modifiez le texte seul et elle est recréée à partir de lui ; videz-la pour n’envoyer que le texte.

filters-vacation-html-placeholder = <p>Je suis absent jusqu’à lundi.</p>

filters-add-to-calendar = Ajouter au calendrier

filters-act-calendar = ajouter les invitations au calendrier

filters-act-calendar-with = ajouter les invitations au calendrier ({ $options })

filters-act-calendar-updates-only = seulement les événements déjà présents

filters-act-calendar-public-events = aussi les événements sans invitation

filters-act-calendar-delete-cancelled = événements annulés supprimés

filters-calendar-updates-only = Mettre à jour seulement les événements déjà présents

filters-calendar-public-events = Aussi les événements sans invitation

filters-calendar-delete-cancelled = Supprimer les événements annulés

filters-calendar-caption = Seulement pour les expéditeurs de confiance : le serveur modifie votre calendrier sans demander.

filters-test-address-book = { $negate ->
        [yes] { $field } n’est pas dans le carnet d’adresses
       *[no] { $field } est dans le carnet d’adresses
    }

filters-test-list = { $negate ->
        [yes] { $field } n’est pas dans la liste « { $list } »
       *[no] { $field } est dans la liste « { $list } »
    }

filters-address-book-caption = Le carnet d’adresses que votre serveur de messagerie conserve pour ce compte. Il peut différer des contacts de Picacho.

filters-notify = Prévenir

filters-act-notify = prévenir { $to }

filters-act-notify-with = prévenir { $to } avec « { $text } »

filters-notify-subject = Objet (facultatif)

filters-notify-caption = Le serveur envoie à cette adresse un court e-mail pour chaque message. Sans objet propre, il porte celui du message.

filters-no-failure-notices = Sans avis d'échec

filters-no-failure-notices-caption = Si le courrier ne peut pas être remis à cette adresse, personne n'est prévenu.

filters-act-without-failure-notices = { $action }, sans avis d'échec

filters-snooze = Mettre en attente

filters-snooze-time = Heure, par exemple 08:00

filters-snooze-caption = Le courrier attend dans Snoozed jusqu’à cette heure, l’un des jours choisis, ou n’importe quel jour si aucun n’est choisi. Si un dossier est aussi choisi, il y revient.

filters-act-snooze = mettre en attente jusqu’à { $time }

filters-act-snooze-days = mettre en attente jusqu’à { $time } ({ $days })
