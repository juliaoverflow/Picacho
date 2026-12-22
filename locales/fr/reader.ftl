# Picacho in French: a community translation of locales/en/reader.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

reader-names-and-more =
    { $count ->
        [one] { $names } et { $shown } autre
       *[other] { $names } et { $shown } autres
    }

reader-message = Message

reader-messages-selected =
    { $count ->
        [one] { $shown } message sélectionné
       *[other] { $shown } messages sélectionnés
    }

reader-unread-from =
    { $count ->
       *[other] { $shown } non lus · de { $who }
    }

reader-from = De { $who }

reader-mark-as-read = Marquer comme lu

reader-mark-as-unread = Marquer comme non lu

reader-unstar = Ne plus suivre

reader-star = Suivre

reader-archive = Archiver

reader-move-to-inbox = Déplacer vers la boîte de réception

reader-move-to-spam = Déplacer vers les indésirables

reader-move-to-trash = Déplacer vers la corbeille

reader-move-to-folder = Déplacer vers un dossier…

reader-copy-to-folder = Copier vers un dossier…

reader-clear-selection = Effacer la sélection

reader-no-message-selected = Aucun message sélectionné

reader-message-actions = Actions du message

reader-back-to-messages = @Retour aux messages

reader-reply = Répondre

reader-reply-all = @Répondre à tous

reader-reply-all-2 = Répondre à tous

reader-reply-list = @Répondre à la liste

reader-reply-list-2 = Répondre à la liste

reader-mailing-list = Liste de diffusion

reader-list-help = Aide

reader-list-subscribe = S'abonner

reader-list-unsubscribe = Se désabonner

reader-list-post = Publier

reader-list-owner = Propriétaire

reader-list-archive = Archives

reader-list-on-the-web = { $kind } (web)

reader-list-by-email = { $kind } (e-mail)
reader-view-in-archive = Voir dans les archives

reader-forward = Transférer

reader-open-in-new-window = @Ouvrir dans une nouvelle fenêtre

reader-archive-message = @Archiver le message

reader-snooze-until = @Mettre en attente jusqu'à…

reader-remind-me-if-no-reply = @Me rappeler sans réponse…

reader-mark-read-unread = @Marquer comme lu / non lu

reader-move-to-trash-2 = @Déplacer vers la corbeille

reader-delete-permanently = @Supprimer définitivement…

reader-preview = Aperçu

reader-save = Enregistrer

reader-failed = Échec

reader-delayed = Retardé

reader-delivered = Remis

reader-relayed = Relayé

reader-expanded = Développé

reader-transferred = Transmis

reader-opaque = Inconnu

reader-unknown = Inconnu

reader-delivery-report = Rapport de remise

reader-this-message-is-encrypted = Ce message est chiffré

reader-enter-your-pinal-password-to-read = Saisissez votre mot de passe Pinal pour lire le courrier chiffré sur cet appareil. Après une réinitialisation du mot de passe, utilisez votre ancien mot de passe ou votre clé de récupération.

reader-password-or-recovery-key = Mot de passe ou clé de récupération

reader-unlocking = Déverrouillage…

reader-unlock = Déverrouiller

reader-loading-message = Chargement du message…

reader-hide-details = Masquer les détails

reader-show-details = Afficher les détails

reader-message-details = Détails du message

reader-checking-the-sender = Vérification de l'expéditeur…

reader-check-sender = Vérifier l'expéditeur

reader-looks-up-spf-dkim-and-dmarc = Consulte SPF, DKIM, DMARC et le logo de la marque ; le DNS de l'expéditeur peut voir quand.

reader-couldnt-check-the-sender-no-dns = Impossible de vérifier l'expéditeur (aucune réponse DNS)

reader-show-raw = Afficher la source

reader-light-email = E-mail clair

reader-dark-email = E-mail sombre

reader-formatted = Mis en forme

reader-show-the-senders-formatting = Afficher la mise en forme de l'expéditeur

reader-plain-text = Texte brut

reader-show-the-plain-text-version = Afficher la version en texte brut

