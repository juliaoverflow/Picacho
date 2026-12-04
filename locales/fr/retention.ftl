# Picacho in French: a community translation of locales/en/retention.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

retention-archive-single = Un seul dossier

retention-archive-yearly = Par année

retention-archive-monthly = Par mois

retention-disposal-trash = Déplacer vers la corbeille

retention-disposal-delete = Supprimer définitivement

retention-no-date = Aucun dossier daté pour ce message.

retention-folder-not-made = Le serveur n'a pas créé le dossier { $name }.

retention-not-for-this-mailbox = Les règles de nettoyage ne peuvent pas être définies pour cette boîte aux lettres.

retention-archiving = Archivage

retention-file-archived-mail = Classer le courrier archivé

retention-file-archived-mail-caption = Par année ou par mois, dans des dossiers à l'intérieur du dossier Archives (Archives/2026/2026-11), ou dans Archives lorsque le dossier Archives n'accepte pas de dossiers, comme celui de Gmail.

retention-on-closing = À la fermeture de Picacho

retention-on-closing-caption = Vidés à la fermeture de la fenêtre, en attendant { $seconds } secondes au plus. Ce qui n'est pas fait d'ici là attend la prochaine fois.

retention-empty-trash-of = Vider la corbeille de { $account }

retention-empty-spam-of = Vider les indésirables de { $account }

retention-cleanup = Nettoyage des dossiers

retention-cleanup-caption = Des règles suppriment le vieux courrier d'un dossier toutes les quelques heures, en demandant tout au serveur, pas seulement le courrier présent ici. Pour les autres dossiers, choisissez Règle de nettoyage… dans le menu d'un dossier de la barre latérale.

retention-cleanup-rule = Règle de nettoyage…

retention-rule-title = { $mailbox } · { $account }

retention-edit = Modifier

retention-remove = Supprimer

retention-add-rule-for = Ajouter une règle pour { $account }

retention-clean-up-now = Nettoyer maintenant

retention-cleaning-up = Nettoyage…

retention-editing = Règle de nettoyage pour { $mailbox } · { $account }

retention-older-than = Supprimer le courrier plus ancien que

retention-keep-newest = Ne garder que les plus récents

retention-never = Jamais

retention-keep-all = Tous

retention-days =
    { $count ->
        [one] 1 jour
       *[other] { $count } jours
    }

retention-years =
    { $count ->
        [one] 1 an
       *[other] { $count } ans
    }

retention-removed-mail = Courrier supprimé

retention-delete-caption = Supprimé définitivement sur le serveur : cela ne peut pas être annulé.

retention-deleted-for-good-here = Le courrier retiré d'ici est supprimé définitivement.

retention-spare-starred = Ne jamais supprimer le courrier suivi

retention-spare-unread = Ne jamais supprimer le courrier non lu

retention-removes-nothing = Cette règle ne supprime rien : l'enregistrer supprime la règle du dossier.

retention-save = Enregistrer la règle

retention-cancel = Annuler

retention-too-many-rules = Vous pouvez avoir jusqu'à { $count } règles de nettoyage.

retention-summary-older = Plus ancien que { $days ->
        [one] 1 jour
       *[other] { $days } jours
    }

retention-summary-keep = Garde les { $shown } plus récents

retention-summary-deleted = supprimé définitivement

retention-summary-trashed = déplacé vers la corbeille

retention-summary-spares-starred = épargne le courrier suivi

retention-summary-spares-unread = épargne le courrier non lu

retention-not-run-yet = Pas encore exécutée.

retention-last-run = Dernière exécution { $when } : { $count ->
        [0] rien à supprimer.
        [one] 1 message supprimé.
       *[other] { $shown } messages supprimés.
    }

retention-last-failed = Dernière exécution { $when } : { $e }

retention-cleaned-up =
    { $count ->
        [0] Rien à nettoyer.
        [one] 1 message supprimé.
       *[other] { $shown } messages supprimés.
    }

retention-some-failed =
    { $count ->
        [one] Une règle de nettoyage n'a pas pu s'exécuter. Son état indique pourquoi.
       *[other] { $count } règles de nettoyage n'ont pas pu s'exécuter. Leur état indique pourquoi.
    }
