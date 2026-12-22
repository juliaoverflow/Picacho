# Picacho in French: a community translation of locales/en/tasks.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

manage-tasks-no-subject = (Sans objet)

manage-tasks-from-email = De { $from }, { $when }

manage-tasks-microsoft-to-do = Microsoft To Do ({ $email })

manage-tasks-google-tasks = Google Tasks ({ $email })

manage-tasks-only-outlook-and-google = Seuls les comptes Outlook qui utilisent Microsoft Graph et les comptes Google ont un service de tâches à ajouter.

manage-tasks-this-account-keeps-only-tasks = Ce compte ne conserve que des tâches.

manage-tasks-not-a-task-list = Ce n'est pas l'une des listes de tâches de ce compte.

manage-tasks-the-service-didnt-say-which-task = Le service de tâches n'a pas indiqué quelle tâche il a créée.

manage-tasks-exchange-tasks = Tâches Exchange ({ $email })

manage-tasks-only-tasks-go-in-a-task-list = Seules des tâches vont dans une liste de tâches.

manage-tasks-give-the-list-a-name = Donnez un nom à la liste.

manage-tasks-that-list-name-cant-be-used = Le nom d'une liste tient sur une ligne de 255 caractères au plus.

manage-tasks-this-list-doesnt-repeat-tasks = Les tâches de cette liste ne peuvent pas se répéter.

manage-tasks-repeat-needs-due = Donnez une échéance à la tâche pour la répéter.

manage-tasks-this-account-cant-make-task-lists = Aucun de vos services de tâches ne permet à Picacho de créer des listes de tâches. Exchange, les serveurs JMAP qui conservent des tâches, Microsoft To Do et Google Tasks le permettent.

manage-tasks-this-list-cant-be-changed = Cette liste ne peut être ni renommée ni supprimée ici : c'est la liste propre au service, ou le service ne permet pas à Picacho de modifier ses listes.

manage-tasks-the-service-didnt-say-which-list = Le service de tâches n'a pas indiqué quelle liste il a créée.

## La vue Tâches.

tasks-today = Aujourd'hui

tasks-upcoming = À venir

tasks-overdue = En retard

tasks-all = Toutes

tasks-completed = Terminées

tasks-no-due-date = Sans échéance

tasks-priority = Priorité

tasks-priority-none = Aucune

tasks-priority-low = Basse

tasks-priority-medium = Moyenne

tasks-priority-high = Haute

tasks-add-a-task = Ajouter une tâche

tasks-due-placeholder = Échéance : 2026-11-24, 2026-11-24 17:00 ou « demain 17 h »

tasks-title = Tâche

tasks-due = Échéance

tasks-notes = Notes

tasks-tags = Étiquettes

tasks-lists = Listes

tasks-list = Liste

tasks-write-the-due-date = Écrivez l'échéance sous la forme 2026-11-24 ou 2026-11-24 17:00, ou avec des mots (« demain 17 h »).

tasks-deleted = Tâche supprimée

tasks-done = Tâche terminée

tasks-opened-again = « { $summary } » est de nouveau à faire

tasks-history-cleared = L'historique des tâches terminées est effacé

tasks-read =
    { $n ->
        [one] Une tâche à faire
       *[other] { $n } tâches à faire
    }

tasks-read-from =
    { $n ->
        [one] Une tâche à faire depuis { $email }
       *[other] { $n } tâches à faire depuis { $email }
    }

tasks-service-removed = Service de tâches retiré

tasks-set-up-a-task-list-first = Configurez d'abord un endroit où conserver les tâches : un serveur d'agenda dans Réglages → Agenda, ou Microsoft To Do, Google Tasks ou les tâches d'un compte Exchange dans Tâches.

tasks-added-to-tasks = « { $summary } » ajouté aux tâches

tasks-reading = Lecture…

tasks-read-now = Lire maintenant

tasks-new-task = Nouvelle tâche

tasks-new-subtask = Nouvelle sous-tâche de « { $parent } »

tasks-add = Ajouter

tasks-all-lists = Toutes les listes

tasks-unnamed-list = Tâches

tasks-make-default-list = Les nouvelles tâches vont dans cette liste

tasks-no-task-lists = Aucun endroit ne conserve encore de tâches. Connectez un serveur d'agenda qui conserve des tâches dans Réglages → Agenda, ou ajoutez ci-dessous Microsoft To Do, Google Tasks ou les tâches d'un compte Exchange.

tasks-nothing-today = Rien n'est à faire aujourd'hui.

tasks-nothing-upcoming = Rien n'est à venir.

tasks-nothing-overdue = Rien n'est en retard.

tasks-nothing-to-do = Rien à faire.

tasks-nothing-done = Aucune tâche n'a été terminée ici récemment.

tasks-mark-done = Marquer « { $summary } » comme terminée

tasks-open-email = Ouvrir l'e-mail

tasks-open-link = Ouvrir le lien

tasks-open-linked-email = Ouvrir l'e-mail dont cette tâche est issue

tasks-add-subtask = Sous-tâche

tasks-done-on-in = Terminée { $when } · { $list }

tasks-done-on = Terminée { $when }

tasks-reopen = À refaire

tasks-clear-history = Effacer l'historique des tâches terminées

tasks-task-services = Services de tâches

tasks-service-read = Les tâches à faire en sont lues. Dernière lecture : { $synced }.

