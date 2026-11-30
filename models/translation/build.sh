#!/bin/sh
# Fetches, packs and lists every model in plan.tsv (or only those named):
#
#   sh build.sh                      # all of them
#   sh build.sh opus-mt-de-en ...    # these
#
# A model already packed in out/ isn't fetched or packed again; it and its
# pairs are listed again. Checkpoints in src/ can be deleted once packed.
# Models no longer in plan.tsv are taken out of catalog.json.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
cd "$here"
(cd tool && cargo build --release --quiet)
tool="$here/tool/target/release/picacho-translation-tool"
wanted="$*"
"$tool" prune plan.tsv
grep -v '^#' plan.tsv | grep -v '^$' | while IFS="$(printf '\t')" read -r from to model token note; do
    if [ -n "$wanted" ] && ! printf ' %s ' "$wanted" | grep -q " $model "; then
        continue
    fi
    if [ ! -s "out/$model-q8.picamt" ]; then
        # Others' models are named "owner/name" in plan.tsv, kept as owner--name.
        sh fetch.sh "$(printf '%s' "$model" | sed 's|--|/|')"
        if ls "src/$model"/*.npz >/dev/null 2>&1; then
            "$tool" pack-marian "src/$model" "$model"
        else
            "$tool" pack "src/$model" "$model"
        fi
    elif ! grep -q "\"id\": \"$model\"" catalog.json; then
        "$tool" relist "$model"
    fi
    if [ "$token" = - ]; then
        "$tool" pair "$from" "$to" "$model"
    else
        "$tool" pair "$from" "$to" "$model" "$token"
    fi
done
