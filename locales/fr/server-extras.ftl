# Picacho in French: a community translation of locales/en/server-extras.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

server-extras-show = Afficher

server-extras-save = Enregistrer

server-extras-remove = Retirer

server-extras-cancel = Annuler

server-extras-edit = Modifier

server-extras-check = Vérifier

server-extras-folder-notes = Notes de dossier

server-extras-folder-notes-caption = Les notes que le serveur conserve sur les dossiers de ce compte, écrites ici ou dans d'autres apps de messagerie.

server-extras-no-folder-has-a-note = Aucun dossier n'a de note.

server-extras-junk-filter = Filtre pour le courrier déplacé vers les indésirables

server-extras-junk-filter-caption = Un filtre du serveur (désigné par son nom) exécuté chaque fois que du courrier est déplacé vers les indésirables, comme un filtre qui entraîne l'anti-spam du serveur.

server-extras-junk-filter-now = Le serveur exécute « { $script } » chaque fois que du courrier est déplacé vers les indésirables.

server-extras-filter-name = Nom du filtre

server-extras-write-the-filters-name = Écrivez d'abord le nom du filtre.

server-extras-junk-filter-saved = Le filtre s'exécute désormais sur le courrier déplacé vers les indésirables.

server-extras-junk-filter-removed = Aucun filtre ne s'exécute désormais sur le courrier déplacé vers les indésirables.

server-extras-saved-searches-on-the-server = Recherches enregistrées sur le serveur

server-extras-saved-searches-caption = Des recherches conservées sur le serveur de ce compte, où d'autres apps de messagerie les retrouvent aussi : copiez-y vos recherches enregistrées, et exécutez-en une sur un dossier depuis le menu de filtre de la liste des messages.

server-extras-copy-to-server = Copier sur le serveur

server-extras-copied-searches =
    { $n ->
        [one] 1 recherche copiée sur le serveur.
       *[other] { $n } recherches copiées sur le serveur.
    }

server-extras-mail-waiting-at-a-relay = Courrier en attente sur un relais

server-extras-relay-caption = Pour un domaine dont le serveur de messagerie n'est pas toujours connecté : son courrier attend sur le serveur d'envoi de ce compte. Écrivez les domaines, séparés par des virgules.

server-extras-relay-domains-now = Le courrier pour { $domains } attend sur le serveur d'envoi de ce compte.

server-extras-relay-domains-saved = Domaines de relais enregistrés.

server-extras-ask-to-send-it = Demander l'envoi

server-extras-take-it-now = Le récupérer maintenant

server-extras-the-relay-is-sending-it = Le relais envoie le courrier en attente.

server-extras-took-relayed-mail =
    { $n ->
        [0] Aucun courrier n'attendait.
        [one] 1 message récupéré dans la boîte de réception.
       *[other] { $n } messages récupérés dans la boîte de réception.
    }

server-extras-add-note = Ajouter une note

server-extras-note = Note

server-extras-the-server-kept-no-note = Le serveur n'a pas conservé la note.

server-extras-read-again = Relire

server-extras-no-searches-are-kept-on-the-server = Aucune recherche n'est encore conservée sur le serveur de ce compte.

server-extras-kept-search-in-menu = Sur le serveur : { $name }

server-extras-shared-search-in-menu = Partagée sur le serveur : { $name }

server-extras-shared-with-everyone = Partagée avec tout le monde

server-extras-the-server-kept-the-search = Le serveur n'a pas supprimé la recherche.

server-extras-search-removed-from-the-server = « { $name } » supprimée du serveur.

server-extras-domain-health-for = Santé du domaine { $domain }
server-extras-domain-health-caption = Vérifie les enregistrements DNS qui permettent aux autres serveurs de messagerie de faire confiance au courrier de votre domaine et de lui en distribuer de façon sûre : SPF, DKIM, DMARC, MX, MTA-STS, DANE, TLS-RPT, BIMI et votre annuaire de clés web (WKD).
server-extras-health-check = Vérification
server-extras-health-result = Résultat
server-extras-health-details = Détails
server-extras-health-good = Bon
server-extras-health-weak = Pourrait être renforcé
server-extras-health-bad = À corriger
server-extras-health-absent = Non configuré
server-extras-health-unknown = Vérification impossible

server-extras-links-to-your-mail = Liens vers votre messagerie

server-extras-links-caption = Liens créés par le serveur pour que d'autres serveurs puissent lire vos messages, par exemple pour envoyer de grosses pièces jointes. Les révoquer les désactive tous.

server-extras-revoke-links = Révoquer les liens

server-extras-links-revoked = Tous les liens vers votre messagerie ont été révoqués.

server-extras-storage-limits = Limites de stockage

server-extras-storage-limits-caption = La quantité de messages que le serveur garde pour ce compte. Saisissez une nouvelle limite en Mo, ou laissez vide pour aucune.

server-extras-no-storage-limits = Le serveur n'a aucune limite de stockage pour ce compte.

server-extras-whole-account = Tout le compte

server-extras-storage-limit-now = { $used } sur { $limit }

server-extras-no-storage-limit = Aucune limite

server-extras-set-limit = Définir la limite

server-extras-write-a-limit-in-mb = Saisissez la limite en nombre entier de Mo.

server-extras-storage-limit-set = Limite de stockage modifiée.
