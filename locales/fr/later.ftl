# Picacho in French: a community translation of locales/en/later.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

later-snoozing-needs-mail-kept-on-the = La mise en attente nécessite que le courrier soit conservé sur le serveur (IMAP).

later-snooze-until = Mettre en attente jusqu'à

later-snoozed-messages-until =
    { $count ->
        [1] En attente jusqu'à { $when }
       *[other] { $count } messages en attente jusqu'à { $when }
    }

later-couldnt-snooze = Impossible de mettre en attente : { $e }

later-back-from-snooze = De retour de la mise en attente : { $subject }

later-snoozed-messages-are-back-in-the = { $count } messages en attente sont de retour dans la boîte de réception

later-couldnt-bring-back-snoozed-mail = Impossible de ramener le courrier en attente : { $e }

later-unsnooze = Annuler la mise en attente

later-snooze-until-another-time = @Mettre en attente jusqu'à une autre heure

later-snoozed-until-it-comes-back-to = En attente jusqu'à { $when }. Il reviendra dans la boîte de réception, non lu.

later-searching-on-the-server = Recherche dans { $mailbox_label } sur le serveur…

later-try-again = Réessayer

later-the-newest-of-matches-on-the =
    { $count ->
        [one] Le plus récent ({ $newest }) sur { $total } résultat sur le serveur
       *[other] Les { $newest } plus récents sur { $total } résultats sur le serveur
    }

later-no-matches-on-the-server = Aucun résultat sur le serveur

later-matches-on-the-server =
    { $count ->
        [one] { $shown } résultat sur le serveur
       *[other] { $shown } résultats sur le serveur
    }

later-show-local-matches = Afficher les résultats locaux

later-only-mail-on-this-computer-is = Seul le courrier de cet appareil est recherché.

later-search-gmail = Rechercher dans Gmail · ↩

later-search-the-server = Rechercher sur le serveur · ↩

later-show-all-mail = Afficher tout le courrier

later-searches-on-the-server-look-in-an-accounts-folders = Les recherches conservées sur le serveur portent sur les dossiers d'un seul compte : ouvrez d'abord l'un d'eux, ou « Tous les messages » du compte.

later-running-a-search-kept-on-the-server = Exécution de « { $name } » dans { $mailbox_label } sur le serveur…

later-a-search-kept-on-the-server-found-nothing = « { $name } » sur le serveur ne trouve rien ici

later-the-newest-a-search-kept-on-the-server-found =
    { $count ->
        [one] Le plus récent ({ $newest }) sur { $total } message trouvé par « { $name } » sur le serveur
       *[other] Les { $newest } plus récents sur { $total } messages trouvés par « { $name } » sur le serveur
    }

later-what-a-search-kept-on-the-server-found =
    { $count ->
        [one] { $shown } message trouvé par « { $name } » sur le serveur
       *[other] { $shown } messages trouvés par « { $name } » sur le serveur
    }

later-dont-send = Ne pas envoyer

later-send-receipt = Envoyer l'accusé

later-asks-to-be-told-when-youve = { $sender } demande à être prévenu quand vous aurez lu ce message.

later-asks-that-be-told-when-youve = { $sender } demande que { $receipt_to } soit prévenu quand vous aurez lu ce message.

later-read-receipt-sent = Accusé de lecture envoyé

later-the-read-receipt-wasnt-sent = L'accusé de lecture n'a pas été envoyé : { $e }

later-the-originals-attachments-couldnt-be-added = Les pièces jointes de l'original n'ont pas pu être ajoutées : { $e }
