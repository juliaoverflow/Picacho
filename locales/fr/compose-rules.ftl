# Picacho in French: a community translation of locales/en/compose-rules.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

compose-rules-method-any = OpenPGP ou S/MIME

compose-rules-applies-internal = Dans l'organisation

compose-rules-applies-external = Hors de l'organisation

compose-rules-applies-everyone = Tout le monde

compose-rules-and-more = { $names } et { $more } autres

compose-rules-no-own-openpgp-key = vous n'avez pas de clé OpenPGP à vous (Réglages → Chiffrement)

compose-rules-key-missing = { $address } n'a pas de clé OpenPGP ici

compose-rules-key-expired-on = la clé OpenPGP de { $address } a expiré le { $date }

compose-rules-key-expired = la clé OpenPGP de { $address } a expiré

compose-rules-key-revoked = la clé OpenPGP de { $address } a été révoquée

compose-rules-key-unsupported = la clé OpenPGP de { $address } utilise un chiffrement que Picacho ne prend pas en charge

compose-rules-key-not-for-encryption = la clé OpenPGP de { $address } ne permet pas de chiffrer

compose-rules-certificate-missing = { $address } n'a pas de certificat S/MIME ici

compose-rules-certificate-expired-on = le certificat S/MIME de { $address } a expiré le { $date }

compose-rules-certificate-expired = le certificat S/MIME de { $address } a expiré

compose-rules-certificate-revoked = le certificat S/MIME de { $address } a été révoqué

compose-rules-key-expires-before-sending = La clé OpenPGP de { $address } expire le { $date }, avant l'envoi de ce message : il ne partira pas si la clé n'est pas renouvelée d'ici là.

compose-rules-certificate-expires-before-sending = Le certificat S/MIME de { $address } expire le { $date }, avant l'envoi de ce message : il ne partira pas si le certificat n'est pas renouvelé d'ici là.

compose-rules-blocked = Non envoyé : la règle « { $rule } » exige le chiffrement pour { $who }, mais { $reasons }. Rien n'a été envoyé en clair.

compose-rules-blocked-conflict = La règle « { $openpgp_rule } » exige OpenPGP pour { $openpgp_address } et la règle « { $smime_rule } » exige S/MIME pour { $smime_address } : un même message ne peut pas être les deux. Envoyez-leur des messages séparés.

composer-rules-encryption-required = Le chiffrement reste activé : la règle « { $rule } » l'exige pour { $who }.

composer-rules-kind-required = La règle « { $rule } » exige le chiffrement { $kind }.

composer-rules-plain-doubt = La règle « { $rule } » demande du texte brut pour ces destinataires, mais le message est mis en forme.

composer-rules-looking-up-keys = Recherche des clés OpenPGP des destinataires…

composer-rules-cant-encrypt = La règle « { $rule } » exige le chiffrement pour { $who }, mais { $reasons }. Il ne peut pas être envoyé d'ici là.

composer-rules-encrypted = Chiffré avec { $kind }, comme l'exige la règle « { $rule } » pour { $who }.

composer-rules-encrypted-preferred = Chiffré, comme le préfère la règle « { $rule } ».

composer-rules-prefers-encryption = La règle « { $rule } » préfère le chiffrement, mais tous les destinataires n'ont pas de clé ou de certificat ici.

composer-rules-formatted = Mis en forme (règle « { $rule } »)

composer-rules-plain = Texte brut (règle « { $rule } »)

composer-rules-signature = Signature de la règle « { $rule } »

composer-rules-no-signature = Sans signature (règle « { $rule } »)

recipient-rules-title = Règles par destinataire

recipient-rules-explained = Choisissez le format, la signature ou le chiffrement pour certaines personnes, certains domaines ou expéditeurs. Pour chaque destinataire, la première règle qui dit quelque chose décide ; un message à plusieurs personnes les suit toutes : en texte brut si une règle le demande, chiffré si une règle l'exige.

recipient-rules-add = Ajouter une règle

recipient-rules-new-rule = Nouvelle règle

recipient-rules-edit-rule = Modifier la règle

recipient-rules-name-placeholder = Nom (facultatif), par ex. Listes du noyau

recipient-rules-patterns-placeholder = Adresses et domaines, par ex. lists.kernel.org, legal@example.com

recipient-rules-patterns-caption = Un domaine couvre aussi ses sous-domaines. Séparez-les par des virgules ou des espaces.

recipient-rules-organization-caption = Dans l'organisation signifie aux domaines de l'organisation (Envoi, plus haut), ou au domaine de votre adresse s'il n'y en a aucun.

recipient-rules-everyone-caption = Avec un expéditeur choisi ci-dessous, cela donne à cette boîte aux lettres ses propres réglages par défaut.

recipient-rules-applies-to = S'applique à

recipient-rules-applies-listed = Ces adresses et domaines

recipient-rules-from = De

recipient-rules-every-sender = Toutes les boîtes aux lettres

recipient-rules-removed-account = Un compte supprimé

recipient-rules-as-usual = Comme d'habitude

recipient-rules-format-plain = Texte brut

recipient-rules-format-formatted = Mis en forme

recipient-rules-signature-none = Sans signature

recipient-rules-signature-own = Cette signature

recipient-rules-signature-placeholder = La signature, en Markdown ou en HTML

recipient-rules-encryption = Chiffrement

recipient-rules-encryption-prefer = Si possible

recipient-rules-encryption-require = Toujours

recipient-rules-encryption-prefer-caption = Chiffré dès que la clé ou le certificat de chaque destinataire est ici ; sinon envoyé comme d'habitude.

recipient-rules-encryption-require-caption = Jamais envoyé en clair : tant que la clé d'un destinataire manque, a expiré ou a été révoquée, le message ne peut pas être envoyé.

recipient-rules-method = Type

recipient-rules-cancel = Annuler

recipient-rules-save = Enregistrer la règle

recipient-rules-saved = Règle « { $name } » enregistrée

recipient-rules-edit = @Modifier la règle

recipient-rules-remove = @Supprimer la règle

recipient-rules-move-up = @Monter

recipient-rules-move-down = @Descendre

recipient-rules-turned-on = Règle activée

recipient-rules-too-many = Il peut y avoir au plus { $most } règles

recipient-rules-not-addresses = Ceci n'est ni une adresse ni un domaine : { $words }

recipient-rules-needs-recipients = Ajoutez au moins une adresse ou un domaine

recipient-rules-needs-signature = Écrivez la signature que donne cette règle

recipient-rules-does-nothing = Choisissez un format, une signature ou un chiffrement pour cette règle

recipient-rules-effect-prefers = Chiffré avec { $kind } si possible

recipient-rules-effect-requires = Toujours chiffré avec { $kind }

recipient-rules-effect-from = De { $sender }

compose-rules-revocation-unchecked = le certificat S/MIME de { $address } n'a pas pu être vérifié avec la liste de révocation de son émetteur ({ $why })

composer-rules-revocation-checked-when-sent = Le certificat S/MIME de { $address } est vérifié avec la liste de révocation de son émetteur à l'envoi : le message ne partira pas si ce n'est pas possible.

composer-rules-revocation-unknown = Aucune liste de révocation ici ne couvre encore le certificat S/MIME de { $address } ({ $why }) : la liste de son émetteur est téléchargée à l'envoi.

recipient-rules-check-revocation = Seulement si la révocation peut être vérifiée

recipient-rules-check-revocation-caption = Avec S/MIME : envoyé seulement une fois établi, par la liste de révocation en cours de son émetteur, que le certificat de chaque destinataire n'est pas révoqué.

recipient-rules-effect-revocation = Révocation vérifiée
