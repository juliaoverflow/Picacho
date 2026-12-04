using System.Globalization;
using System.Text;
using System.Text.Json;
using System.Text.RegularExpressions;

namespace Picacho.Widgets.Tests;

/// <summary>Runs every test; exits 1 if any fails.</summary>
internal static partial class Program
{
    private static int _passed;
    private static int _failed;

    private static int Main()
    {
        CultureInfo.CurrentCulture = CultureInfo.InvariantCulture;
        CultureInfo.CurrentUICulture = CultureInfo.GetCultureInfo("en-US");
        L.Use("en-US");

        Test("a widget's state reads this version's JSON and earlier versions' account id", StateParses);
        Test("unreadable or hostile state is the default", StateRejects);
        Test("a customization card's inputs set the state", StateFromInputs);
        Test("the snapshot is read with nulls, bounds and plain text", SnapshotParses);
        Test("a snapshot that isn't one is refused", SnapshotRejects);
        Test("the Inbox widget set to one account shows its mail, count and links", InboxPerAccount);
        Test("the Inbox widget lists unread mail alone when asked", InboxUnreadOnly);
        Test("All Accounts is the workspace's accounts", AllAccountsIsTheWorkspaces);
        Test("the Unread Mail widget set to one account counts and previews its mail", UnreadPerAccount);
        Test("a widget set to an account that was removed shows All Accounts", RemovedAccount);
        Test("the account chip goes through every account and back", NextAccountCycles);
        Test("Packages and Receipts follow the account and the workspace", PackagesAndReceipts);
        Test("the customization card offers every account and unread mail for the Inbox", Customize);
        Test("Picacho's own words are used where it gave them", PicachosWords);
        Test("an event's video meeting is joined from the Calendar, https links only", MeetingsAreJoined);
        Test("every template's data is there", TemplatesHaveTheirData);
        Test("the snapshot file is read again only when it changes, keeping the last good one", SnapshotSourceFollowsTheFile);

        Console.WriteLine($"{_passed} passed, {_failed} failed");
        return _failed == 0 ? 0 : 1;
    }

    private static void Test(string name, Action body)
    {
        try
        {
            body();
            _passed++;
        }
#pragma warning disable CA1031 // A test runner reports every failure.
        catch (Exception e)
#pragma warning restore CA1031
        {
            _failed++;
            Console.WriteLine($"FAIL: {name}\n  {e.GetType().Name}: {e.Message}");
        }
    }

    private static void Equal<T>(T expected, T actual, string what)
    {
        if (!EqualityComparer<T>.Default.Equals(expected, actual))
        {
            throw new InvalidOperationException($"{what}: expected <{expected}>, got <{actual}>");
        }
    }

    private static void True(bool condition, string what)
    {
        if (!condition) throw new InvalidOperationException(what);
    }

    private static WidgetSnapshot Snapshot(string json) =>
        SnapshotReader.Parse(Encoding.UTF8.GetBytes(json)) ?? throw new InvalidOperationException("not parsed");

    /// <summary>Two accounts (Work, Home) and a third the workspace leaves out (Side).</summary>
    private const string Sample = """
    {
      "version": 2,
      "total_unread": 3,
      "workspace": "",
      "accounts": [
        { "id": "work", "name": "Work", "email": "me@work.example", "unread": 2, "packages": 4, "receipts": 1, "shown": true },
        { "id": "home", "name": "Home", "email": "me@home.example", "unread": 1, "packages": 1, "receipts": 2, "shown": true },
        { "id": "side", "name": "Side", "email": "me@side.example", "unread": 7, "packages": 9, "receipts": 9, "shown": false }
      ],
      "messages": [
        { "id": "s1", "account_id": "side", "sender": "Sid", "subject": "Side news", "snippet": "", "date": 1700000900, "unread": true },
        { "id": "h1", "account_id": "home", "sender": "Ana", "subject": "Dinner", "snippet": "At 7", "date": 1700000800, "unread": false },
        { "id": "w1", "account_id": "work", "sender": "Bo", "subject": "Plan", "snippet": "Deck", "date": 1700000700, "unread": true },
        { "id": "w2", "account_id": "work", "sender": "Cy", "subject": "Lunch?", "snippet": "", "date": 1700000600, "unread": false },
        { "id": "w3", "account_id": "work", "sender": "Di", "subject": "Old", "snippet": "", "date": 1700000500, "unread": true },
        { "id": "h2", "account_id": "home", "sender": "Ed", "subject": "Hi", "snippet": "", "date": 1700000400, "unread": true }
      ],
      "events": [
        { "title": "Standup", "location": "Room 1", "start": 4102444800, "end": 4102446600, "all_day": false }
      ],
      "packages": [
        { "title": "Shoes", "carrier": "UPS", "status": "In transit", "expected": "", "updated": 1700000000, "account_id": "work", "account_label": "Work", "mail_id": "p1" },
        { "title": "Book", "carrier": "", "status": "Delivered", "expected": "", "updated": 1700000000, "account_id": "side", "account_label": "Side", "mail_id": "p2" }
      ],
      "receipts": [
        { "merchant": "Shop", "amount": "$5.00", "refund": false, "order": "12", "date": 1700000000, "updated": 0, "account_id": "home", "account_label": "Home", "mail_id": "r1" }
      ],
      "labels": { "unread:2": "unread messages (Picacho)" },
      "language": "en-US"
    }
    """;

