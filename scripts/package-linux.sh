#!/usr/bin/env bash
# Builds Picacho's Linux packages besides the Flatpak: a .deb (Debian,
# Ubuntu and their relatives), an .rpm (Fedora, openSUSE, RHEL and theirs)
# and an AppImage (any distribution, nothing installed). Run from anywhere:
#
#   scripts/package-linux.sh                # all three
#   scripts/package-linux.sh deb appimage   # some of them
#
# They are written to dist/linux/ as picacho-<label>-<arch>.deb, .rpm and
# .AppImage (with .AppImage.zsync when it has update information), for
# this computer's architecture (x86_64 or aarch64).
#
# The .deb and .rpm install the same files: /usr/bin/picacho, its desktop
# entry (with translations, locales/), icons and AppStream metainfo,
# GNOME's search provider and KRunner's plugin (mail in the desktop's
# searches), the polkit action for unlocking with the computer's sign-in,
# and the KDE Plasma widgets (Inbox, Unread Mail, Calendar, Packages and
# Receipts) in /usr/share/plasma/plasmoids. Picacho then leaves its own
# copies of those in ~/.local/share alone (src/display/desktop.rs). The
# AppImage holds Picacho, the libraries it needs (scripts/release/appdir.py)
# and its desktop entry; it installs the Plasma widgets and KRunner's
# plugin for the user when it starts, as a build from source does, and
# `picacho-<label>-<arch>.AppImage --install-cli` puts a `picacho` command
# that runs it in ~/.local/bin (packaging/linux/appimage-cli.sh).
#
# Build on the oldest system the packages are for: Picacho needs its C
# library or a later one (the releases are built on Ubuntu 22.04). What it
# needs, besides Rust (README, "Linux packages"):
#   all        python3, and the development packages Picacho builds with
#   deb        dpkg-deb and dpkg-shlibdeps (dpkg-dev); without them, ar and
#              tar make the package and its dependencies are Ubuntu 22.04's
#   rpm        rpmbuild (Debian and Ubuntu's rpm package has it)
#   appimage   patchelf, glib-networking, and WebKitGTK's GStreamer plugins;
#              appimagetool and the AppImage runtime are downloaded once
#              (pinned below, and checked) into target/linux-tools
# desktop-file-validate and appstreamcli check the desktop entry and
# metainfo where they're installed.
#
# Settings:
#   PICACHO_BINARY        package this binary rather than build one
#                         (cargo build --release --locked, with .env's
#                         build-time settings compiled in, as bundle.sh)
#   PICACHO_PRERELEASE    a pre-release of Cargo.toml's version, such as
#                         beta.42: versions that sort before the release
#                         (0.3.0~beta.42 in the .deb, release 0.beta.42 in
#                         the .rpm)
#   PICACHO_PACKAGE_LABEL the files' <label> (default: the version)
#   PICACHO_APPIMAGE_UPDATE  the AppImage's update information, e.g.
#                         gh-releases-zsync|pinaltech|Picacho|latest|picacho-*-x86_64.AppImage.zsync
#   PICACHO_PACKAGE_MAINTAINER  the packages' maintainer
#   SOURCE_DATE_EPOCH     the files' time (default: the last commit's)
set -euo pipefail
cd "$(dirname "$0")/.."

# appimagetool 1.9.1 and the type 2 runtime of 20251108 (statically linked:
# the AppImage needs no libfuse2), by their SHA-256 digests.
APPIMAGETOOL_VERSION=1.9.1
RUNTIME_VERSION=20251108
declare -A APPIMAGETOOL_SHA256=(
    [x86_64]=ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0
    [aarch64]=f0837e7448a0c1e4e650a93bb3e85802546e60654ef287576f46c71c126a9158
)
declare -A RUNTIME_SHA256=(
    [x86_64]=2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d
    [aarch64]=00cbdfcf917cc6c0ff6d3347d59e0ca1f7f45a6df1a428a0d6d8a78664d87444
)

