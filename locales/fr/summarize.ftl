# Picacho in French: a community translation of locales/en/summarize.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

## Le lecteur

summarize-summarize = Résumer

summarize-catch-me-up = Mettez-moi à jour

summarize-offer = Obtenez un court résumé, rédigé sur cet appareil.

summarize-working-message = Résumé de ce message en cours…

summarize-working-thread = Résumé de cette conversation en cours…

summarize-stop = Arrêter

summarize-label-message = Résumé

summarize-label-thread = Résumé de la conversation

summarize-written-by = Rédigé sur cet appareil par { $service }. Les résumés peuvent omettre ou mal interpréter des éléments, et répéter ce qu'affirme un expéditeur : vérifiez ce qui compte dans le courrier lui-même.

summarize-hide = Masquer

summarize-short-message = Ce message est assez court pour être lu tel quel.

summarize-short-thread = Cette conversation est assez courte pour être lue telle quelle.

summarize-needs-download = Les résumés en { $language } nécessitent { $model } ({ $size }), téléchargé une fois et exécuté sur cet appareil.

summarize-download = Télécharger

summarize-downloading = Téléchargement de { $model }… { $percent } %

summarize-couldnt = Impossible de résumer : { $error }

summarize-try-again = Réessayer

summarize-unavailable = Rien sur cet appareil ne rédige de résumés en { $language }.

## Réglages → IA locale → Résumés

summarize-summaries = Résumés

summarize-summarize-mail = Résumer le courrier

summarize-summarize-mail-caption = De courts résumés d'un message, d'une conversation ou du courrier du jour, dans votre langue, rédigés sur cet appareil. Le courrier ne le quitte jamais.

summarize-who = Qui résume

summarize-checking = Vérification…

summarize-ready = { $service } rédige vos résumés, en { $language }.

summarize-plan-download = Téléchargez { $model } pour résumer le courrier en { $language }.

summarize-order = Essayés dans cet ordre : { $services }.

summarize-local-downloaded = Téléchargé · { $size }

summarize-local-not-downloaded = Non téléchargé · téléchargement de { $size }

summarize-local-downloading = Téléchargement… { $percent } % de { $size }

summarize-delete = Supprimer

summarize-local-first = Utiliser { $model } en premier

summarize-local-first-caption = Le solliciter avant le modèle du système, lorsqu'il y en a un, une fois téléchargé.

summarize-arrivals = Résumer le nouveau courrier à son arrivée

summarize-arrivals-caption = Les nouvelles conversations, et les conversations avec un nouveau message, sont résumées en arrière-plan ; leurs résumés s'affichent donc dès que vous les ouvrez. Uniquement avec un modèle déjà présent sur cet appareil.

summarize-digest = Synthèse quotidienne

summarize-digest-where = Le Résumé de chaque boîte de réception a une synthèse quotidienne : un résumé du courrier du jour, rédigé aux heures que vous y définissez et conservé une semaine. Le Résumé de Tous les comptes en a une pour chaque boîte de réception.

summarize-digest-yesterday = Le courrier d'hier

summarize-digest-today = Le courrier d'aujourd'hui jusqu'ici

summarize-digest-add = Ajouter une heure

summarize-digest-remove = Retirer

summarize-digest-no-schedule = Aucune heure définie : aucune synthèse n'est rédigée pour cette boîte de réception.

summarize-digest-schedule = Quand elle est rédigée

summarize-digest-every-inbox = (chaque boîte de réception)

summarize-digest-not-set-up = Un résumé du courrier du jour : ce qui a besoin de vous, une ligne par conversation dans Principal (VIP en premier), achats, factures et voyages, et le nombre de lettres d'information et de promotions reçues. Le courrier en attente dans le filtre des nouveaux expéditeurs est exclu.

summarize-digest-set-up = Configurer

summarize-digest-first = La première synthèse est rédigée à la prochaine heure définie.

summarize-digest-next = Prochaine : { $when }

summarize-digest-next-today = Aujourd'hui, { $time }

summarize-digest-next-tomorrow = Demain, { $time }

summarize-digest-next-on = { $day }, { $time }

summarize-digest-named-today = Aujourd'hui

summarize-digest-named-yesterday = Hier

summarize-digest-up-to = Jusqu'à { $time }

summarize-digest-so-far = Jusqu'ici

summarize-digest-whole-day = Journée entière

summarize-digest-older = Synthèse précédente

summarize-digest-newer = Synthèse suivante

summarize-digest-customize = Personnaliser

