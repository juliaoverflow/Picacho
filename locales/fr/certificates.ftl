# Picacho in French: a community translation of locales/en/certificates.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

## Lecture des certificats

trust-not-a-certificate = Ce n'est pas un certificat que Picacho peut lire.

trust-no-certificates-in-file = Aucun certificat n'a été trouvé dans ce fichier (PEM, DER ou PKCS#7).

trust-too-many-in-file = Un fichier peut contenir au plus { $n } certificats.

trust-file-too-large = { $file } est trop volumineux pour être un fichier de certificat.

trust-not-an-authority = « { $name } » n'est pas une autorité de certification. Pour accepter le certificat propre à un serveur, examinez le serveur ci-dessous et approuvez son certificat.

trust-authority-expired = « { $name } » a expiré, il ne peut donc garantir rien du tout.

trust-too-many-authorities = Picacho approuve au plus { $n } autorités qui lui sont propres.

trust-too-many-exceptions = Picacho conserve au plus { $n } exceptions de serveur.

trust-invalid-host = Saisissez le nom ou l'adresse IP du serveur.

trust-invalid-port = Saisissez un port entre 1 et 65535.

## Connexion

trust-hint-settings = pour l'approuver, voir Réglages → Réseau → Certificats

trust-exception-mismatch = { $host }:{ $port } a présenté un certificat différent de celui que vous aviez approuvé pour lui (SHA-256 { $found }). Si le certificat du serveur a été remplacé, examinez-le à nouveau dans Réglages → Réseau → Certificats.

trust-exception-unverifiable-with-client-certificate = Votre certificat client n'est envoyé qu'à un serveur vérifié au préalable, et le certificat de { $host }, approuvé par une exception, ne peut pas être vérifié seul (il est expiré, ou non auto-signé) ; connexion non établie. Demandez un certificat vérifiable, ou ajoutez l'autorité qui l'a émis dans Réglages → Réseau → Certificats.

trust-no-certificate = Le serveur n'a présenté aucun certificat.
trust-encrypted-hello-refused = { $host } a refusé la connexion qui masque son nom (Encrypted Client Hello).

trust-certificate-changed = { $host } a présenté un certificat différent lors d'une deuxième connexion ; réessayez

trust-unknown-destination = Picacho n'a pas pu déterminer à quel serveur cette connexion est destinée

trust-handshake-failed = La connexion sécurisée n'a pas pu être établie : { $error }

trust-starttls-refused = Le serveur n'a pas démarré le chiffrement : { $said }

trust-starttls-garbled = La réponse du serveur avant le chiffrement n'est pas une réponse que Picacho comprend.

trust-data-before-tls = Le serveur a envoyé des données inattendues avant le début du chiffrement.

## Comment un serveur est joint

trust-upgrade = Chiffrement

trust-upgrade-none = TLS

trust-upgrade-imap = IMAP STARTTLS

trust-upgrade-pop = POP3 STLS

trust-upgrade-smtp = SMTP STARTTLS

trust-upgrade-sieve = Sieve STARTTLS

trust-upgrade-ldap = LDAP StartTLS

## Ce qui ne va pas avec un certificat

trust-problem-expired = Le certificat a expiré.

trust-problem-not-yet-valid = Le certificat n'est pas encore valide.

trust-problem-self-signed = Le certificat se garantit lui-même (auto-signé) ; aucune autorité approuvée ne le garantit.

trust-problem-unknown-issuer = Le certificat a été émis par une autorité qui n'est pas approuvée, ou le serveur n'a pas envoyé les autorités intermédiaires.

trust-problem-name-mismatch = Le certificat est établi pour d'autres noms que celui de ce serveur.

trust-problem-other = Le certificat n'est pas vérifiable : { $error }

## Réglages

trust-authorities = Autorités de certification

