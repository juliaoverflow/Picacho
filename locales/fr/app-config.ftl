# Picacho in French: a community translation of locales/en/app-config.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

developer-title = Développeur

app-config-title = Configuration

app-config-explained = Enregistrements de connexion, serveurs et clés de service qui sont généralement intégrés à la compilation de Picacho (depuis .env). Chaque champ part de la valeur de la compilation, ou de celle de l'environnement lorsque Picacho la lit ; ce que vous enregistrez ici est utilisé à la place, et « Utiliser la valeur par défaut » y revient.

app-config-applies = Les nouvelles connexions et requêtes utilisent immédiatement ce qui est enregistré. Les comptes déjà ajoutés gardent l'enregistrement avec lequel ils se sont connectés, jusqu'à leur prochaine connexion.

app-config-secrets = Ce qui est enregistré ici est conservé dans le trousseau du système, pas dans la base de données de Picacho, et n'est pas inclus dans les sauvegardes.

## Modifié hors de Picacho

app-config-outside-notice = La configuration développeur a été modifiée en dehors de Picacho. Elle n'est pas utilisée tant que vous ne l'avez pas examinée dans Réglages → Développeur.

app-config-outside-warning = La configuration développeur du trousseau a été modifiée en dehors de Picacho. Tant que vous n'avez pas choisi, Picacho utilise les valeurs par défaut. N'utilisez ces valeurs que si vous les avez modifiées vous-même : elles déterminent où sont envoyés les connexions, les jetons et le courrier.

app-config-outside-removed = La configuration enregistrée a été supprimée du trousseau.

app-config-outside-empty = (vide)

app-config-outside-accept = Utiliser ces valeurs

app-config-outside-discard = Abandonner

## Groupes

app-config-group-google = Google

app-config-group-microsoft = Microsoft

app-config-group-fastmail = Fastmail

app-config-group-dropbox = Dropbox (pièces jointes volumineuses)

app-config-group-pinal = Pinal

app-config-group-push-relay = Relais push (auto-hébergé)

app-config-group-proton = Proton Mail

app-config-group-proton-push = Notifications push Proton

app-config-group-proton-pass = Proton Pass

app-config-group-firebase = Firebase (push Proton)

app-config-group-translation = Services de traduction

app-config-group-local-ai = Modèles d'IA locale

## Valeurs

app-config-google-client-id = ID client OAuth

app-config-google-client-secret = Secret client OAuth

app-config-microsoft-client-id = ID de l'application (client) Entra

app-config-fastmail-client-id = ID client OAuth

app-config-dropbox-app-key = Clé de l'application

app-config-pinal-accounts = Serveur Pinal Accounts

app-config-pinal-client-id = ID client OAuth

app-config-pinal-mail-domains = Domaines de messagerie (séparés par des virgules)

app-config-pinal-imap = Serveur IMAP (hôte:port)

app-config-pinal-smtp = Serveur SMTP (hôte:port)

app-config-pinal-mail-api = API de messagerie pour le courrier à accès zéro (adresse)

app-config-push-relay = Relais push pour les notifications instantanées (adresse)

app-config-proton-app-token = Jeton du nom de l'application

app-config-proton-app-version = Version de l'application

app-config-proton-app-platform = Plateforme forcée

app-config-proton-push-app-token = Jeton du nom de l'application

app-config-proton-push-app-version = Version de l'application

app-config-proton-push-app-platform = Plateforme

app-config-proton-pass-app-token = Jeton du nom de l'application

app-config-proton-pass-app-version = Version de l'application

app-config-proton-pass-app-platform = Plateforme

app-config-fcm-api-key = Clé d'API Web

app-config-fcm-app-id = ID de l'application Android

app-config-fcm-project-id = ID du projet

app-config-fcm-sender-id = ID de l'expéditeur (numéro du projet)

app-config-fcm-package = Nom du package Android

app-config-fcm-cert-sha1 = SHA-1 du certificat de signature

app-config-fcm-vapid-key = Clé VAPID du push Web

app-config-deepl-api-key = Clé d'API DeepL

app-config-libretranslate-api-key = Clé d'API LibreTranslate (inutile pour votre propre serveur sans clés)

app-config-libretranslate-url = Serveur LibreTranslate

app-config-models-url = Télécharger les modèles depuis (vérifiés comme les fichiers publiés)

app-config-local-models = Dossier de modèles non publiés

app-config-local-fonts = Dossier de polices d'emoji non publiées

