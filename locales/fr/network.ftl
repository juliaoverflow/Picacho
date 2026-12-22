# Picacho in French: a community translation of locales/en/network.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

## Connexion via un proxy

sync-proxy-connection-failed = la connexion a échoué : { $error }

sync-proxy-auth-required = le proxy demande un nom d'utilisateur et un mot de passe

sync-proxy-auth-rejected = le proxy n'a pas accepté le nom d'utilisateur et le mot de passe

sync-proxy-refused = le proxy a refusé : { $reason }

sync-proxy-garbled = la réponse du proxy n'est pas une réponse que Picacho comprend

sync-proxy-unsendable = le nom du serveur ou les identifiants ne peuvent pas être envoyés au proxy

sync-proxy-closed-early = le proxy a fermé la connexion

sync-proxy-timed-out = délai dépassé

sync-proxy-proxy-unresolved = le nom du proxy n'a pas pu être résolu

sync-proxy-unresolved = { $host } n'a pas pu être résolu

sync-proxy-inside = { $host } mène à cet ordinateur ou à son réseau, que cette connexion n'a pas le droit d'atteindre

sync-proxy-could-not-connect = Impossible de se connecter à { $host }:{ $port } : { $error }

sync-proxy-proxied-inside = { $host } n'a pas été demandé via le proxy, qui pourrait atteindre cet ordinateur ou son réseau (voir Réglages → Lecture)

sync-proxy-through-failed = Impossible de se connecter à { $host }:{ $port } via le proxy { $proxy } : { $error }

sync-proxy-unsupported = Le proxy { $proxy } est joint via TLS, ce que les connexions de messagerie ne peuvent pas utiliser

## Réponses SOCKS (RFC 1928)

sync-proxy-socks-general-failure = échec général

sync-proxy-socks-not-allowed = non autorisé par ses règles

sync-proxy-socks-network-unreachable = réseau inaccessible

sync-proxy-socks-host-unreachable = serveur inaccessible

sync-proxy-socks-connection-refused = connexion refusée par le serveur

sync-proxy-socks-ttl-expired = la connexion a expiré en route

sync-proxy-socks-command-not-supported = il ne prend pas en charge la connexion

sync-proxy-socks-address-not-supported = il ne prend pas en charge ce type d'adresse

sync-proxy-socks-code = réponse { $code }

## Fichiers de configuration automatique du proxy (PAC)

sync-proxy-pac-bad-url = L'adresse du fichier PAC doit commencer par http://, https:// ou file://.

sync-proxy-pac-too-large = Le fichier PAC dépasse 1 Mo.

sync-proxy-pac-unreadable = Le fichier PAC n'est pas du JavaScript valide : { $error }

sync-proxy-pac-no-function = Le fichier PAC n'a pas de fonction FindProxyForURL.

sync-proxy-pac-too-slow = Le fichier PAC a mis trop de temps à répondre.

sync-proxy-pac-timed-out = Le fichier PAC n'a pas répondu à temps.

sync-proxy-pac-busy = Le fichier PAC est occupé à répondre à d'autres requêtes.

sync-proxy-pac-wedged = Le fichier PAC a cessé de répondre.

sync-proxy-pac-stopped = Le processus du fichier PAC s'est arrêté.

sync-proxy-pac-failed = Le fichier PAC n'a pas pu être utilisé : { $error }

## Vérifications des réglages

sync-proxy-problem-host = Saisissez le nom ou l'adresse du serveur proxy.

sync-proxy-problem-port = Saisissez le port du proxy (1–65535).

sync-proxy-problem-user = Le nom d'utilisateur est trop long, ou contient des caractères que le proxy ne peut pas accepter (celui d'un proxy HTTP ne peut pas contenir de deux-points).

sync-proxy-problem-password = Le mot de passe est trop long (255 octets au plus), ou contient des sauts de ligne.

sync-proxy-problem-tor-host = Saisissez l'adresse sur laquelle Tor écoute, par exemple 127.0.0.1.

sync-proxy-problem-tor-port = Saisissez le port SOCKS de Tor : 9050, ou 9150 pour le navigateur Tor.

sync-proxy-problem-pac-url = Saisissez l'adresse du fichier PAC, commençant par http://, https:// ou file://.

sync-proxy-problem-bypass = La liste des serveurs à joindre directement est trop longue, ou contient des sauts de ligne ou d'autres caractères de contrôle.

## Test des réglages