reader-remote-images-and-styles-load-from = Les images et styles distants se chargent depuis les serveurs de l'expéditeur

reader-remote-images-are-blocked-so-senders = Les images distantes sont bloquées pour que les expéditeurs ne puissent pas savoir que vous avez ouvert ce message

reader-remote-images = Images distantes

reader-trackers-blocked = { $count ->
        [one] { $shown } image de suivi cachée bloquée : elle indique à l'expéditeur quand vous ouvrez ce message
       *[other] { $shown } images de suivi cachées bloquées : elles indiquent à l'expéditeur quand vous ouvrez ce message
    }

reader-trackers-blocked-from = { $count ->
        [one] { $shown } traceur bloqué, qui indique à l'expéditeur quand vous ouvrez ce message : { $providers }
       *[other] { $shown } traceurs bloqués, qui indiquent à l'expéditeur quand vous ouvrez ce message : { $providers }
    }

reader-trackers-separator = { ", " }

reader-trackers-sites-you-blocked = sites que vous avez bloqués

reader-trackers-your-address = images contenant votre adresse e-mail

reader-view-headers = Voir les en-têtes

reader-view-html = Voir le HTML

reader-view-raw = Voir la source

reader-couldnt-verify-the-signing-key-may = Impossible de vérifier (la clé de signature a peut-être changé depuis)

reader-with-domain = { $to_uppercase } avec le domaine { $d }

