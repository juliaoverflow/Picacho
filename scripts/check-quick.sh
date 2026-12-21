#!/bin/sh
# The rules from AGENTS.md that a script can hold, in a few seconds. Run by
# .githooks/pre-commit, CI and the pi extension in .pi/extensions/. Slow
# checks (clippy, tests) stay in "Before finishing".
cd "$(dirname "$0")/.."
status=0
sh scripts/check-patches.sh || status=1
python3 -I scripts/l10n/copy-lint.py || status=1
sh scripts/check-sizes.sh || status=1
python3 -I scripts/docs/reflow.py --check README.md docs/*.md docs/*/*.md || status=1
exit $status
