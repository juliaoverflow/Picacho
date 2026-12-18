# Picacho in French: a community translation of locales/en/meetings.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

meetings-answer-yes = oui
meetings-answer-maybe = peut-être
meetings-answer-no = non
meetings-poll-subject = Choisissez un horaire : { $title }
meetings-poll-intro = { $name } cherche un horaire pour { $title }.
meetings-poll-where = Où : { $place }
meetings-poll-times = Lesquels de ces horaires vous conviennent ? ({ $zone })
meetings-poll-how = Répondez oui, peut-être ou non après chaque numéro, ou utilisez les liens.
meetings-poll-only-this = Seul celui-ci me convient
meetings-poll-answer = Répondre pour chaque horaire
meetings-poll-form-intro = Remplacez chaque réponse par oui, peut-être ou non, puis envoyez.
meetings-polls = Sondages de réunion
meetings-polls-about = Trouver un horaire avec des personnes hors de votre agenda
meetings-polls-about-caption = Proposez quelques horaires par e-mail. Les personnes répondent par retour de mail, et l’invitation part une fois les réponses reçues.
meetings-poll-new = Nouveau sondage
meetings-poll-check = Voir les réponses
meetings-poll-checking = Vérification…
meetings-poll-title = Titre
meetings-poll-title-hint = Réunion de planification
meetings-poll-people = Demander à
meetings-poll-people-hint = ana@example.com, bo@example.com
meetings-poll-place = Où
meetings-poll-place-hint = Une salle ou un lien de visio
meetings-poll-from = Envoyer depuis
meetings-poll-length = Durée
meetings-minutes = { $minutes } min
meetings-days =
    { $days ->
        [one] { $days } jour
       *[other] { $days } jours
    }
meetings-poll-times-label = Horaires à proposer
meetings-poll-times-caption = Créneaux libres pendant vos heures de travail. Choisissez-en de 2 à { $most }.
meetings-poll-looking = Recherche de créneaux libres…
meetings-poll-no-free-times = Aucun créneau libre dans les deux prochaines semaines.
meetings-poll-look-again = Chercher à nouveau
meetings-poll-open-for = Ouvert pendant
meetings-poll-auto = Envoyer l’invitation automatiquement
meetings-poll-auto-caption = Quand tout le monde a répondu, ou à la clôture du sondage, le meilleur horaire part en invitation.
meetings-poll-send = Envoyer le sondage
meetings-poll-sent =
    { $count ->
        [one] Sondage envoyé à { $count } personne.
       *[other] Sondage envoyé à { $count } personnes.
    }
meetings-poll-state-open = { $answered } sur { $asked } ont répondu · clôture { $closes }
meetings-poll-state-ready = Les réponses sont là. Choisissez un horaire.
meetings-poll-state-sending = Envoi de l’invitation…
meetings-poll-state-scheduled = Invitation envoyée pour { $time }
meetings-poll-state-no-time = Aucun horaire ne convient à tous. Choisissez-en un quand même, ou arrêtez le sondage.
meetings-poll-state-cancelled = Arrêté
meetings-poll-tally = { $yes } oui, { $maybe } peut-être, { $no } non
meetings-poll-pick-hint = Choisissez un horaire pour envoyer son invitation maintenant.
meetings-poll-pick = Envoyer l’invitation
meetings-poll-pick-title = Envoyer l’invitation ?
meetings-poll-pick-body =
    { $count ->
        [one] { $title } le { $time } part à la personne sollicitée.
       *[other] { $title } le { $time } part aux { $count } personnes sollicitées.
    }
meetings-poll-stop = Arrêter
meetings-poll-stop-title = Arrêter ce sondage ?
meetings-poll-stop-body = Les réponses à { $title } ne seront plus lues. Personne n’est prévenu.
meetings-poll-forget = Retirer
meetings-poll-sent-invitation = Invitation envoyée.
meetings-poll-scheduled = Invitation envoyée pour { $title }.
meetings-poll-ready = Les réponses pour { $title } sont là. Choisissez un horaire.
meetings-poll-no-time = Aucun horaire ne convient à tous pour { $title }.
meetings-poll-not-sent = Impossible d’envoyer l’invitation pour { $title } : { $why }
meetings-poll-gone = Ce sondage n’existe plus.
meetings-poll-no-account = Le compte d’envoi de ce sondage n’existe plus.
meetings-poll-needs-title = Donnez un titre au sondage.
meetings-poll-bad-address = { $address } n’est pas une adresse e-mail.
meetings-poll-needs-people = Ajoutez quelqu’un à qui demander.
meetings-poll-too-many-people = Un sondage peut interroger { $most } personnes au plus.
meetings-poll-needs-times = Choisissez au moins deux horaires.
meetings-poll-too-many-times = Un sondage peut proposer { $most } horaires au plus.
meetings-poll-already-sent = L’invitation de ce sondage a déjà été envoyée.
meetings-poll-being-sent = L’invitation de ce sondage est en cours d’envoi.
meetings-booking-links = Liens de réservation
meetings-booking-add = Ajouter des pages de réservation depuis
meetings-booking-add-caption = Des pages où l’on réserve un créneau avec vous. Partagez-les depuis Insérer des disponibilités dans l’éditeur.
meetings-booking-kept = Votre propre lien
meetings-booking-calcom-about = Créez une clé d’API dans Cal.com sous Settings → Developer → API keys.
meetings-booking-nextcloud-about = Rendez-vous de l’application Agenda de Nextcloud. Créez un mot de passe d’application sous Paramètres → Sécurité.
meetings-booking-proton-about = Pages de réservation de Proton Calendar, via votre compte Proton.
meetings-booking-kept-about = Les agendas CalDAV et Pinal n’ont pas de pages de réservation. Gardez ici une page créée ailleurs pour la partager.
meetings-booking-api-key = Clé d’API
meetings-booking-calcom-server = Serveur d’API (auto-hébergé uniquement)
meetings-booking-app-password = Mot de passe d’application
meetings-booking-proton-account = Compte Proton
meetings-booking-connect = Ajouter
meetings-booking-count =
    { $count ->
        [one] { $count } page
       *[other] { $count } pages
    }
