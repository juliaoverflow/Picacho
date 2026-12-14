# src/display/composer/voice.rs, src/display/voice_notes.rs and
# src/manage/voice_note.rs: recording a voice note in the composer, and
# playing one in the reader.

# The composer's footer button.
voice-note-record = Record Voice Note

# The footer while recording; $time is minutes and seconds (0:42).
voice-note-recording = Recording { $time }
voice-note-stop = Stop and Attach
voice-note-discard = Discard Recording
voice-note-saving = Attaching the voice note…
voice-note-still-recording = Stop the recording before sending.

# A recording's file name, before ".opus"; $time is its date and time.
voice-note-file-name = Voice note { $time }
voice-note-empty = Nothing was recorded.
voice-note-no-microphone = No microphone could be used.
voice-note-denied = Picacho isn't allowed to use the microphone. Allow it in your system's privacy settings.
voice-note-microphone-busy = Another app is using the microphone.

# $error is the system's reason.
voice-note-microphone-lost = The microphone stopped: { $error }
voice-note-failed = Recording failed.

# The reader's player under a voice note attachment.
voice-note-play = Play
voice-note-pause = Pause
voice-note-loading = Loading…

# The waveform, for screen readers; $name is the file's name.
voice-note-waveform = Voice note { $name }
voice-note-unreadable = This recording can't be played.
voice-note-too-long = This recording is too large to play here.
voice-note-cant-play = The recording couldn't be played.
