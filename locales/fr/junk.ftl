# Picacho in French: a community translation of locales/en/junk.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

junk-section = Courrier indésirable

junk-filter-on-this-computer = Filtrer le courrier indésirable sur cet ordinateur

junk-filter-on-this-computer-caption = Apprend du courrier que vous déplacez vers et hors des indésirables, et déplace dans les indésirables le nouveau courrier dont il est sûr qu'il en est. Il apprend même lorsqu'il est désactivé.

junk-sensitivity = Sensibilité

junk-sensitivity-caption = Le degré de certitude requis avant de classer un message comme indésirable.

junk-sensitivity-cautious = Prudente

junk-sensitivity-balanced = Équilibrée

junk-sensitivity-aggressive = Agressive

junk-spare-known = Ne jamais classer en indésirable le courrier de personnes que vous connaissez

junk-spare-known-caption = Les personnes de votre carnet d'adresses et celles à qui vous avez écrit.

junk-mark-read = Marquer les indésirables comme lus

junk-reading-what-it-learned = Lecture de ce qu'il a appris…

junk-taught = { $spam } indésirables et { $ham } légitimes appris jusqu'ici.

junk-needs-more = Il commencera à juger quand il aura { $spam } indésirables et { $ham } légitimes de plus pour apprendre.

junk-learning = Apprentissage à partir du courrier d'ici…

junk-checking = Recherche d'indésirables dans vos boîtes de réception…

junk-forgetting = Oubli de ce qu'il a appris…

junk-learn-from-mail-here = Apprendre du courrier d'ici

junk-check-inboxes-now = Vérifier les boîtes de réception maintenant

junk-forget-what-it-learned = Oublier ce qu'il a appris…

junk-forget-for-good = Oublier définitivement

junk-keep-it = Le garder

junk-learn-caption = « Apprendre du courrier d'ici » considère les indésirables de chaque compte comme du courrier indésirable et le courrier lu de sa boîte de réception comme légitime. Ce qu'il apprend reste sur cet ordinateur, sous forme d'empreintes brouillées plutôt que de mots.

junk-trained =
    { $total ->
        [0] Rien de nouveau à apprendre : le courrier d'ici a déjà servi à l'apprentissage.
       *[other] Apprentissage à partir de { $spam } messages indésirables et { $ham } légitimes.
    }

junk-couldnt-learn = Le filtre anti-indésirables n'a pas pu apprendre : { $e }

junk-swept =
    { $count ->
        [0] Aucun indésirable trouvé dans vos boîtes de réception.
        [one] 1 message déplacé vers les indésirables.
       *[other] { $shown } messages déplacés vers les indésirables.
    }

junk-couldnt-check = Les indésirables n'ont pas pu être déplacés partout : { $e }

junk-forgotten = Le filtre anti-indésirables a oublié tout ce qu'il avait appris.

junk-couldnt-forget = Le filtre anti-indésirables n'a pas pu oublier : { $e }

junk-accounts = Comptes jugés par le filtre anti-indésirables

junk-server-headers = En-têtes anti-spam des serveurs

junk-server-headers-caption = Les serveurs de messagerie qui exécutent un filtre anti-spam (SpamAssassin, Rspamd, Microsoft 365) écrivent leur verdict dans chaque message. Ne le croyez que pour les serveurs dont vous savez qu'ils en exécutent un : n'importe qui peut écrire de tels en-têtes. Un serveur indiquant qu'un message n'est pas du spam ne l'empêche jamais d'être classé en indésirable.

junk-trust-server = Déplacer vers les indésirables le courrier que son filtre anti-spam juge indésirable

junk-score = Indésirable à partir du score

junk-score-caption = Votre propre seuil pour les scores de SpamAssassin, Rspamd et autres. Le niveau de confiance anti-spam de Microsoft suit le sien.

junk-score-servers-own = Verdict du serveur

junk-score-at-least = { $score } et plus

junk-engine-spamassassin = SpamAssassin

junk-engine-rspamd = Rspamd

junk-engine-microsoft = Microsoft 365 et Exchange

junk-engine-other = Autres indicateurs de spam

junk-server-says-spam = { $engine } sur le serveur a marqué ce message comme spam.

junk-server-says-spam-score = { $engine } sur le serveur a marqué ce message comme spam (score { $score }).
