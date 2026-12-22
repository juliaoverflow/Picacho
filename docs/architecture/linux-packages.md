# Linux packages

Linux packages besides the Flatpak are `scripts/package-linux.sh`: one staged tree (`/usr/bin/picacho`, the desktop entry and metainfo translated by `scripts/release/l10n.py`, icons, search provider, KRunner plugin, polkit action, Plasma widgets) made into a `.deb` (`dpkg-deb`, its dependencies from `dpkg-shlibdeps`), an `.rpm` (`packaging/linux/picacho.spec.in`, rpmbuild's own library dependencies, checked) and an AppImage.
`scripts/release/appdir.py` lays out the AppImage: every library from `ldd` but the excludelist's (C library, graphics stack, Vulkan's loader), left untouched;
the executables (Picacho, WebKit's helpers, GStreamer's scanner) get a DT_RPATH to `usr/lib`, which the loader applies to everything they load (patchelf broke a library it grew a RUNPATH in);
WebKitGTK's helpers with the library's compiled folder name patched to `././/lib/…`, the same length, so Proton's verification window, started with the AppImage's `usr` as its working folder and its module variables (`appimage::prepare_webview`, for that process alone), runs the AppImage's helpers, glib-networking and GStreamer plugins.
`ldd -r` on each executable and a run of the AppImage check it. The release workflow builds them on Ubuntu 22.04 (`linux-packages`), installs the `.deb` there and the `.rpm` and AppImage on Fedora.
