# Picacho in French: a community translation of locales/en/contacts.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

contacts-contacts = Contacts

contacts-in-your-address-book-the-composer =
    { $count ->
        [0] Aucune adresse enregistrée.
        [one] { $count } adresse enregistrée.
       *[other] { $count } adresses enregistrées.
    }

contacts-contacts-server-carddav = Serveur de contacts (CardDAV ou LDAP)

contacts-signed-in-as-read-read-again =
    { $how ->
        [account] { $user }, via votre compte { $email } · Lu { $synced }
        [anonymous] Sans connexion · Lu { $synced }
        [kerberos] Avec Kerberos · Lu { $synced }
        [browser] Connecté avec le navigateur · Lu { $synced }
       *[password] { $user } · Lu { $synced }
    }

contacts-reading = Lecture…

contacts-read-now = Lire maintenant

contacts-disconnect = Déconnecter

contacts-new-address-book = Nouveau carnet d'adresses

contacts-make-address-book = Créer le carnet d'adresses

contacts-read-and-edit-your-address-books = Fastmail, iCloud, Nextcloud, Radicale ou un autre serveur CardDAV, ou un annuaire LDAP comme Active Directory ou OpenLDAP.

contacts-server = Serveur

contacts-user-name = Nom d'utilisateur

contacts-password = Mot de passe

contacts-client-id = ID client

contacts-connecting = Connexion…

contacts-connect = Se connecter

contacts-files = Fichiers

contacts-vcard-files = Fichiers vCard, CSV et LDIF

contacts-files-hint = Importer lit les fichiers vCard (2.1, 3.0 et 4.0), CSV (de Google, Outlook ou Thunderbird) et LDIF.

contacts-import = Importer…

contacts-export = Exporter…

contacts-export-csv = Exporter en CSV…

contacts-export-ldif = Exporter en LDIF…

contacts-remove-those-on-this-computer = Supprimer ceux de cet appareil

contacts-read-contacts =
    { $n ->
        [one] { $n } contact lu
       *[other] { $n } contacts lus
    }

contacts-import-2 = Importer

contacts-imported-contacts =
    { $n ->
        [one] { $n } contact importé
       *[other] { $n } contacts importés
    }

contacts-contacts-vcf = Contacts.vcf

contacts-contacts-csv = Contacts.csv

contacts-contacts-ldif = Contacts.ldif

contacts-exported-contacts =
    { $n ->
        [one] { $n } contact exporté
       *[other] { $n } contacts exportés
    }

contacts-read-contacts-from =
    { $n ->
        [one] { $n } contact lu depuis { $email }
       *[other] { $n } contacts lus depuis { $email }
    }

contacts-the-server-has-no-one-else = Le serveur n'a personne d'autre sous ce nom.

contacts-found-1-more-on-the-server = 1 autre trouvé sur le serveur

contacts-found-more-on-the-server = { $n } autres trouvés sur le serveur

contacts-write-the-new-name-in-the = Écrivez d'abord le nouveau nom dans le champ.

contacts-renamed-the-address-book = Carnet d'adresses renommé en { $name }

contacts-deleted-the-address-book = Carnet d'adresses supprimé

contacts-made-the-address-book = Carnet d'adresses { $name } créé

contacts-saved = { $name } enregistré

contacts-address-books = Carnets d'adresses

contacts-rename-or-delete-the-servers-address = Renommez ou supprimez les carnets d'adresses du serveur.

contacts-show = Afficher

contacts-new-contacts-go-here = { $name } (les nouveaux contacts vont ici)

contacts-rename = Renommer

contacts-delete = Supprimer

contacts-the-server-keeps-mb-of-yours = { $used } Mo utilisés, { $left } Mo restants.

contacts-rename-uses-the-name-written-in = Renommer utilise le nom saisi dans le champ ci-dessus.

contacts-new-contact = Nouveau contact

contacts-edit-contact = Modifier le contact

contacts-new-contact-2 = Nouveau contact

contacts-edit-contact-2 = Modifier le contact

contacts-name = Nom

contacts-email-addresses = Adresses e-mail

contacts-phone-numbers = Numéros de téléphone

contacts-organization = Organisation

contacts-note = Note

contacts-postal-addresses = Adresses postales

contacts-birthday = Anniversaire

contacts-job-title = Fonction

contacts-nicknames = Surnoms

