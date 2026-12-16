"""Synthetic mail for training Echo Replies v2.

Each message is built from languages.py (plus data_auto.py and data_hard.py)
in one of 38 languages: perhaps a greeting, small talk or neutral context
preamble, what the message is about (one situation, sometimes with a second
natural or random situation), perhaps a sign-off or quoted reply tail, and a
generic or situation-specific subject. Automated mail (orders, shipping,
receipts, OTPs, security alerts, newsletters, promos, dev/social/ticket
notifications, out-of-office auto-replies, bounces, surveys, travel, finance)
gets class "none"; hard human near-misses using transactional vocabulary still
get fitting human replies.

`half` picks the alternatives used (0: even-numbered, 1: odd), so the
held-out half measures how the model does on wording it never saw.
"""

import json
import random
import re
import unicodedata
from pathlib import Path

import data_auto
import data_hard
import languages
from languages import L, LANGUAGES, NAMES, SITUATIONS, TIMES, WEIGHT, alternatives, days

HERE = Path(__file__).parent
CATALOG = json.loads((HERE / "catalog.json").read_text(encoding="utf-8"))
# The model's classes: every reply, then "none".
CLASSES = CATALOG["intents"] + ["none"]
INDEX = {c: i for i, c in enumerate(CLASSES)}
TOPICS = [s for s in SITUATIONS if s != "automated"]
QUESTION_MARKS = re.compile("[?？؟¿;]")

SIT_EMOJI = {
    "birthday": [" 🎂", " 🎉", " 🎈"],
    "good_news": [" 🎉", " 🥳", " 🙌"],
    "invite": [" 🎉", " 🍻"],
    "thanks": [" 🙏"],
    "praise": [" 👏", " 🙌"],
    "sick": [" 🤒", " 😷"],
    "bad_news": [" 😢", " 💔"],
}

# Precomputed alternatives split by (lang, key, half) for fast generation.
_PHRASE_CACHE = {}


def phrases(lang, key, half):
    ck = (lang, key, half)
    cached = _PHRASE_CACHE.get(ck)
    if cached is not None:
        return cached
    alts = alternatives(lang, key)
    if half is None:
        out = alts
    else:
        out = [a for i, a in enumerate(alts) if i % 2 == half] or alts
    _PHRASE_CACHE[ck] = out
    return out


def _split_list(items, half):
    if half is None:
        return items
    return [x for i, x in enumerate(items) if i % 2 == half] or items


def strip_accents(s):
    return "".join(c for c in unicodedata.normalize("NFD", s) if unicodedata.category(c) != "Mn")


def target(sit, second=None):
    """The distribution over classes a message about `sit` (and `second`)
    should get."""
    t = {}
    if sit == "automated":
        return {"none": 1.0}
    for share, s in ((0.65 if second else 1.0, sit), (0.35, second)):
        if not s:
            continue
        fits = SITUATIONS[s]
        weights = [len(fits) - i for i in range(len(fits))]
        total = sum(weights)
        for intent, w in zip(fits, weights):
            t[intent] = t.get(intent, 0.0) + share * w / total
    return t