APP_ID=tech.pinal.picacho
SUMMARY="Fast, native email for every inbox you have"
HOMEPAGE=https://pinal.tech/apps/picacho
BUGS=https://github.com/pinaltech/Picacho/issues
MAINTAINER=${PICACHO_PACKAGE_MAINTAINER:-Pinal Tech <https://pinal.tech>}

die() {
    echo "package-linux.sh: $*" >&2
    exit 1
}

formats=("$@")
[ ${#formats[@]} -gt 0 ] || formats=(deb rpm appimage)
for f in "${formats[@]}"; do
    case "$f" in
        deb | rpm | appimage) ;;
        *) die "unknown format $f (deb, rpm or appimage)" ;;
    esac
done

arch=$(uname -m)
case "$arch" in
    x86_64) deb_arch=amd64 elf_machine=62 ;;
    aarch64 | arm64) arch=aarch64 deb_arch=arm64 elf_machine=183 ;;
    *) die "packages are built for x86_64 and aarch64, not $arch" ;;
esac

crate=$(sed -n 's/^version *= *"\(.*\)"/\1/p' Cargo.toml | head -n 1)
[[ "$crate" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || die "Cargo.toml's version $crate isn't X.Y.Z"
pre=${PICACHO_PRERELEASE:-}
if [ -n "$pre" ] && ! [[ "$pre" =~ ^[A-Za-z][A-Za-z0-9.]*$ ]]; then
    die "PICACHO_PRERELEASE must be letters, digits and dots, starting with a letter (beta.42)"
fi
deb_version="$crate${pre:+~$pre}-1"
rpm_release=${pre:+0.$pre}
rpm_release=${rpm_release:-1}
label=${PICACHO_PACKAGE_LABEL:-$crate${pre:+-$pre}}
[[ "$label" =~ ^[A-Za-z0-9][A-Za-z0-9._-]*$ ]] || die "PICACHO_PACKAGE_LABEL must be a plain file name part"
case "$MAINTAINER" in
    *$'\n'* | *$'\r'*) die "PICACHO_PACKAGE_MAINTAINER must be one line" ;;
esac
# The AppImage keeps its update information in a 1 KiB section, as one
# line in one of the forms updaters read.
if [ -n "${PICACHO_APPIMAGE_UPDATE:-}" ]; then
    [[ "$PICACHO_APPIMAGE_UPDATE" =~ ^(gh-releases-zsync|zsync)\|[[:print:]]{1,1000}$ ]] \
        || die "PICACHO_APPIMAGE_UPDATE isn't zsync or gh-releases-zsync update information"
fi
if [ -z "${SOURCE_DATE_EPOCH:-}" ]; then
    SOURCE_DATE_EPOCH=$(git log -1 --format=%ct 2>/dev/null || date +%s)
fi
[[ "$SOURCE_DATE_EPOCH" =~ ^[0-9]+$ ]] || die "SOURCE_DATE_EPOCH must be seconds"
export SOURCE_DATE_EPOCH

for tool in python3 install curl sha256sum; do
    command -v "$tool" >/dev/null || die "$tool is needed"
done
for f in "${formats[@]}"; do
    case "$f" in
        rpm) command -v rpmbuild >/dev/null && command -v rpm >/dev/null || die "rpmbuild is needed for the .rpm (apt install rpm, dnf install rpm-build)" ;;
        appimage) command -v patchelf >/dev/null || die "patchelf is needed for the AppImage" ;;
    esac
done

# --- Picacho itself ---------------------------------------------------------
if [ -n "${PICACHO_BINARY:-}" ]; then
    binary=$PICACHO_BINARY
else
    # Build-time settings (sign-in registrations, see README) are compiled
    # in, so .env is loaded first, as scripts/bundle.sh does.
    if [ -f .env ]; then
        set -a
        . ./.env
        set +a
    fi
    cargo build --release --locked
    binary="${CARGO_TARGET_DIR:-target}/release/picacho"
fi
[ -f "$binary" ] && [ -x "$binary" ] || die "$binary isn't an executable"
# An ELF executable for this architecture (e_machine, little-endian).
magic=$(od -An -tx1 -N4 "$binary" | tr -d ' \n')
machine=$(od -An -tu2 -j18 -N2 "$binary" | tr -d ' \n')
[ "$magic" = 7f454c46 ] || die "$binary isn't an ELF executable"
[ "$machine" = "$elf_machine" ] || die "$binary isn't built for $arch"

