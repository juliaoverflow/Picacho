using System.Globalization;
using System.Text.Json;
using System.Text.Json.Serialization;

namespace Picacho.Widgets;

/// <summary>A widget's size on the board (the Widgets Board's small, medium and large).</summary>
internal enum CardSize
{
    Small,
    Medium,
    Large
}

/// <summary>
/// The data each widget's Adaptive Card template (Templates\*.json) is
/// filled in with, from a snapshot and what the widget is set to. Nothing
/// here talks to Windows, so it is the same on every machine (and tested
/// by packaging\windows\widgets.Tests).
/// </summary>
internal static class Cards
{
    public const string InboxDefinition = "Picacho_Inbox";
    public const string UnreadDefinition = "Picacho_Unread";
    public const string CalendarDefinition = "Picacho_Calendar";
    public const string PackagesDefinition = "Picacho_Packages";
    public const string ReceiptsDefinition = "Picacho_Receipts";

    /// <summary>The verb of the account chip, which moves to the next account.</summary>
    public const string CycleAccountVerb = "cycleAccount";
    public const string RefreshVerb = "refresh";
    public const string SaveCustomizationVerb = "saveCustomization";
    public const string CancelCustomizationVerb = "cancelCustomization";

    private static readonly JsonSerializerOptions DataOptions = new()
    {
        PropertyNamingPolicy = JsonNamingPolicy.CamelCase,
        DefaultIgnoreCondition = JsonIgnoreCondition.Never,
        WriteIndented = false
    };

    /// <summary>Whether a widget of <paramref name="definitionId"/> can be set to one account.</summary>
    public static bool HasAccount(string definitionId) => definitionId is
        InboxDefinition or UnreadDefinition or PackagesDefinition or ReceiptsDefinition;

    /// <summary>Whether a widget of <paramref name="definitionId"/> can list unread mail alone.</summary>
    public static bool HasUnreadOnly(string definitionId) => definitionId == InboxDefinition;

    /// <summary>
    /// The template file and its data for a widget of
    /// <paramref name="definitionId"/>, set to <paramref name="state"/>.
    /// </summary>
    public static (string Template, string Data) Render(
        WidgetSnapshot snap, string definitionId, CardSize size, WidgetState state, bool customizing)
    {
        if (customizing && HasAccount(definitionId))
        {
            return ("customize.json", Serialize(Customize(snap, definitionId, state)));
        }
        return definitionId switch
        {
            UnreadDefinition => ("unread.json", Serialize(Unread(snap, state))),
            CalendarDefinition => ("calendar.json", Serialize(Calendar(snap, size))),
            PackagesDefinition => ("packages.json", Serialize(Packages(snap, size, state))),
            ReceiptsDefinition => ("receipts.json", Serialize(Receipts(snap, size, state))),
            _ => ("inbox.json", Serialize(Inbox(snap, size, state)))
        };
    }

    private static string Serialize<T>(T data) => JsonSerializer.Serialize(data, DataOptions);

    /// <summary>
    /// The account a widget set to <paramref name="state"/> shows: its own,
    /// while the snapshot still lists it, else "" (All Accounts). A widget
    /// set to an account that was removed shows All Accounts until set again.
    /// </summary>
    public static string Scope(WidgetSnapshot snap, WidgetState state) =>
        snap.Account(state.Account) != null ? state.Account : "";

    /// <summary>Whether a row of account <paramref name="accountId"/> is in <paramref name="scope"/>.</summary>
    public static bool InScope(WidgetSnapshot snap, string scope, string accountId) =>
        string.IsNullOrEmpty(scope) ? snap.Shown(accountId) : accountId == scope;

    /// <summary>The scope's messages, newest first, unread alone if asked.</summary>
    public static List<WidgetMessage> Messages(WidgetSnapshot snap, string scope, bool unreadOnly, int limit)
    {
        var rows = new List<WidgetMessage>(Math.Min(limit, 16));
        foreach (var m in snap.Messages)
        {
            if (rows.Count >= limit) break;
            if (!InScope(snap, scope, m.AccountId)) continue;
            if (unreadOnly && !m.Unread) continue;
            rows.Add(m);
        }
        return rows;
    }

