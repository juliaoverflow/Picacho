# Picacho in French: a community translation of locales/en/encryption.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

encryption-never = Jamais

encryption-1-year = 1 an

encryption-years = { $n } ans

encryption-good = Valide

encryption-untrusted-no-trusted-authority-vouches-for = Non approuvé : aucune autorité approuvée ne garantit le certificat

encryption-weak-a-key-in-its-chain-is-too-short = Faible : une clé de sa chaîne de certificats est trop courte pour être fiable

encryption-unverified-the-message-doesnt-include-the = Non vérifié : le message n'inclut pas le certificat

encryption-revoked-the-certificate-was-withdrawn = Révoqué : le certificat a été retiré

encryption-bad-the-signature-doesnt-match = Invalide : la signature ne correspond pas

encryption-expired = expiré le { $date }

encryption-expires = expire le { $date }

encryption-your-key = votre clé

encryption-public-key = clé publique

encryption-revoked = révoquée

encryption-no-name = (sans nom)

encryption-revoked-2 = Révoquée

encryption-your-key-2 = Votre clé

encryption-found-automatically-checked-by-you = Trouvée automatiquement, vérifiée par vous

encryption-found-automatically-not-checked-compare-the = Trouvée automatiquement, non vérifiée : comparez l'empreinte avec son propriétaire

encryption-public-key-2 = Clé publique

encryption-remove-expiry = Supprimer l'expiration

encryption-renew = Renouveler…

encryption-show = Afficher

encryption-fingerprint = Empreinte

encryption-check = Vérifier…

encryption-remove = Supprimer

encryption-no-keys-yet = Aucune clé pour l'instant.

encryption-openpgp-keys = Clés OpenPGP

encryption-import-keys = Ajouter des clés

encryption-new-and-renewed-keys-expire = Les clés nouvelles et renouvelées expirent :

encryption-import-keys-2 = Importer des clés…

encryption-create-a-key = Créer une clé

encryption-share-your-public-key = Partager votre clé publique

encryption-save-public-keys = Enregistrer les clés publiques…

encryption-publish-on-keys-openpgp-org = Publier sur keys.openpgp.org

encryption-export-for-wkd = Exporter pour WKD…

encryption-publish-on-keyserver = Publier sur un serveur de clés…

encryption-ask-for-encrypted-replies = Demander des réponses chiffrées ({ $email })

encryption-find-keys = Rechercher des clés

encryption-looking = Recherche…

encryption-find-key = Rechercher la clé

encryption-import-certificates = Importer des certificats

encryption-your-own-p12-pfx-with-the = .p12 ou .pfx (avec la phrase secrète ci-dessus), .pem, .crt ou .cer.

encryption-import-certificates-2 = Importer des certificats…

encryption-signers = Signataires

encryption-certificates-in-this-message = Certificats de ce message

encryption-this-message-carries-certificates =
    { $count ->
        [one] Ce message contient { $count } certificat
       *[other] Ce message contient { $count } certificats
    }

encryption-imported-they-let-you-write-to = Une fois importés, ils vous permettent d'écrire chiffré à leurs propriétaires. Importer ne garantit rien : n'importe qui peut envoyer un certificat, et une signature faite avec l'un d'eux n'est approuvée que si une autorité approuvée par votre système l'a émis.

encryption-import-certificates-3 = Importer des certificats

encryption-revocation-lists-crl = Listes de révocation (CRL)

encryption-lists-of-withdrawn-certificates-as-your = Certificats retirés, avec lesquels vérifier les signatures (.crl ou .pem).

encryption-revocation-lists = Listes de révocation

encryption-revoked-3 = { $revoked } révoqués

encryption-an-unnamed-issuer = Un émetteur sans nom

encryption-add-revocation-lists = Ajouter des listes de révocation…

encryption-save-revocation-certificate = Enregistrer le certificat de révocation…

encryption-keep-it-somewhere-safe-away-from = Conservez-le en lieu sûr, loin de cet appareil. L'importer, ici ou dans n'importe quelle app, révoque définitivement cette clé : ne l'utilisez que si la clé est perdue ou si quelqu'un d'autre peut la détenir.

encryption-autocrypt-setup-message = Message de configuration Autocrypt

encryption-your-encryption-key-from-another-mail = Votre clé de chiffrement, depuis une autre app de messagerie

encryption-type-the-setup-code-that-app = Saisissez le code de configuration que cette app vous a montré (36 chiffres) pour utiliser la même clé ici.

encryption-import-key = Importer la clé

encryption-import = Importer

encryption-isnt-an-armored-key-file = { $path } n'est pas un fichier de clé au format ASCII.

encryption-imported-keys =
    { $n ->
        [one] { $n } clé importée
       *[other] { $n } clés importées
    }

encryption-your-key-from-the-other-app = Votre clé de l'autre app est prête à l'emploi

encryption-add-an-account-first-the-key = Ajoutez d'abord un compte : la clé est pour son adresse.

encryption-your-new-key-is-ready-save = Votre nouvelle clé est prête. Enregistrez votre clé publique pour la partager.

encryption-renewed-share-your-public-key-again = Renouvelée. Partagez de nouveau votre clé publique pour que les autres voient la nouvelle date.

encryption-the-fingerprints-match-the-key-is = Les empreintes correspondent : la clé est vérifiée

encryption-key-marked-as-checked = Clé marquée comme vérifiée

encryption-key-removed = Clé supprimée

