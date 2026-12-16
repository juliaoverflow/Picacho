# Picacho in French: a community translation of locales/en/preview.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

preview-view = Afficher
preview-pages = Pages
preview-text = Texte
preview-table = Tableau
preview-source = Source
preview-zoom-out = Zoom arrière
preview-zoom-in = Zoom avant
preview-fit = Ajuster à la largeur
preview-wrap = Retour à la ligne
preview-summary-pdf = { $pages ->
        [one] PDF · { $pages } page
       *[other] PDF · { $pages } pages
    }
preview-summary-table = { $rows ->
        [one] { $rows } ligne
       *[other] { $rows } lignes
    } × { $columns ->
        [one] { $columns } colonne
       *[other] { $columns } colonnes
    }
preview-summary-text = { $encoding } · { $lines ->
        [one] { $lines } ligne
       *[other] { $lines } lignes
    }
preview-summary-document = Texte lu dans le document (sa mise en page n’est pas conservée)
preview-pdf-no-pages = { $error } Son texte est affiché à la place.
preview-more-pages = { $count ->
        [one] { $count } page de plus n’est pas affichée.
       *[other] { $count } pages de plus ne sont pas affichées.
    }
preview-truncated = Ce fichier est long : seul son début est affiché.
preview-bidi = { $count ->
        [one] Ce texte contient un caractère qui change l’ordre d’affichage du texte. Il est affiché sous forme de code (comme ⟨U+202E⟩) pour ne pas pouvoir déguiser le texte.
       *[other] Ce texte contient { $count } caractères qui changent l’ordre d’affichage du texte. Ils sont affichés sous forme de codes (comme ⟨U+202E⟩) pour ne pas pouvoir déguiser le texte.
    }
preview-loading = Ouverture de { $name }…
preview-pdf-text-loading = Lecture du texte du PDF…
preview-page-of = Page { $page } sur { $count }
preview-read-only = Aperçu en lecture seule : rien dans ce fichier n’est exécuté, et rien de ce vers quoi il pointe n’est chargé.
preview-copy-text = Copier le texte
preview-copied = Texte copié dans le presse-papiers.
preview-open-elsewhere = Ouvrir dans une autre app
preview-file-too-large = Ce fichier est trop volumineux pour l’aperçu. Ouvrez-le dans une autre app ou enregistrez-le.
preview-not-text = Ce fichier n’est pas du texte : il ne peut pas être affiché comme du texte.
preview-no-text = Aucun texte n’a pu être lu dans ce fichier.
preview-pdf-invalid = Ce n’est pas un PDF que Picacho peut lire, ou il est endommagé.
preview-pdf-encrypted = Ce PDF est protégé par un mot de passe : ses pages ne peuvent pas être affichées.
preview-pdf-no-such-page = Cette page n’est pas dans le PDF.
preview-pdf-page-size-invalid = La taille de cette page n’est pas valide.
preview-pdf-page-unreadable = Cette page n’a pas pu être dessinée.
preview-pdf-too-slow = Le dessin de cette page a pris trop de temps : il a été arrêté.
preview-pdf-renderer-stopped = Les pages du PDF n’ont pas pu être dessinées : le dessin s’est arrêté, peut-être parce que le fichier demande trop de mémoire.

preview-document = Document
preview-summary-word = { $blocks ->
        [one] Document · { $blocks } paragraphe
       *[other] Document · { $blocks } paragraphes
    }
preview-summary-sheets = { $sheets ->
        [one] { $sheets } feuille
       *[other] { $sheets } feuilles
    }
preview-sheet-number = Feuille { $n }
preview-pdf-encrypted-ask = Ce PDF est protégé par un mot de passe. Saisissez-le pour afficher ses pages et son texte.
preview-pdf-password = Mot de passe
preview-pdf-unlock = Ouvrir
preview-pdf-wrong-password = Ce mot de passe n’ouvre pas ce PDF.
preview-pdf-password-kept = Le mot de passe sert uniquement à ouvrir ce PDF ici, et il est oublié à la fermeture de l’aperçu.
preview-pdf-unsupported-encryption = Ce PDF est chiffré d’une façon que Picacho ne sait pas lire.
preview-pdf-text-progress = Lecture du texte du PDF : page { $page } sur { $count }…
preview-pdf-no-text = Ce PDF n’a pas de texte lisible : ses pages sont peut-être des images (une numérisation).

preview-server-couldnt-convert = Le serveur de messagerie n'a pas pu convertir ce fichier pour l'aperçu.
