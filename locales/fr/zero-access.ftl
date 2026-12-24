# Picacho in French: a community translation of locales/en/zero-access.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

## Données scellées

zero-access-cant-be-opened = Ceci ne peut pas être ouvert avec les clés de cet appareil : il a été modifié, ou scellé pour d'autres clés.

zero-access-not-an-encrypted-file = Ce n'est pas un fichier chiffré Pinal.

zero-access-unknown-key-version = Ceci a été scellé pour la version { $version } de la clé Pinal Mail, que cet appareil n'a pas reçue. Reconnectez-vous à Pinal Mail pour l'obtenir.

zero-access-not-a-sealed-message = Ce n'est pas un message Pinal Mail scellé.

zero-access-not-a-sealed-object = Ce n'est pas un élément d'agenda ou un contact Pinal scellé.

zero-access-index-too-large = L'index d'un message scellé est plus grand que celui d'un message ne pourrait l'être.

## Attributions de clés

zero-access-grant-signature-invalid = L'attribution de clés de Pinal Accounts n'est pas signée par la clé d'identité de votre compte.

zero-access-grant-malformed = L'attribution de clés de Pinal Accounts est malformée ({ $field }).

zero-access-grant-unsupported = Pinal Accounts a envoyé une attribution de clés que cette version de Picacho ne lit pas. Mettez Picacho à jour.

zero-access-grant-for-another-sign-in = Pinal Accounts a envoyé une attribution de clés établie pour une autre connexion.

zero-access-grant-for-another-account = Pinal Accounts a envoyé une attribution de clés pour un autre compte.


zero-access-identity-key-changed = La clé d'identité de votre compte Pinal n'est pas celle que cet appareil connaît ; ses clés n'ont donc pas été acceptées. Si vous avez réinitialisé les clés de votre compte chez Pinal Accounts, supprimez ce compte de Picacho et ajoutez-le de nouveau.

zero-access-grant-unknown-mode = Pinal Accounts indique que Mail est dans un mode que Picacho ne connaît pas ({ $mode }). Mettez Picacho à jour.

zero-access-grant-key-mismatch = Une clé de l'attribution de clés de Pinal Accounts n'est pas la clé que votre compte publie.

zero-access-couldnt-reach-pinal-accounts = Impossible de joindre Pinal Accounts pour obtenir vos clés de messagerie. Vérifiez votre connexion et reconnectez-vous.

zero-access-grant-refused = Pinal Accounts n'a pas donné vos clés de messagerie à cette connexion. Reconnectez-vous.

zero-access-pinal-accounts-answered = Pinal Accounts a répondu { $status } à la demande de vos clés de messagerie.

## API de Pinal Mail

zero-access-not-zero-access = Ce compte Pinal Mail n'est plus à accès zéro. Reconnectez-vous pour le lire via IMAP.

zero-access-start-over = Pinal Mail ne sait plus où cette liste s'est arrêtée ; elle est relue depuis le début.

zero-access-changed-elsewhere = Il a été modifié ailleurs entre-temps. Il est relu ; refaites votre modification si elle est encore nécessaire.

zero-access-not-sealed-yet = Pinal Mail est encore en train de sceller ce qu'il conservait avant l'activation de l'accès zéro. Réessayez bientôt.

zero-access-unexpected-answer = Pinal Mail a envoyé une réponse que Picacho n'attendait pas.

zero-access-answer-too-large = La réponse de Pinal Mail était plus grande que toute réponse ne pourrait l'être.

zero-access-couldnt-reach-pinal-mail = Impossible de joindre Pinal Mail. Vérifiez votre connexion.

zero-access-sign-in-again-for-access = Cette connexion ne le permet pas. Reconnectez-vous à Pinal Mail en autorisant les agendas et les contacts.

zero-access-add-a-recipient = Ajoutez au moins un destinataire.

## Connexion

zero-access-confirmation-code = Pinal affichera le code { $code }. N'autorisez que s'il s'agit du même code.

zero-access-calendar-access-refused = Pinal n'a pas donné à cette connexion l'accès à vos agendas et contacts.

zero-access-no-keys = Cet appareil n'a pas vos clés Pinal Mail. Reconnectez-vous à Pinal Mail pour les obtenir.

zero-access-keys-rotated = Vos clés Pinal Mail ont changé. Reconnectez-vous à Pinal Mail pour obtenir les nouvelles.

## Courrier

zero-access-no-such-mailbox = Pinal Mail n'a pas de boîte aux lettres { $name }.

zero-access-not-from-this-account = Ce message ne provient pas de ce compte Pinal Mail.

zero-access-not-listed-yet = Ce message n'a pas encore été listé par Pinal Mail. Vérifiez le courrier, puis réessayez.

zero-access-message-too-large = Ce message est plus grand que ce que Picacho ouvre.