encryption-public-key-saved = Clé publique enregistrée

encryption-revocation-certificate-saved-keep-it-somewhere = Certificat de révocation enregistré. Conservez-le en lieu sûr.

encryption-found-the-key-on-keys-openpgp = Clé trouvée sur keys.openpgp.org

encryption-enter-an-email-address-or-a = Saisissez une adresse e-mail ou l'empreinte d'une clé pour la rechercher.

encryption-no-key-was-found-for = Aucune clé n'a été trouvée pour { $email }.

encryption-found-the-key-for-on = Clé de { $email } trouvée sur { $label }

encryption-found-another-key-for-on = Une autre clé de { $email } a été trouvée sur { $label }. Elle remplace celle que vous aviez.

encryption-imported-certificates =
    { $n ->
        [one] { $n } certificat importé
       *[other] { $n } certificats importés
    }

encryption-without-an-email-address-an-authoritys =
    { $skipped ->
        [one] { $skipped } certificat sans adresse e-mail (celui d'une autorité) ignoré
       *[other] { $skipped } certificats sans adresse e-mail (ceux d'une autorité) ignorés
    }

encryption-imported-and-left-out = { $imported } ; { $left_out }

encryption-add = Ajouter

encryption-couldnt-be-added = { $path } n'a pas pu être ajouté.

encryption-added-revocation =
    { $n ->
        [one] { $n } liste de révocation ajoutée
       *[other] { $n } listes de révocation ajoutées
    }

encryption-revocation-list-removed = Liste de révocation supprimée

encryption-certificate-removed = Certificat supprimé

encryption-fingerprint-of = Empreinte de { $who }

encryption-your-fingerprint = Votre empreinte

encryption-check-2 = Vérifier { $who }

encryption-read-it-out-to-people-who = Lisez-la aux personnes qui vous écrivent chiffré, ou laissez-les scanner le code, afin qu'elles sachent que la clé qu'elles ont est bien la vôtre.

encryption-ask-them-for-their-fingerprint-in = Demandez-leur leur empreinte (en personne, lors d'un appel, ou ailleurs que dans ce courrier) et comparez. S'ils vous la collent, collez-la ci-dessous.

encryption-fingerprint-2 = Empreinte { $fingerprint }

encryption-qr-code-of-this-keys-fingerprint = Code QR de l'empreinte de cette clé

encryption-compare = Comparer

encryption-they-match-compared-in-person = Elles correspondent (comparées en personne)

encryption-no-certificates-yet = Aucun certificat pour l'instant.

encryption-expires-2 =
    { $who }, { $own ->
        [yes] votre certificat
       *[no] certificat
    }, expire le { $expires }

encryption-issued-by-expires = { $kind } · émis par { $issuer } · expire le { $expires }

encryption-s-mime-certificates = Certificats S/MIME

encryption-standard-v4 = Standard (v4)

encryption-modern-v6 = Moderne (v6)

encryption-post-quantum-keys-are-readable-by = Peu d'apps de messagerie savent déjà lire les clés post-quantiques.

encryption-post-quantum = Post-quantique

encryption-cant-encrypt-to-it = Chiffrement impossible : { $algorithm }

encryption-key-type = Type de clé :

encryption-modern-keys-arent-yet-readable-by = De nombreuses apps de messagerie ne savent pas encore lire les clés modernes.

encryption-out-of-date-since-add-a = périmée depuis le { $d } : ajoutez-en une plus récente

encryption-next-update = prochaine mise à jour le { $d }

encryption-your-certificate-2 = Votre certificat

encryption-certificate = Certificat

encryption-an-unnamed-issuer-2 = un émetteur sans nom

encryption-you-already-have-a-key-for = Vous avez déjà une clé pour { $email }.

encryption-no-key-with-that-fingerprint-was = Aucune clé avec cette empreinte n'a été trouvée.

encryption-the-key-found-couldnt-be-read = La clé trouvée n'a pas pu être lue.

encryption-you-already-have-a-key-for-2 = Vous avez déjà une clé pour { $email } que vous avez importée vous-même.

encryption-found-key-isnt-the-checked-one = La clé trouvée pour { $email } n'est pas celle que vous avez, qui est vérifiée. Si la sienne a changé, supprimez d'abord l'ancienne.

encryption-found-key-is-no-use = La clé trouvée pour { $email } ne permet pas de chiffrer : celle que vous avez reste.

encryption-found-key-is-gnupgs = Peu d’applications à part GnuPG lisent la clé trouvée pour { $email } : celle que vous avez reste.

encryption-from-autocrypt = Via Autocrypt

encryption-reset-autocrypt = Réinitialiser Autocrypt

encryption-reset-autocrypt-for = Réinitialiser Autocrypt pour quelqu'un

encryption-reset-autocrypt-caption = Oublie ce que les en-têtes Autocrypt de son courrier ont appris à Picacho : s'il préfère le courrier chiffré, et une clé que seul Autocrypt a fournie. Les clés que vous avez importées, trouvées sur son domaine ou sur un serveur de clés, ou vérifiées, sont conservées. Son prochain message repart de zéro.

encryption-enter-an-email-address-to-reset = Saisissez l'adresse e-mail dont l'état Autocrypt doit être réinitialisé.

encryption-autocrypt-reset = Autocrypt réinitialisé pour { $email }

encryption-autocrypt-nothing-to-reset = Autocrypt n'avait rien appris de { $email }
