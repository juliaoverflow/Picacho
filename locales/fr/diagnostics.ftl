# Picacho in French: a community translation of locales/en/diagnostics.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

diagnostics-title = Diagnostic de synchronisation
diagnostics-intro = Comment se sont passées les connexions de Picacho aux serveurs de chaque compte : ce que les serveurs disent savoir faire (et les RFC qui le définissent), comment les connexions ont été sécurisées et comment se sont passées les synchronisations récentes.
diagnostics-no-accounts = Ajoutez un compte pour voir son diagnostic.
diagnostics-loading = Chargement…
diagnostics-refresh = Actualiser
diagnostics-copy-summary = Copier le résumé
diagnostics-summary-copied = Résumé copié, sans mots de passe, jetons ni vos adresses
diagnostics-overview = Vue d’ensemble
diagnostics-provider = Fournisseur
diagnostics-sign-in = Connexion
diagnostics-sign-in-password = Mot de passe
diagnostics-sign-in-oauth = Connexion dans le navigateur (OAuth)
diagnostics-sign-in-kerberos = Kerberos
diagnostics-sign-in-certificate = Certificat client
diagnostics-sign-in-app-password = Mot de passe d’application
diagnostics-last-success = Dernière synchronisation réussie
diagnostics-never = Jamais
diagnostics-last-error = Dernière erreur
diagnostics-none = Aucune
diagnostics-runs = Synchronisations et envois récents
diagnostics-failures = Échecs
diagnostics-failing-now = Échecs consécutifs
diagnostics-median = Durée habituelle de synchronisation
diagnostics-slowest = Synchronisation la plus lente
diagnostics-servers = Serveurs
diagnostics-role-incoming = Courrier entrant
diagnostics-role-outgoing = Courrier sortant
diagnostics-role-api = API de messagerie
diagnostics-role-identity = Courrier sortant pour { $address }
diagnostics-role-other = Également contacté
diagnostics-security-tls = TLS
diagnostics-security-starttls = STARTTLS
diagnostics-last-connection = Dernière connexion
diagnostics-not-connected-yet = Aucune connexion vue pour l’instant. Elle sera enregistrée à la prochaine connexion de Picacho.
diagnostics-handshake-failed = La négociation TLS a échoué : { $error }
diagnostics-verified = Certificat vérifié
diagnostics-by-exception = Accepté par une exception de certificat
diagnostics-client-certificate = Votre certificat client a été présenté
diagnostics-seen = Vu le { $when }
diagnostics-certificate = Certificat
diagnostics-issued-by = Émis par { $issuer }
diagnostics-valid-until = Valide jusqu’au { $date }
diagnostics-expired = Expiré le { $date }
diagnostics-capabilities = Capacités
diagnostics-not-heard-yet = Pas encore connues. Elles seront enregistrées à la prochaine connexion de Picacho.
diagnostics-sasl = Méthodes de connexion proposées
diagnostics-detail-greeting = Message d’accueil
diagnostics-detail-before-sign-in = Avant la connexion seulement
diagnostics-detail-software = Logiciel du serveur
diagnostics-detail-push = Notifications push
diagnostics-recent-syncs = Synchronisations récentes
diagnostics-no-runs = Aucune synchronisation enregistrée pour l’instant.
diagnostics-run-sync = Synchronisation
diagnostics-run-send = Envoi
diagnostics-run-ok = Terminé
diagnostics-run-retried = essayé deux fois
diagnostics-checks = Vérifications de sécurité
diagnostics-checks-caption = Se connecte à chaque serveur pour examiner son TLS et son certificat, et interroge le DNS sur ses enregistrements DANE et sur les enregistrements MX, MTA-STS et TLS-RPT du domaine de votre adresse. Rien n’est envoyé au-delà du nécessaire : ni mot de passe, ni courrier.
diagnostics-run-checks = Vérifier
diagnostics-checking = Vérification…
diagnostics-checked-at = Vérifié le { $when }
diagnostics-refused = Refusé : { $error }
diagnostics-problems = Problèmes
diagnostics-chain = Certificats présentés par le serveur
diagnostics-dnssec-secure = Signé avec DNSSEC
diagnostics-dnssec-insecure = Non signé avec DNSSEC
diagnostics-dnssec-bogus = La validation DNSSEC a échoué
diagnostics-dane-none = Aucun enregistrement TLSA
diagnostics-dane-unsigned = Des enregistrements TLSA, mais non signés avec DNSSEC : ils ne comptent pas
diagnostics-dane-bogus = Les enregistrements TLSA échouent à la validation DNSSEC
diagnostics-dane-matched = Correspond au certificat du serveur ({ $record })
diagnostics-dane-mismatch = Aucun enregistrement TLSA ne correspond au certificat du serveur
diagnostics-dane-unusable = Aucun des enregistrements TLSA n’est d’un type défini par DANE
diagnostics-dane-not-compared = Le certificat du serveur n’a pas pu être vu pour la comparaison
diagnostics-domain = Domaine de messagerie { $domain }
diagnostics-domain-caption = Comment les autres serveurs vous livrent le courrier.
diagnostics-mx = Serveurs de messagerie (MX)
diagnostics-mx-none = Aucun enregistrement MX
diagnostics-mta-sts-none = Aucune politique MTA-STS publiée
diagnostics-mta-sts-no-policy = L’enregistrement MTA-STS est publié, mais sa politique est introuvable
diagnostics-mta-sts-enforce = Appliquée
diagnostics-mta-sts-testing = En test uniquement
diagnostics-mta-sts-off = Désactivée
diagnostics-mta-sts-covers-all = La politique nomme tous les hôtes MX
diagnostics-mta-sts-uncovered = La politique ne nomme pas ces hôtes MX : { $hosts }
diagnostics-tls-rpt-none = Ne demande aucun rapport TLS
diagnostics-mx-dane-usable = Protégé par DANE
diagnostics-mx-dane-none = Aucun enregistrement DANE utilisable
diagnostics-rejections = Certificats refusés récemment
diagnostics-export-title = Paquet de diagnostic
diagnostics-export-caption = Un fichier ZIP à joindre à un rapport de bogue : ce que cette page montre pour chaque compte, les vérifications effectuées et les messages du journal de Picacho. Les mots de passe, jetons, vos adresses et noms, les noms de vos dossiers et tout le courrier en sont exclus.
diagnostics-export = Exporter le paquet de diagnostic expurgé
diagnostics-exported = Paquet de diagnostic enregistré
diagnostics-clear-title = Effacer le diagnostic enregistré
diagnostics-clear-caption = Oublie les synchronisations enregistrées de chaque compte et ce qui a été appris de leurs serveurs. Les synchronisations suivantes seront de nouveau enregistrées.
diagnostics-clear-body = Les synchronisations enregistrées de chaque compte, leurs erreurs et ce qui a été appris de ses serveurs sont oubliés. Votre courrier et vos réglages ne changent pas.
diagnostics-clear = Effacer
diagnostics-cleared = Diagnostic enregistré effacé

