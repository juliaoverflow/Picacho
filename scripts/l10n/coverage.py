#!/usr/bin/env python3
"""How much of Picacho each language translates (run from anywhere).

  coverage.py                     a table: each language's translated messages
  coverage.py --check             the same, failing (exit 1) on what can't ship
  coverage.py --missing CODE      CODE's untranslated messages, file by file
  coverage.py --markdown FILE     also appends the table as Markdown to FILE
                                  (CI passes $GITHUB_STEP_SUMMARY)
  coverage.py --json FILE         also writes each language's counts as JSON

What fails --check:
  - a folder in locales/ that src/i18n/catalog.rs doesn't list, or one it
    lists that isn't there;
  - a language's .ftl files differing from English's (every file must be
    there, as the app builds them in, even if it holds only its header);
  - a message defined twice in a language;
  - a message English doesn't have (removed or renamed in English: Weblate's
    cleanup add-on drops these, or delete them by hand);
  - a complete language (catalog::COMPLETE) lacking any English message.

Community translations under way may lack messages; English shows instead.
The Rust tests (src/i18n/tests.rs, `cargo test i18n::`) check the rest: the
files parse, variables are English's, variant keys are kept, every message
formats, dates are patterns chrono can write.
"""
import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
LOCALES = ROOT / "locales"
CATALOG = ROOT / "src" / "i18n" / "catalog.rs"
SOURCE = "en"
# The app stores' listing (scripts/release/l10n.py), not built into the app.
STORE = "store/"

# A message (not a term, `-name`) starts a line: `id =` (Fluent's syntax).
MESSAGE = re.compile(r"^([a-zA-Z][a-zA-Z0-9_-]*)[ \t]*=", re.M)


def catalog():
    """catalog.rs's languages, in order, and its complete ones."""
    text = CATALOG.read_text(encoding="utf-8")

    def array(name):
        m = re.search(rf"pub const {name}: [^=]+= &?\[(.*?)\];", text, re.S)
        if not m:
            raise SystemExit(f"{CATALOG}: no {name}")
        return m.group(1)

    languages = re.findall(r'\("([^"]+)",\s*[A-Z_]+\)', array("LANGUAGES"))
    complete = re.findall(r'"([^"]+)"', array("COMPLETE"))
    return languages, complete


def files(code):
    """`code`'s .ftl files, by their path under locales/<code>."""
    folder = LOCALES / code
    return {p.relative_to(folder).as_posix(): p for p in sorted(folder.rglob("*.ftl"))}


def ids(path):
    """The message ids in a file, in order (duplicates kept)."""
    return MESSAGE.findall(path.read_text(encoding="utf-8"))


