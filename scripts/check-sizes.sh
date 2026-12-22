#!/bin/sh
# Fails when a file in scripts/size-limits.txt grows past its limit. These
# files cost agents (and people) the most to read; they may only shrink.
#   check-sizes.sh            check
#   check-sizes.sh --update   lower each limit to the file's current length
set -eu
cd "$(dirname "$0")/.."
limits=scripts/size-limits.txt
status=0
tmp=$(mktemp)
trap 'rm -f "$tmp"' EXIT
while IFS= read -r line; do
    case $line in '#'* | '') echo "$line" >>"$tmp"; continue ;; esac
    file=${line% *}
    max=${line##* }
    if [ ! -f "$file" ]; then
        [ "${1:-}" = --update ] || echo "$file: listed in $limits but gone (remove its line)" >&2
        [ "${1:-}" = --update ] || status=1
        continue
    fi
    n=$(wc -l <"$file" | tr -d ' ')
    if [ "$n" -gt "$max" ]; then
        echo "$file: $n lines, over its limit of $max. Move code into a sibling module instead of growing it." >&2
        status=1
    fi
    if [ "${1:-}" = --update ] && [ "$n" -lt "$max" ]; then max=$n; fi
    echo "$file $max" >>"$tmp"
done <"$limits"
[ "${1:-}" = --update ] && cat "$tmp" >"$limits"
exit $status