trust-authorities-explained = Les autorités que Picacho approuve en plus de celles du système, comme la racine de votre entreprise. Chacune peut être approuvée pour les connexions aux serveurs, pour les signatures S/MIME, ou les deux. Le magasin d'approbation du système n'est pas modifié.

trust-no-authorities = Aucune : Picacho approuve les autorités que le système approuve.

trust-add-authority = Ajouter une autorité…

trust-authority-caption = Émis par { $issuer } · jusqu'au { $until } · { $fingerprint }…

trust-for-connections = Connexions

trust-for-smime = S/MIME

trust-show-details = Détails

trust-hide-details = Masquer les détails

trust-remove = Retirer

trust-remove-authority-title = Ne plus approuver cette autorité ?

trust-remove-authority-body = Les serveurs et signataires S/MIME garantis uniquement par « { $name } » ne seront plus approuvés.

trust-authorities-added =
    { $n ->
        [0] Ces autorités étaient déjà approuvées.
        [one] Une autorité approuvée.
       *[other] { $n } autorités approuvées.
    }

trust-authority-added = « { $name } » est approuvée comme autorité.

trust-authority-removed = L'autorité n'est plus approuvée.

trust-saved = Enregistré.

trust-saving = Enregistrement…

trust-exceptions = Exceptions de serveur

trust-exceptions-explained = Les serveurs dont Picacho accepte le certificat bien qu'il ne soit pas vérifiable, comme un certificat auto-signé. Chaque exception vaut pour un serveur et un port, et pour ce certificat précis : si le serveur en présente un autre, Picacho refuse de se connecter.

trust-no-exceptions = Aucune.

trust-exception-caption = { $name } · jusqu'au { $until } · SHA-256 { $fingerprint }

trust-remove-exception-title = Retirer cette exception ?

trust-remove-exception-body = Picacho vérifiera de nouveau le certificat de { $host }:{ $port } comme d'habitude.

trust-exception-added = Picacho accepte ce certificat pour { $host }:{ $port }.

trust-exception-removed = L'exception a été retirée.

trust-examine-title = Examiner le certificat d'un serveur

trust-recent-explained = Récemment refusés à cause de leur certificat :

trust-examine-explained = Voyez quel certificat un serveur présente et pourquoi il n'est pas approuvé, avant de l'approuver. Rien n'est envoyé au serveur en dehors de ce qu'il faut pour démarrer le chiffrement.

trust-host = Serveur

trust-host-placeholder = mail.example.com

trust-port = Port

trust-examine = Examiner

trust-examining = Connexion…

trust-dismiss = Ignorer

trust-close = Fermer

trust-accepted-verified = Picacho approuve ce certificat : il est vérifié.

trust-accepted-exception = Picacho accepte ce certificat : vous avez fait une exception pour lui.

trust-refused = Picacho n'approuve pas ce certificat : { $error }

trust-chain = Émis via : { $names }

trust-this-certificate = Approuver ce certificat pour ce serveur

trust-its-authority = Approuver son autorité, « { $name } »

trust-before-trusting = N'approuvez qu'un certificat dont l'administrateur du serveur vous a confirmé l'empreinte SHA-256. Sinon, quelqu'un sur le réseau se fait peut-être passer pour le serveur afin de lire votre courrier et votre mot de passe.

trust-subject = Délivré à

trust-issuer = Délivré par

trust-names = Noms

trust-valid = Valide

trust-valid-range = du { $from } au { $until }

trust-serial = Numéro de série

trust-and-more = , et { $n } autres

trust-managed-connections = Approuvé par votre organisation pour les connexions

trust-managed-smime = Approuvé par votre organisation pour S/MIME

trust-managed-both = Approuvé par votre organisation pour les connexions et S/MIME

trust-dane-mismatch = { $host }:{ $port } a présenté un certificat que ses enregistrements DANE ne mentionnent pas ; connexion refusée.

trust-dane-records-bogus = Les enregistrements DANE de { $host }:{ $port } ont échoué aux vérifications DNSSEC ; connexion refusée.
