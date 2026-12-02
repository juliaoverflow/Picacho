using System.IO.Compression;
using System.Runtime.InteropServices;
using System.Xml;
using Windows.Foundation.Metadata;
using Windows.Management.Deployment;

namespace Picacho.Widgets;

/// <summary>
/// Registers and removes the widgets' sparse package (packaging with an
/// external location): PicachoWidgets.msix, beside this exe, holds only the
/// manifest, its strings and logos, and gives this folder's
/// PicachoWidgets.exe package identity, which the Widgets Board needs of a
/// provider. Picacho's MSI runs this after copying the files and before
/// removing them. It runs as the user (the MSI installs per user), never
/// elevated, and registers for that user alone.
/// </summary>
internal static class PackageRegistration
{
    public const string PackageFile = "PicachoWidgets.msix";

    /// <summary>The Windows App SDK runtime's framework package, beside the exe, installed if missing.</summary>
    public const string RuntimeFolder = "Runtime";

    /// <summary>The widgets' package name, should its file be missing on removal.</summary>
    private const string DefaultPackageName = "PinalTech.Picacho.Widgets";

    /// <summary>
    /// What an unsigned package's publisher carries for Windows 11 to install
    /// it unsigned (AddPackageOptions.AllowUnsigned): builds without a
    /// signing certificate make one (scripts\bundle-windows.ps1).
    /// </summary>
    private const string UnsignedPublisherOid = "OID.2.25.311729368913984317654407730594956997722=1";

    /// <summary>Largest manifest read from the package.</summary>
    private const int MaxManifestBytes = 1024 * 1024;

    private static readonly TimeSpan DeploymentTimeout = TimeSpan.FromMinutes(5);

    public static int Register()
    {
        using var log = Log.Open();
        try
        {
            // The Widgets Board is Windows 11's; Windows 10 has nothing to register with.
            if (!OperatingSystem.IsWindowsVersionAtLeast(10, 0, 22000))
            {
                log.Line($"Windows {Environment.OSVersion.Version} has no Widgets Board: nothing registered.");
                return 0;
            }
            var dir = AppContext.BaseDirectory;
            var packagePath = Path.Combine(dir, PackageFile);
            var identity = PackageIdentity.Read(packagePath);
            if (identity == null)
            {
                log.Line($"{packagePath} is missing or has no readable manifest.");
                return 2;
            }
            log.Line($"Registering {identity.Name} {identity.Version} ({identity.Architecture}) by {identity.Publisher} from {dir}");

            var manager = new PackageManager();
            // Another build of ours (signed after unsigned, another
            // architecture) is another package to Windows: two Picacho
            // providers would be on the board.
            foreach (var other in OurPackages(manager, identity.Name))
            {
                if (other.Id.Publisher == identity.Publisher && ArchitectureName(other.Id.Architecture) == identity.Architecture)
                {
                    continue;
                }
                log.Line($"Removing {other.Id.FullName}, an earlier build");
                Wait(manager.RemovePackageAsync(other.Id.FullName).AsTask(), log);
            }

            var options = new AddPackageOptions
            {
                ExternalLocationUri = new Uri(dir),
                ForceUpdateFromAnyVersion = true,
                ForceTargetAppShutdown = true
            };
            foreach (var dependency in identity.Dependencies)
            {
                if (Installed(manager, dependency, identity.Architecture))
                {
                    log.Line($"{dependency.Name} {dependency.MinVersion} or later is installed");
                    continue;
                }
                var runtime = Path.Combine(dir, RuntimeFolder, dependency.Name + ".msix");
                if (!File.Exists(runtime))
                {
                    log.Line($"{dependency.Name} isn't installed and {runtime} is missing: the widgets can't start.");
                    return 3;
                }
                log.Line($"Installing {dependency.Name} from {runtime}");
                options.DependencyPackageUris.Add(new Uri(runtime));
            }
            if (identity.Publisher.Contains(UnsignedPublisherOid, StringComparison.Ordinal))
            {
                if (!ApiInformation.IsPropertyPresent(typeof(AddPackageOptions).FullName, nameof(AddPackageOptions.AllowUnsigned)))
                {
                    log.Line("This Windows can't install unsigned packages: the widgets need a signed build.");
                    return 4;
                }
                options.AllowUnsigned = true;
            }

            var result = Wait(manager.AddPackageByUriAsync(new Uri(packagePath), options).AsTask(), log);
            if (result == null) return 5;
            if (result.ExtendedErrorCode != null)
            {
                log.Line($"Registration failed: 0x{result.ExtendedErrorCode.HResult:X8} {result.ErrorText}");
                return 5;
            }
            log.Line("Registered.");
            return 0;
        }
        catch (Exception e) when (e is COMException or IOException or UnauthorizedAccessException or UriFormatException or ArgumentException)
        {
            log.Line($"Registration failed: {e.GetType().Name} 0x{e.HResult:X8} {e.Message}");
            return 1;
        }
    }

