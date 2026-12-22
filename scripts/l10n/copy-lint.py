#!/usr/bin/env python3
"""Fails on English interface text that breaks AGENTS.md's copy rules.

  copy-lint.py    lists each hit as file:line, exit 1 if any

Only message text is read, never ids or # comments. "Unlock" isn't banned:
Picacho unlocks real things (the app lock, security keys).
"""
import re
import sys
from pathlib import Path

BANNED = re.compile(
    r"\b(delve[sd]?|delving|seamless(?:ly)?|effortless(?:ly)?|streamlin(?:e|es|ed|ing)"
    r"|elevat(?:e|es|ed|ing)|empower(?:s|ed|ing)?|robust(?:ly)?|leverag(?:e|es|ed|ing)"
    r"|comprehensive(?:ly)?|crucial(?:ly)?|simply|we'?re sorry|sorry|oops)\b",
    re.IGNORECASE,
)
ID = re.compile(r"^-?[A-Za-z][A-Za-z0-9_-]*\s*=\s?")


def main() -> int:
    root = Path(__file__).resolve().parents[2] / "locales" / "en"
    hits = 0
    for path in sorted(root.glob("*.ftl")):
        for n, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            if line.lstrip().startswith("#"):
                continue
            text = ID.sub("", line, count=1)
            for m in BANNED.finditer(text):
                print(f"{path.relative_to(root.parents[1])}:{n}: \"{m.group(0)}\" (AGENTS.md: no AI-speak in copy)")
                hits += 1
    return 1 if hits else 0


if __name__ == "__main__":
    sys.exit(main())
