#!/usr/bin/env python3
"""Lays out Picacho's AppImage folder (an AppDir) from the package tree
scripts/package-linux.sh staged, with the libraries it needs from this
system, for appimagetool to make into an AppImage.

  appdir.py STAGE APPDIR

STAGE holds usr/bin/picacho and usr/share/… as the .deb and .rpm install
them. APPDIR is made anew with:

- usr/bin/picacho, its desktop entry, icons and metainfo; the desktop
  entry and icon again at the top, and AppRun (packaging/linux/AppRun),
  with what its --install-cli writes (usr/share/picacho/cli:
  packaging/linux/appimage-cli.sh and the picacho-appimage wrapper).
  Not the polkit action, GNOME's search provider, KRunner's plugin or the
  Plasma widgets: an AppImage can't install those in the system's folders,
  and Picacho installs the last two in the user's when it starts
  (src/display/desktop.rs).
- usr/lib: every library Picacho and the files below link to, but those
  every system has and that must match its graphics drivers and C library
  (EXCLUDED, after the AppImage project's excludelist). The libraries are
  left as they are: the executables (Picacho, WebKit's helpers, GStreamer's
  scanner) get a DT_RPATH naming usr/lib, which the dynamic loader also
  searches for every library they load and every module those open (a
  library's own DT_RUNPATH would stop that, so any is removed). Not
  LD_LIBRARY_PATH, which would reach the programs Picacho opens (a browser,
  a file's app); and not a RUNPATH in each library, as patchelf can break
  libraries it grows (it did libleancrypto's symbols).
- WebKitGTK's helper processes (usr/lib/…/webkit2gtk-4.1), which Proton's
  verification window starts. WebKitGTK names their folder as compiled
  (/usr/lib/…/webkit2gtk-4.1): the copy of it here names
  ././/lib/…/webkit2gtk-4.1 instead, the same length, which is that folder
  for a process whose working folder is the AppImage's usr, as Picacho
  starts the window (src/display/appimage.rs, `prepare_webview`, which also
  sets the variables naming the modules below).
- GIO's modules (glib-networking: TLS for WebKit), GdkPixbuf's loaders,
  GTK's settings schemas and the few GStreamer plugins WebKit asks for.

Run on the oldest system the AppImage is for (the C library it needs is
this one's or later).
"""
import os
import re
import shutil
import stat
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
APP_ID = "tech.pinal.picacho"

# Libraries taken from the system the AppImage runs on, after
# https://github.com/AppImageCommunity/pkg2appimage/blob/master/excludelist
# (15a64c2): the C library, the graphics stack (which must match the
# system's drivers), and a few every system has whose copies would clash.
# Plus the Vulkan loader, which wgpu opens itself and which must find the
# system's drivers.
EXCLUDED = {
    "ld-linux.so.2", "ld-linux-x86-64.so.2", "ld-linux-aarch64.so.1",
    "libanl.so.1", "libBrokenLocale.so.1", "libcidn.so.1", "libc.so.6",
    "libdl.so.2", "libm.so.6", "libmvec.so.1", "libnss_compat.so.2",
    "libnss_dns.so.2", "libnss_files.so.2", "libnss_hesiod.so.2",
    "libnss_nisplus.so.2", "libnss_nis.so.2", "libpthread.so.0",
    "libresolv.so.2", "librt.so.1", "libthread_db.so.1", "libutil.so.1",
    "libstdc++.so.6", "libGL.so.1", "libEGL.so.1", "libGLdispatch.so.0",
    "libGLX.so.0", "libOpenGL.so.0", "libdrm.so.2", "libglapi.so.0",
    "libgbm.so.1", "libxcb.so.1", "libX11.so.6", "libX11-xcb.so.1",
    "libwayland-client.so.0", "libasound.so.2", "libfontconfig.so.1",
    "libfreetype.so.6", "libharfbuzz.so.0", "libcom_err.so.2",
    "libexpat.so.1", "libgcc_s.so.1", "libgpg-error.so.0", "libICE.so.6",
    "libSM.so.6", "libusb-1.0.so.0", "libuuid.so.1", "libz.so.1",
    "libjack.so.0", "libpipewire-0.3.so.0", "libxcb-dri3.so.0",
    "libxcb-dri2.so.0", "libfribidi.so.0", "libgmp.so.10",
    "libvulkan.so.1",
}