contacts-web-and-chat = Web et messagerie instantanée

contacts-anniversary = Anniversaire de mariage

contacts-members-makes-it-a-group = Membres (en fait un groupe)

contacts-saved-to-your-contacts-server = Enregistré sur votre serveur de contacts.

contacts-saved-on-this-computer = Enregistré sur cet appareil.

contacts-save = Enregistrer

contacts-cancel = Annuler

contacts-no-contacts-yet = Aucun contact pour l'instant.

contacts-no-one-matches = Personne ne correspond.

contacts-search-the-server = Rechercher sur le serveur

contacts-people = Personnes

contacts-showing-200-of-type-to-narrow = 200 affichés sur { $total }. Saisissez du texte pour affiner.

contacts-never = jamais

contacts-more-address-books = Autres carnets d'adresses

contacts-add-another-account = Ajoutez les contacts d'un autre compte à côté de ceux-ci : le fournisseur d'un compte de messagerie, connecté comme l'est déjà le compte, ou un autre serveur de contacts.

contacts-add-address-books = Ajouter des carnets d'adresses

contacts-address-book-removed = Carnet d'adresses retiré

contacts-remove = Retirer

contacts-source-caption =
    { $kind ->
        [google] Google Contacts · Lu { $synced }
        [proton] Proton Contacts · Lu { $synced }
        [exchange] Exchange · Lu { $synced }
        [jmap] JMAP · Lu { $synced }
        [ldap] Annuaire (LDAP) · Lu { $synced }
       *[carddav] CardDAV · Lu { $synced }
    }

contacts-delete-address-book-title = Supprimer le carnet d'adresses ?

contacts-delete-address-book-body = « { $name } » et tous ses contacts sont supprimés du serveur. Cette action est irréversible.

contacts-delete-contact-title = Supprimer le contact ?

contacts-delete-contact-body = « { $name } » est supprimé de vos contacts. Cette action est irréversible.

contacts-server-disconnected = Serveur de contacts déconnecté

contacts-imported-removed = Contacts importés supprimés

contacts-contact-deleted = Contact supprimé

## La vue Contacts.

contacts-contacts-settings = Réglages des contacts

contacts-optional = Facultatif

contacts-pronouns = Pronoms

contacts-grammatical-gender = Genre grammatical

contacts-gender-placeholder = féminin, masculin, neutre, commun… (facultatif)

contacts-grammatical-gender-is-one-of = Le genre grammatical est l'un de : animate, common, feminine, inanimate, masculine ou neuter.

contacts-language = Langue

contacts-language-placeholder = fr, de-CH… (facultatif)

contacts-contact-uris = Moyens de contact

contacts-social-profiles = Profils sociaux

contacts-birthplace = Lieu de naissance

contacts-place-of-death = Lieu de décès

contacts-date-of-death = Date de décès

contacts-address-book = Carnet d'adresses

contacts-all-address-books = Tous

## Réglages → Contacts : personnes enregistrées deux fois.

contacts-duplicates = Doublons

contacts-duplicates-title = Contacts en double

contacts-duplicates-hint = Trouve les personnes enregistrées plusieurs fois, par une adresse e-mail, un numéro de téléphone ou un nom complet en commun, dans tous les carnets d'adresses.

contacts-find-duplicates = Rechercher les doublons

contacts-no-duplicates = Personne n'est enregistré deux fois.

contacts-duplicates-found =
    { $n ->
        [one] 1 personne est enregistrée plusieurs fois. Chacune est fusionnée dans la fiche affichée en premier.
       *[other] { $n } personnes sont enregistrées plusieurs fois. Chacune est fusionnée dans la fiche affichée en premier.
    }

contacts-duplicates-close = Terminé

contacts-merge = Fusionner

contacts-merge-all = Tout fusionner

contacts-merge-all-title = Fusionner tous les doublons ?

contacts-merge-all-body =
    { $n ->
        [one] Les fiches de 1 personne n'en feront plus qu'une, et les autres seront supprimées.
       *[other] Les fiches de { $n } personnes deviendront chacune une seule fiche, et les autres seront supprimées.
    }

contacts-merged =
    { $n ->
        [one] Fusionné dans { $name }
       *[other] { $n } fiches fusionnées dans { $name }
    }

contacts-merged-all =
    { $n ->
        [one] Fiches de 1 personne fusionnées
       *[other] Fiches de { $n } personnes fusionnées
    }