    public static int Unregister()
    {
        using var log = Log.Open();
        try
        {
            if (!OperatingSystem.IsWindowsVersionAtLeast(10, 0, 19041)) return 0;
            var name = PackageIdentity.Read(Path.Combine(AppContext.BaseDirectory, PackageFile))?.Name ?? DefaultPackageName;
            var manager = new PackageManager();
            var failed = false;
            foreach (var package in OurPackages(manager, name))
            {
                log.Line($"Removing {package.Id.FullName}");
                // Removing it also ends the provider if it is running, so
                // its files can be removed.
                var result = Wait(manager.RemovePackageAsync(package.Id.FullName).AsTask(), log);
                if (result?.ExtendedErrorCode != null)
                {
                    log.Line($"Removal failed: 0x{result.ExtendedErrorCode.HResult:X8} {result.ErrorText}");
                    failed = true;
                }
            }
            return failed ? 5 : 0;
        }
        catch (Exception e) when (e is COMException or IOException or UnauthorizedAccessException or ArgumentException)
        {
            log.Line($"Removal failed: {e.GetType().Name} 0x{e.HResult:X8} {e.Message}");
            return 1;
        }
    }

    /// <summary>This user's packages named <paramref name="name"/>, by any publisher.</summary>
    private static List<Windows.ApplicationModel.Package> OurPackages(PackageManager manager, string name)
    {
        var found = new List<Windows.ApplicationModel.Package>();
        // Empty: the user this runs as.
        foreach (var package in manager.FindPackagesForUser(string.Empty))
        {
            if (string.Equals(package.Id.Name, name, StringComparison.OrdinalIgnoreCase)) found.Add(package);
        }
        return found;
    }

    /// <summary>Whether a package meeting <paramref name="dependency"/> is installed for this user and architecture.</summary>
    private static bool Installed(PackageManager manager, PackageDependency dependency, string architecture)
    {
        foreach (var package in manager.FindPackagesForUser(string.Empty, dependency.Name, dependency.Publisher))
        {
            var arch = ArchitectureName(package.Id.Architecture);
            if (arch != architecture && arch != "neutral") continue;
            var v = package.Id.Version;
            if (new Version(v.Major, v.Minor, v.Build, v.Revision) >= dependency.MinVersion) return true;
        }
        return false;
    }

    private static string ArchitectureName(Windows.System.ProcessorArchitecture architecture) => architecture switch
    {
        Windows.System.ProcessorArchitecture.X64 => "x64",
        Windows.System.ProcessorArchitecture.Arm64 => "arm64",
        Windows.System.ProcessorArchitecture.X86 => "x86",
        Windows.System.ProcessorArchitecture.Neutral => "neutral",
        _ => architecture.ToString().ToLowerInvariant()
    };

    /// <summary>A deployment's result, or null when it failed or took too long.</summary>
    private static DeploymentResult? Wait(Task<DeploymentResult> task, Log log)
    {
        try
        {
            if (!task.Wait(DeploymentTimeout))
            {
                log.Line($"Gave up waiting after {DeploymentTimeout.TotalMinutes} minutes.");
                return null;
            }
            return task.Result;
        }
        catch (AggregateException e)
        {
            var inner = e.InnerException ?? e;
            log.Line($"{inner.GetType().Name} 0x{inner.HResult:X8} {inner.Message}");
            return null;
        }
    }

