using System.Text.Json;

namespace Picacho.Widgets;

/// <summary>
/// What one widget on the board is set to: the account it shows (empty for
/// All Accounts, which is the workspace's) and, for the Inbox widget,
/// whether it lists unread mail alone. Kept by the Widgets Board as the
/// widget's custom state (<see cref="Serialize"/>), so it outlives the
/// provider's process.
/// </summary>
internal sealed record WidgetState(string Account, bool UnreadOnly)
{
    /// <summary>Longest custom state read; anything longer is not ours.</summary>
    public const int MaxStateLength = 2048;

    /// <summary>Longest account id kept (Picacho's are UUIDs or addresses).</summary>
    public const int MaxAccountLength = 320;

    public static readonly WidgetState Default = new("", false);

    /// <summary>
    /// The state kept as <paramref name="customState"/>: this version's JSON
    /// object, or an account id alone, as earlier versions kept it. Anything
    /// unreadable is the default (All Accounts, every message).
    /// </summary>
    public static WidgetState Parse(string? customState)
    {
        if (string.IsNullOrWhiteSpace(customState) || customState.Length > MaxStateLength)
        {
            return Default;
        }
        var text = customState.Trim();
        // JSON that isn't an object isn't ours either.
        if (text.StartsWith('[') || text.StartsWith('"')) return Default;
        if (!text.StartsWith('{'))
        {
            return new WidgetState(CleanAccount(text), false);
        }
        try
        {
            using var doc = JsonDocument.Parse(text, new JsonDocumentOptions { MaxDepth = 4 });
            if (doc.RootElement.ValueKind != JsonValueKind.Object) return Default;
            var account = doc.RootElement.TryGetProperty("account", out var a) && a.ValueKind == JsonValueKind.String
                ? CleanAccount(a.GetString())
                : "";
            var unreadOnly = doc.RootElement.TryGetProperty("unreadOnly", out var u) && u.ValueKind == JsonValueKind.True;
            return new WidgetState(account, unreadOnly);
        }
        catch (JsonException)
        {
            return Default;
        }
    }

    /// <summary>The custom state to keep for this state.</summary>
    public string Serialize() =>
        JsonSerializer.Serialize(new StoredState(Account, UnreadOnly), StoredStateContext.Default.StoredState);

    /// <summary>
    /// An account id as given by the board or a customization card: trimmed,
    /// and empty (All Accounts) when too long or holding control characters,
    /// which no account id of Picacho's has.
    /// </summary>
    public static string CleanAccount(string? id)
    {
        if (string.IsNullOrWhiteSpace(id)) return "";
        var trimmed = id.Trim();
        if (trimmed.Length > MaxAccountLength) return "";
        foreach (var c in trimmed)
        {
            if (char.IsControl(c)) return "";
        }
        return trimmed;
    }

    /// <summary>
    /// The state a customization card's inputs choose (the board's JSON of
    /// input ids and their values), keeping <paramref name="current"/>'s
    /// values for anything left out. Unreadable input keeps the current state.
    /// </summary>
    public static WidgetState FromInputs(string? inputs, WidgetState current, bool hasUnreadOnly)
    {
        if (string.IsNullOrWhiteSpace(inputs) || inputs.Length > MaxStateLength) return current;
        try
        {
            using var doc = JsonDocument.Parse(inputs, new JsonDocumentOptions { MaxDepth = 4 });
            if (doc.RootElement.ValueKind != JsonValueKind.Object) return current;
            var account = current.Account;
            if (doc.RootElement.TryGetProperty("account", out var a) && a.ValueKind == JsonValueKind.String)
            {
                account = CleanAccount(a.GetString());
            }
            var unreadOnly = current.UnreadOnly;
            if (hasUnreadOnly && doc.RootElement.TryGetProperty("unreadOnly", out var u))
            {
                unreadOnly = u.ValueKind switch
                {
                    JsonValueKind.True => true,
                    JsonValueKind.False => false,
                    JsonValueKind.String => string.Equals(u.GetString(), "true", StringComparison.OrdinalIgnoreCase),
                    _ => unreadOnly
                };
            }
            return new WidgetState(account, hasUnreadOnly && unreadOnly);
        }
        catch (JsonException)
        {
            return current;
        }
    }
}

/// <summary>The JSON a <see cref="WidgetState"/> is kept as.</summary>
internal sealed record StoredState(
    [property: System.Text.Json.Serialization.JsonPropertyName("account")] string Account,
    [property: System.Text.Json.Serialization.JsonPropertyName("unreadOnly")] bool UnreadOnly);

[System.Text.Json.Serialization.JsonSerializable(typeof(StoredState))]
internal sealed partial class StoredStateContext : System.Text.Json.Serialization.JsonSerializerContext;
