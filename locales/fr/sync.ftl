# Picacho in French: a community translation of locales/en/sync.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

sync-auth-dns-isnt-available = Le DNS n'est pas disponible

sync-auth-dns-didnt-answer-in-time = Le DNS n'a pas répondu à temps

sync-auth-s-mail-servers-dns-records-fail = Les enregistrements DNS des serveurs de messagerie de { $domain } échouent à la validation DNSSEC

sync-auth-s-dane-records-fail-dnssec-validation = Les enregistrements DANE de { $host } échouent à la validation DNSSEC ; le courrier pour { $domain } ne peut donc pas être remis de façon sécurisée

sync-auth-not-an-address = Pas une adresse

sync-caldav-the-calendar-server-didnt-list-your = Le serveur d'agenda n'a pas listé vos tâches.

sync-caldav-the-server-couldnt-say-when-free = Le serveur n'a pas pu dire quand { $people } { $count ->
        [one] est libre
       *[other] sont libres
    }.

sync-caldav-the-servers-answer-couldnt-be-read = La réponse du serveur n'a pas pu être lue.

sync-caldav-the-time-asked-about-ends-before = La période demandée se termine avant de commencer.

sync-caldav-this-calendar-takes-at-most-guests = Cet agenda accepte au plus { $most } invités par événement.

sync-caldav-this-calendar-doesnt-take-events-at = Cet agenda n'accepte pas d'événements à cette date.

sync-caldav-this-calendar-takes-at-most-repeats = Cet agenda accepte au plus { $most } répétitions d'un événement. Donnez une fin aux répétitions.

sync-caldav-the-event-has-no-identifier = L'événement n'a pas d'identifiant.

sync-caldav-this-event-is-too-large-for = Cet événement est trop volumineux pour l'agenda ({ $kilobytes } Ko au plus). Raccourcissez ses notes ou retirez des invités.

sync-caldav-give-the-calendar-a-name = Donnez un nom à l'agenda.

sync-caldav-save-the-event-before-attaching-files = Enregistrez l'événement avant de joindre des fichiers.

sync-caldav-this-calendar-server-cant-keep-attachments = Ce serveur d'agenda ne peut pas conserver de pièces jointes.

sync-caldav-this-event-has-as-many-attachments = Cet événement a autant de pièces jointes que le serveur en autorise ({ $most }).

sync-caldav-this-attachment-isnt-kept-by-the = Cette pièce jointe n'est pas conservée par le serveur d'agenda.

sync-caldav-this-event-has-no-resource-name = Cet événement n'a pas de nom de ressource.

sync-caldav-this-calendar-server-cant-show-one-event = Ce serveur d'agenda ne peut pas afficher un événement dans plusieurs agendas.

sync-caldav-this-file-is-too-large-to-mb = Ce fichier est trop volumineux pour être joint à cet événement ({ $megabytes } Mo au plus).

sync-caldav-this-file-is-too-large-to-kb = Ce fichier est trop volumineux pour être joint à cet événement ({ $kilobytes } Ko au plus).

sync-carddav-write-something-to-look-for = Écrivez quelque chose à rechercher.

sync-carddav-no-resource-name = Ce contact n’a pas de nom sur le serveur permettant de le déplacer.

sync-carddav-give-the-address-book-a-name = Donnez un nom au carnet d'adresses.

sync-carddav-no-address-book-on-the-server = Aucun carnet d'adresses du serveur ne peut recevoir de nouveaux contacts.

sync-carddav-this-contact-is-too-large-for = Ce contact est trop volumineux pour le carnet d'adresses ({ $kilobytes } Ko au plus). Utilisez une photo plus petite.

sync-dav-the-servers-answer-couldnt-be-read = La réponse du serveur n'a pas pu être lue.

sync-dav-couldnt-reach = Impossible de joindre { $host }

sync-dav-the-server-is-out-of-storage = Le serveur n'a plus d'espace de stockage pour votre compte. Libérez de l'espace là-bas et réessayez.

sync-dav-the-server-didnt-accept-the-user = Le serveur n'a pas accepté le nom d'utilisateur et le mot de passe.

sync-dav-this-was-changed-on-the-server = Ceci a été modifié sur le serveur entre-temps. Relisez-le et réessayez.

sync-dav-the-server-sent-picacho-to-an = Le serveur a envoyé Picacho vers une adresse sans chiffrement.

sync-dav-the-server-sent-picacho-to-outside = Le serveur a envoyé Picacho vers { $host }, en dehors de son domaine ; saisissez plutôt cette adresse si elle est correcte.

sync-dav-the-server-redirected-too-many-times = Le serveur a redirigé trop de fois.

sync-dav-this-server-doesnt-say-where-your = Ce serveur n'indique pas où vont vos collections.