zero-access-label-not-allowed = Pinal Mail ne peut pas conserver l'étiquette « { $label } » : utilisez des lettres, des chiffres et de la ponctuation sans espaces ni guillemets.

zero-access-folder-name-not-allowed = Les noms de dossier ne peuvent pas être vides ni contenir « / ».

zero-access-unopenable-subject = (Ce message ne peut pas être ouvert avec les clés de cet appareil)

## Agendas et contacts

zero-access-only-zero-access-accounts = Seuls les comptes Pinal Mail à accès zéro conservent des agendas et des contacts scellés.

zero-access-not-a-pinal-collection = Ce n'est ni un agenda scellé ni un carnet d'adresses scellé de Pinal Mail.

zero-access-object-too-large = Cet élément est trop volumineux pour Pinal Mail.

zero-access-object-without-uid = Cet élément n'a pas d'identifiant (UID).

zero-access-app-passwords-need-open-mode = Pinal Mail n'a pas accepté le mot de passe d'application. Les mots de passe d'application ne fonctionnent qu'en mode Ouvert, activé dans l'onglet Confidentialité de Pinal.

zero-access-not-an-app-password = Ce n'est pas un mot de passe d'application Pinal. Créez-en un dans l'onglet Confidentialité de Pinal : il ressemble à abcd2345-efgh6789-…

## Réglages

zero-access-title = Courrier à accès zéro
zero-access-off = Le stockage à accès zéro est désactivé
zero-access-off-about = Activez-le pour Pinal Mail dans votre compte Pinal, puis reconnectez-vous ici.

zero-access-mode-private = Mode privé : les serveurs de Pinal ne peuvent pas lire votre courrier, vos agendas ni vos contacts ; seules les apps de Pinal, avec vos clés, le peuvent.

zero-access-mode-open = Mode ouvert : les apps de messagerie standard peuvent aussi se connecter, avec des mots de passe d'application, tandis que les serveurs de Pinal gardent vos clés en mémoire pour elles.

zero-access-read-sealed = Picacho le lit scellé et l'ouvre sur cet appareil ; les recherches s'exécutent ici.

zero-access-read-with-app-password = Picacho le lit via IMAP avec un mot de passe d'application, comme le font les autres apps de messagerie.

zero-access-privacy-tab = Réglages de confidentialité

zero-access-app-password = Utiliser plutôt un mot de passe d'application

zero-access-app-password-about = En mode ouvert, lit cette boîte aux lettres via IMAP et SMTP, comme le font les autres apps de messagerie, au lieu de l'ouvrir ici. Créez le mot de passe d'application dans l'onglet Confidentialité de Pinal.

zero-access-use-app-password = Utiliser le mot de passe d'application

zero-access-open-here-instead = Ouvrir plutôt le courrier sur cet appareil

zero-access-open-here-instead-about = Reconnectez-vous à Pinal pour lire cette boîte aux lettres scellée, avec vos clés sur cet appareil, comme en mode privé.

zero-access-sealed-name = (Impossible d’ouvrir le nom)
zero-access-someone-elses-collection = Quelqu’un d’autre partage ceci avec vous. Seule cette personne peut le modifier ou le partager.
zero-access-shared-to-read = Ceci est partagé avec vous en lecture, sans modification possible.
zero-access-shares-to-read-or-write = Pinal Mail partage en lecture, ou en lecture et écriture.
zero-access-their-key = Sa clé : { $fingerprint }. Elle doit correspondre à celle affichée dans ses réglages.
zero-access-their-key-changed = Sa clé est maintenant { $fingerprint }. Vérifiez-la avec cette personne, puis choisissez à nouveau son accès.
zero-access-shared-by = Partagé par { $address }
zero-access-leave-book-title = Quitter le carnet d’adresses ?
zero-access-leave-book-body = « { $name } » est retiré de vos carnets d’adresses. Il reste chez son propriétaire, qui peut le partager à nouveau avec vous.
zero-access-left-book = Vous avez quitté le carnet d’adresses.
zero-access-key = Votre clé
zero-access-key-about = La personne qui partage un calendrier ou un carnet d’adresses avec vous peut la comparer à celle qu’elle voit.
zero-access-seal-names = Masquer les noms des calendriers et carnets d’adresses
zero-access-seal-names-about = Scelle les noms et les couleurs sur cet appareil pour que les serveurs de Pinal ne puissent pas les lire. Les noms déjà scellés le restent une fois l’option désactivée.
zero-access-names-sealed = Les noms sont scellés.
zero-access-names-readable = Les nouveaux noms ne sont pas scellés.
zero-access-publish-busy = Montrer quand je suis occupé
zero-access-publish-busy-about = Qui cherche une heure de réunion voit quand vous êtes occupé, jamais par quoi. Les serveurs de Pinal peuvent lire ces horaires.
zero-access-busy-published = Vos horaires occupés sont affichés.
zero-access-busy-withdrawn = Vos horaires occupés ne sont plus affichés.
