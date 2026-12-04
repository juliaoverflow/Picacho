# Picacho in French: a community translation of locales/en/forwarding.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

forwarding-description = Description

forwarding-display-name = Nom affiché

forwarding-the-name-recipients-see-like-jane = Le nom que voient les destinataires, comme Jeanne Dupont

forwarding-unknown-contact = Contact inconnu

forwarding-last-written = Dernier message écrit le { $date }

forwarding-received = Reçus

forwarding-sent = Envoyés

forwarding-d-total = { $what } { $recent } ({ $contact_recent_days } j) · { $total }{ $partial ->
        [yes] +
       *[no] {""}
    } au total

forwarding-cancel = Annuler

forwarding-forwarding = Transfert

forwarding-add-service = Ajouter un service

forwarding-add-a-service = Ajouter un service

forwarding-api-key = Clé d'API

forwarding-proton-account = Compte Proton

forwarding-proton-pass-extra-password = Mot de passe supplémentaire de Proton Pass

forwarding-proton-password = Mot de passe Proton

forwarding-sign-in-to-proton-pass-to-manage = Proton a mis fin à la session Proton Pass. Reconnectez-vous à Proton Pass pour gérer ces alias.

forwarding-proton-ended-the-pass-session-sign-in = Proton conserve ces alias dans Proton Pass, qui se connecte de lui-même. Connectez-vous avec le mot de passe Proton du compte.

forwarding-sign-in = Se connecter…

forwarding-sign-in-to-proton-pass-again = Se reconnecter à Proton Pass…

forwarding-signed-in-to-proton-pass = Connecté à Proton Pass

forwarding-proton-pass-signs-in-on-its-own = Proton Pass, où Proton conserve ces alias, se connecte de lui-même : Proton ne donne aucun accès à la connexion de la messagerie. Seule la session Pass est conservée, dans le trousseau du système ; le mot de passe ne l'est pas.

forwarding-only-if-you-protect-proton-pass = Seulement si vous protégez Proton Pass par un mot de passe supplémentaire. Il est conservé dans le trousseau du système, comme les clés d'API.

forwarding-no-proton-account = Aucun compte Proton d'ici n'est connecté directement, ou les alias de chacun sont déjà listés. Ajoutez d'abord un compte Proton (pas via Proton Mail Bridge).

forwarding-open = Ouvrir

forwarding-server = Serveur

forwarding-only-for-a-self-hosted-server = Uniquement pour un serveur auto-hébergé. Vide : utilise { $default_server }.

forwarding-connecting = Connexion…

forwarding-loading-proton-addresses = Chargement de vos adresses et alias Proton…

forwarding-connect = Se connecter

forwarding-alias =
    { $count ->
        [one] { $count } alias
       *[other] { $count } alias
    }

forwarding-to = vers { $email }

forwarding-to-any-mailbox = vers n'importe quelle boîte aux lettres

forwarding-more = Plus

forwarding-remove-its-aliases-keep-working-picacho = Retirer { $label } ? Ses alias continuent de fonctionner ; Picacho cesse de les gérer.

forwarding-remove = Retirer

forwarding-a-removed-mailbox = une boîte aux lettres retirée

forwarding-any-mailbox = N'importe quelle boîte aux lettres

forwarding-where-the-aliases-mail-arrives-any = Où arrive le courrier des alias. « N'importe quelle boîte » cherche dans tous les comptes.

forwarding-send-as-an-alias-by-choosing = Envoyez sous un alias en le choisissant dans De. Le message part de { $mailbox }, qui doit être une boîte aux lettres vérifiée chez { $label }.

forwarding-only-relays-replies-to-mail-it = { $label } ne relaie que les réponses aux messages qu'il a transférés ; les nouveaux messages ne peuvent pas être envoyés sous un alias.

forwarding-forwards-to = Transfère vers

forwarding-new-alias = Nouvel alias

forwarding-no-mailbox-here-receives-its-aliases = Aucune boîte aux lettres d'ici ne reçoit encore ses alias ; choisissez-en une dans Transfère vers.

forwarding-cant-write-as-new-mail-and = { $aliases } ne peut pas écrire sous { $count ->
        [one] sa propre adresse
       *[other] leurs propres adresses
    } : les nouveaux messages et les réponses partent sous un alias, et l'alias utilisé s'affiche partout où son adresse figurait, dans le courrier reçu et envoyé.

forwarding-send-only-as-aliases = Envoyer uniquement sous des alias

forwarding-no-aliases-yet = Aucun alias pour l'instant.

forwarding-no-alias-matches = Aucun alias ne correspond.