    /// <summary>Unread inbox mail in the scope (All Accounts: the workspace's, as Picacho counts it).</summary>
    public static int UnreadCount(WidgetSnapshot snap, string scope) =>
        string.IsNullOrEmpty(scope) ? snap.TotalUnread : snap.Account(scope)?.Unread ?? 0;

    /// <summary>
    /// The scope's name as an inbox: the account's, else the workspace's,
    /// else the only account's, else All Inboxes.
    /// </summary>
    public static string InboxLabel(WidgetSnapshot snap, string scope)
    {
        var account = snap.Account(scope);
        if (account != null) return NonEmpty(account.Label, Word(snap, "inbox", "Inbox"));
        if (!string.IsNullOrWhiteSpace(snap.Workspace)) return snap.Workspace;
        var only = snap.OnlyShown();
        if (only != null) return NonEmpty(only.Label, Word(snap, "inbox", "Inbox"));
        return Word(snap, "all-inboxes", "AllInboxes");
    }

    /// <summary>As <see cref="InboxLabel"/>, with All Accounts for the rest.</summary>
    public static string AccountLabel(WidgetSnapshot snap, string scope)
    {
        var account = snap.Account(scope);
        if (account != null) return NonEmpty(account.Label, Word(snap, "all-accounts", "AllAccounts"));
        if (!string.IsNullOrWhiteSpace(snap.Workspace)) return snap.Workspace;
        var only = snap.OnlyShown();
        if (only != null) return NonEmpty(only.Label, Word(snap, "all-accounts", "AllAccounts"));
        return Word(snap, "all-accounts", "AllAccounts");
    }

    /// <summary>
    /// The account the chip moves to after <paramref name="current"/>: All
    /// Accounts, then each account in Picacho's order, then All Accounts again.
    /// </summary>
    public static string NextAccount(WidgetSnapshot snap, string current)
    {
        if (snap.Accounts.Count <= 1) return "";
        // All Accounts, or an account no longer listed: on to the first.
        var index = string.IsNullOrEmpty(current) ? -1 : snap.Accounts.FindIndex(a => a.Id == current);
        return index + 1 < snap.Accounts.Count ? snap.Accounts[index + 1].Id : "";
    }

    /// <summary>
    /// Rows a list widget shows at each Widgets Board size: as many two-line
    /// rows as its fixed height fits (the board doesn't scroll or scale
    /// cards); the header opens the rest.
    /// </summary>
    public static int RowsFor(CardSize size) => size switch
    {
        CardSize.Small => 2,
        CardSize.Large => 9,
        _ => 5
    };

    /// <summary>Rows of a Packages or Receipts widget, whose rows are taller.</summary>
    private static int ItemRowsFor(CardSize size) => size switch
    {
        CardSize.Small => 2,
        CardSize.Large => 6,
        _ => 3
    };

    public static InboxCard Inbox(WidgetSnapshot snap, CardSize size, WidgetState state)
    {
        var scope = Scope(snap, state);
        var unreadOnly = state.UnreadOnly;
        var unread = UnreadCount(snap, scope);
        var multiple = snap.Accounts.Count > 1;
        var label = InboxLabel(snap, scope);
        // With several accounts the chip names the account and the title is
        // the Inbox; with one, the title names it.
        var title = multiple ? Word(snap, "inbox", "Inbox") : label;
        if (unreadOnly) title = TitleUnread(snap, title);
        var rows = Messages(snap, scope, unreadOnly, RowsFor(size)).Select(m => new MessageRow(
            Sender: NonEmpty(m.Sender, Word(snap, "unknown-sender", "UnknownSender")),
            Subject: NonEmpty(m.Subject, Word(snap, "no-subject", "NoSubject")),
            Snippet: size == CardSize.Small ? "" : m.Snippet,
            Date: FormatShortDate(m.Date),
            Unread: m.Unread,
            Url: MessageUrl(m.AccountId, m.Id))).ToList();
        string empty;
        if (snap.Accounts.Count == 0) empty = Word(snap, "open-to-add-account", "OpenToAddAccount");
        else if (unreadOnly) empty = Word(snap, "no-unread-messages", "NoUnreadMessages");
        else empty = Word(snap, "no-messages-in-inbox", "NoMessagesInInbox");
        return new InboxCard(
            Title: title,
            AccountLabel: label,
            HasMultipleAccounts: multiple,
            ComposeText: Word(snap, "compose", "Compose"),
            RefreshText: Word(snap, "refresh", "Refresh"),
            UnreadCount: unread,
            BadgeText: Badge(unread),
            InboxUrl: Url("inbox", scope),
            ComposeUrl: Url("compose", scope),
            HasMessages: rows.Count > 0,
            EmptyText: empty,
            Messages: rows);
    }

