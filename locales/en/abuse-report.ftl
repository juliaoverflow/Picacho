# src/display/abuse_report.rs: Report Abuse, which mails a report about a
# message to someone who can act on it.

abuse-report-title = Report Abuse

# In a message's menu
abuse-report-menu = Report Abuse…
abuse-report-send = Send Report

abuse-report-checking = Checking who sent this message…

# $domain: whom the report goes to, such as example.com
abuse-report-explained = This sends mail to { $domain }, a third party. Nothing goes out until you choose Send Report.

# Above the addresses to choose from, each with one of the lines after it
abuse-report-to = Report to
abuse-report-why-provider = Your mail provider
abuse-report-why-signed = Signed the message (DKIM)
abuse-report-why-mailed = Its servers sent the message (SPF)

abuse-report-why-feedback = The sender takes complaints here

abuse-report-may-be-sender = If { $domain } belongs to the sender, the report tells them your address works.

abuse-report-tells-sender = The sender learns that you complained and that your address works.

# Above the choice of the whole message or its headers alone
abuse-report-what = Send

# Offered only for the sender's own complaint address: the Message-ID, and the sender's own reference where it has one
abuse-report-identifiers = Message identifiers only

abuse-report-identifiers-caption = Enough for the sender to find the message.
abuse-report-whole = Whole message
abuse-report-whole-caption = With its text and attachments. This helps the most.
abuse-report-headers = Headers only
abuse-report-headers-caption = Without the text. The subject and addresses are still included.

abuse-report-only-headers = This message has lines too long to attach, so only its headers can be sent.

# Above a list of what else the report says
abuse-report-also = Also in the report
abuse-report-your-address = Your address
abuse-report-server = Sending server
abuse-report-envelope-sender = Envelope sender
abuse-report-arrived = Received
abuse-report-checks = Sender checks

abuse-report-again = You already reported this message.

abuse-report-spam-tells = To tell your mail provider, move the message to Spam.

abuse-report-nobody = Picacho couldn't confirm who sent this message, so there is nobody to report it to.

abuse-report-message-doesnt-fit = This message can't be attached to a report.

abuse-report-sent = Report sent to { $to }
abuse-report-failed = Couldn't send the report: { $error }
