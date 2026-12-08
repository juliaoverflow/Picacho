# Picacho in French: a community translation of locales/en/redirect.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

redirect-title = Rediriger le message

redirect-menu = Rediriger…

redirect-send = Rediriger

redirect-to-placeholder = À : adresses, séparées par des virgules

redirect-explained = Le message suit son cours tel quel : de la part de { $sender }, avec son objet, son texte et ses pièces jointes inchangés. Ses nouveaux destinataires peuvent voir que vous l'avez redirigé, et les réponses vont à { $sender }.

redirect-service-cant = { $service } ne peut pas rediriger les messages tels quels ; celui-ci est donc envoyé en pièce jointe d'un nouveau message de votre part.

redirect-stays-encrypted = Ce message est chiffré pour vous : redirigé tel quel, ses nouveaux destinataires ne pourront pas le lire.

redirect-account-gone = Le compte de ce message n'est plus dans Picacho.

redirect-redirecting =
    { $count ->
        [1] Redirection vers { $to }
       *[other] Redirection vers { $count } adresses : { $to }
    }

redirect-sent =
    { $count ->
        [1] Redirigé vers { $to }
       *[other] Redirigé vers { $count } adresses : { $to }
    }

redirect-sent-as-attachment =
    { $count ->
        [1] Envoyé à { $to } en pièce jointe
       *[other] Envoyé à { $count } adresses en pièce jointe : { $to }
    }

redirect-canceled = Redirection annulée

redirect-failed = Impossible de rediriger : { $error }

redirect-sent-encrypted = { $count ->
        [1] Envoyé à { $to } en pièce jointe d'un message chiffré, comme l'exige une règle par destinataire
       *[other] Envoyé à { $count } adresses en pièce jointe d'un message chiffré, comme l'exige une règle par destinataire : { $to }
    }