## D'où vient chaque valeur

app-config-source-default = { $variable } · par défaut

app-config-source-default-none = { $variable } · non définie

app-config-source-fallback = { $variable } · non définie, donc { $fallback }

app-config-source-settings = { $variable } · définie ici

app-config-source-off = { $variable } · désactivée ici

app-config-use-default = Utiliser la valeur par défaut

## Enregistrement

app-config-save = Enregistrer

app-config-saving = Enregistrement…

app-config-saved = Configuration enregistrée

app-config-unchanged = Rien n'a changé

app-config-invalid-text = ne peut pas contenir de sauts de ligne ni d'autres caractères de contrôle.

app-config-invalid-url = n'est pas une adresse http ou https.

app-config-invalid-dropbox-app-key = n'est pas une clé d'application Dropbox (lettres et chiffres).

app-config-invalid-server = n'est pas un hôte et un port, comme mail.example.com:993.

app-config-invalid-push-relay = n'est pas une adresse https sans rien après l'hôte (http uniquement pour cet appareil).

app-config-invalid-libretranslate-url = n'est pas une adresse https (http uniquement pour cet ordinateur), ou contient un nom d'utilisateur, un mot de passe, une requête ou un fragment.

app-config-unknown = n'est pas une valeur que les Réglages définissent.

## Développeur : diagnostics

developer-diagnostics-title = Diagnostics

developer-diagnostics = Résumé des diagnostics

developer-diagnostics-caption = La version, la compilation et la plateforme de Picacho, et l'origine de chaque valeur de configuration, sans les valeurs, adresses ni dossiers : à coller dans un rapport de bogue.

developer-copy-diagnostics = Copier

developer-diagnostics-copied = Diagnostics copiés

developer-logs = Journaux

developer-logs-caption = Les dernières lignes écrites par la fenêtre et le processus d'arrière-plan. Les journaux ne sont conservés que lorsque Picacho n'est pas lancé depuis un terminal.

developer-refresh-logs = Actualiser

developer-open-folder = Ouvrir

developer-log-none = Aucun journal pour l'instant.

developer-log-empty = Le journal est vide.

developer-couldnt-open-folder = Impossible d'ouvrir le dossier : { $error }

## Développeur : emplacements des données

developer-locations-title = Emplacements des données

developer-location-data = Données (comptes, cache du courrier, base de données)

developer-location-settings = Réglages (settings.json, raccourcis, thèmes)

developer-location-state = État des fenêtres (state.json)

developer-location-cache = Cache (peut être supprimé sans risque)

developer-location-models = Modèles d'IA locale

developer-location-logs = Journaux

developer-location-profiles = Autres profils

developer-location-keychain = Service de trousseau

developer-location-keychain-caption = Les mots de passe, les jetons et la configuration développeur sont conservés dans le trousseau du système sous ce nom.

## Développeur : aperçu de la disposition téléphone

developer-preview-title = Aperçu de la disposition téléphone

developer-preview = Afficher la disposition téléphone

developer-preview-caption-set = Choisi ici. Prend effet au prochain lancement de Picacho.

developer-preview-caption-env-on = Activé par défaut (PICACHO_MOBILE). Prend effet au prochain lancement de Picacho.

developer-preview-caption-env-off = Désactivé par défaut (PICACHO_MOBILE). Prend effet au prochain lancement de Picacho.

developer-preview-top = Marge en haut (points)

developer-preview-bottom = Marge en bas (points)

developer-preview-inset-caption = Vide : { $points }, la valeur par défaut.

developer-preview-saved = Enregistré. Prend effet au prochain lancement de Picacho.

developer-preview-bad-inset = Les marges du haut et du bas doivent chacune être un nombre de points de 0 à 200.

## Développeur : sous-onglets

developer-tab-general = Général

developer-tab-logs = Journaux

developer-logs-title = Journaux

app-config-group-tuta = Tuta Mail
app-config-tuta-client-version = Version du client
app-config-tuta-client-name = Nom du client
app-config-tuta-platform = Plateforme imposée
app-config-tuta-api = Serveur de l'API
app-config-tuta-mail-namespace = Espace de noms du courrier
app-config-tuta-system-sender = Expéditeur système
app-config-invalid-mail-namespace = ne contient pas que des minuscules.
app-config-invalid-address = n'est pas une adresse e-mail.
app-config-invalid-tuta-platform = n'est pas linux, macos, windows, android, ios ou web.