    private static void StateParses()
    {
        Equal(new WidgetState("work", false), WidgetState.Parse("work"), "an earlier version's account id");
        Equal(new WidgetState("work", true), WidgetState.Parse("""{"account":"work","unreadOnly":true}"""), "JSON");
        Equal(new WidgetState("", true), WidgetState.Parse("""{"unreadOnly":true}"""), "no account");
        var state = new WidgetState("a\"b{c}", true);
        Equal(state, WidgetState.Parse(state.Serialize()), "round trip");
        Equal(WidgetState.Default, WidgetState.Parse(WidgetState.Default.Serialize()), "default round trip");
    }

    private static void StateRejects()
    {
        Equal(WidgetState.Default, WidgetState.Parse(null), "null");
        Equal(WidgetState.Default, WidgetState.Parse("   "), "blank");
        Equal(WidgetState.Default, WidgetState.Parse("{not json"), "broken JSON");
        Equal(WidgetState.Default, WidgetState.Parse("[1,2]"), "not an object");
        Equal(WidgetState.Default, WidgetState.Parse(new string('x', WidgetState.MaxStateLength + 1)), "too long");
        Equal(WidgetState.Default, WidgetState.Parse("""{"account":42,"unreadOnly":"yes"}"""), "wrong types");
        Equal("", WidgetState.Parse("bad\u0001id").Account, "control characters");
        Equal("", WidgetState.Parse("{\"account\":\"" + new string('a', WidgetState.MaxAccountLength + 1) + "\"}").Account, "too long an id");
        Equal(WidgetState.Default, WidgetState.Parse(new string('[', 1000)), "deep nesting");
    }

    private static void StateFromInputs()
    {
        var current = new WidgetState("work", false);
        Equal(new WidgetState("home", true), WidgetState.FromInputs("""{"account":"home","unreadOnly":"true"}""", current, true), "inputs");
        Equal(new WidgetState("", false), WidgetState.FromInputs("""{"account":"","unreadOnly":"false"}""", current, true), "All Accounts");
        Equal(new WidgetState("home", false), WidgetState.FromInputs("""{"account":"home","unreadOnly":"true"}""", current, false), "no unread-only for other widgets");
        Equal(current, WidgetState.FromInputs("{broken", current, true), "broken inputs");
        Equal(current, WidgetState.FromInputs("", current, true), "no inputs");
        Equal(new WidgetState("work", true), WidgetState.FromInputs("""{"unreadOnly":true}""", current, true), "account left out");
    }