reader-not-checked-use-check-sender-in = Non vérifié (utilisez Vérifier l'expéditeur dans les détails du message)

reader-not-recorded = Non enregistré

reader-message-id = ID du message

reader-created-at = Créé le

reader-from-2 = De

reader-sent-by = Envoyé par

reader-to = À

reader-subject = Objet

reader-domain-asks-to-failures = { $verdict } (le domaine demande d'appliquer « { $p } » aux échecs)

reader-note = Note

reader-only-the-start-of-the-message = Seul le début du message est signé ; le texte qui suit a pu être ajouté.

reader-security = Sécurité

reader-copy-to-clipboard = Copier dans le presse-papiers

reader-download-raw = Télécharger la source

reader-this-message-has-no-html-part = Ce message n'a pas de partie HTML ; c'est du texte brut.

reader-suggested-replies = Réponses suggérées

reader-suggested-by-local-ai-right-click = Suggéré par l'IA locale. Faites un clic droit pour ne plus le suggérer.

reader-couldnt-verify-key-may-have-changed = { $name } n'a pas pu être vérifié (la clé a peut-être changé)

reader-conversation-messages = CONVERSATION · { $count } MESSAGES

reader-to-2 = à { $to }

reader-more-messages = { $hidden } messages de plus

reader-to-undisclosed-recipients = à des destinataires non divulgués

reader-to-cc = à { $to } · cc { $cc }

reader-cc-only = à des destinataires non divulgués · cc { $cc }

reader-this-message-has-no-text-body = Ce message n'a pas de corps de texte.

reader-hide-quoted-text = Masquer le texte cité

reader-show-quoted-text = Afficher le texte cité

reader-show-mail-labeled = Afficher le courrier étiqueté « { $shown } »

reader-me = moi

reader-server-check = serveur :

reader-the-server-verified-the-signature = Le serveur de messagerie a vérifié la signature S/MIME.

reader-the-server-found-the-signature-isnt-valid = Le serveur de messagerie a constaté que la signature S/MIME n'est pas valide.

reader-signed-the-server-hasnt-checked-it = Signé avec S/MIME ; le serveur de messagerie ne l'a pas encore vérifié.

reader-the-server-couldnt-check-the-signature = Le serveur de messagerie n'a pas pu vérifier la signature.

reader-tls-report = Rapport TLS

reader-tls-report-from = Rapport TLS de { $organization }, du { $start } au { $end }

reader-tls-report-no-policy = aucune politique

reader-tls-report-sessions = { $successes } remis via TLS, { $failures } en échec

reader-converted-by =
    { $known ->
        [both] { $by } a converti une partie le { $date }, de { $was } en { $now }.
        [date] { $by } a converti une partie le { $date }, depuis { $was }.
        [now] { $by } a converti une partie de { $was } en { $now }.
       *[neither] { $by } a converti une partie depuis { $was }.
    }

reader-converted-a-server = Un serveur

reader-converted-another-form = une autre forme

reader-remote-content-for-this-sender = Contenu distant pour cet expéditeur

reader-thread-show-as-tree = Arbre

reader-thread-show-by-date = Par date

# The open message, where a conversation's tree lists it
reader-thread-reading = En cours de lecture

# A hunk of a patch in a message, quoted alone in a reply to comment under it
reader-quote-hunk = Citer dans la réponse

reader-copy-hunk = Copier le bloc

reader-hunk-copied = Bloc copié

reader-hunk-too-large-to-copy = Le bloc est trop grand pour le presse-papiers d'Android

reader-patch-more-lines = { $count ->
        [one] { $count } ligne de plus du correctif
       *[other] { $count } lignes de plus du correctif
    }

# Bidirectional control characters ("Trojan Source") in a patch
reader-patch-reordering = Ce correctif contient { $count ->
        [one] un caractère
       *[other] { $count } caractères
    } qui réordonnent le texte, ce qui peut masquer ce que fait une modification. Ils sont affichés sous forme de codes.

reader-dmarc-report = Rapport DMARC
reader-dmarc-report-from = Rapport DMARC de { $organization } pour { $domain }, du { $start } au { $end }
reader-dmarc-report-totals = { $messages } messages : { $passed } ont réussi DMARC, { $failed } ont échoué ({ $quarantined } en quarantaine, { $rejected } rejetés)
reader-dmarc-report-policy = Politique du domaine pour le courrier en échec : { $policy }, pour { $percent } % de celui-ci
reader-dmarc-report-policy-all = Politique du domaine pour le courrier en échec : { $policy }
reader-dmarc-report-policy-testing = Politique du domaine pour le courrier en échec : { $policy }, en mode test
reader-dmarc-report-nonexistent = Sous-domaines inexistants : { $policy }
reader-report-domain = Domaine
reader-report-policy = Politique
reader-report-successful = Réussies
reader-report-failed = Échouées
reader-report-failures = Échecs
reader-report-failure = Échec
reader-report-receiving-server = Serveur destinataire
reader-report-sending-server = Serveur expéditeur
reader-report-sessions = Sessions
reader-report-messages = Messages
reader-report-applied = Appliqué
reader-report-from-domain = Domaine de l’expéditeur
reader-report-pass = réussi
reader-report-fail = échec
reader-report-neutral = neutre
reader-report-delivered = distribué
reader-report-quarantined = en quarantaine
reader-report-rejected = rejeté
reader-report-more = { $n } de plus non affichés

reader-feedback-report = Rapport de signalement

reader-feedback-report-kind = { $kind ->
        [abuse] Signalement de spam
        [fraud] Signalement de fraude
        [virus] Signalement de virus
        [not-spam] Signalement « pas un spam »
        [auth-failure] Rapport d’échec d’authentification
        *[other] Rapport de signalement
    }

reader-feedback-report-says = { $kind ->
        [abuse] Un destinataire a marqué un message comme spam.
        [fraud] Un destinataire a signalé un message comme fraude ou hameçonnage.
        [virus] Un message a été signalé comme contenant un virus.
        [not-spam] Un destinataire a marqué un message comme n’étant pas du spam.
        [auth-failure] Un message a échoué à une vérification de l’expéditeur (DKIM, SPF ou DMARC).
        *[other] Un fournisseur de messagerie a envoyé un retour sur un message.
    }

reader-feedback-detail = Élément

reader-feedback-value = Valeur

reader-feedback-from = De

reader-feedback-to = À

reader-feedback-subject = Objet

reader-feedback-sent = Envoyé

reader-feedback-message-id = ID du message

reader-feedback-envelope-from = Expéditeur de l’enveloppe

reader-feedback-envelope-to = Destinataire de l’enveloppe

reader-feedback-arrived = Reçu

reader-feedback-failed-check = Vérification échouée
reader-feedback-check = { $check ->
        [adsp] le domaine dit signer tout son courrier (ADSP)
        [bodyhash] DKIM : le texte a changé après la signature
        [revoked] DKIM : la clé a été révoquée
        [signature] DKIM : la signature n’est pas valide
        [spf] SPF
        [dmarc] DMARC
        *[other] autre
    }
reader-feedback-unaligned = Non aligné
reader-feedback-dkim-signature = Signature DKIM
reader-feedback-requested = Rapport demandé
reader-feedback-requested-by-signature = par la signature DKIM (r=y)
reader-feedback-spf-record = Enregistrement SPF
reader-feedback-delivery = Distribution

reader-feedback-link = Lien

reader-feedback-auth-results = Résultats d’authentification

reader-feedback-incidents = Nombre de signalements

reader-feedback-reported-by = Signalé par

reader-feedback-reported-with = Signalé avec

reader-keep-on-server = Garder sur le serveur

reader-tuta-sender-verified = Tuta a vérifié la clé de l'expéditeur.

reader-tuta-sender-verified-by-you = Tuta a vérifié la clé de l’expéditeur, que vous avez vérifiée.

reader-tuta-sender-failed = Tuta n'a pas pu vérifier la clé de l'expéditeur.

reader-tuta-sender-downgraded = Chiffrement plus ancien : l'expéditeur n'est pas vérifié.

reader-smime-when-it-arrived = À la réception : { $status }.

reader-smime-state-verified = vérifiée

reader-smime-state-not-valid = non valide

reader-smime-state-not-checked = non vérifiée

reader-smime-checked-at = Vérifiée { $date }.

proton-extras-deletes-itself = Ce message se supprimera pour tous le { $when }.

proton-extras-keep = Conserver

proton-extras-kept = Il ne se supprimera pas.

proton-extras-scheduled = Proton enverra ce message à l'heure prévue.

proton-extras-tuta-scheduled = Tuta enverra ce message à l'heure prévue.

proton-extras-take-back = Rappeler

proton-extras-taken-back = Remis dans les brouillons.

proton-extras-eo-banner = Ce message renvoie à un message protégé par mot de passe.

proton-extras-eo-password = Mot de passe

proton-extras-eo-open = Ouvrir

proton-extras-eo-reply = Répondre

proton-extras-eo-send-reply = Envoyer la réponse

proton-extras-eo-attach = Joindre des fichiers…

proton-extras-eo-remove-file = Retirer { $name }

proton-extras-eo-replied = Réponse envoyée via Proton.

proton-extras-eo-replied-tuta = Réponse envoyée via Tuta.

proton-extras-eo-password-first = Saisissez d’abord le mot de passe du message.

tuta-report-spam = Signaler comme spam

tuta-report-phishing = Signaler comme hameçonnage

tuta-reported-spam = Signalé à Tuta comme spam.

tuta-reported-phishing = Signalé à Tuta comme hameçonnage.

tuta-report-asked-title = { $count ->
        [one] Signaler ce message à Tuta comme spam ?
       *[other] Signaler { $count } messages à Tuta comme spam ?
    }

tuta-report-asked-body = Tuta pourra alors lire ces messages, et aucun autre, pour améliorer son filtre anti-spam.

tuta-report-asked-report = Signaler

reader-expired-on = Expiré le { $date }

reader-expired = Expiré

reader-reactions = Réactions
reader-reacted = A réagi avec { $emoji }
reader-reaction-chip = { $count ->
        [one] { $emoji }, 1 réaction
       *[other] { $emoji }, { $count } réactions
    }
reader-reaction-you = Vous
reader-reaction-add = Ajouter une réaction
reader-reaction-more = Plus d'emojis
reader-reaction-fewer = Moins d'emojis
reader-reaction-failed = Réaction non envoyée : { $error }
