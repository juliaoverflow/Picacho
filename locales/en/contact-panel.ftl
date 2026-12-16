# src/display/contact_panel.rs: the reader's contact panel.

contact-panel-contact = Contact

contact-panel-show = @Show contact panel

contact-panel-hide = @Hide contact panel

contact-panel-nobody = No one else is on this message.

contact-panel-email = Email

contact-panel-edit-contact = Edit Contact

contact-panel-add-contact = Add to Contacts

contact-panel-recent-mail = Recent mail

contact-panel-no-other-mail = No other mail with them

contact-panel-no-subject = (no subject)

contact-panel-shared-attachments = Shared attachments

contact-panel-no-attachments = No attachments shared lately

contact-panel-browse-attachments = Browse all their attachments

contact-panel-upcoming-events = Upcoming events

contact-panel-no-events = No upcoming events with them

contact-panel-signature-found = Found in their signature

contact-panel-signature-newer = Newer in their signature

contact-panel-signature-add = Add Contact

contact-panel-signature-update = Update Contact

contact-panel-signature-review = Review

contact-panel-signature-dismiss = @Dismiss

contact-panel-signature-added = Added { $name } to Contacts.

contact-panel-signature-updated = Updated { $name } in Contacts.

contact-panel-signature-banner = In their signature: { $details }

contact-panel-signature-banner-newer = Newer in their signature: { $details }

# Their local time, from their contact's time zone. $time: a time of day
contact-panel-their-time = { $time } where they are

# How many keys or certificates their contact holds
contact-panel-keys = { $count ->
        [one] Has a key for encrypting
       *[other] Has { $count } keys for encrypting
    }