# The GStreamer plugins WebKit looks for as it starts playing anything
# (its media player and Web Audio): without them a page with sound can end
# the web process. Those this system lacks are left out.
GSTREAMER_PLUGINS = [
    "libgstcoreelements.so", "libgstapp.so", "libgstplayback.so",
    "libgsttypefindfunctions.so", "libgstaudioconvert.so",
    "libgstaudioresample.so", "libgstvolume.so", "libgstvideoconvertscale.so",
    "libgstvideoconvert.so", "libgstvideoscale.so", "libgstautodetect.so",
    "libgstpulseaudio.so", "libgstopus.so", "libgstvorbis.so", "libgstogg.so",
    "libgstwavparse.so", "libgstaudioparsers.so",
]

# WebKitGTK's helpers that Picacho's window needs: not its MiniBrowser or
# JavaScript shell.
WEBKIT_HELPERS = ["WebKitNetworkProcess", "WebKitWebProcess", "WebKitGPUProcess", "injected-bundle"]


def fail(message):
    raise SystemExit(f"appdir.py: {message}")


def run(*args, **kwargs):
    return subprocess.run(args, check=True, text=True, **kwargs)


def tool(name, *fallbacks):
    """A program on PATH (`name`, unless None), else the first of
    `fallbacks` (absolute, perhaps with wildcards) that exists."""
    found = shutil.which(name) if name else None
    if found:
        return found
    for path in fallbacks:
        for match in sorted(Path("/").glob(path.lstrip("/"))):
            if os.access(match, os.X_OK):
                return str(match)
    return None


def pkg_config(variable, package):
    try:
        out = run("pkg-config", f"--variable={variable}", package, capture_output=True).stdout.strip()
    except (subprocess.CalledProcessError, FileNotFoundError):
        return None
    return out or None


def is_elf(path):
    try:
        with open(path, "rb") as f:
            return f.read(4) == b"\x7fELF"
    except OSError:
        return False


def needed(elf):
    """What `elf` loads, however indirectly: soname -> path on this system.
    A library that isn't found fails the build, as the AppImage would."""
    out = run("ldd", str(elf), capture_output=True, env={**os.environ, "LC_ALL": "C"}).stdout
    libs = {}
    for line in out.splitlines():
        line = line.strip()
        if "=>" not in line:
            continue  # the vDSO, the dynamic loader
        name, _, rest = line.partition("=>")
        # The dynamic loader is listed by its path (/lib64/ld-linux…).
        name, rest = os.path.basename(name.strip()), rest.strip()
        if not name or name in (".", ".."):
            fail(f"ldd named a library {line!r}")
        if rest.startswith("not found"):
            if name in EXCLUDED:
                continue
            fail(f"{elf} needs {name}, which this system doesn't have")
        path = rest.split(" (", 1)[0].strip()
        if path:
            libs[name] = path
    return libs


def dynamic(elf):
    """`elf`'s dynamic section, as readelf shows it."""
    return run("readelf", "-dW", str(elf), capture_output=True, env={**os.environ, "LC_ALL": "C"}).stdout


def set_rpath(patchelf, elf, appdir):
    """Points executable `elf` at usr/lib, relative to where it is, with a
    DT_RPATH (see the top)."""
    rel = os.path.relpath(appdir / "usr" / "lib", Path(elf).parent)
    rpath = "$ORIGIN" if rel == "." else f"$ORIGIN/{rel}"
    run(patchelf, "--force-rpath", "--set-rpath", rpath, str(elf))
    entries = dynamic(elf)
    if "(RPATH)" not in entries or "(RUNPATH)" in entries:
        fail(f"patchelf didn't give {elf} its RPATH")