    private static void SnapshotParses()
    {
        var snap = Snapshot("""
        { "accounts": null, "messages": [ null, { "id": "m", "account_id": "a", "sender": null,
          "subject": "[Pay now](https://evil.example) ${badgeText}", "date": 1, "unread": true } ],
          "total_unread": -4, "labels": { "x": null, "y": "ok" } }
        """);
        Equal(0, snap.Accounts.Count, "null accounts");
        Equal(1, snap.Messages.Count, "null rows dropped");
        Equal("", snap.Messages[0].Sender, "null text");
        True(!snap.Messages[0].Subject.Contains("](", StringComparison.Ordinal), "Markdown links broken: " + snap.Messages[0].Subject);
        True(!snap.Messages[0].Subject.Contains("${", StringComparison.Ordinal), "template expressions broken");
        Equal(0, snap.TotalUnread, "negative count");
        Equal("ok", snap.Label("y"), "labels kept");
        Equal(null, snap.Label("x"), "null label dropped");
        True(snap.Shown("anyone"), "an account not listed is shown");

        var big = new StringBuilder("{\"messages\":[");
        for (var i = 0; i < 5000; i++) big.Append(i == 0 ? "" : ",").Append("{\"id\":\"").Append(i).Append("\",\"subject\":\"").Append(new string('s', 1100)).Append("\"}");
        big.Append("]}");
        var capped = Snapshot(big.ToString());
        True(capped.Messages.Count <= 4096, $"rows capped: {capped.Messages.Count}");
        True(capped.Messages[0].Subject.Length <= 1024, "text capped");
    }

    private static void SnapshotRejects()
    {
        Equal(null, SnapshotReader.Parse(Encoding.UTF8.GetBytes("not json")), "not JSON");
        Equal(null, SnapshotReader.Parse(Encoding.UTF8.GetBytes("""{"accounts": 5}""")), "wrong types");
        Equal(null, SnapshotReader.Parse(ReadOnlySpan<byte>.Empty), "empty");
        Equal(null, SnapshotReader.Parse(new byte[SnapshotReader.MaxBytes + 1]), "too large");
        var deep = new string('[', 100) + new string(']', 100);
        Equal(null, SnapshotReader.Parse(Encoding.UTF8.GetBytes("{\"labels\":" + deep + "}")), "too deep");
    }

    private static void InboxPerAccount()
    {
        var snap = Snapshot(Sample);
        var card = Cards.Inbox(snap, CardSize.Large, new WidgetState("work", false));
        Equal("w1,w2,w3", string.Join(",", card.Messages.Select(m => m.Url[(m.Url.LastIndexOf('=') + 1)..])), "Work's mail");
        Equal(2, card.UnreadCount, "Work's unread");
        Equal("Work", card.AccountLabel, "chip");
        Equal("Inbox", card.Title, "title, with several accounts");
        True(card.HasMultipleAccounts, "several accounts");
        Equal("picacho://widget/inbox?account=work", card.InboxUrl, "opens Work's inbox");
        Equal("picacho://widget/compose?account=work", card.ComposeUrl, "writes from Work");
        Equal("picacho://widget/message?account=work&id=w1", card.Messages[0].Url, "a message's link");

        var small = Cards.Inbox(snap, CardSize.Small, new WidgetState("work", false));
        Equal(2, small.Messages.Count, "a small widget's rows");
        Equal("", small.Messages[0].Snippet, "no snippets when small");

        var spaced = Cards.Inbox(Snapshot(Sample.Replace("\"work\"", "\"a b&c\"", StringComparison.Ordinal)), CardSize.Medium, new WidgetState("a b&c", false));
        Equal("picacho://widget/inbox?account=a%20b%26c", spaced.InboxUrl, "an account id escaped");
    }

    private static void InboxUnreadOnly()
    {
        var snap = Snapshot(Sample);
        var work = Cards.Inbox(snap, CardSize.Large, new WidgetState("work", true));
        Equal("w1,w3", string.Join(",", work.Messages.Select(m => m.Url[(m.Url.LastIndexOf('=') + 1)..])), "Work's unread");
        Equal("Inbox · Unread", work.Title, "title");
        var all = Cards.Inbox(snap, CardSize.Large, new WidgetState("", true));
        Equal("w1,w3,h2", string.Join(",", all.Messages.Select(m => m.Url[(m.Url.LastIndexOf('=') + 1)..])), "All Accounts' unread, the workspace's");
        var none = Cards.Inbox(Snapshot(Sample.Replace("\"unread\": true", "\"unread\": false", StringComparison.Ordinal)), CardSize.Large, new WidgetState("work", true));
        True(!none.HasMessages, "nothing unread");
        Equal("No unread messages", none.EmptyText, "empty text");
    }

