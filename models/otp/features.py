"""Sign-in code candidates and their features.

This is the reference for `src/manage/local_ai/otp.rs`: the app finds
candidates and builds features exactly as here, so the model trained on
them scores the same numbers in the app. `parity.json`, written by
`train.py`, holds examples both must agree on.
"""

import json
import re
import unicodedata
from pathlib import Path

# Hashed feature space (a power of two) and context sizes.
BASE_DIM = 1 << 14
DIM = 1 << 15
WINDOW = 200
CONTEXT = 8
NEAR = 3
SUBJECT_WORDS = 16
# Candidates looked at per message, and the text they are looked for in.
MAX_CANDIDATES = 40
MAX_TEXT = 20000

# Standard and grouped candidates:
# - 2-4 hyphenated groups of 3-6 uppercase letters and digits with a letter
#   in them (Bluesky's "BAJ6K-654XM"),
# - three 2-digit groups split by spaces ("48 29 13"),
# - two groups of 3-4 digits split by space/hyphen ("482 913", "482-913"),
# - two space-separated 3-4 char uppercase/digit groups each with a digit ("A1B 2C3"),
# - 4-10 uppercase letters and digits (at least one digit), or 4-10 digits in any script;
# optionally after a short uppercase prefix and hyphen ("G-123456").
_ALNUM34 = r"(?:\d[A-Z0-9]{2,3}|[A-Z]\d[A-Z0-9]{1,2}|[A-Z]{2}\d[A-Z0-9]?|[A-Z]{3}\d)"
CANDIDATE = re.compile(
    r"(?:^|[^A-Za-z0-9])((?:[A-Z]{1,3}-)?(?:"
    r"[A-Z0-9]{3,6}(?:-[A-Z0-9]{3,6}){1,3}"
    r"|\d{2}[ \u00a0]\d{2}[ \u00a0]\d{2}"
    r"|\d{3,4}[ \-\u00a0]\d{3,4}"
    r"|" + _ALNUM34 + r"[ \u00a0]" + _ALNUM34 +
    r"|[A-Z0-9]{4,10}"
    r"|\d{4,10}))"
)
# The two digit groups a code may be split into.
DIGIT_GROUPS = re.compile(r"\d{3,4}[ \-\u00a0]\d{3,4}")
HSEP = set(" \t\u00a0\u2009\u200a\u202f")

# Scripts written without spaces between words: Hiragana, Katakana, CJK
# ideographs, Thai, Lao, Khmer and Myanmar. Their words are taken as
# overlapping pairs of characters.
DENSE = [
    (0x0E00, 0x0EFF), (0x1000, 0x109F), (0x1780, 0x17FF), (0x3040, 0x30FF),
    (0x3400, 0x4DBF), (0x4E00, 0x9FFF), (0xF900, 0xFAFF), (0xFF66, 0xFF9F),
]

US_STATES = frozenset({
    "AL", "AK", "AZ", "AR", "CA", "CO", "CT", "DE", "FL", "GA",
    "HI", "ID", "IL", "IN", "IA", "KS", "KY", "LA", "ME", "MD",
    "MA", "MI", "MN", "MS", "MO", "MT", "NE", "NV", "NH", "NJ",
    "NM", "NY", "NC", "ND", "OH", "OK", "OR", "PA", "RI", "SC",
    "SD", "TN", "TX", "UT", "VT", "VA", "WA", "WV", "WI", "WY",
    "DC", "PR",
})

ZIP_LABEL_WORDS = frozenset({
    "zip", "zipcode", "postcode", "postal", "plz", "postleitzahl", "cep",
    "郵便番号", "邮编", "邮政编码", "郵遞區號", "우편번호",
})

NON_OTP_CODE_PHRASES = (
    "zip code", "postal code", "post code", "area code", "country code",
    "promo code", "promotional code", "coupon code", "discount code",
    "voucher code", "gift code", "offer code", "referral code",
    "error code", "status code", "exit code", "http code",
    "source code", "dress code", "color code", "colour code",
    "product code", "item code", "tracking code", "qr code", "bar code",
    "swift code", "bic code", "sort code", "routing code", "branch code",
    "bank code", "airport code", "course code", "tax code", "building code",
    "redeem code", "partner code", "código postal", "code postal",
    "codice postale", "código promocional", "código de descuento",
    "code promo", "gutscheincode", "rabattcode", "промокод", "код ошибки",
    "クーポンコード", "优惠码", "할인코드", "kode pos",
)