tasks-google-tasks-caption = Google Tasks, avec la connexion de ce compte. Google demande l'accès à vos tâches une seule fois.

tasks-microsoft-to-do-caption = Microsoft To Do, avec la connexion de ce compte. Microsoft demande l'accès à vos tâches une seule fois.

tasks-add-google-tasks = Ajouter Google Tasks

tasks-add-microsoft-to-do = Ajouter Microsoft To Do

tasks-exchange-tasks-caption = Les tâches d'Exchange, avec la connexion de ce compte : son dossier Tâches et les dossiers de tâches qu'il contient, y compris les tâches récurrentes.

tasks-add-exchange-tasks = Ajouter les tâches Exchange

tasks-repeat = Répétition

tasks-repeat-never = Jamais

tasks-repeat-daily = Tous les jours

tasks-repeat-weekly = Toutes les semaines

tasks-repeat-monthly = Tous les mois

tasks-repeat-yearly = Tous les ans

tasks-repeats = Se répète

tasks-new-list = Nouvelle liste

tasks-rename-list = Renommer la liste

tasks-delete-list = Supprimer la liste

tasks-list-name = Nom de la liste

tasks-list-made = Liste « { $name } » créée

tasks-list-renamed = Liste renommée en « { $name } »

tasks-list-deleted = Liste supprimée

tasks-delete-list-title = Supprimer la liste

tasks-delete-list-body = « { $name } » et ses tâches seront supprimées sur le service où elle est conservée. Exchange les conserve dans Éléments supprimés.

## Tâches créées à partir d'un e-mail.

tasks-add-to-tasks = Ajouter aux tâches

tasks-add-to-tasks-button = @Ajouter aux tâches

tasks-add-selection-to-tasks = Ajouter la sélection aux tâches

tasks-extract-action-items = Extraire les actions à faire

tasks-added-action-items = { $count ->
    [one] Une action à faire ajoutée aux tâches
   *[other] { $count } actions à faire ajoutées aux tâches
}

tasks-added-action-items-but = { $count ->
    [one] Une action à faire ajoutée aux tâches ; le reste n'a pas pu l'être : { $error }
   *[other] { $count } actions à faire ajoutées aux tâches ; le reste n'a pas pu l'être : { $error }
}

tasks-action-items-already-tasks = Les actions à faire de cette conversation sont déjà dans les tâches

tasks-no-action-items-found = Aucune échéance ni action à faire trouvée dans cette conversation

tasks-action-items-encrypted = Aucune action à faire trouvée ; les messages chiffrés ont été laissés de côté, pour que leur contenu reste hors de vos tâches

tasks-action-items-removed = { $count ->
    [one] Tâche retirée
   *[other] { $count } tâches retirées
}

## Services de tâches.

sync-todo-steps-have-no-steps = Microsoft To Do ne conserve les étapes que sous les tâches, pas sous d'autres étapes.

## Tâches d'Exchange (EWS).

sync-ews-tasks-exchange-cant-repeat-so = Exchange ne peut pas répéter une tâche de cette façon. Il répète les tâches tous les jours, toutes les semaines certains jours choisis, tous les mois ou tous les ans un jour du mois ou un jour de la semaine (« le deuxième mardi »), jusqu'à une date ou un nombre de fois.

sync-ews-tasks-a-repeating-task-needs-a-due-date = Une tâche récurrente a besoin d'une échéance.

sync-ews-tasks-exchange-has-no-tasks-folder = Exchange n'a pas indiqué où cette boîte aux lettres conserve les tâches.

sync-ews-tasks-exchange-didnt-say-which-folder = Exchange n'a pas indiqué quel dossier il a créé.

tasks-status = Statut
tasks-status-not-started = Pas commencée
tasks-status-in-progress = En cours
tasks-status-waiting = En attente
tasks-status-failed = Échouée
tasks-estimate-minutes = ~{ $minutes } min
tasks-estimate-hours = ~{ $hours } h
tasks-estimate-hours-minutes = ~{ $hours } h { $minutes } min
tasks-estimate = Durée estimée
tasks-estimate-none = Aucune
tasks-layout = Afficher les tâches en
tasks-layout-list = Liste
tasks-layout-board = Tableau
tasks-board-group-by = Grouper par
tasks-board-by-status = Statut
tasks-board-no-priority = Sans priorité
tasks-board-drop-here = Déposez des tâches ici
tasks-board-nothing-here = Aucune tâche
tasks-board-show-all = Afficher les { $n }
tasks-board-column = { $column }, { $n ->
    [one] une tâche
   *[other] { $n } tâches
}
tasks-board-card-done = { $summary }, terminée
tasks-subtask-of = Sous-tâche de { $parent }
tasks-subtasks = { $n ->
    [one] Une sous-tâche
   *[other] { $n } sous-tâches
}
tasks-move-task = Déplacer « { $summary } »
tasks-moved = « { $summary } » déplacée dans { $column }
tasks-put-back = « { $summary } » est revenue à sa place
tasks-board-still-saving = Les dernières tâches déplacées sont encore en cours d’enregistrement. Déplacez celle-ci de nouveau dans un instant.

tasks-reading-action-items = Lecture de cette conversation à la recherche d'actions à faire…

manage-tasks-this-list-isnt-shared-from-here = Cette liste n'est pas partagée depuis ici.