sync-proxy-test-through = Connecté à { $server } via { $proxy }.

sync-proxy-test-direct = Connecté à { $server } directement (ces réglages n'utilisent pas de proxy pour lui).

sync-proxy-test-reached = Proxy joint à { $proxy }. Ajoutez un compte pour tester une connexion complète via celui-ci.

sync-proxy-test-unreachable = Impossible de joindre le proxy à { $proxy } : { $error }

sync-proxy-test-pac-loaded = Le fichier PAC est chargé. Ajoutez un compte pour tester une connexion complète via celui-ci.

sync-proxy-test-nothing = Ces réglages n'utilisent pas de proxy qui leur soit propre.

## Réglages → Réseau

network-proxy = Proxy

network-explained = Les connexions de Picacho, aux services web et (sauf si vous le désactivez) aux serveurs de messagerie, peuvent passer par un proxy. Les serveurs de cet ordinateur, comme Proton Mail Bridge, sont toujours joints directement.

network-mode-system = Système

network-mode-direct = Aucun proxy

network-mode-manual = Manuel

network-mode-tor = Tor

network-mode-pac = Automatique (PAC)

network-system-web = Les requêtes web utilisent le proxy du système : { $proxy }.

network-system-web-none = Le système n'a aucun proxy défini pour les requêtes web.

network-system-mail = Les serveurs de messagerie utilisent le proxy de ALL_PROXY : { $proxy }.

network-system-mail-none = Les serveurs de messagerie sont joints directement : ALL_PROXY, le réglage pour tous les protocoles, n'est pas défini (HTTP_PROXY et HTTPS_PROXY ne concernent que les requêtes web).

network-direct-explained = Tous les serveurs sont joints directement, quels que soient les réglages de proxy du système.

network-kind = Type

network-host = Serveur

network-host-placeholder = proxy.example.com

network-port = Port

network-user = Nom d'utilisateur

network-password = Mot de passe

network-optional = Facultatif

network-password-kept = Un mot de passe est enregistré ; laissez ce champ vide pour le conserver.

network-password-forgotten = Le mot de passe enregistré sera oublié à l'enregistrement.

network-forget-password = Oublier le mot de passe

network-keep-password = Conserver le mot de passe

network-remote-dns = Résoudre les noms via le proxy

network-remote-dns-caption = Le proxy trouve l'adresse de chaque serveur ; le DNS de cet ordinateur n'apprend donc pas à quels serveurs Picacho se connecte.

network-bypass = Se connecter directement à

network-bypass-caption = Les serveurs qui ne passent pas par le proxy, séparés par des virgules : noms (un nom couvre aussi ses sous-domaines), adresses ou plages comme 10.0.0.0/8, et <local> pour les noms sans point.

network-bypass-placeholder = intranet.example.com, 10.0.0.0/8, <local>

network-mail-too = Utiliser pour les serveurs de messagerie

network-mail-too-caption = IMAP, POP3, SMTP et ManageSieve se connectent aussi via le proxy, pas seulement les requêtes web. Un proxy HTTP doit autoriser CONNECT vers les ports de messagerie.

network-tor-explained = Tor doit s'exécuter sur cet ordinateur. Toutes les connexions passent par lui, chaque serveur sur un circuit distinct, et rien ne le contourne : si Tor ne s'exécute pas, rien ne se connecte.

network-tor-host = Adresse de Tor

network-tor-port = Port SOCKS

network-tor-port-caption = 9050 pour le service Tor, 9150 pour le navigateur Tor.

network-tor-privacy = Avec Tor, Picacho ne résout pas lui-même les noms ; il ne vérifie donc ni les enregistrements DKIM, SPF et DMARC des expéditeurs, ni les enregistrements DANE des serveurs.

network-pac-url = Adresse du fichier PAC

network-pac-url-caption = Le fichier de configuration automatique du proxy que votre réseau utilise (souvent wpad.dat), à une adresse http://, https:// ou file://. Il est toujours récupéré directement.

network-pac-credentials = Pour les proxys que le fichier PAC désigne et qui demandent qui se connecte :

network-pac-last-error = Le fichier PAC a échoué la dernière fois : { $error }. Picacho se connecte directement jusqu'à ce qu'il fonctionne.

network-test = Tester

network-testing = Test en cours…

network-save = Enregistrer

network-saving = Enregistrement…

network-saved = Réglages réseau enregistrés.




sync-proxy-kerberos-not-through-tor = La connexion Kerberos ne peut pas passer par Tor : le Kerberos du système contacte lui-même les serveurs de votre domaine, ce qui contournerait Tor. Choisissez un autre réglage dans Réglages → Réseau, ou connectez-vous autrement.

network-kerberos-tor = Les comptes qui se connectent avec Kerberos ne se connectent pas via Tor : le Kerberos du système contacterait les serveurs de votre domaine en le contournant.

network-kerberos-direct = La connexion Kerberos interroge les serveurs de votre domaine comme le Kerberos du système est configuré (krb5.conf, ou le domaine Windows), pas via ce proxy ; les serveurs de messagerie eux-mêmes, si.

sync-proxy-pac-stopped-running = Le fichier PAC a été arrêté : il s'est exécuté trop longtemps ou a utilisé trop de mémoire.

sync-proxy-pac-no-process = Impossible de démarrer un processus pour exécuter le fichier PAC : { $error }

## Réglages réseau propres à un compte

network-applies-to = Réglages pour
network-applies-to-profile = Tous les comptes (le profil)
network-account-own = { $account } (réglages propres)
network-account-explained = { $account } peut se connecter à sa manière plutôt que selon le profil : via Tor ou un proxy à lui, ou directement à ses serveurs, tandis que les autres comptes gardent les réglages du profil.
network-accounts-own = Comptes avec leurs propres réglages : { $accounts }.
network-mode-profile = Du profil
network-account-follows = { $account } suit les réglages du profil ({ $mode }).
network-account-everything = Toutes les connexions de ce compte passent par là : vers ses serveurs de messagerie et ses requêtes web.
network-proton-push-tor = Les notifications push de Proton Mail ne passent pas par Tor : elles arrivent par la connexion propre de Firebase, qui le contournerait. Picacho vérifie plutôt l’arrivée de nouveaux messages.
sync-proxy-proton-push-not-through-tor = Les notifications push de Proton Mail ne peuvent pas passer par Tor : elles arrivent par la connexion propre de Firebase, qui contournerait Tor. Picacho vérifie plutôt l’arrivée de nouveaux messages.
sync-proxy-webview-cannot-follow = Proton veut vérifier que c’est bien vous, mais sa vérification ne peut pas s’afficher avec ces réglages réseau ici : sa fenêtre ne peut pas utiliser un proxy qui demande un mot de passe, ni aucun proxy sur ce système. Choisissez un autre réglage dans Réglages → Réseau pour vous connecter, puis choisissez de nouveau celui-ci.

network-set-by-organization = Votre organisation définit comment Picacho se connecte : ces réglages ne peuvent donc pas être modifiés ici.

network-organization-default = Votre organisation suggère ces réglages ; enregistrer les vôtres les remplace.

network-doh-explained = Résoudre les noms des serveurs via un service chiffré, pour que votre réseau ne voie pas à quels serveurs Picacho se connecte.

network-doh-service = Service

network-doh-off = Désactivé (DNS du système)

network-doh-custom = Personnalisé

network-doh-address = Adresse

network-doh-address-caption = L'adresse https du service, par exemple https://dns.example/dns-query.

network-doh-tor = Avec Tor activé, c'est Tor qui résout les noms.

network-encrypted-dns = DNS chiffré

network-dns-protocol = Protocole

network-dns-over-https = DNS sur HTTPS

network-dns-over-tls = DNS sur TLS

network-dot-address-caption = Le nom du service, avec son port s’il n’est pas 853, par exemple dns.example ou dns.example:853.

network-dns-over-quic = DNS sur QUIC

network-doh-network = Le serveur DNS de mon réseau

network-doh-network-caption = Chiffré si le serveur DNS de votre réseau le propose, sinon les noms sont résolus comme avec Désactivé.

network-dns-now-checking = Vérification de ce que propose votre réseau…

network-dns-now-encrypted = Chiffré actuellement, avec { $protocol }, par le serveur DNS de votre réseau ({ $resolver }).

network-dns-now-not-offered = Non chiffré actuellement : le serveur DNS de votre réseau ne propose aucune connexion chiffrée que Picacho peut utiliser.

network-dns-now-unverified = Non chiffré actuellement : le serveur DNS de votre réseau le propose, mais Picacho n’a pas pu confirmer que le serveur est bien le sien.

network-dns-now-local = Non chiffré par Picacho actuellement : un serveur DNS sur cet ordinateur répond, et Picacho ne peut pas savoir s’il chiffre.