CURRENCY_SYMBOLS = frozenset("$€£¥₹₩₽฿₫₱₺₴")
CURRENCY_CODES = frozenset({
    "usd", "eur", "gbp", "cad", "aud", "chf", "jpy", "cny", "inr",
    "krw", "pln", "sek", "nok", "dkk", "brl", "mxn",
})

DIGEST_DOC_MARKERS = (
    "digest", "quora", "newsletter", "substack", "roundup",
    "daily brief", "weekly summary", "weekly recap", "daily recap",
    "дайджест", "ダイジェスト",
)

# v1 lexicon kept intact for `base_features` (used by parcel-v1).
LEXICON = json.loads((Path(__file__).parent / "lexicon.json").read_text(encoding="utf-8"))
# v2 lexicon used by Veil OTP v2.
LEXICON_V2 = json.loads((Path(__file__).parent / "lexicon_v2.json").read_text(encoding="utf-8"))

_ASCII_WORD_RE = re.compile(r"[a-z0-9_]+")
_NON_OTP_RE = re.compile("|".join(re.escape(p) for p in NON_OTP_CODE_PHRASES))
_DIGEST_DOC_RE = re.compile("|".join(re.escape(m) for m in DIGEST_DOC_MARKERS))


def _compile_lexicon(lexicon):
    compiled = []
    for name, stems in lexicon:
        exact = frozenset(st[1:] for st in stems if st.startswith("="))
        prefix = tuple(st[1:] for st in stems if st.startswith("^"))
        subs = [st for st in stems if not st.startswith(("=", "^"))]
        sub_re = re.compile("|".join(re.escape(s) for s in subs)) if subs else None
        compiled.append((name, exact, prefix, sub_re))
    return compiled


_COMPILED_V1 = _compile_lexicon(LEXICON)
_COMPILED_V2 = _compile_lexicon(LEXICON_V2)


def _concepts_compiled(ws, compiled):
    if not ws:
        return []
    ws_set = set(ws)
    joined = None
    found = []
    for name, exact, prefix, sub_re in compiled:
        if exact and not exact.isdisjoint(ws_set):
            found.append(name)
            continue
        if prefix and any(w.startswith(prefix) for w in ws_set):
            found.append(name)
            continue
        if sub_re is not None:
            if joined is None:
                joined = " ".join(ws_set)
            if sub_re.search(joined):
                found.append(name)
    return found


def concepts(ws):
    """The v1 concepts named by any of the words, in lexicon order."""
    return _concepts_compiled(ws, _COMPILED_V1)


def concepts_v2(ws):
    """The v2 concepts named by any of the words, in lexicon order."""
    return _concepts_compiled(ws, _COMPILED_V2)


def _is_joined(c):
    o = ord(c)
    return (
        (c.isascii() and c.isalnum())
        or c.isdigit()
        or (0x00C0 <= o <= 0x024F and c.isalpha())
        or (0x1E00 <= o <= 0x1EFF and c.isalpha())
    )


def _is_split_char(c):
    return ("A" <= c <= "Z") or c.isdigit()


def _is_long_number_boundary(text, s, e):
    before = text[s - 1] if s > 0 else ""
    before2 = text[s - 2] if s > 1 else ""
    after = text[e] if e < len(text) else ""
    after2 = text[e + 1] if e + 1 < len(text) else ""
    if before in "-./:,+" and before != "" and before2.isdigit():
        return True
    if after in "-./:," and after != "" and after2.isdigit():
        return True
    if before == "+":
        return True
    return False


def _scan_horiz_split(text):
    """Single-character split codes on one line: '4 8 2 9 1 3', 'A B 1 2 C D',
    '4 8 2 - 9 1 3', '4-8-2-9-1-3', '4  8  2  9  1  3'."""
    n = len(text)
    out = []
    i = 0
    while i < n:
        c = text[i]
        if not _is_split_char(c) or (i > 0 and _is_joined(text[i - 1])) or (i + 1 < n and _is_joined(text[i + 1])):
            i += 1
            continue
        positions = [i]
        cur = i + 1
        while cur < n:
            j = cur
            hcount = 0
            while j < n and text[j] in HSEP and hcount < 4:
                j += 1
                hcount += 1
            if j < n and text[j] == "-" and hcount <= 2:
                j += 1
                h2 = 0
                while j < n and text[j] in HSEP and h2 < 2:
                    j += 1
                    h2 += 1
            elif hcount == 0:
                break
            if j < n and _is_split_char(text[j]) and (j + 1 == n or not _is_joined(text[j + 1])):
                positions.append(j)
                cur = j + 1
            else:
                break
        if 4 <= len(positions) <= 8:
            s, e = positions[0], positions[-1] + 1
            if any(text[p].isdigit() for p in positions) and not _is_long_number_boundary(text, s, e):
                out.append((s, e))
        i = positions[-1] + 1
    return out


