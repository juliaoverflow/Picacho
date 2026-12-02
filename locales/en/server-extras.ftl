# src/display/server_extras.rs: what some mail servers add, in an account's Settings and the reader.

server-extras-show = Show

server-extras-save = Save

server-extras-remove = Remove

server-extras-cancel = Cancel

server-extras-edit = Edit

server-extras-check = Check

server-extras-folder-notes = Folder notes

server-extras-folder-notes-caption = Notes the server keeps on this account's folders, written here or in other mail apps.

server-extras-no-folder-has-a-note = No folder has a note.

server-extras-junk-filter = Filter for mail moved to Junk

server-extras-junk-filter-caption = A filter on the server (by its name) run whenever mail is moved to Junk, such as one that teaches the server's spam filter.

# $script: the filter's name
server-extras-junk-filter-now = The server runs “{ $script }” whenever mail is moved to Junk.

server-extras-filter-name = Filter name

server-extras-write-the-filters-name = Write the filter's name first.

server-extras-junk-filter-saved = The filter now runs on mail moved to Junk.

server-extras-junk-filter-removed = No filter runs on mail moved to Junk now.

server-extras-saved-searches-on-the-server = Saved searches on the server

server-extras-saved-searches-caption = Searches kept on this account's server, where other mail apps find them too: copy your saved searches there, and run one on a folder from the message list's filter menu.

server-extras-copy-to-server = Copy to Server

# $n: how many searches
server-extras-copied-searches = { $n ->
        [one] Copied 1 search to the server.
       *[other] Copied { $n } searches to the server.
    }

server-extras-mail-waiting-at-a-relay = Mail waiting at a relay

server-extras-relay-caption = For a domain whose own mail server isn't always connected: its mail waits at this account's outgoing server. Write the domains, separated by commas.

# $domains: domain names, separated by commas
server-extras-relay-domains-now = Mail for { $domains } waits at this account's outgoing server.

server-extras-relay-domains-saved = Relay domains saved.

server-extras-ask-to-send-it = Ask to Send It

server-extras-take-it-now = Take It Now

server-extras-the-relay-is-sending-it = The relay is sending the waiting mail on.

# $n: how many messages
server-extras-took-relayed-mail = { $n ->
        [0] No mail was waiting.
        [one] Took 1 message into the inbox.
       *[other] Took { $n } messages into the inbox.
    }

# $domain: the account's domain
server-extras-tls-reports-for = TLS reports for { $domain }

server-extras-tls-reports-caption = Whether mail servers delivering to your domain are asked to report how encryption went (TLS-RPT).

# $to: where reports go (mailto: or https: addresses)
server-extras-tls-reports-go-to = Mail servers send their reports to { $to }.

server-extras-no-tls-reports = { $domain } asks for no TLS reports. To get them, publish a TXT record at _smtp._tls.{ $domain } such as “v=TLSRPTv1; rua=mailto:reports@{ $domain }”.

server-extras-add-note = Add Note

server-extras-note = Note

server-extras-the-server-kept-no-note = The server didn't keep the note.

server-extras-read-again = Read Again

server-extras-no-searches-are-kept-on-the-server = No searches are kept on this account's server yet.

# $name: the search's name on the server
server-extras-kept-search-in-menu = On the Server: { $name }

# $name: the name of a search the server keeps for everyone
server-extras-shared-search-in-menu = Shared on the Server: { $name }

server-extras-shared-with-everyone = Shared with everyone

server-extras-the-server-kept-the-search = The server didn't remove the search.

# $name: the search's name on the server
server-extras-search-removed-from-the-server = Removed “{ $name }” from the server.
