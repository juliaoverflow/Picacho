# src/display/redirect.rs: Redirect (sending a message on as it is).

redirect-title = Redirect Message

# In a message's menu and the Message menu
redirect-menu = Redirect…

redirect-send = Redirect

redirect-to-placeholder = To: addresses, separated by commas

redirect-explained = The message goes on as it is: from { $sender }, with its subject, text and attachments unchanged. Its new recipients can see you redirected it, and replies go to { $sender }.

redirect-service-cant = { $service } can't redirect messages as they are, so this one is sent as an attachment of a new message from you.

redirect-stays-encrypted = This message is encrypted to you: redirected as it is, its new recipients won't be able to read it.

redirect-account-gone = This message's account is no longer in Picacho.

redirect-redirecting = { $count ->
        [1] Redirecting to { $to }
       *[other] Redirecting to { $count } addresses: { $to }
    }

redirect-sent = { $count ->
        [1] Redirected to { $to }
       *[other] Redirected to { $count } addresses: { $to }
    }

redirect-sent-as-attachment = { $count ->
        [1] Sent to { $to } as an attachment
       *[other] Sent to { $count } addresses as an attachment: { $to }
    }

redirect-canceled = Redirect canceled

redirect-failed = Couldn't redirect: { $error }

redirect-sent-encrypted = { $count ->
        [1] Sent to { $to } attached to an encrypted message, as a recipient rule requires
       *[other] Sent to { $count } addresses attached to an encrypted message, as a recipient rule requires: { $to }
    }