def _scan_vert_split(text):
    """Single-character codes with each character on its own line (as
    `html_to_text` produces when each digit sits in its own `<div>` or `<p>`)."""
    lines = []
    pos = 0
    for line in text.split("\n"):
        lines.append((pos, line))
        pos += len(line) + 1

    out = []
    run = []
    blanks = 0

    def flush():
        if 4 <= len(run) <= 8 and any(text[p].isdigit() for p in run):
            out.append((run[0], run[-1] + 1))
        run.clear()

    for start, line in lines:
        stripped = line.strip(" \t\u00a0\u2009\u200a\u202f\r")
        if not stripped:
            if run:
                blanks += 1
                if blanks > 1:
                    flush()
                    blanks = 0
            continue
        if len(stripped) == 1 and _is_split_char(stripped[0]):
            char_pos = start + line.index(stripped[0])
            run.append(char_pos)
            blanks = 0
        else:
            if run:
                flush()
            blanks = 0
    if run:
        flush()
    return out


def candidates(text):
    """(start, end) of each candidate in `text`, in code points."""
    text = text[:MAX_TEXT]
    pass1 = []
    for m in CANDIDATE.finditer(text):
        s, e = m.start(1), m.end(1)
        code = m.group(1)
        if e < len(text) and text[e].isascii() and text[e].isalnum():
            continue
        core = code.split("-", 1)[1] if re.match(r"[A-Z]{1,3}-", code) else code
        if not any(c.isdigit() for c in core):
            continue
        # Hyphenated groups need a letter, unless they are two digit groups:
        # "94043-1351" or "12345-678" are a postcode or part of a number.
        if "-" in core and not any("A" <= c <= "Z" for c in core) and not DIGIT_GROUPS.fullmatch(core):
            continue
        # Two space-separated alphanumeric groups need a digit in both halves
        # so "MAY 2025", "CA 94041", "USD 1500" are never matched.
        if (" " in core or "\u00a0" in core) and any("A" <= c <= "Z" for c in core):
            parts = re.split(r"[ \u00a0]", core)
            if not all(any(c.isdigit() for c in part) for part in parts):
                continue
        if _is_long_number_boundary(text, s, e):
            continue
        # Parts of multi-group phone or meeting numbers ("812 3456 7890", "06 12 34 56 78").
        if " " in core or "\u00a0" in core:
            before = text[s - 1] if s > 0 else ""
            before2 = text[s - 2] if s > 1 else ""
            after = text[e] if e < len(text) else ""
            after2 = text[e + 1] if e + 1 < len(text) else ""
            if before in (" ", "\u00a0") and before2.isdigit():
                continue
            if after in (" ", "\u00a0") and after2.isdigit():
                continue
        pass1.append((s, e))

    out = list(pass1)
    for span in _scan_horiz_split(text) + _scan_vert_split(text):
        s, e = span
        if not any(s < pe and ps < e for ps, pe in out):
            out.append(span)

    out.sort(key=lambda pair: pair[0])
    return out[:MAX_CANDIDATES]


_IS_WORD_CACHE = {}
_IS_DENSE_CACHE = {}


def is_word(c):
    v = _IS_WORD_CACHE.get(c)
    if v is None:
        v = c == "_" or unicodedata.category(c)[0] in "LNM"
        _IS_WORD_CACHE[c] = v
    return v


def is_dense(c):
    v = _IS_DENSE_CACHE.get(c)
    if v is None:
        o = ord(c)
        v = any(a <= o <= b for a, b in DENSE)
        _IS_DENSE_CACHE[c] = v
    return v