forwarding-of-aliases =
    { $count ->
        [one] { $first }–{ $end } sur { $count } alias
       *[other] { $first }–{ $end } sur { $count } alias
    }

forwarding-first = « Première

forwarding-previous = ‹ Précédente

forwarding-page-of = Page { $page } sur { $pages } · { $label }

forwarding-next = Suivante ›

forwarding-last = Dernière »

forwarding-a-prefix = un préfixe { $to_lowercase }

forwarding-a-random-prefix = un préfixe aléatoire

forwarding-creates = Crée { $prefix }{ $suffix }

forwarding-creates-with = Crée { $random } avec { $suffix }

forwarding-creates-with-this-domain-only-takes = Crée { $random } avec { $suffix }. Ce domaine n'accepte que des alias aléatoires.

forwarding-loading-domains = Chargement des domaines…

forwarding-default-domain = Domaine par défaut

forwarding-wont-make-more-aliases-on-this = { $label } ne créera pas d'autres alias avec cette offre.

forwarding-couldnt-list-domains-new-aliases-use = Impossible de lister les domaines : { $e }. Les nouveaux alias utilisent le domaine par défaut.

forwarding-try-again = Réessayer

forwarding-new-alias-2 = Nouvel alias

forwarding-forwards-to-2 = Transfère vers { $email }

forwarding-random-prefix = Préfixe aléatoire

forwarding-creating = Création…

forwarding-create = Créer

forwarding-forward-mail-sent-to-this-alias = Transférer le courrier envoyé à cet alias

forwarding-off = Désactivé

forwarding-own-account = Compte propre

forwarding-save = Enregistrer

forwarding-delete-mail-sent-to-it-will = Supprimer { $email } ? Le courrier qui lui est envoyé sera refusé.

forwarding-delete = Supprimer

forwarding-reverse-aliases = Alias inversés

forwarding-refresh = Actualiser

forwarding-writing-to-one-of-these-from = Écrire à l'une de ces adresses depuis votre boîte aux lettres envoie le message sous l'alias. Elles sont en partie masquées ici ; copiez-en une pour l'utiliser.

forwarding-loading = Chargement…

forwarding-adding = Ajout…

forwarding-add = Ajouter

forwarding-delete-the-contact-its-reverse-alias = Supprimer le contact { $title } ? Son alias inversé cesse de fonctionner.

forwarding-none-yet-simplelogin-makes-one-for = Aucun pour l'instant. { $label } en crée un pour chaque personne qui écrit à cet alias, ou à qui vous écrivez depuis celui-ci ; ajoutez-en un ci-dessus pour écrire à quelqu'un de nouveau.

forwarding-no-contact-matches = Aucun contact ne correspond.

forwarding-of-contacts =
    { $total_shown ->
        [one] { $first }–{ $end } sur { $total_shown } contact
       *[other] { $first }–{ $end } sur { $total_shown } contacts
    }

forwarding-blocked = Bloqué

forwarding-copy-reverse-alias = Copier l'alias inversé

forwarding-copy-reverse-alias-2 = Copier l'alias inversé

forwarding-unblock-contact = Débloquer le contact

forwarding-block-contact = Bloquer le contact

forwarding-delete-contact = Supprimer le contact…

forwarding-contact-deleted = Contact supprimé

forwarding-enter-the-address-you-want-to = Saisissez l'adresse à laquelle vous voulez écrire.

forwarding-reverse-alias-for-ready-copied = Alias inversé de { $contact } prêt · copié

forwarding-default-recipient = Destinataire par défaut

forwarding-an-alias-needs-at-least-one = Un alias a besoin d'au moins une boîte aux lettres.

forwarding-refresh-aliases = Actualiser les alias

forwarding-remove-service = Retirer le service…

forwarding-copy-address = Copier l'adresse

forwarding-add-description = Ajouter une description…

forwarding-edit-description = Modifier la description…

forwarding-set-display-name = Définir le nom affiché…

forwarding-edit-display-name = Modifier le nom affiché…

forwarding-unpin = Désépingler

forwarding-pin = Épingler

forwarding-encrypt-with-pgp = Chiffrer avec PGP

forwarding-hide-reverse-aliases = Masquer les alias inversés

forwarding-show-reverse-aliases = Afficher les alias inversés

forwarding-show-in-its-mailbox = Afficher dans sa boîte aux lettres

forwarding-show-as-its-own-account = Afficher comme compte distinct

forwarding-delete-alias = Supprimer l'alias…

forwarding-delete-address = Supprimer l'adresse…

forwarding-the-mailbox-you-write-from = la boîte aux lettres depuis laquelle vous écrivez