sync-dav-this-server-cant-say-when-people = Ce serveur ne peut pas dire quand les gens sont libres (pas de boîte d'envoi de planification).

sync-dav-the-server-refused = Le serveur a refusé { $properties }.

sync-dav-the-server-didnt-say-the-saved = Le serveur n'a pas indiqué l'ETag de la version enregistrée.

sync-dav-the-server-didnt-accept-the-new = Le serveur n'a pas accepté le nouveau nom ou la nouvelle couleur.

sync-dav-this-server-has-no-scheduling-inbox = Ce serveur n'a pas de boîte de réception de planification.

sync-dav-the-server-has-no-room-for = Le serveur n'a pas de place pour cette pièce jointe.

sync-dav-the-server-didnt-change-the-attachment = Le serveur n'a pas modifié la pièce jointe ({ $status }).

sync-dav-a-copy-or-move-stays-on = Une copie ou un déplacement reste sur un seul serveur.

sync-dav-the-server-didnt-all-of-it =
    { $action ->
        [copy] Le serveur n'a pas tout copié.
       *[move] Le serveur n'a pas tout déplacé.
    }

sync-dav-the-server-didnt-say-the-locks = Le serveur n'a pas indiqué le jeton du verrou.

sync-dav-someone-else-is-editing-this-on = Quelqu'un d'autre modifie ceci sur le serveur. Réessayez quand il aura terminé.

sync-dav-the-servers-answer-is-too-large = La réponse du serveur est trop volumineuse.

sync-dav-the-servers-changes-came-without-a = Les modifications du serveur sont arrivées sans jeton de synchronisation.

sync-dav-enter-the-servers-address = Saisissez l'adresse du serveur.

sync-dav-the-servers-address-isnt-valid = L'adresse du serveur n'est pas valide.

sync-dav-the-servers-address-must-start-with = L'adresse du serveur doit commencer par https://.

sync-dav-this-server-doesnt-list-any-for = Ce serveur n'en liste aucun pour votre compte.

sync-dav-nothing-was-found-on-the-server = Rien n'a été trouvé sur le serveur pour votre compte.

sync-dav-the-server-no-longer-knows-what = Le serveur ne sait plus ce qui a changé depuis la dernière synchronisation.

sync-dav-the-server = le serveur

sync-dav-another-server = un autre serveur

sync-dav-this-file-is-larger-than-the = Ce fichier est plus volumineux que ce que le serveur d'agenda accepte.

sync-dav-this-event-has-as-many-attachments = Cet événement a autant de pièces jointes que le serveur en autorise.

sync-dav-that-attachment-is-no-longer-on = Cette pièce jointe n'est plus sur l'événement. Relisez-le.

sync-dav-that-occurrence-isnt-part-of-the = Cette occurrence ne fait pas partie de l'événement.

sync-dav-the-calendar-server-refused-the-attachment = Le serveur d'agenda a refusé la pièce jointe.

sync-dav-the-server-doesnt-allow-this-change = Le serveur n'autorise pas cette modification.

sync-dav-another-address = une autre adresse

sync-dav-the-server-has-no-such-item = Le serveur n'a pas cet élément (404).

sync-dav-the-server-answered = Le serveur a répondu { $status }.

sync-dav-the-server-is-busy-seconds =
    Le serveur est occupé ; réessayez dans { $seconds ->
        [one] { $seconds } seconde
       *[other] { $seconds } secondes
    }.

sync-dav-the-server-is-busy-minutes =
    Le serveur est occupé ; réessayez dans { $minutes ->
        [one] { $minutes } minute
       *[other] { $minutes } minutes
    }.

sync-dav-the-server-moved-this-to = Le serveur a déplacé ceci vers { $host }.

sync-dsn-status =
    { $action ->
        [failed] { $recipient } n'a pas pu être remis.
        [delayed] { $recipient } est retardé ; le serveur essaie toujours.
        [delivered] { $recipient } a été remis.
        [relayed] { $recipient } a été transmis à un serveur qui ne signale pas la remise.
        [expanded] { $recipient } a été remis et transmis à d'autres adresses.
        [transferred] { $recipient } a été transmis à un autre serveur qui suit le courrier.
        [opaque] { $recipient } a peut-être atteint ce serveur ou non ; il ne le dira pas.
       *[other] { $recipient } a un état inconnu.
    }

sync-dsn-status-why =
    { $action ->
        [failed] { $recipient } n'a pas pu être remis : { $why }.
       *[delayed] { $recipient } est retardé ; le serveur essaie toujours : { $why }.
    }

sync-fido-proton-didnt-say-which-security-keys = Proton n'a pas indiqué quelles clés de sécurité utiliser.

sync-fido-proton-sent-no-challenge = Proton n'a envoyé aucun défi.

sync-fido-proton-didnt-name-itself-for-the = Proton ne s'est pas nommé pour la clé.

sync-fido-proton-asked-for-a-security-key = Proton a demandé une clé de sécurité pour { $rp_id }, qui n'est pas Proton.

sync-fido-this-security-key-is-locked-after = Cette clé de sécurité est verrouillée après trop de codes PIN erronés. Débranchez-la et rebranchez-la, ou réinitialisez-la.

sync-fido-the-security-key-wasnt-touched-in = La clé de sécurité n'a pas été touchée à temps. Réessayez.

sync-fido-using-the-security-key-was-cancelled = L'utilisation de la clé de sécurité a été annulée.

sync-fido-picacho-isnt-allowed-to-use-bluetooth = Picacho n'est pas autorisé à utiliser le Bluetooth ni les clés de sécurité USB ici. Autorisez-le dans les réglages du système et réessayez.

sync-fido-a-passkey-on-another-device-needs = Une clé d'accès sur un autre appareil nécessite que le Bluetooth soit activé, ici et là-bas, pour savoir qu'il est à proximité. Activez le Bluetooth (et autorisez Picacho à l'utiliser dans Réglages → Confidentialité et sécurité → Bluetooth), ou utilisez une clé de sécurité.

sync-fido-a-passkey-on-a-phone-needs = Une clé d'accès sur un téléphone nécessite le Bluetooth sur cet ordinateur, pour savoir que le téléphone est à proximité. Activez le Bluetooth, ou utilisez une clé de sécurité.

sync-fido-that-key-or-passkey-isnt-registered = Cette clé ou clé d'accès n'est pas enregistrée auprès de ce compte Proton. Utilisez-en une autre, ou le code de votre application d'authentification.

sync-fido-the-connection-to-the-security-key = La connexion à la clé de sécurité a été perdue. Gardez-la en place jusqu'à la fin, et réessayez.

sync-fido-the-security-key-or-passkey-didnt = La clé de sécurité ou la clé d'accès n'a pas fonctionné ({ $error }).

sync-fido-windows-hello-isnt-available-on-this = Windows Hello n'est pas disponible sur cette version de Windows.

sync-fido-that-security-key-couldnt-be-used = Cette clé de sécurité n'a pas pu être utilisée. Gardez-la en place jusqu'à la fin, ou essayez-en une autre.

sync-fido-no-security-key-was-found-plug = Aucune clé de sécurité n'a été trouvée. Branchez-en une et réessayez.

sync-fido-flatpak-cant-see-security-keys = Aucune clé de sécurité n'a été trouvée : ce Flatpak ne peut pas voir les clés de sécurité USB à moins que vous ne lui laissiez voir vos périphériques. Exécutez `flatpak override --user --device=all tech.pinal.picacho`, relancez Picacho et réessayez.

sync-fido-sign-in-cancelled = Connexion annulée.

sync-fido-your-phone-didnt-connect-in-time = Votre téléphone ne s'est pas connecté à temps. Réessayez, avec le Bluetooth activé sur les deux appareils.

sync-fido-proton-named-itself-oddly-for-the = Proton s'est nommé de façon étrange pour la clé.

sync-fido-windows-hello-stopped-unexpectedly = Windows Hello s'est arrêté de façon inattendue ({ $error }).

sync-fido-that-security-key-couldnt-be-used-2 = Cette clé de sécurité n'a pas pu être utilisée. Maintenez-la en place jusqu'à la fin, ou essayez-en une autre.

sync-fido-use-a-security-key = Utiliser une clé de sécurité

sync-fido-use-a-passkey = Utiliser une clé d'accès

sync-fido-use-a-passkey-on-another-device = Utiliser une clé d'accès sur un autre appareil

sync-fido-use-a-passkey-on-your-phone = Utiliser une clé d'accès sur votre téléphone

sync-fido-use-a-passkey-or-security-key = Utiliser une clé d'accès ou une clé de sécurité

sync-fido-connecting-to-your-phone = Connexion à votre téléphone…

sync-fido-confirm-the-sign-in-on-your = Confirmez la connexion sur votre téléphone.

sync-fido-talking-to-your-phone = Dialogue avec votre téléphone…

sync-fido-that-pin-isnt-right-enter-your = Ce code PIN n'est pas le bon. Saisissez le code PIN de votre clé de sécurité.

sync-fido-this-security-key-has-a-pin = Cette clé de sécurité a un code PIN. Saisissez-le pour utiliser la clé.

sync-fido-that-pin-isnt-the-right-length = Ce code PIN n'a pas la bonne longueur. Saisissez le code PIN de votre clé de sécurité.

sync-fido-plug-in-your-security-key-or = Branchez votre clé de sécurité, ou activez le NFC pour la maintenir contre votre téléphone…

sync-fido-plug-in-your-security-key = Branchez votre clé de sécurité…

sync-fido-keep-holding-your-security-key = Continuez à maintenir votre clé de sécurité…

sync-fido-that-security-key-couldnt-be-used-3 = Cette clé de sécurité n'a pas pu être utilisée.

sync-fido-the-security-key-didnt-sign-in = La clé de sécurité n'a pas ouvert de session.

sync-forwarding-enter-the-servers-address-like-https = Saisissez l'adresse du serveur, comme https://…

sync-forwarding-the-server-must-use-https = Le serveur doit utiliser https://.

sync-forwarding-enter-an-api-key = Saisissez une clé d'API.

sync-forwarding-the-api-key-has-a-line = La clé d'API contient un saut de ligne.

sync-forwarding-could-not-reach = Impossible de joindre { $label }

sync-forwarding-did-not-accept-the-api-key = { $label } n'a pas accepté la clé d'API. Vérifiez-la et réessayez.

sync-forwarding-answered = { $label } a répondu { $status }{ $detail }

sync-forwarding-sent-a-reply-picacho-cant-read = { $label } a envoyé une réponse que Picacho ne peut pas lire

sync-forwarding-firefox-relay-sent-an-unexpected-reply = Firefox Relay a envoyé une réponse inattendue

sync-forwarding-simplelogin-wont-make-more-aliases-on = SimpleLogin ne créera pas d'autres alias avec cette offre.

sync-forwarding-simplelogin-no-longer-offers-that-domain = SimpleLogin n'offre plus ce domaine. Choisissez-en un autre.

sync-forwarding-simplelogin-has-no-mailbox-to-forward = SimpleLogin n'a aucune boîte aux lettres vers laquelle transférer l'alias

sync-forwarding-the-new-alias-was-made-but = Le nouvel alias a été créé, mais son adresse était absente de la réponse

sync-forwarding-answered-2 = { $label } a répondu { $status }

sync-forwarding-simplelogin-did-not-change-the-alias = SimpleLogin n'a pas modifié l'alias

sync-forwarding-only-simplelogin-has-reverse-aliases = Seul SimpleLogin a des alias inversés

sync-forwarding-listing-the-reverse-aliases-failed = La liste des alias inversés a échoué

sync-forwarding-only-simplelogin-lists-an-aliass-activity = Seul SimpleLogin liste l'activité d'un alias

sync-forwarding-reading-the-aliass-activity-failed = La lecture de l'activité de l'alias a échoué

sync-forwarding-only-simplelogin-contacts-can-be-blocked = Seuls les contacts SimpleLogin peuvent être bloqués

sync-forwarding-simplelogin-did-not-say-whether-the = SimpleLogin n'a pas indiqué si le contact est bloqué

sync-forwarding-only-simplelogin-contacts-can-be-deleted = Seuls les contacts SimpleLogin peuvent être supprimés

sync-forwarding-simplelogin-did-not-give-an-address = SimpleLogin n'a pas donné d'adresse pour le contact

sync-forwarding-firefox-relay-aliases-have-no-display = Les alias Firefox Relay n'ont pas de nom affiché

sync-forwarding-firefox-relay-aliases-cant-be-pinned = Les alias Firefox Relay ne peuvent pas être épinglés

sync-forwarding-an-alias-needs-somewhere-to-forward = Un alias a besoin d'un endroit vers lequel transférer.

sync-forwarding-firefox-relay-forwards-to-your-accounts = Firefox Relay transfère vers l'adresse de votre compte

sync-forwarding-only-simplelogin-encrypts-forwarded-mail-per = Seul SimpleLogin chiffre le courrier transféré par alias

sync-forwarding-simplelogin-did-not-give-an-address-2 = SimpleLogin n'a pas donné d'adresse pour écrire à { $contact }

sync-gss-kerberos-sign-in-failed-get-a = La connexion Kerberos a échoué : { $detail }. Obtenez d'abord un ticket pour votre domaine (kinit, ou connectez-vous à votre domaine), puis réessayez.

sync-gss-this-computer-has-no-kerberos-gss = Cet ordinateur n'a pas de bibliothèque Kerberos (GSS-API){ $detail }. Installez le paquet Kerberos de votre système (krb5 ou heimdal).

sync-gss-the-kerberos-library-lacks = La bibliothèque Kerberos n'a pas { $function }

sync-gss-the-kerberos-library-doesnt-name-host = La bibliothèque Kerberos ne nomme pas les services basés sur l'hôte

sync-gss-the-kerberos-library-has-no-host = La bibliothèque Kerberos n'a pas de type de nom de service basé sur l'hôte.

sync-gss-the-kerberos-sign-in-was-already = La connexion Kerberos était déjà terminée.

sync-gss-the-servers-kerberos-answer-was-replayed = La réponse Kerberos du serveur a été rejouée ou est arrivée dans le désordre ; connexion non établie.

sync-gss-the-server-didnt-prove-it-is = Le serveur n'a pas prouvé qu'il est le service qu'il prétend être (pas d'authentification mutuelle Kerberos) ; connexion non établie.

sync-gss-the-kerberos-sign-in-has-no = La connexion Kerberos n'a pas de protection d'intégrité ; connexion non établie.

sync-gss-the-kerberos-sign-in-isnt-complete = La connexion Kerberos n'est pas terminée.

sync-gss-the-servers-kerberos-message-couldnt-be = Le message Kerberos du serveur n'a pas pu être lu : { $error }

sync-gss-picacho-couldnt-sign-its-kerberos-answer = Picacho n'a pas pu signer sa réponse Kerberos : { $error }

sync-gss-the-servers-kerberos-message-couldnt-be-2 = Le message Kerberos du serveur n'a pas pu être lu (SSPI { $status }).

sync-gss-the-servers-kerberos-message-couldnt-be-3 = Le message Kerberos du serveur n'a pas pu être lu.

sync-gss-picacho-couldnt-sign-its-kerberos-answer-2 = Picacho n'a pas pu signer sa réponse Kerberos (SSPI { $status }).

sync-gss-kerberos-sign-in-isnt-available-on = La connexion Kerberos n'est pas disponible sur les téléphones et les tablettes.

sync-gss-windows-has-no-kerberos-credentials-for = Windows n'a pas d'identifiants Kerberos pour vous (SSPI { $status })

sync-gss-sspi-refused = SSPI a refusé ({ $status })

sync-ical-this-invitation-has-no-identifier-to = Cette invitation n'a pas d'identifiant auquel répondre.

sync-ical-this-invitation-doesnt-say-who-to = Cette invitation n'indique pas à qui répondre.

sync-ical-the-time-proposed-ends-before-it = L'horaire proposé se termine avant de commencer.

sync-ical-accepted = Accepté

sync-ical-tentatively-accepted = Accepté provisoirement

sync-ical-declined = Refusé

sync-ical-invitation = Invitation

sync-ical-delegated = Délégué

sync-ical-completed = Terminé

sync-ical-in-progress = En cours
sync-ical-failed = Échouée

sync-ical-join = Rejoindre
sync-ical-join-meeting = Rejoindre la réunion
sync-ical-join-service = Rejoindre { $service }

sync-ical-where = Où

sync-ical-categories = Catégories

sync-ical-privacy = Confidentialité

sync-ical-confidential = Confidentiel

sync-ical-private = Privé

sync-ical-min-before =
    { $how ->
        [email] e-mail { $minutes } min avant
        [sound] son { $minutes } min avant
       *[other] autre { $minutes } min avant
    }

sync-ical-min-after =
    { $how ->
        [email] e-mail { $minutes } min après
        [sound] son { $minutes } min après
       *[other] autre { $minutes } min après
    }

sync-ical-more-every-min = { $reminder }, { $repeat } de plus toutes les { $minutes } min

sync-ical-reminders = Rappels

sync-ical-all-day = { $date }, toute la journée

sync-ical-every =
    { $unit ->
        [day]
            { $interval ->
                [1] Tous les jours
               *[other] Tous les { $interval } jours
            }
        [week]
            { $interval ->
                [1] Toutes les semaines
               *[other] Toutes les { $interval } semaines
            }
        [month]
            { $interval ->
                [1] Tous les mois
               *[other] Tous les { $interval } mois
            }
       *[year]
            { $interval ->
                [1] Tous les ans
               *[other] Tous les { $interval } ans
            }
    }

sync-ical-month-name =
    { $month ->
        [1] janvier
        [2] février
        [3] mars
        [4] avril
        [5] mai
        [6] juin
        [7] juillet
        [8] août
        [9] septembre
        [10] octobre
        [11] novembre
       *[12] décembre
    }

sync-ical-in-months = en { $months }

sync-ical-on-the-nth-kind-of-day =
    le { $pos ->
        [-1] dernier
        [1] premier
        [2] deuxième
        [3] troisième
        [4] quatrième
       *[other] { $pos }e
    } { $kind ->
        [weekday] jour de semaine
       *[weekend] jour de week-end
    }

sync-ical-weekday-name =
    { $day ->
        [0] lundi
        [1] mardi
        [2] mercredi
        [3] jeudi
        [4] vendredi
        [5] samedi
       *[6] dimanche
    }

sync-ical-nth-weekday =
    { $pos ->
        [0] { $day }
        [-1] dernier { $day }
        [1] premier { $day }
        [2] deuxième { $day }
        [3] troisième { $day }
        [4] quatrième { $day }
       *[other] { $pos }e { $day }
    }

sync-ical-month-day =
    { $kind ->
        [last] dernier jour
        [before-end]
            { $before_end ->
                [one] { $before_end } jour avant la fin
               *[other] { $before_end } jours avant la fin
            }
       *[day] { $day }
    }

sync-ical-on-days = le { $days }

sync-ical-times =
    { $count ->
        [one] { $count } fois
       *[other] { $count } fois
    }

sync-ical-until = jusqu'au { $date }

sync-ical-repeat-detail = { $repeat } { $detail }

sync-ical-repeat-end = { $repeat }, { $end }

sync-imap-imap-tls-handshake-failed = Échec de la négociation TLS IMAP : { $error }

sync-imap-doesnt-offer-kerberos-sign-in-auth = { $host } ne propose pas la connexion Kerberos (AUTH=GSSAPI). Désactivez Kerberos pour ce compte afin d'utiliser un mot de passe.

sync-imap-offers-no-sign-in-method-picacho = { $host } ne propose aucune méthode de connexion prise en charge par Picacho.

sync-imap-imap-authentication-failed = Échec de l'authentification IMAP
sync-imap-session-cant-send-command = Impossible d'envoyer cette commande au serveur.
sync-imap-session-idle-refused = Le serveur a refusé d'attendre les nouveaux messages (IDLE).
sync-imap-session-cant-send-sign-in = Impossible d'envoyer l'identifiant ou le mot de passe à ce serveur.
sync-imap-session-sign-in-too-many-steps = La connexion a demandé trop d'étapes.

sync-imap-the-server-refused-the-token = Le serveur a refusé le jeton ({ $reason })

sync-imap-imap-server-rejected-connection = Le serveur IMAP a rejeté la connexion

sync-imap-the-imap-server-refused-capability = Le serveur IMAP a refusé CAPABILITY

sync-imap-the-imap-servers-reply-is-too = La réponse du serveur IMAP est trop longue

sync-imap-the-imap-server-closed-the-connection = Le serveur IMAP a fermé la connexion

sync-imap-is-no-longer-on-the-server = « { $name } » n'est plus sur le serveur.

sync-imap-is-one-of-the-mailboxs-standard = « { $name } » est l'un des dossiers standard de la boîte aux lettres et ne peut pas être supprimé.

sync-imap-has-folders-inside-it-delete-those = « { $name } » contient des dossiers. Supprimez-les d'abord.

sync-imap-enter-a-name-for-the-folder = Saisissez un nom pour le dossier.

sync-imap-folder-names-cant-contain-line-breaks = Les noms de dossier ne peuvent pas contenir de sauts de ligne ni de caractères de contrôle.

sync-imap-folder-names-cant-contain-or = Les noms de dossier ne peuvent pas contenir * ni %.

sync-imap-folder-names-cant-contain = Les noms de dossier ne peuvent pas contenir « { $delimiter } ».

sync-imap-that-folder-name-is-too-long = Ce nom de dossier est trop long.

sync-imap-is-the-name-of-a-standard = « { $label } » est le nom d'un dossier standard. Choisissez un autre nom.

sync-imap-theres-already-a-folder-named-there = Il y a déjà un dossier nommé « { $label } » là-bas.

sync-imap-is-no-longer-on-the-server-2 = « { $folder } » n'est plus sur le serveur.

sync-imap-folders-cant-be-made-inside = Aucun dossier ne peut être créé dans « { $folder } ».

sync-imap-the-server-doesnt-allow-folders-inside = Le serveur n'autorise pas les dossiers dans « { $folder } ».

sync-imap-is-one-of-the-mailboxs-standard-2 = « { $folder } » est l'un des dossiers standard de la boîte aux lettres et ne peut pas être renommé.

sync-imap-all-mail-is-not-a-folder = Tous les messages n'est pas un dossier du serveur.

sync-imap-the-server-has-no-folder = Le serveur n'a pas de dossier { $label }.

sync-imap-invalid-imap-starttls-response = Réponse IMAP STARTTLS non valide

sync-imap-imap-starttls-was-rejected-credentials-were = IMAP STARTTLS a été refusé ; votre mot de passe n'a pas été envoyé

sync-imap-unexpected-data-following-starttls = Données inattendues après STARTTLS

sync-imap-rights-are-written-as-letters-rfc = Les droits s'écrivent sous forme de lettres (RFC 4314 §2.1), comme « lrs ».

sync-imap-enter-a-name-for-the-label = Saisissez un nom pour l'étiquette.

sync-imap-labels-on-this-server-cant-contain = Les étiquettes de ce serveur ne peuvent pas contenir d'espaces, d'accents ni ( ) {"{"} {"}"} % * " \ ]. Essayez « { $suggestion } ».

sync-imap-is-used-by-mail-apps-themselves = « { $label } » est utilisé par les apps de messagerie elles-mêmes. Choisissez un autre nom.

sync-imap-is-one-of-gmails-own-labels = « { $label } » est l'une des étiquettes propres de Gmail.

sync-imap-invalid-mailbox-name-from-the-server = Nom de boîte aux lettres non valide provenant du serveur

sync-imap-the-server-did-not-supply-a = Le serveur n'a envoyé aucun UIDVALIDITY valide ; le courrier ici est conservé.

sync-imap-invalid-imap-fetch = IMAP FETCH non valide

sync-imap-invalid-imap-response = Réponse IMAP non valide

sync-imap-the-message-is-too-large-for = Le message est trop volumineux pour ce serveur.

sync-imap-a-folder-with-that-name-already = Un dossier de ce nom existe déjà.

sync-imap-that-folder-doesnt-exist-on-the = Ce dossier n'existe plus sur le serveur.

sync-imap-the-folder-doesnt-exist-on-the = Le dossier n'existe pas sur le serveur ; créez-le d'abord.

sync-imap-this-account-isnt-allowed-to-do = Ce compte n'est pas autorisé à faire cela ici.

sync-imap-someone-or-something-else-is-using = Quelqu'un ou quelque chose d'autre utilise ce dossier en ce moment ; réessayez sous peu.

sync-imap-the-server-cant-do-that-its = Le serveur ne peut pas faire cela (ses règles ne le permettent pas).

sync-imap-that-goes-past-one-of-the = Cela dépasse l'une des limites du serveur.

sync-imap-some-of-those-messages-were-deleted = Certains de ces messages ont été supprimés entre-temps.

sync-imap-the-server-says-that-folder-is = Le serveur indique que ce dossier est endommagé ; demandez à son administrateur.

sync-imap-the-server-failed-try-again-later = Le serveur a échoué ; réessayez plus tard.

sync-imap-the-server-wants-an-encrypted-connection = Le serveur veut une connexion chiffrée pour cela.

sync-imap-the-server-asks-you-to-contact = Le serveur vous demande de contacter son administrateur.

sync-imap-delete-the-folders-inside-it-first = Supprimez d'abord les dossiers qu'il contient.

sync-imap-that-folder-can-only-be-read = Ce dossier ne peut qu'être lu, pas modifié.

sync-imap-this-folder-cant-keep-message-numbers = Ce dossier ne peut pas conserver les numéros de message ; il peut être relu en entier.

sync-imap-the-server-cant-search-for-text = Le serveur ne peut pas rechercher de texte dans cet alphabet.

sync-imap-ext-the-server-only-accepts-utf-8 = Le serveur n'accepte que les sessions UTF-8 et a refusé d'en activer une.

sync-imap-ext-the-server-only-accepts-utf-8-2 = Le serveur n'accepte que les sessions UTF-8 et n'en a pas activé.

sync-imap-ext-invalid-imap-sequence-set = Ensemble de séquences IMAP non valide

sync-imap-ext-invalid-imap-uid-0 = UID IMAP 0 non valide

sync-imap-ext-the-servers-search-result-is-too = Le résultat de recherche du serveur est trop volumineux

sync-imap-ext-invalid-imap-search = Recherche IMAP non valide

sync-imap-ext-invalid-imap-uid-in-search-response = UID IMAP non valide dans la réponse de recherche

sync-imap-ext-invalid-imap-sort-response = Réponse IMAP SORT non valide

sync-imap-ext-invalid-imap-thread-response = Réponse IMAP THREAD non valide

sync-imap-ext-invalid-metadata-entry = Entrée METADATA non valide

sync-imap-ext-the-server-didnt-describe-this-messages = Le serveur n'a pas décrit les parties de ce message.

sync-imap-ext-invalid-imap-section = Section IMAP non valide

sync-imap-ext-this-part-is-larger-than-picacho = Cette partie est plus volumineuse que ce que Picacho télécharge ({ $megabytes } Mo).

sync-imap-ext-the-message-no-longer-exists-on = Le message n'existe plus sur le serveur

sync-imap-ext-the-server-named-an-invalid-transfer = Le serveur a désigné un encodage de transfert non valide.

sync-imap-ext-this-connection-cant-send-text-with = Cette connexion ne peut pas envoyer de texte accentué à la recherche du serveur.

sync-imap-extra-this-connection-cant-send-this-note = Cette connexion ne peut pas envoyer au serveur une note de plusieurs lignes ou accentuée.

sync-jmap-the-jmap-server-sent-picacho-on = Le serveur JMAP a renvoyé Picacho vers { $target } sans https:// ; la redirection n'a donc pas été suivie.

sync-jmap-the-jmap-server-sent-picacho-on-2 = Le serveur JMAP a renvoyé Picacho vers { $target } ; saisissez plutôt cette adresse comme serveur.

sync-jmap-jmap-failed =
    { $what ->
        [sign-in] Échec de la connexion JMAP
        [download] Échec du téléchargement JMAP
        [upload] Échec du téléversement JMAP
        [event-stream] Échec du flux d'événements JMAP
       *[request] Échec de la requête JMAP
    }

sync-jmap-the-jmap-server-answered = Le serveur JMAP a répondu { $status } : { $detail }

sync-jmap-enter-your-password-or-api-token = Saisissez votre mot de passe ou jeton d'API.

sync-jmap-your-sign-in-expired-reconnect-the = Votre connexion a expiré. Reconnectez le compte.

sync-jmap-the-jmap-server-redirected-without-saying = Le serveur JMAP a redirigé sans dire où.

sync-jmap-the-jmap-server-didnt-accept-the = Le serveur JMAP n'a pas accepté la connexion. Vérifiez le mot de passe, ou utilisez un jeton d'API si le serveur en demande un.

sync-jmap-doesnt-offer-jmap-no-well-known = { $host } ne propose pas JMAP (pas de /.well-known/jmap).

sync-jmap-couldnt-read-the-jmap-servers-session = Impossible de lire la session du serveur JMAP.

sync-jmap-the-jmap-servers-session-isnt-json = La session du serveur JMAP n'est pas du JSON que Picacho peut lire.

sync-jmap-the-jmap-server-redirected-too-many = Le serveur JMAP a redirigé trop de fois.

sync-jmap-this-jmap-server-doesnt-offer-mail = Ce serveur JMAP ne propose pas de courrier.

sync-jmap-this-jmap-account-has-no-mail = Ce compte JMAP n'a pas de courrier.

sync-jmap-this-shared-mail-account-is-no = Ce compte de messagerie partagé n'est plus partagé avec vous.

sync-jmap-the-jmap-session-has-no = La session JMAP n'a pas de { $key }.

sync-jmap-the-jmap-sessions-isnt-an-address = Le { $key } de la session JMAP n'est pas une adresse.

sync-jmap-the-jmap-servers-doesnt-use-https = Le { $key } du serveur JMAP n'utilise pas https://.

sync-jmap-this-jmap-server-takes-only-method = { $max_calls ->
    [one] Ce serveur JMAP n'accepte qu'un appel de méthode à la fois.
   *[other] Ce serveur JMAP n'accepte que { $max_calls } appels de méthode à la fois.
    }

sync-jmap-this-request-is-larger-than-the = Cette requête est plus volumineuse que ce que le serveur JMAP accepte ({ $max_request } octets au plus).

sync-jmap-the-jmap-server-no-longer-accepts = Le serveur JMAP n'accepte plus la connexion.

sync-jmap-couldnt-read-the-jmap-servers-reply = Impossible de lire la réponse du serveur JMAP.

sync-jmap-the-jmap-servers-reply-isnt-json = La réponse du serveur JMAP n'est pas du JSON.

sync-jmap-the-jmap-servers-reply-has-no = La réponse du serveur JMAP n'a pas de réponses de méthode.

sync-jmap-the-jmap-server-didnt-answer = Le serveur JMAP n'a pas répondu à { $name }.

sync-jmap-the-jmap-servers-mailboxes-arent-in = Les boîtes aux lettres du serveur JMAP ne sont pas sous une forme que Picacho peut lire.

sync-jmap-this-server-takes-folder-names-of = Ce serveur accepte des noms de dossier de { $max_size_mailbox_name } octets au plus.

sync-jmap-this-server-makes-new-folders-only = Ce serveur ne crée de nouveaux dossiers qu'à l'intérieur d'autres.

sync-jmap-you-may-not-make-folders-inside = Vous n'avez pas le droit de créer des dossiers dans « { $name } ».

sync-jmap-this-server-takes-folders-only-deep = Ce serveur n'accepte les dossiers que sur { $most } niveaux.

sync-jmap-the-server-didnt-make-the-folder = Le serveur n'a pas créé le dossier : { $error }

sync-jmap-the-server-didnt-say-which-folder = Le serveur n'a pas indiqué quel dossier il a créé.

sync-jmap-you-may-not-the-folder =
    { $what ->
        [rename] Vous n'avez pas le droit de renommer le dossier « { $name } ».
        [move] Vous n'avez pas le droit de déplacer le dossier « { $name } ».
       *[subscribe] Vous n'avez pas le droit de vous abonner au dossier « { $name } ».
    }

sync-jmap-the-server-didnt-the-folder =
    { $what ->
        [rename] Le serveur n'a pas renommé le dossier : { $error }
        [move] Le serveur n'a pas déplacé le dossier : { $error }
       *[subscribe] Le serveur n'a pas abonné au dossier : { $error }
    }

sync-jmap-you-may-not-delete-the-folder = Vous n'avez pas le droit de supprimer le dossier « { $name } ».

sync-jmap-the-folder-still-has-mail-in = Le dossier contient encore du courrier. Déplacez ou supprimez d'abord son courrier.

sync-jmap-the-folder-has-folders-inside-it = Le dossier contient des dossiers. Supprimez-les d'abord.

sync-jmap-the-server-didnt-delete-the-folder = Le serveur n'a pas supprimé le dossier : { $error }

sync-jmap-the-jmap-server-didnt-answer-the = Le serveur JMAP n'a pas répondu à la requête.

sync-jmap-the-jmap-servers-messages-arent-in = Les messages du serveur JMAP ne sont pas sous une forme que Picacho peut lire.

sync-jmap-you-may-not-put-messages-in = Vous n'avez pas le droit de placer des messages dans le dossier « { $name } ».

sync-jmap-the-server-didnt-change =
    Le serveur n'a pas modifié { $count ->
        [one] { $count } message
       *[other] { $count } messages
    } : { $reasons }

sync-jmap-the-server-didnt-delete =
    Le serveur n'a pas supprimé { $count ->
        [one] { $count } message
       *[other] { $count } messages
    } : { $reasons }

sync-jmap-message-no-longer-exists-on-the = Le message n'existe plus sur le serveur

sync-jmap-message-exceeds-the-download-limit = Le message dépasse la limite de téléchargement.

sync-jmap-jmap-download-failed = Échec du téléchargement JMAP

sync-jmap-the-jmap-download-address-isnt-an = L'adresse de téléchargement JMAP n'est pas une adresse.

sync-jmap-the-jmap-server-redirected-the-download = Le serveur JMAP a redirigé le téléchargement sans dire où.