def words(text, pairs=True):
    """Lowercase words: runs of letters, marks, digits and underscores, with
    runs in scripts written without spaces split into pairs of characters
    (or, without `pairs`, kept whole, so that concepts can be looked for in
    them: "ワンタイムコード" names *once* and *code*)."""
    if text.isascii():
        return _ASCII_WORD_RE.findall(text.lower())
    out = []
    run = []

    def flush():
        start = 0
        for i in range(1, len(run) + 1):
            if i == len(run) or is_dense(run[i]) != is_dense(run[start]):
                seg = "".join(run[start:i])
                if pairs and is_dense(run[start]) and len(seg) > 1:
                    out.extend(seg[j:j + 2] for j in range(len(seg) - 1))
                else:
                    out.append(seg)
                start = i
        run.clear()

    for c in text.lower():
        if is_word(c):
            run.append(c)
        elif run:
            flush()
    if run:
        flush()
    return out


def shape(code):
    out = []
    in_ws = False
    for c in code:
        if c.isdigit():
            out.append("9")
            in_ws = False
        elif "A" <= c <= "Z":
            out.append("A")
            in_ws = False
        elif c.isspace():
            if not in_ws:
                out.append(" ")
                in_ws = True
        else:
            out.append(c)
            in_ws = False
    return "".join(out)


def _shape_v1(code):
    out = []
    for c in code:
        if c.isdigit():
            out.append("9")
        elif "A" <= c <= "Z":
            out.append("A")
        else:
            out.append(c)
    return "".join(out)


def base_features(subject, text, start, end):
    """The v1 feature strings of text[start:end], kept intact for parcel-v1."""
    code = text[start:end]
    left = text[max(0, start - WINDOW):start]
    right = text[end:end + WINDOW]
    lw = words(left)[-CONTEXT:]
    rw = words(right)[:CONTEXT]
    f = []
    for w in lw:
        f.append("L:" + w)
        f.append("LP:" + w[:4])
    for w in rw:
        f.append("R:" + w)
        f.append("RP:" + w[:4])
    for i, w in enumerate(reversed(lw[-NEAR:])):
        f.append(f"L{i}:{w}")
    for i, w in enumerate(rw[:NEAR]):
        f.append(f"R{i}:{w}")
    if len(lw) >= 2:
        f.append(f"LB:{lw[-2]}_{lw[-1]}")
    if len(rw) >= 2:
        f.append(f"RB:{rw[0]}_{rw[1]}")
    prev = left.rstrip()[-1:]
    nxt = right.lstrip()[:1]
    f.append("P:" + prev.lower())
    f.append("N:" + nxt.lower())
    f.append("shape:" + _shape_v1(code))
    alnum = sum(1 for c in code if c.isalnum())
    f.append(f"len:{alnum}")
    core = code.replace(" ", "").replace("-", "")
    f.append("kind:digits" if core.isdigit() else "kind:mixed")
    if " " in code or "-" in code:
        f.append("sep")
    line_start = text.rfind("\n", 0, start) + 1
    line_end = text.find("\n", end)
    if line_end < 0:
        line_end = len(text)
    line = text[line_start:line_end].strip()
    if line == code:
        f.append("ownline")
    f.append(f"line:{min(len(line) // 10, 10)}")
    if start < len(subject):
        f.append("insubject")
    sw = words(subject)[:SUBJECT_WORDS]
    for w in sw:
        f.append("S:" + w)
        f.append("SP:" + w[:4])
    for region, ws in (("CL", lw), ("CR", rw), ("CS", sw), ("CNL", lw[-NEAR:]), ("CNR", rw[:NEAR])):
        for name in concepts(ws):
            f.append(f"{region}:{name}")
    for region, t in (("CWL", left), ("CWR", right), ("CWS", subject)):
        for name in concepts(words(t, pairs=False)):
            f.append(f"{region}:{name}")
    return f


def _is_us_state_zip(text, start, code):
    if len(code) != 5 or not (code.isascii() and code.isdigit()):
        return False
    i = start
    spaces = 0
    while i > 0 and text[i - 1] in (" ", "\u00a0") and spaces < 2:
        i -= 1
        spaces += 1
    if spaces == 0 or i < 2:
        return False
    st = text[i - 2:i]
    if st not in US_STATES:
        return False
    if i > 2 and text[i - 3].isascii() and text[i - 3].isalpha():
        return False
    return True


def _is_in_url(text, start):
    i = start
    limit = max(0, start - 120)
    while i > limit and not text[i - 1].isspace() and text[i - 1] not in "<>\"'()[]":
        i -= 1
    tok = text[i:start].lower()
    if not tok:
        return False
    if "http://" in tok or "https://" in tok or "www." in tok:
        return True
    return "/" in tok and any(ch in tok for ch in "?=&.")