def clear_runpath(patchelf, elf):
    """Removes a library's own search path, which would keep the loader from
    the executables' DT_RPATH (removing only shrinks it: nothing moves)."""
    entries = dynamic(elf)
    if "(RUNPATH)" in entries or "(RPATH)" in entries:
        run(patchelf, "--remove-rpath", str(elf))


def check_links(elf):
    """Loads `elf` as the dynamic loader would, relocations and all
    (`ldd -r`): a library missing, or a symbol (as a broken library's would
    be), fails the build."""
    out = subprocess.run(
        ["ldd", "-r", str(elf)], capture_output=True, text=True, env={**os.environ, "LC_ALL": "C"}
    )
    problems = [
        line.strip()
        for line in (out.stdout + out.stderr).splitlines()
        if "not found" in line or "undefined symbol" in line
    ]
    if out.returncode != 0 or problems:
        fail(f"{elf} doesn't load: " + "; ".join(problems or [out.stderr.strip()]))


def copy_file(src, dst, mode=None):
    dst.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(src, dst)  # follows links: the library itself
    os.chmod(dst, mode if mode is not None else (0o755 if os.access(src, os.X_OK) else 0o644))


def stage_files(stage, appdir):
    """Picacho, its desktop entry, icons and metainfo."""
    usr = appdir / "usr"
    wanted = [
        "usr/bin/picacho",
        f"usr/share/applications/{APP_ID}.desktop",
        f"usr/share/metainfo/{APP_ID}.metainfo.xml",
    ]
    for rel in wanted:
        src = stage / rel
        if not src.is_file():
            fail(f"{src} isn't staged")
        copy_file(src, appdir / rel, 0o755 if rel.startswith("usr/bin/") else 0o644)
    icons = stage / "usr/share/icons"
    for src in icons.rglob("*"):
        if src.is_file():
            copy_file(src, usr / "share/icons" / src.relative_to(icons), 0o644)
    # What appimagetool and desktop integration (appimaged, AppImageLauncher)
    # look for at the top.
    shutil.copyfile(appdir / f"usr/share/applications/{APP_ID}.desktop", appdir / f"{APP_ID}.desktop")
    png = icons / f"hicolor/256x256/apps/{APP_ID}.png"
    svg = icons / f"hicolor/scalable/apps/{APP_ID}.svg"
    if not png.is_file() or not svg.is_file():
        fail("the icons aren't staged")
    shutil.copyfile(svg, appdir / f"{APP_ID}.svg")
    shutil.copyfile(png, appdir / ".DirIcon")
    copy_file(ROOT / "packaging/linux/AppRun", appdir / "AppRun", 0o755)
    # The command line on PATH: `Picacho.AppImage --install-cli`.
    for name in ("appimage-cli.sh", "picacho-appimage"):
        copy_file(ROOT / "packaging/linux" / name, usr / "share/picacho/cli" / name, 0o755)


