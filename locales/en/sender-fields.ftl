# src/manage/security_label.rs, src/manage/author.rs,
# src/manage/message_context.rs, src/display/sender_fields.rs and
# src/display/composer/security_label.rs: what a message's sender says of it.
# A security label (RFC 7444) is a marking such as SECRET, set by the sender;
# nothing confirms it.

# Said by screen readers for a labelled message; $label is its marking.
security-label-spoken = Security label: { $label }

# Under the marking at the top of a message.
security-label-claim = Security label set by the sender
security-label-repeated = This message has more than one security label. Only the first is shown.

# In place of a marking, for a label only software reads. $type is its kind
# (ESS, X.411, XML, or a web address).
security-label-unmarked = Security label ({ $type })

# A label's classification, in the message's details.
security-label-class-unmarked = Unmarked
security-label-class-unclassified = Unclassified
security-label-class-restricted = Restricted
security-label-class-confidential = Confidential
security-label-class-secret = Secret
security-label-class-top-secret = Top secret

# One only the sender's organization can name; $number is its number.
security-label-class-number = Classification { $number }

# Names of rows in the message's details, in lowercase as "from:" is there.
security-label-row = label:
security-label-history-row = changed:
message-author-row = author:
message-context-row = kind:

# What servers did to the label on the way. $by is a server's name, $date
# as the server wrote it, $label and $before are markings.
security-label-added = { $by } added { $label } ({ $date })
security-label-replaced = { $by } changed { $before } to { $label } ({ $date })
security-label-deleted = { $by } removed { $label } ({ $date })

# In place of a marking the server didn't name.
security-label-unknown = a label

# A line in a printed message's header.
security-label-print = Security label

# The composer's row for choosing a label, and its choice of none.
security-label-choose = Security label
security-label-none = None

# In the composer, while an answer's label isn't the original's.
security-label-answering = The original is labelled { $label }.

# $service is a mail service (Proton).
security-label-cant-be-sent = { $service } can’t send security labels. Remove the label, or send from another account.

# Under the sender's name, where the message names someone else as its writer.
# $author is a name and address. Anyone can write it, so it is never stated as
# fact.
message-author-listed = Says { $author } wrote it, through a mailing list
message-author-direct = Says { $author } wrote it (not verified)

# Kinds of message (RFC 3458), beside their icons.
message-context-voice = Voice message
message-context-fax = Fax
message-context-pager = Pager message
message-context-multimedia = Multimedia message
