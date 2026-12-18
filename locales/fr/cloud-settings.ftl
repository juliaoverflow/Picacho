# Picacho in French: a community translation of locales/en/cloud-settings.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

cloud-settings-explained = Les pièces jointes trop volumineuses pour votre serveur d'envoi sont téléversées ici et envoyées sous forme de liens : vers Nextcloud, un dossier WebDAV, le Google Drive, OneDrive, Proton Drive ou Tuta Drive d'un compte de messagerie, Dropbox, un bucket compatible S3, ou iCloud Drive. Les messages chiffrés ne sont jamais partagés ainsi.

cloud-settings-kind = Stockage

cloud-settings-server-address = Adresse du serveur

cloud-settings-folder-address = Adresse du dossier

cloud-settings-user-name = Nom d'utilisateur

cloud-settings-app-password = Mot de passe d'application

cloud-settings-password-kept = Conservé dans le trousseau ; saisissez-en un nouveau pour le changer

cloud-settings-folder = Dossier

cloud-settings-folder-caption = L'emplacement des fichiers, ceux de chaque message dans son propre dossier

cloud-settings-public-address = Adresse publique

cloud-settings-public-address-caption = L'adresse web à laquelle les fichiers du dossier sont accessibles, si elle diffère de leur adresse WebDAV

cloud-settings-links-expire = Les liens cessent de fonctionner après

cloud-settings-never = Jamais

cloud-settings-days = { $days } jours

cloud-settings-in-use = Les gros fichiers sont partagés depuis { $host }.

cloud-settings-not-set-up = Non configuré : les grosses pièces jointes sont envoyées par e-mail.

cloud-settings-check = Vérifier

cloud-settings-checking = Vérification…

cloud-settings-connected = Connecté.

cloud-settings-remove = Retirer

cloud-settings-save = Enregistrer

cloud-settings-saved = Stockage cloud enregistré

cloud-settings-needs-address-and-user = Saisissez l'adresse du stockage et votre nom d'utilisateur.

cloud-settings-account = Compte

cloud-settings-account-caption = Son propre stockage, auquel on se connecte comme le compte. Picacho n'a accès qu'aux fichiers qu'il y dépose.

cloud-settings-no-google-account = Ajoutez un compte Gmail connecté avec Google pour utiliser son Drive.

cloud-settings-no-graph-account = Ajoutez un compte Outlook utilisant Microsoft Graph pour utiliser son OneDrive.

cloud-settings-choose-an-account = Choisissez le compte dont le stockage doit être utilisé.

cloud-settings-connect = Se connecter

cloud-settings-connecting = En attente de la connexion dans votre navigateur…

cloud-settings-in-use-elsewhere = { $host } est configuré sur un appareil Apple : ici, les grosses pièces jointes sont envoyées par e-mail.

cloud-settings-needs-password = Saisissez le mot de passe ou la clé secrète : celui qui était conservé était celui de Dropbox.

cloud-settings-needs-endpoint-and-key = Saisissez le point de terminaison du stockage et votre ID de clé d'accès.

cloud-settings-endpoint = Point de terminaison

cloud-settings-endpoint-caption = Par exemple s3.eu-west-1.amazonaws.com, <account>.r2.cloudflarestorage.com ou s3.us-west-004.backblazeb2.com

cloud-settings-bucket = Bucket

cloud-settings-region = Région

cloud-settings-region-placeholder = Déduite du point de terminaison

cloud-settings-region-caption = Laissez vide pour AWS et Cloudflare R2 ; sinon, comme le service la nomme (us-east-1 s'il n'en a pas)

cloud-settings-access-key = ID de clé d'accès

cloud-settings-secret-key = Clé d'accès secrète

cloud-settings-s3-public-address-caption = L'adresse à laquelle les fichiers du bucket sont visibles publiquement (un bucket public ou un CDN), pour des liens qui n'expirent pas ; vide pour des liens signés

cloud-settings-s3-links-expire-caption = Les liens signés fonctionnent 7 jours au maximum ; avec une adresse publique, ils n'expirent pas.