def survey():
    """Each language's counts and what's wrong with it."""
    languages, complete = catalog()
    errors = []
    on_disk = sorted(p.name for p in LOCALES.iterdir() if p.is_dir())
    for code in sorted(set(on_disk) - set(languages)):
        errors.append(f"locales/{code} isn't listed in src/i18n/catalog.rs's LANGUAGES")
    for code in sorted(set(languages) - set(on_disk)):
        errors.append(f"catalog.rs lists {code}, but locales/{code} doesn't exist")
    for code in complete:
        if code not in languages:
            errors.append(f"catalog.rs's COMPLETE names {code}, which LANGUAGES doesn't list")

    english_files = files(SOURCE)
    english = {}
    for name, path in english_files.items():
        for mid in ids(path):
            if mid in english:
                errors.append(f"{SOURCE}: {mid} is defined twice ({english[mid]} and {name})")
            english[mid] = name

    rows = []
    for code in languages:
        if code not in on_disk:
            continue
        ours_files = files(code)
        for name in sorted(set(english_files) - set(ours_files)):
            errors.append(f"locales/{code}/{name} is missing (start it with a header comment)")
        for name in sorted(set(ours_files) - set(english_files)):
            errors.append(f"locales/{code}/{name} isn't one of English's files")
        ours = {}
        for name, path in ours_files.items():
            for mid in ids(path):
                if mid in ours:
                    errors.append(f"{code}: {mid} is defined twice ({ours[mid]} and {name})")
                ours[mid] = name
                if mid not in english:
                    errors.append(f"locales/{code}/{name}: {mid} isn't an English message")
                elif english[mid] != name:
                    errors.append(
                        f"locales/{code}/{name}: {mid} belongs in {english[mid]}, as in English"
                    )
        missing = {}
        for mid, name in english.items():
            if mid not in ours:
                missing.setdefault(name, []).append(mid)
        # The app's messages; the app stores' listing (store/) apart.
        app = [mid for mid, name in english.items() if not name.startswith(STORE)]
        store = [mid for mid, name in english.items() if name.startswith(STORE)]
        translated = sum(1 for mid in app if mid in ours)
        listed = sum(1 for mid in store if mid in ours)
        is_complete = code in complete
        if is_complete and (translated < len(app) or listed < len(store)):
            errors.append(
                f"{code} is complete (catalog::COMPLETE) but lacks "
                f"{len(app) + len(store) - translated - listed} messages; "
                f"see coverage.py --missing {code}"
            )
        rows.append(
            {
                "code": code,
                "tier": "source" if code == SOURCE else "complete" if is_complete else "community",
                "translated": translated,
                "total": len(app),
                "percent": percent(translated, len(app)),
                "store": f"{listed}/{len(store)}",
                "missing": missing,
            }
        )
    return rows, errors


def percent(have, total):
    """Whole percent, rounded down so only all of them is 100 (as
    i18n::translated_percent writes it)."""
    if total == 0 or have >= total:
        return 100
    return min(99, have * 100 // total)


def bar(pct, width=20):
    full = pct * width // 100
    return "█" * full + "░" * (width - full)


def table(rows):
    lines = [f"{'Language':<10} {'Tier':<10} {'Translated':>13}  {'':<20} {'%':>3}  Store"]
    for r in rows:
        count = f"{r['translated']}/{r['total']}"
        lines.append(
            f"{r['code']:<10} {r['tier']:<10} {count:>13}  {bar(r['percent'])} "
            f"{r['percent']:>3}  {r['store']}"
        )
    return "\n".join(lines)


def markdown(rows, errors):
    out = [
        "## Translations",
        "",
        "| Language | Tier | Translated | | Store listing |",
        "|---|---|---:|---:|---:|",
    ]
    for r in rows:
        out.append(
            f"| `{r['code']}` | {r['tier']} | {r['translated']} / {r['total']} "
            f"| {r['percent']} % | {r['store']} |"
        )
    if errors:
        out += ["", "### Problems", ""] + [f"- {e}" for e in errors]
    return "\n".join(out) + "\n"


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--missing", metavar="CODE")
    parser.add_argument("--markdown", metavar="FILE")
    parser.add_argument("--json", metavar="FILE")
    args = parser.parse_args(argv[1:])

    rows, errors = survey()
    if args.missing:
        row = next((r for r in rows if r["code"] == args.missing), None)
        if row is None:
            raise SystemExit(f"no language {args.missing}")
        try:
            for name, mids in sorted(row["missing"].items()):
                print(f"{name} ({len(mids)})")
                for mid in mids:
                    print(f"  {mid}")
        except BrokenPipeError:
            pass
        return 0

    print(table(rows))
    for e in errors:
        # GitHub shows ::error lines as annotations.
        print(f"::error::{e}" if args.check else f"problem: {e}", file=sys.stderr)
    if args.markdown:
        with open(args.markdown, "a", encoding="utf-8") as f:
            f.write(markdown(rows, errors))
    if args.json:
        keys = ("tier", "translated", "total", "percent", "store")
        data = {r["code"]: {k: r[k] for k in keys} for r in rows}
        Path(args.json).write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")
    return 1 if args.check and errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
