use super::*;

/// A conversation's rows for one message at one list revision.
pub(super) type ThreadRows = (String, u64, Rc<Vec<usize>>);

/// How long typing in the sign-in name field pauses before the name applies.
pub(super) const LOGIN_PAUSE: Duration = Duration::from_millis(1500);

/// An account's sign-in fields typed on its page, applied once typed
/// (`MailApp::login_pending`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SignInField {
    /// `Account::username`.
    Login,
    /// `Account::act_as`.
    ActAs,
}
impl SignInField {
    pub(super) fn value(self, a: &Account) -> &str {
        match self {
            Self::Login => &a.username,
            Self::ActAs => &a.act_as,
        }
    }
    pub(super) fn value_mut(self, a: &mut Account) -> &mut String {
        match self {
            Self::Login => &mut a.username,
            Self::ActAs => &mut a.act_as,
        }
    }
    /// Its place among the account page's fields (`sync_nickname_input`).
    pub(super) fn shown_at(self) -> usize {
        match self {
            Self::Login => 1,
            Self::ActAs => 5,
        }
    }
}
/// A search's results: positions in its list, each with whether only what
/// its emails say matched.
pub(super) type SearchFound = Rc<Vec<(usize, bool)>>;

/// How many messages' invitations, delivery reports and attached-message
/// previews the reader keeps found for the session; past it, they're
/// found again as messages open.
pub(super) const READER_CACHE: usize = 2000;

