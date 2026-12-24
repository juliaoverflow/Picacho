#!/bin/sh
# Fails when Cargo.toml takes a crate from a folder outside this repository
# (`path = "../…"`, or an absolute path). CI checks out this repository
# alone, so such a build can't be reproduced there, and a release built
# from it would come from an unpublished local tree. Patched crates come
# from git, pinned (see [patch] in Cargo.toml).
set -eu
cd "$(dirname "$0")/.."
# Report every problem, not just the first.
status=0
found=$(grep -nE 'path[[:space:]]*=[[:space:]]*"(\.\./|/|~)' Cargo.toml || true)
if [ -n "$found" ]; then
    echo "Cargo.toml takes crates from outside the repository:" >&2
    echo "$found" >&2
    echo "Point them at a published git commit instead." >&2
    status=1
fi
# Every git dependency is pinned to a commit: a branch or a repository's
# default branch moves under the build.
unpinned=$(grep -nE 'git[[:space:]]*=' Cargo.toml | grep -vE 'rev[[:space:]]*=[[:space:]]*"[0-9a-f]{40}"' || true)
if [ -n "$unpinned" ]; then
    echo "Cargo.toml has git dependencies without a pinned rev:" >&2
    echo "$unpinned" >&2
    echo "Use rev = \"<full commit hash>\" instead of a branch." >&2
    status=1
fi
# And the lockfile names no crate without a source but this one and the
# browser build's own small crates, which live in this repository (web/crates).
inside=$(for f in web/crates/*/Cargo.toml; do sed -n 's/^name = "\(.*\)"/\1/p' "$f" | head -1; done)
outside=$(awk '
    /^\[\[package\]\]/ { if (name != "" && !source) print name; name = ""; source = 0 }
    /^name = / { name = $3 }
    /^source = / { source = 1 }
    END { if (name != "" && !source) print name }
' Cargo.lock | tr -d '"' | grep -vx 'picacho' | grep -vxF "$inside" || true)
if [ -n "$outside" ]; then
    echo "Cargo.lock has crates with no source (local folders):" >&2
    echo "$outside" >&2
    status=1
fi
# The Flatpak builds with the GNOME SDK's Rust, so rust-version stays at it.
if ! grep -qx 'rust-version = "1.100.1"' Cargo.toml; then
    echo 'Cargo.toml: rust-version must stay "1.100.1" (the Flatpak builds with the GNOME SDK'"'"'s Rust).' >&2
    status=1
fi
# Our own bridge crates are changed upstream and pinned, never patched
# (AGENTS.md, "Our own libraries"), and both come from the same commit.
patched=$(awk '/^\[patch/ { p = 1; next } /^\[/ { p = 0 } p' Cargo.toml |
    grep -nE '^[[:space:]]*(safe_email_bridge|protected_email_bridge)[[:space:]]*=|Protected-Email-Bridge' || true)
if [ -n "$patched" ]; then
    echo "Cargo.toml patches safe_email_bridge/protected_email_bridge:" >&2
    echo "$patched" >&2
    echo "Change ../ProtectedEmailBridge, push it, and point both revs at the new commit." >&2
    status=1
fi
revs=$(grep -E '^(safe_email_bridge|protected_email_bridge)[[:space:]]*=' Cargo.toml |
    sed -nE 's/.*rev[[:space:]]*=[[:space:]]*"([0-9a-f]+)".*/\1/p' | sort -u)
if [ "$(printf '%s\n' "$revs" | grep -c .)" -ne 1 ]; then
    echo "safe_email_bridge and protected_email_bridge must share one rev, found:" >&2
    echo "$revs" >&2
    status=1
fi
exit $status
