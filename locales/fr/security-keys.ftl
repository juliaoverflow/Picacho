# Picacho in French: a community translation of locales/en/security-keys.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

security-keys-no-reader = Aucun lecteur de cartes à puce ni clé de sécurité n'est connecté.

security-keys-no-pcsc-service = Le service de cartes à puce ne s'exécute pas (pcscd sous Linux).

security-keys-no-card-in-reader = Il n'y a aucune carte dans le lecteur.

security-keys-pcsc-error = Le service de cartes à puce a répondu { $code }.

security-keys-no-pcsc-library = Le service de cartes à puce n'est pas installé ({ $error }). Sous Linux, installez pcsc-lite et démarrez pcscd ; dans un Flatpak, Picacho doit y avoir accès.

security-keys-not-on-this-device = Les clés de sécurité USB ne sont pas disponibles sur cet appareil.

security-keys-no-pinpad = Les lecteurs dotés de leur propre clavier PIN ne sont pas pris en charge.

security-keys-insert-the-card = Connectez la clé de sécurité { $ident }.

security-keys-insert-the-token = Connectez la clé de sécurité ou insérez la carte à puce.

security-keys-enter-the-pin = Saisissez le code PIN de la clé de sécurité.

security-keys-wrong-pin =
    { $tries ->
        [0] Le code PIN est incorrect, et la clé l'a bloqué. Débloquez-le avec son PUK ou son code PIN administrateur.
        [one] Le code PIN est incorrect. Il reste un essai avant que la clé le bloque.
       *[other] Le code PIN est incorrect. Il reste { $tries } essais avant que la clé le bloque.
    }

security-keys-the-card-refused-the-pin = La clé de sécurité a refusé le code PIN. Déverrouillez-la de nouveau.

security-keys-the-token-refused-the-pin = Le code PIN est incorrect. Chaque essai erroné compte pour son blocage.

security-keys-the-pin-is-blocked = Le code PIN est bloqué. Débloquez-le avec les outils propres à la clé.

security-keys-unlock-to-use = Déverrouillez la clé de sécurité { $name } pour l'utiliser.

security-keys-the-card-doesnt-sign = Cette clé de sécurité n'a pas de clé de signature.

security-keys-the-card-holds-another-key = La clé de sécurité contient une autre clé que celle ajoutée. Retirez-la et ajoutez-la de nouveau.

security-keys-the-certificate-isnt-the-cards = Ce certificat ne correspond pas aux clés de cette clé de sécurité.

security-keys-no-module-there = Il n'y a aucun module PKCS#11 à { $path }.

security-keys-module-wont-load = Le module PKCS#11 n'a pas pu être chargé : { $error }

security-keys-no-identity-on-the-token = La clé de sécurité ne contient aucun certificat S/MIME pour une adresse e-mail avec sa clé privée.

security-keys-the-key-isnt-on-the-token = La clé privée n'est plus sur la clé de sécurité.

