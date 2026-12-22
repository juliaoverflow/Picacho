# Text Picacho writes into mail other people receive: a reply's or
# forward's introduction, invitations, and read receipts. It's written in
# the language Settings → General chooses for outgoing mail (the
# interface's, unless another is chosen). "Re:" and "Fwd:" before subjects
# stay as they are: mail programs everywhere read them.

# Before the quoted original in a reply. Picacho also looks for this line
# in replies, to tell what was written from what's quoted.
outgoing-wrote = On { $date }, { $name } wrote:

# Starts a forwarded message's header, on its own line. Picacho also looks
# for this line, to tell what was written from what's forwarded.
outgoing-forwarded-message = ---------- Forwarded message ----------

# The forwarded message's header, below the line above. $name and $address:
# its sender's name and address.
outgoing-forward-header =
    From: { $name } <{ $address }>
    Date: { $date }
    Subject: { $subject }
    To: { $to }

# Below the forwarded message's header, when it had copies
outgoing-forward-cc = Cc: { $cc }

# The text of mail a rule sent on with the original message attached
outgoing-rule-attached = The original message is attached.

# An invitation's subject. $event: the event's title
outgoing-invitation = Invitation: { $event }

# A cancelled event's notice's subject
outgoing-cancelled = Cancelled: { $event }

# Starts a cancelled event's notice, before when it was
outgoing-was-cancelled = { $event } was cancelled.

# Starts an invitation, before when and where. $name: who invites
outgoing-invites-you = { $name } invites you to { $event }.

# The answer to a task assigned by mail. $who: who answers; $task: its title
outgoing-task-answer = { $status ->
        [accepted] { $who } has accepted the task { $task }.
        [declined] { $who } has declined the task { $task }.
        [tentative] { $who } may take on the task { $task }.
        [failed] { $who } couldn't do the task { $task }.
       *[other] { $who } has answered about the task { $task }.
    }

# A task's title where it has none
outgoing-task-untitled = Untitled task

# The subject of an answer to a request for free and busy times. $who: who answers
outgoing-free-busy-subject = Free and busy times of { $who }

# The text of an answer to a request for free and busy times
outgoing-free-busy-answer = When { $who } is busy, as asked for.

# Starts an invitation sent again to one guest who asked for it
outgoing-the-event-as-it-is-now = The event as it is now.

# Starts a proposal of another time for an event, before the time proposed
outgoing-proposes = { $name } proposes another time for { $event }:

# A read receipt's subject. $subject: the message's
outgoing-read = Read: { $subject }

# A read receipt's text, when the mail server writes the rest of it
outgoing-your-message-was-displayed = Your message “{ $subject }” was displayed.

# Starts a read receipt. $address: who it was shown to; $date: when
outgoing-your-message-to-was-displayed-on = Your message to { $address } was displayed on { $date }.

# In a read receipt, below the line above
outgoing-receipt-subject = Subject: { $subject }

# Ends a read receipt
outgoing-this-only-says-the-message-was = This only says the message was shown; it doesn't guarantee that it was read or understood.

outgoing-cloud-shared-as-links = Files shared as links:

# The text of a redirected message sent as an attachment, where the
# account's service can't redirect mail as it is
outgoing-redirect-attached = The redirected message is attached.

# Before a list of free times written into a message (Insert Available
# Times), a line for each day. $zone: the time zone the times are in
outgoing-available-times = Here are some times that work for me ({ $zone }):

# The subject of a vote sent in someone's meeting poll. $poll: its title
outgoing-poll-votes = Votes: { $poll }
# The text of a vote sent in someone's meeting poll. $name: the voter
outgoing-voted-in-poll = { $name } voted in the poll { $poll }.
# Sent to those who voted in a meeting poll from their calendar app, once
# it's decided. $poll: its title. $when: the time chosen
outgoing-poll-decided = The poll { $poll } is decided: { $when }.