cloud-settings-dropbox-caption = Les fichiers vont dans le dossier de Picacho de votre Dropbox, chacun avec un lien que toute personne qui le possède peut consulter.

cloud-settings-dropbox-connected = Connecté en tant que { $account }. Reconnectez-vous pour utiliser un autre compte.

cloud-settings-dropbox-not-connected = Non connecté : Se connecter ouvre Dropbox dans votre navigateur.

cloud-settings-dropbox-not-registered = Cette version de Picacho n'a pas de clé d'application Dropbox (Réglages → Développeur → Configuration).

cloud-settings-dropbox-links-expire-caption = Les liens qui expirent nécessitent une offre Dropbox payante ; sinon, ils n'expirent pas.

cloud-settings-icloud-explained = Les fichiers sont déposés dans le dossier de Picacho d'iCloud Drive, et iCloud crée un lien permettant à quiconque d'en télécharger une copie une fois qu'ils sont téléversés. iCloud décide de la durée de validité des liens.

cloud-settings-no-proton-account = Ajoutez un compte Proton (connecté directement à Proton, et non via Bridge) pour utiliser son Proton Drive.

cloud-settings-proton-account-caption = Son propre Proton Drive, via la connexion du compte. Les fichiers sont chiffrés sur cet appareil avant d'être téléversés ; les liens portent leur mot de passe après le #.

cloud-settings-not-allowed = { $host } est configuré, mais votre organisation ne l'autorise pas : les grosses pièces jointes sont envoyées par courrier.

cloud-settings-turned-off-by-organization = Votre organisation n'autorise pas le partage de grosses pièces jointes depuis un stockage cloud.

cloud-settings-limited-by-organization = Votre organisation n'autorise que les stockages listés ici.

cloud-settings-no-tuta-account = Ajoutez un compte Tuta pour utiliser son Tuta Drive.

cloud-settings-tuta-account-caption = Son propre Tuta Drive, via la connexion du compte. Les fichiers sont chiffrés sur cet appareil avant l'envoi ; les liens portent leur clé après le #.

cloud-settings-link-password-on = Les liens demandent un mot de passe

cloud-settings-link-password-on-caption = Communiquez le mot de passe aux destinataires par un autre moyen. Désactivé : toute personne ayant le lien peut ouvrir le fichier.

cloud-settings-link-password = Mot de passe du lien

cloud-settings-needs-link-password = Saisissez un mot de passe pour les liens.

cloud-settings-links = Liens envoyés

cloud-settings-links-caption = Copiez, modifiez ou arrêtez les liens vers les fichiers que vous avez envoyés depuis Tuta Drive.

cloud-settings-links-show = Afficher

cloud-settings-links-refresh = Actualiser

cloud-settings-links-loading = Chargement…

cloud-settings-links-none = Aucun lien envoyé pour l’instant.

cloud-settings-links-more = { $count ->
        [one] { $count } lien plus ancien n’est pas affiché.
       *[other] { $count } liens plus anciens ne sont pas affichés.
    }

cloud-settings-link-sent = Envoyé le { $date }

cloud-settings-link-ends = Expire le { $date }

cloud-settings-link-no-end = N’expire pas

cloud-settings-link-protected = Demande le mot de passe

cloud-settings-link-copy = Copier le lien

cloud-settings-link-copied = Lien copié

cloud-settings-link-new-end = Cesse de fonctionner après

cloud-settings-link-add-password = Ajouter un mot de passe

cloud-settings-link-remove-password = Retirer le mot de passe

cloud-settings-link-password-title = Modifier le lien ?

cloud-settings-link-password-body = { $name } reçoit un nouveau lien et l’ancien cesse de fonctionner. Picacho copie le nouveau lien pour que vous l’envoyiez.

cloud-settings-link-new-copied = Nouveau lien copié. L’ancien ne fonctionne plus.

cloud-settings-link-changed = Lien modifié

cloud-settings-link-stop = Arrêter le partage

cloud-settings-link-stop-title = Arrêter de partager { $name } ?

cloud-settings-link-stop-body = Le lien cesse de fonctionner. Le fichier reste dans Tuta Drive.

cloud-settings-link-stopped = Lien arrêté
