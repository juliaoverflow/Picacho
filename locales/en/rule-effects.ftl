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

## Extensions: programs handed a message as typed JSON

# $id: the extension's id (its folder's name)
rule-effects-extension-not-installed = The extension “{ $id }” isn't installed on this computer

# $id: the extension's id; $why: what's wrong with its extension.json
rule-effects-extension-manifest = The extension “{ $id }” can't be used: its extension.json isn't right ({ $why })

# $name: the extension's name
rule-effects-extension-not-allowed = The extension “{ $name }” hasn't been allowed on this computer, or changed since: allow it in Settings → Rules & Layout

rule-effects-extension-didnt-start = Couldn't start the extension “{ $name }”

rule-effects-extension-took-too-long = The extension “{ $name }” took too long and was stopped

rule-effects-extension-bad-answer = The extension “{ $name }” answered with something Picacho doesn't understand

# $detail: the first line of its error output, or its exit status
rule-effects-extension-failed = The extension “{ $name }” failed: { $detail }