contacts-ldap-hint = Pour un annuaire : ldaps://ldap.example.com/dc=example,dc=com (ou ldap://, qui utilise StartTLS), ou ldap:///dc=example,dc=com pour trouver ses serveurs dans le DNS. Connectez-vous avec un DN ou user@domain, avec Kerberos, ou sans rien pour le lire sans connexion.

contacts-ldap-kept-offline = Personnes conservées sur cet appareil

contacts-ldap-kept-offline-hint = Les personnes de l'annuaire qui ont une adresse, pour les suggestions pendant la saisie. Recherchez dans l'annuaire pour trouver les autres.

contacts-ldap-search-only = Recherche uniquement

contacts-ldap-people = { $n }

contacts-ldap-kerberos = Se connecter avec Kerberos

contacts-ldap-kerberos-hint = Pour un annuaire : utilise le ticket Kerberos de cet ordinateur (kinit, ou une connexion à un domaine Windows) à la place d'un mot de passe.

contacts-ldap-live = Rechercher pendant la saisie

contacts-ldap-live-hint = Interroger l'annuaire pour trouver des personnes pendant la saisie des destinataires, en plus de celles conservées sur cet appareil.

contacts-ldap-live-on = L'annuaire est interrogé pendant la saisie.

contacts-ldap-live-off = L'annuaire n'est plus interrogé pendant la saisie.

contacts-ldap-signed-in-as = Connecté en tant que { $who }

contacts-ldap-signed-in-as-no-one = L'annuaire vous considère comme un utilisateur anonyme.

contacts-ldap-password = Mot de passe de l'annuaire

contacts-ldap-password-hint = Le change dans l'annuaire, pour tout ce qui l'utilise.

contacts-ldap-change-password = Changer le mot de passe

contacts-ldap-current-password = Mot de passe actuel

contacts-ldap-new-password = Nouveau mot de passe

contacts-ldap-new-password-again = Nouveau mot de passe, à nouveau

contacts-ldap-passwords-differ = Les nouveaux mots de passe ne correspondent pas.

contacts-ldap-password-changed = Mot de passe changé

contacts-ldap-password-not-saved = Le mot de passe a été changé, mais cet appareil n'a pas pu l'enregistrer. Notez-le : Picacho l'oublie quand vous quittez. { $error }

contacts-ldap-password-not-saved-for = Le nouveau mot de passe n'a pas pu être enregistré pour { $directory }, qui utilise la même connexion. Notez-le : Picacho l'oublie quand vous quittez. { $error }

contacts-ldap-password-chosen = L'annuaire a choisi un autre mot de passe

contacts-ldap-password-chosen-hint = C'est maintenant votre mot de passe. Il n'est affiché qu'ici.

contacts-ldap-password-copy = Copier

contacts-ldap-password-done = Terminé

crm-people = Personnes
crm-companies = Entreprises
crm-keep-in-touch = Garder le contact
crm-keep-in-touch-due = Garder le contact · { $count } à relancer
crm-cadence-7 = Chaque semaine
crm-cadence-14 = Toutes les 2 semaines
crm-cadence-30 = Chaque mois
crm-cadence-90 = Tous les 3 mois
crm-cadence-180 = Tous les 6 mois
crm-cadence-365 = Chaque année
crm-cadence-other = { $days ->
        [one] Chaque jour
       *[other] Tous les { $days } jours
    }
crm-off = Désactivé
crm-never-written = Pas encore d'e-mail
crm-last-written = { $days ->
        [0] Dernier e-mail aujourd'hui
        [1] Dernier e-mail hier
       *[other] Dernier e-mail il y a { $days } jours
    }
crm-due-today = À faire aujourd'hui
crm-overdue = { $days ->
        [one] { $days } jour de retard
       *[other] { $days } jours de retard
    }
crm-due-in = { $days ->
        [one] Dans { $days } jour
       *[other] Dans { $days } jours
    }
crm-snooze = Reporter d'une semaine
crm-done = Marquer comme contacté
crm-stop = Ne plus garder le contact
crm-keep-in-touch-empty = Personne pour l'instant. Choisissez la fréquence depuis un contact.
crm-no-companies = Aucune entreprise. Saisissez un domaine pour en ouvrir une.
crm-open-domain = Ouvrir { $domain }
crm-people-count = { $count ->
        [one] { $count } personne
       *[other] { $count } personnes
    }
