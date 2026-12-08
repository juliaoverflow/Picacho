# Picacho in French: a community translation of locales/en/compose.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

compose-that-email-link-isnt-valid = Ce lien e-mail n'est pas valide.

compose-no-list-to-reply-to = Ce message ne provient pas d'une liste de diffusion qui accepte les réponses par e-mail.

compose-this-scheduled-message-is-being-sent = Ce message programmé est en cours d'envoi.

compose-new-message = Nouveau message

compose-connect-an-account-before-sending-your = Connectez un compte avant d'envoyer. Votre brouillon est enregistré.

compose-message-sent = Message envoyé

compose-message-sent-waiting = Message envoyé. Il est dans En attente de réponse jusqu'à ce que quelqu'un réponde.

compose-message-sent-2 = Message envoyé. { $notes }

compose-scheduled-to-send = Envoi programmé { $when }.

compose-handed-to-the-server-which-sends = Confié au serveur, qui l'envoie { $when }, même si Picacho est fermé.

compose-the-server-couldnt-take-it-picacho = Le serveur n'a pas pu le prendre en charge ({ $e }) ; Picacho l'envoie { $when }.

compose-its-account-was-removed = Son compte a été supprimé.

compose-scheduled-message-sent = Message programmé envoyé. { $notes }

compose-a-scheduled-message-wasnt-sent-its = Un message programmé n'a pas été envoyé : { $error } Il est dans les brouillons.

compose-from-was-reset-to = { $gone } L'expéditeur est revenu à { $from }.

compose-sending-messages =
    { $count ->
        [one] Envoi de { $count } message…
       *[other] Envoi de { $count } messages…
    }

compose-sending = Envoi…

compose-undo = Annuler

compose-merge-sent =
    { $count ->
        [one] 1 message envoyé
       *[other] { $count } messages envoyés
    }

compose-merge-some-failed = { $sent } envoyés sur { $count }. Non envoyés : { $failed }

compose-merge-already-sending = Un publipostage est déjà en cours d'envoi ; celui-ci pourra partir une fois terminé.

compose-merge-resuming =
    { $count ->
        [one] Envoi du dernier message du publipostage, resté en attente à l'arrêt de Picacho
       *[other] Envoi des { $count } messages du publipostage restés en attente à l'arrêt de Picacho
    }

compose-saved-to-drafts = Enregistré dans les brouillons

compose-this-message-cant-be-edited-as-new = Le compte de ce message n'est pas configuré ici ; il ne peut donc pas être modifié comme nouveau message.

compose-the-message-couldnt-be-opened-as-new = Le message n'a pas pu être ouvert comme nouveau message : { $e }

compose-plus-tag-refused = { $error } L’expéditeur est de nouveau { $from } : envoyez à nouveau pour envoyer depuis cette adresse. Les réponses depuis { $from } partent désormais de celle-ci plutôt que de ses adresses plus, jusqu’à ce qu’une de ses adresses plus passe.