def _is_currency(text, start, end):
    # Immediately before (skipping up to 1 horizontal space)
    i = start
    if i > 0 and text[i - 1] in (" ", "\u00a0"):
        i -= 1
    if i > 0 and text[i - 1] in CURRENCY_SYMBOLS:
        return True
    if i >= 3:
        w = text[i - 3:i].lower()
        if w in CURRENCY_CODES and (i == 3 or not text[i - 4].isalpha()):
            return True
    # Immediately after (skipping up to 1 horizontal space)
    j = end
    if j < len(text) and text[j] in (" ", "\u00a0"):
        j += 1
    if j < len(text) and (text[j] == "%" or text[j] in CURRENCY_SYMBOLS):
        return True
    if j + 3 <= len(text):
        w = text[j:j + 3].lower()
        if w in CURRENCY_CODES and (j + 3 == len(text) or not text[j + 3].isalpha()):
            return True
    return False


def _sentence_left(text, start):
    lo = max(0, start - WINDOW)
    i = start
    while i > lo:
        c = text[i - 1]
        if c in "\n.!?。！？":
            break
        i -= 1
    return text[i:start]


def _sentence_right(text, end):
    hi = min(len(text), end + WINDOW)
    i = end
    while i < hi:
        c = text[i]
        if c in "\n.!?。！？":
            break
        i += 1
    return text[end:i]