    private static void AllAccountsIsTheWorkspaces()
    {
        var snap = Snapshot(Sample.Replace("\"workspace\": \"\"", "\"workspace\": \"Office\"", StringComparison.Ordinal));
        var card = Cards.Inbox(snap, CardSize.Large, WidgetState.Default);
        True(card.Messages.All(m => !m.Url.Contains("account=side", StringComparison.Ordinal)), "Side is left out");
        Equal(5, card.Messages.Count, "the workspace's mail");
        Equal(3, card.UnreadCount, "Picacho's count");
        Equal("Office", card.AccountLabel, "named for the workspace");
        Equal("picacho://widget/inbox", card.InboxUrl, "All Accounts' inbox");

        var noWorkspace = Cards.Inbox(Snapshot(Sample), CardSize.Large, WidgetState.Default);
        Equal("All Inboxes", noWorkspace.AccountLabel, "All Inboxes");

        var one = Snapshot(Sample.Replace("\"shown\": true }", "\"shown\": false }", StringComparison.Ordinal)
            .Replace("{ \"id\": \"work\", \"name\": \"Work\", \"email\": \"me@work.example\", \"unread\": 2, \"packages\": 4, \"receipts\": 1, \"shown\": false }",
                     "{ \"id\": \"work\", \"name\": \"Work\", \"email\": \"me@work.example\", \"unread\": 2, \"packages\": 4, \"receipts\": 1, \"shown\": true }", StringComparison.Ordinal));
        Equal("Work", Cards.InboxLabel(one, ""), "the only account shown");

        var single = Snapshot("""{ "accounts": [ { "id": "a", "name": "", "email": "solo@example.com", "unread": 0 } ] }""");
        var singleCard = Cards.Inbox(single, CardSize.Medium, WidgetState.Default);
        Equal("solo@example.com", singleCard.Title, "one account's title is its address");
        True(!singleCard.HasMultipleAccounts, "no chip");
        Equal("No messages in Inbox", singleCard.EmptyText, "empty");
        Equal("Open Picacho to add an account", Cards.Inbox(new WidgetSnapshot(), CardSize.Medium, WidgetState.Default).EmptyText, "no accounts");
    }

    private static void UnreadPerAccount()
    {
        var snap = Snapshot(Sample);
        var home = Cards.Unread(snap, new WidgetState("home", false));
        Equal(1, home.UnreadCount, "Home's unread");
        Equal("Home", home.AccountLabel, "label");
        Equal("Ed", home.LatestSender, "Home's latest unread");
        Equal("picacho://widget/message?account=home&id=h2", home.LatestUrl, "its link");
        Equal("picacho://widget/inbox?account=home", home.InboxUrl, "opens Home's inbox");
        Equal("unread message", home.Subtitle, "one");

        var work = Cards.Unread(snap, new WidgetState("work", false));
        Equal("unread messages (Picacho)", work.Subtitle, "Picacho's words for the count");
        var all = Cards.Unread(snap, WidgetState.Default);
        Equal("Bo", all.LatestSender, "All Accounts' latest unread, not Side's");
        Equal("3", all.UnreadText, "count");

        var caughtUp = Cards.Unread(Snapshot(Sample.Replace("\"unread\": 1,", "\"unread\": 0,", StringComparison.Ordinal)), new WidgetState("home", false));
        Equal("All caught up", caughtUp.Subtitle, "nothing unread");
        var lots = Cards.Unread(Snapshot("""{ "total_unread": 12345, "accounts": [] }"""), WidgetState.Default);
        Equal("999+", lots.UnreadText, "a large count");
    }

    private static void RemovedAccount()
    {
        var snap = Snapshot(Sample);
        var gone = new WidgetState("removed", true);
        Equal("", Cards.Scope(snap, gone), "scope");
        var card = Cards.Inbox(snap, CardSize.Large, gone);
        Equal("picacho://widget/inbox", card.InboxUrl, "All Accounts' inbox");
        Equal(3, card.UnreadCount, "All Accounts' count");
        Equal("", Cards.Customize(snap, Cards.InboxDefinition, gone).Account, "customization selects All Accounts");
    }

