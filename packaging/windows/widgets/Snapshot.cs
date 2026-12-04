using System.Text.Json;
using System.Text.Json.Serialization;

namespace Picacho.Widgets;

/// <summary>
/// Picacho's widget-snapshot.json (src/manage/widgets.rs, <c>Snapshot</c>),
/// as far as the Windows widgets read it.
/// </summary>
internal sealed class WidgetSnapshot
{
    [JsonPropertyName("total_unread")] public int TotalUnread { get; set; }
    [JsonPropertyName("calendar_connected")] public bool CalendarConnected { get; set; }
    [JsonPropertyName("accounts")] public List<AccountSummary> Accounts { get; set; } = new();
    [JsonPropertyName("messages")] public List<WidgetMessage> Messages { get; set; } = new();
    [JsonPropertyName("events")] public List<WidgetEvent> Events { get; set; } = new();
    [JsonPropertyName("packages")] public List<WidgetPackage> Packages { get; set; } = new();
    [JsonPropertyName("receipts")] public List<WidgetReceipt> Receipts { get; set; } = new();
    /// <summary>The language Picacho shows (BCP 47).</summary>
    [JsonPropertyName("language")] public string Language { get; set; } = "";
    /// <summary>Picacho's own words for the widgets, in that language (src/manage/widgets.rs).</summary>
    [JsonPropertyName("labels")] public Dictionary<string, string> Labels { get; set; } = new();
    /// <summary>The workspace on, by name; empty for everything. All Accounts is its accounts.</summary>
    [JsonPropertyName("workspace")] public string Workspace { get; set; } = "";

    /// <summary>
    /// Whether All Accounts takes in account <paramref name="id"/>: the
    /// workspace on shows it (an account the snapshot doesn't list is taken in).
    /// </summary>
    public bool Shown(string id)
    {
        foreach (var a in Accounts)
        {
            if (a.Id == id) return a.Shown;
        }
        return true;
    }

    /// <summary>The account with id <paramref name="id"/>, if listed.</summary>
    public AccountSummary? Account(string id)
    {
        if (string.IsNullOrEmpty(id)) return null;
        foreach (var a in Accounts)
        {
            if (a.Id == id) return a;
        }
        return null;
    }

    /// <summary>The one account All Accounts shows, if only one.</summary>
    public AccountSummary? OnlyShown()
    {
        AccountSummary? only = null;
        foreach (var a in Accounts)
        {
            if (!a.Shown) continue;
            if (only != null) return null;
            only = a;
        }
        return only;
    }

    /// <summary>Picacho's words named <paramref name="key"/>, if it gave them.</summary>
    public string? Label(string key) =>
        Labels.TryGetValue(key, out var text) && !string.IsNullOrWhiteSpace(text) ? text : null;
}

internal sealed class AccountSummary
{
    [JsonPropertyName("id")] public string Id { get; set; } = "";
    [JsonPropertyName("name")] public string Name { get; set; } = "";
    [JsonPropertyName("email")] public string Email { get; set; } = "";
    [JsonPropertyName("unread")] public int Unread { get; set; }
    /// <summary>Packages and receipts the Summary lists for this account.</summary>
    [JsonPropertyName("packages")] public int Packages { get; set; }
    [JsonPropertyName("receipts")] public int Receipts { get; set; }
    /// <summary>The workspace on shows it (snapshots from before workspaces: every account).</summary>
    [JsonPropertyName("shown")] public bool Shown { get; set; } = true;

    /// <summary>Its name, or its address where it has none.</summary>
    [JsonIgnore]
    public string Label => string.IsNullOrWhiteSpace(Name) ? Email : Name;
}

internal sealed class WidgetMessage
{
    [JsonPropertyName("id")] public string Id { get; set; } = "";
    [JsonPropertyName("account_id")] public string AccountId { get; set; } = "";
    [JsonPropertyName("sender")] public string Sender { get; set; } = "";
    [JsonPropertyName("subject")] public string Subject { get; set; } = "";
    [JsonPropertyName("snippet")] public string Snippet { get; set; } = "";
    [JsonPropertyName("date")] public long Date { get; set; }
    [JsonPropertyName("unread")] public bool Unread { get; set; }
}