sync-jmap-the-jmap-server-redirected-the-download-2 = Le serveur JMAP a redirigé le téléchargement vers une adresse qui n'est pas en https://.

sync-jmap-the-jmap-server-redirected-the-download-3 = Le serveur JMAP a redirigé le téléchargement trop de fois.

sync-jmap-the-message-is-larger-than-the = Le message est plus volumineux que ce que le serveur accepte.

sync-jmap-couldnt-read-the-jmap-servers-answer = Impossible de lire la réponse du serveur JMAP au téléversement.

sync-jmap-the-jmap-uploads-reply-isnt-json = La réponse du téléversement JMAP n'est pas du JSON.

sync-jmap-the-jmap-server-didnt-say-where = Le serveur JMAP n'a pas indiqué où est allé le téléversement.

sync-jmap-this-server-keeps-a-message-in =
    { $most ->
        [one] Ce serveur conserve un message dans { $most } dossier au plus.
       *[other] Ce serveur conserve un message dans { $most } dossiers au plus.
    }

sync-jmap-the-attachments-are-larger-than-this = Les pièces jointes sont plus volumineuses que ce que ce serveur envoie ({ $megabytes } Mo au plus).

sync-jmap-this-jmap-server-doesnt-send-mail = Ce serveur JMAP n'envoie pas de courrier.

sync-jmap-the-jmap-servers-identities-arent-in = Les identités du serveur JMAP ne sont pas sous une forme que Picacho peut lire.

sync-jmap-this-jmap-server-cant-promise-this = Ce serveur JMAP ne peut pas garantir que ce message reste chiffré de bout en bout (il n'offre pas REQUIRETLS) ; il n'a donc pas été envoyé. Désactivez Exiger le chiffrement en transit (Réglages → Envoi) pour l'envoyer quand même.

sync-jmap-this-jmap-server-cant-hold-a = Ce serveur JMAP ne peut pas conserver un message aussi longtemps avant de l'envoyer.

sync-jmap-the-time-to-send-is-out = L'heure d'envoi est hors limites.

sync-jmap-the-account-has-neither-a-drafts = Le compte n'a ni dossier Brouillons ni dossier Envoyés à partir duquel envoyer.

sync-jmap-the-jmap-server-didnt-answer-the-2 = Le serveur JMAP n'a pas répondu à l'envoi.

sync-jmap-the-server-didnt-send-the-message = Le serveur n'a pas envoyé le message.

sync-jmap-the-server-didnt-send-the-message-2 = Le serveur n'a pas envoyé le message : { $error }

sync-jmap-the-server-didnt-say-whether-it = Le serveur n'a pas indiqué s'il a envoyé le message.

sync-jmap-the-server-kept-its-record-of = Le serveur a conservé sa trace de l'envoi : { $error }

sync-jmap-the-server-couldnt-take-the-message = Le serveur n'a pas pu reprendre le message : { $error }

sync-jmap-the-server-didnt-change-the-sending = Le serveur n'a pas modifié l'adresse d'envoi : { $error }

sync-jmap-the-server-doesnt-let-this-account = Le serveur ne permet pas à ce compte d'envoyer sous { $email }.

sync-jmap-the-server-didnt-add-the-sending = Le serveur n'a pas ajouté l'adresse d'envoi : { $error }

sync-jmap-the-server-didnt-say-which-sending = Le serveur n'a pas indiqué quelle adresse d'envoi il a ajoutée.

sync-jmap-the-server-didnt-remove-the-sending = Le serveur n'a pas supprimé l'adresse d'envoi : { $error }

sync-jmap-the-jmap-servers-reading-of-the = L'interprétation du message par le serveur JMAP n'est pas sous une forme que Picacho peut lire.

sync-jmap-the-server-didnt-take-the-data = Le serveur n'a pas pris les données : { $error }

sync-jmap-the-server-didnt-say-where-it = Le serveur n'a pas indiqué où il a conservé les données.

sync-jmap-the-servers-data-isnt-base64 = Les données du serveur ne sont pas en base64.

sync-jmap-the-servers-data-doesnt-match-its = Les données du serveur ne correspondent pas à leur empreinte ; elles ont été modifiées en route.

sync-jmap-this-jmap-server-cant-send-read = Ce serveur JMAP ne peut pas envoyer d'accusés de lecture.

sync-jmap-the-server-didnt-send-the-read = Le serveur n'a pas envoyé l'accusé de lecture : { $error }

sync-jmap-the-jmap-servers-away-reply-isnt = La réponse d'absence du serveur JMAP n'est pas sous une forme que Picacho peut lire.

sync-jmap-this-jmap-server-doesnt-offer-an = Ce serveur JMAP ne propose pas de réponse automatique d'absence.

sync-jmap-the-server-didnt-save-the-away = Le serveur n'a pas enregistré la réponse d'absence : { $error }

sync-jmap-this-jmap-server-doesnt-push-changes = Ce serveur JMAP ne pousse pas les modifications.

sync-jmap-the-jmap-event-stream-answered = Le flux d'événements JMAP a répondu { $status }.

sync-jmap-the-jmap-event-stream-sent-more = Le flux d'événements JMAP a envoyé plus qu'un événement ne peut contenir.

sync-jmap-this-jmap-server-doesnt-offer-server = Ce serveur JMAP ne propose pas de filtres serveur (JMAP for Sieve Scripts).

sync-jmap-the-jmap-servers-filter-scripts-arent = Les scripts de filtrage du serveur JMAP ne sont pas sous une forme que Picacho peut lire.

sync-jmap-these-filters-are-larger-than-the = Ces filtres sont plus volumineux que ce que le serveur conserve ({ $most } octets au plus). Supprimez des règles.

sync-jmap-this-server-takes-filter-names-of = Ce serveur accepte des noms de filtre de { $most } octets au plus.

sync-jmap-the-filter-server-rejected-the-filters = Le serveur de filtres a rejeté les filtres : { $error }

sync-jmap-the-server-keeps-at-most-filter = Le serveur conserve au plus { $most } scripts de filtrage, et en a déjà autant. Supprimez-en un d'abord.

sync-jmap-the-server-didnt-save-the-filters = Le serveur n'a pas enregistré les filtres : { $error }

sync-jmap-the-server-didnt-take-the-message = Le serveur n'a pas pris le message : { $error }

sync-jmap-the-server-didnt-say-where-the = Le serveur n'a pas indiqué où le message est allé.

sync-jmap-the-jmap-server-didnt-answer-2 = Le serveur JMAP n'a pas répondu à { $method }.

sync-jmap-another-server = un autre serveur

sync-jmap-couldnt-reach-the-jmap-server = Impossible de joindre le serveur JMAP : { $error }

sync-jmap-the-server-didnt-copy-message = Le serveur n'a pas copié le message { $id } : { $error }

sync-jmap-the-jmap-event-stream-went-silent = Le flux d'événements JMAP est devenu silencieux.

sync-jmap-the-jmap-server-is-limiting-requests = Le serveur JMAP limite les requêtes ({ $status }) ; la synchronisation en arrière-plan attend un moment.

sync-jmap-the-jmap-server-refused-the-request = Le serveur JMAP a refusé la requête

sync-jmap-the-jmap-server-refused-method = Le serveur JMAP a refusé { $method }

sync-jmap-this-account-is-shared-with-you = Ce compte est partagé avec vous en lecture seule ; il ne peut donc pas être modifié ({ $method }).

sync-jmap-the-jmap-server-cant-say-what = Le serveur JMAP ne peut pas dire ce qui a changé ({ $method }) ; tout est donc relu.

sync-jscal-this-jmap-server-has-no-calendars = Ce serveur JMAP n'a pas d'agendas.

sync-jscal-this-jmap-server-doesnt-keep-those = Ce serveur JMAP ne les conserve pas.

sync-jscal-only-calendars-and-address-books-are = Seuls les agendas, les listes de tâches et les carnets d'adresses sont partagés de cette façon.

sync-jscal-the-server-didnt-share-it = Le serveur ne l'a pas partagé : { $error }

sync-jscal-this-jmap-server-has-no-directory = Ce serveur JMAP n'a pas d'annuaire de personnes.

sync-jscal-this-jmap-server-doesnt-share = Ce serveur JMAP ne partage pas d'agendas, de listes de tâches ni de carnets d'adresses : il n'a pas d'annuaire de personnes.

sync-jscal-not-an-id-the-server-gave = Ce n'est pas un identifiant donné par ce serveur.

sync-jscal-address-books-have-no-free-busy = Les carnets d'adresses sont partagés en lecture, ou en lecture et écriture ; la disponibilité est propre à un agenda.

sync-jscal-the-server-no-longer-has-it = Le serveur ne l'a plus. Relisez vos agendas ou carnets d'adresses.

sync-jscal-its-yours-already = Il est déjà à vous : partagez-le avec quelqu'un d'autre.

sync-jscal-the-server-didnt-change-the-event = Le serveur n'a pas modifié l'événement : { $error }

sync-jscal-the-server-didnt-add-the-event = Le serveur n'a pas ajouté l'événement : { $error }

sync-jscal-the-server-didnt-say-which-event = Le serveur n'a pas indiqué quel événement il a ajouté.

sync-jscal-the-server-didnt-remove-the-event = Le serveur n'a pas supprimé l'événement.

sync-jscal-the-server-didnt-make-the-calendar = Le serveur n'a pas créé l'agenda : { $error }

sync-jscal-no-calendar-id = Aucun identifiant d'agenda.

sync-jscal-this-jmap-server-has-no-contacts = Ce serveur JMAP n'a pas de contacts.

sync-jscal-the-server-didnt-change-the-contact = Le serveur n'a pas modifié le contact : { $error }

sync-jscal-no-address-book-on-the-server = Aucun carnet d'adresses du serveur ne peut recevoir de nouveaux contacts.

sync-jscal-the-server-didnt-add-the-contact = Le serveur n'a pas ajouté le contact : { $error }

sync-jscal-no-contact-id = Aucun identifiant de contact.

sync-jscal-this-contact-isnt-on-the-jmap = Ce contact n'est pas sur le serveur JMAP.

sync-jscal-the-server-didnt-remove-the-contact = Le serveur n'a pas supprimé le contact.

sync-jscal-the-server-didnt-make-the-address = Le serveur n'a pas créé le carnet d'adresses : { $error }

sync-jscal-no-address-book-id = Aucun identifiant de carnet d'adresses.

sync-jscal-your-calendar-server-cant-say-when = Votre serveur d'agenda ne peut pas dire quand les autres sont libres.

sync-jscal-the-server-didnt-rename-the-calendar = Le serveur n'a pas renommé l'agenda : { $error }

sync-jscal-the-server-didnt-delete-the-calendar = Le serveur n'a pas supprimé l'agenda : { $error }

sync-jscal-the-server-didnt-rename-the-address = Le serveur n'a pas renommé le carnet d'adresses : { $error }

sync-jscal-the-server-didnt-delete-the-address = Le serveur n'a pas supprimé le carnet d'adresses : { $error }

sync-jscal-this-jmap-server-doesnt-offer-calendars = Ce serveur JMAP ne propose pas d'agendas.

sync-jscal-this-jmap-server-doesnt-offer-contacts = Ce serveur JMAP ne propose pas de contacts.

sync-jscal-someone = Quelqu'un

sync-jscal-a-calendar = un agenda

sync-jscal-stopped-sharing-with-you = { $who } a cessé de partager { $name } avec vous.

sync-jscal-shared-with-you = { $who } a partagé { $name } avec vous.

sync-jscal-changed-what-you-may-do-with = { $who } a modifié ce que vous pouvez faire avec { $name }.

sync-jscal-an-event = un événement

sync-jscal-added = { $who } a ajouté { $title }.

sync-jscal-removed = { $who } a supprimé { $title }.

sync-jscal-changed = { $who } a modifié { $title }.

sync-jscal-refused = refusé

sync-jscal-this-jmap-server-has-no-tasks = Ce serveur JMAP n'a pas de tâches.

sync-jscal-the-server-didnt-make-the-task-list = Le serveur n'a pas créé la liste de tâches : { $error }

sync-jscal-the-server-didnt-rename-the-task-list = Le serveur n'a pas renommé la liste de tâches : { $error }

sync-jscal-the-server-didnt-delete-the-task-list = Le serveur n'a pas supprimé la liste de tâches : { $error }

sync-jscal-no-task-list-id = Aucun identifiant de liste de tâches.

sync-jscal-the-server-didnt-change-the-task = Le serveur n'a pas modifié la tâche : { $error }

sync-jscal-the-server-didnt-add-the-task = Le serveur n'a pas ajouté la tâche : { $error }

sync-jscal-the-server-didnt-say-which-task = Le serveur n'a pas indiqué quelle tâche il a ajoutée.

sync-jscal-the-server-didnt-remove-the-task = Le serveur n'a pas supprimé la tâche.

sync-jscal-you-may-not-make-task-lists = Ce compte ne vous permet pas de créer des listes de tâches.

sync-jscal-a-task = une tâche

sync-keys-the-key-found-is-too-large = La clé trouvée est trop volumineuse.

sync-keys-keys-openpgp-org-couldnt-be-reached = keys.openpgp.org n'a pas pu être joint.

sync-keys-keys-openpgp-org-answered = keys.openpgp.org a répondu { $status }.

sync-keys-enter-a-keyserver-address = Saisissez l'adresse d'un serveur de clés.

sync-keys-that-isnt-a-valid-keyserver-address = Ce n'est pas une adresse de serveur de clés valide.

sync-keys-keyservers-must-use-https-or-hkps = Les serveurs de clés doivent utiliser HTTPS (ou hkps://).

sync-keys-keyserver-address-has-no-host = L'adresse du serveur de clés n'a pas d'hôte.

sync-keys-couldnt-be-reached = { $host } n'a pas pu être joint.

sync-keys-answered = { $host } a répondu { $status }.

sync-keys-no-email-addresses-on-your-keys = Aucune adresse e-mail de vos clés n'a pu être exportée pour WKD.

sync-keys-keys-openpgp-org-answered-2 = keys.openpgp.org a répondu { $status } : { $why }

sync-keys-keys-openpgp-org-didnt-answer-as = keys.openpgp.org n'a pas répondu comme prévu.

sync-keys-keys-openpgp-org-couldnt-send-the = keys.openpgp.org n'a pas pu envoyer l'e-mail de confirmation ({ $status }).

sync-keys-a-whole-fingerprint-is-needed-to = Une empreinte entière est nécessaire pour rechercher une clé.

sync-keys-the-addresss-own-domain-wkd = le propre domaine de l'adresse (WKD)

sync-keys-the-addresss-domains-dnssec-signed-dns = le DNS signé DNSSEC du domaine de l'adresse (OPENPGPKEY)

sync-keys-the-addresss-domains-dns-openpgpkey-unverified = le DNS du domaine de l'adresse (OPENPGPKEY, non vérifié)

sync-keys-it-refused-the-key = il a refusé la clé

sync-mime-end-to-end-encryption = Chiffrement de bout en bout

sync-mime-encrypted-but-not-decrypted-here = Chiffré, mais non déchiffré ici

sync-mime-standard-encryption-tls = Chiffrement standard (TLS)

sync-mime-not-encrypted-in-transit = Non chiffré en transit

sync-mime-not-recorded = Non enregistré

sync-mime-attachment-deleted-note = La pièce jointe « { $name } » ({ $size }, { $kind }) a été supprimée de ce message le { $date }.

sync-mime-attachment-detached-note = La pièce jointe « { $name } » ({ $size }, { $kind }) a été détachée de ce message le { $date } et enregistrée sous : { $path }

sync-mime-choose-attachments-to-remove = Choisissez les pièces jointes à supprimer.

sync-mime-the-attachment-is-no-longer-in = La pièce jointe n'est plus dans ce message. Rouvrez le message.

sync-mime-only-attachments-can-be-removed = Seules les pièces jointes peuvent être retirées d'un message, pas son texte.

sync-mime-the-message-couldnt-be-rewritten = Le message n'a pas pu être réécrit sans ses pièces jointes ; il a été laissé tel quel.

sync-mime-still-holds-files = { $name } contient aussi { $files }. Supprimez-les également ou gardez-le.

sync-mime-formatted-version-differs = { $name } n'est pas identique dans la version texte et dans la version mise en forme ; il ne peut donc pas être supprimé.

sync-mime-line-endings-cant-be-kept = La suppression modifierait un autre fichier de ce message ; rien n'a donc été supprimé.

sync-mime-saved-file-is-incomplete = Il manquerait quelque chose au fichier enregistré ; celui-ci reste donc dans le message. Vous pouvez tout de même l'enregistrer ou le supprimer.

sync-models-couldnt-reach-the-model-download = Impossible de joindre le téléchargement du modèle

sync-models-the-model-download-answered = Le téléchargement du modèle a répondu { $status }

sync-models-the-model-download-is-larger-than = Le téléchargement du modèle est plus volumineux que prévu

sync-models-the-model-download-was-interrupted = Le téléchargement du modèle a été interrompu

sync-msg-this-msg-file-couldnt-be-read = Ce fichier .msg n'a pas pu être lu.

sync-msg-this-msg-file-is-too-large = Ce fichier .msg est trop volumineux pour être ouvert.

sync-msg-embedded-msg-files-are-nested-too = Les fichiers .msg intégrés sont imbriqués trop profondément.

sync-msg-unexpected-end-of-msg-file = Fin inattendue du fichier .msg

sync-msg-not-a-valid-outlook-msg-file = Ce n'est pas un fichier .msg Outlook valide (en-tête OLE2 manquant).

sync-msg-unsupported-msg-sector-size = Taille de secteur .msg non prise en charge.

sync-msg-unsupported-msg-mini-sector-size = Taille de mini-secteur .msg non prise en charge.

sync-msg-empty-msg-directory = Répertoire .msg vide.

sync-msg-missing-msg-stream = Flux .msg manquant

sync-msg-this-msg-file-is-larger-than = Ce fichier .msg est plus volumineux qu'il ne le dit.

sync-msg-sector-overflow = Débordement de secteur

sync-msg-truncated-msg-sector = Secteur .msg tronqué

sync-msg-mini-sector-overflow = Débordement de mini-secteur

sync-msg-an-embedded-message-in-this-msg = Un message intégré dans ce fichier .msg boucle sur lui-même.

sync-msg-truncated-compressed-rtf = RTF compressé tronqué

sync-msg-compressed-rtf-too-large = RTF compressé trop volumineux

sync-msg-unsupported-compressed-rtf-magic = Nombre magique RTF compressé non pris en charge

sync-mta-sts-the-policy-gives-twice = la politique donne { $key } deux fois

sync-mta-sts-unknown-policy-mode = mode de politique inconnu { $mode }

sync-mta-sts-max-age-isnt-a-number = max_age n'est pas un nombre

sync-mta-sts-not-an-stsv1-policy = ce n'est pas une politique STSv1

sync-mta-sts-the-policy-has-no-mode = la politique n'a pas de mode

sync-mta-sts-the-policy-names-no-mail-servers = la politique ne désigne aucun serveur de messagerie

sync-mta-sts-the-policy-has-no-max-age = la politique n'a pas de max_age

sync-mta-sts-the-policys-max-age-is-too = le max_age de la politique est trop grand

sync-mta-sts-isnt-a-domain-name-that-can = { $domain } n'est pas un nom de domaine pouvant publier une politique

sync-mta-sts-couldnt-fetch = impossible de récupérer { $url }

sync-mta-sts-answered = { $url } a répondu { $status }

sync-mta-sts-isnt-plain-text = { $url } n'est pas du texte brut

sync-mta-sts-couldnt-read = impossible de lire { $url }

sync-mta-sts-is-too-large = { $url } est trop volumineux

sync-mta-sts-isnt-a-domain-name = { $domain } n'est pas un nom de domaine

sync-oauth-the-servers-sign-in-keys-jwks = Les clés de connexion du serveur (jwks_uri) ne sont pas servies en https.

sync-oauth-the-servers-sign-in-doesnt-support = La connexion du serveur ne prend pas en charge PKCE avec S256, que Picacho exige.

sync-oauth-the-servers-sign-in-settings-have = Les réglages de connexion du serveur n'ont pas de point d'autorisation https.

sync-oauth-the-servers-sign-in-settings-have-2 = Les réglages de connexion du serveur n'ont pas de point de jeton https.

sync-oauth-doesnt-offer-browser-sign-in-for = { $host } ne propose pas la connexion par navigateur pour les apps de messagerie{ $detail }. Utilisez plutôt un mot de passe ou un jeton d'API.

sync-oauth-the-sign-in-services-address-isnt = L'adresse du service de connexion n'est pas valide.

sync-oauth-the-sign-in-services-address-must = L'adresse du service de connexion doit commencer par https://.

sync-oauth-its-sign-in-settings-are-for = ses réglages de connexion sont pour { $named }, pas pour { $issuer }

sync-oauth-isnt-a-sign-in-service-picacho = { $issuer } n'est pas un service de connexion que Picacho peut utiliser{ $detail }. Vérifiez l'adresse auprès de votre organisation.

sync-oauth-its-sign-in-settings-name-no = ses réglages de connexion ne désignent aucun émetteur

sync-oauth-its-sign-in-settings-are-for-2 = ses réglages de connexion sont pour { $issuer }, pas pour { $origin }

sync-oauth-the-server-registered-picacho-without-a = Le serveur a enregistré Picacho sans identifiant client.

sync-oauth-couldnt-reach-the-server-to-register = Impossible de joindre le serveur pour enregistrer Picacho pour la connexion.

sync-oauth-the-server-didnt-register-picacho-for = Le serveur n'a pas enregistré Picacho pour la connexion par navigateur.

sync-oauth-tokens-are-only-given-up-over = Les jetons ne sont remis que via https.

sync-oauth-unexpected-profile-picture-address = Adresse d'image de profil inattendue

sync-oauth-could-not-open-the-system-browser = Impossible d'ouvrir le navigateur du système

sync-oauth-sign-in-cancelled = Connexion annulée.

sync-oauth-sign-in-timed-out-please-try = La connexion a expiré. Réessayez.

sync-oauth-the-sign-in-answered-for-another = La connexion a répondu pour un autre serveur ({ $given }) ; personne n'a été connecté.

sync-oauth-the-sign-ins-id-token-couldnt = Le jeton d'identité de la connexion n'a pas pu être lu.

sync-oauth-the-sign-ins-id-token-came = Le jeton d'identité de la connexion vient d'un autre serveur ({ $issuer }).

sync-oauth-the-sign-ins-id-token-was = Le jeton d'identité de la connexion a été émis pour une autre app.

sync-oauth-the-sign-ins-id-token-doesnt = Le jeton d'identité de la connexion n'indique pas pour laquelle de ses apps il a été émis.

sync-oauth-the-sign-ins-id-token-has = Le jeton d'identité de la connexion n'a pas d'expiration.

sync-oauth-the-sign-ins-id-token-has-2 = Le jeton d'identité de la connexion a expiré. Vérifiez l'horloge de cet appareil.

sync-oauth-the-sign-ins-id-token-doesnt-2 = Le jeton d'identité de la connexion n'appartient pas à cette connexion.

sync-oauth-the-sign-ins-id-token-names = Le jeton d'identité de la connexion ne désigne aucun compte.

sync-oauth-only-google-accounts-are-asked-for = Seuls les comptes Google, et les comptes Outlook utilisant Microsoft Graph, se voient demander un accès supplémentaire de cette façon.

sync-oauth-doesnt-let-mail-apps-sign-in = { $host } ne permet pas aux apps de messagerie de se connecter dans le navigateur sans les avoir d'abord enregistrées. Utilisez plutôt un mot de passe ou un jeton d'API.

sync-oauth-your-organizations-sign-in-doesnt-let = La connexion de votre organisation ne permet pas aux apps de messagerie de s'enregistrer elles-mêmes. Demandez à votre administrateur un identifiant client pour Picacho (un client public avec une redirection http://127.0.0.1) et saisissez-le sous Réglages du serveur.

sync-oauth-the-sign-in-didnt-allow-everything = La connexion n'a pas autorisé tout ce que Picacho a demandé ({ $scopes } n'a pas été accordé). Reconnectez-vous et autorisez-le.

sync-oauth-could-not-reach-pinal-accounts-check = Impossible de joindre Pinal Accounts. Vérifiez votre connexion.

sync-oauth-pinal-accounts-is-not-answering-sign = Pinal Accounts ne répond pas aux demandes de connexion.

sync-oauth-pinal-accounts-is-misconfigured = Pinal Accounts est mal configuré

sync-oauth-pinal-accounts-returned-an-unexpected-sign = Pinal Accounts a renvoyé une adresse de connexion inattendue.

sync-oauth-pinal-accounts-answered-for-another-account = Pinal Accounts a répondu pour un autre compte.

sync-oauth-has-no-pinal-mail-address-pinal = { $account } n'a pas d'adresse Pinal Mail. Pinal Mail est destiné aux comptes créés avec une adresse @{ $domain }.

sync-oauth-pinal-did-not-let-picacho-stay = Pinal n'a pas permis à Picacho de rester connecté. Réessayez.

sync-oauth-sign-in-failed-at-the-token = La connexion a échoué à l'étape du jeton ({ $status } : { $code }{ $aadsts }). Réessayez.

sync-oauth-provider-did-not-return-an-access = Le fournisseur n'a pas renvoyé de jeton d'accès

sync-oauth-the-sign-in-issued-a-token =
    La connexion a émis { $kind ->
        [untyped] un jeton sans type
       *[other] un jeton { $kind }
    }, que Picacho ne peut pas utiliser ; il lui faut un jeton porteur.

sync-oauth-your-sign-in-expired-reconnect-the = Votre connexion a expiré. Reconnectez le compte.

sync-oauth-no-issuer = aucun émetteur

sync-oauth-sign-in-was-cancelled = La connexion a été annulée.

sync-oauth-sign-in-was-declined = La connexion a été refusée : { $error }

sync-oauth-sign-in-complete-you-can-return = Connexion établie. Retournez dans Picacho.

sync-oauth-sign-in-could-not-be-completed = La connexion a échoué. Retournez dans Picacho et réessayez.

sync-oauth-none-named = aucun nommé

sync-oauth-this-pinal-account = Ce compte Pinal

sync-pop-incomplete-or-oversized-pop3-status = État POP3 incomplet ou trop volumineux

sync-pop-invalid-pop3-status = État POP3 non valide

sync-pop-invalid-pop3-message-number = Numéro de message POP3 non valide

sync-pop-invalid-pop3-command = Commande POP3 non valide

sync-pop-the-server-refused-the-token = Le serveur a refusé le jeton ({ $reason })

sync-pop-invalid-pop3-sign-in-reply = Réponse de connexion POP3 non valide

sync-pop-pop3-connection-closed-unexpectedly = La connexion POP3 s'est fermée de façon inattendue

sync-pop-incomplete-pop3-response-line = Ligne de réponse POP3 incomplète

sync-pop-pop3-response-exceeds-the-download-limit = La réponse POP3 dépasse la limite de téléchargement

sync-pop-invalid-pop3-stat-reply = Réponse POP3 STAT non valide

sync-pop-invalid-pop3-uidl-encoding = Encodage POP3 UIDL non valide

sync-pop-invalid-pop3-uidl = POP3 UIDL non valide

sync-pop-invalid-pop3-uidl-entry = Entrée POP3 UIDL non valide

sync-pop-invalid-pop3-uidl-identity = Identité POP3 UIDL non valide

sync-pop-duplicate-pop3-uidl-identity-or-message = Identité POP3 UIDL ou numéro de message en double

sync-pop-doesnt-offer-encryption-stls-on-port = { $host } ne propose pas le chiffrement (STLS) sur le port { $port } ; Picacho ne s'y connectera pas. Utilisez le port 995 avec TLS dès le départ.

sync-pop-the-pop3-server-refused-to-start = Le serveur POP3 a refusé de démarrer le chiffrement (STLS) ; votre mot de passe n'a pas été envoyé

sync-pop-unexpected-data-from-the-pop3-server = Données inattendues du serveur POP3 avant le début du chiffrement

sync-pop-pop3-tls-handshake-failed = Échec de la négociation TLS POP3 : { $error }

sync-pop-doesnt-take-sign-in-tokens-sasl = { $host } n'accepte pas les jetons de connexion (SASL OAUTHBEARER ou XOAUTH2). Demandez à votre organisation si son serveur POP3 prend en charge l'authentification unique.

sync-pop-doesnt-offer-kerberos-sign-in-sasl = { $host } ne propose pas la connexion Kerberos (SASL GSSAPI). Désactivez Kerberos pour ce compte afin d'utiliser un mot de passe.

sync-pop-offers-no-sign-in-method-picacho = { $host } ne propose aucune méthode de connexion prise en charge par Picacho.

sync-pop-cant-take-a-sign-in-name = { $host } ne peut pas accepter un nom de connexion ou un mot de passe avec des caractères non ASCII (POP3 UTF8 USER).

sync-pop-the-pop3-mailbox-is-in-use = La boîte aux lettres POP3 est utilisée par une autre session

sync-pop-the-pop3-server-limits-how-often-this = Le serveur POP3 limite la fréquence de connexion de ce compte

sync-pop-the-pop3-server-has-a-temporary = Le serveur POP3 a un problème temporaire

sync-pop-the-pop3-server-has-a-lasting = Le serveur POP3 a un problème durable

sync-pop-the-pop3-server-cant-handle-utf-8 = Le serveur POP3 ne peut pas gérer l'UTF-8 ici

sync-pop-pop3-server-rejected-the-request = Le serveur POP3 a rejeté la requête

sync-proton-proton-ended-this-session-sign-in = Proton a mis fin à cette session. Reconnectez-vous pour continuer à utiliser ce compte.

sync-proton-this-build-has-no-pass-registration = Cette version de Picacho a été compilée sans enregistrement Proton Pass (PICACHO_PROTON_PASS_APP_TOKEN).

sync-proton-proton-wants-to-check-that-its = Proton veut vérifier que c'est bien vous, et sa vérification n'a pas été réussie. Réessayez pour la voir.

sync-proton-proton-didnt-accept-this-app-proton = Proton n'a pas accepté cette app ({ $message }). Proton Mail Bridge fonctionne toujours avec ce compte.

sync-proton-proton-refused-this-sign-in-start = Proton a refusé cette connexion { $step } ({ $error }). Recommencez avec votre mot de passe.

sync-proton-protons-check-was-closed-before-it = La vérification de Proton a été fermée avant d'être terminée. Reconnectez-vous pour la retenter.

sync-proton-proton-wants-to-check-that-its-2 = Proton veut vérifier que c'est bien vous, ce qui nécessite Microsoft Edge WebView2. Installez-le depuis go.microsoft.com/fwlink/p/?LinkId=2124703 et reconnectez-vous.

sync-proton-couldnt-find-picacho-to-show-protons = Impossible de trouver Picacho pour afficher la vérification de Proton

sync-proton-couldnt-open-a-window-for-protons = Impossible d'ouvrir une fenêtre pour la vérification de Proton

sync-proton-sign-in-cancelled = Connexion annulée.

sync-proton-proton-wants-to-check-that-its-3 = Proton veut vérifier que c'est bien vous, mais sa vérification n'a pas pu être affichée ici. Utilisez Proton Mail Bridge, ou connectez-vous une fois sur account.proton.me et réessayez.

sync-proton-proton-still-asks-to-check-that = Proton demande encore de vérifier que c'est bien vous après { $checks } essais. Patientez un moment, puis reconnectez-vous.

sync-proton-proton-didnt-accept-this-email-address = Proton n'a pas accepté cette adresse e-mail et ce mot de passe.

sync-proton-protons-sign-in-couldnt-be-verified = La connexion de Proton n'a pas pu être vérifiée ({ $why }). Rien n'a été envoyé ; réessayez.

sync-proton-couldnt-sign-in-to-proton = Impossible de se connecter à Proton

sync-proton-enter-the-code-from-your-authenticator = Saisissez le code de votre application d'authentification.

sync-proton-proton-didnt-accept-that-code-enter = Proton n'a pas accepté ce code. Saisissez le code actuel de votre application d'authentification.

sync-proton-proton-didnt-accept-that-security-key = Proton n'a pas accepté cette clé de sécurité ou clé d'accès. Utilisez-en une enregistrée auprès de ce compte.

sync-proton-enter-the-mailbox-password = Saisissez le mot de passe de la boîte aux lettres.

sync-proton-sign-in-to-proton-again = Reconnectez-vous à Proton.

sync-proton-this-accounts-keys-changed-at-proton = Les clés de ce compte ont changé chez Proton (un nouveau mot de passe ?). Reconnectez-vous.

sync-proton-this-message-is-no-longer-at = Ce message n'est plus chez Proton.

sync-proton-the-keys-of-the-address-this = Les clés de l'adresse à laquelle ce message a été envoyé sont verrouillées ou ont disparu.

sync-proton-that-attachment-is-no-longer-at = Cette pièce jointe n'est plus chez Proton.

sync-proton-proton-sent-an-attachment-key-that = Proton a envoyé une clé de pièce jointe qui n'a pas pu être lue.

sync-proton-that-folder-no-longer-exists-at = Ce dossier n'existe plus chez Proton.

sync-proton-this-proton-account-has-no-address = Ce compte Proton n'a aucune adresse à partir de laquelle écrire.

sync-proton-the-message-couldnt-be-read-to = Le message n'a pas pu être lu pour être enregistré chez Proton.

sync-proton-proton-didnt-say-whether-it-kept = Proton n'a pas indiqué s'il a conservé le message.

sync-proton-isnt-one-of-this-proton-accounts = { $from } n'est pas l'une des adresses de ce compte Proton.

sync-proton-couldnt-reach-proton = Impossible de joindre Proton : { $why }

sync-proton-proton-said-http-code = Proton a refusé cette connexion { $step }. Proton a indiqué : « { $message } » (HTTP { $status }, code { $code }). Recommencez avec votre mot de passe.

sync-proton-http-code = Proton a refusé cette connexion { $step } (HTTP { $status }, code { $code }). Recommencez avec votre mot de passe.

sync-proton-at-the-password = au mot de passe

sync-proton-at-the-authenticator-code = au code d'authentification

sync-proton-at-the-security-key = à la clé de sécurité

sync-proton-that-mailbox-password-didnt-unlock-this = Ce mot de passe de boîte aux lettres n'a pas déverrouillé les clés de ce compte.

sync-proton-the-password-signed-in-but-didnt = Le mot de passe a ouvert la session, mais n'a pas déverrouillé les clés de ce compte.

sync-proton-while-unlocking-the-account = lors du déverrouillage du compte

sync-proton-this-sign-in-has-ended = Cette connexion est terminée. Recommencez avec votre mot de passe.

sync-proton-push-this-copy-of-picacho-has-no = Cette version de Picacho n'a pas de projet Firebase pour le push.

sync-proton-push-couldnt-make-the-push-device-key = Impossible de créer la clé de l'appareil push : { $error }

sync-proton-push-couldnt-start-receiving-pushes = Impossible de commencer à recevoir les notifications push : { $error }

sync-public-net-the-address-leads-to-a-local = L'adresse mène à un réseau local.

sync-public-net-the-servers-answer-is-too-large = La réponse du serveur est trop volumineuse.

sync-sasl-the-server-kept-asking-for-more = Le serveur n'a cessé d'en demander davantage pendant la connexion.

sync-sasl-the-connections-channel-binding-isnt-known = La liaison de canal de la connexion n'est pas connue.

sync-sasl-the-servers-kerberos-sign-in-didnt = La connexion Kerberos du serveur n'a pas proposé ses couches de sécurité.

sync-sasl-the-servers-kerberos-security-layer-offer = L'offre de couche de sécurité Kerberos du serveur est malformée.

sync-sasl-the-server-requires-a-kerberos-security = Le serveur exige une couche de sécurité Kerberos que Picacho n'utilise pas (il n'en propose aucune sans elle).