    private static void NextAccountCycles()
    {
        var snap = Snapshot(Sample);
        Equal("work", Cards.NextAccount(snap, ""), "first");
        Equal("home", Cards.NextAccount(snap, "work"), "second");
        Equal("side", Cards.NextAccount(snap, "home"), "third");
        Equal("", Cards.NextAccount(snap, "side"), "back to All Accounts");
        Equal("work", Cards.NextAccount(snap, "removed"), "from an account no longer listed");
        Equal("", Cards.NextAccount(Snapshot("""{ "accounts": [ { "id": "a" } ] }"""), ""), "one account: nothing to cycle");
    }

    private static void PackagesAndReceipts()
    {
        var snap = Snapshot(Sample);
        var all = Cards.Packages(snap, CardSize.Large, WidgetState.Default);
        Equal(1, all.Packages.Count, "Side's left out of All Accounts");
        Equal("View all 5", all.ViewAllText, "the workspace's total");
        True(all.Packages[0].Detail.EndsWith("Work", StringComparison.Ordinal), "account named: " + all.Packages[0].Detail);
        var side = Cards.Packages(snap, CardSize.Large, new WidgetState("side", false));
        Equal("Book", side.Packages[0].Title, "Side's");
        Equal("View all 9", side.ViewAllText, "Side's total");
        Equal("picacho://widget/packages?account=side", side.PackagesUrl, "Side's packages");
        var receipts = Cards.Receipts(snap, CardSize.Medium, new WidgetState("home", false));
        Equal("Shop", receipts.Receipts[0].Merchant, "Home's receipt");
        Equal("Order 12", receipts.Receipts[0].Detail.Split(" · ")[0], "order");
        Equal("View all 2", receipts.ViewAllText, "Home's total");
    }

    private static void Customize()
    {
        var snap = Snapshot(Sample);
        var card = Cards.Customize(snap, Cards.InboxDefinition, new WidgetState("home", true));
        Equal("home", card.Account, "selected");
        Equal("true", card.UnreadOnly, "unread only");
        True(card.HasUnreadOnly, "the Inbox offers unread only");
        Equal(4, card.Choices.Count, "All Accounts and three accounts");
        Equal("", card.Choices[0].Value, "All Accounts first");
        Equal("All Inboxes", card.Choices[0].Title, "named");
        Equal("Work (me@work.example)", card.Choices[1].Title, "name and address");
        var unread = Cards.Customize(snap, Cards.UnreadDefinition, new WidgetState("home", true));
        True(!unread.HasUnreadOnly, "no unread only for Unread Mail");
        Equal("false", unread.UnreadOnly, "off");
        var (template, _) = Cards.Render(snap, Cards.InboxDefinition, CardSize.Medium, WidgetState.Default, customizing: true);
        Equal("customize.json", template, "customizing");
        (template, _) = Cards.Render(snap, Cards.CalendarDefinition, CardSize.Medium, WidgetState.Default, customizing: true);
        Equal("calendar.json", template, "the Calendar has nothing to customize");
    }

    private static void PicachosWords()
    {
        var snap = Snapshot("""
        { "accounts": [ { "id": "a", "name": "A", "email": "a@x" }, { "id": "b", "name": "B", "email": "b@x" } ],
          "labels": { "inbox": "Posteingang", "title-unread": "%1 · Ungelesen", "account-name": "%1 <%2>", "all-inboxes": "Alle" } }
        """);
        Equal("Posteingang · Ungelesen", Cards.Inbox(snap, CardSize.Medium, new WidgetState("", true)).Title, "title");
        var custom = Cards.Customize(snap, Cards.InboxDefinition, WidgetState.Default);
        Equal("Alle", custom.Choices[0].Title, "All Inboxes");
        Equal("A <a@x>", custom.Choices[1].Title, "an account");
    }

    private static void MeetingsAreJoined()
    {
        var snap = Snapshot("""
        { "events": [
            { "title": "Standup", "start": 4102444800, "end": 4102446600, "join_url": "https://zoom.us/j/555?pwd=q" },
            { "title": "Lunch", "start": 4102448400, "end": 4102452000 },
            { "title": "Odd", "start": 4102455600, "end": 4102459200, "join_url": "javascript:alert(1)" }
          ],
          "labels": { "join": "Beitreten" } }
        """);
        var card = Cards.Calendar(snap, CardSize.Medium);
        Equal("https://zoom.us/j/555?pwd=q", card.Events[0].JoinUrl, "the meeting");
        Equal("Beitreten", card.Events[0].JoinText, "Picacho's word");
        Equal("", card.Events[1].JoinUrl, "no meeting");
        Equal("", card.Events[2].JoinUrl, "not a web link");
        Equal("", Cards.Calendar(snap, CardSize.Small).Events[0].JoinUrl, "no room on a small card");
    }

