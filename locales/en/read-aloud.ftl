# src/display/read_aloud.rs and src/manage/speech: reading a message or a
# daily digest aloud with the system's voices, and its player.

# The reader's toolbar, a message's menu, and the player's name for screen
# readers.
read-aloud-read-message = Read Aloud
read-aloud-read-digest = Read Aloud
read-aloud-player = Read Aloud

# The player's buttons.
read-aloud-play = Play
read-aloud-pause = Pause
read-aloud-play-again = Play Again
read-aloud-previous = Previous Sentence
read-aloud-next = Next Sentence
read-aloud-stop = Stop Reading

# The speed: "1.25×". $speed is the number, with the language's decimal mark.
read-aloud-speed-value = { $speed }×
# The speed button's name: "Speed: 1.25×".
read-aloud-speed = Speed: { $speed }

# Where the player is: "3 of 14" (sentences).
read-aloud-progress = { $at } of { $count }
read-aloud-preparing = Getting it ready…
read-aloud-finished = Finished reading.

# Keyboard shortcuts' names (Settings → Keyboard Shortcuts, the command palette).
read-aloud-shortcut-read = Read Aloud, Pause or Resume
read-aloud-shortcut-stop = Stop Reading Aloud
read-aloud-shortcut-faster = Read Aloud Faster
read-aloud-shortcut-slower = Read Aloud Slower

# Settings → Reading.
read-aloud-settings = Read Aloud
read-aloud-settings-speed = Speed
read-aloud-settings-speed-explained = How fast messages and digests are read, with your system's voices.
read-aloud-settings-quoted = Read quoted text and signatures
read-aloud-settings-quoted-explained = Also read the earlier message a reply quotes, and the sender's signature.

# What is said before a message's text. $date is a long date, $time a time
# of day.
read-aloud-from = From { $sender }.
read-aloud-subject = Subject: { $subject }.
read-aloud-no-subject = No subject
read-aloud-received = Received { $date } at { $time }.
read-aloud-sent = Sent { $date } at { $time }.
read-aloud-no-text = This message has no text.
read-aloud-attachments = { $count ->
    [one] It has an attachment.
   *[other] It has { $count } attachments.
}
read-aloud-has-attachments = It has attachments.
# Said in place of a link's whole address: "link to example.com".
read-aloud-link = link to { $site }
# Said at the end of a very long message, after what was read.
read-aloud-cut = The rest is too long to read aloud.

# A digest read aloud: its day ("Daily digest, Today"), and each other
# kind of mail with how many ("Newsletters: 5").
read-aloud-digest-title = Daily digest, { $day }
read-aloud-digest-count = { $category }: { $count }

# What went wrong.
read-aloud-message-gone = The message is no longer here.
read-aloud-unavailable = Reading aloud isn't available on this device.
read-aloud-no-voices = There's no voice on this device to read with. Add one in your system's speech settings.
read-aloud-no-sound = There's no sound output to read aloud with.
read-aloud-synthesis-failed = Your system's voice couldn't read this.
read-aloud-install-dispatcher = Reading aloud uses Speech Dispatcher. Install it (the speech-dispatcher package) with a voice such as espeak-ng.
read-aloud-flatpak-needs-dispatcher = Reading aloud uses Speech Dispatcher on this computer. Install it (the speech-dispatcher package) with a voice such as espeak-ng, and start it.
read-aloud-dispatcher-address = Speech Dispatcher's address (SPEECHD_ADDRESS) isn't one Picacho can use: a socket on this computer.
read-aloud-dispatcher-gone = Speech Dispatcher stopped.
read-aloud-dispatcher-silent = Speech Dispatcher didn't answer.
read-aloud-dispatcher-refused = Speech Dispatcher refused: { $reason }
