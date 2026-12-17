"""What the inbox category model reads in a message.

This is the reference for `src/manage/local_ai/categories.rs`: the app builds
features exactly as here, with lexicon.json and senders.json compiled in, so
the model scores the same message the same way in the app. parity.json,
written by train.py, holds examples both must agree on.

Only what a message list holds is read: the sender's name and address, the
subject, the preview (the start of the text), and the list headers
(List-Unsubscribe, List-Id, whether List-Post gives an address). Words are
the sign-in code model's (../otp/features.py): lowercase runs of letters,
marks and digits, with scripts written without spaces split into
overlapping pairs of characters. Concepts (lexicon.json) name the same
thing in several languages ("rebaja", "Rabatt" and "セール" are all *sale*).
Everything is hashed into DIM slots.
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
words = OTP.words
fnv1a = OTP.fnv1a

# Hashed feature space (a power of two, <= 65536 for Learned's u16 compact form),
# and how much of each field is read.
DIM = 1 << 16
SUBJECT_WORDS = 16
PREVIEW_CHARS = 400
PREVIEW_WORDS = 60
PREVIEW_PAIRS = 30
NAME_WORDS = 4
LOCAL_TOKENS = 4

# Concepts with stems in several languages: "=" marks a stem that must be a
# whole word, "^" one a word must start with, and a stem with a space is
# looked for across words ("free shipping").
LEXICON = json.loads((HERE / "lexicon.json").read_text(encoding="utf-8"))
# Marketing services, automated local parts, personal mail providers,
# newsletter platforms, mailing list hosts, social hosts, and subdomain classes.
SENDERS = json.loads((HERE / "senders.json").read_text(encoding="utf-8"))

_PROMO_SUBS = frozenset(SENDERS["promo_subs"])
_ALERT_SUBS = frozenset(SENDERS["alert_subs"])
_NEWS_SUBS = frozenset(SENDERS["news_subs"])

PROMO_EMOJI = "🛍🎁💸💰🏷🤑🛒🔥⚡🎉⏰💥✨🌟🎊🎀🥳📣🚨⏳"
TRAVEL_EMOJI = "✈🛫🛬🚂🚆🏨🧳🚗🗺"
CURRENCY = "$€£¥₹₽₩₺₫฿₪₴৳₱"
REPLY_PREFIXES = ("re:", "aw:", "sv:", "odp:", "antw:", "回复:", "答复:", "rif:")
FWD_PREFIXES = ("fw:", "fwd:", "wg:", "tr:", "rv:", "转发:", "轉寄:", "vs:", "vl:")
TWO_PART_SLDS = {"co", "com", "org", "net", "ac", "gov", "edu", "ne", "or", "go", "gr", "mil", "sch"}
NAME_PARTICLES = {"de", "da", "di", "do", "dos", "das", "van", "von", "der", "den", "la", "le", "del", "bin", "al"}
QUOTE_MARKERS = (" wrote:", " schrieb:", " escribió:", " a écrit", "-----original message", "\n>")
QUOTE_START = ('"', "“", "«")
AND_MORE_SUFFIXES = ("and more", "& more", "y más", "und mehr", "et plus")
SUBJECT_SEPS = (" | ", " · ", " • ", " — ", " – ")

NAME_NEWS = frozenset({
    "news", "digest", "daily", "weekly", "brief", "briefing", "dispatch",
    "gazette", "times", "journal", "newsletter", "insider", "letters",
    "bulletin", "boletin", "tribune", "chronicle",
})
NAME_BANK = frozenset({
    "bank", "banking", "credit", "card", "cards", "capital", "financial",
    "finance", "investments", "brokerage", "insurance", "payroll", "tax",
    "mutual", "savings", "wealth", "mortgage",
})
NAME_TRAVEL = frozenset({
    "air", "airlines", "airways", "hotel", "hotels", "rail", "railway",
    "resort", "inn", "suites", "travel", "flights", "rentals", "cruises",
})
NAME_CARRIER = frozenset({
    "delivery", "shipping", "parcel", "postal", "courier", "tracking",
    "freight", "cargo",
})
NAME_SHOP = frozenset({
    "store", "shop", "deals", "offers", "rewards", "shopping", "market",
    "outlet", "boutique", "mall",
})
NAME_SUPPORT = frozenset({
    "support", "help", "helpdesk", "security", "alerts", "notifications",
    "calendar", "billing", "account", "accounts",
})
NAME_DEV = frozenset({
    "github", "gitlab", "bitbucket", "sentry", "datadog", "circleci",
    "linear", "jira", "vercel", "cloudflare", "supabase", "builds", "ci", "devops",
})
NAME_JOBS = frozenset({
    "jobs", "careers", "recruiting", "talent", "hiring", "indeed", "glassdoor", "greenhouse", "lever",
})
NAME_HEALTH = frozenset({
    "health", "clinic", "medical", "pharmacy", "hospital", "dental", "mychart", "care", "lab", "doctor",
})
NAME_EVENTS = frozenset({
    "calendar", "events", "tickets", "zoom", "calendly", "eventbrite", "ticketmaster", "rsvp",
})
SOCIAL_SEC_CONCEPTS = frozenset({"security", "password", "login", "policy", "acct_sec"})
SOCIAL_PROMO_CONCEPTS = frozenset({"sale", "discount", "code", "free", "cart_promo"})
SOCIAL_RECEIPT_CONCEPTS = frozenset({"receipt", "refund", "payment", "order"})


def _compile_lexicon(lexicon):
    compiled = []
    for name, stems in lexicon:
        exact = frozenset(st[1:] for st in stems if st.startswith("="))
        prefix_word = tuple(st[1:] for st in stems if st.startswith("^") and " " not in st)
        joined_pats = []
        for st in stems:
            if st.startswith("="):
                continue
            if st.startswith("^"):
                if " " in st:
                    joined_pats.append(re.escape(" " + st[1:]))
            else:
                # Non-space substrings can't span a space in `joined`; phrases match in `joined`.
                joined_pats.append(re.escape(st))
        joined_re = re.compile("|".join(joined_pats)) if joined_pats else None
        compiled.append((name, exact, prefix_word, joined_re))
    return compiled


_COMPILED_LEXICON = _compile_lexicon(LEXICON)


def concepts(ws):
    """The concepts named by the words, in lexicon order."""
    if not ws:
        return []
    whole = set(ws)
    joined = None
    found = []
    for name, exact, prefix_word, joined_re in _COMPILED_LEXICON:
        if exact and not exact.isdisjoint(whole):
            found.append(name)
            continue
        if prefix_word and any(w.startswith(prefix_word) for w in whole):
            found.append(name)
            continue
        if joined_re is not None:
            if joined is None:
                joined = " " + " ".join(ws) + " "
            if joined_re.search(joined) is not None:
                found.append(name)
    return found


def is_digit(c):
    return "0" <= c <= "9"


def address_parts(address):
    """The address's part before the "@" and its domain, lowercase."""
    a = address.strip().lower()
    if "@" not in a:
        return a, ""
    local, domain = a.rsplit("@", 1)
    return local, domain


