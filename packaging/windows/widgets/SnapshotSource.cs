namespace Picacho.Widgets;

/// <summary>Where Picacho writes widget-snapshot.json on Windows.</summary>
internal static class SnapshotLocation
{
    public const string FileName = "widget-snapshot.json";

    /// <summary>
    /// Picacho's data folder, as manage::paths::default_data_dir() finds it
    /// on Windows: PICACHO_DATA_DIR, else data in PICACHO_HOME, else
    /// %LOCALAPPDATA%\Picacho\data. A relative path in either variable
    /// is ignored, as it would depend on the folder the board started us in.
    /// </summary>
    public static string Directory()
    {
        var custom = Environment.GetEnvironmentVariable("PICACHO_DATA_DIR");
        if (IsUsable(custom)) return custom!;
        var home = Environment.GetEnvironmentVariable("PICACHO_HOME");
        if (!IsUsable(home))
        {
            var local = Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
            home = Path.Combine(local, "Picacho");
        }
        return Path.Combine(home!, "data");
    }

    private static bool IsUsable(string? path) =>
        !string.IsNullOrWhiteSpace(path) && Path.IsPathFullyQualified(path) && path.IndexOfAny(Path.GetInvalidPathChars()) < 0;
}

/// <summary>
/// The newest snapshot, read again only when the file changed (its size or
/// time). A file that can't be read or parsed (being replaced, damaged)
/// leaves the last good snapshot in place, so the widgets don't flash empty.
/// </summary>
internal sealed class SnapshotSource
{
    private readonly object _gate = new();
    private WidgetSnapshot _current = new();
    private long _length = -1;
    private DateTime _writtenUtc = DateTime.MinValue;

    public SnapshotSource(string directory)
    {
        Path = System.IO.Path.Combine(directory, SnapshotLocation.FileName);
    }

    /// <summary>The snapshot file's path.</summary>
    public string Path { get; }

    /// <summary>The newest snapshot (an empty one before Picacho wrote any).</summary>
    public WidgetSnapshot Current()
    {
        lock (_gate)
        {
            FileInfo info;
            try
            {
                info = new FileInfo(Path);
                if (!info.Exists)
                {
                    // Gone (Picacho's data removed): nothing to show.
                    if (_length != -1)
                    {
                        _current = new WidgetSnapshot();
                        _length = -1;
                        _writtenUtc = DateTime.MinValue;
                        L.Use("");
                    }
                    return _current;
                }
                if (info.Length == _length && info.LastWriteTimeUtc == _writtenUtc) return _current;
            }
            catch (Exception e) when (e is IOException or UnauthorizedAccessException or ArgumentException or NotSupportedException)
            {
                return _current;
            }

            var bytes = Read(Path);
            var snap = bytes == null ? null : SnapshotReader.Parse(bytes);
            // Not kept as read, so the next look tries again.
            if (snap == null) return _current;
            _current = snap;
            _length = info.Length;
            _writtenUtc = info.LastWriteTimeUtc;
            // The widgets' words and dates in the language Picacho shows.
            L.Use(snap.Language);
            return snap;
        }
    }

    /// <summary>The file's bytes, or null when it can't be read whole or is too large.</summary>
    private static byte[]? Read(string path)
    {
        try
        {
            using var stream = new FileStream(path, FileMode.Open, FileAccess.Read,
                FileShare.ReadWrite | FileShare.Delete, bufferSize: 1, FileOptions.SequentialScan);
            var length = stream.Length;
            if (length <= 0 || length > SnapshotReader.MaxBytes) return null;
            var buffer = new byte[length];
            stream.ReadExactly(buffer);
            return buffer;
        }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException or EndOfStreamException)
        {
            return null;
        }
    }
}