sync-sasl-the-servers-scram-reply-isnt-text = La réponse SCRAM du serveur n'est pas du texte.

sync-sasl-the-server-refused-the-sign-in = Le serveur a refusé la connexion ({ $error }).

sync-sasl-the-servers-scram-reply-has-no = La réponse SCRAM du serveur n'a pas de signature.

sync-sasl-the-servers-scram-signature-isnt-base64 = La signature SCRAM du serveur n'est pas en base64.

sync-sasl-the-server-couldnt-prove-it-knows = Le serveur n'a pas pu prouver qu'il connaît votre mot de passe (signature SCRAM différente) ; connexion non établie.

sync-sasl-the-server-sent-an-unexpected-challenge = Le serveur a envoyé un défi { $name } inattendu.

sync-sasl-the-server-didnt-prove-it-knows = Le serveur n'a pas prouvé qu'il connaît votre mot de passe (pas de signature SCRAM) ; connexion non établie.

sync-sasl-the-server-accepted-the-kerberos-sign = Le serveur a accepté la connexion Kerberos avant de prouver son identité ; connexion non établie.

sync-sasl-the-server-accepted-before-the-sign-in-ended = Le serveur a accepté la connexion avant qu'elle soit terminée, sans prouver son identité ; connexion non établie.

sync-sasl-kerberos-made-a-malformed-first-token = Kerberos a produit un premier jeton malformé.

sync-sasl-the-servers-scram-challenge-isnt-text = Le défi SCRAM du serveur n'est pas du texte.

sync-sasl-the-server-refused-the-sign-in-2 = Le serveur a refusé la connexion ({ $error }).

sync-sasl-the-server-asked-for-a-scram = Le serveur a demandé une extension SCRAM que Picacho ne connaît pas.

sync-sasl-the-servers-scram-challenge-has-no = Le défi SCRAM du serveur n'a pas de nonce.

sync-sasl-the-servers-scram-nonce-doesnt-extend = Le nonce SCRAM du serveur ne prolonge pas celui de Picacho ; connexion non établie.

sync-sasl-the-servers-scram-challenge-has-no-2 = Le défi SCRAM du serveur n'a pas de sel.

sync-sasl-the-servers-scram-salt-isnt-base64 = Le sel SCRAM du serveur n'est pas en base64.

sync-sasl-the-servers-scram-challenge-has-no-3 = Le défi SCRAM du serveur n'a pas de nombre d'itérations.

sync-sasl-the-servers-scram-iteration-count-isnt = Le nombre d'itérations SCRAM du serveur n'est pas un nombre.

sync-sasl-the-server-asked-for-scram-iterations = Le serveur a demandé { $iterations } itérations SCRAM ; Picacho en autorise jusqu'à { $max_iterations }.

