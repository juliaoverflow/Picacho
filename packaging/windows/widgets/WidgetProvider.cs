using System.Collections.Concurrent;
using System.Runtime.InteropServices;
using Microsoft.Windows.Widgets;
using Microsoft.Windows.Widgets.Providers;

namespace Picacho.Widgets;

/// <summary>
/// Windows 11 Widgets Board provider for Picacho: renders Adaptive Cards for
/// Inbox, Unread Mail, Calendar, Packages and Receipts from Picacho's
/// widget-snapshot.json (<see cref="Cards"/>), and follows the file as
/// Picacho writes it again. The Inbox, Unread Mail, Packages and Receipts
/// widgets can each be set to one account (the account chip, or the
/// widget's Customize), and the Inbox to unread mail alone.
/// </summary>
[ComVisible(true)]
[Guid("7F3E2D4A-8C19-4B5E-9A1D-2E6F4C8B3A50")]
public sealed class WidgetProvider : IWidgetProvider, IWidgetProvider2
{
    /// <summary>How long after the snapshot changes the widgets are drawn again (one write raises several events).</summary>
    private const int SettleMilliseconds = 300;

    private static readonly ConcurrentDictionary<string, Entry> Widgets = new(StringComparer.Ordinal);
    private static readonly ConcurrentDictionary<string, string> Templates = new(StringComparer.Ordinal);
    private static readonly SnapshotSource Snapshots = new(SnapshotLocation.Directory());
    private static readonly object WatchGate = new();
    // One redraw at a time, each of the widget's newest state: a redraw of
    // the snapshot's racing a tap's would otherwise leave the older state
    // drawn, and kept by the board as the widget's custom state.
    private static readonly object RenderGate = new();
    private static readonly Timer Settle = new(_ => RenderAll(), null, Timeout.Infinite, Timeout.Infinite);
    private static FileSystemWatcher? _watcher;
    private static long _nextWatchAttempt;

    public WidgetProvider()
    {
        EnsureWatcher();
        RecoverRunningWidgets();
    }

    public void CreateWidget(WidgetContext widgetContext)
    {
        var entry = new Entry(widgetContext.Id, widgetContext.DefinitionId, SizeOf(widgetContext.Size),
            WidgetState.Default, Active: true, Customizing: false);
        Widgets[entry.Id] = entry;
        Render(entry.Id);
    }

    public void DeleteWidget(string widgetId, string customState)
    {
        Widgets.TryRemove(widgetId, out _);
    }

    public void OnActionInvoked(WidgetActionInvokedArgs actionInvokedArgs)
    {
        var context = actionInvokedArgs.WidgetContext;
        var entry = Known(context, actionInvokedArgs.CustomState);
        var verb = actionInvokedArgs.Verb ?? "";

        if (string.Equals(verb, Cards.CycleAccountVerb, StringComparison.OrdinalIgnoreCase))
        {
            if (!Cards.HasAccount(entry.DefinitionId)) return;
            var snap = Snapshots.Current();
            var next = Cards.NextAccount(snap, Cards.Scope(snap, entry.State));
            entry = entry with { State = entry.State with { Account = next } };
        }
        else if (string.Equals(verb, Cards.SaveCustomizationVerb, StringComparison.OrdinalIgnoreCase))
        {
            var state = WidgetState.FromInputs(actionInvokedArgs.Data, entry.State, Cards.HasUnreadOnly(entry.DefinitionId));
            entry = entry with { State = state, Customizing = false };
        }
        else if (string.Equals(verb, Cards.CancelCustomizationVerb, StringComparison.OrdinalIgnoreCase))
        {
            entry = entry with { Customizing = false };
        }
        else if (!string.Equals(verb, Cards.RefreshVerb, StringComparison.OrdinalIgnoreCase))
        {
            // Not a verb of ours.
            return;
        }

        Widgets[entry.Id] = entry;
        Render(entry.Id);
    }

    public void OnWidgetContextChanged(WidgetContextChangedArgs contextChangedArgs)
    {
        var context = contextChangedArgs.WidgetContext;
        var entry = Known(context, null) with { Size = SizeOf(context.Size), Active = context.IsActive };
        Widgets[entry.Id] = entry;
        Render(entry.Id);
    }

    public void Activate(WidgetContext widgetContext)
    {
        var entry = Known(widgetContext, null) with { Size = SizeOf(widgetContext.Size), Active = true };
        Widgets[entry.Id] = entry;
        Render(entry.Id);
    }

    public void Deactivate(string widgetId)
    {
        // Kept, with its settings; drawn again (from the newest snapshot)
        // when the board shows it, as itself: a customization left open
        // (neither saved nor cancelled) is let go. One this process doesn't
        // know introduces itself again through Activate.
        if (Widgets.TryGetValue(widgetId, out var entry))
        {
            Widgets.TryUpdate(widgetId, entry with { Active = false, Customizing = false }, entry);
        }
    }

    public void OnCustomizationRequested(WidgetCustomizationRequestedArgs customizationRequestedArgs)
    {
        var context = customizationRequestedArgs.WidgetContext;
        var entry = Known(context, customizationRequestedArgs.CustomState);
        if (!Cards.HasAccount(entry.DefinitionId)) return;
        entry = entry with { Customizing = true, Active = true };
        Widgets[entry.Id] = entry;
        Render(entry.Id);
    }

    /// <summary>
    /// The widget as last known, or as the board describes it (its kept
    /// state, <paramref name="customState"/>), for a widget this process
    /// hasn't seen yet.
    /// </summary>
    private static Entry Known(WidgetContext context, string? customState)
    {
        if (Widgets.TryGetValue(context.Id, out var found))
        {
            return found;
        }
        var state = customState != null ? WidgetState.Parse(customState) : StateFromBoard(context.Id);
        return new Entry(context.Id, context.DefinitionId, SizeOf(context.Size), state,
            Active: context.IsActive, Customizing: false);
    }