/// Composers' address suggestions: the list revision and your addresses
/// they were gathered for, and the suggestions (`contacts`).
pub(super) type ContactsCache = (u64, Vec<String>, Rc<Vec<(String, String)>>);
/// The open message's HTML as the reader prepared it: its key, the HTML,
/// whether it had quotes, whether Find marked it, and how many it found.
pub(super) type PreparedHtml = (u64, Rc<String>, bool, bool, usize);
pub struct MailApp {
    pub(super) backend: Arc<Backend>,
    pub(super) accounts: Vec<Account>,
    pub(super) account: Option<String>,
    pub(super) messages: Listed,
    /// The row pass's inputs and state (`verdicts.rs`).
    pub(super) passes: verdicts::Passes,
    /// The people the open list's mail is from and to, newest first, as
    /// the list thread found them (`views::Built::people`): the composer's
    /// suggestions, without the rows. None for lists made otherwise.
    pub(super) list_people: Option<Arc<Vec<(String, String)>>>,
    /// How many of `messages`' rows are held before those far from what
    /// the list shows are let go (`hold_around`).
    pub(super) row_capacity: usize,
    /// How many were held when rows were last let go: not tried again
    /// until more are (a large selection holds its rows).
    pub(super) held_after_letting_go: usize,
    /// `wait_for_rows` read what it waited for: the action it runs again
    /// goes ahead.
    pub(super) rows_read: bool,
    /// Rows to read for the list (`hold_around`), and whether a read runs.
    pub(super) wanted_held: Vec<Arc<str>>,
    pub(super) reading_held: bool,
    pub(super) demo: Vec<MailRow>,
    pub(super) visible: Vec<usize>,
    pub(super) selected: Option<String>,
    pub(super) folder: Folder,
    pub(super) remote: String,
    pub(super) folders: HashMap<String, Vec<RemoteFolder>>,
    /// The order server folders are shown in, by account, once one was made
    /// or renamed here: like top folders, they stay where they were put.
    /// Folders not in it (made elsewhere) follow, by name.
    pub(super) folder_order: HashMap<String, Vec<String>>,
    pub(super) unread: HashMap<(String, String), usize>,
    pub(super) collapsed: HashSet<String>,
    /// The sidebar's accounts, folders and separators, in order.
    pub(super) tree: Vec<tree::Node>,
    pub(super) tree_ui: tree::TreeUi,
    pub(super) rename_input: Entity<InputState>,
    pub(super) sidebar_collapsed: bool,
    pub(super) sidebar_anim: u64,
    /// The sidebar's width when its current animation started.
    pub(super) sidebar_from: f32,
    pub(super) sidebar_since: Option<web_time::Instant>,
    /// The width the sidebar was last laid out at.
    pub(super) sidebar_shown: Cell<f32>,
    /// The expanded sidebar's width, which the person can drag.
    pub(super) sidebar_width: f32,
    /// Whether the window is too narrow for the expanded sidebar.
    pub(super) compact: Cell<bool>,
    pub(super) window_width: Cell<f32>,
    /// The window's height as last drawn (the phone's screen's).
    pub(super) window_height: Cell<f32>,
    /// The pane edge being dragged.
    pub(super) resizing: Option<Resize>,
    /// The reader's dragged width; until then it fills the space left of the list.
    pub(super) reader_width: Option<f32>,
    pub(super) reader_collapsed: bool,
    pub(super) reader_anim: u64,
    pub(super) reader_from: f32,
    pub(super) reader_since: Option<web_time::Instant>,
    pub(super) reader_shown: Cell<f32>,
    /// Where the collapsed reader's preview was last laid out.
    pub(super) preview_bounds: Rc<Cell<Bounds<Pixels>>>,
    /// Account pictures saved on this computer.
    pub(super) avatars: HashMap<String, std::path::PathBuf>,
    /// Verified brand logos (BIMI) of messages whose sender was checked,
    /// by message id (`manage/bimi.rs`).
    pub(super) brand_marks: HashMap<String, std::path::PathBuf>,
    /// Messages whose sender was checked on opening this session.
    pub(super) brand_checked: HashSet<String>,
    /// Settings → Privacy: check senders (and their logos) as messages open.
    pub(super) brand_auto: bool,
    /// Senders' pictures (contacts, directories, Gravatar, website icons).
    pub(super) senders: sender_pictures::SenderPictures,
    pub(super) menu: Option<PopupMenu>,
    pub(super) filter_anchor: Rc<Cell<Bounds<Pixels>>>,
    pub(super) selecting: bool,
    /// Selection mode was turned on from the list's Select button, so the
    /// checkboxes stay while nothing is picked yet.
    pub(super) select_mode: bool,
    pub(super) selection: HashSet<String>,
    pub(super) select_anchor: Option<String>,
    pub(super) select_anim: u64,
    pub(super) search_open: bool,
    pub(super) search_anim: u64,
    /// The Quick Filter bar and what it filters by (`quick_filter.rs`).
    pub(super) quick: quick_filter::QuickFilter,
    /// How the message list is ordered (the `sort` setting).
    pub(super) list_sort: list_sort::ListSort,
    pub(super) download: Download,
    /// Catalog progress per (account, mailbox), and catalogs running now.
    pub(super) catalogs: HashMap<(String, String), catalog::Progress>,
    pub(super) cataloging: HashSet<(String, String)>,
    /// The open mailbox's layout: every message the server has, listed or not.
    pub(super) layout: Option<crate::manage::backend::Layout>,
    /// Placeholder rows on screen waiting to be listed, and whether a
    /// request for them is running.
    pub(super) wanted_rows: Vec<u32>,
    pub(super) filling: bool,
    /// Placeholder rows a fill asked for that the server did not list.
    pub(super) unfillable: HashSet<u32>,
    pub(super) search: Entity<InputState>,
    pub(super) focus: FocusHandle,
    /// Settings → General → Reduce motion.
    pub(super) motion: motion::Motion,
    /// What emails' prefers-contrast sees (see `motion::Contrast`).
    pub(super) contrast: motion::Contrast,
    /// The open popup menu's, so the keyboard lands in it.
    pub(super) menu_focus: FocusHandle,
    /// The menu just opened: focus it once it's drawn.
    pub(super) menu_focus_pending: bool,
    /// A link to act on with the window at hand: a `mailto:` to write, or
    /// `open:<id>`, a message a `mid:` link named.
    pub(super) pending_link: Option<String>,
    /// The compact Desktop Widget window, when open (desktop only).
    #[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
    pub(super) widget_window: Option<AnyWindowHandle>,
    pub(super) modal: Option<Modal>,
    pub(super) dark: bool,
    pub(super) appearance: Appearance,
    pub(super) accent: Accent,
    /// The themes folder's themes (`theme::Library`), reread when it changes.
    pub(super) themes: theme::Library,
    /// The chosen theme's id (`theme::PREFERENCE`); empty for Picacho's own.
    pub(super) custom_theme: String,
    /// The theme being written in Settings, previewed while it is open.
    pub(super) theme_editor: Option<theme_editor::ThemeEditor>,
    /// The emoji font of the theme in use.
    pub(super) emoji: theme_editor::emoji::ThemeEmoji,
    pub(super) page: Page,
    /// Whether the window is frontmost; new mail is announced only when not.
    pub(super) active: bool,
    pub(super) last_check: HashMap<String, web_time::Instant>,
    pub(super) account_issues: HashMap<String, HashMap<IssueSource, AccountIssue>>,
    /// Warnings dismissed in Settings, by account and source, with what
    /// they said: the same failure again stays hidden until that check
    /// succeeds or fails some other way.
    pub(super) dismissed_issues: HashMap<String, HashMap<IssueSource, String>>,
    pub(super) sync_requests: HashSet<(String, String)>,
    /// Syncs asked for while the same one ran, by (account, mailbox key),
    /// with the largest limit asked: they run again once it ends, since it
    /// may have listed the mailbox before the change.
    pub(super) sync_again: HashMap<(String, String), usize>,
    pub(super) downloading: HashSet<String>,
    pub(super) retrying: HashSet<String>,
    /// Syncs Refresh asked for, by (account, mailbox key): only the open
    /// mailbox (or the inbox) is fetched, and they show as checking.
    pub(super) manual_refresh: HashSet<(String, String)>,
    /// Checks the command line asked for (`picacho sync`), answered once
    /// their accounts' inboxes are checked.
    pub(super) cli_syncs: Vec<automation::CliSync>,
    /// While Refresh runs after it was announced: the accounts it couldn't
    /// check so far (their names), said when it ends (`announce.rs`).
    pub(super) refresh_failures: Option<Vec<String>>,
    /// Unread inbox messages already seen per account, to spot new mail.
    pub(super) known: HashMap<String, HashSet<String>>,
    pub(super) busy: usize,
    pub(super) syncing: bool,
    /// The open mailbox's cached mail is being read, before any sync.
    pub(super) cache_loading: bool,
    pub(super) status: String,
    pub(super) error: bool,
    /// What the notice's Undo puts back (on phones, beside the notice).
    pub(super) undo: Option<Undo>,
    /// Each account's moves on their way to its server.
    pub(super) moves_in_flight: HashMap<String, usize>,
    /// Drafts deleted while Undo is offered, discarded after.
    pub(super) discarding: HashSet<String>,
    /// Undo pressed while its move was still on its way: (account, what it
    /// moved), done once the account's moves have landed (`move_landed`).
    pub(super) undo_after_moves: Vec<(String, Vec<Moved>)>,
    pub(super) form: Vec<Entity<InputState>>,
    pub(super) service: Service,
    pub(super) provider: Provider,
    pub(super) oauth: bool,
    /// The person chose to type an API token or app password instead of
    /// signing in with the browser (see `Service::token_instead`).
    pub(super) setup_token: bool,
    /// As `setup_token`, for Sign In Again.
    pub(super) reconnect_token: bool,
    pub(super) connecting: bool,
    /// The last sign-in failed after the browser and can be retried as is.
    pub(super) sign_in_retry: bool,
    /// How far the running sign-in has come, followed from the backend.
    pub(super) sign_in_step: SignInStep,
    /// The confirmation code of the running Pinal sign-in's key grant,
    /// followed from the backend while the browser is open.
    pub(super) sign_in_code: Option<String>,
    /// The code to enter on another device, followed from the backend
    /// while the sign-in waits for it.
    pub(super) sign_in_device: Option<crate::sync::oauth::device::Prompt>,
    /// A key file chosen to sign in with (`sign_in_ways`).
    pub(super) setup_signing_key: Option<sign_in_ways::SigningKey>,
    /// Whether this build offers Proton without Bridge (Direct): it needs
    /// Proton's app token or version. Without it, Proton Mail is Bridge.
    pub(super) proton_direct: bool,
    /// The Proton sign-in's step after the password, while it has one.
    pub(super) proton_stage: Option<ProtonStage>,
    /// The way a security key or passkey is being used, while it is.
    pub(super) key_method: Option<KeyMethod>,
    /// What that key or phone waits for, followed from the backend.
    pub(super) key_prompt: KeyPrompt,
    /// A Tuta sign-in waits to be approved on another device.
    pub(super) tuta_approving: bool,
    pub(super) cancel: Arc<AtomicBool>,
    pub(super) onboarding: bool,
    pub(super) step: Step,
    pub(super) discovering: bool,
    pub(super) manual: bool,
    /// The outgoing server being set up takes TLS from the first byte
    /// (true) or STARTTLS (false); `None` goes by its port.
    pub(super) smtp_tls: Option<bool>,
    /// The incoming server being set up starts plain and upgrades with
    /// STARTTLS (IMAP) or STLS (POP3).
    pub(super) incoming_starttls: bool,
    /// The account being set up signs in with Kerberos.
    pub(super) setup_kerberos: bool,
    /// The Exchange account being set up may sign in with Basic, which
    /// sends the password itself.
    pub(super) setup_basic: bool,
    /// The server offered only Basic sign-in when the account being set up
    /// was tried, so the choice to allow it is shown.
    pub(super) setup_basic_offered: bool,
    /// The Gmail or Outlook account being set up uses its provider's API
    /// (the Gmail API, Microsoft Graph) instead of IMAP and SMTP.
    pub(super) setup_api: bool,
    /// The account being set up signs in with its organization's single
    /// sign-on (OpenID Connect), and the scopes the domain's configuration
    /// asks for.
    pub(super) setup_sso: bool,
    pub(super) sso_scope: String,
    /// The address whose domain named the issuer in the setup form
    /// (`sync::webfinger`), for the form to offer it.
    pub(super) setup_issuer_for: Option<String>,
    pub(super) setup_generation: u64,
    pub(super) notice_generation: u64,
    pub(super) drafts: Vec<Draft>,
    /// Open message editors: floating, inline replies and windows.
    pub(super) composers: Vec<Entity<Composer>>,
    pub(super) compose_options: ComposeOptions,
    /// Messages waiting out their undo delay, or being sent.
    pub(super) outbox: Vec<compose::Outgoing>,
    pub(super) outbox_generation: u64,
    /// Messages sent offline, waiting in the Outbox for a connection
    /// (`outbox`), as last read.
    pub(super) outbox_items: Vec<Draft>,
    /// Inline replies by the message they answer.
    pub(super) inline_replies: HashMap<String, EntityId>,
    pub(super) composer_subscriptions: HashMap<EntityId, Subscription>,
    /// The signature field in Composing settings.
    pub(super) signature_input: Entity<TextareaState>,
    pub(super) signature_revision: u64,
    /// The organization domains field in Composing settings (warnings
    /// about recipients outside them).
    pub(super) internal_domains_input: Entity<InputState>,
    pub(super) internal_domains_revision: u64,
    /// The nickname field on an account's Settings page, and the account it
    /// shows.
    pub(super) nickname_input: Entity<InputState>,
    /// The account page's sign-in name and Reply-To fields.
    pub(super) login_input: Entity<InputState>,
    /// The account page's identity to act as (`Account::act_as`).
    pub(super) act_as_input: Entity<InputState>,
    /// A zero-access Pinal account's app password (Open mode), typed on
    /// its page; cleared once used.
    pub(super) za_password_input: LazyInput,
    pub(super) reply_to_input: Entity<InputState>,
    /// The account page's automatic Cc and Bcc fields (its own address's).
    pub(super) auto_cc_input: Entity<InputState>,
    pub(super) auto_bcc_input: Entity<InputState>,
    /// The sending address being added or changed in Settings, if any.
    pub(super) identity_edit: Option<settings::IdentityEdit>,
    /// The shared mailboxes an Exchange account may open, as last looked up.
    pub(super) shared_mailboxes: Option<settings::SharedMailboxes>,
    /// Its fields: address, name, Reply-To, server, port, sign-in name,
    /// password, automatic Cc and automatic Bcc.
    pub(super) identity_inputs: [Entity<InputState>; 9],
    /// A sign-in field being typed and not yet applied: (account, field,
    /// value). Each change signs the account out, so it applies once
    /// typing pauses or ends, not on every key; see `apply_login`.
    pub(super) login_pending: Option<(String, SignInField, String)>,
    /// Counts edits of the sign-in name, so only the latest pause applies.
    pub(super) login_revision: u64,
    /// An account changed in Settings as it is typed (its nickname, its
    /// Reply-To), saved once typing pauses, the field is left, or the app
    /// quits: saved on every keystroke, each was a write to the cache, which
    /// a sync can hold for a while, on the interface's thread.
    pub(super) account_unsaved: Option<String>,
    pub(super) account_save_revision: u64,
    /// Storage use by account, once asked (None: no quota).
    pub(super) quotas: HashMap<String, Option<crate::sync::transport::Quota>>,
    /// Where an IMAP account's mail is over JMAP too, where its server says
    /// (JMAPACCESS), by account.
    pub(super) jmap_access: HashMap<String, String>,
    pub(super) nickname_for: Option<String>,
    /// The account whose preset pictures are shown over Settings: the
    /// picker was opened from Settings, which it returns to.
    pub(super) presets_for: Option<String>,
    pub(super) settings_place: SettingsPlace,
    /// Settings' own window while it is popped out.
    pub(super) settings_window: Option<AnyWindowHandle>,
    /// The main window, to return to from popped-out Settings.
    pub(super) main_window: Option<AnyWindowHandle>,
    /// A move asked for by a composer whose subscription had no window.
    pub(super) pending_place: Option<(EntityId, Placement)>,
    /// Messages being opened as new drafts (Edit as New), each once.
    pub(super) opening_as_new: HashSet<String>,
    /// Any message is being delivered now; quitting waits for it.
    pub(super) sending: bool,
    /// A spinner tick is pending (see `spinner`).
    pub(super) spin_scheduled: bool,
    pub(super) menu_anim: u64,
    /// A count refresh is running, and another was asked for meanwhile.
    pub(super) counts_running: bool,
    pub(super) counts_again: bool,
    /// A reload of the listed messages is running, and another was asked
    /// for meanwhile (see `reload_cached`).
    pub(super) reload_running: bool,
    pub(super) reload_again: bool,
    /// A check of the listed messages (`reload_if_changed`) was asked for
    /// while a reload ran.
    pub(super) recheck_again: bool,
    /// Composers' address suggestions, with the list revision and your
    /// addresses they were gathered for; see `contacts`.
    pub(super) contacts_cache: std::cell::RefCell<Option<ContactsCache>>,
    /// What the listed messages were built from; see `list_freshness`.
    pub(super) listed: Option<views::ListKey>,
    /// Unread messages among those loaded, counted when the list changes.
    pub(super) loaded_unread: usize,
    /// Bumped whenever the listed messages change; keys `thread_cache`.
    pub(super) list_revision: u64,
    /// The open message's conversation: (message, list revision, rows).
    pub(super) thread_cache: std::cell::RefCell<Option<ThreadRows>>,
    /// The open message's conversation as a tree of replies, by the same
    /// key as `thread_cache`.
    pub(super) tree_cache: std::cell::RefCell<Option<ThreadTree>>,
    /// How many messages another message's conversation has (one a menu
    /// was opened for), by message and list revision, worked out once
    /// rather than each time the menu is drawn, without displacing the
    /// open message's `thread_cache`.
    pub(super) conversation_size_cache: std::cell::RefCell<Option<(String, u64, usize)>>,
    /// What the next messages printed or saved say first, as their
    /// document's note (`tools::with_whole_conversation`).
    pub(super) print_note: Option<String>,
    /// The selected messages' places in `messages` and who they are from,
    /// for the selection summary (`selection_summary`), drawn each frame.
    pub(super) selection_cache: std::cell::RefCell<Option<reader::SelectionCache>>,
    /// The open reply's quoted history is shown, and every message of its
    /// conversation is listed.
    pub(super) quotes_open: bool,
    pub(super) thread_open: bool,
    /// The open message's patch is shown whole, not just its first lines.
    pub(super) patch_open: bool,
    /// Conversations are shown as a tree of who replied to whom, indented,
    /// rather than oldest first (Settings → Reading).
    pub(super) thread_tree: bool,
    /// The open HTML email without its quoted history, worked out once.
    pub(super) quote_cache: std::cell::RefCell<Option<(String, Option<Rc<String>>)>>,
    /// The open message's HTML as the reader last prepared it (see
    /// `reader_body`): its key, the HTML, whether it had quotes, whether
    /// Find marked it, and how many it found.
    pub(super) prepared_html: std::cell::RefCell<Option<PreparedHtml>>,
    /// The open message's HTML as its thumbnail (beside the list) shows it,
    /// by what it was made from (message, length, hidden codes): made once,
    /// and known to the HTML view by its pointer after.
    pub(super) thumbnail_html: std::cell::RefCell<Option<(u64, Rc<String>)>>,
    /// The open plain email as Markdown: (message and quote state, text,
    /// whether it has quoted history).
    pub(super) plain_cache: std::cell::RefCell<Option<(String, SharedString, bool)>>,
    /// The patch in the open plain email, ready to draw, by `plain_cache`'s
    /// key: `None` inside when it has none.
    pub(super) patch_cache: std::cell::RefCell<Option<(String, Option<Rc<patch_view::PatchBody>>)>>,
    /// The open message's reading options, read from preferences once.
    pub(super) options_cache: std::cell::RefCell<Option<(String, ReadingOptions)>>,
    pub(super) _subscriptions: Vec<Subscription>,
    pub(super) load_generation: u64,
    pub(super) read_generation: u64,
    pub(super) anim: u64,
    /// The message whose body is being fetched or decoded now.
    pub(super) reading: Option<String>,
    /// Bumped only when a different message opens (its entrance animation),
    /// when details open, and when the remote-content switch flips.
    pub(super) open_anim: u64,
    pub(super) details_anim: u64,
    /// When the open message and its details appeared. Their entrance
    /// animations run only just after, never again when the reader is
    /// rebuilt (as at the end of a pane animation).
    pub(super) open_at: Option<web_time::Instant>,
    pub(super) details_at: Option<web_time::Instant>,
    /// A place in the message to show once the reader opens, as a fraction
    /// of its height (from the collapsed reader's preview).
    pub(super) reveal: Option<f32>,
    /// Frames `reveal` has waited, laid out, for the message to scroll.
    pub(super) reveal_waited: u16,
    /// The switch flipped last (its id), its knob's animation key and
    /// when: that switch's knob slides (`switch_track`).
    pub(super) switch_id: Option<SharedString>,
    pub(super) switch_anim: u64,
    pub(super) switch_at: Option<web_time::Instant>,
    /// Whether the open message's details are expanded, and what was read
    /// from its original source.
    pub(super) details_open: bool,
    /// The message whose sender is being checked.
    pub(super) sender_checking: Option<String>,
    /// What the Original Message window shows.
    pub(super) source_view: SourceView,
    /// The open subscriptions list (in place of the message list), for an
    /// account or All Accounts' id, and what it lists.
    pub(super) subs_open: bool,
    pub(super) subs: Vec<MailSubscription>,
    pub(super) subs_loading: bool,
    pub(super) subs_generation: u64,
    pub(super) subs_scroll: UniformListScrollHandle,
    /// Subscribed or Unsubscribed senders.
    pub(super) subs_tab: subscriptions::SubsTab,
    /// The subscription whose mail is listed, in place of the subscriptions.
    pub(super) subs_sender: Option<MailSubscription>,
    /// The Reading stream is listed in place of a subscription's mail.
    pub(super) subs_stream: bool,
    /// Newsletters Reading lists are left out of the Inbox.
    pub(super) reading_hides_inbox: bool,
    pub(super) subs_sender_loading: bool,
    /// Subscriptions whose mail is being marked or moved, by key.
    pub(super) subs_busy: HashSet<String>,
    /// Server folders being deleted: (account, folder).
    pub(super) deleting_folders: HashSet<(String, String)>,
    /// Accounts whose drafts are being synced with the server now.
    pub(super) draft_syncs: HashSet<String>,
    /// Scheduled drafts being sent now (Send Later).
    pub(super) scheduled_sending: HashSet<String>,
    /// Scheduled drafts that couldn't reach their server, and when to try
    /// them again.
    pub(super) scheduled_retry: HashMap<String, web_time::Instant>,
    /// A mail merge being sent (kept in the database too), and the
    /// composer it came from while that's open.
    pub(super) merge_queue: Option<crate::manage::authoring::merge::Queue>,
    pub(super) merge_composer: Option<Entity<Composer>>,
    /// The date and time picker of the open dialog (Snooze).
    pub(super) picker: Option<Entity<DateTimePicker>>,
    pub(super) picker_subscription: Option<Subscription>,
    /// How messages are laid out to print or save (the print preview's
    /// last choices, the `print_options` preference).
    pub(super) print_options: crate::manage::printing::PrintOptions,
    /// The open print preview.
    pub(super) print_preview: Option<Entity<print_preview::PrintPreview>>,
    pub(super) print_preview_subscription: Option<Subscription>,
    /// The attachment preview (`Modal::AttachmentPreview`), what it heard
    /// from, and the attachment it shows.
    pub(super) attachment_preview: Option<Entity<attachment_preview::AttachmentPreview>>,
    pub(super) attachment_preview_subscription: Option<Subscription>,
    pub(super) attachment_preview_item: Option<crate::manage::attachments::Item>,
    /// Each account's snoozed messages.
    pub(super) snoozed: HashMap<String, Vec<crate::manage::backend::Snoozed>>,
    /// Each account's sent mail waited on for a reply.
    pub(super) follow_ups: HashMap<String, Vec<crate::manage::backend::FollowUp>>,
    /// Each account's mail as last looked through for those replies
    /// (`Backend::list_revision`), and when.
    pub(super) follow_up_replies: HashMap<String, ((u64, u64), web_time::Instant)>,
    /// Replies and reminders are being looked at now.
    pub(super) follow_ups_checking: bool,
    /// The list shows Waiting For: the open Sent's mail waited on.
    pub(super) waiting_open: bool,
    /// Accounts whose snoozed messages are being brought back now.
    pub(super) waking: HashSet<String>,
    /// When snoozed messages were last shared with other computers.
    pub(super) snooze_shared: Option<web_time::Instant>,
    /// A search of the whole mailbox on the server.
    pub(super) server_search: Option<later::ServerSearch>,
    /// The server's order for the open list, sorted by sender or
    /// recipient (SORT=DISPLAY, `server_extras.rs`).
    pub(super) server_order: Option<server_extras::ServerOrder>,
    /// The list changed: whether the server's order is wanted is looked
    /// at as the window draws next.
    pub(super) server_order_check: bool,
    /// A timer will look at the server's order again.
    pub(super) server_order_wake: bool,
    /// The open list has rows not listed yet, which only the server's
    /// order can place (by subject or size).
    pub(super) server_order_pending: bool,
    /// Accounts whose servers can't sort so: (account, by a name shown).
    pub(super) server_order_unsupported: HashSet<(String, bool)>,
    /// The list its server keeps current (`server_extras::keep_list_live`),
    /// with a number telling its updates from an earlier one's.
    pub(super) live_list: Option<(server_extras::LiveKey, u64)>,
    pub(super) live_lists: u64,
    /// Lists their accounts' servers can't keep current: (account, a
    /// search rather than an order).
    pub(super) live_unsupported: HashSet<(String, bool)>,
    /// Server-side filters by account, as loaded in Settings.
    pub(super) filters: HashMap<String, filters::FiltersUi>,
    pub(super) filter_inputs: filters::FilterInputs,
    /// Pinned and muted mail, saved searches, blocked senders, rules and
    /// layout (`manage::organize`), and Settings' fields for them.
    pub(super) org: crate::manage::organize::Organizing,
    pub(super) org_ui: organize::OrgUi,
    /// The junk filter's settings, and Settings' state for it.
    pub(super) junk: junk::JunkUi,
    /// Labels' colors (`manage::label_colors`), and Settings' state for them.
    pub(super) labels: crate::manage::label_colors::LabelColors,
    pub(super) label_ui: label_colors::LabelUi,
    /// Settings' search field, what it finds and the setting it opened.
    pub(super) settings_find: settings_search::Finding,
    /// Archiving by date and folder cleanup, and Settings' state for them.
    pub(super) retention: retention::RetentionUi,
    /// Settings → Storage's report and choices.
    pub(super) storage_ui: storage::StorageUi,
    /// What folders keep for reading offline, and Settings' state for it.
    pub(super) offline: offline_policy::OfflineUi,
    /// Server folders being moved or subscribed to, and Settings' list of
    /// subscriptions (`remote_folders`).
    pub(super) remote_folder_ui: remote_folders::RemoteFolderUi,
    /// VIPs, the Screener and when new mail is announced
    /// (`manage::inbox_control`), Settings' fields for them, how the
    /// inbox is looked at, and how much of it waits in the Screener.
    pub(super) control: crate::manage::inbox_control::InboxControl,
    pub(super) control_ui: inbox_control::ControlUi,
    /// What each toolbar shows, in order (`manage::toolbar`).
    pub(super) toolbars: crate::manage::toolbar::Toolbars,
    pub(super) lens: inbox_control::Lens,
    pub(super) screened_waiting: usize,
    /// How much of the inbox waits for its delivery (`manage::delivery`),
    /// and where delivery held mail from when last looked: when that
    /// moves, mail was delivered (`delivery_tick`).
    pub(super) held_waiting: usize,
    pub(super) delivery_from: Option<i64>,
    /// Workspaces (`manage::workspaces`), the one the window shows, and
    /// Settings' fields for them.
    pub(super) workspaces: crate::manage::workspaces::Workspaces,
    pub(super) ws_ui: workspaces::WorkspaceUi,
    /// The inbox's categories: the tab shown, how mail is sorted into
    /// them, and each tab's unread count (`manage::categories`).
    pub(super) sorting: categories::Sorting,
    /// Settings → Keyboard Shortcuts' recording.
    pub(super) keys_ui: shortcuts::KeysUi,
    /// Rows standing for a conversation, by message index: how many
    /// messages it holds (Group by Conversation).
    pub(super) thread_counts: HashMap<usize, usize>,
    /// The list's conversation index, kept while the list and the
    /// conversations split or merged by hand stay as they are
    /// (`organize_rows`): its list's revision, those overrides, the index.
    pub(super) conversation_index: Option<(
        u64,
        crate::manage::threading::ThreadOverrides,
        thread::ConversationIndex,
    )>,
    /// Where each listed row sits in its conversation's tree (by message
    /// index), with conversations shown as trees.
    pub(super) list_tree: HashMap<usize, thread::ListTree>,
    /// The conversations opened as trees in the list: a message of each.
    pub(super) open_threads: thread::OpenThreads,
    /// Find in Message.
    pub(super) find: tools::Find,
    /// Attached images shown in the reader: (message, attachment index).
    pub(super) image_previews: HashMap<(String, usize), Arc<gpui::Image>>,
    /// Signatures on attached PDFs and XML files (`esign.rs`).
    pub(super) signed_documents: reader::esign::SignedDocuments,
    /// The voice note loaded in the reader, and whether its player is
    /// being drawn again as it plays (`voice_notes.rs`).
    pub(super) voice_note: Option<voice_notes::VoiceNote>,
    #[cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
    pub(super) voice_note_ticking: bool,
    /// Messages found in the local full-text index for a search: (query,
    /// ids), or the query being looked up.
    pub(super) body_matches: Option<(String, Option<Arc<crate::manage::search::TextHits>>)>,
    /// Servers asked for a search's words, for mail whose text isn't here:
    /// (query, whether they're still being asked).
    pub(super) undownloaded_search: Option<(String, bool)>,
    /// The full-text index is being completed (`index_texts`), and was
    /// asked to go through again once done.
    pub(super) indexing: bool,
    pub(super) index_again: bool,
    /// Search All Mail on This Computer's results are shown, and where
    /// they were opened from.
    pub(super) local_results: Option<organize::LocalResults>,
    /// Unread mail in each virtual folder of unread mail, by the folders
    /// it looks in (`virtual_folders::count_unread`).
    pub(super) virtual_unread: HashMap<Vec<crate::manage::organize::FolderRef>, usize>,
    /// A virtual folder's folders, while its results are listed: the list
    /// is built from them alone, its accounts are theirs, and Refresh
    /// fetches them (`open_mailbox_within`).
    pub(super) within: Option<Arc<[crate::manage::organize::FolderRef]>>,
    /// Apply Rules Now is running.
    pub(super) applying_rules: bool,
    /// Settings → Composing: the mailbox whose signature is edited (None:
    /// every mailbox's), and the template being named.
    pub(super) templates: templates::TemplatesUi,
    /// Settings → Composing → Recipient rules' form.
    pub(super) recipient_rules: recipient_rules::RulesUi,
    /// Settings → Composing → Large attachments: the cloud storage's fields.
    pub(super) cloud: cloud_settings::CloudUi,
    /// Settings → Backup & Sync.
    pub(super) migration: migration::MigrationUi,
    /// The app lock: whether Picacho is locked, its screen and Settings.
    pub(super) lock: applock::LockUi,
    /// Settings → Network: the proxy's fields and choices.
    pub(super) network: network::NetworkUi,
    /// Settings → Developer → Config: a field for each value.
    pub(super) configuration: developer::ConfigUi,
    /// Settings → Developer: the logs read, the phone preview's fields.
    pub(super) developer: diagnostics::DevUi,
    /// Settings → Developer → Sync Diagnostics: the reports read, the checks run.
    pub(super) diag: account_diagnostics::DiagUi,
    pub(super) dav_ui: dav_server::DavUi,
    pub(super) pim_move: pim_move::MoveUi,
    pub(super) mail_move: mail_move::MailMoveUi,
    /// Settings → Network: certificate authorities and server exceptions.
    pub(super) certificates: certificates::CertificatesUi,
    /// Calendar or Contacts shown in place of the list and reader.
    pub(super) app_view: Option<calendar_views::AppView>,
    /// The calendar's view (agenda or grids) and custom repeat form.
    pub(super) cal: calendar_views::CalViews,
    /// The attachment browser's state (`attachments.rs`).
    pub(super) library: attachments::Library,
    /// Local Folders: mail kept on this computer apart from any account
    /// (`local_folders.rs`).
    pub(super) local_view: local_folders::LocalView,
    /// The extensions installed and allowed, as last read (`extensions.rs`).
    pub(super) ext_view: extensions::ExtView,
    /// The reader's contact panel (`contact_panel.rs`).
    pub(super) contact_panel: contact_panel::ContactPanel,
    /// Companies and Keep in Touch (`relationships.rs`).
    pub(super) crm: relationships::Crm,
    /// Where the contact, task and event editors are shown
    /// (`item_editors.rs`).
    pub(super) item_editors: item_editors::ItemEditors,
    /// The command palette (`palette.rs`).
    pub(super) palette: palette::Palette,
    /// What each account's server says about itself (METADATA).
    pub(super) server_notes: HashMap<String, crate::manage::backend::ServerNotes>,
    /// JMAP accounts shared with each account's sign-in, as last looked
    /// up: (id at the server, name), or why they couldn't be. Absent while
    /// looking (`shared_looking`) or before.
    pub(super) jmap_shared: HashMap<String, Result<Vec<(String, String)>, String>>,
    pub(super) shared_looking: HashSet<String>,
    /// Watchers (IDLE, NOTIFY) send their account's id and the mailbox
    /// here when the server reports a change.
    pub(super) pushed: futures::channel::mpsc::UnboundedSender<(String, Mailbox)>,
    /// Told when a directory's people changed (`watch_directories`).
    pub(super) directories_changed: futures::channel::mpsc::UnboundedSender<()>,
    /// When each account's drafts were last synced.
    pub(super) draft_synced: HashMap<String, web_time::Instant>,
    /// The name in the new label dialog.
    pub(super) label_input: Entity<InputState>,
    /// The Redirect dialog, and redirects waiting out their Undo delay.
    pub(super) redirect: redirect::RedirectDialog,
    /// The Report Abuse dialog.
    pub(super) abuse_report: report_cards::abuse_report::AbuseDialog,
    /// The Send Patches dialog.
    pub(super) patch_series: patch_series::PatchSeriesDialog,
    /// Ask Your Inbox: the question, its answer, the model server's
    /// settings.
    pub(super) ask_inbox: ask_inbox::AskInbox,
    /// The Sharing dialog of a server folder.
    pub(super) mailbox_acl: mailbox_sharing::AclDialog,
    /// The server folder being named in the sidebar: (account, edit).
    pub(super) folder_edit: Option<(String, FolderEdit)>,
    /// A server folder change being made: (account, edit, its new name).
    pub(super) folder_saving: Option<(String, FolderEdit, String)>,
    /// Where the sender's mail list was scrolled when a message opened over
    /// it, put back when the message closes.
    pub(super) subs_return: Cell<Option<Point<Pixels>>>,
    /// Subscriptions being, or already, unsubscribed from.
    pub(super) unsubscribing: HashSet<String>,
    pub(super) unsubscribed: HashSet<String>,
    pub(super) details: Option<MessageInfo>,
    pub(super) original_scroll: UniformListScrollHandle,
    pub(super) list_scroll: UniformListScrollHandle,
    /// The table view's sideways scroll, when its columns are wider than
    /// the list (`list_table`).
    pub(super) table_scroll: ScrollHandle,
    pub(super) reader_scroll: ScrollHandle,
    /// Boxes that scroll inside a scrolling page (`scroll_box`).
    pub(super) scroll_boxes: ScrollBoxes,
    /// Renders left that scroll the reader to its end (see `scroll_reader_to_end`).
    pub(super) reader_to_end: std::cell::Cell<u8>,
    pub(super) reading_defaults: ReadingOptions,
    /// Senders whose mail loads remote content without asking.
    pub(super) remote_senders: crate::manage::reading::RemoteSenders,
    /// Settings → Reading's field for adding one.
    pub(super) remote_sender_input: LazyInput,
    /// Sites whose content never loads in mail (Settings → Reading).
    pub(super) tracker_list: crate::manage::spy_pixels::TrackerList,
    /// Settings → Reading's field for adding one.
    pub(super) tracker_input: LazyInput,
    /// The tracker policy for the list and the accounts' addresses, and
    /// what it was made from (see `tracker_policy`).
    pub(super) tracker_policy:
        std::cell::RefCell<Option<(u64, Arc<crate::manage::spy_pixels::TrackerPolicy>)>>,
    /// Settings → Accounts: the password of the client certificate about
    /// to be chosen.
    pub(super) client_cert_password: LazyInput,
    pub(super) html_view: Entity<HtmlView>,
    pub(super) settings_scroll: ScrollHandle,
    pub(super) sidebar_scroll: ScrollHandle,
    pub(super) rail_scroll: ScrollHandle,
    pub(super) onboarding_scroll: ScrollHandle,
    pub(super) modal_scroll: ScrollHandle,
    /// Pinal Mail's password (or recovery key) prompt for encrypted mail.
    pub(super) unlock_input: Entity<InputState>,
    /// Pinal accounts whose mail is encrypted, and those not unlocked here yet.
    pub(super) encrypted: HashSet<String>,
    pub(super) locked: HashSet<String>,
    pub(super) unlocking: HashSet<String>,
    pub(super) unlock_errors: HashMap<String, String>,
    /// Alias forwarding services and their aliases.
    pub(super) forwarding: Vec<ForwardingAccount>,
    /// All Accounts is listed when there are several accounts.
    pub(super) all_mail: bool,
    /// Links in mail lose their tracking parameters and redirect wrappers.
    pub(super) clean_links: bool,
    /// The system's proxy is said to refuse requests to the local network
    /// (Settings → Reading; see `public_net::PROXY_PREFERENCE`).
    pub(super) proxy_blocks_local: bool,
    /// Opening links from email: the phone's warning, trusted sites, the
    /// desktop's hovered address (see `links`).
    pub(super) links: links::LinkSafety,
    /// Senders who could pass for someone else: the warnings' switch,
    /// trusted senders, and who the person knows (see `impersonation`).
    pub(super) sender_checks: impersonation::SenderChecks,
    /// Picacho keeps checking mail once its windows close (Settings →
    /// General; on Android, its mail service), and shows its tray icon while
    /// a window is open too.
    pub(super) background: bool,
    pub(super) tray_icon: bool,
    /// The unread count shows on the app icon (Settings → General; see
    /// `badge`).
    pub(super) app_badge: bool,
    /// Picacho starts in the background when the person signs in (desktop).
    pub(super) start_in_background: bool,
    /// Instant notifications through a self-hosted push relay (iOS;
    /// Settings → General, see `apns_push`; Windows and macOS,
    /// `relay_push`) or the desktop's UnifiedPush distributor (Linux and the
    /// BSDs, `unified_push`).
    #[cfg(any(
        target_os = "ios",
        target_os = "linux",
        target_os = "freebsd",
        target_os = "windows",
        target_os = "macos"
    ))]
    pub(super) instant_notifications: bool,
    /// Its window closed and the background monitor checks mail now (see
    /// `retire`).
    pub(super) retired: bool,
    /// Picacho is closing (quitting, or its window going while it keeps
    /// running in the background): the window is covered, saying so, until
    /// it's gone. See `begin_closing`.
    pub(super) closing: Option<Closing>,
    /// Translating mail (Settings → Translation) and each message's
    /// translation.
    pub(super) translating: translate::Translating,
    /// Summarizing mail (Settings → Local AI → Summaries) and each
    /// message's summary.
    pub(super) summarizing: summarize::Summarizing,
    /// Searching mail by meaning (Settings → Local AI → Search by meaning).
    pub(super) semantic: semantic::Semantic,
    /// Writing help in the composer (Settings → Local AI → Writing help).
    pub(super) writing: compose_assist::WritingHelp,
    /// The daily digests kept, and those being built (`digest.rs`).
    pub(super) digests: digest::Digests,
    /// What is read aloud, and the player reading it (`read_aloud.rs`).
    pub(super) read_aloud: read_aloud::ReadAloud,
    /// Local AI and its sign-in code hiding (Settings → Local AI).
    pub(super) local_ai: bool,
    pub(super) hide_codes: bool,
    /// The sign-in code model, loaded while codes are hidden.
    pub(super) otp: Option<Arc<crate::manage::local_ai::otp::Detector>>,
    /// Codes found per message, with the lengths of the subject and text
    /// they were found in.
    pub(super) otp_found: std::cell::RefCell<HashMap<String, ai::Found>>,
    /// Messages whose codes were shown on request.
    pub(super) codes_shown: HashSet<String>,
    /// A model downloading, and why the last download or load failed.
    pub(super) model_busy: bool,
    pub(super) model_error: Option<String>,
    /// Bytes of the model downloaded so far.
    pub(super) model_progress: Arc<std::sync::atomic::AtomicU64>,
    /// The model whose deletion is being confirmed over Settings.
    pub(super) model_confirm: Option<String>,
    /// Typed dates and times are read (Settings → Local AI), with the date
    /// and time model once loaded; its download, as the sign-in code
    /// model's above.
    pub(super) understand_dates: bool,
    pub(super) when: Option<Rc<crate::manage::local_ai::when::Parser>>,
    pub(super) when_busy: bool,
    /// What each date field's text was last read as (`when_hint`).
    pub(super) when_hints: std::cell::RefCell<HashMap<&'static str, WhenHint>>,
    pub(super) when_error: Option<String>,
    pub(super) when_progress: Arc<std::sync::atomic::AtomicU64>,
    /// Tracking numbers found in mail are confirmed by the tracking number
    /// model (Settings → Local AI), once loaded; its download, as the
    /// sign-in code model's above.
    pub(super) find_parcels: bool,
    /// Pictures and scanned PDFs are read with OCR for the search index
    /// (Settings → Local AI → Text in pictures; `manage::ocr`).
    pub(super) attachment_ocr: bool,
    pub(super) parcel_model: Option<Arc<crate::manage::local_ai::parcel::Confirmer>>,
    pub(super) parcel_busy: bool,
    pub(super) parcel_error: Option<String>,
    pub(super) parcel_progress: Arc<std::sync::atomic::AtomicU64>,
    /// Parcels found per message for the reader, by the lengths of the
    /// subject and text they were found in and whether the model was used.
    pub(super) parcels_found: std::cell::RefCell<summary::Found>,
    /// Replies are suggested under received mail (Settings → Local AI),
    /// with the reply model once loaded; its download, as the sign-in code
    /// model's above.
    pub(super) suggest_replies: bool,
    pub(super) reply_model: Option<Arc<crate::manage::local_ai::replies::Suggester>>,
    pub(super) replies_busy: bool,
    pub(super) replies_error: Option<String>,
    pub(super) replies_progress: Arc<std::sync::atomic::AtomicU64>,
    /// The suggested replies chosen and turned away, and its revision (the
    /// suggestions found per message are for one revision).
    pub(super) reply_history: crate::manage::local_ai::replies::History,
    pub(super) reply_history_rev: u64,
    pub(super) replies_found: std::cell::RefCell<ai::Suggested>,
    /// The open Summary (in place of the list and reader) of the open
    /// account, and the parcels it lists.
    pub(super) summary_open: bool,
    pub(super) summary: Vec<crate::manage::parcels::Tracked>,
    pub(super) summary_loading: bool,
    pub(super) summary_generation: u64,
    /// The Summary's parcels whose history is shown, by key.
    pub(super) summary_expanded: HashSet<String>,
    /// The Summary pages' lists (Packages, Receipts): their scroll and
    /// measured rows, and the key they were measured for (see `summary_list`).
    pub(super) summary_lists: std::cell::RefCell<HashMap<&'static str, (ListState, u64)>>,
    /// The rows a Summary page's list shows this frame, made once as the
    /// page is drawn for each row it builds: parcels as (index in `summary`,
    /// only in its emails), receipts as (index in `receipts`, only in its
    /// emails), with each month's heading as `usize::MAX`.
    pub(super) summary_rows: std::cell::RefCell<Rc<Vec<(usize, bool)>>>,
    /// The Summary shows its Packages page (every parcel) rather than its
    /// widgets.
    pub(super) summary_packages: bool,
    /// The Packages page lists hidden parcels too.
    pub(super) summary_show_hidden: bool,
    /// The Summary parcel whose name or sender is being edited, by key,
    /// and its field.
    pub(super) parcel_editing: Option<(String, ParcelField)>,
    pub(super) parcel_input: Entity<InputState>,
    /// The Packages page's search field, and whether it is open.
    pub(super) parcel_search: Entity<InputState>,
    pub(super) summary_search: bool,
    /// The text of the Summary packages' and receipts' emails, lowercase, by
    /// message id, for searching what they say; read when a search opens,
    /// and let go when the Summary closes. An email that couldn't be read
    /// is kept empty, so it isn't asked for again.
    pub(super) parcel_texts: HashMap<String, String>,
    /// The last Packages and Receipts searches' results, as positions in
    /// their lists with whether only the emails matched, by what they were
    /// worked out from (see `search_key`): searching every parcel and its
    /// emails' text again on every frame made typing slow.
    pub(super) search_cache: std::cell::RefCell<HashMap<&'static str, (u64, SearchFound)>>,
    /// Reading `parcel_texts`; and which reading may still be heard.
    pub(super) parcel_texts_loading: bool,
    pub(super) parcel_texts_generation: u64,
    /// Which mail has a code, tells of a package or is a receipt, for the
    /// search's `has:otp`, `has:package-update` and `has:receipt`; worked
    /// out when a search first asks, and again once mail changed. What it
    /// was worked out for (accounts, their list revisions, the parcel
    /// model), and whether it is being.
    pub(super) mail_kinds: Option<Arc<crate::manage::mail_kinds::Kinds>>,
    pub(super) mail_kinds_read: Option<MailKindsRead>,
    pub(super) mail_kinds_loading: bool,
    /// Shipping mail known only by its headers being downloaded for the
    /// Summary: how many so far, of how many; and the ids tried already
    /// (each only once, whether or not it downloaded).
    pub(super) summary_downloads: Option<(usize, usize)>,
    pub(super) summary_tried: HashSet<String>,
    /// Set to stop those downloads (the Summary closed).
    pub(super) summary_cancel: Arc<std::sync::atomic::AtomicBool>,
    /// What the Summary last read: its id, the list revisions of its
    /// accounts, and whether with the model; reading again is skipped while
    /// they are the same.
    pub(super) summary_read: Option<(String, Vec<u64>, bool)>,
    /// A look asked for while one ran, to run after it.
    pub(super) summary_again: bool,
    /// A batch of shipping mail is downloading.
    pub(super) summary_fetching: bool,
    /// How many emails the last look went through.
    pub(super) summary_scanned: usize,
    /// The receipts the Summary lists, newest first; and how many emails
    /// were looked through for them.
    pub(super) receipts: Vec<crate::manage::receipts::Listed>,
    pub(super) receipts_scanned: usize,
    /// The Summary shows its Receipts page (every receipt) rather than its
    /// widgets.
    pub(super) summary_receipts: bool,
    /// The Summary shows its Daily digest page rather than its widgets.
    pub(super) summary_digest: bool,
    /// What the Summary's overview shows beside the parcels and receipts:
    /// the Inbox's activity and the calendar's next events.
    pub(super) summary_overview: overview::Overview,
    /// The Receipts page lists hidden receipts too.
    pub(super) receipts_show_hidden: bool,
    /// The Receipts page's search field, and whether it is open.
    pub(super) receipt_search: Entity<InputState>,
    pub(super) receipts_search: bool,
    /// The trips the Summary lists, soonest first; and how many emails were
    /// looked through for them.
    pub(super) trips: Vec<crate::manage::trips::Trip>,
    pub(super) trips_scanned: usize,
    /// The Summary shows its Trips page (every trip) rather than its widgets.
    pub(super) summary_trips: bool,
    /// The Trips page lists hidden trips too; and how many more past trips
    /// than its first few it shows.
    pub(super) trips_show_hidden: bool,
    pub(super) trips_past_shown: usize,
    /// A calendar takes new events (Add to Calendar adds to it, rather than
    /// saving a calendar file), as of the Summary's last look.
    pub(super) trips_calendar: bool,
    /// The UIDs of the calendar's events made from bookings
    /// (`trips::calendar::uid`): which are in the calendar already.
    pub(super) trips_in_calendar: HashSet<String>,
    /// Why the last download of shipping mail stopped.
    pub(super) summary_error: Option<String>,
    /// Reverse addresses that write as an alias, to show which alias sent
    /// mail went out as (see `fwd::routes`).
    pub(super) alias_routes: HashMap<String, String>,
    /// The contacts SimpleLogin reverse aliases stand for, shown in their
    /// place on mail of a mailbox kept to its aliases (see
    /// `fwd::reverse_contacts`).
    pub(super) reverse_contacts: Arc<HashMap<String, String>>,
    /// Aliases whose contacts were fetched this session to name the
    /// reverse aliases on mail being read.
    pub(super) contacts_fetched: HashSet<String>,
    /// The Contacts list's pictures, avatar-sized (`contacts::ContactPhotos`),
    /// filled in as the list is drawn.
    pub(super) contact_photos: std::cell::RefCell<contacts::ContactPhotos>,
    /// Every contacts source's cards as the Contacts view last read them,
    /// with the store's preference revision then: read again only once a
    /// preference changed, not each frame. Let go with `contact_photos`.
    pub(super) contact_cards: std::cell::RefCell<Option<(u64, contacts::SourcedCards)>>,
    /// The open message the reader looked at (invitations, delivery
    /// reports, its server thread) before its text came: not looked at
    /// again each frame until it does.
    pub(super) reader_asked_unloaded: std::cell::RefCell<Option<String>>,
    /// What the open view lists: its mailboxes and address filters.
    pub(super) scope: fwd::Scope,
    /// Forwarding settings' add form, and the work running there.
    pub(super) fwd_service: ForwardingService,
    /// For Proton's aliases, the Proton account picked; `None` is the first.
    pub(super) fwd_proton: Option<String>,
    /// Proton Pass's extra password, for an account that protects Pass
    /// with one; cleared once sent.
    pub(super) fwd_pass_password: Entity<InputState>,
    /// The Proton account a Proton Pass sign-in in progress is for, in a
    /// build with a Pass registration. It takes the same steps as Proton
    /// Mail's (`proton_login.rs`, sharing its fields and `proton_stage`).
    pub(super) fwd_pass_login: Option<String>,
    /// Pass's extra password, taken from its field when the sign-in began,
    /// until the aliases are listed with it.
    pub(super) fwd_pending_extra: zeroize::Zeroizing<String>,
    /// The Proton service a Proton Pass sign-in again is for (its dialog).
    pub(super) fwd_pass_again: Option<String>,
    /// Proton services whose Pass session Proton ended (or never had), to
    /// sign in to Pass again.
    pub(super) fwd_pass_expired: HashSet<String>,
    pub(super) fwd_key: Entity<InputState>,
    pub(super) fwd_server: LazyInput,
    pub(super) fwd_note: Entity<InputState>,
    /// Narrows a service's aliases.
    pub(super) fwd_search: Entity<InputState>,
    pub(super) fwd_busy: HashSet<String>,
    pub(super) fwd_error: Option<String>,
    /// Contacts settings' CardDAV form, and whether its work is running.
    pub(super) contacts_url: LazyInput,
    pub(super) contacts_user: LazyInput,
    /// As `calendar_client_id`, for the CardDAV server.
    pub(super) contacts_client_id: LazyInput,
    /// A directory set up in Contacts settings signs in with Kerberos.
    pub(super) contacts_kerberos: bool,
    pub(super) contacts_password: Entity<InputState>,
    /// Changing a directory's password.
    pub(super) ldap_password: contacts::ldap_password::LdapPasswordUi,
    pub(super) contacts_busy: bool,
    /// The contacts server's address books, once listed: (href, name,
    /// writable).
    pub(super) address_books: Option<Vec<(String, String, bool)>>,
    /// The contacts server's storage (used, left), once asked (RFC 4331).
    pub(super) contacts_quota: Option<(u64, u64)>,
    /// People kept twice, as last looked for: each set with the card the
    /// others would merge into first.
    pub(super) contact_duplicates: Option<Vec<Vec<crate::sync::carddav::Card>>>,
    /// The calendar server's storage (used, left), once asked.
    pub(super) calendar_quota: Option<(u64, u64)>,
    /// What each account's Settings page asked its server for, and the
    /// fields for the filter on Junk and relayed domains.
    pub(super) account_extras: HashMap<String, server_extras::AccountExtras>,
    /// Proton's settings pages, its reader lines, and Tuta's shared
    /// mailboxes.
    pub(super) proton_ui: proton_settings::ProtonUi,
    pub(super) security_ui: proton_security::SecurityUi,
    pub(super) drive_ui: proton_drive::DriveUi,
    pub(super) pass_ui: proton_pass::PassUi,
    pub(super) tuta_calendars: tuta_calendars::TutaCalendarsUi,
    pub(super) dav_calendars: dav_calendars::DavCalendarsUi,
    /// When invitations on CalDAV and CardDAV servers were last looked
    /// for (`dav_invitations_tick`).
    pub(super) dav_invitations_asked: Option<web_time::Instant>,
    pub(super) tuta_ui: tuta_settings::TutaSettingsUi,
    pub(super) tuta_security: tuta_security::TutaSecurityUi,
    pub(super) tuta_templates: tuta_templates::TutaTemplatesUi,
    pub(super) junk_filter_input: LazyInput,
    pub(super) relay_domains_input: LazyInput,
    /// A storage limit to set on the server, in MB (SETQUOTA).
    pub(super) storage_limit_input: LazyInput,
    /// Messages' notes (ANNOTATE), by message id; the one being edited,
    /// and its field.
    pub(super) message_notes: HashMap<String, server_extras::NoteState>,
    /// Messages' emoji reactions, as read, and the reader's emoji row.
    pub(super) reactions: reader::reactions::ReactionState,
    pub(super) note_editing: Option<String>,
    pub(super) message_note_input: Entity<TextareaState>,
    /// A reply to a password-protected message (Proton's or Tuta's), in
    /// the reader's banner for it.
    pub(super) eo_reply: Entity<TextareaState>,
    /// Team inboxes: their folders, the open conversation's notes and who
    /// is replying, and the replies open here (`team`).
    pub(super) team: team::Team,
    /// The keys of each account's notes on messages, for the list's rows
    /// (`has_message_note`): read once, until notes change.
    pub(super) note_keys: std::cell::RefCell<HashMap<String, HashSet<String>>>,
    /// The calendar or address book whose sharing is open, and its search.
    pub(super) sharing: Option<sharing::Sharing>,
    pub(super) share_search: LazyInput,
    /// The working hours' days as changed here (Monday first), until
    /// saved; their times as written.
    pub(super) working_days: Option<[bool; 7]>,
    pub(super) working_from: LazyInput,
    pub(super) working_until: LazyInput,
    pub(super) contacts_error: Option<String>,
    /// Contacts settings: the contact being added or edited (its UID; empty
    /// for a new one), its form, and the list's filter.
    pub(super) contact_editing: Option<String>,
    pub(super) contact_name: LazyInput,
    pub(super) contact_emails: multi_input::MultiInput,
    pub(super) contact_phones: multi_input::MultiInput,
    pub(super) contact_org: LazyInput,
    pub(super) contact_note: LazyInput,
    /// The contact's postal addresses (one a line), birthday and members
    /// (a group's, by name or address).
    pub(super) contact_addresses: multi_input::MultiInput,
    pub(super) contact_birthday: LazyInput,
    /// The contact's job title, nicknames, web and chat addresses, and
    /// anniversary (RFC 6350 TITLE, NICKNAME, URL/IMPP, ANNIVERSARY).
    pub(super) contact_title: LazyInput,
    pub(super) contact_nicknames: multi_input::MultiInput,
    pub(super) contact_links: multi_input::MultiInput,
    pub(super) contact_anniversary: LazyInput,
    pub(super) contact_members: multi_input::MultiInput,
    /// The contact's pronouns, grammatical gender and language (RFC 9554),
    /// social profiles ("service: profile", separated by commas), birth and death
    /// places and date of death (RFC 6474), and contact addresses that
    /// reach them without naming them (CONTACT-URI, RFC 8605).
    pub(super) contact_pronouns: multi_input::MultiInput,
    pub(super) contact_gender: LazyInput,
    pub(super) contact_language: LazyInput,
    pub(super) contact_social: multi_input::MultiInput,
    pub(super) contact_birth_place: LazyInput,
    pub(super) contact_death_place: LazyInput,
    pub(super) contact_death_date: LazyInput,
    pub(super) contact_uris: multi_input::MultiInput,
    /// The contact's further properties: role, gender, position, time
    /// zone, logo, sound, names in other languages, tags, languages, keys,
    /// calendars, expertise, hobbies, interests and directories.
    pub(super) contact_extras: contact_fields::ContactExtras,
    pub(super) contact_filter: Entity<InputState>,
    /// Encryption settings: the passphrase of a key being imported.
    pub(super) key_passphrase: LazyInput,
    /// Security keys: the PIN field, the PKCS#11 module field, and what
    /// Settings and the reader show of them.
    pub(super) hw_pin: LazyInput,
    pub(super) hw_module: LazyInput,
    pub(super) hw: security_keys::SecurityKeys,
    pub(super) key_error: Option<String>,
    /// Encryption settings: the address to look a key up for.
    pub(super) key_lookup: LazyInput,
    /// Encryption settings: the address whose Autocrypt state to reset.
    pub(super) autocrypt_reset: LazyInput,
    pub(super) key_busy: bool,
    /// The key whose fingerprint check is open, and the fingerprint given.
    pub(super) key_checking: Option<String>,
    pub(super) key_check_input: LazyInput,
    /// How long new and renewed OpenPGP keys last.
    pub(super) key_expiry: encryption::KeyExpiry,
    /// The OpenPGP version of new keys (v4 by default).
    pub(super) key_version: crate::manage::openpgp::KeyVersion,
    /// Invitations found in messages, by message id (None: none found, or
    /// still looking).
    pub(super) invitations: HashMap<String, Option<calendar::Invitation>>,
    /// Delivery reports (DSN) read from downloaded messages, by message id
    /// (None: not a report).
    pub(super) delivery_reports: HashMap<String, Option<crate::sync::dsn::DeliveryReport>>,
    /// SMTP TLS reports (TLS-RPT, RFC 8460) read the same way.
    pub(super) tls_reports: HashMap<String, crate::sync::tls_rpt::TlsReport>,
    /// DMARC aggregate reports (RFC 9990) read the same way.
    pub(super) dmarc_reports: HashMap<String, crate::sync::dmarc_report::DmarcReport>,
    /// Feedback reports (ARF, RFC 5965) read the same way.
    pub(super) feedback_reports: HashMap<String, crate::sync::arf::FeedbackReport>,
    /// The message whose invitation is being answered.
    pub(super) invitation_busy: Option<String>,
    /// The invitation (its message) whose propose-a-time form is open.
    pub(super) proposing: Option<String>,
    /// Calendar settings: the CalDAV form, the event editor (the UID being
    /// edited; empty for a new event), and its work.
    pub(super) calendar_url: LazyInput,
    pub(super) calendar_user: LazyInput,
    /// The client id a CalDAV server's sign-in service gave for Picacho,
    /// for Sign In with Browser where it registers no apps; empty to register.
    pub(super) calendar_client_id: LazyInput,
    pub(super) calendar_password: Entity<InputState>,
    /// A calendar feed to subscribe to (`webcal://`, `.ics`), and how often
    /// it's to be read again (minutes).
    pub(super) calendar_feed_url: Entity<InputState>,
    pub(super) feed_interval: u32,
    pub(super) calendar_busy: bool,
    pub(super) calendar_error: Option<String>,
    pub(super) event_editing: Option<String>,
    /// The repeat of a repeating event opened for editing (its original
    /// start), whether a change is for every repeat, and how it repeats.
    pub(super) event_occurrence: Option<i64>,
    pub(super) event_all_repeats: bool,
    /// The event editor's Proton Meet link: wanted (made on saving where
    /// the event has none yet), or not.
    pub(super) event_proton_meet: bool,
    /// Whether the event being edited may have one (`offer_proton_meet`).
    pub(super) event_meet_offered: bool,
    pub(super) event_repeat: calendar::Repeat,
    pub(super) event_title: LazyInput,
    pub(super) event_start: LazyInput,
    pub(super) event_end: LazyInput,
    pub(super) event_location: LazyInput,
    pub(super) event_notes: Entity<TextareaState>,
    pub(super) event_guests: multi_input::MultiInput,
    /// The event editor's further details (`event_fields.rs`).
    pub(super) event_extras: event_fields::EventExtras,
    /// Calendar and Contacts settings: a name for a new calendar, address
    /// book or task, what the free/busy lookup found, and messages a JMAP
    /// server holds to send later (account id, and what it holds).
    pub(super) collection_name: LazyInput,
    /// The task editor: the UID of the task open in it, and its fields.
    pub(super) task_editing: Option<String>,
    /// The Tasks view (`tasks.rs`).
    pub(super) tasks: tasks::TasksView,
    /// The Notes view (`notes.rs`).
    pub(super) notes: notes::NotesView,
    /// Search Everything (`everywhere.rs`).
    pub(super) everywhere: everywhere::EverywhereView,
    pub(super) task_title: LazyInput,
    pub(super) task_due: LazyInput,
    pub(super) task_notes: Entity<TextareaState>,
    /// The event editor's reminder: seconds before the start, if any.
    pub(super) event_alarm: Option<i64>,
    /// The event editor's Show As (`Event::shows_busy` when it opened).
    pub(super) event_busy: bool,
    /// The event editor's travel time (`Event::travel_time` when it opened).
    pub(super) event_travel: Option<i64>,
    /// The event editor's dealings with the event's server: its lock, and
    /// the calendars it's in (`event_server.rs`).
    pub(super) event_server: event_server::ItemServer,
    /// The same for the task, contact and note editors.
    pub(super) task_server: event_server::ItemServer,
    pub(super) contact_server: event_server::ItemServer,
    pub(super) note_server: event_server::ItemServer,
    /// The event editor's Find a Time grid, while it's open.
    pub(super) free_busy: Option<find_time::FindTime>,
    /// Meeting polls and booking links, as last read (`meetings.rs`).
    pub(super) meetings: meetings::MeetingsUi,
    /// The Proton calendar whose public links are open (`public_links.rs`).
    pub(super) public_links: public_links::PublicLinksUi,
    pub(super) held: Option<(String, Vec<crate::manage::backend::HeldSubmission>)>,
    /// A JMAP account's identities on its server, as last loaded.
    pub(super) server_identities: Option<jmap_extras::ServerIdentities>,
    /// The server identity open in its editor, with the editor's fields.
    pub(super) server_identity_editor: Option<jmap_extras::IdentityEditor>,
    /// Conversations already completed from their servers (thread ids,
    /// `complete_server_thread`).
    pub(super) threads_completed: std::collections::HashSet<String>,
    /// Messages brought in only to complete a conversation (other
    /// mailboxes'): shown in the conversation, not in the list.
    pub(super) thread_extras: HashSet<String>,
    /// JMAP accounts' Thread and EmailSubmission states, to ask what
    /// changed since (account id → state; empty while being read).
    pub(super) thread_states: HashMap<String, String>,
    pub(super) delivery_states: HashMap<String, String>,
    /// Attached messages previewed: (message id, attachment index) → text.
    pub(super) attached_previews: Rc<HashMap<(String, usize), String>>,
    /// What the JMAP server said became of a sent message: id → text.
    pub(super) deliveries: HashMap<String, String>,
    /// Whether messages (by id, and envelope id for a delivery report)
    /// were sent with tracking, as last asked while drawing (`None` while
    /// being asked).
    pub(super) trackable: std::cell::RefCell<HashMap<(String, String), Option<bool>>>,
    pub(super) event_zone: Entity<InputState>,
    /// The zone the editor's times were read in, while saving.
    pub(super) event_zone_chosen: Option<chrono_tz::Tz>,
    /// An alias waiting for its delete to be confirmed.
    pub(super) fwd_confirm: Option<String>,
    /// The service whose new alias form is open.
    pub(super) fwd_creating: Option<String>,
    /// The new alias form: its prefix, the domains each service offers (or
    /// why they could not be listed), the chosen domain's suffix, how a
    /// random prefix is made, and the mailbox the alias forwards to.
    pub(super) fwd_prefix: Entity<InputState>,
    pub(super) fwd_options: HashMap<String, Result<fwd::AliasOptions, String>>,
    pub(super) fwd_domain: Option<String>,
    pub(super) fwd_format: Option<fwd::AliasFormat>,
    pub(super) fwd_mailbox: Option<String>,
    /// The alias whose description or display name is being edited:
    /// (service, alias, which), and the field it is edited in.
    pub(super) fwd_editing: Option<(String, String, forwarding::AliasField)>,
    pub(super) fwd_description: Entity<InputState>,
    /// A new alias form asked for by a composer whose subscription had no window.
    pub(super) pending_new_alias: Option<(String, String)>,
    /// Settings → Local AI asked for by such a composer (writing help's
    /// model to download).
    pub(super) pending_assist_settings: bool,
    /// When each service's aliases were last fetched.
    pub(super) fwd_refreshed: HashMap<String, web_time::Instant>,
    /// The alias ("service:alias") whose reverse aliases are shown, and
    /// each alias's as last fetched (or why they could not be), ready to
    /// list. The panel's search and new-contact fields.
    pub(super) fwd_reverse: Option<String>,
    pub(super) fwd_contacts: HashMap<String, Result<forwarding::Contacts, String>>,
    pub(super) fwd_contact_search: Entity<InputState>,
    pub(super) fwd_contact_new: Entity<InputState>,
    /// The reverse aliases subpage's own scroll, so Forwarding settings'
    /// stays where it was underneath.
    pub(super) fwd_reverse_scroll: ScrollHandle,
    /// The page of each service's aliases shown, and of the open reverse aliases.
    pub(super) fwd_pages: HashMap<String, usize>,
    pub(super) fwd_contact_page: usize,
    /// Forwarding services whose details are open in the list.
    pub(super) fwd_open: HashSet<String>,
    pub(super) fwd_adding: bool,
    /// The touch presentation's own state; `mobile.on` picks it.
    pub(super) mobile: mobile::Mobile,
    /// A tapped notification's message, opened once the mailbox listing
    /// with this `load_generation` has it (see `open_notified`): it may
    /// only just have arrived, not yet synced. Until the `Instant`.
    pub(super) open_listed: Option<(u64, String, web_time::Instant)>,
    /// The window's tabs: mailboxes and searches kept open (`tabs.rs`).
    pub(super) tabs: tabs::Tabs,
}
pub(super) fn input(
    placeholder: &str,
    masked: bool,
    window: &mut Window,
    cx: &mut App,
) -> Entity<InputState> {
    reworded(cx.new(|cx| {
        InputState::new(window, cx)
            .placeholder(placeholder.to_owned())
            .masked(masked)
    }))
}