work="${CARGO_TARGET_DIR:-target}/linux-package/$arch"
out=dist/linux
rm -rf "$work"
mkdir -p "$work" "$out"
work=$(cd "$work" && pwd)
stage="$work/root"
# The folder is named in rpmbuild's spec, in quotes, where % starts a macro.
if [[ "$work" == *[%\"\\\$\`]* || "$work" == *$'\n'* ]]; then
    die "the build folder $work has a character rpmbuild would misread"
fi

# --- The installed files, shared by the .deb and .rpm ------------------------
python3 scripts/release/l10n.py desktop packaging/flatpak/$APP_ID.desktop "$work/$APP_ID.desktop"
python3 scripts/release/l10n.py metainfo packaging/flatpak/$APP_ID.metainfo.xml "$work/metainfo.xml"
python3 scripts/release/changelog.py metainfo "$work/metainfo.xml" "$work/$APP_ID.metainfo.xml"
if command -v desktop-file-validate >/dev/null; then
    desktop-file-validate "$work/$APP_ID.desktop"
fi
if command -v appstreamcli >/dev/null; then
    # AppStream before 1.0 (Ubuntu 22.04's) doesn't know some of the tags
    # the metainfo uses (the developer's id, the branding's color scheme):
    # what it says is shown, but only 1.0 and later fail the build.
    appstream=$(appstreamcli --version 2>/dev/null | grep -o '[0-9][0-9]*\.[0-9.]*' | head -n 1)
    if [ "${appstream%%.*}" -ge 1 ] 2>/dev/null; then
        appstreamcli validate --no-net "$work/$APP_ID.metainfo.xml"
    else
        appstreamcli validate --no-net "$work/$APP_ID.metainfo.xml" || true
    fi
fi

install -Dm755 "$binary" "$stage/usr/bin/picacho"
install -Dm644 "$work/$APP_ID.desktop" "$stage/usr/share/applications/$APP_ID.desktop"
install -Dm644 "$work/$APP_ID.metainfo.xml" "$stage/usr/share/metainfo/$APP_ID.metainfo.xml"
install -Dm644 packaging/linux/$APP_ID.svg "$stage/usr/share/icons/hicolor/scalable/apps/$APP_ID.svg"
install -Dm644 assets/brand/icon.png "$stage/usr/share/icons/hicolor/256x256/apps/$APP_ID.png"
install -Dm644 packaging/linux/$APP_ID.search-provider.ini "$stage/usr/share/gnome-shell/search-providers/$APP_ID.search-provider.ini"
install -Dm644 packaging/linux/$APP_ID.krunner.desktop "$stage/usr/share/krunner/dbusplugins/$APP_ID.desktop"
install -Dm644 packaging/linux/$APP_ID.policy "$stage/usr/share/polkit-1/actions/$APP_ID.policy"
for widget in packaging/linux/plasmoids/$APP_ID.*; do
    id=$(basename "$widget")
    (cd "$widget" && find . -type f ! -name metadata.json) | while read -r rel; do
        install -Dm644 "$widget/$rel" "$stage/usr/share/plasma/plasmoids/$id/${rel#./}"
    done
    # Names and descriptions in each language, and this version.
    python3 scripts/release/l10n.py plasmoid "$widget/metadata.json" "$stage/usr/share/plasma/plasmoids/$id/metadata.json"
done

# Owned by root, readable by all, writable by none but root; the same time
# on every file, for reproducible packages.
normalize() {
    find "$1" -type d -exec chmod 0755 {} +
    find "$1" -type f -exec chmod 0644 {} +
    [ ! -e "$1/usr/bin/picacho" ] || chmod 0755 "$1/usr/bin/picacho"
    find "$1" -exec touch -h -d "@$SOURCE_DATE_EPOCH" {} +
}
normalize "$stage"

# --- .deb ---------------------------------------------------------------------
# The packages Picacho's libraries come in, from this system's (dpkg-shlibdeps),
# else Ubuntu 22.04's names for them.
deb_depends() {
    local found=""
    if command -v dpkg-shlibdeps >/dev/null; then
        local scratch="$work/shlibdeps"
        mkdir -p "$scratch/debian"
        printf 'Source: picacho\n\nPackage: picacho\nArchitecture: any\n' > "$scratch/debian/control"
        found=$(cd "$scratch" && dpkg-shlibdeps -O -e"$stage/usr/bin/picacho" 2>/dev/null | sed -n 's/^shlibs:Depends=//p')
        [ -n "$found" ] || die "dpkg-shlibdeps found no dependencies"
    else
        echo "package-linux.sh: no dpkg-shlibdeps; the .deb depends on Ubuntu 22.04's packages" >&2
        found="libasound2 (>= 1.0.16), libc6 (>= 2.35), libcairo2 (>= 1.10.0), libdbus-1-3 (>= 1.9.14), libgcc-s1 (>= 4.2), libgdk-pixbuf-2.0-0 (>= 2.22.0), libglib2.0-0 (>= 2.70), libgtk-3-0 (>= 3.24), libjavascriptcoregtk-4.1-0 (>= 2.36), libpcre2-8-0 (>= 10.22), libsoup-3.0-0 (>= 3.0), libssl3 (>= 3.0.0), libudev1 (>= 183), libwebkit2gtk-4.1-0 (>= 2.36), libxcb1 (>= 1.14), libxkbcommon-x11-0 (>= 0.5.0), libxkbcommon0 (>= 1.0)"
    fi
    # Opened by Picacho itself rather than linked: Vulkan's loader (wgpu)
    # and, for the icon, the theme it's installed in.
    echo "$found, libvulkan1, hicolor-icon-theme"
}

build_deb() {
    local pkg="$work/deb" file="$out/picacho-$label-$arch.deb"
    rm -rf "$pkg"
    cp -a "$stage" "$pkg"
    install -Dm644 /dev/stdin "$pkg/usr/share/doc/picacho/copyright" <<EOF
Format: https://www.debian.org/doc/packaging-manuals/copyright-format/1.0/
Upstream-Name: Picacho
Source: https://github.com/pinaltech/Picacho

Files: *
Copyright: $(sed -n 's/^Copyright (c) //p' LICENSE | head -n 1)
License: MIT
$(sed 's/^$/./; s/^/ /' LICENSE)
EOF
    normalize "$pkg"
    mkdir -p "$pkg/DEBIAN"
    local size
    size=$(du -sk --apparent-size "$pkg/usr" | cut -f1)
    # Debian's and Ubuntu's file triggers update the desktop entries' and
    # icons' caches, and polkit reads its actions as they come: no scripts.
    cat > "$pkg/DEBIAN/control" <<EOF
Package: picacho
Version: $deb_version
Architecture: $deb_arch
Maintainer: $MAINTAINER
Installed-Size: $size
Depends: $(deb_depends)
Recommends: mesa-vulkan-drivers | vulkan-icd
Suggests: fprintd, pcscd, opensc, hunspell-en-us | hunspell-dictionary
Section: mail
Priority: optional
Homepage: $HOMEPAGE
Bugs: $BUGS
Description: $SUMMARY
 Picacho is a fast, native email client written in Rust with GPUI. It runs
 without Electron or a webview, and it works with the mail you already
 have: IMAP, POP, JMAP, Exchange, Gmail, Outlook, Fastmail and Proton Mail,
 with calendars, contacts and tasks.
 .
 It brings KDE Plasma widgets (Inbox, Unread Mail, Calendar, Packages and
 Receipts), mail in GNOME's and KDE's searches, and Picacho's polkit action
 for unlocking the app lock with the computer's sign-in.
EOF
    (cd "$pkg" && find usr -type f -print0 | LC_ALL=C sort -z | xargs -0 md5sum) > "$pkg/DEBIAN/md5sums"
    chmod 0644 "$pkg/DEBIAN/control" "$pkg/DEBIAN/md5sums"
    touch -h -d "@$SOURCE_DATE_EPOCH" "$pkg/DEBIAN" "$pkg/DEBIAN/control" "$pkg/DEBIAN/md5sums"
    rm -f "$file"
    if command -v dpkg-deb >/dev/null; then
        dpkg-deb --root-owner-group -Zxz --build "$pkg" "$file" >/dev/null
        dpkg-deb --info "$file" >/dev/null
    else
        # The same archive by hand: debian-binary, then the control and
        # data tarballs, all owned by root.
        local parts="$work/deb-parts"
        rm -rf "$parts"
        mkdir -p "$parts"
        local tar_flags=(--sort=name --mtime="@$SOURCE_DATE_EPOCH" --owner=0 --group=0 --numeric-owner --format=gnu)
        tar "${tar_flags[@]}" -C "$pkg/DEBIAN" -cJf "$parts/control.tar.xz" ./control ./md5sums
        tar "${tar_flags[@]}" -C "$pkg" -cJf "$parts/data.tar.xz" ./usr
        printf '2.0\n' > "$parts/debian-binary"
        touch -d "@$SOURCE_DATE_EPOCH" "$parts"/*
        (cd "$parts" && ar rcD "$OLDPWD/$file" debian-binary control.tar.xz data.tar.xz)
    fi
    echo "Built $file"
}

# --- .rpm ---------------------------------------------------------------------
build_rpm() {
    local top="$work/rpm" root="$work/rpm-root" file="$out/picacho-$label-$arch.rpm"
    rm -rf "$top" "$root"
    cp -a "$stage" "$root"
    install -Dm644 LICENSE "$root/usr/share/licenses/picacho/LICENSE"
    normalize "$root"
    # Every file, and the folders that are Picacho's own.
    local files
    files=$(
        echo "%defattr(-,root,root,-)"
        (cd "$root" && find usr -type d -path "usr/share/plasma/plasmoids/$APP_ID.*" | LC_ALL=C sort | sed 's|^|%dir /|')
        echo "%dir /usr/share/licenses/picacho"
        echo "%license /usr/share/licenses/picacho/LICENSE"
        (cd "$root" && find usr -type f ! -path usr/share/licenses/picacho/LICENSE | LC_ALL=C sort | sed 's|^|/|')
    )
    if printf '%s\n' "$files" | grep -v '^%' | grep -q '[%[:space:]"]'; then
        die "a file name rpmbuild would misread"
    fi
    printf '%s\n' "$files" > "$work/rpm-files"
    mkdir -p "$top/SPECS"
    python3 - "$root" "$crate" "$rpm_release" "$MAINTAINER" "$work/rpm-files" "$top/SPECS/picacho.spec" <<'EOF'
import sys
root, version, release, packager, files, out = sys.argv[1:]
spec = open("packaging/linux/picacho.spec.in", encoding="utf-8").read()
for key, value in {
    "@STAGE@": root,
    "@VERSION@": version,
    "@RELEASE@": release,
    "@PACKAGER@": packager,
    "@FILES@": open(files, encoding="utf-8").read().strip(),
}.items():
    spec = spec.replace(key, value)
open(out, "w", encoding="utf-8").write(spec)
EOF
    # The files' times are SOURCE_DATE_EPOCH's at most (named so since
    # rpm 4.20).
    local mtime="clamp_mtime_to_source_date_epoch 1" version
    version=$(rpmbuild --version | sed -n 's/^RPM version \([0-9]*\)\.\([0-9]*\).*/\1 \2/p')
    if [ -n "$version" ] && { [ "${version% *}" -gt 4 ] || [ "${version#* }" -ge 20 ]; }; then
        mtime="build_mtime_policy clamp_to_source_date_epoch"
    fi
    rpmbuild -bb --quiet \
        --target "$arch-linux" \
        --define "_topdir $top" \
        --define "_build_name_fmt %{NAME}.%{ARCH}.rpm" \
        --define "use_source_date_epoch_as_buildtime 1" \
        --define "$mtime" \
        --define "_buildhost reproducible" \
        "$top/SPECS/picacho.spec"
    # rpmbuild found the libraries Picacho links: without them the package
    # would install where Picacho can't run.
    if ! rpm -q -p --qf '[%{REQUIRENAME}\n]' "$top/RPMS/picacho.$arch.rpm" | grep -q '^libc\.so\.6'; then
        die "rpmbuild found none of the libraries Picacho links (is its ELF dependency generator installed?)"
    fi
    cp "$top/RPMS/picacho.$arch.rpm" "$file"
    echo "Built $file"
}

# --- AppImage -----------------------------------------------------------------
# Downloads `url` to `path` once, and checks it against `sha256`.
fetch() {
    local url=$1 path=$2 sha256=$3
    if [ ! -f "$path" ] || ! echo "$sha256  $path" | sha256sum -c --status; then
        mkdir -p "$(dirname "$path")"
        curl -fsSL --proto '=https' --tlsv1.2 --retry 3 -o "$path.partial" "$url"
        echo "$sha256  $path.partial" | sha256sum -c --status || {
            rm -f "$path.partial"
            die "$url isn't the file this script pins"
        }
        mv "$path.partial" "$path"
    fi
}

build_appimage() {
    local appdir="$work/AppDir" file="$out/picacho-$label-$arch.AppImage"
    local tools="${CARGO_TARGET_DIR:-target}/linux-tools"
    local appimagetool="$tools/appimagetool-$APPIMAGETOOL_VERSION-$arch.AppImage"
    local runtime="$tools/runtime-$RUNTIME_VERSION-$arch"
    fetch "https://github.com/AppImage/appimagetool/releases/download/$APPIMAGETOOL_VERSION/appimagetool-$arch.AppImage" \
        "$appimagetool" "${APPIMAGETOOL_SHA256[$arch]}"
    fetch "https://github.com/AppImage/type2-runtime/releases/download/$RUNTIME_VERSION/runtime-$arch" \
        "$runtime" "${RUNTIME_SHA256[$arch]}"
    chmod 0755 "$appimagetool"

    python3 scripts/release/appdir.py "$stage" "$appdir"
    find "$appdir" -exec touch -h -d "@$SOURCE_DATE_EPOCH" {} +
    rm -f "$file" "$file.zsync"
    local args=(--runtime-file "$runtime" --no-appstream)
    if [ -n "${PICACHO_APPIMAGE_UPDATE:-}" ]; then
        args+=(--updateinformation "$PICACHO_APPIMAGE_UPDATE")
    fi
    # Extracted to run: CI's containers have no FUSE.
    APPIMAGE_EXTRACT_AND_RUN=1 ARCH=$arch "$appimagetool" "${args[@]}" "$appdir" "$file" >/dev/null
    # appimagetool writes the .zsync file beside the AppImage, or (older
    # ones) in the working folder.
    if [ ! -f "$file.zsync" ] && [ -f "$(basename "$file").zsync" ]; then
        mv "$(basename "$file").zsync" "$file.zsync"
    fi
    # What the update information names, the updaters download first.
    if [ -n "${PICACHO_APPIMAGE_UPDATE:-}" ] && [ ! -f "$file.zsync" ]; then
        die "no $file.zsync for the update information (is zsyncmake installed?)"
    fi
    chmod 0755 "$file"

    # It starts, finding every library it links, on its own (and in a
    # scratch home, never this user's mail).
    local home="$work/smoke-home"
    mkdir -p "$home"
    if ! env -i PATH=/usr/bin:/bin HOME="$home" XDG_DATA_HOME="$home/data" XDG_CONFIG_HOME="$home/config" \
        XDG_CACHE_HOME="$home/cache" XDG_STATE_HOME="$home/state" APPIMAGE_EXTRACT_AND_RUN=1 TMPDIR="$work" \
        "$file" --widget-json >"$work/smoke.json"; then
        die "$file doesn't start"
    fi
    python3 -c 'import json, sys; json.load(open(sys.argv[1]))' "$work/smoke.json" \
        || die "$file started, but didn't print its widget snapshot"
    # Its command line on PATH (AppRun's --install-cli) runs it too.
    if ! env -i PATH=/usr/bin:/bin HOME="$home" APPIMAGE_EXTRACT_AND_RUN=1 TMPDIR="$work" \
        "$file" --install-cli "$home/bin" >/dev/null \
        || ! env -i PATH=/usr/bin:/bin HOME="$home" XDG_DATA_HOME="$home/data" XDG_CONFIG_HOME="$home/config" \
            XDG_CACHE_HOME="$home/cache" XDG_STATE_HOME="$home/state" APPIMAGE_EXTRACT_AND_RUN=1 TMPDIR="$work" \
            "$home/bin/picacho" --widget-json >"$work/smoke-cli.json"; then
        die "$file --install-cli didn't write a command line that runs it"
    fi
    python3 -c 'import json, sys; json.load(open(sys.argv[1]))' "$work/smoke-cli.json" \
        || die "$file's command line didn't print its widget snapshot"
    echo "Built $file"
}

for f in "${formats[@]}"; do
    "build_$f"
done
