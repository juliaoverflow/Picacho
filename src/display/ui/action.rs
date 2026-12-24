use super::*;

#[derive(Clone)]
pub(super) enum Action {
    /// Asks first (`Modal::Confirm`), then runs its action.
    Ask(Confirm),
    /// The open `Modal::Confirm` was confirmed: runs its action.
    Confirmed,
    /// Proton sign-in: a security key or passkey, this way.
    ProtonKey(KeyMethod),
    /// Tuta sign-in: wait for it to be approved on another device.
    TutaApprove,
    /// Proton sign-in: Direct (its API) or Bridge.
    ProtonMode(Service),
    /// Proton sign-in: back to the password.
    ProtonBack,
    Compose,
    /// A new message to these addresses.
    ComposeTo(String),
    Reply(bool),
    Forward,
    /// Asks where to redirect this message (sent on as it is).
    Redirect(String),
    /// Redirects as the Redirect dialog says.
    SendRedirect,
    /// The Report Abuse dialog's.
    AbuseReport(report_cards::abuse_report::AbuseAction),
    /// Takes the Redirect dialog's suggested address at this index.
    RedirectSuggestion(usize),
    Refresh,
    OpenMailbox(String, Mailbox),
    Select(String),
    /// Opens a message in a window of its own.
    OpenWindow(String),
    Star(String),
    Read(String),
    Move(Folder),
    Apply(Vec<String>, Change),
    ApplySelection(Change),
    ReplyTo(String, u8),
    DeleteDraft(String),
    MarkAllRead(String, Mailbox),
    /// Saves every message of a mailbox to one mbox file: (account, mailbox).
    ExportMailbox(String, Mailbox),
    /// Adds mbox or .eml files to a mailbox on its server: (account, mailbox).
    ImportMail(String, Mailbox),
    /// Contacts settings: sign in to the CardDAV server in the form.
    ConnectContacts,
    /// Contacts settings: sign in to the CardDAV server in the form in the
    /// browser (OAuth), instead of with a password.
    ConnectContactsInBrowser,
    /// Reads the address book from its server again.
    SyncContacts,
    DisconnectContacts,
    ImportContacts,
    ExportContacts,
    /// Writes every contact to a CSV file, or an LDIF file, or a vCard 2.1
    /// file for devices that read nothing newer.
    ExportContactsCsv,
    ExportContactsLdif,
    ExportContactsVcard21,
    ClearImportedContacts,
    /// Looks through the address books for people kept twice.
    FindDuplicateContacts,
    /// Merges these contacts (UIDs) into one; every set found.
    MergeContacts(Vec<String>),
    MergeAllDuplicates,
    /// Puts the duplicates found away.
    CloseDuplicates,
    NewContact,
    /// Opens the contact with this UID for editing.
    EditContact(String),
    SaveContact,
    CancelContactEdit,
    RemoveContact(String),
    /// Encryption settings: import OpenPGP key files.
    ImportKeys,
    /// Makes a new OpenPGP key for the current account's address.
    CreateKey,
    /// Chooses how long new and renewed OpenPGP keys last.
    SetKeyExpiry(encryption::KeyExpiry),
    /// Chooses the OpenPGP version of new keys: v4 unless v6 is chosen.
    SetKeyVersion(crate::manage::openpgp::KeyVersion),
    /// Renews your OpenPGP key with this fingerprint for the chosen time.
    RenewKey(String),
    /// Takes in the key an Autocrypt Setup Message carries, with the code typed.
    ImportSetupMessage(String),
    /// Forgets the OpenPGP key with this fingerprint.
    RemoveKey(String),
    /// Marks a found OpenPGP key as compared with its owner.
    VerifyKey(String),
    /// Turns Autocrypt's prefer-encrypt=mutual on or off for this address of yours.
    ToggleAutocryptMutual(String),
    /// Forgets what Autocrypt learned of these people's addresses: their
    /// peer state, and keys only Autocrypt gave (Autocrypt 1.1 §2.3).
    /// Empty: the address in Settings → Encryption's reset field.
    ResetAutocrypt(Vec<String>),
    /// Opens (or closes) the fingerprint check for this key.
    CheckKey(String),
    /// Compares the fingerprint in the field with this key's.
    MatchFingerprint(String),
    ExportPublicKeys,
    /// Saves a revocation certificate for your OpenPGP key with this fingerprint.
    SaveRevocationCertificate(String),
    /// Settings → General → Reduce motion.
    SetMotion(motion::Motion),
    /// Settings → General → Contrast in emails (prefers-contrast).
    SetContrast(motion::Contrast),
    /// Looks up the OpenPGP key for the address in the field.
    FindKey,
    ImportCertificates,
    /// Imports the certificates this certs-only S/MIME message carries.
    ImportCarriedCertificates(String),
    /// Adds certificate revocation lists (CRL files) for S/MIME.
    AddCrls,
    /// Removes the added revocation list with this id.
    RemoveCrl(String),
    /// Forgets the S/MIME certificate with this fingerprint.
    RemoveCertificate(String),
    /// Answers the invitation in this message.
    AnswerInvitation(String, crate::sync::ical::PartStat),
    /// A vote on one choice of the poll in this message: (message, its
    /// POLL-ITEM-ID, the vote).
    PollChoice(String, u32, crate::sync::ical::vpoll::Choice),
    /// Sends the votes chosen in the poll in this message.
    SendPollVotes(String),
    /// Whether your busy times go with the votes in this message's poll.
    PollShareBusy(String, bool),
    /// Takes the cancelled event in this message out of the calendar.
    RemoveCancelled(String),
    /// Adds the event in this message to the calendar.
    AddEventFromMail(String),
    /// Answers the task assigned in this message.
    AnswerTask(String, crate::sync::ical::PartStat),
    /// Adds the task in this message to the task list.
    AddTaskFromMail(String),
    /// Notes an assignee's answer in this message on the task you organize.
    ApplyTaskReply(String),
    /// Takes the cancelled task in this message out of the task list.
    RemoveCancelledTask(String),
    /// Adds the note (journal entry) in this message to the notes.
    AddNoteFromMail(String),
    /// Takes the withdrawn note in this message out of the notes.
    RemoveCancelledNote(String),
    /// Sends your free/busy to who asked for it in this message.
    SendFreeBusy(String),
    /// Opens the form for proposing another time for this invitation.
    ProposeTime(String),
    CancelProposal,
    /// Sends the time proposed in the form for this invitation.
    SendProposal(String),
    /// Notes a guest's answer in this message on the calendar's event.
    ApplyReply(String),
    /// Moves the event to the time a guest proposed in this message.
    AcceptCounter(String),
    /// Tells the guest who proposed a time in this message it stays.
    DeclineCounter(String),
    /// Puts this updated invitation's version in the calendar.
    TakeInvitationUpdate(String),
    /// Sends a guest who asked (REFRESH) the event as it is now.
    AnswerRefresh(String),
    /// Adds the occurrences an organizer added (ADD) to the event.
    TakeAddedOccurrences(String),
    /// Calendar settings: sign in to the CalDAV server in the form.
    ConnectCalendar,
    /// Calendar settings: sign in to the CalDAV server in the form in the
    /// browser (OAuth), instead of with a password.
    ConnectCalendarInBrowser,
    SyncCalendar,
    DisconnectCalendar,
    /// Clears what the JMAP calendar server said about shared calendars.
    DismissCalendarNotices,
    /// Clears what couldn't be done of the changes made offline, of these
    /// queues (an account's id, a calendar or contacts source's queue).
    DismissOfflineProblems(Vec<String>),
    /// The calendar new events go to.
    DefaultCalendar(String),
    NewEvent,
    /// Opens an event for editing: (UID, which repeat of a repeating one).
    EditEvent(String, Option<i64>),
    /// Opens an event's video meeting (`Event::meeting`'s link).
    JoinMeeting(String),
    /// Edits only this repeat (false) or every repeat (true).
    EventScope(bool),
    EventRepeat(calendar::Repeat),
    SaveEvent,
    CancelEventEdit,
    DeleteEvent(String),
    /// The event editor's reminder (seconds before; none).
    EventAlarm(Option<i64>),
    /// The event editor's Show As: busy (TRANSP:OPAQUE) or free.
    EventBusy(bool),
    /// The event editor: a Proton Meet link for the event, or none.
    EventProtonMeet(bool),
    /// The event editor's travel time (seconds before it; none).
    EventTravel(Option<i64>),
    /// The event editor's "More details": shown or hidden.
    EventMore,
    /// Reads the event's formatted description given by address, asked.
    LoadFormattedNotes,
    /// Calendar settings: use this JMAP account's calendars (its id).
    ConnectJmapCalendar(String),
    /// Calendar settings: subscribes to the calendar feed in the form, read
    /// again as often as chosen (`NewFeedInterval`, minutes).
    SubscribeCalendarFeed,
    NewFeedInterval(u32),
    /// How often a subscribed feed (its source id) is read again (minutes).
    FeedInterval(String, u32),
    /// Whether a Pinal or Proton calendar source (its id) keeps notes in its
    /// account (sealed calendars, Proton Drive).
    AccountNotes(String, bool),
    /// Publish when a zero-access Pinal calendar source (its id) makes its
    /// account busy, or stop.
    PinalBusy(String, bool),
    /// Whether a Proton calendar source (its id) keeps tasks in the
    /// account's Proton Drive.
    ProtonTasks(String, bool),
    /// Reads one calendar source (its id) again, or disconnects it.
    SyncCalendarSource(String),
    RemoveCalendarSource(String),
    /// Makes a calendar named as in the form on the server.
    CreateCalendar,
    /// Renames a calendar (its href) as in the form, or deletes it.
    RenameCalendar(String),
    /// Moves a calendar up (true) or down among its source's.
    MoveCalendar(String, bool),
    DeleteCalendar(String),
    /// Adds an iCalendar file's events to a calendar (its href; `None`
    /// for where new events go).
    ImportCalendarFile(Option<String>),
    /// Writes a calendar's events (its href; every calendar's for `None`)
    /// to an iCalendar file.
    ExportCalendarFile(Option<String>),
    /// Attaches a file to an event (its UID) where the calendar keeps
    /// attachments itself (RFC 8607).
    AttachToEvent(String),
    /// Takes a file the calendar server keeps off an event: (UID,
    /// MANAGED-ID), RFC 8607 §3.6.
    RemoveEventAttachment(String, String),
    /// Puts another file in place of one the calendar server keeps on an
    /// event: (UID, MANAGED-ID), RFC 8607 §3.5.
    ReplaceEventAttachment(String, String),
    /// Adds the task in the form; marks a task (its UID) done.
    AddTask,
    CompleteTask(String),
    /// Opens a task (its UID) in the task editor; saves or cancels the
    /// editor; deletes a task (its UID) from the server.
    EditTask(String),
    SaveTask,
    CancelTaskEdit,
    DeleteTask(String),
    /// Calendar settings: the server sends invitations for events you
    /// organize (on), or Picacho emails them (off).
    ServerScheduling(bool),
    /// Looks up when the event's guests are busy around its time.
    CheckFreeBusy,
    /// The event editor's Find a Time grid (`find_time.rs`).
    FindTime(find_time::FindTimeAction),
    /// Meeting polls and booking links (`meetings.rs`).
    Meetings(meetings::MeetingsAction),
    /// A Proton calendar's public links (`public_links.rs`).
    PublicLinks(public_links::PublicLinksAction),
    /// Sends the edited event's invitations again (its uid), for guests
    /// the server couldn't reach (RFC 6638 SCHEDULE-STATUS).
    ResendInvitations(String),
    /// Messages a JMAP server holds to send later: lists them (account
    /// id), or takes one back: (account id, submission id).
    ListHeld(String),
    CancelHeld(String, String),
    /// A JMAP account's identities on its server: loads them (account),
    /// names one as in the field, removes one, or adds the address typed.
    LoadServerIdentities(String),
    RenameServerIdentity(String, String),
    RemoveServerIdentity(String, String),
    AddServerIdentity(String),
    /// Opens one (account, identity) in the editor of its Reply-To, Bcc
    /// and signatures; saves what the editor holds; closes it.
    EditServerIdentity(String, String),
    SaveServerIdentity,
    CloseServerIdentity,
    /// A JMAP calendar source's (its id) addresses for invitations: adds
    /// the one in the field, names one (its id) as in the field, removes
    /// one, makes one the default.
    AddParticipantIdentity(String),
    RenameParticipantIdentity(String, String),
    RemoveParticipantIdentity(String, String),
    DefaultParticipantIdentity(String, String),
    /// Contacts settings: use this JMAP account's contacts (its id).
    ConnectJmapContacts(String),
    /// Reads one contacts source (its id) again, or disconnects it.
    SyncContactsSource(String),
    RemoveContactsSource(String),
    /// How many of a directory's people (contacts source id) are kept
    /// for offline use; 0 to only search it.
    LdapOffline(String, u32),
    /// Whether a directory (contacts source id) is asked for people as
    /// recipients are typed.
    LdapLive(String, bool),
    /// Changing the password a directory is signed in to with.
    LdapPassword(contacts::ldap_password::LdapPasswordAction),
    /// Contacts settings: sign in to a directory with Kerberos.
    ToggleContactsKerberos,
    /// Makes an address book named as in the form on the server.
    CreateAddressBook,
    /// Lists the server's address books; renames one (its href) as in the
    /// form, deletes one, or makes it where new contacts go.
    /// Accepts (`true`) or declines an invitation to a Tuta contact list.
    TutaListInvitation(String, bool),
    ListAddressBooks,
    /// Asks the contacts server for those matching the filter (RFC 6352
    /// addressbook-query), for books it doesn't list whole.
    SearchServerContacts,
    RenameAddressBook(String),
    DeleteAddressBook(String),
    /// What some servers add (folder and message notes, the filter on
    /// Junk, saved searches on the server, relayed mail, TLS reports).
    ServerExtras(server_extras::ExtraAction),
    /// Proton's features, and Tuta's shared mailboxes.
    Proton(proton_settings::ProtonAction),
    /// A Proton account's security (`proton_security`).
    ProtonSecurity(proton_security::SecurityAction),
    /// A Proton account's Proton Drive (`proton_drive`).
    ProtonDrive(proton_drive::DriveAction),
    /// A Proton account's Proton Pass (`proton_pass`).
    ProtonPass(proton_pass::PassAction),
    /// Tuta's calendar settings (`tuta_calendars`).
    TutaCalendar(tuta_calendars::TutaCalendarAction),
    /// CalDAV and CardDAV invitations and delegates (`dav_calendars`).
    DavCalendar(dav_calendars::DavCalendarAction),
    /// A Tuta account's addresses, signatures and domains (`tuta_settings`).
    Tuta(tuta_settings::TutaAction),
    /// A Tuta account's security (`tuta_security`).
    TutaSecurity(tuta_security::TutaSecurityAction),
    /// A Tuta account's email templates and knowledge base (`tuta_templates`).
    TutaTemplates(tuta_templates::TutaTemplatesAction),
    /// Team inboxes (`team`).
    Team(team::TeamAction),
    /// Opens (or closes) who a calendar or address book is shared with:
    /// (kind, href, name); closes it.
    OpenSharing(sharing::ShareKind, String, String),
    CloseSharing,
    /// Finds people on the server as typed in the sharing search.
    FindSharePeople,
    /// The access those shared with next are given.
    ShareAccess(crate::sync::dav::Access),
    /// Shares the open calendar or address book with a principal (its
    /// href) with this access; none stops sharing it with them.
    ShareWith(String, Option<crate::sync::dav::Access>),
    /// Working hours: turns a day (0 Monday) on or off; saves them as in
    /// the form, removes them, or reads them from the server again.
    WorkingDay(usize),
    SaveWorkingHours,
    ClearWorkingHours,
    RefreshWorkingHours,
    RefreshAccount(String),
    ToggleAccount(String),
    ToggleSubfolders(String),
    /// Opens or closes a sidebar folder.
    ToggleGroup(String),
    /// Offers a new account, folder or separator.
    AddMenu,
    NewFolder(Option<String>),
    NewSeparator(Option<String>),
    RenameFolder(String),
    DeleteFolder(String),
    /// Asks to delete an account's folder on its server: (account, folder).
    DeleteRemoteFolder(String, String),
    /// Deletes it, as confirmed in the dialog.
    ConfirmDeleteFolder(String, String),
    /// Asks for a new folder's name on an account's server: (account, parent).
    NewRemoteFolder(String, Option<String>),
    /// Asks for a new name for an account's folder: (account, folder).
    RenameRemoteFolder(String, String),
    RemoveSeparator(String),
    ConfirmRemove(String),
    ToggleSidebar,
    ToggleReader,
    ChooseAvatar(String),
    RemoveAvatar(String),
    /// The account picture menu: provider, presets, upload, remove.
    AvatarMenu(String),
    ProviderAvatar(String),
    AvatarPresets(String),
    SetPresetAvatar(String, &'static str),
    StartSelecting(String),
    ToggleSelected(String),
    SelectAll,
    StopSelecting,
    /// Shows the list's checkboxes, or leaves selection mode.
    ToggleSelectMode,
    /// Selects every listed message from the same sender as this one.
    SelectFromSender(String),
    OpenSearch,
    /// Opens the search with this query, as `from:ana@example.com`.
    SearchFor(String),
    /// Searches the account's All Mail on its server for this message's
    /// whole conversation (`thread:…`).
    SearchConversation(String),
    CloseSearch,
    /// Shows only this filter's mail (`All`: every filter off), as the
    /// View menu's Unread, Starred and Has Attachments do.
    SetFilter(Filter),
    /// The Quick Filter bar (`quick_filter.rs`).
    QuickFilter(quick_filter::QuickAction),
    /// Orders the message list (and keeps the choice).
    SortList(list_sort::ListSort),
    /// The menu of what the list can be sorted by.
    SortMenu,
    FilterMenu,
    Download,
    Connect,
    Settings,
    AccountSettings(String),
    /// Edits an account's nickname: in the sidebar (true) or on its Settings page.
    EditNickname(String, bool),
    RetryAccount(String),
    /// Hides a warning (not a sign-in problem) of an account's.
    DismissIssue(String, IssueSource),
    Reconnect(String),
    SubmitReconnect(String),
    SettingsPage(Page),
    SetAppearance(Appearance),
    /// Signs in to the JMAP server in the form in the browser (OAuth).
    JmapBrowser,
    /// Signs in with a code entered on another device (RFC 8628): a new
    /// account, or one signing in again.
    ConnectOnDevice,
    ReconnectOnDevice(String),
    /// Chooses a key file for the sign-in (RFC 7523), or drops it.
    ChooseSigningKey,
    ClearSigningKey,
    SetAccent(Accent),
    /// Settings' theme controls and the theme editor.
    CustomTheme(theme_editor::ThemeAction),
    /// Settings → Appearance → Toolbars.
    Toolbar(toolbar::ToolbarAction),
    SetSync(String, SyncSettings),
    SetReadingDefaults(ReadingOptions),
    /// Lets mail from a sender (an address, or `@domain`) load remote
    /// content without asking.
    AllowRemoteFrom(String),
    /// Stops that again.
    DisallowRemoteFrom(String),
    /// Adds the sender typed in Settings → Reading.
    AddRemoteSender,
    /// Never loads content from this site in mail (a host, or a host and
    /// a path), remote content allowed or not.
    BlockTrackers(String),
    /// Loads it again.
    UnblockTrackers(String),
    /// Adds the site typed in Settings → Reading.
    AddBlockedTrackers,
    /// The open message's choices of whose remote content loads.
    RemoteSendersMenu,
    /// Reads the open message's text in this encoding (an encoding_rs
    /// label), or (`None`) as its parts are labelled.
    SetCharset(Option<String>),
    /// The text encodings the open message can be read in.
    CharsetMenu,
    /// Reads the open multilingual message (RFC 8255) in this of its
    /// languages (a place in `Mail::languages`), or (`None`) in yours.
    SetMessageLanguage(Option<usize>),
    /// The languages the open multilingual message can be read in.
    LanguageMenu,
    /// Signs an account in with a TLS client certificate: a PKCS#12 file
    /// chosen next, opened with the password typed beside the button.
    ChooseClientCertificate(String),
    /// Stops presenting the account's client certificate.
    RemoveClientCertificate(String),
    /// Presents a TLS client certificate of its own to a calendar or
    /// contacts source's server (by its id): a PKCS#12 file chosen next,
    /// opened with the password typed in the group.
    ChooseSourceCertificate(crate::manage::backend::pim_sources::Pim, String),
    /// Stops presenting a calendar or contacts source's own certificate.
    RemoveSourceCertificate(crate::manage::backend::pim_sources::Pim, String),
    /// Removes tracking from links in mail, or stops.
    SetCleanLinks(bool),
    /// Says the system's proxy refuses requests to the local network itself,
    /// so remote content and other requests strangers chose may go
    /// through it (`public_net::PROXY_PREFERENCE`), or takes that back.
    SetProxyBlocksLocalNetwork(bool),
    /// Keep running in the background once the windows close.
    SetBackground(bool),
    /// Instant notifications through the push relay (iOS, `apns_push`;
    /// Windows and macOS, `relay_push`) or the desktop's UnifiedPush
    /// distributor (Linux, `unified_push`).
    #[cfg(any(
        target_os = "ios",
        target_os = "linux",
        target_os = "freebsd",
        target_os = "windows",
        target_os = "macos"
    ))]
    SetInstantNotifications(bool),
    /// Shows the interface in this language (a code; empty: the system's).
    SetLanguage(String),
    /// Writes mail in this language (a code; empty: the interface's).
    SetOutgoingLanguage(String),
    /// Lays the interface out in this direction ("ltr", "rtl"; empty: the
    /// language's).
    SetLayoutDirection(String),
    /// Show the tray icon while a window is open too.
    SetTrayIcon(bool),
    /// Show the unread count on the app icon (`badge`).
    SetAppBadge(bool),
    /// Start in the background (no window) when the person signs in.
    SetStartInBackground(bool),
    /// Turns Translation on, or off (deleting Picacho's own models).
    SetTranslation(bool),
    /// Puts Picacho's own translation models first, or last.
    #[cfg_attr(not(feature = "envoy"), allow(dead_code))]
    SetTranslationOwnModels(bool),
    /// Translates this message.
    Translate(String),
    /// Shows this message's original (true) or its translation (false).
    ShowTranslationOriginal(String, bool),
    /// Always translates this language (or no longer).
    TranslateAlways(String, bool),
    /// Never offers to translate this language (or again).
    TranslateNever(String, bool),
    /// Lets mail go to this translation service (an id), translating this
    /// message with it.
    AllowTranslationService(String, String),
    /// Stops sending mail to this translation service (an id).
    RevokeTranslationService(String),
    /// Downloads Picacho's own models this message's language needs.
    DownloadTranslationModels(String),
    /// Opens one of Settings → Translation's language menus.
    TranslationMenu(translate::TranslationMenu),
    /// Translates into this language from now on ("" for the system's).
    SetTranslationTarget(String),
    /// Downloads Picacho's own models for translating this language.
    #[cfg_attr(not(feature = "envoy"), allow(dead_code))]
    DownloadTranslationLanguage(String),
    /// Deletes Picacho's own models for translating this language.
    #[cfg_attr(not(feature = "envoy"), allow(dead_code))]
    DeleteTranslationLanguage(String),
    /// Turns Local AI on, or off (deleting its models).
    SetLocalAi(bool),
    /// Hides sign-in codes (downloading the model), or stops (deleting it).
    SetHideCodes(bool),
    /// Reads dates and times typed where Picacho asks when (downloading the
    /// model), or stops (deleting it).
    SetUnderstandDates(bool),
    /// Confirms tracking numbers found in mail with the model (installing
    /// it), or stops (deleting it).
    SetFindParcels(bool),
    /// Suggests replies under received mail with the model (installing
    /// it), or stops (deleting it).
    SetSuggestReplies(bool),
    /// Turns Settings → Local AI → Sort the inbox on or off.
    SetSortAi(bool),
    /// Searches mail by meaning too (downloading the search model), or
    /// stops (deleting it and every message's vector).
    SetSemanticSearch(bool),
    /// Reads pictures and scanned PDFs among attachments with Tesseract for
    /// the search index (Settings → Local AI → Text in pictures), or stops.
    SetAttachmentOcr(bool),
    /// Forgets what the inbox category model learned from mail moved.
    ForgetSortLearning,
    /// Answers the open message with this suggested reply.
    SmartReply(String),
    /// The menu of a suggested reply (right-click).
    SmartReplyMenu(String),
    /// Stops suggesting this reply.
    DismissSmartReply(String),
    /// Forgets which suggested replies were chosen and turned away.
    ForgetReplyHistory,
    /// Shows a message's hidden sign-in codes, or hides them again.
    ShowCodes(String, bool),
    /// Copies a message's sign-in code without showing it.
    CopyCode(String),
    /// Asks before deleting a Local AI model; deletes it once confirmed.
    AskDeleteModel(String),
    DeleteModel(String),
    CloseModelSheet,
    ToggleHtml,
    ToggleRemote,
    /// Shows the open email's body in light or dark colors.
    ToggleEmailTheme,
    /// Opens the collapsed reader at a fraction of the message's height.
    Reveal(f32),
    /// Shows the HTML part (true) or the plain text part (false).
    ShowHtml(bool),
    ToggleDetails,
    /// Checks the open message's sender (SPF, DKIM, DMARC) in DNS.
    CheckSender,
    /// Shows or hides the quoted history of the open reply.
    ToggleQuotes,
    /// Lists every message of a long conversation.
    ExpandThread,
    /// Shows conversations as a tree of replies (true) or oldest first.
    SetThreadTree(bool),
    /// Shows the whole of the open message's patch, past its first lines.
    ExpandPatch,
    /// Opens a conversation's row in the grouped list as a tree of its
    /// messages, or closes it again (by message index).
    ToggleListThread(usize),
    /// Answers the open message quoting just this hunk of its patch (by
    /// index), to comment under it; a reply already open gets the quote.
    QuoteHunk(usize),
    /// Copies a hunk of the open message's patch (by index).
    CopyHunk(usize),
    ShowOriginal,
    /// Emails one zoom step larger (1), smaller (-1), or at their own size
    /// (0), from the email's menu: the zoom a phone, without ⌘+ and ⌘−,
    /// reaches (WCAG 1.4.4).
    TextZoom(i32),
    /// Lists the subscriptions detected in an account, or in every account
    /// (All Accounts' id).
    OpenSubscriptions(String),
    /// Shows an account's Summary (or All Accounts'): the parcels its mail
    /// tells of.
    OpenSummary(String),
    /// Shows or hides a Summary parcel's history, by its key.
    ToggleParcel(String),
    /// Shows every Summary parcel on a page of its own (true), or goes back
    /// to the Summary's widgets (false).
    SummaryPackages(bool),
    /// Shows a Summary parcel on the Packages page with its history open,
    /// by its key.
    OpenParcel(String),
    /// Offers the statuses to set on a Summary parcel by hand, by its key.
    ParcelMenu(String),
    /// Sets a Summary parcel's status by hand, by its key; None gives it
    /// back what its emails say.
    SetParcelStatus(String, Option<crate::manage::parcels::Status>),
    /// Hides a Summary parcel (true) or shows it again, by its key.
    HideParcel(String, bool),
    /// Lists hidden parcels on the Packages page too (true), or not.
    ShowHiddenParcels(bool),
    /// Shows every Summary receipt on a page of its own (true), or goes
    /// back to the Summary's widgets (false).
    SummaryReceipts(bool),
    /// Shows the Summary's daily digest on a page of its own, with when it
    /// is written (true), or goes back to the Summary's widgets (false).
    SummaryDigest(bool),
    /// Offers what can be done with a Summary receipt, by its key.
    ReceiptMenu(String),
    /// Hides a Summary receipt (true) or shows it again, by its key.
    HideReceipt(String, bool),
    /// Shows or hides what a Summary receipt lists (its items, taxes,
    /// discounts…), by its key.
    ToggleReceipt(String),
    /// Lists hidden receipts on the Receipts page too (true), or not.
    ShowHiddenReceipts(bool),
    /// Opens the Receipts page's search field (true), or closes it and
    /// lists every receipt again.
    SearchReceipts(bool),
    /// Opens the Packages page's search field (true), or closes it and
    /// lists every package again.
    SearchParcels(bool),
    /// Shows every Summary trip on a page of its own (true), or goes back
    /// to the Summary's widgets (false).
    SummaryTrips(bool),
    /// Offers what can be done with a Summary trip, by its key.
    TripMenu(String),
    /// Offers what can be done with one booking of a Summary trip: the
    /// trip's key, the booking's.
    SegmentMenu(String, String),
    /// Hides a Summary trip (true) or shows it again, by its key.
    HideTrip(String, bool),
    /// Lists hidden trips on the Trips page too (true), or not.
    ShowHiddenTrips(bool),
    /// Lists more past trips on the Trips page (true), or the latest few.
    ShowPastTrips(bool),
    /// Puts a Summary trip's bookings in the calendar (or saves them as a
    /// calendar file without one): the trip's key, and one booking's key
    /// for that booking alone.
    AddTripToCalendar(String, Option<String>),
    /// Edits a Summary parcel's name or sender in place, by its key.
    EditParcel(String, ParcelField),
    /// Stops downloading shipping mail for the Summary.
    StopSummaryDownloads,
    /// Opens a message from the Summary in its mailbox: (account, mailbox,
    /// message id).
    OpenSummaryMail(String, Mailbox, String),
    /// Asks a subscription's sender to stop, from the list or an email.
    Unsubscribe(MailSubscription),
    /// Lists a subscription's mail in place of the subscriptions.
    OpenSubscription(MailSubscription),
    /// Back from a subscription's mail (or the Reading stream) to the
    /// subscriptions.
    CloseSubscription,
    /// Lists the newsletters in the Inbox as one stream to read.
    OpenReadingStream,
    /// Leaves the newsletters Reading lists out of the Inbox, or not.
    ToggleReadingHidesInbox,
    /// Shows subscribed (false) or unsubscribed (true) senders.
    SubscriptionsTab(bool),
    /// Marks or moves all of a subscription's mail.
    ChangeSubscription(Box<MailSubscription>, Change),
    /// Lists the account's server folders to move mail into.
    MoveMenu(MoveTarget),
    /// Lists the account's server folders to copy mail into.
    CopyMenu(MoveTarget),
    /// Puts a copy of the target's messages in the account's server
    /// folder, by name; the messages stay where they are.
    CopyToFolder(MoveTarget, String),
    /// Turns asking for read receipts on or off for an account.
    ToggleReadReceipts(String),
    /// Turns asking for delivery receipts on or off for an account.
    ToggleDeliveryReceipts(String),
    /// Turns requiring encryption all the way (REQUIRETLS) on or off.
    ToggleRequireTls(String),
    /// An account's delivery time limit (`Account::deliver_within_hours`).
    SetDeliverWithin(String, u32),
    /// Whether a late message is delivered with a note (DELIVERBY N mode)
    /// rather than returned: (account, on).
    SetDeliverLateNotify(String, bool),
    /// Turns DELIVERBY's trace on or off for an account.
    ToggleDeliverByTrace(String),
    /// Turns one of an account's delivery report options on or off.
    SetDsn(String, DsnChange),
    /// Signs this account (its id) in with Kerberos, or with its password again.
    ToggleKerberos(String),
    /// The account being set up signs in with Kerberos instead of a password.
    ToggleSetupKerberos,
    /// Allows or stops Basic sign-in (the password itself) for this
    /// Exchange account (its id).
    ToggleEwsBasic(String),
    /// The Exchange account being set up may sign in with Basic.
    ToggleSetupBasic,
    /// The Gmail or Outlook account being added uses its provider's API.
    ToggleSetupApi,
    /// Switches this Gmail or Outlook account (its id) between IMAP and its
    /// provider's API, signing in again in the browser.
    ToggleApi(String),
    /// Moves this IMAP account (its id) to the JMAP server its IMAP server
    /// names for the same mailbox (GETJMAPACCESS).
    SwitchToJmap(String),
    /// Reads this zero-access Pinal account (Open mode) over IMAP with the
    /// app password typed on its page.
    UsePinalAppPassword(String),
    /// Keep a zero-access Pinal account's calendar and address book names
    /// sealed, or not (its id).
    PinalSealNames(String, bool),
    /// The account being set up signs in with its organization's sign-in.
    ToggleSetupSso,
    /// Turns handing scheduled messages to the server on or off.
    ToggleServerSendLater(String),
    /// Turns a Tuta account's use of its contacts' passwords for outside
    /// recipients on or off.
    ToggleTutaContactPasswords(String),
    /// Starts adding a sending address to an account.
    AddIdentity(String),
    /// Edits one of an account's sending addresses: (account, identity).
    EditIdentity(String, String),
    /// Removes one of an account's sending addresses: (account, identity).
    RemoveIdentity(String, String),
    /// Switches the address being edited between the mailbox's outgoing
    /// server and one of its own.
    ToggleIdentityServer,
    /// Chooses whose mailbox the address being edited is: yours, or a
    /// shared or another's sent as or on behalf of.
    SetIdentityDelegation(crate::manage::model::Delegation),
    /// Switches whether the shared mailbox being edited keeps the copy of
    /// what is sent as it in its own Sent Items.
    ToggleIdentityCopy,
    /// Lists the shared mailboxes an Exchange account may open (account).
    FindSharedMailboxes(String),
    /// Starts adding one of those as a sending address: (account, address,
    /// name).
    AddSharedMailbox(String, String, String),
    /// Looks up the JMAP accounts shared with this account's sign-in.
    FindShared(String),
    /// Adds a JMAP account shared with this one's sign-in: (account, id at
    /// the server, name).
    AddShared(String, String, String),
    /// Switches the address being edited's own outgoing server between TLS
    /// from the start and STARTTLS.
    ToggleIdentityTls,
    /// Switches the outgoing server being set up between TLS from the
    /// start and STARTTLS.
    ToggleSmtpTls,
    ToggleIncomingStarttls,
    SaveIdentity,
    CancelIdentity,
    /// Asks before deleting messages for good.
    DeleteForever(Vec<String>),
    /// Asks before emptying an account's Trash or Spam.
    EmptyMailbox(String, Folder),
    /// Deletes, as confirmed in the dialog.
    ConfirmErase(Erase),
    /// The labels to add to or remove from messages.
    LabelMenu(MoveTarget),
    /// Asks for a new label's name.
    NewLabel(MoveTarget),
    /// Adds the label named in the dialog.
    SaveLabel,
    /// What can be done with all of a subscription's mail.
    SubscriptionMenu(MailSubscription),
    /// Opens the open message's headers, HTML or whole source.
    ShowSource(SourceView),
    CopyOriginal,
    SaveOriginal,
    CopyText(String),
    OpenUrl(String),
    /// A link (or image) address from an email: opened as `open_email_link`
    /// decides.
    OpenEmailLink(String),
    /// The answer to the warning before opening a link (phones).
    LinkChoice(links::LinkChoice),
    /// Warn before opening links from email (phones).
    SetLinkWarnings(bool),
    /// Stop trusting this site's links.
    UntrustSite(String),
    /// Point out senders who could pass for someone else.
    SetSenderWarnings(bool),
    /// Mail from this address isn't questioned again.
    TrustSender(String),
    /// Question mail from this address again.
    UntrustSender(String),
    About,
    ChooseService(Service),
    OpenLink(&'static str),
    Help,
    Close,
    Theme,
    Protocol(Provider),
    Start,
    Discover,
    SetupBack,
    RetrySignIn,
    /// Types the service's API token (Fastmail) or app password (Google)
    /// instead of signing in with the browser (true), or goes back (false).
    UseToken(bool),
    /// Sign In Again with the service's API token or app password instead
    /// of the browser (true), or with the browser again (false).
    ReconnectWithToken(bool),
    Manual,
    Finish,
    #[cfg(feature = "sample-data")]
    Sample,
    SubmitAccount,
    Remove(String),
    SaveAttachment(usize),
    /// Asks before deleting a message's attachments (its id; one of its
    /// attachments by index, or all of them), on its server too.
    DeleteAttachments(String, Option<usize>),
    /// Asks before detaching a message's attachments: each saved where
    /// chosen next, then deleted from it as `DeleteAttachments` does.
    DetachAttachments(String, Option<usize>),
    /// Confirmed: removes these attachments (none: all) from a message, as
    /// it was listed when they were chosen; with `true`, each is saved
    /// first where chosen next.
    RemoveAttachments(Box<Mail>, Vec<Attachment>, bool),
    /// Shows who an attached message is from, its subject and start.
    PreviewAttachment(usize),
    /// Keeps an attachment of the open message (its index) in the files
    /// its JMAP server keeps (FileNode).
    SaveAttachmentToServer(usize),
    /// Copies the open message into another JMAP account that shares its
    /// sign-in (its id), on the server.
    CopyToJmapAccount(String),
    /// Asks the JMAP server what became of the open (sent) message.
    CheckDelivery,
    /// Asks the servers that tracked the open message (MTQP, RFC 3887)
    /// what became of it: a sent message, or the one a delivery report
    /// names (its envelope id).
    TrackDelivery(Option<String>),
    UnlockMail,
    BackToList,
    LockMail(String),
    OpenDraft(String),
    /// Puts back a message whose sending was delayed for undo.
    UndoSend(u64),
    /// Boxed: the options are large, and every control's action is cloned.
    SetComposeOptions(Box<ComposeOptions>),
    /// Lists All Accounts when there are several accounts.
    SetAllMail(bool),
    /// The service picked in Forwarding settings' add form.
    ForwardingService(ForwardingService),
    /// The Proton account (signed in without Bridge) picked in the add
    /// form, whose own aliases to list.
    ForwardingProtonAccount(String),
    /// Connects Fastmail's Masked Email through a JMAP account added here
    /// (its id), with no token.
    ConnectFastmailAccount(String),
    /// Security keys: finding, adding, unlocking and removing them.
    SecurityKey(SecurityKeyAction),
    /// Settings → Privacy: checks each message's sender (DKIM, SPF, DMARC
    /// and its brand logo) as it opens.
    SetBrandAuto(bool),
    /// Settings → Privacy: shows senders' pictures from a source, or not.
    SetSenderPictures(crate::manage::sender_pictures::Source, bool),
    /// Asks for an account's organization's pictures (its id).
    AllowDirectoryPictures(String),
    /// Settings → Privacy: how website icons are fetched.
    SetIconRoute(sender_pictures::RouteChoice),
    /// Uses the icon service typed.
    SaveIconService,
    /// Looks a sender (their address) up again.
    RefreshSenderPicture(String),
    /// Hides (or shows again) a sender's picture.
    HideSenderPicture(String, bool),
    /// Settings → Privacy: forgets every sender's picture.
    ClearSenderPictures,
    /// Opens the sign-in to Proton Pass for a Proton service (its id).
    PassSignIn(String),
    /// Continues that sign-in with what its step asks for.
    SubmitPassSignIn(String),
    ConnectForwarding,
    RefreshAliases(String),
    RemoveForwarding(String),
    /// Where a service's aliases forward to; `None` is any mailbox.
    SetDeliverTo(String, Option<String>),
    /// Opens the new alias form under a service, or closes it.
    NewAlias(String),
    /// Opens Forwarding settings at a service's new alias form, for an
    /// alias that forwards to a mailbox: (service, mailbox).
    NewAliasFor(String, String),
    CreateAlias(String),
    /// The new alias form's domain menu, for a service.
    DomainMenu(String),
    /// A domain chosen in the new alias form: its suffix.
    SetAliasDomain(String),
    /// The new alias form's random prefix menu, for a service.
    PrefixMenu(String),
    /// A random prefix: made here, or left to the service to make.
    RandomPrefix(fwd::AliasFormat),
    SetAliasPrefix(String),
    /// Edits an alias's description, or the name recipients see on mail
    /// from it, below its row: (service, alias, which).
    EditAlias(String, String, forwarding::AliasField),
    SaveAliasEdit,
    CancelAliasEdit,
    /// (service, alias, pinned)
    SetAliasPinned(String, String, bool),
    /// The menu of a service's mailboxes (or recipients) for an alias,
    /// and one of them turned on or off for it: (service, alias[, mailbox]).
    AliasMailboxMenu(String, String),
    ToggleAliasMailbox(String, String, String),
    /// SimpleLogin: PGP-encrypt an alias's forwarded mail: (service, alias, on).
    SetAliasPgp(String, String, bool),
    /// Shows or hides a SimpleLogin alias's reverse aliases, and fetches
    /// them again: (service, alias).
    ToggleReverseAliases(String, String),
    LoadReverseAliases(String, String),
    /// A reverse alias's menu, blocking or unblocking its contact, and
    /// deleting it (asked first): (service, alias, contact).
    ContactMenu(String, String, String),
    ToggleContactBlock(String, String, String),
    DeleteContact(String, String, String),
    /// Makes a reverse alias for the address typed in the panel: (service, alias).
    AddContact(String, String),
    /// Shows a page of a service's aliases: (service, page).
    AliasPage(String, usize),
    /// Shows a page of the open reverse aliases.
    ContactPage(usize),
    /// (service account, alias, on)
    SetAliasEnabled(String, String, bool),
    SetAliasDisplay(String, String, AliasDisplay),
    /// The first click asks again; the second deletes.
    DeleteAlias(String, String),
    /// Shows or hides a forwarding service's details in the list.
    ToggleForwarding(String),
    /// Shows or hides the form that connects a forwarding service.
    AddForwarding,
    /// Menus in Forwarding settings: a service's, where it delivers, an alias's.
    ServiceMenu(String),
    DeliverMenu(String),
    /// Keeps the mailboxes a service forwards to from sending as
    /// themselves (service, on).
    SetAliasesOnly(String, bool),
    AliasMenu(String, String),
    /// Leaves a pending Remove or Delete in Forwarding settings.
    CancelForwardingConfirm,
    PlaceSettings(SettingsPlace),
    ClosePresets,
    Dismiss,
    /// Puts back what the notice says was just done (`MailApp::undo`).
    Undo,
    /// Opens a submenu of a message's menu: this message's, or the
    /// selection's (`None`).
    MailGroup(Option<String>, MailGroup),
    /// Asks when to bring messages back: these, or the selection (empty).
    SnoozeMenu(Vec<String>),
    /// Brings a snoozed message back now: (account, Message-ID).
    Unsnooze(String, String),
    /// Asks when to be reminded if this sent message (its id) gets no reply.
    FollowUpMenu(String),
    /// Stops waiting for a reply to a sent message: (account, Message-ID).
    StopWaiting(String, String),
    /// Shows the sent mail an account (or All Accounts) waits on a reply to.
    OpenWaiting(String),
    /// Searches the open mailbox on the server for what is typed.
    SearchServer,
    /// Back to searching the mail on this computer.
    ClearServerSearch,
    /// Answers a read receipt request: (message, send it).
    Receipt(String, bool),
    /// Server-side filters and vacation replies in an account's Settings.
    Filters(filters::FilterAction),
    /// Pins, mutes, saved searches, blocked senders, rules and layout.
    Organize(organize::OrgAction),
    /// VIPs, the Screener and notifications (`inbox_control`).
    Control(inbox_control::ControlAction),
    /// The inbox's category tabs and sorting senders into them.
    Categories(categories::CatAction),
    /// Summaries in the reader, and Settings → Local AI → Summaries
    /// (`summarize.rs`).
    Summary(summarize::SummaryAction),
    /// Settings → Local AI → Writing help (`compose_assist.rs`).
    Writing(compose_assist::WritingAction),
    /// The daily digest's page (`digest.rs`).
    Digest(digest::DigestAction),
    /// Reading a message or a digest aloud, and its player (`read_aloud.rs`).
    ReadAloud(read_aloud::ReadAloudAction),
    /// Signatures on the open message's attachments (`esign.rs`).
    Document(reader::esign::DocumentAction),
    /// Playing a voice note attached to the open message (`voice_notes.rs`).
    VoiceNote(voice_notes::VoiceAction),
    /// The junk filter's settings and training (`junk`).
    Junk(junk::JunkAction),
    /// Labels' colors and how the list shows labels (`label_colors`).
    Labels(label_colors::LabelAction),
    /// Settings' search (`settings_search`).
    SettingsSearch(settings_search::FindAction),
    /// Archiving by date, folder cleanup rules and emptying on closing
    /// (`retention`).
    Retention(retention::RetentionAction),
    /// Settings → Storage's explorer and cleanups (`storage`).
    Storage(storage::StorageAction),
    /// The Outbox: messages sent offline, waiting for a connection
    /// (`outbox`).
    Outbox(outbox::OutboxAction),
    /// Ask Your Inbox and its settings (`ask_inbox`).
    AskInbox(ask_inbox::AskInboxAction),
    /// Sending a patch series (`patch_series`).
    PatchSeries(patch_series::PatchSeriesAction),
    /// What folders keep for reading offline (`offline_policy`).
    OfflinePolicy(offline_policy::OfflineAction),
    /// Moving server folders under others and subscribing to them
    /// (`remote_folders`).
    RemoteFolders(remote_folders::FolderAction),
    /// Sharing a server folder with other people (IMAP ACL,
    /// `mailbox_sharing`).
    MailboxSharing(mailbox_sharing::AclAction),
    /// Find in Message, printing, PDFs and opening attachments.
    Tools(tools::ToolAction),
    /// Changing keyboard shortcuts in Settings.
    Keys(shortcuts::KeyAction),
    /// Signatures per mailbox and templates.
    Templates(templates::TemplateAction),
    /// Settings → Composing → Recipient rules.
    ComposeRules(recipient_rules::RuleAction),
    /// The cloud storage large attachments are shared from.
    Cloud(cloud_settings::CloudAction),
    /// Settings → Network: the proxy.
    Network(network::NetworkAction),
    /// Settings → Developer → Config: the values builds take from `.env`.
    Configuration(developer::ConfigAction),
    /// Settings → Developer: diagnostics, data locations, the phone preview.
    Developer(diagnostics::DevAction),
    /// Settings → Developer → Sync Diagnostics: an account's servers, syncs and checks.
    Diagnostics(account_diagnostics::DiagAction),
    /// Settings → Connected Apps.
    Dav(dav_server::DavAction),
    /// Settings → Backup & Sync → Move Calendars and Contacts.
    PimMove(pim_move::MoveAction),
    /// Settings → Backup & Sync → Move Mail.
    MailMove(mail_move::MailMoveAction),
    /// Settings → Network: certificates trusted beyond the system's.
    Certificates(certificates::CertificatesAction),
    /// Settings → Backup & Sync.
    Migration(migration::MigrationAction),
    /// Calendar and Contacts views, the calendar's grids, custom repeats.
    Calendar(calendar_views::CalAction),
    /// The Tasks view, and tasks made from email (`tasks.rs`).
    Tasks(tasks::TaskAction),
    /// The Notes view, and notes made from email (`notes.rs`).
    Notes(notes::NoteAction),
    /// Search Everything (`everywhere.rs`).
    Everywhere(everywhere::EverywhereAction),
    /// The app lock and the encrypted database (Settings → Privacy).
    Lock(applock::LockAction),
    /// Tabs in the title bar (`tabs.rs`).
    Tabs(tabs::TabAction),
    /// Switching workspaces and Settings → Workspaces (`workspaces.rs`).
    Workspaces(workspaces::WsAction),
    /// The attachment browser (`attachments.rs`).
    Attachments(attachments::LibAction),
    /// Local Folders (`local_folders.rs`).
    Local(local_folders::LocalAction),
    /// Extensions' settings and Send to entries (`extensions.rs`).
    Extension(extensions::ExtAction),
    /// The reader's contact panel (`contact_panel.rs`).
    ContactPanel(contact_panel::PanelAction),
    /// Companies and Keep in Touch (`relationships.rs`).
    Crm(relationships::CrmAction),
    /// Where the contact, task and event editors are shown
    /// (`item_editors.rs`).
    Items(item_editors::ItemAction),
    /// The command palette (`palette.rs`).
    Palette(palette::PaletteAction),
    /// Emoji reactions under a message (`reactions.rs`).
    Reactions(reader::reactions::ReactAction),
}
