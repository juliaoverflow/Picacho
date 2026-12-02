using System.Runtime.InteropServices;
using WinRT;

namespace Picacho.Widgets;

/// <summary>
/// PicachoWidgets.exe:
///   -RegisterProcessAsComServer  the widget provider, started by the
///                                Windows 11 Widgets Board (the package's
///                                com:ExeServer)
///   -RegisterPackage             registers the widgets' sparse package
///                                (Picacho's installer, after copying files)
///   -UnregisterPackage           removes it (Picacho's installer, before
///                                removing files)
/// Started any other way, it exits.
/// </summary>
internal static class Program
{
    private const uint CLSCTX_LOCAL_SERVER = 0x4;
    private const uint REGCLS_MULTIPLEUSE = 1;

    // MTA: this thread only waits, pumping no messages, which an STA
    // thread serving COM calls must do; the provider's calls come in on
    // the COM thread pool instead.
    [MTAThread]
    private static int Main(string[] args)
    {
        if (Has(args, "-RegisterPackage")) return PackageRegistration.Register();
        if (Has(args, "-UnregisterPackage")) return PackageRegistration.Unregister();
        if (!Has(args, "-RegisterProcessAsComServer") && !Has(args, "-Embedding")) return 0;
        RunComServer();
        return 0;
    }

    private static bool Has(string[] args, string option) =>
        args.Any(a => string.Equals(a, option, StringComparison.OrdinalIgnoreCase)
            || string.Equals(a, "/" + option.TrimStart('-'), StringComparison.OrdinalIgnoreCase));

    private static void RunComServer()
    {
        ComWrappersSupport.InitializeComWrappers();
        var clsid = typeof(WidgetProvider).GUID;
        var factory = new WidgetProviderFactory();
        var hr = CoRegisterClassObject(
            ref clsid,
            factory,
            CLSCTX_LOCAL_SERVER,
            REGCLS_MULTIPLEUSE,
            out var cookie);
        if (hr < 0)
        {
            Marshal.ThrowExceptionForHR(hr);
        }

        try
        {
            // Wait until the Widgets Board terminates the host or SIGINT arrives.
            using var stop = new ManualResetEventSlim(false);
            Console.CancelKeyPress += (_, e) => { e.Cancel = true; stop.Set(); };
            stop.Wait();
        }
        finally
        {
            _ = CoRevokeClassObject(cookie);
        }
    }

    [ComImport]
    [InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    [Guid("00000001-0000-0000-C000-000000000046")]
    private interface IClassFactory
    {
        [PreserveSig]
        int CreateInstance(IntPtr pUnkOuter, ref Guid riid, out IntPtr ppvObject);

        [PreserveSig]
        int LockServer([MarshalAs(UnmanagedType.Bool)] bool fLock);
    }

    [ComVisible(true)]
    private sealed class WidgetProviderFactory : IClassFactory
    {
        public int CreateInstance(IntPtr pUnkOuter, ref Guid riid, out IntPtr ppvObject)
        {
            ppvObject = IntPtr.Zero;
            if (pUnkOuter != IntPtr.Zero) return unchecked((int)0x80040110); // CLASS_E_NOAGGREGATION
            var instance = new WidgetProvider();
            // The interface asked for, through QueryInterface: handing back
            // an IWidgetProvider for any other IID (IWidgetProvider2,
            // IMarshal, ...) gives the caller the wrong vtable.
            var unknown = MarshalInspectable<object>.FromManaged(instance);
            if (unknown == IntPtr.Zero) return unchecked((int)0x80004002); // E_NOINTERFACE
            try
            {
                return Marshal.QueryInterface(unknown, in riid, out ppvObject);
            }
            finally
            {
                Marshal.Release(unknown);
            }
        }

        public int LockServer(bool fLock) => 0;
    }

    [DllImport("ole32.dll")]
    private static extern int CoRegisterClassObject(
        ref Guid rclsid,
        [MarshalAs(UnmanagedType.IUnknown)] object pUnk,
        uint dwClsContext,
        uint flags,
        out uint lpdwRegister);

    [DllImport("ole32.dll")]
    private static extern int CoRevokeClassObject(uint dwRegister);
}