meetings-booking-new = Nouvelle page
meetings-booking-remove = Retirer
meetings-booking-remove-title = Retirer ce service ?
meetings-booking-remove-body = { $service } et ses pages restent tels quels. Picacho oublie ses identifiants.
meetings-booking-title = Titre
meetings-booking-title-hint = Premier échange
meetings-booking-address = Adresse
meetings-booking-make = Ajouter la page
meetings-booking-hidden = masquée
meetings-booking-no-link = Pas de lien ici
meetings-booking-copy = Copier le lien
meetings-booking-open = Ouvrir
meetings-booking-hide = Masquer
meetings-booking-show = Afficher
meetings-booking-delete-title = Supprimer cette page ?
meetings-booking-delete-body = { $title } est supprimée sur son service. Les créneaux déjà réservés restent.
meetings-booking-insert = Insérer { $title }
meetings-booking-untitled = Page de réservation
meetings-booking-bad-link = Saisissez l’adresse de la page, commençant par https://.
meetings-booking-service-gone = Ce service n’est plus configuré.
meetings-booking-sign-in-again = Sa clé ou son mot de passe n’est pas dans le trousseau. Retirez-le et ajoutez-le à nouveau.
meetings-booking-too-many-services = Vous pouvez ajouter { $most } services au plus.
meetings-booking-too-many-links = Vous pouvez garder { $most } liens au plus.
meetings-booking-needs-proton = Choisissez un compte Proton connecté ici.
meetings-booking-needs-title = Donnez un titre à la page.
meetings-booking-cant-hide = Ce service ne peut pas masquer une page.
sync-booking-bad-server = Saisissez l’adresse du serveur, comme https://cloud.example.com.
sync-booking-https-only = Le serveur doit utiliser HTTPS.
sync-booking-unreachable = Impossible de joindre { $service }.
sync-booking-refused-sign-in = { $service } n’a pas accepté la clé ou le mot de passe.
sync-booking-answered = { $service } a répondu { $status }{ $detail }.
sync-booking-unreadable = { $service } a envoyé une réponse que Picacho ne sait pas lire.
sync-booking-needs-key = Saisissez une clé d’API.
sync-booking-needs-password = Saisissez le nom d’utilisateur et le mot de passe d’application.
sync-booking-bad-page = Ce n’est pas une page de ce service.
sync-proton-booking-no-calendar = Créez d’abord un agenda à vous dans Proton Calendar.
meetings-booking-no-hours = Vos heures de travail ne laissent aucun créneau pour cette page.

meetings-booking-edit = Modifier

meetings-booking-notes = Notes

meetings-booking-notes-hint = L’objet de la réunion

meetings-booking-place = Lieu

meetings-booking-place-hint = Où vous vous retrouvez

meetings-booking-calendar = Les réservations vont dans

meetings-booking-calendar-caption = L’agenda où sont ajoutées les nouvelles réservations.

meetings-booking-save = Enregistrer la page

meetings-booking-changed = Page modifiée.

meetings-booking-with-meet = Proton Meet

meetings-booking-notice = Réserver au moins

meetings-booking-notice-caption = Combien de temps avant un créneau on peut le réserver.

meetings-booking-notice-none = À tout moment

meetings-booking-notice-two-hours = 2 heures à l'avance

meetings-booking-notice-next-day = À partir du lendemain

meetings-booking-notice-two-days = 2 jours à l'avance

meetings-booking-busy-from = Occupé d'après

meetings-booking-busy-from-caption = Les événements de ces agendas empêchent de réserver. L'agenda de la page compte toujours.

meetings-booking-reading-calendars = Lecture de vos agendas…

meetings-booking-meet = Ajouter un lien Proton Meet

meetings-booking-meet-caption = Proton crée une réunion vidéo pour chaque réservation.

meetings-booking-cant-change = Les pages de ce service ne peuvent pas être modifiées ici.

meetings-booking-page-gone = Cette page n'existe plus. Relisez les pages.

sync-proton-booking-bad-notice = Choisissez combien de temps à l'avance on peut réserver.

sync-proton-booking-not-your-calendar = Choisissez des agendas de ce compte Proton.

sync-proton-booking-too-many-calendars = Choisissez { $most } agendas au maximum.

sync-proton-booking-page-gone = Proton n'a plus cette page. Relisez les pages.

sync-proton-booking-cant-open = Le lien de cette page ne peut pas être ouvert ici, donc la page ne peut pas être modifiée ici.

meetings-no-poll-in-message = Ce message ne contient aucun sondage.

meetings-poll-was-cancelled = Ce sondage a été annulé.

meetings-poll-is-closed = Le vote de ce sondage est terminé.

meetings-vote-first = Choisissez d'abord oui, peut-être ou non pour un horaire.

meetings-poll-other-mode = Ce sondage demande un type de vote que Picacho ne peut pas envoyer.
