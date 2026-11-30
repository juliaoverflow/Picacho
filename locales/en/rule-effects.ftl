# What rules do beyond marks and moves: forwarding, redirecting, automatic
# replies, copies, deleting for good, sounds and commands.

# $count: how many; $email: the account
rule-effects-too-much-sent = Rules have sent { $count } messages from { $email } in the last hour: the rest wait until the next hour

# $name: a template's name
rule-effects-template-gone = The template “{ $name }” a rule replies with is gone: choose another in Settings → Rules & Layout

# $command: the command
rule-effects-command-not-allowed = The command “{ $command }” hasn't been allowed on this computer: allow it in Settings → Rules & Layout

# $error: what went wrong. The message itself was sent.
rule-effects-after-sending-failed = It was sent, but a rule couldn't do everything after sending: { $error }

rule-effects-encrypted-not-forwarded = Encrypted messages aren't forwarded by rules

rule-effects-too-many-commands = Too many commands are waiting to run: this one was left out

# $program: the program a rule runs
rule-effects-command-didnt-start = Couldn't start { $program }

rule-effects-command-took-too-long = { $program } took too long and was stopped