    public static UnreadCard Unread(WidgetSnapshot snap, WidgetState state)
    {
        var scope = Scope(snap, state);
        var unread = UnreadCount(snap, scope);
        var latest = Messages(snap, scope, unreadOnly: true, limit: 1).FirstOrDefault();
        return new UnreadCard(
            AccountLabel: InboxLabel(snap, scope),
            HasMultipleAccounts: snap.Accounts.Count > 1,
            ComposeText: Word(snap, "compose", "Compose"),
            UnreadCount: unread,
            UnreadText: Badge(unread),
            Subtitle: unread == 0
                ? Word(snap, "all-caught-up", "AllCaughtUp")
                // Picacho's words for this count (by the language's plural rules), else ours.
                : snap.Label($"unread:{unread.ToString(CultureInfo.InvariantCulture)}")
                    ?? L.Get(unread == 1 ? "UnreadMessage" : "UnreadMessages"),
            InboxUrl: Url("inbox", scope),
            ComposeUrl: Url("compose", scope),
            HasLatest: latest != null,
            LatestSender: latest == null ? "" : NonEmpty(latest.Sender, Word(snap, "unknown-sender", "UnknownSender")),
            LatestSubject: latest == null ? "" : NonEmpty(latest.Subject, Word(snap, "no-subject", "NoSubject")),
            LatestUrl: latest == null ? Url("inbox", scope) : MessageUrl(latest.AccountId, latest.Id));
    }

    public static CalendarCard Calendar(WidgetSnapshot snap, CardSize size)
    {
        var now = DateTimeOffset.UtcNow.ToUnixTimeSeconds();
        var events = snap.Events
            .Where(e => e.AllDay || Math.Max(e.End, e.Start + 60) > now)
            .Take(RowsFor(size))
            .Select(e => new EventRow(
                Title: NonEmpty(e.Title, Word(snap, "no-title", "NoTitle")),
                Time: FormatEventTime(snap, e),
                Location: size == CardSize.Small ? "" : e.Location,
                JoinUrl: size == CardSize.Small ? "" : MeetingLink(e.JoinUrl),
                JoinText: Word(snap, "join", "Join")))
            .ToList();
        return new CalendarCard(
            Heading: Word(snap, "calendar", "Calendar"),
            OpenText: L.Get("OpenCalendar"),
            RefreshText: Word(snap, "refresh", "Refresh"),
            TodayLabel: DateTime.Now.ToString("ddd, " + MonthDay, L.Culture),
            HasEvents: events.Count > 0,
            EmptyText: snap.CalendarConnected
                ? Word(snap, "no-upcoming-events", "NoUpcomingEvents")
                : Word(snap, "connect-calendar", "ConnectCalendar"),
            Events: events);
    }

    /// <summary>"View all N": how many the Summary lists for the scope (never fewer than held).</summary>
    private static int SummaryTotal(WidgetSnapshot snap, string scope, bool packages, int held)
    {
        var counted = snap.Accounts
            .Where(a => string.IsNullOrEmpty(scope) ? a.Shown : a.Id == scope)
            .Sum(a => (long)(packages ? a.Packages : a.Receipts));
        return (int)Math.Min(int.MaxValue, Math.Max(counted, held));
    }

    private static string ViewAll(WidgetSnapshot snap, int total) =>
        snap.Label($"view-all:{total.ToString(CultureInfo.InvariantCulture)}") ?? L.Format("ViewAll", total);

