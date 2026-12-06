#!/bin/sh
# Puts Picacho's command line on PATH on macOS: a symbolic link named
# `picacho` to Picacho.app/Contents/Resources/bin/picacho (picacho-cli in
# the repository), which follows it back to the app. Shipped as
# Picacho.app/Contents/Resources/install-cli.sh (scripts/bundle.sh):
#
#   /Applications/Picacho.app/Contents/Resources/install-cli.sh [--force] [DIR]
#   /Applications/Picacho.app/Contents/Resources/install-cli.sh --uninstall [DIR]
#
# DIR is where the link goes: by default the first of /usr/local/bin and
# /opt/homebrew/bin that is there and writable, else ~/.local/bin (made if
# needed; add it to PATH). A folder only root may write to needs sudo.
#
# A `picacho` already in DIR is replaced only when it's a link to another
# Picacho.app's command line (an older copy, the app moved); anything else
# is left alone unless --force is given (a folder never). --uninstall
# removes the link from DIR (or from each of the folders above) only when
# it points into a Picacho.app.
set -eu

usage() {
    echo "usage: $0 [--force] [DIR] | --uninstall [DIR]" >&2
    exit 2
}

uninstall=no
force=no
dir=
for arg in "$@"; do
    case $arg in
        --uninstall) uninstall=yes ;;
        --force) force=yes ;;
        -h | --help) usage ;;
        -*) usage ;;
        *)
            [ -z "$dir" ] || usage
            dir=$arg
            ;;
    esac
done
[ "$uninstall" = no ] || [ "$force" = no ] || usage

# The launcher beside this script, by its real path (this script may be
# run through a link of its own).
here=$(cd -P -- "$(dirname -- "$0")" && pwd -P)
launcher=$here/bin/picacho
case $here in
    *.app/Contents/Resources) ;;
    *)
        echo "install-cli.sh: run the copy inside Picacho.app (Contents/Resources), not $here" >&2
        exit 1
        ;;
esac
if [ ! -x "$launcher" ]; then
    echo "install-cli.sh: $launcher is missing" >&2
    exit 1
fi

# Whether $1 is a link to a Picacho.app's command line.
ours() {
    [ -L "$1" ] || return 1
    case $(readlink -- "$1") in
        *.app/Contents/Resources/bin/picacho) return 0 ;;
        *) return 1 ;;
    esac
}

if [ "$uninstall" = yes ]; then
    if [ -n "$dir" ]; then
        set -- "$dir"
    else
        set -- /usr/local/bin /opt/homebrew/bin "$HOME/.local/bin"
    fi
    removed=no
    for d in "$@"; do
        if ours "$d/picacho"; then
            rm -f -- "$d/picacho"
            echo "Removed $d/picacho"
            removed=yes
        fi
    done
    [ "$removed" = yes ] || echo "No link to Picacho's command line was found."
    exit 0
fi

if [ -z "$dir" ]; then
    for d in /usr/local/bin /opt/homebrew/bin; do
        if [ -d "$d" ] && [ -w "$d" ]; then
            dir=$d
            break
        fi
    done
    if [ -z "$dir" ]; then
        dir=$HOME/.local/bin
        mkdir -p -- "$dir"
    fi
fi
case $dir in
    *'
'*)
        echo "install-cli.sh: the folder's name has a line break" >&2
        exit 1
        ;;
esac
if [ ! -d "$dir" ]; then
    echo "install-cli.sh: $dir isn't a folder" >&2
    exit 1
fi
if [ ! -w "$dir" ]; then
    echo "install-cli.sh: $dir isn't writable; run it with sudo, or name a folder of yours" >&2
    exit 1
fi
target=$dir/picacho
if [ -d "$target" ] && [ ! -L "$target" ]; then
    echo "install-cli.sh: $target is a folder" >&2
    exit 1
fi
if { [ -e "$target" ] || [ -L "$target" ]; } && ! ours "$target" && [ "$force" = no ]; then
    echo "install-cli.sh: $target is already there and isn't Picacho's; --force replaces it" >&2
    exit 1
fi
# -n: a link already there is replaced, never followed into.
ln -sfn -- "$launcher" "$target"
echo "Linked $target -> $launcher"
case :$PATH: in
    *:"$dir":*) ;;
    *) echo "$dir isn't on PATH: add it to use \`picacho\` from a terminal." ;;
esac