sync-sasl-the-password-has-a-character-scram = Le mot de passe contient un caractère que la connexion SCRAM ne peut pas utiliser.

sync-sasl-the-servers-sign-in-challenge-isnt = Le défi de connexion du serveur n'est pas en base64.

sync-sasl-it-needs = { $status } ; il faut : { $scope }

sync-sieve-the-server-named-a-filter-script = Le serveur a nommé un script de filtrage avec un saut de ligne.

sync-sieve-this-server-cant-run-another-script = Ce serveur ne peut pas exécuter un autre script que celui de Picacho.

sync-sieve-this-server-cant-send-vacation-replies = Ce serveur ne peut pas envoyer de réponses d'absence.

sync-sieve-write-the-vacation-replys-message = Écrivez le message de la réponse d'absence.

sync-sieve-enter-dates-like-2026-12-24 = Saisissez des dates comme 2026-12-24.

sync-sieve-this-server-cant-limit-vacation-replies = Ce serveur ne peut pas limiter les réponses d'absence à des dates.

sync-sieve-enter-the-time-zone-like-0100 = Saisissez le fuseau horaire comme +0100.

sync-sieve-this-server-cant-send-vacation-replies-2 = Ce serveur ne peut pas envoyer de réponses d'absence plus souvent que tous les jours.

sync-sieve-enter-the-address-the-vacation-reply = Saisissez l'adresse d'où provient la réponse d'absence.

sync-sieve-this-server-cant-keep-copies-of = Ce serveur ne peut pas conserver de copies des réponses d'absence.

sync-sieve-each-filter-needs-something-to-look = Chaque filtre a besoin de quelque chose à rechercher.

sync-sieve-this-server-cant-match-patterns-in = Ce serveur ne peut pas faire correspondre des motifs dans les filtres.

sync-sieve-this-server-cant-filter-on = Ce serveur ne peut pas filtrer sur { $label } ({ $ext }).

sync-sieve-enter-a-size-in-kilobytes-such = Saisissez une taille en kilo-octets, comme 5000.

sync-sieve-name-the-header-the-filter-looks = Indiquez l'en-tête que le filtre examine.

sync-sieve-this-server-cant-file-mail-into = Ce serveur ne peut pas classer le courrier dans des dossiers.

sync-sieve-isnt-a-folder-filters-can-use = « { $folder } » n'est pas un dossier que les filtres peuvent utiliser.

sync-sieve-this-server-cant-mark-mail-read = Ce serveur ne peut pas marquer le courrier comme lu depuis un filtre.

sync-sieve-this-server-cant-star-mail-from = Ce serveur ne peut pas suivre le courrier depuis un filtre.

sync-sieve-enter-the-one-address-mail-is = Saisissez l'unique adresse vers laquelle le courrier est redirigé.

sync-sieve-this-server-cant-send-a-copy = Ce serveur ne peut pas envoyer une copie et conserver aussi le message.

sync-sieve-this-server-cant-refuse-mail-from = Ce serveur ne peut pas refuser le courrier depuis un filtre.

sync-sieve-this-server-cant-label-mail-from = Ce serveur ne peut pas étiqueter le courrier depuis un filtre.

sync-sieve-the-filter-server-closed-the-connection = Le serveur de filtres a fermé la connexion.

sync-sieve-the-filter-servers-reply-is-too = La réponse du serveur de filtres est trop longue.

sync-sieve-the-filter-server-sent-too-much = Le serveur de filtres a envoyé trop de données.

sync-sieve-the-filter-server-refused-to =
    { $what ->
        [start-encryption] Le serveur de filtres a refusé de démarrer le chiffrement : { $explain }
        [list-scripts] Le serveur de filtres a refusé de lister les scripts de filtrage : { $explain }
        [read-filters] Le serveur de filtres a refusé de lire les filtres de Picacho : { $explain }
        [turn-off] Le serveur de filtres a refusé de désactiver les filtres : { $explain }
        [remove] Le serveur de filtres a refusé de supprimer les filtres : { $explain }
       *[turn-on] Le serveur de filtres a refusé d'activer les filtres : { $explain }
    }

sync-sieve-offers-no-filter-server-managesieve-on = { $host } ne propose aucun serveur de filtres (ManageSieve) sur le port { $port }

sync-sieve-the-filter-server-refused-the-connection = Le serveur de filtres a refusé la connexion : { $text }

sync-sieve-s-filter-server-doesnt-offer-encryption = Le serveur de filtres de { $host } ne propose pas le chiffrement (STARTTLS) ; Picacho ne s'y connectera pas.

sync-sieve-unexpected-data-from-the-filter-server = Données inattendues du serveur de filtres avant le début du chiffrement.

sync-sieve-tls-with-s-filter-server-failed = TLS avec le serveur de filtres de { $host } a échoué : { $error }

sync-sieve-the-filter-server-failed-after-starttls = Le serveur de filtres a échoué après STARTTLS : { $text }

sync-sieve-the-filter-server-offers-no-sign = Le serveur de filtres ne propose aucune méthode de connexion prise en charge par Picacho.

sync-sieve-the-filter-server-is-busy-try = Le serveur de filtres est occupé ; réessayez plus tard.

sync-sieve-the-filter-server-refused-the-sign = Le serveur de filtres a refusé la connexion : { $reply }

sync-sieve-the-filter-server-isnt-answering = Le serveur de filtres ne répond pas : { $explain }

sync-sieve-the-filter-server-sends-this-account = Le serveur de filtres envoie ce compte vers { $host }, en dehors de son domaine ; Picacho ne s'y connectera pas.

sync-sieve-this-accounts-filters-are-kept-on = Les filtres de ce compte sont conservés sur { $authority } ; définissez-le comme serveur de filtres.

sync-sieve-the-filter-server-didnt-say-what = Le serveur de filtres n'a pas indiqué ce que ses filtres peuvent faire.

sync-sieve-the-filter-server-cant-take-the = Le serveur de filtres ne peut pas accepter les filtres : { $explain }

sync-sieve-the-filter-server-rejected-the-filters = Le serveur de filtres a rejeté les filtres : { $explain }

sync-sieve-the-filter-server-refused-to-save = Le serveur de filtres a refusé d'enregistrer les filtres : { $explain }

sync-sieve-from = De

sync-sieve-to = À

sync-sieve-to-or-cc = À ou Cc

sync-sieve-cc = Cc

sync-sieve-bcc = Cci

sync-sieve-subject = Objet

sync-sieve-mailing-list = Liste de diffusion

sync-sieve-text = Texte

sync-sieve-larger-than-kb = Plus grand que (Ko)

sync-sieve-header = En-tête

sync-sieve-delivered-to = Remis à

sync-sieve-contains = contient

sync-sieve-is = est

sync-sieve-matches = correspond à

sync-sieve-matches-the-pattern = correspond au motif

sync-sieve-address-book = carnet d’adresses

sync-sieve-this-server-cant-look-in-lists = Ce serveur ne peut pas chercher dans des carnets d’adresses ou des listes avec ce filtre.

sync-sieve-isnt-a-list-filters-can-use = « { $list } » n’est pas une liste que les filtres peuvent utiliser.

sync-sieve-this-server-cant-notify = Ce serveur ne peut prévenir personne depuis un filtre.

sync-sieve-this-server-cant-leave-out-failure-notices = Ce serveur ne peut pas désactiver les avis d'échec pour le courrier qu'un filtre redirige.

sync-sieve-enter-the-address-notified = Saisissez l’unique adresse à prévenir.

sync-sieve-the-account-has-no-room-for = le compte n'a plus de place pour d'autres filtres

sync-sieve-the-server-is-busy-try-again = le serveur est occupé ; réessayez plus tard

sync-sieve-the-script-doesnt-exist = le script n'existe pas

sync-sieve-a-script-by-that-name-already = un script de ce nom existe déjà

sync-sieve-the-script-is-in-use = le script est en cours d'utilisation

sync-sieve-the-accounts-filters-are-kept-on = les filtres du compte sont conservés sur un autre serveur ({ $server })

sync-sieve-the-accounts-filters-are-kept-on-unnamed = les filtres du compte sont conservés sur un autre serveur (sans nom)

sync-sieve-parse-a-comment-in-the-script-isnt = Un commentaire du script n'est pas fermé.

sync-sieve-parse-a-string-in-the-script-isnt = Une chaîne du script n'est pas fermée.

sync-sieve-parse-a-text-string-in-the-script = Une chaîne text: du script n'est pas fermée.

sync-sieve-parse-the-script-has-a-character-sieve = Le script contient un caractère que Sieve n'utilise pas : { $character }

sync-sieve-parse-the-script-nests-too-deeply = Le script est imbriqué trop profondément.

sync-sieve-parse-line = Ligne { $line }

sync-sieve-parse-require-comes-first = « require » vient avant toute autre commande, en dehors de tout bloc.

sync-sieve-parse-require-names-extensions = « require » prend les noms des extensions que le script utilise, sous forme de chaîne ou de liste de chaînes.

sync-sieve-parse-this-server-doesnt-have = Ce serveur n'a pas l'extension « { $extension } ».

sync-sieve-parse-comes-only-after-an-if = « { $command } » ne vient que juste après un « if » ou « elsif ».

sync-sieve-parse-needs-a-test-and-a-block = « { $command } » n'est pas écrit comme Sieve l'attend : « if » et « elsif » prennent un test et un bloc, « else » un bloc seul.

sync-sieve-parse-takes-no-test = « { $command } » ne prend aucun test : manque-t-il un « ; » à sa fin ?

sync-sieve-parse-needs-the-extension = « { $command } » a besoin de l'extension « { $extension } » dans « require ».

sync-sieve-parse-ihave-names-extensions = « ihave » prend des noms d'extensions, sous forme de chaîne ou de liste de chaînes.

sync-sieve-parse-error-takes-a-message = « error » prend un seul message.

sync-sieve-parse-environment-takes = « environment » prend le nom d'un élément et les valeurs auxquelles le comparer.

sync-sieve-parse-convert-takes = « convert » prend le type à convertir, le type à produire et une liste de paramètres.

sync-sieve-parse-argument-doesnt-fit = « { $command } » ne peut pas avoir « { $argument } » ici.

sync-sieve-parse-write-it-like = Écrivez « { $argument } » ainsi : { $example }

sync-sieve-parse-needs-a-time-limit = « { $argument } » a aussi besoin de « :bytimerelative » ou de « :bytimeabsolute ».

sync-sieve-the-script-is-too-long = Le script est trop long : Picacho téléverse des scripts de { $kb } Ko au plus.

sync-sieve-the-script-has-a-control-character = Le script contient un caractère de contrôle, que Sieve n'autorise pas.

sync-sieve-parse-the-script-has-something-where-a = Le script contient quelque chose là où une commande devrait se trouver.

sync-sieve-parse-a-block-in-the-script-isnt = Un bloc du script n'est pas fermé.

sync-sieve-parse-a-command-in-the-script-doesnt = Une commande du script ne se termine ni par ; ni par un bloc.

sync-sieve-parse-a-list-in-the-script-isnt = Une liste du script n'est pas écrite correctement.

sync-sieve-parse-a-test-list-in-the-script = Une liste de tests du script n'est pas écrite correctement.

sync-sieve-parse-the-script-has-something-where-a-2 = Le script contient quelque chose là où un test devrait se trouver.

sync-sieve-parse-the-script-has-an-unmatched-closing = Le script a une accolade fermante sans correspondance.

sync-smtp-the-address-this-message-is-from = L'adresse d'où provient ce message a été supprimée de { $email } (Réglages → Envoi). Choisissez-en une autre dans De.

sync-smtp-the-address-in-from-isnt-valid = L'adresse dans De n'est pas valide.

sync-smtp-add-at-least-one-recipient = Ajoutez au moins un destinataire.

sync-smtp-isnt-a-valid-address = « { $to } » n'est pas une adresse valide.

sync-smtp-enter-a-valid-reply-to-address = Saisissez une adresse Répondre à valide.

sync-smtp-the-picture-cant-be-read = L'image { $path } ne peut pas être lue.

sync-smtp-attachments-are-too-large-to-send = Les pièces jointes sont trop volumineuses pour être envoyées par e-mail. Partagez-les plutôt par lien.

sync-smtp-the-attachment-cant-be-read = La pièce jointe { $path } ne peut pas être lue.

sync-smtp-the-outgoing-server-closed-the-connection = Le serveur d'envoi a fermé la connexion.

sync-smtp-the-outgoing-server-sent-an-invalid = Le serveur d'envoi a envoyé une réponse non valide.

sync-smtp-invalid-smtp-command = Commande SMTP non valide

sync-smtp-offers-no-sign-in-method-picacho = { $host } ne propose aucune méthode de connexion prise en charge par Picacho.

sync-smtp-offers-no-sign-in-method-it-offers = { $host } ne propose aucune méthode de connexion prise en charge par Picacho (il propose { $methods }).

sync-smtp-no-reply-to-the-message = Aucune réponse au message

sync-smtp-tls-with-failed = TLS avec { $host } a échoué : { $error }

sync-smtp-refused-the-connection = { $host } a refusé la connexion : { $explained }

sync-smtp-doesnt-offer-starttls-on-port-picacho = { $host } ne propose pas STARTTLS sur le port { $port } ; Picacho n'envoie que sur des connexions chiffrées. Si ce serveur utilise TLS dès le départ, activez « TLS dès le départ » pour lui.

sync-smtp-refused-starttls = { $host } a refusé STARTTLS : { $explained }

sync-smtp-unexpected-data-from-before-encryption-started = Données inattendues de { $host } avant le début du chiffrement ; rien n'a été envoyé.

sync-smtp-the-message-went-to-its-other = Le message est parti vers ses autres destinataires, mais pas vers { $address }.

sync-smtp-this-message-is-with-its-attachments = Ce message fait { $size } avec ses pièces jointes ; { $host } accepte jusqu'à { $limit }. Retirez une pièce jointe ou partagez-la par lien.

