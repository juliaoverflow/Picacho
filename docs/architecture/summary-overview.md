# The Summary's overview

The Summary's overview: `display/overview.rs` (pure parts tested there; the window's in `summary_tests.rs`), drawn by `summary_page` when no page (Packages, Receipts, Trips, Daily digest) is open.
`overview_heading` greets by the hour (`greeting`) with the day and inbox; `overview_brief` writes the briefing under it as a `Brief` (text and each link's range, `Action` and `Tone`): one sentence per thing worth saying, each a translation whose link arguments are `MARKS` (private-use characters) that `Brief::sentence` replaces with the links' text, recording where they fell, so translators keep whole sentences and links land wherever their language puts them.
In order: the Inbox's unread (`MailApp::unread`) → `OpenMailbox`, with what the latest digest found needs you (`Digests::latest`) → `SummaryDigest`;
replies waited on (`waiting_counts`) → `OpenWaiting`, the overdue part `Tone::Late`;
the calendar's next event (`Overview::agenda`, `event_when`) → the Calendar; parcels on the way (`listed_parcels` not finished nor `summary::quiet`) with the soonest expected arrival (`day_phrase`) → `SummaryPackages`;
snoozed mail back within the week (`overview_snoozed`, `when_phrase`) → its folder;
and this month's receipts' total (`receipts::totals`, `receipts::month_start`, `receipts::show_totals`) → `SummaryReceipts`.
Nothing to say about a thing leaves its sentence out; nothing at all leaves one quiet sentence.
`overview_brief_text` draws it as `InteractiveText` over a `StyledText`: prose in the muted color at 16 px (at most 760 px wide), each link in the text color, medium weight, underlined faintly in the accent (the late one in the danger color), clicks dispatched by range.
`summary_overview` lays the widgets out in two columns once the content (`window_width` less `sidebar_shown`) is `TWO_COLUMNS` (960 px) wide — the Daily digest, Coming Up and Waiting for Replies left;
Inbox Activity, Packages and Receipts right, a short left column taking the right's top widgets until neither is two longer — else one, at most 1180 px wide;
each widget is full width in its column (`overview_card` frames the new ones: icon, title, what it counts;
`overview_footer` a note and link). `coming_up_widget` lists `Overview::agenda` (`AGENDA_SHOWN`, by local day under `overview_subhead`s, each with its calendar's color, `calendar_views::parse_color`) and the snoozed mail back within `SNOOZED_DAYS` (`overview_snoozed`);
it shows with a calendar (`Overview::calendar`) or something snoozed. `waiting_widget` lists the scope's `follow_ups`, overdue first (`WAITING_SHOWN`), and shows only while there are any.
`activity_widget` draws `Overview::activity`: `ACTIVITY_DAYS` (14) bars of the Inbox's mail per local day (today in the accent, each with its count as a tooltip, a note over an empty chart), the last seven days' total with `trend` against the seven before, and the `TOP_SENDERS` who wrote most (by address, `sender_of`) with bars.
`overview::read`, run with the parcels and receipts in `load_summary`'s task (`Overview` kept in `MailApp::summary_overview`), reads `Store::inbox_activity` (date, sender, from and unread of each Inbox row since then, from the `mailbox` index, at most `ACTIVITY_ROWS` an account) into `activity`, and `widgets::calendar_agenda` (now public) with the Calendar view's hidden calendars (`HIDDEN_CALENDARS`) left out.
The Packages widget names a parcel by what it is (set by hand) or who sent it, its number beside;
the Receipts widget gives each a sender avatar (`avatar`). On the Packages and Receipts pages a list row's space above is padding, not a margin (`card_edge`, `receipts_month`): the virtual list measures each row's own box, and a margin overlapped the row before.