    [GeneratedRegex(@"\$\{([^}]*)\}")]
    private static partial Regex Expression();

    [GeneratedRegex(@"'[^']*'")]
    private static partial Regex Quoted();

    [GeneratedRegex(@"[A-Za-z_][A-Za-z0-9_]*")]
    private static partial Regex Identifier();

    private static void TemplatesHaveTheirData()
    {
        var snap = Snapshot(Sample);
        var dir = Path.Combine(AppContext.BaseDirectory, "Templates");
        var rendered = new List<(string Template, string Data)>();
        foreach (var def in new[] { Cards.InboxDefinition, Cards.UnreadDefinition, Cards.CalendarDefinition, Cards.PackagesDefinition, Cards.ReceiptsDefinition })
        {
            rendered.Add(Cards.Render(snap, def, CardSize.Large, WidgetState.Default, customizing: false));
            rendered.Add(Cards.Render(snap, def, CardSize.Large, new WidgetState("work", true), customizing: true));
        }
        var known = new HashSet<string>(StringComparer.Ordinal) { "if", "true", "false", "json" };
        var seen = new HashSet<string>(StringComparer.Ordinal);
        foreach (var (template, data) in rendered)
        {
            var text = File.ReadAllText(Path.Combine(dir, template));
            using (JsonDocument.Parse(text)) { }
            var names = new HashSet<string>(StringComparer.Ordinal);
            using (var doc = JsonDocument.Parse(data)) Collect(doc.RootElement, names);
            foreach (Match m in Expression().Matches(text))
            {
                var expression = Quoted().Replace(m.Groups[1].Value, "");
                foreach (Match id in Identifier().Matches(expression))
                {
                    if (known.Contains(id.Value)) continue;
                    True(names.Contains(id.Value), $"{template} uses {id.Value}, which its data lacks");
                }
            }
            seen.Add(template);
        }
        foreach (var file in Directory.GetFiles(dir, "*.json"))
        {
            True(seen.Contains(Path.GetFileName(file)), $"{Path.GetFileName(file)} is never drawn");
        }
    }

    private static void Collect(JsonElement element, HashSet<string> names)
    {
        switch (element.ValueKind)
        {
            case JsonValueKind.Object:
                foreach (var p in element.EnumerateObject())
                {
                    names.Add(p.Name);
                    Collect(p.Value, names);
                }
                break;
            case JsonValueKind.Array:
                foreach (var item in element.EnumerateArray()) Collect(item, names);
                break;
        }
    }

    private static void SnapshotSourceFollowsTheFile()
    {
        var dir = Path.Combine(Path.GetTempPath(), "picacho-widgets-tests-" + Guid.NewGuid().ToString("N"));
        Directory.CreateDirectory(dir);
        try
        {
            var source = new SnapshotSource(dir);
            Equal(0, source.Current().Accounts.Count, "nothing before Picacho writes");
            var path = Path.Combine(dir, SnapshotLocation.FileName);
            File.WriteAllText(path, Sample);
            var first = source.Current();
            Equal(3, first.Accounts.Count, "read");
            True(ReferenceEquals(first, source.Current()), "not read again while unchanged");

            // Being written (or damaged): the last good one stays.
            File.WriteAllText(path, "{\"accounts\": [");
            File.SetLastWriteTimeUtc(path, DateTime.UtcNow.AddMinutes(1));
            True(ReferenceEquals(first, source.Current()), "kept the last good snapshot");

            File.WriteAllText(path, """{ "accounts": [ { "id": "only" } ] }""");
            File.SetLastWriteTimeUtc(path, DateTime.UtcNow.AddMinutes(2));
            Equal("only", source.Current().Accounts[0].Id, "read again when changed");

            File.Delete(path);
            Equal(0, source.Current().Accounts.Count, "gone: nothing to show");
        }
        finally
        {
            Directory.Delete(dir, recursive: true);
        }
    }
}
