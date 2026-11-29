#!/usr/bin/env bash
# Builds the Flatpak from this checkout (uncommitted changes included) and
# installs it for this user, for testing. Run from anywhere:
#
#   scripts/flatpak-local.sh            # build and install
#   scripts/flatpak-local.sh --run      # then start it
#
# The build-time settings in .env (PICACHO_GOOGLE_CLIENT_ID, the Proton
# tokens…) are compiled in, as scripts/bundle.sh does: flatpak-builder's
# sandbox doesn't see this shell's environment, so they're written into a
# copy of the manifest that is deleted afterwards. Extra arguments go to
# flatpak-builder.
#
# The first build installs the GNOME SDK and Rust and compiles everything;
# later ones reuse them (.flatpak-builder/ccache/picacho) and compile only
# what changed.
set -euo pipefail
cd "$(dirname "$0")/.."

run=false
args=()
for a in "$@"; do
    if [ "$a" = --run ]; then run=true; else args+=("$a"); fi
done

if command -v flatpak-builder >/dev/null; then
    builder=(flatpak-builder)
elif flatpak info org.flatpak.Builder >/dev/null 2>&1; then
    builder=(flatpak run org.flatpak.Builder)
else
    echo "flatpak-builder is needed: install your distribution's package," >&2
    echo "or: flatpak install --user flathub org.flatpak.Builder" >&2
    exit 1
fi

manifest=packaging/flatpak/tech.pinal.picacho.yml
# Beside the original, which finds the source as ../.. (gitignored).
local_manifest=packaging/flatpak/.local-build.yml
trap 'rm -f "$local_manifest"' EXIT
python3 - "$manifest" "$local_manifest" <<'EOF'
import os, re, sys

source, target = sys.argv[1], sys.argv[2]
settings = {}
if os.path.exists(".env"):
    for line in open(".env", encoding="utf-8"):
        line = line.strip()
        if line.startswith("export "):
            line = line[len("export "):]
        m = re.match(r"(PICACHO_[A-Z0-9_]+)=(.*)$", line)
        if not m:
            continue
        value = m.group(2).strip()
        if len(value) >= 2 and value[0] == value[-1] and value[0] in "'\"":
            value = value[1:-1]
        if value:
            settings[m.group(1)] = value
text = open(source, encoding="utf-8").read()
lines = "".join(
    "        %s: '%s'\n" % (k, v.replace("'", "''")) for k, v in sorted(settings.items())
)
marker = "      env:\n"
if marker not in text:
    sys.exit("the manifest has no build-options env: to add .env's settings to")
open(target, "w", encoding="utf-8").write(text.replace(marker, marker + lines, 1))
print("Compiling in from .env: %s" % (", ".join(sorted(settings)) or "nothing"))
EOF

flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
"${builder[@]}" --user --install --force-clean --install-deps-from=flathub \
    ${args[@]+"${args[@]}"} build-dir "$local_manifest"

if $run; then
    exec flatpak run tech.pinal.picacho
fi