def tokens(text):
    """Runs of ASCII letters and digits, without trailing digits, and
    leaving out those that were only digits."""
    out = []
    run = ""
    for c in text + " ":
        if c.isascii() and c.isalnum():
            run += c
        else:
            t = run.rstrip("0123456789")
            if t:
                out.append(t)
            run = ""
    return out


def priced(text):
    """A currency sign beside a digit, allowing one space ("$20", "20€", "20 €", "R$ 49")."""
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


def person(name):
    """A name like a person's: two or three capitalized words (allowing
    lowercase particles like 'de' or 'van'), without digits, '@' or role markers."""
    lower = name.lower()
    if "@" in name or any(is_digit(c) for c in name):
        return False
    if " via " in lower or " at " in lower or " from " in lower:
        return False
    parts = name.split()
    if not 2 <= len(parts) <= 4:
        return False
    if not (parts[0][0].isupper() and parts[-1][0].isupper()):
        return False
    non_particle = 0
    for p in parts:
        if p[0].isupper():
            non_particle += 1
        elif p.lower() in NAME_PARTICLES:
            continue
        else:
            return False
    return 2 <= non_particle <= 3


def domain_matches(domain, patterns):
    if not domain:
        return False
    for pat in patterns:
        if domain == pat or domain.endswith("." + pat):
            return True
    return False


def strip_subject_prefixes(s):
    """Strips leading Re:/Fwd:/etc. prefixes to inspect any leading [tag]."""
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