/// Words a text field's placeholder again in the language now shown,
/// saying whether the field still exists.
pub(super) type Reword = Box<dyn Fn(&mut Window, &mut App) -> bool>;

/// Whether a field is still there (without a window, unlike `Reword`).
pub(super) type Alive = Box<dyn Fn() -> bool>;

thread_local! {
    /// Each text field's `Reword` (`reword_placeholders`).
    pub(super) static PLACEHOLDERS: std::cell::RefCell<Vec<(Alive, Reword)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Keeps `reword` for a field, `alive` while it is there. Fields made and
/// dropped again and again (a form's rows) are forgotten as more come,
/// not only when the language changes.
pub(super) fn keep_reword(alive: Alive, reword: Reword) {
    PLACEHOLDERS.with_borrow_mut(|all| {
        if all.len() >= 256 && all.len().is_power_of_two() {
            all.retain(|(alive, _)| alive());
        }
        all.push((alive, reword));
    });
}

/// `field`, with its placeholder worded again when the language changes.
pub(super) fn reworded(field: Entity<InputState>) -> Entity<InputState> {
    let weak = field.downgrade();
    let alive = weak.clone();
    keep_reword(
        Box::new(move || alive.upgrade().is_some()),
        Box::new(move |window, cx| {
            weak.update(cx, |s, cx| {
                if let Some(text) = crate::i18n::reword(s.presentation().placeholder()) {
                    s.set_placeholder(text, window, cx);
                }
            })
            .is_ok()
        }),
    );
    field
}

/// `reworded`, for a multi-line field.
pub(super) fn reworded_area(field: Entity<TextareaState>) -> Entity<TextareaState> {
    let weak = field.downgrade();
    let alive = weak.clone();
    keep_reword(
        Box::new(move || alive.upgrade().is_some()),
        Box::new(move |window, cx| {
            weak.update(cx, |s, cx| {
                if let Some(text) = crate::i18n::reword(s.presentation().placeholder()) {
                    s.set_placeholder(text, window, cx);
                }
            })
            .is_ok()
        }),
    );
    field
}

/// Words every text field's placeholder in the language now shown, and
/// forgets the fields that are gone.
pub(super) fn reword_placeholders(window: &mut Window, cx: &mut App) {
    let all = PLACEHOLDERS.take();
    let kept: Vec<_> = all
        .into_iter()
        .filter(|(_, reword)| reword(window, cx))
        .collect();
    PLACEHOLDERS.with_borrow_mut(|all| all.extend(kept));
}
/// Sets a field's text from code and reports it as a change, as a person's
/// edit would be. gpui-base's `set_value` stays silent; Picacho's handlers
/// (search filters, account fields) expect to hear about every new value.
pub(crate) trait SetText: Sized {
    fn set_text(
        &mut self,
        value: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    );
}
impl<M: InputModeKind> SetText for gpui_base::input::InputBaseState<M> {
    fn set_text(
        &mut self,
        value: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let value: SharedString = value.into();
        self.set_value(value, window, cx);
        cx.emit(InputEvent::Change);
    }
}
/// A multi-line text field.
pub(super) fn textarea(
    placeholder: &str,
    window: &mut Window,
    cx: &mut App,
) -> Entity<TextareaState> {
    reworded_area(cx.new(|cx| TextareaState::new(window, cx).placeholder(placeholder.to_owned())))
}
impl MailApp {
    pub(super) fn colors(&self) -> Colors {
        Colors {
            touch: self.mobile.on,
            ..Colors::new(self.dark, self.accent)
        }
    }
    /// A text size given at the desktop's scale, as drawn here: a phone
    /// reads its own, larger scale (see `Colors::ts`).
    pub(super) fn ts(&self, size: f32) -> Pixels {
        self.colors().ts(size)
    }
    pub(super) fn account_of(&self, m: &Mail) -> Option<Account> {
        self.accounts.iter().find(|a| a.id == m.account).cloned()
    }
    /// The open mailbox's account. In All Accounts or an alias's view, the
    /// first mailbox it draws from, which new messages are sent from.
    pub(super) fn current_account(&self) -> Option<Account> {
        let id = self.account.as_ref()?;
        let id = if fwd::is_view(id) {
            self.scope.accounts.first()?
        } else {
            id
        };
        self.accounts.iter().find(|a| &a.id == id).cloned()
    }
    pub(super) fn selected_mail(&self) -> Option<Mail> {
        self.selected_ref().cloned()
    }
    /// The open message, without copying its body.
    pub(super) fn selected_ref(&self) -> Option<&Mail> {
        let id = self.selected.as_ref()?;
        self.messages.find(id).map(|m| &**m)
    }
    pub(super) fn value(state: &impl TextField, cx: &App) -> String {
        state.field_text(cx)
    }
    pub(super) fn set(
        state: &impl TextField,
        value: impl Into<SharedString>,
        w: &mut Window,
        cx: &mut App,
    ) {
        state.field_set(value.into(), w, cx);
    }
}