crm-everyone-at = Tout le monde chez { $domain }
crm-all-companies = Toutes les entreprises
crm-conversations = Conversations
crm-meetings = Réunions
crm-company-no-people = Personne pour l'instant
crm-company-no-mail = Aucun e-mail avec eux
crm-company-no-attachments = Aucune pièce jointe partagée
crm-company-no-meetings = Aucune réunion avec eux

contacts-export-vcard21 = Exporter en vCard 2.1…

contacts-labels-hint = Commencez une ligne par une étiquette pour la classer : work: …, home: …, cell: …, pref: … pour celle à utiliser en premier.

contacts-alt-names = Nom dans d'autres langues

contacts-alt-name-placeholder = sv: Ana Ek

contacts-alt-name-invalid = Écrivez un code de langue avant le nom, comme sv: { $text }

contacts-role = Rôle

contacts-sex = Genre

contacts-sex-placeholder = M, F, O, N ou U ; puis leurs mots (facultatif)

contacts-categories = Étiquettes

contacts-category-placeholder = Étiquette

contacts-langs = Langues parlées

contacts-language-invalid = { $text } n'est pas un code de langue, comme en ou de-CH.

contacts-tz = Fuseau horaire

contacts-tz-placeholder = Europe/Stockholm ou +01:00 (facultatif)

contacts-geo = Position

contacts-geo-placeholder = 59.33, 18.07 (facultatif)

contacts-geo-invalid = Écrivez la position sous la forme latitude, longitude.

contacts-keys = Clés et certificats

contacts-key-placeholder = Où se trouve leur clé : https://…

contacts-key-openpgp = Clé OpenPGP { $id }

contacts-key-smime = Certificat S/MIME { $id }

contacts-key-other = Clé

contacts-key-invalid = { $text } n'est ni une clé conservée ici ni une adresse.

contacts-cal-uris = Agendas

contacts-fb-urls = Disponibilités

contacts-cal-adr-uris = Où vont les invitations

contacts-address-placeholder = https://…

contacts-invitations-placeholder = nom@example.com

contacts-address-invalid = { $text } n'est pas une adresse.

contacts-expertise = Expertise

contacts-expertise-placeholder = expert: chimie (beginner, average ou expert)

contacts-hobbies = Loisirs

contacts-hobby-placeholder = high: voile (high, medium ou low)

contacts-interests = Centres d'intérêt

contacts-interest-placeholder = medium: jazz (high, medium ou low)

contacts-directories = Annuaires

contacts-logo = Logo

contacts-sound = Son

contacts-media-placeholder = Son adresse : https://…

contacts-embedded-image = Image conservée dans la fiche, { $size } Ko

contacts-embedded-sound = Son conservé dans la fiche, { $size } Ko

contacts-media-invalid = { $text } n'est ni conservé ici ni une adresse.

contacts-pgp = Chiffrement via Proton

contacts-pgp-encrypt = Chiffrer les messages qui lui sont destinés

contacts-pgp-sign = Signer les messages qui lui sont destinés

contacts-pgp-scheme = Format

contacts-pgp-default = Réglage par défaut de Proton

contacts-pgp-always = Toujours

contacts-pgp-never = Jamais

contacts-pgp-mime = PGP/MIME

contacts-pgp-inline = Inline

contacts-pgp-pinned = Une clé publique est épinglée pour ce contact.

contacts-pgp-pins = Chiffrer épingle la clé publique que Picacho a pour ce contact.

contacts-pgp-for = Réglages pour

contacts-pgp-all = Toutes les adresses

contacts-pgp-mime-type = Envoyer en

contacts-pgp-mime-type-caption = Utilisé quand le courrier qui lui est adressé n’est ni signé ni chiffré.

contacts-pgp-plain = Texte brut

contacts-pgp-html = HTML

contacts-tuta-shares-lists = Tuta partage des listes de contacts avec d'autres utilisateurs de Tuta, pas vos contacts.

contacts-tuta-list-invitations = Listes de contacts partagées avec vous

contacts-tuta-list-accepted = Liste de contacts ajoutée.

contacts-write-the-servers-address = Saisissez d'abord l'adresse du serveur.

contacts-sign-in-with-browser = Se connecter avec le navigateur
