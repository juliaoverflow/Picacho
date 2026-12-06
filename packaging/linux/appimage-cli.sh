#!/bin/sh
# Puts Picacho's command line on PATH for its AppImage, or takes it off.
# AppRun runs this for the AppImage's own options (the AppImage carries it
# as usr/share/picacho/cli/appimage-cli.sh, beside picacho-appimage):
#
#   Picacho.AppImage --install-cli [--force] [DIR]
#   Picacho.AppImage --uninstall-cli [DIR]
#
# Installing writes DIR/picacho (DIR: $XDG_BIN_HOME, else ~/.local/bin),
# the wrapper picacho-appimage with this AppImage's path ($APPIMAGE, which
# the AppImage's runtime sets) filled in. A `picacho` already there is
# replaced only when it's such a wrapper (an older AppImage's), unless
# --force; uninstalling removes it only then.
set -eu

here=$(cd -P -- "$(dirname -- "$0")" && pwd -P)
template=$here/picacho-appimage
# The line in every wrapper this writes, by which it knows its own.
marker='# picacho-appimage-cli:'

usage() {
    echo "usage: Picacho.AppImage --install-cli [--force] [DIR] | --uninstall-cli [DIR]" >&2
    exit 2
}

[ "$#" -ge 1 ] || usage
action=$1
shift
force=no
dir=
for arg in "$@"; do
    case $arg in
        --force) [ "$action" = --install-cli ] || usage; force=yes ;;
        -*) usage ;;
        *)
            [ -z "$dir" ] || usage
            dir=$arg
            ;;
    esac
done
if [ -z "$dir" ]; then
    dir=${XDG_BIN_HOME:-${HOME:?}/.local/bin}
fi
case $dir in
    /*) ;;
    *) dir=$(pwd -P)/$dir ;;
esac
target=$dir/picacho

# Whether $1 is a wrapper this wrote.
ours() {
    [ -f "$1" ] && [ ! -L "$1" ] && sed -n 2p -- "$1" | grep -q -F -- "$marker"
}

case $action in
    --uninstall-cli)
        if ours "$target"; then
            rm -f -- "$target"
            echo "Removed $target"
        else
            echo "No Picacho AppImage command line at $target."
        fi
        exit 0
        ;;
    --install-cli) ;;
    *) usage ;;
esac

appimage=${APPIMAGE:-}
case $appimage in
    /*) ;;
    *)
        echo "Picacho: --install-cli is for the AppImage (APPIMAGE isn't set by its runtime)" >&2
        exit 1
        ;;
esac
case $appimage$dir in
    *'
'*)
        echo "Picacho: a path with a line break can't be written into the command line's wrapper" >&2
        exit 1
        ;;
esac
if [ ! -f "$template" ]; then
    echo "Picacho: $template is missing" >&2
    exit 1
fi
if [ -d "$target" ] && [ ! -L "$target" ]; then
    echo "Picacho: $target is a folder" >&2
    exit 1
fi
if { [ -e "$target" ] || [ -L "$target" ]; } && ! ours "$target" && [ "$force" = no ]; then
    echo "Picacho: $target is already there and isn't Picacho's; --force replaces it" >&2
    exit 1
fi
mkdir -p -- "$dir"
# The path in single quotes, each of its own quotes as '\'' (the shell reads
# nothing inside single quotes), put in through awk's environment rather
# than its program or -v, which would read backslashes.
quoted="'$(printf '%s' "$appimage" | sed "s/'/'\\\\''/g")'"
partial=$target.partial.$$
trap 'rm -f -- "$partial"' EXIT
QUOTED=$quoted awk '$0 == "installed=" { print "installed=" ENVIRON["QUOTED"]; next } { print }' \
    "$template" > "$partial"
grep -q -x -F -- "installed=$quoted" "$partial" || {
    echo "Picacho: $template has no installed= line" >&2
    exit 1
}
chmod 0755 -- "$partial"
# Replaces a file there; a link is removed first, never followed into.
[ ! -L "$target" ] || rm -f -- "$target"
mv -f -- "$partial" "$target"
trap - EXIT
echo "Wrote $target, which runs $appimage"
case :${PATH:-}: in
    *:"$dir":*) ;;
    *) echo "$dir isn't on PATH: add it to use \`picacho\` from a terminal." ;;
esac