def webkit(appdir, libraries):
    """Copies WebKitGTK's helpers, and has the copy of the library look for
    them relative to the working folder (see the top). Returns the ELF
    files copied."""
    lib = libraries.get("libwebkit2gtk-4.1.so.0")
    if not lib:
        fail("Picacho doesn't link WebKitGTK 4.1; is this the right binary?")
    data = Path(lib).read_bytes()
    # The library's folder names, as C strings: the helpers' is the one
    # that holds them.
    folders = {
        m.group(1).decode()
        for m in re.finditer(rb"(?<=\x00)(/usr/[\x21-\x7e]*?/webkit2gtk-4\.1)(?=[/\x00])", data)
    }
    found = [f for f in sorted(folders) if Path(f, "WebKitNetworkProcess").is_file()]
    if len(found) != 1:
        fail(f"can't tell where WebKitGTK's helpers are (found {found or 'none'})")
    folder = found[0]
    rel = folder[len("/usr/"):]
    copied = []
    for name in WEBKIT_HELPERS:
        src = Path(folder, name)
        if src.is_dir():
            for item in src.rglob("*"):
                if item.is_file() and is_elf(item):
                    dst = appdir / "usr" / rel / name / item.relative_to(src)
                    copy_file(item, dst)
                    copied.append(dst)
        elif src.is_file():
            dst = appdir / "usr" / rel / name
            copy_file(src, dst, 0o755)
            copied.append(dst)
    if not any(p.name == "WebKitWebProcess" for p in copied):
        fail(f"{folder} has no WebKitWebProcess")
    # Every C string starting with the folder: "/usr/lib/…" → "././/lib/…".
    old = folder.encode()
    new = b"././" + old[len(b"/usr"):]
    assert len(new) == len(old)
    patched, count, at = bytearray(data), 0, 0
    while True:
        at = data.find(old, at)
        if at < 0:
            break
        end = at + len(old)
        if (at == 0 or data[at - 1] == 0) and end < len(data) and data[end] in (0, ord("/")):
            patched[at:end] = new
            count += 1
        at = end
    if count == 0:
        fail("found no folder name to patch in WebKitGTK")
    target = appdir / "usr/lib/libwebkit2gtk-4.1.so.0"
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_bytes(bytes(patched))
    os.chmod(target, 0o755)
    print(f"appdir.py: WebKitGTK looks for its helpers in ././/{rel} ({count} names patched)")
    return copied, target


def gio_modules(appdir):
    src = pkg_config("giomoduledir", "gio-2.0")
    if not src or not Path(src).is_dir():
        fail("can't find GIO's modules (pkg-config gio-2.0)")
    dst = appdir / "usr/lib/gio/modules"
    copied = []
    for module in sorted(Path(src).glob("*.so")):
        copy_file(module, dst / module.name, 0o755)
        copied.append(dst / module.name)
    if not any("gnutls" in p.name or "openssl" in p.name for p in copied):
        fail(f"{src} has no TLS module: install glib-networking")
    query = tool("gio-querymodules", "/usr/lib/*/glib-2.0/gio-querymodules", "/usr/libexec/gio-querymodules")
    if query:
        run(query, str(dst))
    return copied


def pixbuf_loaders(appdir):
    src = pkg_config("gdk_pixbuf_moduledir", "gdk-pixbuf-2.0")
    if not src or not Path(src).is_dir():
        # GdkPixbuf 2.44 and later read pictures with glycin, or the
        # loaders are built in: nothing to copy.
        print("appdir.py: GdkPixbuf has no loaders of its own here")
        return []
    dst = appdir / "usr/lib/gdk-pixbuf-2.0/loaders"
    copied = []
    for loader in sorted(Path(src).glob("*.so")):
        copy_file(loader, dst / loader.name, 0o755)
        copied.append(dst / loader.name)
        # GdkPixbuf opens a loader by the name its cache gives, which here
        # is the bare file name: found in usr/lib, through the executable's
        # RPATH.
        link = appdir / "usr/lib" / loader.name
        if not link.exists():
            link.symlink_to(os.path.relpath(dst / loader.name, link.parent))
    query = tool(
        "gdk-pixbuf-query-loaders",
        "/usr/lib/*/gdk-pixbuf-2.0/gdk-pixbuf-query-loaders",
        "/usr/lib64/gdk-pixbuf-2.0/gdk-pixbuf-query-loaders",
    )
    cache = appdir / "usr/lib/gdk-pixbuf-2.0/loaders.cache"
    if query and copied:
        out = run(query, *map(str, copied), capture_output=True).stdout
        out = out.replace(str(dst) + "/", "")
        if str(appdir) in out:
            fail("GdkPixbuf's loader cache still names the build's folder")
        cache.write_text(out)
    return copied


def schemas(appdir):
    src = Path(pkg_config("schemasdir", "gio-2.0") or "/usr/share/glib-2.0/schemas")
    dst = appdir / "usr/share/glib-2.0/schemas"
    found = sorted(src.glob("org.gtk.*.gschema.xml"))
    if not found:
        return
    dst.mkdir(parents=True, exist_ok=True)
    for schema in found:
        copy_file(schema, dst / schema.name, 0o644)
    run("glib-compile-schemas", str(dst))