    public static PackagesCard Packages(WidgetSnapshot snap, CardSize size, WidgetState state)
    {
        var scope = Scope(snap, state);
        var showAccount = string.IsNullOrEmpty(scope) && snap.Accounts.Count(a => a.Shown) > 1;
        var matching = snap.Packages.Where(p => InScope(snap, scope, p.AccountId)).ToList();
        var packagesUrl = Url("packages", scope);
        var rows = matching.Take(ItemRowsFor(size)).Select(p =>
        {
            var parts = new List<string>(4);
            if (!string.IsNullOrWhiteSpace(p.Status)) parts.Add(p.Status);
            if (!string.IsNullOrWhiteSpace(p.Carrier)) parts.Add(p.Carrier);
            if (!string.IsNullOrWhiteSpace(p.Expected))
            {
                parts.Add(snap.Label("expected")?.Replace("%1", p.Expected, StringComparison.Ordinal)
                    ?? L.Format("Expected", p.Expected));
            }
            else
            {
                var d = FormatShortDate(p.Updated);
                if (!string.IsNullOrEmpty(d)) parts.Add(d);
            }
            if (showAccount && !string.IsNullOrWhiteSpace(p.AccountLabel)) parts.Add(p.AccountLabel);
            var url = !string.IsNullOrEmpty(p.AccountId) && !string.IsNullOrEmpty(p.MailId)
                ? MessageUrl(p.AccountId, p.MailId)
                : packagesUrl;
            return new PackageRow(NonEmpty(p.Title, Word(snap, "package", "Package")), string.Join(" · ", parts), url);
        }).ToList();

        return new PackagesCard(
            Heading: Word(snap, "packages", "Packages"),
            OpenText: L.Get("AllPackages"),
            RefreshText: Word(snap, "refresh", "Refresh"),
            EmptyText: Word(snap, "no-recent-packages", "NoRecentPackages"),
            AccountLabel: AccountLabel(snap, scope),
            HasMultipleAccounts: snap.Accounts.Count > 1,
            PackagesUrl: packagesUrl,
            HasPackages: rows.Count > 0,
            ViewAllText: ViewAll(snap, SummaryTotal(snap, scope, true, matching.Count)),
            Packages: rows);
    }

    public static ReceiptsCard Receipts(WidgetSnapshot snap, CardSize size, WidgetState state)
    {
        var scope = Scope(snap, state);
        var showAccount = string.IsNullOrEmpty(scope) && snap.Accounts.Count(a => a.Shown) > 1;
        var matching = snap.Receipts.Where(r => InScope(snap, scope, r.AccountId)).ToList();
        var receiptsUrl = Url("receipts", scope);
        var rows = matching.Take(ItemRowsFor(size)).Select(r =>
        {
            var parts = new List<string>(3);
            if (!string.IsNullOrWhiteSpace(r.Order))
            {
                parts.Add(snap.Label("order")?.Replace("%1", r.Order, StringComparison.Ordinal)
                    ?? L.Format("Order", r.Order));
            }
            var d = FormatShortDate(r.Updated > 0 ? r.Updated : r.Date);
            if (!string.IsNullOrEmpty(d)) parts.Add(d);
            if (showAccount && !string.IsNullOrWhiteSpace(r.AccountLabel)) parts.Add(r.AccountLabel);
            var url = !string.IsNullOrEmpty(r.AccountId) && !string.IsNullOrEmpty(r.MailId)
                ? MessageUrl(r.AccountId, r.MailId)
                : receiptsUrl;
            return new ReceiptRow(
                NonEmpty(r.Merchant, Word(snap, "receipt", "Receipt")),
                string.Join(" · ", parts),
                NonEmpty(r.Amount, "—"),
                r.Refund,
                url);
        }).ToList();

        return new ReceiptsCard(
            Heading: Word(snap, "receipts", "Receipts"),
            OpenText: L.Get("AllReceipts"),
            RefreshText: Word(snap, "refresh", "Refresh"),
            EmptyText: Word(snap, "no-recent-receipts", "NoRecentReceipts"),
            AccountLabel: AccountLabel(snap, scope),
            HasMultipleAccounts: snap.Accounts.Count > 1,
            ReceiptsUrl: receiptsUrl,
            HasReceipts: rows.Count > 0,
            ViewAllText: ViewAll(snap, SummaryTotal(snap, scope, false, matching.Count)),
            Receipts: rows);
    }

