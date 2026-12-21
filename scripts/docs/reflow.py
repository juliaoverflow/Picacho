#!/usr/bin/env python3
"""Break long Markdown lines at sentence ends without changing the rendered page.

Agents find things with `rg -n` and read a few lines around the hit; a
paragraph kept on one 20 KB line defeats that. A soft line break renders as
a space, so splitting a paragraph between sentences changes nothing on GitHub.

    scripts/docs/reflow.py FILE...          rewrite in place
    scripts/docs/reflow.py --check FILE...  list lines still over the limit
"""

import re
import sys

LIMIT = 400
CHECK_LIMIT = 1500
# A continuation line must not start something CommonMark reads as a new block.
BLOCK_START = re.compile(r"^(?:[#>|<]|[-+*=_](?:\s|$)|\d{1,9}[.)](?:\s|$)|```|~~~)")
LIST_ITEM = re.compile(r"^(\s*)([-+*]|\d{1,9}[.)])(\s+)")


def split_points(line: str) -> list[int]:
    """Offsets just after '. ' or '; ' outside code spans and link targets."""
    points = []
    in_code = False
    paren = 0
    i = 0
    while i < len(line):
        c = line[i]
        if c == "`":
            run = len(line[i:]) - len(line[i:].lstrip("`"))
            in_code = not in_code
            i += run
            continue
        if not in_code:
            if c == "]" and line[i + 1 : i + 2] == "(":
                paren += 1
                i += 2
                continue
            if c == ")" and paren:
                paren -= 1
            elif paren == 0 and c in ".;" and line[i + 1 : i + 2] == " ":
                points.append(i + 2)
        i += 1
    return points


def reflow_line(line: str) -> list[str]:
    if len(line) <= LIMIT:
        return [line]
    m = LIST_ITEM.match(line)
    indent = " " * len(m.group(0)) if m else re.match(r"^\s*", line).group(0)
    out, start = [], 0
    for p in split_points(line):
        rest = line[p:]
        if not rest or BLOCK_START.match(rest) or rest.startswith(" "):
            continue
        if p - start < 80:
            continue
        out.append(line[start:p].rstrip())
        start = p
    out.append(line[start:])
    return [out[0]] + [indent + s for s in out[1:]]


def reflow(text: str) -> str:
    lines, fence = [], None
    for line in text.split("\n"):
        stripped = line.lstrip()
        if fence:
            if stripped.startswith(fence):
                fence = None
            lines.append(line)
            continue
        if stripped.startswith(("```", "~~~")):
            fence = stripped[:3]
            lines.append(line)
            continue
        if stripped.startswith(("|", "#", "<", ">")) or line.startswith("    ") and not LIST_ITEM.match(line):
            lines.append(line)
            continue
        lines.extend(reflow_line(line))
    return "\n".join(lines)


def main(argv: list[str]) -> int:
    check = argv[:1] == ["--check"]
    files = argv[1:] if check else argv
    bad = 0
    for path in files:
        with open(path, encoding="utf-8") as f:
            text = f.read()
        if check:
            fence = False
            for n, line in enumerate(text.split("\n"), 1):
                if line.lstrip().startswith(("```", "~~~")):
                    fence = not fence
                if not fence and len(line) > CHECK_LIMIT and not line.lstrip().startswith("|"):
                    print(f"{path}:{n}: {len(line)} characters (run scripts/docs/reflow.py {path})")
                    bad += 1
        else:
            new = reflow(text)
            if new != text:
                with open(path, "w", encoding="utf-8") as f:
                    f.write(new)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