def features(name, address, subject, preview, unsubscribe, list_id, list_post):
    """The feature strings of a message."""
    preview = preview[:PREVIEW_CHARS]
    name = name.strip()
    sw = words(subject)[:SUBJECT_WORDS]
    pw = words(preview)[:PREVIEW_WORDS]
    nw = words(name)[:NAME_WORDS]
    local, domain = address_parts(address)
    lt = tokens(local)[:LOCAL_TOKENS]
    f = ["S:" + w for w in sw]
    f += ["SP:" + w[:4] for w in sw if len(w) >= 5 and w[0].isalpha()]
    f += [f"SB:{a}_{b}" for a, b in zip(sw, sw[1:])]
    f += ["P:" + w for w in pw]
    pp = pw[:PREVIEW_PAIRS]
    f += ["PP:" + w[:4] for w in pp if len(w) >= 5 and w[0].isalpha()]
    f += [f"PB:{a}_{b}" for a, b in zip(pp, pp[1:])]
    f += ["N:" + w for w in nw]
    f += ["L:" + t for t in lt]
    if lt:
        f.append("LW:" + lt[0])
    labels = [l for l in domain.split(".") if l]
    reg_label = ""
    reg_domain = ""
    if len(labels) >= 2:
        if len(labels) >= 3 and len(labels[-1]) == 2 and labels[-2] in TWO_PART_SLDS:
            reg_label = labels[-3]
            tld = labels[-2] + "." + labels[-1]
            subs = labels[:-3]
        else:
            reg_label = labels[-2]
            tld = labels[-1]
            subs = labels[:-2]
        reg_domain = reg_label + "." + tld
        f.append("D:" + reg_label)
        f.append("DT:" + tld)
        f.append("R:" + reg_domain)
        sub_toks = []
        for sub in subs:
            for t in tokens(sub)[:1]:
                f.append("DS:" + t)
                sub_toks.append(t)
        f.append(f"sub:{min(len(subs), 2)}")
        if any(t in _PROMO_SUBS for t in sub_toks):
            f.append("sub:promo")
        if any(t in _ALERT_SUBS for t in sub_toks):
            f.append("sub:alert")
        if any(t in _NEWS_SUBS for t in sub_toks):
            f.append("sub:news")
    all_c = concepts(words(subject + "\n" + preview, False))
    subj_c = concepts(words(subject, False))
    f += ["C:" + c for c in all_c]
    f += ["CS:" + c for c in subj_c]
    lower_unsub = unsubscribe.lower()
    has_unsub = bool(unsubscribe.strip())
    if has_unsub:
        f.append("unsub")
        if "mailto:" in lower_unsub:
            f.append("unsub:mailto")
        if "http" in lower_unsub:
            f.append("unsub:http")
    is_esp = any(s in lower_unsub or s in domain for s in SENDERS["services"])
    if is_esp:
        f.append("esp")
    is_freemail = domain_matches(domain, SENDERS["freemail"])
    if is_freemail:
        f.append("freemail")
    is_nlhost = domain_matches(domain, SENDERS["newsletters"])
    if is_nlhost:
        f.append("nlhost")
    lower_list = list_id.lower()
    is_forumhost = domain_matches(domain, SENDERS["forums"]) or domain_matches(lower_list, SENDERS["forums"])
    if is_forumhost:
        f.append("forumhost")
    is_socialhost = domain_matches(domain, SENDERS["social"])
    if is_socialhost:
        f.append("socialhost")
    is_devhost = domain_matches(domain, SENDERS["dev_hosts"])
    if is_devhost:
        f.append("devhost")
    is_jobhost = domain_matches(domain, SENDERS["job_hosts"])
    if is_jobhost:
        f.append("jobhost")
    is_healthhost = domain_matches(domain, SENDERS["health_hosts"])
    if is_healthhost:
        f.append("healthhost")
    is_supporthost = domain_matches(domain, SENDERS["support_hosts"])
    if is_supporthost:
        f.append("supporthost")
    is_eventhost = domain_matches(domain, SENDERS["event_hosts"])
    if is_eventhost:
        f.append("eventhost")
    if list_id:
        f.append("listid")
        for l in lower_list.split(".")[:-1]:
            for t in tokens(l)[:1]:
                f.append("LI:" + t)
    if list_post:
        f.append("listpost")
    noheaders = not has_unsub and not list_id and not list_post
    if noheaders:
        f.append("noheaders")
    squeezed = "".join(c for c in local if c.isascii() and c.isalnum())
    is_auto = any(a in squeezed for a in SENDERS["automated"])
    if is_auto:
        f.append("auto")
    text = subject + "\n" + preview
    if percent(text):
        f.append("pct")
    if priced(text):
        f.append("money")
    if has_hash_num(text):
        f.append("hashnum")
    if any(e in subject for e in PROMO_EMOJI):
        f.append("emoji")
    if any(e in subject for e in TRAVEL_EMOJI):
        f.append("temoji")
    if percent(subject):
        f.append("spct")
    if priced(subject):
        f.append("smoney")
    if has_hash_num(subject):
        f.append("shashnum")
    s = subject.strip().lower()
    is_re = s.startswith(REPLY_PREFIXES)
    if is_re:
        f.append("re")
    is_fwd = s.startswith(FWD_PREFIXES)
    if is_fwd:
        f.append("fwd")
    stripped = strip_subject_prefixes(s)
    if stripped.startswith("[") and "]" in stripped:
        bracket = stripped[1:stripped.index("]")]
        if "/" in bracket:
            f.append("repotag")
        else:
            f.append("tag")
    if "?" in subject or "？" in subject or "؟" in subject:
        f.append("qmark")
    if "!" in subject or "！" in subject:
        f.append("exclam")
    if any(len(w) >= 3 and w.isascii() and w.isalpha() and w.isupper() for w in subject.split()):
        f.append("caps")
    f.append(f"digits:{min(sum(is_digit(c) for c in subject), 9) // 3}")
    if subject.strip().startswith(QUOTE_START):
        f.append("qsubj")
    if s.endswith(AND_MORE_SUFFIXES):
        f.append("andmore")
    if any(sep in subject for sep in SUBJECT_SEPS):
        f.append("sep")
    sc_words = words(stripped, True)
    if sc_words:
        f.append("SC:" + sc_words[0])
    brand = reg_label.replace("-", "")
    squashed = "".join(name.lower().split())
    if len(brand) >= 3 and squashed and (brand in squashed or squashed in brand):
        f.append("brand")
    if " via " in name.lower():
        f.append("via")
    is_person = person(name)
    if is_person:
        f.append("person")
    if not name or name.lower() in (address.strip().lower(), local):
        f.append("noname")
    lower_prev = preview.lower()
    is_noprev = not preview.strip()
    if is_noprev:
        f.append("noprev")
    elif lower_prev.lstrip().startswith(">") or any(m in lower_prev for m in QUOTE_MARKERS):
        f.append("quoted")
    f.append(f"slen:{min(len(sw) // 4, 4)}")
    f.append(f"plen:{min(len(pw) // 10, 4)}")
    if any(w in NAME_NEWS for w in nw):
        f.append("NR:news")
    if any(w in NAME_BANK for w in nw):
        f.append("NR:bank")
    if any(w in NAME_TRAVEL for w in nw):
        f.append("NR:travel")
    if any(w in NAME_CARRIER for w in nw):
        f.append("NR:carrier")
    if any(w in NAME_SHOP for w in nw):
        f.append("NR:shop")
    if any(w in NAME_SUPPORT for w in nw):
        f.append("NR:support")
    if any(w in NAME_DEV for w in nw):
        f.append("NR:dev")
    if any(w in NAME_JOBS for w in nw):
        f.append("NR:jobs")
    if any(w in NAME_HEALTH for w in nw):
        f.append("NR:health")
    if any(w in NAME_EVENTS for w in nw):
        f.append("NR:events")
    is_bulk = has_unsub or bool(list_id) or is_esp or is_nlhost
    is_auto_bulk = (
        is_auto or is_bulk or list_post or is_socialhost
        or is_devhost or is_jobhost or is_healthhost or is_supporthost or is_eventhost
    )
    is_human = (
        noheaders
        and (is_person or is_freemail)
        and not is_auto
        and not is_esp
        and not is_nlhost
        and not is_forumhost
        and not is_socialhost
        and not is_devhost
        and not is_jobhost
        and not is_healthhost
        and not is_supporthost
        and not is_eventhost
    )
    if is_human:
        f.append("X:human")
    if noheaders and (is_re or is_fwd) and not is_auto and not is_esp:
        f.append("X:human_re")
    if is_bulk:
        f.append("X:bulk")
    if is_auto_bulk:
        f.append("X:auto_bulk")
    if not all_c:
        f.append("X:no_concept")
    if is_noprev and is_bulk:
        f.append("X:noprev_bulk")
    if is_noprev and is_human:
        f.append("X:noprev_human")
    if is_noprev and is_socialhost:
        f.append("X:noprev_social")
    if is_socialhost:
        s_sec = any(c in SOCIAL_SEC_CONCEPTS for c in all_c)
        s_promo = any(c in SOCIAL_PROMO_CONCEPTS for c in all_c)
        s_rcpt = any(c in SOCIAL_RECEIPT_CONCEPTS for c in all_c)
        if s_sec:
            f.append("X:social_sec")
        if s_promo:
            f.append("X:social_promo")
        if not s_sec and not s_promo and not s_rcpt:
            f.append("X:social_plain")
    prefix_all = "X:B:" if is_auto_bulk else "X:H:"
    for c in all_c:
        f.append(prefix_all + c)
    prefix_subj = "X:BS:" if is_auto_bulk else "X:HS:"
    for c in subj_c:
        f.append(prefix_subj + c)
    return f


def vector(feats):
    """Sparse, L2-normalized counts: {index: value}."""
    counts = {}
    for s in feats:
        i = fnv1a(s) & (DIM - 1)
        counts[i] = counts.get(i, 0.0) + 1.0
    norm = sum(v * v for v in counts.values()) ** 0.5
    return {i: v / norm for i, v in counts.items()} if norm else {}
