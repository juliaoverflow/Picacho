# Picacho in French: a community translation of locales/en/read-aloud.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

read-aloud-read-message = Lire à voix haute
read-aloud-read-digest = Lire à voix haute
read-aloud-player = Lecture à voix haute
read-aloud-play = Lire
read-aloud-pause = Pause
read-aloud-play-again = Relire
read-aloud-previous = Phrase précédente
read-aloud-next = Phrase suivante
read-aloud-stop = Arrêter la lecture
read-aloud-speed-value = { $speed }×
read-aloud-speed = Vitesse : { $speed }
read-aloud-progress = { $at } sur { $count }
read-aloud-preparing = Préparation…
read-aloud-finished = Lecture terminée.
read-aloud-shortcut-read = Lire à voix haute, mettre en pause ou reprendre
read-aloud-shortcut-stop = Arrêter la lecture à voix haute
read-aloud-shortcut-faster = Lire à voix haute plus vite
read-aloud-shortcut-slower = Lire à voix haute plus lentement
read-aloud-settings = Lecture à voix haute
read-aloud-settings-speed = Vitesse
read-aloud-settings-speed-explained = La vitesse à laquelle les messages et les synthèses sont lus, avec les voix de votre système.
read-aloud-settings-quoted = Lire le texte cité et les signatures
read-aloud-settings-quoted-explained = Lire aussi le message précédent cité par une réponse, et la signature de l'expéditeur.
read-aloud-from = De { $sender }.
read-aloud-subject = Objet : { $subject }.
read-aloud-no-subject = Sans objet
read-aloud-received = Reçu le { $date } à { $time }.
read-aloud-sent = Envoyé le { $date } à { $time }.
read-aloud-no-text = Ce message ne contient pas de texte.
read-aloud-attachments = { $count ->
    [one] Il contient une pièce jointe.
   *[other] Il contient { $count } pièces jointes.
}
read-aloud-has-attachments = Il contient des pièces jointes.
read-aloud-link = lien vers { $site }
read-aloud-cut = La suite est trop longue pour être lue à voix haute.
read-aloud-digest-title = Synthèse quotidienne, { $day }
read-aloud-digest-count = { $category } : { $count }
read-aloud-message-gone = Le message n'est plus là.
read-aloud-unavailable = La lecture à voix haute n'est pas disponible sur cet appareil.
read-aloud-no-voices = Aucune voix n'est disponible sur cet appareil pour la lecture. Ajoutez-en une dans les réglages vocaux de votre système.
read-aloud-no-sound = Aucune sortie audio n'est disponible pour la lecture à voix haute.
read-aloud-synthesis-failed = La voix de votre système n'a pas pu lire ceci.
read-aloud-install-dispatcher = La lecture à voix haute utilise Speech Dispatcher. Installez-le (le paquet speech-dispatcher) avec une voix comme espeak-ng.
read-aloud-flatpak-needs-dispatcher = La lecture à voix haute utilise le Speech Dispatcher de cet ordinateur. Installez-le (le paquet speech-dispatcher) avec une voix comme espeak-ng, puis démarrez-le.
read-aloud-dispatcher-address = L'adresse de Speech Dispatcher (SPEECHD_ADDRESS) n'est pas utilisable par Picacho : il faut un socket sur cet ordinateur.
read-aloud-dispatcher-gone = Speech Dispatcher s'est arrêté.
read-aloud-dispatcher-silent = Speech Dispatcher n'a pas répondu.
read-aloud-dispatcher-refused = Speech Dispatcher a refusé : { $reason }