diagnostics-health-mx-null = N’accepte aucun courrier (MX nul)
diagnostics-health-spf-none = Aucun enregistrement SPF : les destinataires ne peuvent pas savoir quels serveurs peuvent envoyer au nom de ce domaine
diagnostics-health-spf-lookups-ok = Requêtes DNS : { $n } sur les 10 que suivent les destinataires
diagnostics-health-spf-lookups = Requêtes DNS : { $n } ; les destinataires en suivent 10 et considèrent le reste en échec
diagnostics-health-spf-neutral-all = Se termine par « ?all » : le courrier d’autres serveurs est neutre, pas en échec
diagnostics-health-spf-several = Plusieurs enregistrements SPF : les destinataires les considèrent tous en échec
diagnostics-health-spf-ptr = Utilise « ptr », sur lequel les destinataires sont priés de ne pas compter
diagnostics-health-spf-no-all = Ne se termine ni par « -all » ni par « ~all » : le courrier d’autres serveurs est neutre
diagnostics-health-spf-pass-all = « +all » laisse passer n’importe quel serveur
diagnostics-health-spf-missing-include = { $domain } est inclus, mais ne publie aucun enregistrement SPF
diagnostics-health-spf-unknown = Les destinataires ne peuvent pas lire « { $term } »
diagnostics-health-dkim-none = Aucune clé DKIM trouvée (sélecteurs essayés : { $n }, d’après votre courrier, ses rapports DMARC et les plus courants)
diagnostics-health-dkim-broken = { $selector } : la clé est illisible
diagnostics-health-dkim-revoked = { $selector } : révoquée (clé vide)
diagnostics-health-dkim-testing = { $selector } : en test (t=y), ses signatures comptent donc comme absentes
diagnostics-health-dkim-short = { $selector } : une clé RSA de { $bits } bits est faible ; utilisez 2048 bits
diagnostics-health-dkim-key = { $selector } : { $kind }, { $bits } bits
diagnostics-health-dkim-reports = Les rapports de signatures échouées vont à { $to } ({ $percent } % des signatures échouées)
diagnostics-health-dkim-reports-no-address = L’enregistrement _report._domainkey n’indique aucune adresse (ra=) : aucun rapport n’est envoyé
diagnostics-health-dkim-reports-unusable = L’enregistrement _report._domainkey est illisible ou existe en plusieurs exemplaires : aucun rapport n’est envoyé
diagnostics-health-dmarc-none = Aucune politique DMARC : les destinataires décident seuls du sort du courrier en échec
diagnostics-health-dmarc-invalid = L’enregistrement DMARC n’indique aucune politique valide (p=)
diagnostics-health-dmarc-policy = Politique « { $policy } » pour { $percent } % du courrier en échec, publiée sur { $at }
diagnostics-health-dmarc-policy-at = Politique « { $policy } », publiée sur { $at }
diagnostics-health-dmarc-testing = En mode test (t=y) : les destinataires appliquent une politique d’un cran plus douce
diagnostics-health-dmarc-pct = pct={ $percent } ne fait plus partie de DMARC : utilisez t=y pour tester une politique
diagnostics-health-dmarc-monitor = « p=none » ne fait que surveiller : passez à quarantine ou reject quand les rapports sont satisfaisants
diagnostics-health-dmarc-no-reports = Ne demande aucun rapport agrégé (rua)
diagnostics-health-dmarc-reports = Les rapports agrégés vont à { $to }
diagnostics-health-dmarc-unauthorized = { $to } n’a pas accepté de recevoir les rapports de ce domaine : les destinataires ne lui en envoient aucun
diagnostics-health-tls-rpt = Les rapports vont à { $to }
diagnostics-health-bimi-none = Aucun enregistrement BIMI
diagnostics-health-bimi-not-eligible = Les logos ne s’affichent qu’avec une politique DMARC quarantine ou reject pour 100 % du courrier
diagnostics-health-bimi-location = L’adresse du logo doit être un lien HTTPS vers un fichier SVG
diagnostics-health-bimi-no-certificate = Aucun certificat de marque (a=) : Gmail et Apple Mail n’affichent pas de logo sans lui
diagnostics-health-bimi-verified = Certificat de marque vérifiée (VMC) de { $holder }, valable jusqu’au { $until }
diagnostics-health-bimi-common = Certificat de marque commune (CMC) de { $holder }, valable jusqu’au { $until }
diagnostics-health-bimi-certificate-failed = Le certificat de marque n’est pas valide : { $error }
diagnostics-health-wkd-advanced = méthode avancée
diagnostics-health-wkd-direct = méthode directe
diagnostics-health-wkd-key = Sert la clé { $fingerprint } pour { $email } ({ $method })
diagnostics-health-wkd-no-key = Un annuaire de clés web est configuré ({ $method }), mais ne sert aucune clé utilisable pour { $email }
diagnostics-health-wkd-none = Aucun annuaire de clés web : vos correspondants ne peuvent pas trouver votre clé OpenPGP depuis votre domaine
diagnostics-health-dnsbl-listed = { $subject } figure sur { $list } : les serveurs qui l’utilisent refusent ses messages ou les classent en spam
diagnostics-health-dnsbl-clear = Absent de { $lists }
diagnostics-health-dnsbl-checked = Vérifié : { $subjects }
diagnostics-health-dnsbl-unusable = { $lists } n’a pas répondu correctement via votre serveur DNS, donc pas vérifié
diagnostics-health-dnsbl-nothing = Aucune adresse publique à vérifier
diagnostics-tab = Diagnostic de synchronisation
diagnostics-record = Enregistrer le diagnostic de synchronisation
diagnostics-record-caption-off = Désactivé : rien n’est enregistré de vos serveurs, connexions ou synchronisations. Activez-le pour voir ce que savent faire vos serveurs, comment les connexions ont été sécurisées et comment se passent les synchronisations à partir de maintenant, et pour exporter un paquet pour un rapport de bogue.
diagnostics-record-caption-on = Activé : Picacho enregistre le déroulement de ses connexions et synchronisations, sur cet ordinateur seulement (jamais synchronisé). Le désactiver oublie tout ce qui a été enregistré.
diagnostics-pim = Calendriers et contacts
diagnostics-pinned = Certificat vérifié et épinglé
diagnostics-run-drafts = Brouillons
diagnostics-run-calendar = Calendrier
diagnostics-run-contacts = Contacts
diagnostics-dns-reason =
    { $code ->
        [0] Autre erreur
        [1] Type de clé DNSSEC non pris en charge
        [2] Type d’empreinte DNSSEC non pris en charge
        [3] Réponse périmée
        [4] Réponse remplacée par une règle
        [5] DNSSEC n’a pas pu être vérifié
        [6] Échec de la validation DNSSEC
        [7] Signature DNSSEC expirée
        [8] Signature DNSSEC pas encore valide
        [9] Clé DNSSEC manquante
        [10] Signatures DNSSEC manquantes
        [11] Clé DNSSEC non destinée aux zones
        [12] Preuve DNSSEC manquante
        [13] Erreur mémorisée
        [14] Serveur pas prêt
        [15] Bloqué par l’opérateur du serveur
        [16] Bloqué sur ordre extérieur
        [17] Bloqué par un filtre que vous avez demandé
        [18] Ce serveur ne peut pas être interrogé
        [19] Réponse périmée indiquant que le nom n’existe pas
        [20] Serveur non responsable du domaine
        [21] Requête non prise en charge
        [22] Les serveurs de noms du domaine sont injoignables
        [23] Erreur réseau
        [24] Les données du domaine sont inutilisables
        [25] La signature DNSSEC expire avant de commencer
        [26] Requête trop précoce
        [27] Nombre d’itérations NSEC3 non pris en charge
        [28] La règle demandée ne peut pas être suivie
        [29] Réponse créée par le serveur
        [30] Type d’enregistrement non valide
        [31] Trop de requêtes
        [32] Quota épuisé
        [33] DNSSEC désactivé pour le domaine
        [34] Le domaine exige un DNS plus récent
        [35] Bloqué par un autre serveur DNS
       *[other] Raison inconnue
    }
diagnostics-dns-says = Le serveur DNS indique : { $reason } (code { $code })
diagnostics-dns-says-more = Le serveur DNS indique : { $reason } (code { $code }), « { $text } »

diagnostics-health-caa-none = Aucun enregistrement CAA « issuemail » : toute autorité peut émettre des certificats S/MIME pour ses adresses

diagnostics-health-caa-issuers = Seul { $issuers } peut émettre des certificats S/MIME pour ses adresses, selon { $at }

diagnostics-health-caa-nobody = Aucune autorité ne peut émettre de certificats S/MIME pour ses adresses, selon { $at }
