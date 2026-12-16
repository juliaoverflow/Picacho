"""Tracking number features for Vast Parcel v2.

This is the reference for `src/manage/local_ai/parcel.rs`: the app builds
the same features, with `lexicon_v2.json` compiled in, and `parity.json`
(written by `train.py`) holds examples both must agree on.
"""

import importlib.util
import json
import re
from pathlib import Path

HERE = Path(__file__).parent


def _otp_features():
    spec = importlib.util.spec_from_file_location("otp_features", HERE.parent / "otp" / "features.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


OTP = _otp_features()
DIM = 1 << 15
WINDOW = OTP.WINDOW
CONTEXT = OTP.CONTEXT
NEAR = OTP.NEAR
SUBJECT_WORDS = OTP.SUBJECT_WORDS
MAX_TEXT = OTP.MAX_TEXT
CLOSE = 60
LINE_CAP = 120
CLAUSE_CAP = 80

words = OTP.words
fnv1a = OTP.fnv1a


def vector(feats, dim=DIM):
    return OTP.vector(feats, dim)


LEXICON_V2 = json.loads((HERE / "lexicon_v2.json").read_text(encoding="utf-8"))

CLAUSE_BREAKS = frozenset("\n|,;•·—–.!?。，；！？()[]")

FOOTER_MARKERS = (
    "unsubscribe", "privacy policy", "terms of service", "terms and conditions",
    "all rights reserved", "©", "this email was sent", "you are receiving this email",
    "abmelden", "datenschutz", "impressum", "désinscrire", "se désabonner",
    "dar de baja", "配信停止", "退订", "수신거부",
)

PROMO_SHIP_PHRASES = (
    "free shipping", "free delivery", "free express", "free standard",
    "kostenloser versand", "versandkostenfrei", "envío gratis", "envío gratuito",
    "livraison gratuite", "spedizione gratuita", "gratis verzending",
    "darmowa dostawa", "送料無料", "免运费", "無料配送", "무료배송", "ücretsiz kargo",
)

TRACK_URL_MARKERS = (
    "track", "parcel", "ship", "deliver", "colis", "suivi", "sendung", "paket",
    "rastre", "seguimiento", "waybill", "ups.com", "fedex.com", "usps.com",
    "dhl.", "dpd.", "royalmail", "postnl", "inpost", "chronopost", "correos",
    "yamato", "canadapost", "purolator", "evri", "hermes", "gls-", "17track",
    "aftership", "narvar", "parcelapp", "shop.app", "postnord", "bpost", "auspost",
)

NONTRACK_URL_MARKERS = (
    "unsubscribe", "optout", "opt-out", "click", "pixel", "order", "invoice",
    "receipt", "account", "profile", "product", "item", "review", "survey",
    "cancel", "support", "ticket", "activate", "billing", "payment", "claim",
    "booking", "checkin", "login", "verify", "reset",
    "zoom.us", "teams.microsoft", "webex", "mailto:", "tel:",
)

CURRENCY_SYMBOLS = OTP.CURRENCY_SYMBOLS
CURRENCY_CODES = OTP.CURRENCY_CODES


def _compile_lexicon(lexicon):
    compiled = []
    for name, stems in lexicon:
        exact = frozenset(st[1:] for st in stems if st.startswith("="))
        prefix = tuple(st[1:] for st in stems if st.startswith("^"))
        subs = [st for st in stems if not st.startswith(("=", "^"))]
        sub_re = re.compile("|".join(re.escape(s) for s in subs)) if subs else None
        compiled.append((name, exact, prefix, sub_re))
    return compiled


_COMPILED_V2 = _compile_lexicon(LEXICON_V2)
_FOOTER_RE = re.compile("|".join(re.escape(m) for m in FOOTER_MARKERS))
_PROMO_SHIP_RE = re.compile("|".join(re.escape(p) for p in PROMO_SHIP_PHRASES))
_TRACK_URL_RE = re.compile("|".join(re.escape(m) for m in TRACK_URL_MARKERS))
_NONTRACK_URL_RE = re.compile("|".join(re.escape(m) for m in NONTRACK_URL_MARKERS))


def concepts_v2(ws):
    """The v2 parcel concepts named by any of the words, in lexicon order."""
    if not ws:
        return []
    ws_set = set(ws)
    joined = None
    found = []
    for name, exact, prefix, sub_re in _COMPILED_V2:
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


def _pattern(core):
    if core.isdigit():
        return "digits"
    if core.startswith("1Z") and len(core) >= 10:
        return "1z"
    if (
        len(core) == 13
        and core[:2].isascii() and core[:2].isalpha()
        and core[2:11].isascii() and core[2:11].isdigit()
        and core[11:].isascii() and core[11:].isalpha()
    ):
        return "s10"
    i = 0
    while i < len(core) and core[i].isascii() and core[i].isalpha():
        i += 1
    if 1 <= i <= 4 and i < len(core) and core[i:].isascii() and core[i:].isdigit():
        return "prefix_digits"
    j = len(core)
    while j > 0 and core[j - 1].isascii() and core[j - 1].isalpha():
        j -= 1
    if 0 < j < len(core) and len(core) - j <= 4 and core[:j].isascii() and core[:j].isdigit():
        return "digits_suffix"
    return "mixed"


def _is_clause_break(text, pos):
    c = text[pos]
    if c in CLAUSE_BREAKS:
        return True
    if c == "/":
        prev_ws = pos == 0 or text[pos - 1].isspace()
        next_ws = pos + 1 >= len(text) or text[pos + 1].isspace()
        return prev_ws or next_ws
    return False


OPEN_BRACKETS = frozenset("([（「【")


def _clause_left(text, start):
    lo = max(0, start - CLAUSE_CAP)
    i = start
    # Skip immediately adjacent whitespace and opening brackets so
    # "UPS (1Z...)" or "Track & Trace (9400...)" keeps its label in QCL,
    # while "Shipment 1Z... (Order 9865...)" still breaks at "(" for 9865...
    while i > lo and text[i - 1] in " \t\u00a0":
        i -= 1
    if i > lo and text[i - 1] in OPEN_BRACKETS:
        i -= 1
    while i > lo and not _is_clause_break(text, i - 1):
        i -= 1
    return text[i:start]


def _clause_right(text, end):
    hi = min(len(text), end + CLAUSE_CAP)
    i = end
    while i < hi and not _is_clause_break(text, i):
        i += 1
    return text[end:i]


def _prev_nonempty_line(text, before):
    p_end = before
    while p_end > 0 and text[p_end - 1] in " \t\r\n\u00a0":
        p_end -= 1
    if p_end == 0:
        return None, 0
    p_start = text.rfind("\n", 0, p_end) + 1
    line = text[max(p_start, p_end - LINE_CAP):p_end]
    return line, p_start


def _url_token(text, start, end):
    lo = max(0, start - 160)
    i = start
    while i > lo and not text[i - 1].isspace() and text[i - 1] not in "<>\"'()[]":
        i -= 1
    hi = min(len(text), end + 80)
    j = end
    while j < hi and not text[j].isspace() and text[j] not in "<>\"'()[]":
        j += 1
    prefix = text[i:start].lower()
    if not prefix:
        return None
    full = text[i:j].lower()
    if (
        "http://" in prefix or "https://" in prefix or "www." in prefix
        or prefix.startswith("mailto:") or prefix.startswith("tel:")
        or ("/" in prefix and any(ch in prefix for ch in "?=&."))
    ):
        return full
    return None


def _is_currency(text, start, end):
    i = start
    if i > 0 and text[i - 1] in (" ", "\u00a0"):
        i -= 1
    if i > 0 and text[i - 1] in CURRENCY_SYMBOLS:
        return True
    if i >= 3:
        w = text[i - 3:i].lower()
        if w in CURRENCY_CODES and (i == 3 or not text[i - 4].isalpha()):
            return True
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


def features(subject, text, start, end, num_cands=1):
    """The v2 feature strings of the candidate at text[start:end], where text
    is the subject, a newline, and the body."""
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

    core = "".join(c for c in code if not c.isspace() and c != "-")
    all_digits = bool(core) and core.isdigit()
    f.append("kind:digits" if all_digits else "kind:mixed")
    f.append("pat:" + _pattern(core))
    n = len(core)
    if n <= 15:
        f.append(f"len:{n}")
    elif n <= 18:
        f.append("len:16-18")
    elif n <= 24:
        f.append("len:19-24")
    else:
        f.append("len:25+")
    if " " in code or "-" in code:
        f.append("sep")

    line_start = text.rfind("\n", 0, start) + 1
    line_end = text.find("\n", end)
    if line_end < 0:
        line_end = len(text)
    raw_line = text[line_start:line_end]
    line = raw_line.strip()
    if line == code:
        f.append("ownline")
    f.append(f"line:{min(len(line) // 10, 10)}")
    if line.startswith(">"):
        f.append("ctx:quoted_line")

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

    for region, ws in (("QL", lw), ("QR", rw), ("QNL", lw[-NEAR:]), ("QNR", rw[:NEAR]), ("QS", sw)):
        for name in concepts_v2(ws):
            f.append(f"{region}:{name}")

    line_left = text[max(line_start, start - LINE_CAP):start]
    line_right = text[end:min(line_end, end + LINE_CAP)]
    clause_left = _clause_left(text, start)
    clause_right = _clause_right(text, end)
    regions = [
        ("QWL", left[-CLOSE:]),
        ("QWR", right[:CLOSE]),
        ("QLL", line_left),
        ("QLR", line_right),
        ("QCL", clause_left),
        ("QCR", clause_right),
        ("QWS", subject),
    ]
    if not line_left.strip() and line_start > 0:
        prev_line, p_start = _prev_nonempty_line(text, line_start - 1)
        if prev_line:
            regions.append(("QPL", prev_line))
            for w in words(prev_line)[-4:]:
                f.append("PL:" + w)
            if p_start > 0:
                prev2_line, _ = _prev_nonempty_line(text, p_start - 1)
                if prev2_line:
                    regions.append(("QPL2", prev2_line))
    for region, t in regions:
        for name in concepts_v2(words(t, pairs=False)):
            f.append(f"{region}:{name}")

    url = _url_token(text, start, end)
    if url is not None:
        f.append("ctx:in_url")
        if _TRACK_URL_RE.search(url):
            f.append("ctx:in_track_url")
        if _NONTRACK_URL_RE.search(url):
            f.append("ctx:in_nontrack_url")

    if start >= body_start and _FOOTER_RE.search(text[body_start:start].lower()):
        f.append("ctx:footer_zone")

    if _is_currency(text, start, end):
        f.append("ctx:currency")

    promo_scope = (subject + "\n" + left[-80:] + "\n" + right[:80]).lower()
    if _PROMO_SHIP_RE.search(promo_scope):
        f.append("ctx:promo_ship")

    return f
