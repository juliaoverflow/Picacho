#!/bin/sh
# Downloads a Marian checkpoint (Hugging Face's format, or HPLT's Marian files) into src/<model>/,
# for tool/ to pack: Helsinki-NLP's by name, others by "owner/name" (kept as
# src/owner--name):
#
#   sh fetch.sh opus-mt-de-en
#   sh fetch.sh gsarti/opus-mt-tc-base-en-ja
#
# Most OPUS-MT repositories have only pytorch_model.bin on main (an old
# pickle candle doesn't read); Hugging Face's bot converted them to
# safetensors in a pull request, which is used when main has none.
set -eu
model=$1
case "$model" in
    */*) repo=$model; model=$(printf '%s' "$model" | sed 's|/|--|') ;;
    *) repo="Helsinki-NLP/$model" ;;
esac
here=$(cd "$(dirname "$0")" && pwd)
dir="$here/src/$model"
mkdir -p "$dir"
# HPLT publishes Marian's own files: the .npz (its best checkpoint by chrF)
# and one SentencePiece model; tool/'s pack-marian packs them.
case "$repo" in
    HPLT/*)
        files=$(curl -fsSL "https://huggingface.co/api/models/$repo" \
            | python3 -c 'import json,sys; [print(s["rfilename"]) for s in json.load(sys.stdin)["siblings"] if s["rfilename"].endswith((".spm", "best-chrf.npz"))]')
        for f in $files; do
            [ -s "$dir/$f" ] || curl -fsSL -o "$dir/$f" "https://huggingface.co/$repo/resolve/main/$f"
        done
        exit 0
        ;;
esac
for f in config.json source.spm vocab.json; do
    curl -fsSL -o "$dir/$f" "https://huggingface.co/$repo/resolve/main/$f"
done
if [ -s "$dir/model.safetensors" ] || [ -s "$dir/pytorch_model.bin" ]; then
    exit 0
fi
if ! curl -fsSL -o "$dir/model.safetensors" "https://huggingface.co/$repo/resolve/main/model.safetensors"; then
    found=
    prs=$(curl -fsSL "https://huggingface.co/api/models/$repo/discussions?type=pull_request" \
        | python3 -c 'import json,sys; [print(d["num"]) for d in json.load(sys.stdin).get("discussions", []) if "safetensors" in d["title"].lower()]')
    for pr in $prs; do
        if curl -fsSL -o "$dir/model.safetensors" "https://huggingface.co/$repo/resolve/refs%2Fpr%2F$pr/model.safetensors"; then
            found=$pr
            break
        fi
    done
    if [ -z "$found" ]; then
        rm -f "$dir/model.safetensors"
        # A newer PyTorch checkpoint (a zip) reads too; the old pickle doesn't.
        curl -fsSL -o "$dir/pytorch_model.bin" "https://huggingface.co/$repo/resolve/main/pytorch_model.bin" \
            || { echo "$repo has no weights candle reads" >&2; exit 1; }
        echo "$model: weights from pytorch_model.bin"
    fi
    echo "$model: weights from pull request $found"
fi