def features(subject, text, start, end, num_cands=1):
    """The v2 feature strings of the candidate at text[start:end], where text is
    the subject, a newline, and the body."""
    code = text[start:end]
    left = text[max(0, start - WINDOW):start]
    right = text[end:end + WINDOW]
    lw = words(left)[-CONTEXT:]
    rw = words(right)[:CONTEXT]
    f = []
    for w in lw:
        f.append("L:" + w)
        f.append("LP:" + w[:4])
    for w in rw:
        f.append("R:" + w)
        f.append("RP:" + w[:4])
    for i, w in enumerate(reversed(lw[-NEAR:])):
        f.append(f"L{i}:{w}")
    for i, w in enumerate(rw[:NEAR]):
        f.append(f"R{i}:{w}")
    # Multi-step bigrams on left and right to catch phrases like "zip code is",
    # "verification code is", "answered by", "read more".
    lw_tail = lw[-4:]
    for i in range(len(lw_tail) - 1):
        f.append(f"LB:{lw_tail[i]}_{lw_tail[i + 1]}")
    if len(lw) >= 2:
        f.append(f"LB0:{lw[-2]}_{lw[-1]}")
    rw_head = rw[:4]
    for i in range(len(rw_head) - 1):
        f.append(f"RB:{rw_head[i]}_{rw_head[i + 1]}")
    if len(rw) >= 2:
        f.append(f"RB0:{rw[0]}_{rw[1]}")
    prev = left.rstrip()[-1:]
    nxt = right.lstrip()[:1]
    f.append("P:" + prev.lower())
    f.append("N:" + nxt.lower())
    f.append("shape:" + shape(code))
    alnum = sum(1 for c in code if c.isalnum())
    f.append(f"len:{alnum}")
    core = "".join(c for c in code if not c.isspace() and c != "-")
    all_digits = bool(core) and core.isdigit()
    f.append("kind:digits" if all_digits else "kind:mixed")
    has_sep = any(c.isspace() or c == "-" for c in code)
    if has_sep:
        f.append("sep")
        parts = [p for p in re.split(r"[\s\-]+", code) if p]
        if len(parts) >= 4 and all(len(p) == 1 for p in parts):
            f.append("split:chars")
        elif len(parts) >= 2:
            f.append("split:groups")
    if "\n" in code:
        f.append("split:lines")
    if re.match(r"^[A-Z]{1,3}-", code):
        f.append("has_prefix")
    if all_digits and core.isascii():
        if len(core) == 4 and 1900 <= int(core) <= 2099:
            f.append("is_year")
        if len(core) >= 4 and core.endswith("000"):
            f.append("round:000")
        elif len(core) >= 4 and core.endswith("00"):
            f.append("round:00")
        if core.startswith("0"):
            f.append("leading_zero")

    line_start = text.rfind("\n", 0, start) + 1
    line_end = text.find("\n", end)
    if line_end < 0:
        line_end = len(text)
    line = text[line_start:line_end].strip()
    if line == code:
        f.append("ownline")
    f.append(f"line:{min(len(line) // 10, 10)}")

    subj_len = len(subject)
    body_start = min(len(text), subj_len + 1)
    body_len = len(text) - body_start
    if start < subj_len:
        f.append("insubject")
        f.append("pos_abs:0")
    else:
        off = start - body_start
        if off < 100:
            f.append("pos_abs:1")
        elif off < 300:
            f.append("pos_abs:2")
        elif off < 700:
            f.append("pos_abs:3")
        elif off < 1500:
            f.append("pos_abs:4")
        else:
            f.append("pos_abs:5")
        if body_len > 0:
            f.append(f"pos_rel:{min((off * 5) // body_len, 4)}")

    if body_len == 0:
        f.append("body_len:0")
    elif body_len < 250:
        f.append("body_len:1")
    elif body_len < 700:
        f.append("body_len:2")
    elif body_len < 1800:
        f.append("body_len:3")
    else:
        f.append("body_len:4")

    if num_cands <= 1:
        f.append("ncands:1")
    elif num_cands <= 3:
        f.append("ncands:2-3")
    elif num_cands <= 7:
        f.append("ncands:4-7")
    else:
        f.append("ncands:8+")

    sw = words(subject)[:SUBJECT_WORDS]
    for w in sw:
        f.append("S:" + w)
        f.append("SP:" + w[:4])
    sw_head = sw[:8]
    for i in range(len(sw_head) - 1):
        f.append(f"SB:{sw_head[i]}_{sw_head[i + 1]}")

    # v2 concepts across near, window, same-line, and same-sentence regions.
    for region, ws in (("CL", lw), ("CR", rw), ("CS", sw), ("CNL", lw[-NEAR:]), ("CNR", rw[:NEAR])):
        for name in concepts_v2(ws):
            f.append(f"{region}:{name}")

    line_left = text[line_start:start]
    line_right = text[end:line_end]
    sent_left = _sentence_left(text, start)
    sent_right = _sentence_right(text, end)
    regions = [
        ("CWL", left), ("CWR", right), ("CWS", subject),
        ("CLL", line_left), ("CLR", line_right),
        ("CSL", sent_left), ("CSR", sent_right),
    ]
    # When the candidate starts its own line (as boxed/split codes often do),
    # look at the immediately preceding non-empty line for its label.
    if not line_left.strip() and line_start > 0:
        p_end = line_start - 1
        while p_end > 0 and text[p_end - 1] in " \t\r\n\u00a0":
            p_end -= 1
        p_start = text.rfind("\n", 0, p_end) + 1
        prev_line = text[max(p_start, p_end - 120):p_end]
        if prev_line:
            regions.append(("CPL", prev_line))
    for region, t in regions:
        for name in concepts_v2(words(t, pairs=False)):
            f.append(f"{region}:{name}")

    # High-precision structural context cues (soft features).
    if _is_us_state_zip(text, start, code):
        f.append("ctx:us_state_zip")
    near_left = left[-45:].lower()
    if any(w in ZIP_LABEL_WORDS for w in words(near_left, pairs=False)):
        f.append("ctx:zip_label")
    if _NON_OTP_RE.search(near_left):
        f.append("ctx:non_otp_code")
    if _is_in_url(text, start):
        f.append("ctx:in_url")
    near_copy = text[max(0, start - 14):start].lower()
    if "©" in near_copy or "(c)" in near_copy or "copyright" in near_copy:
        f.append("ctx:copyright")
    if _is_currency(text, start, end):
        f.append("ctx:currency")
    doc_head = (subject + "\n" + text[body_start:body_start + 300]).lower()
    if _DIGEST_DOC_RE.search(doc_head):
        f.append("ctx:digest_doc")

    return f


def fnv1a(s):
    h = 0x811C9DC5
    for b in s.encode("utf-8"):
        h ^= b
        h = (h * 0x01000193) & 0xFFFFFFFF
    return h


def vector(feats, dim=DIM):
    """Sparse, L2-normalized counts: {index: value}."""
    counts = {}
    for s in feats:
        i = fnv1a(s) & (dim - 1)
        counts[i] = counts.get(i, 0.0) + 1.0
    norm = sum(v * v for v in counts.values()) ** 0.5
    return {i: v / norm for i, v in counts.items()} if norm else {}