security-keys-paste-the-certificate = Picacho n'a pas trouvé le certificat de cette clé (sa clé publique) ici, à l'URL de la clé ou sur keys.openpgp.org. Importez-le avec Importer des clés (exporté depuis GnuPG ou l'app de votre clé), puis ajoutez de nouveau la clé de sécurité.

security-keys-no-longer-added = Cette clé de sécurité n'est plus ajoutée.

security-keys-title = Clés de sécurité

security-keys-none-yet = Aucune clé de sécurité pour l'instant. Vos clés sur une YubiKey, une Nitrokey ou une carte à puce signent et déchiffrent sur place, et ne la quittent jamais.

security-keys-pin = Code PIN

security-keys-pin-caption = Le code PIN de la clé de sécurité, pour la déverrouiller ou l'ajouter. Il n'est conservé qu'en mémoire, jusqu'à 30 minutes d'inutilisation ou au verrouillage de Picacho ; les codes PIN erronés comptent pour le blocage de la clé.

security-keys-pin-placeholder = Code PIN

security-keys-openpgp-cards = Cartes OpenPGP

security-keys-openpgp-cards-caption = YubiKey, Nitrokey, Gnuk et autres cartes OpenPGP, via le service de cartes à puce. Le certificat de votre clé est recherché ici, à l'URL de la carte ou sur keys.openpgp.org.

security-keys-find-cards = Rechercher des clés de sécurité

security-keys-looking = Recherche…

security-keys-no-new-cards = Aucune carte OpenPGP non encore ajoutée n'est connectée.

security-keys-card-facts =
    { $ident } · { $tries ->
        [one] 1 essai de code PIN restant
       *[other] { $tries } essais de code PIN restants
    }

security-keys-add = Ajouter

security-keys-added = { $name } a été ajouté

security-keys-pkcs11 = Jetons PKCS#11 (S/MIME)

security-keys-pkcs11-caption = Un module PKCS#11, comme celui d'OpenSC ou ykcs11 de Yubico, donne accès aux certificats S/MIME d'une carte à puce ou du PIV d'une YubiKey.

security-keys-pkcs11-found = Un module PKCS#11, comme celui d'OpenSC ou ykcs11 de Yubico, donne accès aux certificats S/MIME d'une carte à puce ou du PIV d'une YubiKey. Trouvés ici : { $modules }

security-keys-module-placeholder = Chemin du module PKCS#11

security-keys-add-from-token = Ajouter les certificats

security-keys-certificates-added =
    { $count ->
        [one] 1 certificat a été ajouté
       *[other] { $count } certificats ont été ajoutés
    }

security-keys-kind-openpgp = Carte OpenPGP

security-keys-kind-smime = Jeton S/MIME

security-keys-locked = Verrouillée

security-keys-unlocked = Déverrouillée

security-keys-unlock = Déverrouiller

security-keys-unlock-named = Déverrouiller { $name }

security-keys-lock = Verrouiller

security-keys-remove = Retirer

security-keys-message-needs-key = Ce message est chiffré pour votre clé de sécurité. Saisissez son code PIN pour le lire.

security-keys-on-key = Sur { $name }

security-keys-piv-pin-length = Un code PIN PIV compte de 6 à 8 caractères. Il n'a pas été envoyé : aucun essai n'a donc été utilisé.

security-keys-piv-card-refused = La carte PIV a refusé l'opération ({ $code }).

security-keys-piv-unsupported-key = La clé de la carte PIV est d'un type que S/MIME ne peut pas utiliser ici (RSA de 1024 à 4096 bits, ou EC P-256 ou P-384).

security-keys-piv-yubikey = YubiKey { $serial }

security-keys-piv-card = Carte PIV { $serial }

security-keys-already-added = Les certificats des clés de sécurité connectées sont déjà ajoutés. Pour ajouter une autre clé, connectez-la.

security-keys-no-answer = La clé de sécurité ne répond plus.

security-keys-connection-lost = La connexion à la clé de sécurité a été perdue. Reconnectez-la.

security-keys-reader-error = Le lecteur de cartes a signalé une erreur ({ $code }).

security-keys-reader-unsupported = Ce lecteur de cartes n'est pas pris en charge. Les clés de sécurité comme YubiKey ou Nitrokey le sont.

security-keys-busy = La clé de sécurité est occupée. Réessayez.

security-keys-cancelled = Annulé.

security-keys-hold-to-device = Approchez votre clé de sécurité du haut de votre iPhone.

security-keys-none-found = Aucune clé de sécurité trouvée. Approchez-la du téléphone ou branchez-la, puis réessayez.

security-keys-none-found-nfc-off = Aucune clé de sécurité trouvée. Branchez-la, ou activez le NFC et approchez-la du téléphone.

security-keys-waiting-hold = Posez la clé de sécurité à plat au dos du téléphone, ou branchez-la.

security-keys-waiting-plug-in = Branchez votre clé de sécurité.

security-keys-cancel = Annuler

security-keys-openpgp-cards-caption-phone = YubiKey, Nitrokey et autres cartes OpenPGP, branchées ou approchées du téléphone. Le certificat de votre clé est cherché ici, à l'URL de la carte ou sur keys.openpgp.org.

security-keys-piv = Certificats S/MIME (PIV)

security-keys-piv-caption-phone = Certificats S/MIME sur le PIV d'une YubiKey ou une autre carte PIV, branchée ou approchée du téléphone.

security-keys-read-with-key = Lire avec la clé de sécurité

security-keys-message-needs-tap = Ce message est chiffré pour votre clé de sécurité. Branchez-la ou approchez-la du téléphone pour le lire.