def message(rng, lang, half):
    """(subject, body, situation, second situation or None)."""
    pick = lambda key: rng.choice(phrases(lang, key, half))
    day_names = days(lang)
    time_pool = data_hard.EXTRA_TIMES if lang == "en" else TIMES
    name_pool = data_hard.EXTRA_NAMES if lang == "en" else NAMES

    def fill(s):
        return (
            s.replace("{day}", rng.choice(day_names))
            .replace("{time}", rng.choice(time_pool))
            .replace("{name}", rng.choice(name_pool))
            .replace("{num}", str(rng.randint(1000, 99999)))
        )

    # 1. Automated / no-reply mail (~18%).
    if rng.random() < 0.18:
        if rng.random() < 0.84:
            subject, body = data_auto.generate(rng, lang, day_names, name_pool, time_pool, half)
        else:
            body = fill(pick("automated"))
            r = rng.random()
            if r < 0.5:
                subject = fill(pick("subject"))
            elif r < 0.8:
                subject = body[:60]
            else:
                subject = ""
        if rng.random() < 0.06:
            subject, body = subject.lower(), body.lower()
        if rng.random() < 0.04:
            subject, body = strip_accents(subject), strip_accents(body)
        return subject, body, "automated", None

    # 2. Hard English human near-misses (~7% of English human mail).
    if lang == "en" and rng.random() < 0.07:
        subject, body, sit, second = data_hard.hard_human(rng, day_names, half)
        if rng.random() < 0.12:
            subject, body = subject.lower(), body.lower()
        if rng.random() < 0.10:
            body = QUESTION_MARKS.sub("", body)
        return subject, body, sit, second

    # 3. Standard human mail (1 or 2 situations).
    sit = rng.choice(TOPICS)
    main = fill(pick(sit))
    second = None
    sentences = [main]
    if rng.random() < 0.24:
        if rng.random() < 0.50:
            matches = [b for a, b in data_hard.NATURAL_PAIRS if a == sit] + [a for a, b in data_hard.NATURAL_PAIRS if b == sit]
            second = rng.choice(matches) if matches else rng.choice([s for s in TOPICS if s != sit])
        else:
            second = rng.choice([s for s in TOPICS if s != sit])
        other = fill(pick(second))
        sentences = [main, other] if rng.random() < 0.55 else [other, main]
    elif lang == "en" and rng.random() < 0.18:
        preamble = rng.choice(_split_list(data_hard.CONTEXT_PREAMBLES_EN, half))
        sentences = [preamble, main]

    if sit in SIT_EMOJI and rng.random() < 0.06:
        sentences[-1] = sentences[-1] + rng.choice(SIT_EMOJI[sit])

    parts = []
    if rng.random() < 0.65:
        parts.append(fill(pick("greet")))
    if rng.random() < 0.20:
        parts.append(fill(pick("filler")))
    glue = rng.choice([" ", "\n", "\n\n"])
    parts.append(glue.join(sentences))
    if rng.random() < 0.55:
        parts.append(fill(pick("sign")))
    body = rng.choice(["\n\n", "\n"]).join(parts)

    if lang == "en":
        r_tail = rng.random()
        if r_tail < 0.10:
            body += fill(rng.choice(_split_list(data_hard.QUOTES_EN, half)))
        elif r_tail < 0.18:
            body += fill(rng.choice(_split_list(data_hard.BARE_SIGS_EN, half)))

    r = rng.random()
    if lang == "en" and sit in data_hard.SUBJECTS_EN and r < 0.36:
        subj_raw = fill(rng.choice(_split_list(data_hard.SUBJECTS_EN[sit], half)))
        subject = ("Re: " + subj_raw) if rng.random() < 0.25 else subj_raw
    elif r < 0.52:
        subject = fill(pick("subject"))
    elif r < 0.66:
        subject = "Re: " + fill(pick("subject"))
    elif r < 0.82:
        subject = main[:60]
    else:
        subject = ""

    # Untidy writing: all lowercase, questions without their marks, accents left off.
    if rng.random() < 0.12:
        subject, body = subject.lower(), body.lower()
    if rng.random() < 0.12:
        body = QUESTION_MARKS.sub("", body)
    if rng.random() < 0.06:
        subject, body = strip_accents(subject), strip_accents(body)
    return subject, body, sit, second


def examples(rng, n, half=None):
    """n messages: (subject, body, language, target, situation, second)."""
    weights = [WEIGHT.get(lang, 1.5) for lang in LANGUAGES]
    out = []
    for _ in range(n):
        lang = rng.choices(LANGUAGES, weights)[0]
        h = half if half is not None else rng.randrange(2)
        subject, body, sit, second = message(rng, lang, h)
        out.append((subject, body, lang, target(sit, second), sit, second))
    return out


def check():
    languages.check()
    rng = random.Random(1)
    for lang in LANGUAGES:
        for h in (0, 1):
            subject, body, sit, _ = message(rng, lang, h)
            assert isinstance(subject, str) and isinstance(body, str)
            assert sit in SITUATIONS


if __name__ == "__main__":
    check()
    rng = random.Random(1)
    for subject, body, lang, t, sit, second in examples(rng, 10):
        print(f"--- {lang} {sit} {second or ''}\nSubject: {subject}\n{body}\n{t}\n")