summarize-digest-includes = Ce qu'elle inclut

summarize-digest-include-counts = Combien d'autre courrier est arrivé

summarize-digest-length = Conversations dans Principal

summarize-digest-notify-title = Notifications

summarize-digest-notify = Me prévenir quand elle est rédigée

summarize-digest-stat-needs-you =
    { $count ->
        [one] 1 a besoin de vous
       *[other] { $count } ont besoin de vous
    }

summarize-digest-stat-primary =
    { $count ->
        [one] 1 conversation
       *[other] { $count } conversations
    }

summarize-digest-stat-other =
    { $count ->
        [one] 1 autre message
       *[other] { $count } autres messages
    }

summarize-digest-open-inbox = Ouvrir la boîte de réception

summarize-digest-view-more = Voir plus…

summarize-digest-length-brief = Brève

summarize-digest-length-standard = Standard

summarize-digest-length-full = Complète

summarize-digest-all-inboxes = Toutes les boîtes de réception

summarize-digest-removed-inbox = Une boîte de réception supprimée

## La synthèse quotidienne (src/manage/summarize/digest.rs, src/display/digest.rs)

summarize-digest-day-whole = { $date }

summarize-digest-day-so-far = { $date }, jusqu'ici

summarize-digest-needs-you = A besoin de vous

summarize-digest-primary = Principal

summarize-digest-transactions = Achats et livraisons

summarize-digest-finance = Banque et factures

summarize-digest-travel = Voyages

summarize-digest-other = Aussi

summarize-digest-more =
    { $count ->
        [one] Et 1 autre conversation.
       *[other] Et { $count } autres conversations.
    }

summarize-digest-vip = VIP

summarize-digest-needs-line = { $sender } demande : { $what }

summarize-digest-line-mail = { $sender } : { $subject }

summarize-digest-line-parcel = { $sender } : { $status } · { $parcel }

summarize-digest-line-receipt = { $merchant } : reçu de { $amount }

summarize-digest-line-refund = { $merchant } : remboursement de { $amount }

summarize-digest-overview-empty = Aucun nouveau message n'est arrivé dans votre boîte de réception.

summarize-digest-overview-template =
    { $conversations ->
        [one] 1 conversation
       *[other] { $conversations } conversations
    } dans Principal, { $needs ->
        [0] aucune ne vous attend
        [one] 1 vous attend
       *[other] { $needs } vous attendent
    }, et { $others ->
        [one] 1 autre message.
       *[other] { $others } autres messages.
    }

summarize-digest-no-inbox = Cette boîte de réception n'existe plus.

summarize-digest-busy = Cette synthèse est déjà en cours de rédaction.

summarize-digest-none = Aucune synthèse pour l'instant. Une est rédigée aux heures ci-dessus, ou maintenant avec Rédiger maintenant.

summarize-digest-none-unscheduled = Aucune synthèse pour l'instant. Ajoutez une heure ci-dessus pour en faire rédiger une chaque jour, ou rédigez-en une maintenant avec Rédiger maintenant.

summarize-digest-off = Activez les résumés dans Réglages → IA locale pour qu'une synthèse soit rédigée chaque jour.

summarize-digest-build-now = Rédiger maintenant

summarize-digest-rebuild = La rédiger de nouveau

summarize-digest-writing = Rédaction de la synthèse…

summarize-digest-partial = Certaines lignes sont des modèles : le temps a manqué pour toutes les rédiger. Rédigez-la de nouveau pour les terminer.

summarize-digest-memory-only = Cette synthèse contenait du courrier chiffré ; elle n'a donc été conservée que pendant l'exécution de Picacho. Rédigez-la de nouveau pour la voir.

summarize-digest-encrypted = Contient du courrier chiffré : conservée en mémoire uniquement, jamais sur le disque.

summarize-digest-written-by = Lignes et aperçu rédigés sur cet appareil par { $service }. Chaque ligne ouvre sa conversation. Les résumés peuvent omettre ou mal interpréter des éléments, et répéter ce qu'affirme un expéditeur.

summarize-digest-templates = Rédigée à partir de ce que Picacho a déjà trouvé dans votre courrier. Chaque ligne ouvre sa conversation.

summarize-digest-couldnt = Impossible de rédiger la synthèse : { $error }

summarize-deleted-model = { $model } supprimé

summarize-delete-sheet-note = Les résumés continuent avec le modèle du système lorsqu'il y en a un ; sinon, ils demandent de télécharger de nouveau celui-ci.