internal sealed class WidgetEvent
{
    [JsonPropertyName("title")] public string Title { get; set; } = "";
    [JsonPropertyName("location")] public string Location { get; set; } = "";
    [JsonPropertyName("start")] public long Start { get; set; }
    [JsonPropertyName("end")] public long End { get; set; }
    [JsonPropertyName("all_day")] public bool AllDay { get; set; }
    /// <summary>Its video meeting's link (Zoom, Google Meet, Teams…); empty for none.</summary>
    [JsonPropertyName("join_url")] public string JoinUrl { get; set; } = "";
}

internal sealed class WidgetPackage
{
    [JsonPropertyName("title")] public string Title { get; set; } = "";
    [JsonPropertyName("carrier")] public string Carrier { get; set; } = "";
    [JsonPropertyName("status")] public string Status { get; set; } = "";
    [JsonPropertyName("expected")] public string Expected { get; set; } = "";
    [JsonPropertyName("updated")] public long Updated { get; set; }
    [JsonPropertyName("account_id")] public string AccountId { get; set; } = "";
    [JsonPropertyName("account_label")] public string AccountLabel { get; set; } = "";
    [JsonPropertyName("mail_id")] public string MailId { get; set; } = "";
}

internal sealed class WidgetReceipt
{
    [JsonPropertyName("merchant")] public string Merchant { get; set; } = "";
    [JsonPropertyName("amount")] public string Amount { get; set; } = "";
    [JsonPropertyName("refund")] public bool Refund { get; set; }
    [JsonPropertyName("order")] public string Order { get; set; } = "";
    [JsonPropertyName("date")] public long Date { get; set; }
    [JsonPropertyName("updated")] public long Updated { get; set; }
    [JsonPropertyName("account_id")] public string AccountId { get; set; } = "";
    [JsonPropertyName("account_label")] public string AccountLabel { get; set; } = "";
    [JsonPropertyName("mail_id")] public string MailId { get; set; } = "";
}

[JsonSourceGenerationOptions(PropertyNameCaseInsensitive = true, MaxDepth = 16)]
[JsonSerializable(typeof(WidgetSnapshot))]
internal sealed partial class SnapshotJsonContext : JsonSerializerContext;

/// <summary>
/// Reads widget-snapshot.json: bounded in size and in how much of it is
/// kept, every text made plain for Adaptive Cards (<see cref="Plain"/>).
/// The file is Picacho's, but sits in a folder anything running as the
/// user can write, so it is read as untrusted input.
/// </summary>
internal static class SnapshotReader
{
    /// <summary>Largest snapshot read (Picacho's are tens of kilobytes).</summary>
    public const int MaxBytes = 8 * 1024 * 1024;

    // Bounds on what is kept, well above what Picacho writes
    // (src/manage/widgets.rs), so a damaged file can't hold the widgets'
    // process to a huge one.
    private const int MaxAccounts = 256;
    private const int MaxMessages = 4096;
    private const int MaxEvents = 512;
    private const int MaxItems = 2048;
    private const int MaxLabels = 4096;
    private const int MaxText = 1024;
    private const int MaxId = 512;

    /// <summary>
    /// The snapshot in <paramref name="json"/>, or null where it isn't one.
    /// </summary>
    public static WidgetSnapshot? Parse(ReadOnlySpan<byte> json)
    {
        if (json.IsEmpty || json.Length > MaxBytes) return null;
        try
        {
            var snap = JsonSerializer.Deserialize(json, SnapshotJsonContext.Default.WidgetSnapshot);
            if (snap == null) return null;
            Normalize(snap);
            return snap;
        }
        catch (JsonException)
        {
            return null;
        }
        catch (NotSupportedException)
        {
            return null;
        }
    }

