# Picacho in French: a community translation of locales/en/print.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

print-preview-title = Aperçu avant impression

print-paper = Papier

print-paper-automatic = Automatique

print-paper-letter = Letter

print-paper-legal = Legal

print-orientation = Orientation

print-portrait = Portrait

print-landscape = Paysage

print-margins = Marges

print-margins-narrow = Étroites

print-margins-normal = Normales

print-margins-wide = Larges

print-scale = Échelle

print-headers = En-têtes

print-header-full = Complets

print-header-compact = Compacts

print-header-none = Aucun

print-footer = Pied de page

print-page-numbers = Numéros de page

print-title-and-date = Titre et date d'impression

print-messages = Messages

print-each-on-a-new-page = Commencer chaque message sur une nouvelle page

print-page-of = Page { $page } sur { $count }

print-messages-title =
    { $count ->
        [one] { $count } message
       *[other] { $count } messages
    }

print-message-count =
    { $count ->
        [one] { $count } message
       *[other] { $count } messages
    }

print-summary =
    { $count ->
        [one] { $count } message
       *[other] { $count } messages
    } · { $pages ->
        [one] { $pages } page
       *[other] { $pages } pages
    }

print-laying-out = Mise en page…

print-updating = Mise à jour…

print-more-pages-not-shown =
    { $count ->
        [one] { $count } page de plus sera imprimée, non affichée ici
       *[other] { $count } pages de plus seront imprimées, non affichées ici
    }

print-too-many-pages = Trop de pages : ce qui ne tient pas dans 5 000 pages (ou 500 pour un seul message) est omis, et les pages l’indiquent.

print-nothing-to-print = Il n'y a rien à imprimer.

print-save-as = Enregistrer sous

print-text = Texte

print-print = Imprimer…

print-save-as-html = Enregistrer en HTML…

print-save-as-text = Enregistrer en texte…

print-print-selected = Imprimer les messages sélectionnés

print-select-messages-to-print = Sélectionnez d'abord les messages à imprimer.

print-only-the-first =
    { $count ->
        [one] Seul le premier message est imprimé à la fois.
       *[other] Seuls les { $count } premiers messages sont imprimés à la fois.
    }

print-some-couldnt-be-read =
    { $count ->
        [one] { $count } message n'a pas pu être téléchargé en entier : son aperçu est imprimé à la place.
       *[other] { $count } messages n'ont pas pu être téléchargés en entier : leurs aperçus sont imprimés à la place.
    }

print-saving = Enregistrement…

print-saved-as-html = Enregistré en HTML

print-saved-as-text = Enregistré en texte

print-couldnt-save = Impossible d'enregistrer le fichier : { $e }

print-conversation-title = { $subject } ({ $count ->
        [one] { $count } message
       *[other] { $count } messages
    })

print-print-conversation = Imprimer la conversation…

print-save-conversation-as-pdf = Enregistrer la conversation en PDF…

print-message-id = Message-ID

print-message-of = Message { $number } sur { $count }

print-only-the-preview = Seul l’aperçu de ce message a pu être imprimé : il n’a pas pu être téléchargé en entier.

print-date-span = { $first } – { $last }

print-people = Personnes : { $people }

print-people-and-more = Personnes : { $people } et { $count ->
        [one] { $count } autre
       *[other] { $count } autres
    }

print-printed-on = Imprimé le { $date }

print-subject = Objet

print-page = Page

print-contents = Sommaire

print-contents-page = Commencer par une page de sommaire

print-archival = PDF d’archivage (PDF/A-2b) à l’enregistrement

print-message-cut-short = Ce message dépasse le nombre maximal de pages imprimées pour un message : la suite est omise.

print-messages-left-out = { $count ->
        [one] { $count } message de plus n’a pas été imprimé : une impression s’arrête à { $pages } pages.
       *[other] { $count } messages de plus n’ont pas été imprimés : une impression s’arrête à { $pages } pages.
    }

print-laying-out-messages = Mise en page du message { $done } sur { $count }…

print-progress = Préparation du message { $done } sur { $count }…

print-saved-not-archival = Enregistré en PDF ; il n’a pas pu être rendu archivable (PDF/A), c’est donc un PDF ordinaire.

print-finding-conversation = Recherche du reste de la conversation…

print-conversation-not-completed = Le serveur est injoignable : seuls les messages de la conversation présents sur cet appareil sont inclus.

print-saved-archival-outlined = Enregistré en PDF d’archivage (PDF/A). Une partie du texte est dessinée sous forme de tracés et ne peut pas être recherchée : sa police n’autorise pas l’incorporation.
