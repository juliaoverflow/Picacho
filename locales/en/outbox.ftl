# src/manage/outbox.rs: messages sent while their server couldn't be reached, waiting in the Outbox for a connection; the Outbox dialog, the sidebar's line and the notices (src/display/outbox.rs).

outbox-title = Outbox

outbox-caption = Messages sent while offline wait here and go as soon as there’s a connection. Open one to change it before it goes.

outbox-empty = Nothing is waiting to be sent.

outbox-status = { $count ->
    [one] 1 message waiting to be sent
   *[other] { $count } messages waiting to be sent
}

outbox-status-failed = { $failed ->
    [one] { $count } in the Outbox, 1 not sent
   *[other] { $count } in the Outbox, { $failed } not sent
}

outbox-to = To { $to }

outbox-waiting = Waiting for a connection since { $since }

outbox-waiting-tried = { $count ->
    [one] Waiting since { $since }, tried once: { $reason }
   *[other] Waiting since { $since }, tried { $count } times: { $reason }
}

outbox-sending = Sending…

outbox-failed = Not sent: { $error }

outbox-send-now = Send Now

outbox-try-again = Try Again

outbox-send-all = Send All Now

outbox-edit = Edit

outbox-move-to-drafts = Move to Drafts

outbox-delete = Delete

outbox-being-sent = This message is being sent.

outbox-moved-to-drafts = Moved to Drafts. It’s sent only when you send it again.

outbox-saved-offline = No connection: the message waits in the Outbox and is sent when you’re back online.

outbox-message-sent = Message from the Outbox sent. { $notes }

outbox-couldnt-send = A message in the Outbox couldn’t be sent: { $error } It waits there for you to fix it.

outbox-draft-waiting = In the Outbox, waiting for a connection · { $body }

outbox-draft-failed = In the Outbox, not sent: { $send_error } · { $body }

outbox-banner-waiting = In the Outbox: it’s sent as soon as there’s a connection, unless it’s open here.

outbox-banner-failed = In the Outbox, not sent: { $send_error } Change it and send it again.