    /// <summary>
    /// Nulls (a list or text written as <c>null</c>) become empty, lists and
    /// texts are cut to their bounds, counts are never negative, and every
    /// text is made plain.
    /// </summary>
    private static void Normalize(WidgetSnapshot snap)
    {
        snap.Accounts = Cap(snap.Accounts, MaxAccounts);
        snap.Messages = Cap(snap.Messages, MaxMessages);
        snap.Events = Cap(snap.Events, MaxEvents);
        snap.Packages = Cap(snap.Packages, MaxItems);
        snap.Receipts = Cap(snap.Receipts, MaxItems);
        snap.Language = Id(snap.Language);
        snap.Workspace = Text(snap.Workspace);
        snap.TotalUnread = Math.Max(0, snap.TotalUnread);

        var labels = new Dictionary<string, string>(StringComparer.Ordinal);
        if (snap.Labels != null)
        {
            foreach (var (key, value) in snap.Labels)
            {
                if (labels.Count >= MaxLabels) break;
                if (string.IsNullOrEmpty(key) || key.Length > MaxId || value == null) continue;
                labels[key] = Text(value);
            }
        }
        snap.Labels = labels;

        foreach (var a in snap.Accounts)
        {
            a.Id = Id(a.Id);
            a.Name = Text(a.Name);
            a.Email = Text(a.Email);
            a.Unread = Math.Max(0, a.Unread);
            a.Packages = Math.Max(0, a.Packages);
            a.Receipts = Math.Max(0, a.Receipts);
        }
        foreach (var m in snap.Messages)
        {
            m.Id = Id(m.Id);
            m.AccountId = Id(m.AccountId);
            m.Sender = Text(m.Sender);
            m.Subject = Text(m.Subject);
            m.Snippet = Text(m.Snippet);
        }
        foreach (var e in snap.Events)
        {
            e.Title = Text(e.Title);
            e.Location = Text(e.Location);
            // A link, not text: kept as written where it's an https one.
            e.JoinUrl = Cards.MeetingLink(e.JoinUrl);
        }
        foreach (var p in snap.Packages)
        {
            p.Title = Text(p.Title);
            p.Carrier = Text(p.Carrier);
            p.Status = Text(p.Status);
            p.Expected = Text(p.Expected);
            p.AccountId = Id(p.AccountId);
            p.AccountLabel = Text(p.AccountLabel);
            p.MailId = Id(p.MailId);
        }
        foreach (var r in snap.Receipts)
        {
            r.Merchant = Text(r.Merchant);
            r.Amount = Text(r.Amount);
            r.Order = Text(r.Order);
            r.AccountId = Id(r.AccountId);
            r.AccountLabel = Text(r.AccountLabel);
            r.MailId = Id(r.MailId);
        }
    }

    private static List<T> Cap<T>(List<T>? list, int max) where T : class
    {
        if (list == null) return new List<T>();
        list.RemoveAll(item => item == null);
        if (list.Count > max) list.RemoveRange(max, list.Count - max);
        return list;
    }

    private static string Id(string? s) =>
        string.IsNullOrEmpty(s) ? "" : s.Length > MaxId ? "" : s;

    private static string Text(string? s)
    {
        if (string.IsNullOrEmpty(s)) return "";
        if (s.Length > MaxText) s = s[..MaxText];
        return Plain(s);
    }

    /// <summary>
    /// Adaptive Cards draw a TextBlock's text as Markdown, so a subject such as
    /// "[Your invoice](https://…)" showed as a link to wherever the sender
    /// chose. A word joiner between "]" and "(" leaves the text as it reads
    /// but no longer a link; the rest of Markdown (bold, lists) can't lead
    /// anywhere. Adaptive Cards templating's "${" is broken the same way, so
    /// mail can't name the card's other data.
    /// </summary>
    public static string Plain(string s) =>
        string.IsNullOrEmpty(s)
            ? s
            : s.Replace("](", "]\u2060(", StringComparison.Ordinal)
               .Replace("${", "$\u2060{", StringComparison.Ordinal);
}