def gstreamer(appdir):
    src = pkg_config("pluginsdir", "gstreamer-1.0")
    copied = []
    if not src or not Path(src).is_dir():
        print("appdir.py: no GStreamer plugins found; WebKit won't play sound")
        return copied
    dst = appdir / "usr/lib/gstreamer-1.0"
    for name in GSTREAMER_PLUGINS:
        plugin = Path(src, name)
        if plugin.is_file():
            copy_file(plugin, dst / name, 0o755)
            copied.append(dst / name)
    scanner_dir = pkg_config("pluginscannerdir", "gstreamer-1.0")
    scanner = tool(
        None,
        *([f"{scanner_dir}/gst-plugin-scanner"] if scanner_dir else []),
        "/usr/lib/*/gstreamer1.0/gstreamer-1.0/gst-plugin-scanner",
        "/usr/libexec/gstreamer-1.0/gst-plugin-scanner",
        "/usr/lib/gstreamer-1.0/gst-plugin-scanner",
    )
    if scanner:
        target = appdir / "usr/libexec/gstreamer-1.0/gst-plugin-scanner"
        copy_file(scanner, target, 0o755)
        copied.append(target)
    return copied


def main(argv):
    if len(argv) != 3:
        raise SystemExit(__doc__)
    stage, appdir = Path(argv[1]).resolve(), Path(argv[2]).resolve()
    patchelf = shutil.which("patchelf")
    if not patchelf:
        fail("patchelf is needed (apt install patchelf)")
    if appdir.exists():
        shutil.rmtree(appdir)
    appdir.mkdir(parents=True)
    stage_files(stage, appdir)
    binary = appdir / "usr/bin/picacho"
    libraries = needed(binary)

    helpers, webkit_lib = webkit(appdir, libraries)
    modules = gio_modules(appdir) + pixbuf_loaders(appdir) + gstreamer(appdir)
    schemas(appdir)

    # The libraries Picacho and each file it may load need, from this
    # system (the helpers and modules link what they link here).
    wanted = dict(libraries)
    for elf in helpers + modules:
        for name, path in needed(elf).items():
            wanted.setdefault(name, path)
    lib = appdir / "usr/lib"
    for name, path in sorted(wanted.items()):
        if name in EXCLUDED:
            continue
        target = lib / name
        if target == webkit_lib:
            continue  # the patched copy
        copy_file(path, target, 0o755)

    # The executables find usr/lib by their RPATH; the libraries and modules
    # keep no search path of their own (see the top).
    executables = [binary, *(p for p in helpers if p.suffix != ".so" and ".so." not in p.name)]
    scanner = appdir / "usr/libexec/gstreamer-1.0/gst-plugin-scanner"
    if scanner in modules:
        executables.append(scanner)
    for elf in executables:
        set_rpath(patchelf, elf, appdir)
    libraries = [p for p in [*helpers, *modules] if p not in executables]
    libraries += sorted(p for p in lib.iterdir() if p.is_file() and not p.is_symlink())
    for elf in libraries:
        if is_elf(elf):
            clear_runpath(patchelf, elf)

    # Nothing the AppImage holds may be writable by others, nor set-id.
    for path in appdir.rglob("*"):
        if path.is_symlink():
            continue
        mode = path.stat().st_mode
        os.chmod(path, stat.S_IMODE(mode) & ~(stat.S_ISUID | stat.S_ISGID | 0o022))

    # Every executable now finds all it needs, and every symbol.
    for elf in executables:
        check_links(elf)
    size = sum(p.stat().st_size for p in appdir.rglob("*") if p.is_file() and not p.is_symlink())
    print(f"appdir.py: {appdir} holds {len(wanted)} libraries, {size // (1024 * 1024)} MiB")


if __name__ == "__main__":
    main(sys.argv)