    /// <summary>The kept state of a widget this process hasn't drawn yet, from the board.</summary>
    private static WidgetState StateFromBoard(string id)
    {
        try
        {
            var info = WidgetManager.GetDefault().GetWidgetInfo(id);
            return WidgetState.Parse(info?.CustomState);
        }
        catch (COMException)
        {
            return WidgetState.Default;
        }
    }

    private static void RecoverRunningWidgets()
    {
        try
        {
            foreach (var w in WidgetManager.GetDefault().GetWidgetInfos())
            {
                var ctx = w.WidgetContext;
                Widgets[ctx.Id] = new Entry(ctx.Id, ctx.DefinitionId, SizeOf(ctx.Size),
                    WidgetState.Parse(w.CustomState), Active: ctx.IsActive, Customizing: false);
            }
        }
        catch (COMException)
        {
            // The board may not be ready yet; widgets introduce themselves
            // again through Activate and CreateWidget.
        }
    }

    private static CardSize SizeOf(WidgetSize size) => size switch
    {
        WidgetSize.Small => CardSize.Small,
        WidgetSize.Large => CardSize.Large,
        _ => CardSize.Medium
    };

    /// <summary>
    /// Follows widget-snapshot.json. Picacho replaces it with a rename,
    /// which raises several events: they're settled into one redraw.
    /// Picacho's data folder may not exist yet (Picacho never opened); it is
    /// looked for again, at most twice a minute, as widgets are drawn.
    /// </summary>
    private static void EnsureWatcher()
    {
        if (Volatile.Read(ref _watcher) != null) return;
        var now = Environment.TickCount64;
        if (now < Interlocked.Read(ref _nextWatchAttempt)) return;
        lock (WatchGate)
        {
            if (_watcher != null) return;
            Interlocked.Exchange(ref _nextWatchAttempt, now + 30_000);
            var dir = Path.GetDirectoryName(Snapshots.Path);
            if (string.IsNullOrEmpty(dir) || !Directory.Exists(dir)) return;
            try
            {
                var watcher = new FileSystemWatcher(dir, Path.GetFileName(Snapshots.Path))
                {
                    NotifyFilter = NotifyFilters.LastWrite | NotifyFilters.FileName | NotifyFilters.CreationTime | NotifyFilters.Size,
                    IncludeSubdirectories = false,
                    // Only one file is watched: the smallest buffer is plenty.
                    InternalBufferSize = 4096
                };
                FileSystemEventHandler changed = (_, _) => Settle.Change(SettleMilliseconds, Timeout.Infinite);
                watcher.Changed += changed;
                watcher.Created += changed;
                watcher.Deleted += changed;
                watcher.Renamed += (_, _) => Settle.Change(SettleMilliseconds, Timeout.Infinite);
                // Events lost (an overflow): read the file again anyway.
                watcher.Error += (_, _) => Settle.Change(SettleMilliseconds, Timeout.Infinite);
                watcher.EnableRaisingEvents = true;
                Volatile.Write(ref _watcher, watcher);
            }
            catch (Exception e) when (e is IOException or ArgumentException or UnauthorizedAccessException or PlatformNotSupportedException)
            {
                // Refresh, Activate and the next attempt still read the snapshot.
            }
        }
    }

    /// <summary>Draws every widget the board shows (and any being customized) again.</summary>
    private static void RenderAll()
    {
        try
        {
            foreach (var entry in Widgets.Values)
            {
                if (entry.Active || entry.Customizing) Render(entry.Id);
            }
        }
        catch (Exception e) when (e is COMException or IOException or InvalidOperationException or ArgumentException)
        {
            // A timer's thread: never let a failed redraw end the process.
        }
    }

    /// <summary>Draws widget <paramref name="id"/> as it now is (if still on the board).</summary>
    private static void Render(string id)
    {
        EnsureWatcher();
        lock (RenderGate)
        {
            if (!Widgets.TryGetValue(id, out var entry) || string.IsNullOrEmpty(entry.DefinitionId)) return;
            var snap = Snapshots.Current();
            var (templateName, data) = Cards.Render(snap, entry.DefinitionId, entry.Size, entry.State, entry.Customizing);
            var template = Template(templateName);
            if (template == null) return;

            try
            {
                var options = new WidgetUpdateRequestOptions(entry.Id)
                {
                    Template = template,
                    Data = data,
                    CustomState = entry.State.Serialize()
                };
                WidgetManager.GetDefault().UpdateWidget(options);
            }
            catch (Exception e) when (e is COMException or ArgumentException)
            {
                // The board went away (it restarts the provider when it's back),
                // or the widget was removed meanwhile.
            }
        }
    }

    /// <summary>An Adaptive Card template from Templates\, read once: they don't change while installed.</summary>
    private static string? Template(string name)
    {
        if (Templates.TryGetValue(name, out var cached)) return cached;
        var path = Path.Combine(AppContext.BaseDirectory, "Templates", name);
        try
        {
            var info = new FileInfo(path);
            if (!info.Exists || info.Length > 256 * 1024) return null;
            var text = File.ReadAllText(path);
            return Templates.GetOrAdd(name, text);
        }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException)
        {
            return null;
        }
    }

    /// <summary>A widget on the board, as this process knows it.</summary>
    private sealed record Entry(string Id, string DefinitionId, CardSize Size, WidgetState State, bool Active, bool Customizing);
}