    /// <summary>A package dependency in the manifest (the Windows App SDK runtime).</summary>
    internal sealed record PackageDependency(string Name, string Publisher, Version MinVersion);

    /// <summary>The widgets' package identity and dependencies, from the package's own manifest.</summary>
    internal sealed record PackageIdentity(string Name, string Publisher, string Version, string Architecture, List<PackageDependency> Dependencies)
    {
        public static PackageIdentity? Read(string packagePath)
        {
            try
            {
                if (!File.Exists(packagePath)) return null;
                using var zip = ZipFile.OpenRead(packagePath);
                var entry = zip.GetEntry("AppxManifest.xml");
                if (entry == null || entry.Length <= 0 || entry.Length > MaxManifestBytes) return null;
                using var stream = entry.Open();
                return Parse(stream);
            }
            catch (Exception e) when (e is IOException or InvalidDataException or UnauthorizedAccessException or XmlException)
            {
                return null;
            }
        }

        /// <summary>Reads an AppxManifest.xml: no DTDs, no external entities, bounded in size.</summary>
        internal static PackageIdentity? Parse(Stream manifest)
        {
            var settings = new XmlReaderSettings
            {
                DtdProcessing = DtdProcessing.Prohibit,
                XmlResolver = null,
                MaxCharactersInDocument = MaxManifestBytes,
                IgnoreComments = true,
                IgnoreWhitespace = true
            };
            using var reader = XmlReader.Create(manifest, settings);
            string? name = null, publisher = null, version = null, architecture = null;
            var dependencies = new List<PackageDependency>();
            while (reader.Read())
            {
                if (reader.NodeType != XmlNodeType.Element) continue;
                if (reader.LocalName == "Identity" && name == null && reader.Depth == 1)
                {
                    name = reader.GetAttribute("Name");
                    publisher = reader.GetAttribute("Publisher");
                    version = reader.GetAttribute("Version");
                    architecture = reader.GetAttribute("ProcessorArchitecture") ?? "neutral";
                }
                else if (reader.LocalName == "PackageDependency")
                {
                    var depName = reader.GetAttribute("Name");
                    var depPublisher = reader.GetAttribute("Publisher");
                    if (string.IsNullOrWhiteSpace(depName) || string.IsNullOrWhiteSpace(depPublisher)
                        || !System.Version.TryParse(reader.GetAttribute("MinVersion"), out var min))
                    {
                        continue;
                    }
                    dependencies.Add(new PackageDependency(depName, depPublisher, min));
                }
            }
            if (string.IsNullOrWhiteSpace(name) || string.IsNullOrWhiteSpace(publisher) || string.IsNullOrWhiteSpace(version))
            {
                return null;
            }
            return new PackageIdentity(name, publisher, version, architecture!.ToLowerInvariant(), dependencies);
        }
    }

    /// <summary>
    /// What registration did, in Picacho's log folder (Picacho in the
    /// user's temporary folder), replaced each time: the installer shows
    /// none of it, and a widget missing from the board is answered there.
    /// </summary>
    private sealed class Log : IDisposable
    {
        private readonly StreamWriter? _writer;

        private Log(StreamWriter? writer) => _writer = writer;

        public static Log Open()
        {
            try
            {
                var dir = Path.Combine(Path.GetTempPath(), "Picacho");
                Directory.CreateDirectory(dir);
                var writer = new StreamWriter(Path.Combine(dir, "widgets-registration.log"), append: false) { AutoFlush = true };
                return new Log(writer);
            }
            catch (Exception e) when (e is IOException or UnauthorizedAccessException)
            {
                return new Log(null);
            }
        }

        public void Line(string text)
        {
            var line = $"{DateTimeOffset.Now:O} {text}";
            Console.Error.WriteLine(line);
            try
            {
                _writer?.WriteLine(line);
            }
            catch (IOException)
            {
                // Logging never fails registration.
            }
        }

        public void Dispose() => _writer?.Dispose();
    }
}
