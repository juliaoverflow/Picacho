# Picacho in French: a community translation of locales/en/outgoing.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

outgoing-wrote = Le { $date }, { $name } a écrit :

outgoing-forwarded-message = ---------- Message transféré ----------

outgoing-forward-header =
    De : { $name } <{ $address }>
    Date : { $date }
    Objet : { $subject }
    À : { $to }

outgoing-forward-cc = Cc : { $cc }

outgoing-rule-attached = Le message d'origine est joint.

outgoing-invitation = Invitation : { $event }

outgoing-cancelled = Annulé : { $event }

outgoing-was-cancelled = { $event } a été annulé.

outgoing-invites-you = { $name } vous invite à { $event }.

outgoing-the-event-as-it-is-now = L'événement tel qu'il est maintenant.

outgoing-proposes = { $name } propose un autre horaire pour { $event } :

outgoing-read = Lu : { $subject }

outgoing-your-message-was-displayed = Votre message « { $subject } » a été affiché.

outgoing-your-message-to-was-displayed-on = Votre message à { $address } a été affiché le { $date }.

outgoing-receipt-subject = Objet : { $subject }

outgoing-this-only-says-the-message-was = Ceci indique seulement que le message a été affiché ; cela ne garantit pas qu'il a été lu ou compris.

outgoing-cloud-shared-as-links = Fichiers partagés sous forme de liens :

outgoing-redirect-attached = Le message redirigé est joint.

outgoing-available-times = Voici quelques créneaux qui me conviennent ({ $zone }) :

outgoing-task-answer = { $status ->
        [accepted] { $who } a accepté la tâche { $task }.
        [declined] { $who } a refusé la tâche { $task }.
        [tentative] { $who } prendra peut-être la tâche { $task }.
        [failed] { $who } n’a pas pu faire la tâche { $task }.
       *[other] { $who } a répondu au sujet de la tâche { $task }.
    }

outgoing-task-untitled = Tâche sans titre

outgoing-free-busy-subject = Disponibilités de { $who }

outgoing-free-busy-answer = Les moments où { $who } est occupé(e), comme demandé.

outgoing-poll-votes = Votes : { $poll }

outgoing-voted-in-poll = { $name } a voté dans le sondage { $poll }.

outgoing-poll-decided = Le sondage { $poll } est tranché : { $when }.
