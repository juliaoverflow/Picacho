# Picacho in French: a community translation of locales/en/patch-series.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

patch-series-title = Envoyer des correctifs

patch-series-palette = Envoyer des correctifs…

patch-series-palette-keywords = git send-email format-patch correctif patch série lettre de présentation

patch-series-explained = Chaque correctif part dans un message à lui, numéroté et rangé sous le premier, comme git send-email les envoie.

patch-series-choose-files = Choisir des fichiers de correctifs…

patch-series-choose-repository = Choisir un dépôt…

patch-series-choose-repository-first = Choisissez d'abord un dépôt.

patch-series-range = Commits

patch-series-range-placeholder = origin/main.. ou -3

patch-series-load = Charger

patch-series-reading = Lecture des correctifs…

patch-series-from = De { $address }

patch-series-to = À

patch-series-to-placeholder = Adresses, séparées par des virgules

patch-series-cc = Cc

patch-series-cc-placeholder = Adresses, séparées par des virgules

patch-series-answer = En réponse à « { $subject } »

patch-series-answer-caption = Range la série sous ce message, comme la lettre de présentation de la version précédente.

patch-series-prefix = Préfixe

patch-series-version = Version

patch-series-cover = Lettre de présentation

patch-series-cover-caption = Envoyée en premier, elle présente la série.

patch-series-cover-subject = Objet de la lettre de présentation

patch-series-cover-placeholder = Ce que fait la série, et pourquoi

patch-series-count =
    { $count ->
        [one] { $count } correctif
       *[other] { $count } correctifs
    }

patch-series-send =
    { $count ->
        [one] Envoyer
       *[other] Envoyer { $count } messages
    }

patch-series-sending = Envoi…

patch-series-sent =
    { $count ->
        [one] Correctif envoyé.
       *[other] { $count } messages envoyés.
    }

patch-series-stopped =
    { $sent ->
        [0] Rien n'a été envoyé : { $error }
       *[other] Arrêté après { $sent } sur { $count } : { $error }
    }

patch-series-no-account = Ajoutez un compte depuis lequel envoyer des correctifs.

patch-series-nothing-to-send = Choisissez d'abord les correctifs à envoyer.

patch-series-add-recipient = Ajoutez au moins une adresse dans À.

patch-series-version-invalid = La version doit être un nombre à partir de 1.

patch-series-cover-needs-subject = Donnez un objet à la lettre de présentation.

patch-series-not-a-patch = Ce ne sont pas des correctifs de git format-patch.

patch-series-file-not-a-patch = { $name } n'est pas un correctif de git format-patch.

patch-series-not-utf8 = Les correctifs ne sont pas du texte UTF-8.

patch-series-file-not-utf8 = { $name } n'est pas du texte UTF-8.

patch-series-cant-read = Impossible de lire { $name }.

patch-series-too-large = Les correctifs sont trop volumineux pour être envoyés.

patch-series-too-many = Une série peut compter au plus { $most } correctifs.

patch-series-range-invalid = Saisissez les commits comme Git les accepte, par exemple origin/main.. ou -3.

patch-series-range-empty = Il n'y a aucun commit dans cette plage.

patch-series-not-a-repository = Impossible d'ouvrir ce dossier.

patch-series-no-git = Git n'est pas installé, ou Picacho ne le trouve pas.

patch-series-git-failed = Impossible de lancer Git.

patch-series-git-too-long = Git a mis trop de temps et a été arrêté.

patch-series-git-said = Git n'a pas pu écrire les correctifs : { $error }

patch-series-sending-soon =
    { $count ->
        [one] Envoi du correctif…
       *[other] Envoi de { $count } messages…
    }

patch-series-canceled = Correctifs non envoyés.

patch-series-send-rest =
    { $count ->
        [one] Envoyer le dernier
       *[other] Envoyer les { $count } autres
    }

patch-series-partly-sent = { $sent } sur { $count } sont partis. Envoyer continue avec le reste tel qu'il a été préparé, dans le même fil.

patch-series-sign = Signer chaque correctif

patch-series-sign-caption = Signé avec votre clé OpenPGP ou votre certificat S/MIME, dans une pièce jointe que git am ignore.
