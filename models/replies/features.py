"""What the reply model reads in a message.

This is the reference for `src/manage/local_ai/replies.rs`: the app cleans
messages and builds features exactly as here, with lexicon.json compiled in,
so the model scores the same message the same way in the app. parity.json,
written by train.py, holds examples both must agree on.

Words are the sign-in code model's (../otp/features.py): lowercase runs of
letters, marks and digits, with scripts written without spaces (Chinese,
Japanese, Thai...) split into overlapping pairs of characters. The features
of a message are its subject's words, 4-char prefixes and bigrams; its body's
words, prefixes and bigrams; the words, prefixes and concepts of lines that
ask something; the words and concepts of the closing substantive line; the
concepts (lexicon.json) of the body and subject; question/exclamation counts;
length; reply/forward/bracket tags; quoted-thread cues; clock times; URLs,
currency amounts, percentages, #numbers, standalone numeric codes, ALL-CAPS
subject words, and emoji groups. Everything is hashed into DIM slots.
"""

import importlib.util
import json
from pathlib import Path

HERE = Path(__file__).parent


def _otp_features():
    spec = importlib.util.spec_from_file_location("otp_features", HERE.parent / "otp" / "features.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


OTP = _otp_features()
words = OTP.words
fnv1a = OTP.fnv1a

# Hashed feature space (a power of two), and how much of a message is read.
DIM = 1 << 17
MAX_TEXT = 4000
SUBJECT_WORDS = 16
BODY_WORDS = 160
BODY_PREFIX_WORDS = 80
QUESTION_LINES = 4
QUESTION_WORDS = 24
LAST_LINE_WORDS = 24
QUESTION_MARKS = "?？؟¿;"

CURRENCY = "$€£¥₹₽₩₺₫฿₪₴৳₱"
REPLY_PREFIXES = ("re:", "aw:", "sv:", "odp:", "antw:", "回复:", "答复:", "rif:")
FWD_PREFIXES = ("fw:", "fwd:", "wg:", "tr:", "rv:", "转发:", "轉寄:", "vs:", "vl:")
MOBILE_SIGS = (
    "sent from my iphone",
    "sent from my ipad",
    "sent from my android",
    "get outlook for ios",
    "get outlook for android",
    "envoyé de mon iphone",
    "von meinem iphone gesendet",
    "enviado desde mi iphone",
)
EMOJI_GROUPS = (
    ("emo_bday", "🎂🎁🎈"),
    ("emo_party", "🎉🥳🎊🥂🍻"),
    ("emo_thanks", "🙏💐❤"),
    ("emo_sad", "😢😭💔😔😞"),
    ("emo_sick", "🤒😷🤧🤮"),
    ("emo_ok", "👍👌✅🙌"),
    ("emo_promo", "🔥🛍💸🏷⚡🚨"),
)

# Concepts that carry across languages (invite, sorry, sick, deadline...),
# each with stems in every language; "=" marks a stem that must be a whole
# word, "^" one a word must start with, and a stem with a space is looked
# for across words ("how are you"). The app reads the same file.
LEXICON = json.loads((HERE / "lexicon.json").read_text(encoding="utf-8"))

# Precompiled per-concept tables for fast exact matching in Python (identical
# semantics to src/manage/local_ai/replies.rs::concepts_in).
_COMPILED_LEXICON = []
for _name, _stems in LEXICON:
    _whole = set()
    _subs = []
    for _st in _stems:
        if _st.startswith("="):
            _whole.add(_st[1:])
        elif _st.startswith("^"):
            _subs.append(" " + _st[1:])
        else:
            _subs.append(_st)
    _COMPILED_LEXICON.append((_name, frozenset(_whole), tuple(_subs)))


def concepts(ws):
    """The concepts named by the words, in lexicon order."""
    if not ws:
        return []
    joined = " " + " ".join(ws) + " "
    whole = set(ws)
    found = []
    for name, wset, subs in _COMPILED_LEXICON:
        if (wset and not whole.isdisjoint(wset)) or any(s in joined for s in subs):
            found.append(name)
    return found


def _is_quote_header(tl):
    return (
        (tl.startswith("on ") and tl.endswith("wrote:"))
        or (tl.startswith("am ") and "schrieb" in tl and tl.endswith(":"))
        or (tl.startswith("le ") and "a écrit" in tl and tl.endswith(":"))
        or (tl.startswith("el ") and "escribió:" in tl)
    )


def _clean_with_quote(body):
    """Cleaned body and whether any quoted text or separator was present."""
    out = []
    quoted = False
    for line in body[:MAX_TEXT].split("\n"):
        t = line.strip()
        tl = t.lower()
        if t == "--" or t.startswith("-----") or t.startswith("_____"):
            if t.startswith("-----") or t.startswith("_____"):
                quoted = True
            break
        if out and (tl in MOBILE_SIGS or _is_quote_header(tl)):
            if _is_quote_header(tl):
                quoted = True
            break
        if t.startswith(">"):
            quoted = True
            continue
        out.append(line)
    return "\n".join(out), quoted


def clean(body):
    """The part of a body its sender wrote: up to the signature ("--", mobile
    footers) or a forwarded/quoted original ("-----", "_____", "On ... wrote:"),
    without quoted lines."""
    return _clean_with_quote(body)[0]


def is_digit(c):
    return "0" <= c <= "9"


def has_greek(s):
    for c in s:
        u = ord(c)
        if 0x0370 <= u <= 0x03FF or 0x1F00 <= u <= 0x1FFF:
            return True
    return False


def question_count(s):
    n = sum(s.count(m) for m in QUESTION_MARKS)
    if ";" in s and has_greek(s):
        n += s.count(";")
    return n


def has_question(s):
    if any(m in s for m in QUESTION_MARKS):
        return True
    return ";" in s and has_greek(s)


def strip_subject_prefixes(s):
    while True:
        s = s.lstrip()
        matched = False
        for p in REPLY_PREFIXES + FWD_PREFIXES:
            if s.startswith(p):
                s = s[len(p):]
                matched = True
                break
        if not matched:
            return s


def priced(text):
    n = len(text)
    for i, c in enumerate(text):
        if c in CURRENCY:
            if i > 0 and is_digit(text[i - 1]):
                return True
            if i + 1 < n and is_digit(text[i + 1]):
                return True
            if i > 1 and text[i - 1] == " " and is_digit(text[i - 2]):
                return True
            if i + 2 < n and text[i + 1] == " " and is_digit(text[i + 2]):
                return True
    return False


def percent(text):
    for i, c in enumerate(text):
        if c in "%％" and i > 0 and is_digit(text[i - 1]):
            return True
    return False


def has_hash_num(text):
    n = len(text)
    for i, c in enumerate(text):
        if c in "#№" and i + 1 < n and is_digit(text[i + 1]):
            return True
    return False


def has_time(text):
    """Clock time expression: 10:00, 14:30, 3pm, 11 am, 17h, 15時, 3点, 2시."""
    chars = list(text.lower())
    n = len(chars)
    for i, c in enumerate(chars):
        if not is_digit(c):
            continue
        # d:dd
        if (
            i + 3 < n
            and chars[i + 1] == ":"
            and is_digit(chars[i + 2])
            and is_digit(chars[i + 3])
            and (i + 4 == n or not is_digit(chars[i + 4]))
        ):
            return True
        # d[ ]am / pm
        j = i + 1
        if j < n and chars[j] == " ":
            j += 1
        if (
            j + 1 < n
            and chars[j] in ("a", "p")
            and chars[j + 1] == "m"
            and (j + 2 == n or not ("a" <= chars[j + 2] <= "z"))
        ):
            return True
        # d + h / 時 / 点 / 點 / 시
        if i + 1 < n:
            nxt = chars[i + 1]
            if nxt in ("時", "点", "點", "시"):
                return True
            if nxt == "h" and (i + 2 == n or not ("a" <= chars[i + 2] <= "z")):
                return True
    return False


def has_url(text):
    tl = text.lower()
    return "http://" in tl or "https://" in tl or "www." in tl


def has_numeric_code(ws):
    for w in ws:
        if 4 <= len(w) <= 8 and w.isascii() and w.isdigit():
            if len(w) == 4 and 1900 <= int(w) <= 2099:
                continue
            return True
    return False


def last_substantive_line(text):
    """Last non-empty line with >= 3 words, else last non-empty line."""
    fallback = None
    for line in reversed(text.split("\n")):
        t = line.strip()
        if not t:
            continue
        if fallback is None:
            fallback = t
        if len(words(t, False)) >= 3:
            return t
    return fallback


def features(subject, body):
    """The feature strings of a message."""
    text, quoted = _clean_with_quote(body)
    sw = words(subject)[:SUBJECT_WORDS]
    bw = words(text)[:BODY_WORDS]
    f = ["S:" + w for w in sw]
    f += ["SP:" + w[:4] for w in sw if len(w) >= 5 and w[0].isalpha()]
    f += [f"SB:{a}_{b}" for a, b in zip(sw, sw[1:])]
    f += ["B:" + w for w in bw]
    f += ["BP:" + w[:4] for w in bw[:BODY_PREFIX_WORDS] if len(w) >= 5 and w[0].isalpha()]
    f += [f"BB:{a}_{b}" for a, b in zip(bw, bw[1:])]
    asked = 0
    for line in text.split("\n"):
        if asked == QUESTION_LINES:
            break
        if has_question(line):
            asked += 1
            qw = words(line)[:QUESTION_WORDS]
            f += ["QW:" + w for w in qw]
            f += ["QP:" + w[:4] for w in qw if len(w) >= 5 and w[0].isalpha()]
            f += ["QC:" + c for c in concepts(words(line, False))]
    last_line = last_substantive_line(text)
    if last_line:
        lw = words(last_line)[:LAST_LINE_WORDS]
        f += ["LW:" + w for w in lw]
        f += ["LC:" + c for c in concepts(words(last_line, False))]
    whole_body = words(text, False)[:BODY_WORDS]
    whole_subj = words(subject, False)
    f += ["C:" + c for c in concepts(whole_body)]
    f += ["CS:" + c for c in concepts(whole_subj)]
    q = question_count(text)
    f.append(f"q:{min(q, 3)}")
    if has_question(subject):
        f.append("sq")
    both = subject + "\n" + text
    if "!" in both or "！" in both or "¡" in both:
        f.append("ex")
    f.append(f"len:{min(len(bw) // 20, 6)}")
    s = subject.strip().lower()
    if s.startswith(REPLY_PREFIXES):
        f.append("re")
    if s.startswith(FWD_PREFIXES):
        f.append("fwd")
    stripped = strip_subject_prefixes(s)
    if stripped.startswith("[") and "]" in stripped:
        bracket = stripped[1:stripped.index("]")]
        if "/" in bracket:
            f.append("repotag")
        else:
            f.append("tag")
    if quoted:
        f.append("quoted")
    if has_time(both):
        f.append("time")
    if has_url(text):
        f.append("url")
    if priced(both):
        f.append("money")
    if percent(both):
        f.append("pct")
    if has_hash_num(both):
        f.append("hashnum")
    if has_numeric_code(whole_subj) or has_numeric_code(whole_body):
        f.append("numcode")
    if any(len(w) >= 3 and w.isascii() and w.isalpha() and w.isupper() for w in subject.split()):
        f.append("caps")
    for tag, chars in EMOJI_GROUPS:
        if any(e in both for e in chars):
            f.append(tag)
    return f


def vector(feats, dim=DIM):
    """Sparse, L2-normalized counts: {index: value}."""
    counts = {}
    mask = dim - 1
    for s in feats:
        i = fnv1a(s) & mask
        counts[i] = counts.get(i, 0.0) + 1.0
    norm = sum(v * v for v in counts.values()) ** 0.5
    return {i: v / norm for i, v in counts.items()} if norm else {}