    /// <summary>
    /// The card the board shows when the widget's Customize is chosen: the
    /// account (All Accounts first) and, for the Inbox, unread mail alone.
    /// </summary>
    public static CustomizeCard Customize(WidgetSnapshot snap, string definitionId, WidgetState state)
    {
        var heading = definitionId switch
        {
            UnreadDefinition => L.Get("UnreadMail"),
            PackagesDefinition => Word(snap, "packages", "Packages"),
            ReceiptsDefinition => Word(snap, "receipts", "Receipts"),
            _ => Word(snap, "inbox", "Inbox")
        };
        // All Accounts first, named as the widget names it (the workspace's,
        // or the only account's).
        var choices = new List<AccountChoice>(snap.Accounts.Count + 1)
        {
            new(definitionId is InboxDefinition or UnreadDefinition ? InboxLabel(snap, "") : AccountLabel(snap, ""), "")
        };
        var nameWithAddress = snap.Label("account-name");
        foreach (var a in snap.Accounts)
        {
            if (string.IsNullOrEmpty(a.Id)) continue;
            var title = a.Label;
            if (!string.IsNullOrWhiteSpace(a.Name) && !string.IsNullOrWhiteSpace(a.Email)
                && !string.Equals(a.Name.Trim(), a.Email.Trim(), StringComparison.OrdinalIgnoreCase))
            {
                title = nameWithAddress != null
                    ? nameWithAddress.Replace("%1", a.Name, StringComparison.Ordinal).Replace("%2", a.Email, StringComparison.Ordinal)
                    : L.Format("AccountName", a.Name, a.Email);
            }
            choices.Add(new AccountChoice(NonEmpty(title, a.Id), a.Id));
        }
        var hasUnreadOnly = HasUnreadOnly(definitionId);
        return new CustomizeCard(
            Heading: heading,
            AccountText: Word(snap, "account", "Account"),
            Account: Scope(snap, state),
            Choices: choices,
            HasUnreadOnly: hasUnreadOnly,
            UnreadOnlyText: Word(snap, "show-unread-only", "ShowUnreadOnly"),
            UnreadOnly: hasUnreadOnly && state.UnreadOnly ? "true" : "false",
            SaveText: L.Get("Save"),
            CancelText: L.Get("Cancel"));
    }

    /// <summary>Picacho's words named <paramref name="label"/>, else the widgets' own <paramref name="key"/>.</summary>
    private static string Word(WidgetSnapshot snap, string label, string key) => snap.Label(label) ?? L.Get(key);

    private static string TitleUnread(WidgetSnapshot snap, string title) =>
        snap.Label("title-unread")?.Replace("%1", title, StringComparison.Ordinal) ?? L.Format("TitleUnread", title);

    /// <summary>A meeting's link as Picacho writes it (https only, bounded), else empty.</summary>
    internal static string MeetingLink(string? url) =>
        !string.IsNullOrEmpty(url)
        && url.Length <= 2048
        && Uri.TryCreate(url, UriKind.Absolute, out var parsed)
        && parsed.Scheme == Uri.UriSchemeHttps
        && string.IsNullOrEmpty(parsed.UserInfo)
            ? url
            : "";

    private static string NonEmpty(string? s, string fallback) => string.IsNullOrWhiteSpace(s) ? fallback : s;

    private static string Badge(int count) =>
        count > 999 ? "999+" : count.ToString(CultureInfo.InvariantCulture);

    /// <summary>A <c>picacho://widget/&lt;view&gt;</c> link, for one account where the scope is one.</summary>
    public static string Url(string view, string scope) =>
        string.IsNullOrEmpty(scope)
            ? $"picacho://widget/{view}"
            : $"picacho://widget/{view}?account={Uri.EscapeDataString(scope)}";

    public static string MessageUrl(string accountId, string id) =>
        $"picacho://widget/message?account={Uri.EscapeDataString(accountId)}&id={Uri.EscapeDataString(id)}";

    /// <summary>A day and short month, in the order the language writes them ("MMM d", "d. MMM").</summary>
    private static string MonthDay => L.Culture.DateTimeFormat.MonthDayPattern.Replace("MMMM", "MMM", StringComparison.Ordinal);