sync-smtp-cant-promise-this-message-stays-encrypted = { $host } ne peut pas garantir que ce message reste chiffré de bout en bout (il n'offre pas REQUIRETLS) ; il n'a donc pas été envoyé. Désactivez Exiger le chiffrement en transit (Réglages → { $email } → Envoi) pour l'envoyer quand même.

sync-smtp-cant-send-to-or-from-addresses = { $host } ne peut pas envoyer vers ou depuis des adresses avec des accents ou des lettres non latines (pas de SMTPUTF8).

sync-smtp-the-message-went-to-some-recipients = Le message n'est parti que vers certains destinataires.

sync-smtp-refused-to-start-another-message = { $host } a refusé de commencer un autre message : { $explained }

sync-smtp-the-server-refused-the-recipient = Le serveur a refusé le destinataire { $to }.

sync-smtp-the-message-went-to-some-recipients-2 = Le message est parti vers certains destinataires, mais le serveur a refusé { $to }.

sync-smtp-took-none-of-this-messages-recipients = { $host } n'a accepté aucun des destinataires de ce message (trop nombreux).

sync-smtp-isnt-a-valid-address-2 = « { $address } » n'est pas une adresse valide.

sync-smtp-cant-promise-this-message-stays-encrypted-2 = { $host } ne peut pas garantir que ce message reste chiffré de bout en bout (pas de REQUIRETLS) ; il n'a donc pas été envoyé.

sync-smtp-this-message-is-accepts-up-to = Ce message fait { $size } ; { $host } accepte jusqu'à { $limit }.

sync-smtp-cant-send-to-this-address-no = { $host } ne peut pas envoyer à cette adresse (pas de SMTPUTF8).

sync-smtp-cant-take-this-messages-8-bit = { $host } ne peut pas accepter le contenu 8 bits de ce message (pas de 8BITMIME).

sync-smtp-isnt-a-valid-address-3 = « { $address } » n'est pas une adresse valide.

sync-smtp-the-server-refused-to-send-from = Le serveur a refusé d'envoyer depuis { $address } : { $explained }

sync-smtp-the-server-refused-the-recipient-2 = Le serveur a refusé le destinataire { $address } : { $explained }

sync-smtp-enter-valid-recipient-email-addresses-separated = Saisissez des adresses e-mail de destinataires valides, séparées par des virgules

sync-smtp-the-outgoing-server-cant-hold-this = Le serveur d'envoi ne peut pas conserver ce message jusqu'à son échéance.

sync-smtp-mb = { $megabytes } Mo

sync-smtp-that-mailbox-doesnt-exist = Cette boîte aux lettres n'existe pas

sync-smtp-that-domain-doesnt-exist-or-takes = Ce domaine n'existe pas ou n'accepte aucun courrier

sync-smtp-that-address-isnt-valid = Cette adresse n'est pas valide

sync-smtp-that-person-has-moved-and-no = Cette personne a déménagé et ne reçoit plus de courrier là

sync-smtp-the-server-wont-send-from-this = Le serveur n'enverra pas depuis cette adresse

sync-smtp-that-domain-takes-no-mail-null = Ce domaine n'accepte aucun courrier (MX nul)

sync-smtp-that-mailbox-isnt-taking-mail-now = Cette boîte aux lettres n'accepte pas de courrier pour le moment

sync-smtp-that-mailbox-is-full = Cette boîte aux lettres est pleine

sync-smtp-the-message-is-too-large = Le message est trop volumineux

sync-smtp-the-servers-storage-is-full = Le stockage du serveur est plein

sync-smtp-the-recipients-server-couldnt-be-reached = Le serveur du destinataire n'a pas pu être joint

sync-smtp-the-recipients-domain-couldnt-be-routed = Le domaine du destinataire n'a pas pu être atteint par routage

sync-smtp-too-many-recipients-for-one-message = Trop de destinataires pour un seul message

sync-smtp-the-server-cant-take-this-messages = Le serveur ne peut pas accepter le format de ce message

sync-smtp-the-server-refused-this-by-its = Le serveur l'a refusé selon sa politique

sync-smtp-the-sign-in-wasnt-accepted = La connexion n'a pas été acceptée

sync-smtp-this-account-is-disabled = Ce compte est désactivé

sync-smtp-spf-says-this-server-may-not = SPF indique que ce serveur n'est pas autorisé à envoyer pour cette adresse

sync-smtp-the-message-failed-the-receiving-servers = Le message a échoué aux vérifications d'expéditeur du serveur destinataire

sync-smtp-the-server-cant-keep-the-message = Le serveur ne peut pas garder le message chiffré de bout en bout

sync-smtp-the-server-cant-take-this-now = Le serveur ne peut pas accepter cela maintenant ; peut-être plus tard

sync-smtp-the-outgoing-server-refused-ehlo = Le serveur d'envoi a refusé EHLO : { $explained }

sync-smtp-refused-the-sign-in-with = { $host } a refusé la connexion avec { $name } : { $why }

sync-smtp-the-server-refused-the-message = Le serveur a refusé le message : { $explained }

sync-smtp-the-server-couldnt-fetch-the-message = Le serveur n'a pas pu récupérer le message à envoyer : { $explained }

sync-smtp-smtp-delivery-failed-your-draft-has = L'envoi SMTP a échoué. Votre brouillon est conservé ; vérifiez les réglages du serveur et du compte.

sync-smtp-the-server-refused-to-send-from-2 = Le serveur a refusé d'envoyer depuis { $from } : { $explained }

sync-smtp-encrypted-mail-with-bcc-cant-be = Le courrier chiffré avec des destinataires en Cci ne peut pas être envoyé via { $service } sans révéler qui a reçu une copie cachée. Envoyez-le séparément à ces personnes, ou désactivez Chiffrer.

sync-stream-mail-server-response-exceeds-the-32 = La réponse du serveur de messagerie dépasse la limite de 32 Mo de commande de session


sync-stream-compressed-imap-stream = Flux IMAP compressé : { $error }

sync-stream-the-server-ended-compression = le serveur a mis fin à la compression

sync-websocket-the-jmap-server-agreed-to-more = Le serveur JMAP a accepté plus d'une extension WebSocket.

sync-websocket-the-jmap-server-turned-on-a = Le serveur JMAP a activé une extension WebSocket qui n'avait pas été demandée.

sync-websocket-the-jmap-server-asked-for-a = Le serveur JMAP a demandé une fenêtre de compression plus petite que celle que Picacho utilise.

sync-websocket-the-jmap-server-agreed-to-websocket = Le serveur JMAP a accepté la compression WebSocket avec un paramètre que Picacho ne connaît pas.

sync-websocket-the-jmap-server-agreed-to-websocket-2 = Le serveur JMAP a accepté la compression WebSocket sans ce qui avait été demandé.

sync-websocket-the-jmap-server-sent-a-websocket = Le serveur JMAP a envoyé un message WebSocket qui ne se décompresse pas.

sync-websocket-the-jmap-server-sent-too-large = Le serveur JMAP a envoyé un message WebSocket trop volumineux.

sync-websocket-the-websocket-address-isnt-valid = L'adresse WebSocket n'est pas valide.

sync-websocket-the-websocket-address-doesnt-use-wss = L'adresse WebSocket n'utilise pas wss://.

sync-websocket-the-websocket-address-has-no-host = L'adresse WebSocket n'a pas d'hôte.

sync-websocket-tls-with-failed = TLS avec { $host } a échoué : { $error }

sync-websocket-the-jmap-servers-websocket-address-isnt = L'adresse WebSocket du serveur JMAP n'est pas valide.

sync-websocket-the-jmap-server-no-longer-accepts = Le serveur JMAP n'accepte plus la connexion.

sync-websocket-the-jmap-server-didnt-open-the = Le serveur JMAP n'a pas ouvert le WebSocket : { $reply }

sync-websocket-the-jmap-servers-websocket-answer-is = La réponse WebSocket du serveur JMAP est trop longue.

sync-websocket-the-jmap-servers-answer-didnt-upgrade = La réponse du serveur JMAP n'est pas passée à un WebSocket.

sync-websocket-the-jmap-servers-websocket-answer-doesnt = La réponse WebSocket du serveur JMAP ne correspond pas à la requête.

sync-websocket-the-jmap-server-didnt-agree-to = Le serveur JMAP n'a pas accepté de parler JMAP via le WebSocket.

sync-websocket-the-jmap-server-sent-a-websocket-2 = Le serveur JMAP a envoyé une trame WebSocket avec des bits réservés activés.

sync-websocket-the-jmap-server-sent-a-masked = Le serveur JMAP a envoyé une trame WebSocket masquée.

sync-websocket-the-jmap-server-sent-an-invalid = Le serveur JMAP a envoyé une trame de contrôle WebSocket non valide.

sync-websocket-the-jmap-server-sent-a-websocket-3 = Le serveur JMAP a envoyé une continuation WebSocket sans message.

sync-websocket-the-jmap-server-started-a-websocket = Le serveur JMAP a commencé un message WebSocket à l'intérieur d'un autre.

sync-websocket-the-jmap-server-sent-a-binary = Le serveur JMAP a envoyé un message WebSocket binaire.

sync-websocket-the-jmap-server-sent-text-that = Le serveur JMAP a envoyé du texte qui n'est pas en UTF-8.

sync-websocket-the-jmap-server-sent-an-unknown = Le serveur JMAP a envoyé une trame WebSocket inconnue.

sync-wire-mail-server-response-exceeds-the-32 = La réponse du serveur de messagerie dépasse la limite de 32 Mo de commande de session

sync-wire-mail-server-command-timed-out = La commande du serveur de messagerie a expiré

sync-rest-it-no-longer-exists-at-the = Il n'existe plus sur le serveur.

sync-rest-your-sign-in-expired-reconnect-the = Votre connexion a expiré. Reconnectez le compte dans les Réglages.

sync-rest-the-server-pointed-elsewhere = { $service } a renvoyé ailleurs ; la requête n'a pas été envoyée.

sync-rest-couldnt-reach = Impossible de joindre { $service }. Vérifiez votre connexion.

sync-rest-didnt-accept-the-sign-in = { $service } n'a pas accepté la connexion : { $message }

sync-rest-is-limiting-requests = { $service } limite les requêtes ({ $status }) ; Picacho réessaiera plus tard.

sync-rest-answered = { $service } a répondu { $status } : { $message }

sync-rest-the-answer-was-too-large = La réponse du serveur était trop volumineuse.

sync-gmail-gmail-left-a-request-unanswered = Gmail a laissé une partie d'une requête sans réponse. Réessayez.

sync-gmail-gmail-sent-no-source = Gmail n'a pas envoyé la source du message.

sync-gmail-gmail-answered-a-batch-in-a = Gmail a répondu sous une forme que Picacho ne lit pas.

sync-graph-signed-or-encrypted-mail-this-large = Un courrier signé ou chiffré aussi volumineux ne peut pas être envoyé en entier via Microsoft 365 : désactivez la mise en forme (il part alors en PGP intégré), envoyez les fichiers séparément, ou désactivez Signer et Chiffrer.

sync-graph-microsoft-gave-nowhere-to-upload = Microsoft 365 n'a fourni aucun endroit où téléverser la pièce jointe.

sync-graph-the-message-is-too-large-to = Le message est trop volumineux pour être enregistré d'un seul bloc chez Microsoft 365.

sync-ews-couldnt-reach-the-exchange-server = Impossible de joindre le serveur Exchange à { $url }. Vérifiez votre connexion.

sync-ews-exchange-didnt-accept-the-sign-in = Exchange n'a pas accepté la connexion. Vérifiez le nom d'utilisateur (DOMAINE\nom ou nom@domaine) et le mot de passe.

sync-ews-this-server-accepts-only-basic-sign-in = Ce serveur Exchange n'accepte que la connexion Basic, qui envoie votre mot de passe lui-même au lieu d'une preuve de celui-ci. Si vous faites confiance au serveur, activez « Autoriser la connexion Basic » et réessayez.

sync-ews-basic-sign-in-is-only-sent-over-https = La connexion Basic envoie votre mot de passe lui-même ; Picacho ne l'utilise donc qu'avec le propre serveur Exchange du compte via HTTPS.

sync-ews-exchange-wont-hold-the-stream-open = Exchange (ou quelque chose en chemin) met fin immédiatement à l'attente de nouveau courrier ; la boîte de réception est donc vérifiée toutes les demi-minutes à la place.

sync-ews-exchange-answered = Exchange a répondu { $status } : { $message }
sync-activesync-folders-changed = Les dossiers du serveur ont changé. Réessayez.
sync-activesync-device-not-allowed = Exchange n'a pas laissé Picacho synchroniser cette boîte. Votre organisation doit peut-être autoriser cet appareil.
sync-activesync-wipe-requested = Votre organisation a demandé d'effacer cet appareil. Picacho ne l'a pas fait et a arrêté de synchroniser ce compte.
sync-activesync-policy-refused = Votre organisation exige un mot de passe d'appareil ou un chiffrement que Picacho n'impose pas.
# $status: a number the server answered with
sync-activesync-answered = Exchange ActiveSync a répondu avec le statut { $status }.
sync-activesync-not-offered = Ce serveur ne propose pas Exchange ActiveSync.

sync-feed-isnt-a-calendar-address = { $url } n'est pas l'adresse d'un agenda : elle commence par webcal://, https:// ou http://.

sync-feed-couldnt-reach = Impossible de joindre { $host }

sync-feed-answered = { $host } a répondu { $status }

sync-feed-is-too-large = L'agenda de { $host } est trop volumineux pour s'y abonner.

sync-feed-isnt-a-calendar = Ce que { $host } a envoyé n'est pas un agenda.

sync-feed-proton-booking-page = C'est une page de réservation Proton Agenda, pour réserver un horaire dans un navigateur, pas un agenda auquel s'abonner. Le lien public d'un agenda Proton se termine par calendar.ics.

sync-google-youre-not-a-guest-of-this-event = Google ne vous indique pas comme invité de cet événement.

sync-google-photo-too-large = La photo de ce contact est trop volumineuse pour être envoyée à Google. Utilisez-en une plus petite.

sync-google-photo-unreadable = La photo de ce contact n'est pas une image que Picacho peut lire ; elle n'est donc pas envoyée à Google.

sync-proton-pim-proton-answered = Proton a répondu { $status } (code { $code }) : { $message }

sync-proton-pim-this-contact-couldnt-be-read-whole = Une partie de ce contact Proton n'a pas pu être lue ou vérifiée ici ; il n'est donc pas modifié ici : l'enregistrer ferait perdre cette partie. Modifiez-le dans Proton Mail.

sync-proton-pim-proton-didnt-take-the-contact = Proton n'a pas accepté le contact : { $message }

sync-proton-pim-proton-didnt-take-the-event = Proton n'a pas accepté l'événement : { $message }

sync-proton-pim-this-calendars-keys-couldnt-be = Les clés de cet agenda n'ont pas pu être déverrouillées.

sync-proton-pim-this-proton-calendar-is-read-only = Cet agenda Proton est en lecture seule.

sync-proton-pim-proton-didnt-delete-the-contact = Proton n'a pas supprimé le contact.

sync-proton-calendar-not-a-proton-id = Proton a répondu avec un identifiant que Picacho n'accepte pas.

sync-proton-calendar-name-too-long = Le nom d'un agenda Proton fait { $most } caractères au plus.

sync-proton-calendar-no-address-for-a-calendar = Ce compte Proton n'a aucune adresse pouvant avoir un agenda.

sync-proton-calendar-not-an-address = Proton n'accepte pas { $email } comme adresse d'invité.

sync-proton-calendar-too-many-guests = Un événement Proton Agenda a { $most } invités au plus.

sync-proton-calendar-uid-unusable = L'identifiant de cet événement ne peut pas être conservé dans Proton Agenda.

sync-proton-calendar-not-an-answer = Proton Agenda accepte comme réponses : accepter, peut-être et refuser.

sync-proton-calendar-not-a-guest = Proton Agenda ne vous indique pas comme invité de cet événement.

sync-proton-aliases-this-sign-in-has-no-pass-access = Proton n'a pas donné à la connexion de Picacho l'accès à Proton Pass, où Proton conserve ses alias (manquant : { $missing }).

sync-proton-aliases-pass-has-an-extra-password = Proton a refusé Proton Pass pour cette session (code 9108) : il faut le mot de passe supplémentaire de Pass du compte (saisissez-le avec le compte Proton dans Réglages → Transfert), ou, sans lui, un enregistrement auquel Proton donne accès à Pass.

sync-proton-aliases-the-pass-extra-password-is-wrong = Proton n'a pas accepté le mot de passe supplémentaire de Proton Pass.

sync-proton-aliases-pass-is-locked = Proton Pass est verrouillé par un code PIN pour cette session. Déverrouillez-le dans Proton Pass, puis réessayez.

sync-proton-aliases-this-registration-has-no-pass-access = Proton ne donne à la session que Picacho utilise pour Proton Pass ({ $app }) aucun accès à Pass, et le compte n'a pas de mot de passe supplémentaire de Pass qui le permettrait. Ses portées : { $scopes }.

sync-proton-aliases-sign-in-to-proton-pass = Connectez-vous à Proton Pass pour gérer ces alias.

sync-proton-aliases-proton-ended-the-pass-session = Proton a mis fin à la session Proton Pass. Reconnectez-vous à Proton Pass pour gérer ces alias.

sync-proton-aliases-addresses-dont-have-that = { $email } est l'une des propres adresses Proton du compte, qui n'ont pas cela ; seuls les alias de Proton Pass l'ont.

sync-proton-aliases-proton-doesnt-let-this-account-delete-addresses = Proton ne permet pas à ce compte de supprimer des adresses. Désactivez-la plutôt.

sync-proton-aliases-not-a-proton-alias = { $email } n'est pas l'un des alias de ce compte Proton.

sync-proton-aliases-not-a-proton-contact = Ce contact n'est pas l'un de ceux d'un alias Proton.

sync-proton-aliases-not-a-proton-mailbox = Ce n'est pas l'une des boîtes aux lettres d'alias de Proton.

sync-proton-aliases-a-pass-key-wouldnt-open = Une clé Proton Pass n'a pas pu être ouverte avec les clés de ce compte.

sync-proton-aliases-proton-wont-make-more-aliases = Proton ne créera pas d'autres alias avec cette offre.

sync-proton-aliases-proton-no-longer-offers-that-domain = Proton n'offre plus ce domaine. Choisissez-en un autre.

sync-proton-aliases-proton-has-no-mailbox-to-forward = Proton n'a aucune boîte aux lettres vers laquelle transférer l'alias.

sync-proton-aliases-the-new-alias-was-made-but = Le nouvel alias a été créé, mais la réponse de Proton n'a pas pu être lue. Actualisez pour le voir.

sync-proton-aliases-proton-didnt-give-a-reverse-alias = Proton n'a pas donné d'adresse pour écrire à { $contact }.

sync-sieve-smaller-than-kb = Plus petit que (Ko)

sync-sieve-has-attachments = A des pièces jointes

sync-dav-the-server-didnt-add-it = Le serveur ne l'a pas ajouté.

sync-dav-the-server-didnt-say-where-it = Le serveur n'a pas indiqué où il l'a mis.

sync-dav-that-name-cant-be-used = Ce nom ne peut pas être utilisé.

sync-dav-the-server-didnt-change-the-binding = Le serveur ne l'a ni déplacé ni lié.

sync-dav-that-would-put-a-collection-inside = Cela placerait une collection dans elle-même.

sync-dav-something-already-has-that-name = Quelque chose porte déjà ce nom là-bas.

sync-dav-acl-that-conflicts-with-access-the = Cela entre en conflit avec un accès que le serveur garde fixe.

sync-dav-acl-the-server-only-takes-simpler = Le serveur n'accepte qu'un partage plus simple que cela.

sync-dav-acl-the-server-doesnt-offer-that = Le serveur n'offre pas ce type d'accès.

sync-dav-acl-the-server-doesnt-know-that = Le serveur ne connaît pas cette personne.

sync-dav-acl-the-server-requires-an-entry = Le serveur exige un accès qu'il garde pour lui.

sync-dav-acl-the-server-didnt-change-who = Le serveur n'a pas modifié qui a accès.

sync-jcal-the-data-is-malformed = Les données d'agenda ou de contact sont malformées.

sync-tzdist-the-answer-is-too-large = La réponse du service de fuseaux horaires est trop volumineuse.

sync-tzdist-the-address-isnt-valid = L'adresse du service de fuseaux horaires n'est pas valide.

sync-tzdist-the-address-must-start-with-https = L'adresse du service de fuseaux horaires doit commencer par https://.

sync-tzdist-the-service-pointed-elsewhere = Le service de fuseaux horaires a renvoyé vers un autre site.

sync-tzdist-couldnt-reach-the-time-zone-service = Impossible de joindre le service de fuseaux horaires.

sync-tzdist-the-service-doesnt-have-that-zone = Le service de fuseaux horaires n'a pas ce fuseau horaire.

sync-tzdist-the-service-answered = Le service de fuseaux horaires a répondu { $status }.

sync-tzdist-the-services-answer-couldnt-be-read = La réponse du service de fuseaux horaires n'a pas pu être lue.

sync-tzdist-the-service-doesnt-offer-time-zones = Le service de fuseaux horaires ne propose pas de fuseaux horaires.

sync-caldav-share-type-a-name-or-address = Saisissez un nom ou une adresse.

sync-caldav-share-the-server-didnt-keep-your-hours = Le serveur d'agenda n'a pas conservé vos heures de travail.

sync-ical-participants = Participants

sync-ical-places = Lieux

sync-ical-resources = Ressources

sync-ical-links = Liens

sync-ical-about = À propos

sync-ical-in-the-calendar =
    { $calendar ->
        [hebrew] dans le calendrier hébraïque
        [chinese] dans le calendrier chinois
        [dangi] dans le calendrier coréen
        [ethiopic] dans le calendrier éthiopien
        [ethioaa] dans le calendrier éthiopien
        [coptic] dans le calendrier copte
        [persian] dans le calendrier persan
        [indian] dans le calendrier national indien
        [buddhist] dans le calendrier bouddhiste
        [japanese] dans le calendrier japonais
        [roc] dans le calendrier minguo
        [julian] dans le calendrier julien
    [islamic] dans le calendrier islamique
    [islamic-civil] dans le calendrier islamique
    [islamic-tbla] dans le calendrier islamique
    [islamic-rgsa] dans le calendrier islamique
    [islamic-umalqura] dans le calendrier islamique (Oumm al-Qura)
       *[other] dans le calendrier { $calendar }
    }

sync-caldav-this-calendar-cant-repeat-events-in = Cet agenda ne peut pas répéter des événements selon le calendrier { $calendar }.

sync-webpush-the-push-message-is-malformed = Un message push du serveur est malformé.

sync-webpush-the-push-message-couldnt-be-decrypted = Un message push du serveur n'a pas pu être déchiffré.

sync-jmap-push-the-push-address-isnt-valid = L'adresse push n'est pas une adresse https:// valide.

sync-jmap-push-the-server-refused-the-subscription = Le serveur JMAP a refusé l'abonnement push : { $reason }

sync-imap-extra-that-filter-name-cant-be-used = Ce nom ne peut pas être utilisé.

sync-imap-extra-the-server-didnt-sign-out = Le serveur IMAP ne s'est pas déconnecté.

sync-imap-extra-the-server-wont-run-scripts-for = Le serveur n'exécutera pas de filtres pour ce dossier.

sync-imap-this-accounts-mail-is-on = Le courrier de ce compte est sur { $host }. Changez le serveur de réception pour celui-ci.

sync-imap-that-folder-is-kept-on-another = Ce dossier est conservé sur un autre serveur.

sync-smtp-thats-not-a-domain-name = Ce n'est pas un nom de domaine.

sync-smtp-the-server-cant-start-delivering-queued = { $host } ne peut pas être sollicité pour remettre le courrier en attente (pas de ETRN).

sync-smtp-the-server-refused-to-deliver-queued = Le serveur a refusé de remettre le courrier en attente : { $explained }

sync-smtp-odmr-doesnt-relay-mail-on-demand = { $host } ne relaie pas le courrier à la demande (pas de ATRN).

sync-smtp-odmr-the-relay-refused = Le relais a refusé de remettre le courrier : { $explained }

sync-smtp-odmr-the-relay-closed-the-connection = Le relais a fermé la connexion.

sync-smtp-odmr-a-relayed-message-is-too-large = Un message relayé est trop volumineux.

sync-smtp-odmr-the-relay-sent-too-many-messages = Le relais a envoyé trop de messages à la fois.

sync-ical-related-to = Lié à

sync-ical-related = { $kind } { $target }

sync-ical-related-with-gap = { $kind } { $target } ({ $minutes } min)

sync-ical-groups = Groupes

sync-ical-data = Données

sync-smtp-mtqp-not-a-tracking-server = Le serveur n'a pas répondu comme un serveur de suivi de messages.

sync-smtp-mtqp-the-server-closed-the-connection = Le serveur de suivi a fermé la connexion.

sync-smtp-mtqp-the-answer-is-too-long = La réponse du serveur de suivi est trop longue.

sync-smtp-mtqp-refused = { $host } a refusé de suivre le courrier : { $explained }

sync-smtp-mtqp-wouldnt-say = { $host } n'a pas voulu dire ce qu'est devenu le message : { $explained }

sync-smtp-mtqp-data-before-encryption = { $host } a envoyé des données avant le début du chiffrement.

sync-smtp-mtqp-couldnt-find = Impossible de trouver le serveur de suivi { $host }.

sync-smtp-mtqp-couldnt-connect = Impossible de se connecter au serveur de suivi { $host } : { $error }

sync-smtp-mtqp-not-tracked = Ce message n'a pas été envoyé avec suivi.

sync-ldap-the-directory-sent-an-answer = L'annuaire a envoyé une réponse qui n'a pas pu être lue.

sync-ldap-an-answer-from-the-directory-was-too-large = Une réponse de l'annuaire était trop volumineuse pour être lue.

sync-ldap-isnt-a-search-filter = « { $filter } » n'est pas un filtre de recherche, comme (objectClass=person).

sync-ldap-isnt-an-ldap-address = « { $url } » n'est pas une adresse d'annuaire, comme ldaps://ldap.example.com/dc=example,dc=com.

sync-ldap-the-address-asks-for-an-extension = L'adresse de l'annuaire exige l'extension { $name }, que Picacho ne prend pas en charge.

sync-ldap-the-directory-didnt-accept-the-user = L'annuaire n'a pas accepté le nom d'utilisateur ou le mot de passe.

sync-ldap-the-directory-wants-a-stronger-sign = L'annuaire exige une connexion plus forte qu'un mot de passe sur cette connexion.

sync-ldap-the-directory-has-no-entry = L'annuaire n'a pas d'entrée { $base }. Vérifiez le DN de base dans son adresse.

sync-ldap-the-directory-doesnt-let-this-user = L'annuaire ne permet pas à cet utilisateur de lire ses personnes.

sync-ldap-the-directory-sent-picacho-to-another = L'annuaire a renvoyé Picacho vers un autre serveur ({ $to }). Utilisez plutôt l'adresse de ce serveur.

sync-ldap-the-directory-is-busy-or-unavailable = L'annuaire est occupé ou indisponible : { $message }

sync-ldap-the-directory-answered = L'annuaire a répondu avec l'erreur { $code } : { $message }

sync-ldap-the-directory-closed-the-connection = L'annuaire a fermé la connexion. { $message }

sync-ldap-couldnt-connect-securely-to-the-directory = Impossible de se connecter de façon sécurisée à l'annuaire : { $error }

sync-ldap-a-client-certificate-needs-tls = La connexion avec un certificat client nécessite une connexion chiffrée : une adresse ldaps://, ou un annuaire proposant StartTLS.

sync-ldap-the-directory-doesnt-offer-starttls = L'annuaire ne propose pas StartTLS ; sa connexion ne peut donc pas être chiffrée. Utilisez une adresse ldaps:// s'il en a une. { $message }

sync-ldap-sign-in-with-both-a-user-and = Donnez à la fois un utilisateur (un DN, ou user@domain pour Active Directory) et un mot de passe, ou aucun des deux pour lire l'annuaire sans connexion.

sync-ldap-the-directory-didnt-say-where-its = L'annuaire n'a pas indiqué où se trouvent ses personnes. Ajoutez un DN de base à son adresse, comme ldaps://ldap.example.com/dc=example,dc=com.

sync-ldap-type-part-of-a-name-or-address = Saisissez une partie d'un nom ou d'une adresse pour rechercher dans l'annuaire.

sync-ldap-no-directory-server-was-found = Aucun serveur d'annuaire n'a été trouvé.

sync-ldap-name-the-directorys-server-or-its = Indiquez le serveur de l'annuaire (ldaps://ldap.example.com), ou donnez un DN de base avec son domaine (ldap:///dc=example,dc=com) ou connectez-vous en tant que user@domain pour qu'il puisse être trouvé.

sync-ldap-the-current-password-is-wrong = Le mot de passe actuel est incorrect.

sync-ldap-the-directory-refused-the-new-password = { $said ->
        [nothing] L'annuaire a refusé le nouveau mot de passe.
       *[why] L'annuaire a refusé le nouveau mot de passe : { $message }
    }

sync-ldap-the-directory-doesnt-let-you-change = L'annuaire ne vous permet pas de changer ce mot de passe.

sync-ldap-changing-the-password-needs-encryption = Le mot de passe ne peut être changé que sur une connexion chiffrée.

sync-ldap-the-directory-doesnt-change-passwords = L'annuaire ne propose pas de changer les mots de passe.

sync-ldap-the-directory-didnt-say-whether-the-password = L'annuaire n'a pas indiqué si le mot de passe a été changé. Si l'ancien ne fonctionne plus, utilisez le nouveau.

sync-ldap-write-a-new-password = Saisissez un nouveau mot de passe.

sync-google-share-not-someone-to-share-with = Ce n'est pas quelqu'un avec qui partager : saisissez son adresse.

sync-google-share-its-yours-already = Il est déjà à vous ; partagez-le avec quelqu'un d'autre.

sync-google-share-anyone = Tout le monde (public)

sync-google-share-everyone-at = Tout le monde chez { $domain }

sync-google-share-contacts-arent-delegated = Google ne permet pas à ce compte de déléguer ses contacts : Google Workspace ne laisse le faire qu'aux comptes que ses administrateurs autorisent, et les autres comptes Google ne le peuvent pas.

sync-graph-share-exchange-doesnt-allow-that-access = Exchange n'autorise pas cet accès pour eux.

sync-graph-share-your-organization = Votre organisation

sync-graph-share-its-yours-already = Il est déjà à vous ; partagez-le avec quelqu'un d'autre.

sync-graph-share-not-an-address = Saisissez l'adresse de la personne avec qui partager.

sync-ews-share-only-calendars-have-free-busy = Seuls les agendas sont partagés en disponibilité ; partagez-le en lecture, ou en lecture et écriture.

sync-ews-share-no-such-folder = Exchange n'a pas trouvé ce dossier.

sync-ews-share-this-folder-isnt-shared = Seuls les agendas et les dossiers de contacts sont partagés d'ici.

sync-ews-share-too-many-entries = Ce dossier est partagé avec plus de { $most } personnes et groupes ; modifiez son partage dans Outlook.

sync-ews-share-an-entry-names-no-one = Exchange a listé quelqu'un avec qui ce dossier est partagé sans dire qui ; son partage n'est donc pas modifié ici ; modifiez-le dans Outlook.

sync-ews-share-everyone-in-your-organization = Tout le monde dans votre organisation

sync-ews-share-people-outside-your-organization = Les personnes extérieures à votre organisation

sync-ews-share-its-yours-already = Il est déjà à vous ; partagez-le avec quelqu'un d'autre.

sync-ews-share-not-an-address = Saisissez l'adresse de la personne avec qui partager.

sync-oauth-dropbox-port-busy = Une autre app utilise le port { $port }, où Dropbox renvoie la connexion. Fermez-la et réessayez.

sync-oauth-dropbox-not-registered = Cette version de Picacho n'a pas de clé d'application Dropbox (PICACHO_DROPBOX_APP_KEY dans Réglages → Développeur → Configuration).

sync-proton-drive-no-access = Proton ne donne à la session avec laquelle Picacho s'est connecté ({ $app }) aucun accès à Proton Drive. Ses portées : { $scopes }.

# src/sync/fido_secret.rs: security keys' hmac-secret.

fido-secret-this-security-key-isnt-set-up = Cette clé de sécurité n'est pas configurée pour cela. Utilisez-en une autre, ou configurez celle-ci dans Réglages → Confidentialité.

fido-secret-this-security-key-has-no-hmac-secret = Cette clé de sécurité ne peut pas garder de secret pour Picacho (il lui manque l'extension hmac-secret de FIDO2). La plupart des clés FIDO2 l'ont ; les anciennes clés U2F seulement ne l'ont pas.

fido-secret-this-security-key-no-longer-verifies = Cette clé de sécurité a été configurée avec son code PIN, mais n'en a plus (a-t-elle été réinitialisée ?). Définissez-lui à nouveau un code PIN, ou utilisez une autre clé.

fido-secret-the-security-key-didnt-answer = La clé de sécurité n'a pas répondu. Réessayez.

sync-smtp-the-plus-address-tag-isnt-valid = « { $tag } » ne peut pas être une étiquette d’adresse plus : utilisez des lettres, chiffres, « - », « _ » ou « . », jusqu’à 40, sur une adresse sans « + » propre.

sync-dav-server-collections-made-elsewhere = Les agendas, listes de tâches, carnets et carnets d'adresses se créent dans Picacho ou sur leur compte.
sync-dav-server-collections-deleted-elsewhere = Les agendas, listes de tâches, carnets et carnets d'adresses se suppriment dans Picacho ou sur leur compte.
sync-dav-server-read-only = Cette collection est en lecture seule pour cette app.
sync-dav-server-utf8 = Les éléments sont envoyés en texte UTF-8.
sync-dav-server-wrong-kind = Ce n'est pas un élément du type de cette collection.
sync-dav-server-report-of-collection = Les rapports se demandent à un agenda ou un carnet d'adresses.
sync-dav-server-report-not-offered = Ce rapport n'est pas proposé.
sync-dav-server-this-device-only = Seules les apps de cet appareil peuvent se connecter.
sync-dav-server-no-web-pages = Les pages web ne peuvent pas se connecter.
sync-dav-server-sign-in = Connectez-vous avec le nom d'utilisateur et le mot de passe d'app que Picacho a donnés à cette app.
sync-dav-server-too-large = C'est trop volumineux.
sync-dav-server-wrong-password = Ce n'est pas un mot de passe d'app donné par Picacho, ou il a été révoqué.
sync-dav-server-not-answered = La requête n'a pas pu recevoir de réponse.

sync-tuta-tuta-ended-this-session-sign-in = Tuta a mis fin à cette session. Reconnectez-vous.
sync-tuta-couldnt-reach-tuta = Impossible de joindre Tuta : { $why }
sync-tuta-tuta-doesnt-accept-this-version = Tuta n'accepte pas cette version de Picacho. Mettez Picacho à jour.
sync-tuta-tuta-says-this-account-cant = Selon Tuta, ce compte ne peut pas être utilisé pour l'instant.
sync-tuta-tuta-didnt-accept-that-email = Tuta n'a pas accepté cette adresse e-mail et ce mot de passe.
sync-tuta-this-sign-in-has-ended = Cette connexion est terminée. Recommencez.
sync-tuta-enter-the-code-from-your = Saisissez le code de votre application d'authentification.
sync-tuta-tuta-didnt-accept-that-code = Tuta n'a pas accepté ce code. Saisissez le code actuel.
sync-tuta-this-tuta-account-has-no = Ce compte Tuta n'a pas de boîte aux lettres.
sync-tuta-that-folder-no-longer-exists = Ce dossier n'existe plus chez Tuta.
sync-tuta-that-attachment-is-no-longer = Cette pièce jointe n'est plus chez Tuta.
sync-tuta-the-message-couldnt-be-read = Le message n'a pas pu être lu.
sync-tuta-isnt-one-of-this-tuta = { $from } n'est pas une adresse de ce compte Tuta.
sync-tuta-these-addresses-dont-exist = Ces adresses n'existent pas : { $addresses }
sync-tuta-this-message-is-no-longer = Ce message n'est plus chez Tuta.

sync-proton-unavailable = Cette copie de Picacho n'a pas d'enregistrement d'app Proton : Proton Mail ne se connecte que par Proton Mail Bridge. Vous pouvez en ajouter un dans Réglages → Développeur.
sync-tuta-unavailable = Cette copie de Picacho n'a pas de version de client Tuta : Tuta Mail ne peut pas être ajouté. Vous pouvez en définir une dans Réglages → Développeur.

sync-tuta-the-contact-couldnt-be-read = Le contact n'a pas pu être lu.
sync-tuta-that-calendar-no-longer-exists = Ce calendrier n'existe plus chez Tuta.
sync-tuta-the-event-couldnt-be-read = L'événement n'a pas pu être lu.

sync-tuta-only-shares-with-tuta-users = { $address } n'est pas une adresse Tuta. Tuta partage les calendriers avec ses utilisateurs uniquement.

sync-fido-use-a-security-key-here = Utilisez ici une clé de sécurité.

sync-ical-travel-time = Temps de trajet

sync-ical-travel-minutes = { $minutes } min

sync-ical-location-reminders = Rappels à un endroit

sync-ical-on-arriving = À l'arrivée à { $places }

sync-ical-on-leaving = En quittant { $places }

sync-ical-on-connecting = À la connexion à la voiture

sync-ical-on-disconnecting = En quittant la voiture

sync-ical-reminder = Rappel

sync-ical-formatted-notes = Notes mises en forme

sync-ical-not-a-description = Cette adresse ne fournit aucune description à afficher.

sync-imap-preauth-before-starttls = Le serveur IMAP a sauté STARTTLS (PREAUTH) ; Picacho a donc fermé la connexion non chiffrée

sync-imap-context-no-result = Le serveur IMAP n'a envoyé aucun résultat pour une recherche qu'il tient à jour

sync-imap-context-invalid-update = Mise à jour de recherche IMAP non valide

sync-jmap-this-server-cant-sort-mail-so = Ce serveur ne peut pas trier le courrier ainsi.

sync-jmap-this-folder-is-no-longer-on = Ce dossier n'est plus sur le serveur.

sync-jmap-this-jmap-server-doesnt-share-folders = Ce serveur JMAP ne partage pas les dossiers : il n'a pas d'annuaire de personnes.

sync-jmap-the-server-didnt-share-the-folder = Le serveur n'a pas partagé le dossier : { $error }

sync-jmap-this-jmap-server-takes-no-uploads = Ce serveur JMAP n'accepte pas les téléversements.

sync-jmap-this-jmap-server-offers-no-downloads = Ce serveur JMAP ne propose pas de téléchargements.

sync-jmap-this-jmap-server-keeps-no-files = Ce serveur JMAP ne conserve pas de fichiers.

sync-jmap-the-server-didnt-keep-the-file = Le serveur n'a pas conservé le fichier : { $error }

sync-jmap-the-server-has-no-place-for-files = Le serveur n'a aucun dossier où Picacho puisse déposer des fichiers.

sync-jmap-the-file-is-too-large-to-attach = Le fichier est trop volumineux pour être joint.

sync-jmap-this-jmap-server-doesnt-snooze = Ce serveur JMAP ne met pas lui-même les messages en attente.

sync-jmap-the-server-didnt-snooze = Le serveur n'a pas mis le message en attente : { $error }

sync-jmap-it-changed-on-the-server-meanwhile = Il a changé sur le serveur entre-temps. Regardez-le de nouveau et réessayez.

sync-jscal-task-lists-have-no-free-busy = Les listes de tâches se partagent en lecture, ou en lecture et écriture ; la disponibilité est propre à l'agenda.

sync-jscal-enter-an-email-address = Saisissez une adresse e-mail.

sync-jscal-the-server-didnt-add-the-invitation-address = Le serveur n'a pas ajouté l'adresse : { $error }

sync-jscal-the-server-didnt-change-the-invitation-address = Le serveur n'a pas modifié l'adresse : { $error }

sync-jscal-the-server-didnt-remove-the-invitation-address = Le serveur n'a pas supprimé l'adresse : { $error }

sync-jscal-a-shared-calendar-cant-be-the-default = Un agenda partagé avec vous ne peut pas être votre agenda par défaut sur le serveur.

sync-jscal-the-server-didnt-keep-the-default = Le serveur n'a pas conservé la valeur par défaut : { $error }

sync-oauth-dav-the-servers-sign-in-settings-must-be-https = Les réglages de connexion du serveur doivent être lus en https.

sync-oauth-dav-the-servers-sign-in-settings-are-for-another = Les réglages de connexion du serveur concernent un autre serveur.

sync-oauth-dav-the-server-doesnt-take-tokens-picacho-sends = Le serveur n'accepte pas les jetons de connexion tels que Picacho les envoie.

sync-oauth-dav-doesnt-offer-browser-sign-in = { $host } ne propose pas la connexion par navigateur. Utilisez plutôt un mot de passe.

sync-oauth-dav-doesnt-let-apps-register = La connexion du serveur ne permet pas aux applications de s'enregistrer. Saisissez l'ID client que son administrateur a fourni pour Picacho, ou utilisez un mot de passe.

sync-oauth-dav-sign-in-to-the-server-again = Votre connexion a expiré. Reconnectez-vous au serveur.

sync-proton-kt-data-old = Les données Key Transparency de cette version datent du { $date }, trop anciennes pour vérifier. Mettez Picacho à jour.

sync-proton-kt-recipient-failed = { $count ->
    [one] Non envoyé : Key Transparency n'a pas pu vérifier les clés fournies par Proton pour { $address } ({ $why }).
   *[other] Non envoyé : Key Transparency n'a pas pu vérifier les clés fournies par Proton pour { $address } et { $count } autres ({ $why }).
}

sync-proton-pin-mismatch = { $host } a répondu avec un certificat qui n'est pas celui de Proton ; Picacho ne s'est donc pas connecté. Quelque chose sur ce réseau lit peut-être vos connexions. ({ $why })

sync-sasl-no-sign-in-can-act-as = { $host } n'offre aucune méthode de connexion permettant d'agir en tant que { $name }.

sync-proton-calendar-not-a-repeat = Cet événement ne se répète pas à ce moment-là.

sync-proton-share-not-an-address = { $address } n'est pas une adresse e-mail.

sync-proton-share-purpose-too-long = Limitez le libellé à { $most } caractères.

sync-proton-share-only-your-own = Seuls vos propres agendas Proton peuvent être partagés ou liés.

sync-proton-share-not-with-yourself = C'est l'une de vos propres adresses.

sync-proton-share-too-many = Un agenda Proton peut être partagé avec { $most } personnes au maximum.

sync-proton-share-not-a-proton-user = { $address } n'est pas un utilisateur de Proton. Les agendas Proton ne se partagent qu'avec des utilisateurs de Proton.

sync-proton-share-too-many-links = Un agenda Proton peut avoir { $most } liens au maximum.

sync-proton-share-invitation-gone = Cette invitation n’existe plus.

sync-proton-share-not-your-address = Cet agenda a été partagé avec une adresse qui n’est pas celle de ce compte.

sync-proton-share-not-verified = La signature de l’invitation ne correspond pas à la clé épinglée pour { $from }, elle n’a donc pas été acceptée.

sync-proton-meet-not-made = Proton Meet n’a pas créé la réunion.

sync-proton-busy-bad-range = La période demandée se termine avant de commencer.

sync-proton-group-needs-a-name = Donnez un nom au groupe.

sync-proton-group-name-too-long = Limitez le nom du groupe à { $most } caractères.

sync-proton-group-not-a-contact = Proton garde les groupes à part des contacts. Créez un nouveau contact pour le groupe.

sync-proton-group-gone = Proton n'a plus ce groupe. Relisez vos contacts.

sync-proton-group-exists = Il existe déjà un groupe nommé { $name }.

sync-proton-group-only-proton-contacts = Un groupe Proton ne peut contenir que vos contacts Proton.

sync-proton-group-not-changed = Proton n'a pas modifié le groupe : { $message }

sync-ical-numbered-month = { $leap ->
    [yes] mois intercalaire { $month }
   *[no] mois { $month }
}

sync-ical-skip = { $skip ->
    [backward] (plus tôt si la date n'existe pas)
   *[forward] (plus tard si la date n'existe pas)
}

sync-dav-server-not-kept = Les propriétés ne sont pas conservées ici.

sync-dav-server-gone = Cet élément n'existe plus.

sync-dav-server-not-bound = Les éléments ne peuvent pas figurer dans plus d'une collection ici.

sync-dav-server-sharing-off = Les applications n'ont pas le droit de partager des collections. Activez-le dans les réglages de Picacho.

sync-dav-server-no-free-busy = Les disponibilités ne sont pas fournies ici.

sync-dav-server-no-attachments = Les fichiers des éléments ne sont pas conservés ici.

sync-dav-server-items-only = Seuls les éléments sont copiés, déplacés et liés. Les agendas et carnets d'adresses restent où ils sont.

sync-tuta-no-security-key-picacho-can-use = Aucune des clés de sécurité de ce compte ne peut être utilisée ici. Approuvez plutôt la connexion sur un autre appareil.

sync-tuta-tuta-didnt-accept-that-security-key = Tuta n'a pas accepté cette clé de sécurité.

sync-tuta-not-approved-in-time = La connexion n'a pas été approuvée à temps. Réessayez.

sync-tuta-the-sign-in-was-declined = La connexion a été refusée ou a pris fin. Recommencez.

sync-tuta-shared-folder-fixed = Les dossiers propres à une boîte partagée ne peuvent pas être renommés ni supprimés.

sync-tuta-too-many-rules = Tuta garde au maximum { $most } règles de boîte de réception.

sync-tuta-cant-leave-own-calendar = Cet agenda est le vôtre. Supprimez-le plutôt.

sync-tuta-list-not-an-address = { $address } n'est pas une adresse e-mail.

sync-tuta-list-too-long = Une liste de contacts contient { $most } adresses au maximum.

sync-tuta-list-name-it = Donnez un nom à la liste de contacts.

sync-tuta-list-gone = Cette liste de contacts n'existe plus.

sync-tuta-list-read-only = Cette liste de contacts a été partagée avec vous en lecture seule.

sync-tuta-template-name-it = Donnez-lui un titre.

sync-tuta-template-too-long = C'est trop long pour être conservé chez Tuta.

sync-tuta-template-tag = Le raccourci ne peut pas contenir d'espaces et fait 64 caractères au maximum.

sync-tuta-template-language = Utilisez un code de langue comme en ou de, une seule fois chacun.

sync-tuta-template-write-it = Écrivez d'abord son texte.

sync-tuta-template-gone = Cet élément n'existe plus chez Tuta.

sync-tuta-template-group-gone = Ce groupe de modèles n'existe plus.

sync-tuta-template-read-only = Ce groupe de modèles a été partagé avec vous en lecture seule.

sync-tuta-template-not-yours-to-share = Seul son propriétaire, ou une personne qu’il y autorise, peut partager ce groupe de modèles.

sync-proton-address-invalid = Ce n'est pas une adresse valide.

sync-proton-already-sent = Proton a déjà envoyé ce message.

sync-proton-color-invalid = Choisissez une couleur comme #3366ff.

sync-proton-domain-invalid = Ce n'est pas un nom de domaine valide.

sync-proton-eo-too-large = Ce message protégé par mot de passe est trop volumineux pour être ouvert ici.

sync-proton-eo-unreadable = Ce message protégé par mot de passe n'a pas pu être lu.

sync-proton-expiration-too-soon = Choisissez une expiration d'au moins 15 minutes à partir de maintenant.

sync-proton-hint-too-long = Gardez l'indice du mot de passe sous { $most } caractères.

sync-proton-import-host-invalid = Ce n'est pas un nom de serveur valide.

sync-proton-import-refused = Proton n'a pas lancé l'import.

sync-proton-no-such-recipient = { $address } n'existe pas.

sync-proton-password-too-short = Utilisez un mot de passe d'au moins { $least } caractères.

sync-proton-reply-too-long = La réponse automatique est trop longue.

sync-proton-schedule-in-the-past = Choisissez un moment dans le futur.

sync-proton-signature-too-long = La signature est trop longue.

sync-proton-undo-too-late = Trop tard pour annuler : le message a été envoyé.

sync-proton-wrong-password = Mot de passe incorrect.

sync-proton-eo-reply-empty = Écrivez d’abord une réponse.

sync-proton-eo-reply-too-long = Cette réponse est trop longue.

sync-proton-eo-too-many-replies = Proton n’accepte plus de réponses à ce message.

sync-proton-sieve-problem = Ligne { $line }, colonne { $column } : { $message }

sync-proton-security-needs-password = Proton demande votre mot de passe pour cela. Saisissez-le dans le champ du mot de passe et réessayez.

sync-proton-security-wrong-password = Proton n'a pas accepté ce mot de passe.

sync-proton-security-needs-code = Proton demande le code de votre application d'authentification pour cela. Saisissez-le à côté du mot de passe et réessayez.

sync-proton-security-no-such-level = Ce n'est pas un réglage du journal de connexion.

sync-proton-security-not-this-session = C'est la session de Picacho lui-même. Retirez le compte pour la terminer.

sync-proton-security-no-such-session = Cette session n'existe plus.

sync-proton-security-no-such-address = Cette adresse n'appartient plus à ce compte.

sync-proton-security-key-not-usable = Picacho ne peut pas utiliser cette clé. Déverrouillez-la d'abord dans les réglages de Proton.

sync-proton-security-compromised-not-primary = Une clé marquée comme compromise ne peut pas être la clé principale.

sync-proton-security-primary-stays = La clé principale ne peut être ni marquée ni supprimée. Définissez d'abord une autre clé comme principale.

sync-proton-security-not-a-private-key = Collez une clé privée OpenPGP au format armor.

sync-proton-security-key-passphrase-wrong = Cette phrase secrète ne déverrouille pas la clé.

sync-proton-security-key-unreadable = La clé n'a pas pu être lue : { $why }

sync-proton-security-encryption-fixed = Proton ne permet pas de modifier le chiffrement de cette adresse.

sync-proton-aliases-pass-has-no-pgp = Les alias Proton Pass n'ont pas de réglage PGP : leur courrier est conservé chiffré dans votre boîte Proton.

sync-proton-drive-no-such-item = Cet élément n'est plus dans Proton Drive.

sync-proton-drive-bad-name = Ce nom ne peut pas être utilisé dans Proton Drive.

sync-proton-drive-not-a-file = Seuls les fichiers peuvent être téléversés.

sync-proton-drive-download-failed = Le téléchargement a échoué.

sync-proton-drive-damaged = Le fichier est arrivé endommagé ; il n'a donc pas été enregistré.

sync-proton-pass-vault = Coffre

sync-proton-pass-username = Nom d'utilisateur

sync-proton-pass-email = E-mail

sync-proton-pass-password = Mot de passe

sync-proton-pass-passkeys = Clés d'accès

sync-proton-pass-cardholder = Titulaire

sync-proton-pass-card-number = Numéro de carte

sync-proton-pass-expires = Expire

sync-proton-pass-security-code = Code de sécurité

sync-proton-pass-pin = PIN

sync-proton-pass-full-name = Nom complet

sync-proton-pass-phone = Téléphone

sync-proton-pass-birthdate = Date de naissance

sync-proton-pass-organization = Organisation

sync-proton-pass-address = Adresse

sync-proton-pass-postal-code = Code postal

sync-proton-pass-city = Ville

sync-proton-pass-region = État ou région

sync-proton-pass-country = Pays

sync-proton-pass-company = Entreprise

sync-proton-pass-job-title = Poste

sync-proton-pass-website = Site web

sync-proton-pass-social-security = Numéro de sécurité sociale

sync-proton-pass-passport = Numéro de passeport

sync-proton-pass-license = Numéro de permis

sync-proton-pass-public-key = Clé publique

sync-proton-pass-private-key = Clé privée

sync-proton-pass-network = Réseau

sync-proton-pass-alias = Alias

sync-proton-pass-too-long = Trop long pour être enregistré.

sync-proton-pass-needs-title = Donnez-lui un titre.

sync-proton-pass-no-such-item = Cet élément n'est plus dans Proton Pass.

sync-proton-pass-change-in-pass = Modifiez ce type d'élément dans Proton Pass.

sync-tuta-bad-calendar-address = Ce n'est pas une adresse d'agenda que Picacho peut lire.

sync-tuta-calendar-name-too-long = Donnez à l'agenda un nom plus court.

sync-tuta-too-many-reminders = Un agenda garde au maximum 10 rappels par défaut.

sync-tuta-not-a-domain = { $domain } n'est pas un nom de domaine.

sync-tuta-not-an-alias = { $local } ne peut pas commencer une adresse. Utilisez des lettres, des chiffres, des points, des tirets et des tirets bas.

sync-tuta-alias-not-available = { $address } n'est pas disponible.

sync-tuta-no-more-aliases = Votre forfait Tuta n'a plus d'alias disponibles.

sync-tuta-primary-stays = L'adresse principale ne peut pas être désactivée.

sync-tuta-name-too-long = Utilisez un nom plus court.

sync-tuta-name-the-signature = Donnez un nom à la signature.

sync-tuta-signature-too-long = Cette signature est trop longue.

sync-tuta-choose-a-signature = Choisissez une signature pour les nouveaux messages.

sync-tuta-bad-reminder = Tuta garde les rappels en minutes entières avant le début.

sync-tuta-password-too-short = Utilisez un mot de passe d'au moins { $least } caractères.

sync-tuta-password-too-long = Ce mot de passe est trop long.

sync-tuta-recipient-keys-changed = Rien n'a été envoyé. Les clés de ces destinataires ont changé depuis votre vérification : { $addresses }

sync-tuta-message-too-large = Ce message est trop volumineux pour Tuta.

sync-tuta-too-many-failed-sends = Trop d'envois ont échoué. Réessayez plus tard.

sync-tuta-no-passwords-from-shared = Une boîte partagée ne peut pas envoyer de message protégé par mot de passe. Retirez le mot de passe, ou envoyez depuis votre propre adresse.

sync-tuta-too-late-to-take-back = Trop tard : Tuta l'a déjà envoyé.

sync-tuta-wrong-external-password = Tuta n'a pas accepté ce mot de passe.

sync-tuta-link-outdated = Ce lien est périmé. Ouvrez le plus récent que vous avez reçu.

sync-tuta-not-a-protected-link = Ce n'est pas un lien vers un message Tuta protégé par mot de passe.

sync-tuta-reply-empty = Écrivez d’abord une réponse.

sync-tuta-reply-too-long = Cette réponse est trop longue.

sync-reply-too-many-files = Une réponse contient au plus { $most } fichiers.

sync-reply-files-too-large = Les fichiers d’une réponse font au plus { $most } Mo au total.

sync-tuta-cant-reply-from-here = Impossible de répondre à ce message depuis sa boîte Tuta.

sync-tuta-drive-none = Ce compte Tuta n'a pas de Tuta Drive.

sync-tuta-drive-unreadable = Les dossiers de Tuta Drive n'ont pas pu être déchiffrés.

sync-tuta-drive-link-gone = Ce fichier n’est plus partagé depuis Tuta Drive.

sync-tuta-drive-link-password-empty = Saisissez un mot de passe pour les liens.

sync-tuta-drive-link-password-invalid = Utilisez un mot de passe de lien plus court, sans tabulations ni sauts de ligne.

sync-proton-kt-key-failed = Key Transparency n'a pas pu vérifier les clés fournies par Proton pour { $address } ({ $why }).

sync-proton-drive-cant-move-there = Les éléments ne peuvent être déplacés que vers un autre dossier du même disque.

sync-proton-pass-totp = Secret du code à usage unique

sync-proton-pass-bad-date = Écrivez la date au format AAAA-MM-JJ.

sync-proton-pass-bad-totp = Ce n'est ni un secret de code à usage unique ni une adresse otpauth://.

sync-proton-pass-file-too-large = Ce fichier est trop volumineux pour être téléchargé ici.

sync-tuta-label-name = Saisissez un nom d'étiquette sans « / ».

sync-tuta-not-a-label = C'est un dossier, pas une étiquette.

sync-tuta-label-exists = Il existe déjà une étiquette nommée { $name }.

sync-tuta-other-mailbox = Un dossier ne peut être déplacé qu'à l'intérieur de sa propre boîte.

sync-tuta-folder-holds-no-folders = Ce dossier ne peut pas contenir d'autres dossiers.

sync-tuta-unsubscribe-link = Ce lien de désabonnement n'est pas un lien web sécurisé.

sync-tuta-too-many-reported = Signalez moins de messages à la fois.

sync-tuta-this-session = C'est la session de Picacho lui-même. Retirez le compte pour la terminer.

sync-tuta-wrong-password = Mot de passe incorrect.

sync-tuta-code-doesnt-match = Ce code ne correspond pas. Vérifiez la clé dans votre application et réessayez.

sync-tuta-identity-key-not-made = Tuta n'a pas conservé la nouvelle clé d'identité. Réessayez.

sync-tuta-not-an-address = Saisissez une seule adresse e-mail.

sync-tuta-fingerprint-changed = La clé a changé pendant que vous la compariez. Recherchez-la de nouveau.

sync-tuta-no-identity-key = Tuta n'a pas de clé d'identité pour { $address }.

sync-caldav-journal-not-repeating = Cette note ne se répète pas.

sync-dav-sharing-the-server-didnt-share-it = Le serveur n'a pas modifié les personnes avec qui c'est partagé.

sync-dav-sharing-invitation-gone = Cette invitation n'est plus sur le serveur.

sync-dav-sharing-the-server-didnt-take-the-answer = Le serveur n'a pas pris votre réponse en compte.

sync-dav-sharing-invited = { $name } (invité)

sync-dav-sharing-declined = { $name } (a refusé)

sync-dav-sharing-unknown = { $name } (inconnu du serveur)

sync-dav-sharing-free-busy-isnt-shared-here = Ce serveur partage les agendas en lecture ou en modification, pas seulement en disponibilité.

sync-dav-push-the-push-couldnt-be-read = La notification push du serveur d'agenda n'a pas pu être lue.

sync-dav-push-the-server-didnt-subscribe = Le serveur ne s'est pas abonné aux notifications push.

sync-caldav-proxy-the-server-has-no-delegates = Ce serveur d'agenda n'a pas de délégués.

sync-caldav-proxy-not-your-own-delegate = Vous ne pouvez pas être votre propre délégué.

sync-caldav-proxy-the-server-didnt-change-it = Le serveur n'a pas modifié vos délégués.

sync-dav-edit-that-collection-has-it-already = Il s'y trouve déjà.

sync-fido-the-key-made-an-odd-credential = La réponse de la clé n’a pas pu être lue. Essayez une autre clé.

sync-fido-the-key-made-a-credential-for-another-site = La clé a répondu pour un autre site.

sync-fido-the-key-cant-make-the-kind-of = Tuta a besoin d’une clé P-256, et cette clé en a créé un autre type.

sync-tuta-new-key-not-asked-for = Tuta n’a pas demandé la nouvelle clé.

sync-tuta-new-key-removed = La clé n’a pas été gardée, car elle n’a pas pu se connecter : { $why }

sync-tuta-new-key-not-removed = La clé n’a pas pu se connecter, ni être retirée. Retirez-la sous Connexion en deux étapes. { $why }

sync-dav-out-of-time = Le temps a manqué pour finir de lire le serveur.

sync-dns-address-invalid = Ce n'est pas une adresse DNS sur HTTPS.

sync-dns-address-not-https = L'adresse doit commencer par https://.

sync-dns-not-found = Nom introuvable.

sync-dns-address-not-tls = Indiquez le nom du service, par exemple dns.example, ou une adresse tls://.

sync-dns-tls-address-invalid = Ce n’est pas une adresse DNS sur TLS.

sync-dns-address-not-quic = Indiquez le nom du service, par exemple dns.example, ou une adresse quic://.

sync-dns-quic-address-invalid = Ce n’est pas une adresse DNS sur QUIC.

sync-dns-quic-port-refused = DNS sur QUIC ne peut pas utiliser le port 53.

sync-dns-service-without-quic = Ce service ne propose pas DNS sur QUIC.

sync-dns-encrypted-unavailable = Le service DNS chiffré ne peut pas être utilisé.

sync-dns-encrypted-timed-out = Le service DNS chiffré n’a pas répondu à temps.
sync-dns-service-records-unavailable = Le service DNS chiffré n’a pas pu trouver comment joindre { $host }.

sync-oauth-signed-request-needs-key = Cette connexion n’accepte que des requêtes signées. Indiquez la clé privée de l’app à la place de son secret client.

sync-oauth-exchange-not-an-access-token = Le serveur de connexion n’a pas donné de jeton d’accès pour ce serveur.

sync-oauth-key-kind-unsupported = Picacho accepte les clés RSA de 2048 bits ou plus, et les clés P-256, Ed25519 et Ed448.

sync-oauth-key-alg-not-taken = Le service de connexion n’accepte pas les clés { $alg }. Demandez une clé RSA ou P-256 à votre administrateur.

sync-oauth-token-bound-to-another-certificate = Le service de connexion a lié son jeton à un autre certificat.

sync-oauth-key-unreadable = Le fichier ne contient aucune clé privée lisible par Picacho. Les clés protégées par une phrase secrète ne sont pas prises en charge.

sync-oauth-pushed-request-refused = Le service de connexion n'a pas accepté la demande.

sync-oauth-service-account-unreadable = Ce n'est pas un fichier de clé de compte de service.

sync-oauth-service-account-google-only = Les clés de compte de service ne fonctionnent qu'avec les comptes Google.

sync-oauth-service-account-needs-address = Saisissez l'adresse pour laquelle agit le compte de service.

sync-oauth-device-unreadable = Le service de connexion a envoyé un code inutilisable par Picacho.

sync-oauth-device-expired = Le code a expiré. Réessayez.

sync-oauth-device-not-offered = Ce compte ne peut pas se connecter sur un autre appareil.

sync-oauth-step-up-sign-in-again = Le serveur demande une connexion plus récente ou plus sûre. Reconnectez-vous.

sync-oauth-step-up-still-refused = Le serveur n'accepte toujours pas cette connexion. Demandez à son administrateur ce qu'il exige.

sync-oauth-step-up-unmet = Le service de connexion ne peut pas vous connecter comme le serveur l'exige. Contactez votre administrateur.

sync-sieve-this-server-cant-add-invitations = Ce serveur ne peut pas ajouter d’invitations au calendrier depuis un filtre.

sync-sieve-only-one-filter-can-add = Un seul filtre peut ajouter des invitations au calendrier.

sync-sieve-a-filter-that-refuses-mail = Les filtres ne peuvent pas à la fois refuser du courrier et ajouter des invitations au calendrier.

sync-sieve-enter-the-time-mail-comes-back = Saisissez l’heure de retour du courrier, par exemple 08:00.

sync-sieve-this-server-cant-snooze = Ce serveur ne peut pas mettre du courrier en attente depuis un filtre.

sync-sieve-a-filter-cant-refuse-and-snooze = Un filtre ne peut pas à la fois refuser du courrier et le mettre en attente.

sync-sieve-parse-snooze-takes-times = « snooze » prend une seule liste d’heures.