    /// <summary>Unix seconds as Picacho's lists show them: a time today, a weekday this week, else a date.</summary>
    public static string FormatShortDate(long epochSeconds)
    {
        if (epochSeconds <= 0 || epochSeconds > 253402300799) return "";
        var local = DateTimeOffset.FromUnixTimeSeconds(epochSeconds).LocalDateTime;
        var now = DateTime.Now;
        if (local.Date == now.Date) return local.ToString("t", L.Culture);
        if ((now.Date - local.Date).TotalDays is >= 0 and < 6) return local.ToString("ddd", L.Culture);
        return local.Year == now.Year
            ? local.ToString(MonthDay, L.Culture)
            : local.ToString(L.Culture.DateTimeFormat.ShortDatePattern, L.Culture);
    }

    private static string FormatEventTime(WidgetSnapshot snap, WidgetEvent ev)
    {
        // Out of DateTimeOffset's range: shown without a time rather than failing the card.
        if (ev.Start < -62135596800 || ev.Start > 253402300799) return "";
        var today = DateTime.Today;
        var tomorrow = today.AddDays(1);
        if (ev.AllDay)
        {
            var utc = DateTimeOffset.FromUnixTimeSeconds(ev.Start).UtcDateTime.Date;
            return $"{DayLabel(snap, today, tomorrow, utc)} · {Word(snap, "all-day", "AllDay")}";
        }
        var start = DateTimeOffset.FromUnixTimeSeconds(ev.Start).LocalDateTime;
        var day = DayLabel(snap, today, tomorrow, start.Date);
        var startText = start.ToString("t", L.Culture);
        if (ev.End > ev.Start && ev.End <= 253402300799)
        {
            var end = DateTimeOffset.FromUnixTimeSeconds(ev.End).LocalDateTime;
            return $"{day} · {startText} – {end.ToString("t", L.Culture)}";
        }
        return $"{day} · {startText}";
    }

    private static string DayLabel(WidgetSnapshot snap, DateTime today, DateTime tomorrow, DateTime date)
    {
        if (date == today) return Word(snap, "today", "Today");
        if (date == tomorrow) return Word(snap, "tomorrow", "Tomorrow");
        return date.ToString("ddd, " + MonthDay, L.Culture);
    }
}

internal sealed record MessageRow(string Sender, string Subject, string Snippet, string Date, bool Unread, string Url);

internal sealed record InboxCard(
    string Title,
    string AccountLabel,
    bool HasMultipleAccounts,
    string ComposeText,
    string RefreshText,
    int UnreadCount,
    string BadgeText,
    string InboxUrl,
    string ComposeUrl,
    bool HasMessages,
    string EmptyText,
    List<MessageRow> Messages);

internal sealed record UnreadCard(
    string AccountLabel,
    bool HasMultipleAccounts,
    string ComposeText,
    int UnreadCount,
    string UnreadText,
    string Subtitle,
    string InboxUrl,
    string ComposeUrl,
    bool HasLatest,
    string LatestSender,
    string LatestSubject,
    string LatestUrl);

internal sealed record EventRow(string Title, string Time, string Location, string JoinUrl, string JoinText);

internal sealed record CalendarCard(
    string Heading,
    string OpenText,
    string RefreshText,
    string TodayLabel,
    bool HasEvents,
    string EmptyText,
    List<EventRow> Events);

internal sealed record PackageRow(string Title, string Detail, string Url);

internal sealed record PackagesCard(
    string Heading,
    string OpenText,
    string RefreshText,
    string EmptyText,
    string AccountLabel,
    bool HasMultipleAccounts,
    string PackagesUrl,
    bool HasPackages,
    string ViewAllText,
    List<PackageRow> Packages);

internal sealed record ReceiptRow(string Merchant, string Detail, string Amount, bool Refund, string Url);

internal sealed record ReceiptsCard(
    string Heading,
    string OpenText,
    string RefreshText,
    string EmptyText,
    string AccountLabel,
    bool HasMultipleAccounts,
    string ReceiptsUrl,
    bool HasReceipts,
    string ViewAllText,
    List<ReceiptRow> Receipts);

internal sealed record AccountChoice(string Title, string Value);

internal sealed record CustomizeCard(
    string Heading,
    string AccountText,
    string Account,
    List<AccountChoice> Choices,
    bool HasUnreadOnly,
    string UnreadOnlyText,
    string UnreadOnly,
    string SaveText,
    string CancelText);
