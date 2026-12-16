"""Trains Echo Replies v2, the reply suggestion model, and writes what the
app installs.

    python3 train.py            # numpy only: replies-v2.bin, classes.json,
                                # parity.json, eval.json
    python3 train.py --quick    # fast check on held-out + real-world suite
    python3 train.py --held-out # full 500k held-out + real-world suite
    python3 train.py --sweep    # compare dim, hidden, dropout, l2, weights

The model reads a message (features.py) and scores every reply in
catalog.json, and "none" for mail that wants no reply: a bag of hashed
features summed into one hidden layer, then a softmax over the classes.
It is trained on soft targets (data.py): the replies that fit a message
share its probability. The embedding is stored as 8-bit integers with a
scale per row, in the `PICAWHN1` format, which the app's own runtime
(`src/manage/local_ai/runtime.rs`, `NativeTagger`) reads on every platform.
After retraining, update the file name, size and SHA-256 of `REPLIES` in
`src/manage/local_ai/mod.rs`.

catalog.json's wordings can change without retraining; its list of replies
can't, since the model's outputs are in classes.json's order.
"""

import hashlib
import json
import os
import random
import struct
import sys
import time
from collections import defaultdict
from multiprocessing import Pool
from pathlib import Path

import numpy as np

np.seterr(all="ignore")

import data
import eval_real
from data import CLASSES, INDEX
from features import DIM, features, fnv1a, vector

HIDDEN = 64
FILE = "replies-v2.bin"
NONE = INDEX["none"]
HERE = Path(__file__).parent

# Feature groups for structured dropout during training.
LEXICAL = ("S:", "SP:", "SB:", "B:", "BP:", "BB:", "QW:", "QP:", "LW:")
CONCEPTS = ("C:", "CS:", "QC:", "LC:")


def _gen_and_featurize(args):
    seed, n, half, dim = args
    rng = random.Random(seed)
    idx = []
    lexical = []
    concept = []
    lengths = []
    T = np.zeros((n, len(CLASSES)), np.float32)
    mask = dim - 1
    exs = data.examples(rng, n, half=half)
    for row, (subject, body, _, target, *_) in enumerate(exs):
        fs = features(subject, body)
        for f in fs:
            idx.append(fnv1a(f) & mask)
            lexical.append(f.startswith(LEXICAL))
            concept.append(f.startswith(CONCEPTS))
        lengths.append(len(fs))
        for c, p in target.items():
            T[row, INDEX[c]] = p
    return (
        np.array(idx, np.int32),
        np.array(lexical, bool),
        np.array(concept, bool),
        np.array(lengths, np.int32),
        T,
    )


def build_parallel(n, half=None, seed=20261215, dim=DIM, workers=None):
    """Generates and featurizes `n` messages in parallel across worker processes."""
    t0 = time.time()
    n_workers = workers or min(max(os.cpu_count() or 1, 1), 16)
    chunks = n_workers * 2 if n >= 20000 else 1
    per = n // chunks
    rem = n % chunks
    tasks = []
    for c in range(chunks):
        cnt = per + (1 if c < rem else 0)
        tasks.append((seed + c * 1000003, cnt, half, dim))
    if chunks == 1:
        parts = [_gen_and_featurize(tasks[0])]
    else:
        with Pool(n_workers) as pool:
            parts = pool.map(_gen_and_featurize, tasks)
    idx = np.concatenate([p[0] for p in parts])
    lex = np.concatenate([p[1] for p in parts])
    con = np.concatenate([p[2] for p in parts])
    lengths = np.concatenate([p[3] for p in parts])
    T = np.concatenate([p[4] for p in parts], axis=0)
    ptr = np.empty(len(lengths) + 1, np.int64)
    ptr[0] = 0
    np.cumsum(lengths, out=ptr[1:])
    print(f"built {len(T)} messages, {len(idx)} features in {time.time() - t0:.1f}s (dim={dim})", flush=True)
    return idx.astype(np.int64), lex, con, ptr, T


def normalized(idx, ptr, keep, dim=DIM):
    """Rows of (row, index, value) as `vector` makes them, from kept features."""
    n = len(ptr) - 1
    rows = np.repeat(np.arange(n, dtype=np.int64), np.diff(ptr))
    rows, idx = rows[keep], idx[keep]
    key = rows * dim + idx
    uniq, counts = np.unique(key, return_counts=True)
    r = uniq // dim
    i = uniq % dim
    c = counts.astype(np.float32)
    norm = np.sqrt(np.bincount(r, weights=c * c, minlength=n)).astype(np.float32)
    v = c / np.maximum(norm[r], 1e-9)
    return r, i, v


class Model:
    def __init__(self, rng, hidden=HIDDEN, dim=DIM):
        self.dim = dim
        self.hidden = hidden
        self.E = (rng.standard_normal((dim, hidden)) * 0.08).astype(np.float32)
        self.b1 = np.zeros(hidden, np.float32)
        self.W2 = (rng.standard_normal((hidden, len(CLASSES))) * 0.08).astype(np.float32)
        self.b2 = np.zeros(len(CLASSES), np.float32)

    def params(self):
        return [self.E, self.b1, self.W2, self.b2]

    def forward(self, rows, idx, val, n):
        vals = self.E[idx] * val[:, None]
        pre = np.zeros((n, self.hidden), np.float32)
        if len(rows):
            chg = np.flatnonzero(rows[1:] != rows[:-1]) + 1
            starts = np.empty(len(chg) + 1, np.int64)
            starts[0] = 0
            starts[1:] = chg
            pre[rows[starts]] = np.add.reduceat(vals, starts, axis=0)
        pre += self.b1
        h = np.maximum(pre, 0)
        z = h @ self.W2 + self.b2
        z -= z.max(1, keepdims=True)
        p = np.exp(z)
        p /= p.sum(1, keepdims=True)
        return pre, h, p

    def predict(self, subject, body):
        """The probability of each class for one message."""
        x = vector(features(subject, body), dim=self.dim)
        if not x:
            h = np.maximum(self.b1, 0)
        else:
            idx = np.array(list(x.keys()), np.int64)
            val = np.array(list(x.values()), np.float32)
            pre = (self.E[idx] * val[:, None]).sum(0) + self.b1
            h = np.maximum(pre, 0)
        z = h @ self.W2 + self.b2
        z -= z.max()
        p = np.exp(z)
        return p / p.sum()


def predict_batch(model, pairs):
    """Fast vectorized probabilities for a list of (subject, body) pairs."""
    idx_list = []
    lengths = []
    mask = model.dim - 1
    for subject, body in pairs:
        fs = features(subject, body)
        for f in fs:
            idx_list.append(fnv1a(f) & mask)
        lengths.append(len(fs))
    ptr = np.empty(len(lengths) + 1, np.int64)
    ptr[0] = 0
    np.cumsum(np.array(lengths, np.int64), out=ptr[1:])
    idx = np.array(idx_list, np.int64)
    r, i, val = normalized(idx, ptr, np.ones(len(idx), bool), dim=model.dim)
    _, _, p = model.forward(r, i, val, len(pairs))
    return p


def score_csr(model, idx, ptr, batch=65536):
    """Scores an already-featurized CSR dataset in memory-friendly chunks."""
    n = len(ptr) - 1
    out = np.empty((n, len(CLASSES)), np.float32)
    for lo in range(0, n, batch):
        hi = min(lo + batch, n)
        p_sub = ptr[lo:hi + 1] - ptr[lo]
        i_sub = idx[ptr[lo]:ptr[hi]]
        r, i, val = normalized(i_sub, p_sub, np.ones(len(i_sub), bool), dim=model.dim)
        _, _, p = model.forward(r, i, val, hi - lo)
        out[lo:hi] = p
    return out


def train_csr(
    idx,
    lexical,
    concept,
    ptr,
    T,
    *,
    dim=DIM,
    hidden=HIDDEN,
    epochs=14,
    lr=0.015,
    l2=1.5e-6,
    drop=0.14,
    words_out=0.22,
    concepts_out=0.15,
    none_weight=1.10,
    sample_weight=None,
    seed=1,
    batch=2048,
    quiet=False,
):
    """Vectorized Adam with cosine decay and structured lexical/concept dropout."""
    t0 = time.time()
    n = len(T)
    row_of = np.repeat(np.arange(n, dtype=np.int64), np.diff(ptr))
    is_none = T[:, NONE] >= 0.5
    base_w = np.where(is_none, none_weight, 1.0).astype(np.float32)
    if sample_weight is not None:
        base_w = base_w * sample_weight
    rng = np.random.default_rng(seed)
    model = Model(rng, hidden=hidden, dim=dim)
    m = [np.zeros_like(p) for p in model.params()]
    v = [np.zeros_like(p) for p in model.params()]
    g_ET = np.empty((hidden, dim), np.float32)
    step = 0
    for epoch in range(epochs):
        t_ep = time.time()
        keep = rng.random(len(idx)) >= drop
        u = rng.random(n)
        wordless = u < words_out
        conceptless = (u >= words_out) & (u < words_out + concepts_out)
        keep &= ~(lexical & wordless[row_of])
        keep &= ~(concept & conceptless[row_of])
        r, i, val = normalized(idx, ptr, keep, dim=dim)
        perm = rng.permutation(n)
        rank = np.empty(n, np.int64)
        rank[perm] = np.arange(n)
        order = np.argsort(rank[r], kind="stable")
        r, i, val = rank[r][order], i[order], val[order]
        bounds = np.searchsorted(r, np.arange(0, n + batch, batch))
        total = 0.0
        rate = lr * (0.5 * (1.0 + np.cos(np.pi * epoch / epochs)) * 0.96 + 0.04)
        for b in range(len(bounds) - 1):
            lo, hi = bounds[b], bounds[b + 1]
            first = b * batch
            count = min(batch, n - first)
            if count <= 0:
                continue
            br, bi, bv = r[lo:hi] - first, i[lo:hi], val[lo:hi]
            sel = perm[first:first + count]
            bt = T[sel]
            bw = base_w[sel]
            pre, h, p = model.forward(br, bi, bv, count)
            total += float(-(bw[:, None] * bt * np.log(p + 1e-9)).sum())
            dz = (bw[:, None] * (p - bt)) / count
            g_W2 = h.T @ dz + l2 * model.W2
            g_b2 = dz.sum(0)
            dh = (dz @ model.W2.T) * (pre > 0)
            g_b1 = dh.sum(0)
            bvals_t = np.ascontiguousarray((dh[br] * bv[:, None]).T)
            for k in range(hidden):
                g_ET[k] = np.bincount(bi, weights=bvals_t[k], minlength=dim)
            g_E = g_ET.T + l2 * model.E
            step += 1
            bc1 = np.float32(1.0 - 0.9 ** step)
            bc2 = np.float32(1.0 - 0.999 ** step)
            step_lr = np.float32(rate * (bc2 ** 0.5) / bc1)
            for k, (p_, g) in enumerate(zip(model.params(), [g_E, g_b1, g_W2, g_b2])):
                m[k] *= 0.9
                m[k] += 0.1 * g
                v[k] *= 0.999
                v[k] += 0.001 * (g * g)
                p_ -= step_lr * m[k] / (np.sqrt(v[k]) + 1e-8)
        if not quiet:
            print(
                f"epoch {epoch + 1:2d}/{epochs}: loss {total / n:.4f} "
                f"(lr {rate:.5f}, {time.time() - t_ep:.1f}s, total {time.time() - t0:.0f}s)",
                flush=True,
            )
    return model


def quantize(model):
    """The embedding as int8 rows with a scale each; the model with it
    dequantized, so evaluation sees what the app runs."""
    scale = np.abs(model.E).max(1) / 127.0
    scale[scale == 0] = 1.0
    q = np.clip(np.round(model.E / scale[:, None]), -127, 127).astype(np.int8)
    out = Model(np.random.default_rng(0), hidden=model.hidden, dim=model.dim)
    out.E = (q.astype(np.float32) * scale[:, None]).astype(np.float32)
    out.b1, out.W2, out.b2 = model.b1, model.W2, model.b2
    return out, q, scale.astype(np.float32)


def evaluate(model, exs, name, by_language=False, by_situation=False):
    """How often the best reply fits, how often one of the top three is
    among the main situation's, and how well mail wanting no reply is told
    apart."""
    probs = predict_batch(model, [(e[0], e[1]) for e in exs])
    top1 = top3 = n = 0
    none_tp = none_fp = none_fn = 0
    by_lang = defaultdict(lambda: [0, 0, 0, 0])  # [top1, n, auto_ok, auto_n]
    by_sit = defaultdict(lambda: [0, 0])
    for (subject, body, lang, target, sit, _), p in zip(exs, probs):
        gold_none = sit == "automated"
        top_idx = int(np.argmax(p))
        said_none = top_idx == NONE
        none_tp += gold_none and said_none
        none_fp += said_none and not gold_none
        none_fn += gold_none and not said_none
        if gold_none:
            by_lang[lang][2] += int(said_none)
            by_lang[lang][3] += 1
            by_sit[sit][0] += int(said_none)
            by_sit[sit][1] += 1
            continue
        n += 1
        by_lang[lang][1] += 1
        by_sit[sit][1] += 1
        ranked = [k for k in np.argsort(-p) if k != NONE]
        fits = {INDEX[c] for c in target}
        main = {INDEX[c] for c in data.SITUATIONS[sit]}
        hit1 = (not said_none) and (ranked[0] in fits)
        top1 += int(hit1)
        by_lang[lang][0] += int(hit1)
        by_sit[sit][0] += int(hit1)
        top3 += int((not said_none) and bool(main & set(ranked[:3])))
    t1 = top1 / max(n, 1)
    t3 = top3 / max(n, 1)
    nr = none_tp / max(none_tp + none_fn, 1)
    print(
        f"{name}: best reply fits {t1:.4f}, main fit in top 3 {t3:.4f}, "
        f"no-reply found {nr:.4f} (wrongly {none_fp} of {n})",
        flush=True,
    )
    if by_language:
        worst = []
        cells = []
        for lang in sorted(by_lang):
            h_ok, h_n, a_ok, a_n = by_lang[lang]
            hr = h_ok / max(h_n, 1)
            ar = a_ok / max(a_n, 1)
            worst.append((hr, lang))
            cells.append(f"{lang} {hr:.2f}/{ar:.2f}")
        print(f"  {name}, by language (human top1 / auto recall):")
        for i in range(0, len(cells), 8):
            print("    " + "  ".join(cells[i:i + 8]))
        worst.sort()
        print(f"    weakest: {', '.join(f'{l} {x:.3f}' for x, l in worst[:8])}", flush=True)
    if by_situation:
        rows = sorted((ok / max(tot, 1), s, ok, tot) for s, (ok, tot) in by_sit.items())
        print("  weakest situations: " + ", ".join(f"{s} {r:.3f} ({ok}/{tot})" for r, s, ok, tot in rows[:10]), flush=True)
    return t1, t3, nr, none_fp / max(n, 1)


def evaluate_real(model, name="REAL SUITE", verbose=True):
    """Evaluates on the independent hand-written real-world suite."""
    probs = predict_batch(model, [(c["subject"], c["body"]) for c in eval_real.REAL_CASES])
    human_ok = human_top3 = human_n = human_none = 0
    auto_ok = auto_n = 0
    by_group = defaultdict(lambda: [0, 0])
    fails = []
    for c, p in zip(eval_real.REAL_CASES, probs):
        top_idx = int(np.argmax(p))
        top_cls = CLASSES[top_idx]
        ranked = [CLASSES[k] for k in np.argsort(-p) if k != NONE]
        g = c["group"]
        by_group[g][1] += 1
        if c["accept"] == ["none"]:
            auto_n += 1
            ok = top_idx == NONE
            auto_ok += int(ok)
            by_group[g][0] += int(ok)
            if not ok:
                fails.append((g, c["lang"], "none", f"{top_cls}({p[top_idx]:.2f}) none={p[NONE]:.2f}", c["subject"][:42]))
        else:
            human_n += 1
            if top_idx == NONE:
                human_none += 1
                fails.append((g, c["lang"], c["accept"][0], f"NONE({p[NONE]:.2f}) best={ranked[0]}", c["subject"][:42]))
            else:
                ok = top_cls in c["accept"]
                human_ok += int(ok)
                by_group[g][0] += int(ok)
                if any(r in c["preferred"] for r in ranked[:3]):
                    human_top3 += 1
                if not ok:
                    fails.append((g, c["lang"], c["accept"][0], f"{top_cls}({p[top_idx]:.2f}) top3={ranked[:3]}", c["subject"][:42]))
    tot_ok = human_ok + auto_ok
    tot_n = human_n + auto_n
    print(
        f"{name}: {tot_ok}/{tot_n} ({tot_ok / tot_n:.4f}) | "
        f"human top1 {human_ok}/{human_n} ({human_ok / human_n:.4f}), "
        f"top3 {human_top3}/{human_n} ({human_top3 / human_n:.4f}), "
        f"wrongly_none={human_none}/{human_n} | "
        f"auto {auto_ok}/{auto_n} ({auto_ok / auto_n:.4f})",
        flush=True,
    )
    if verbose and fails:
        for f in fails:
            print(f"  FAIL [{f[0]:12} {f[1]:7}] want={f[2]:24} got={f[3]} | {f[4]!r}")
    return tot_ok, tot_n, human_ok, human_n, auto_ok, auto_n, human_none


def write_bin(q, scale, model, path):
    with open(path, "wb") as f:
        f.write(b"PICAWHN1")
        f.write(struct.pack("<III", model.dim, model.hidden, len(CLASSES)))
        f.write(scale.astype("<f4").tobytes())
        f.write(q.astype(np.int8).tobytes())
        f.write(model.b1.astype("<f4").tobytes())
        f.write(model.W2.T.astype("<f4").tobytes())  # one row of HIDDEN per class
        f.write(model.b2.astype("<f4").tobytes())


PARITY = [
    ("Dinner on Friday?", "Hi Sam,\n\nWe're having a few friends over on Friday, would you like to come?\n\nCheers,\nAna"),
    ("Re: report", "Thanks for sending it over!\n\nOn Mon, Ana wrote:\n> Here is the report.\n> Can you check it?"),
    ("", "Could you send me the contract today? It's urgent.\n--\nLuis Pérez\nSales"),
    ("Your order has shipped", "Your order #12345 has shipped. Unsubscribe from these emails at any time."),
    ("Termin", "Hallo,\n\nkönnen wir uns am Dienstag um 10:00 treffen?\n\nViele Grüße\nMarta"),
    ("Hola", "¡Felicidades por el nuevo trabajo! ¿Cómo estás?"),
    ("Absence", "Je suis malade aujourd'hui et ne pourrai pas venir."),
    ("", "明天下午3点可以开会吗？"),
    ("お知らせ", "15分ほど遅れます、すみません！"),
    ("회의", "내일 회의는 취소해야 할 것 같아요."),
    ("Привет", "Как дела? Давно не общались!"),
    ("", "مرفق التقرير الذي طلبته."),
    ("ข่าวดี", "ข่าวดี เราได้สัญญาแล้ว!"),
    ("", "क्या आप कल मुझे कॉल कर सकते हैं?"),
    ("Habari", "Asante sana kwa msaada wako jana."),
    ("Re: Re: plan", "What do you think?\n\n-----Original Message-----\nFrom: Ana\nLet's meet on Friday."),
    ("Συνάντηση", "Μπορούμε να βρεθούμε την Πέμπτη στις 11:00;"),
    ("URGENT: SSL Cert", "Expires at 5pm! Please upload the new key ASAP.\n\nSent from my iPhone"),
    ("[pinaltech/picacho] CI failed (#412)", "Workflow failed. View logs: https://github.com/pinaltech/picacho/runs/991823"),
    ("Flash Sale: 40% Off!", "Save $25 today with code SAVE40. Total: $49.99. 🔥"),
    ("Your code is 492813", "Use 492813 to sign in. Expires in 10 minutes."),
    ("Happy Birthday!! 🎂", "Wishing you the best birthday ever!! 🎉"),
    ("Fwd: Invoice #2041", "Hi Sam,\n\nAttached is my invoice for $1,200.\n\nBest,\nClaire"),
    ("", ""),
]


def parity(model):
    cases = []
    for subject, body in PARITY:
        feats = features(subject, body)
        p = model.predict(subject, body)
        top = [int(k) for k in np.argsort(-p)[:5]]
        cases.append({
            "subject": subject,
            "body": body,
            "features": feats,
            "vector": sorted([j, round(v, 6)] for j, v in vector(feats, dim=model.dim).items()),
            "top": [[CLASSES[k], round(float(p[k]), 5)] for k in top],
        })
    return {"classes": CLASSES, "cases": cases}


def _sweep_worker(args):
    cfg, seed, held = args
    dim, hidden, epochs, lr, l2, wo, co, nw = cfg
    raw_idx, lex, con, ptr, T = _SWEEP_DATA["raw"]
    idx = raw_idx & (dim - 1)
    t0 = time.time()
    model = train_csr(
        idx, lex, con, ptr, T,
        dim=dim, hidden=hidden, epochs=epochs, lr=lr, l2=l2,
        words_out=wo, concepts_out=co, none_weight=nw, seed=seed, quiet=True,
    )
    qmodel, _, _ = quantize(model)
    ho = evaluate(qmodel, held, "  held-out (8-bit)")
    rl = evaluate_real(qmodel, "  REAL (8-bit)", verbose=False)
    size_mb = (20 + dim * 4 + dim * hidden + (hidden + len(CLASSES) * hidden + len(CLASSES)) * 4) / 1e6
    return (cfg, size_mb, time.time() - t0, ho, rl)


_SWEEP_DATA = {}


def run_sweep():
    import multiprocessing as mp
    rng = random.Random(20261215)
    held = data.examples(rng, 20000, half=1)
    _SWEEP_DATA["raw"] = build_parallel(400000, half=0, seed=20261215, dim=1 << 17)

    configs = [
        # (dim, hidden, epochs, lr, l2, wo, co, nw)
        (1 << 16, 64, 14, 0.015, 1.5e-6, 0.22, 0.15, 1.10),
        (1 << 16, 96, 14, 0.015, 1.5e-6, 0.22, 0.15, 1.10),
        (1 << 16, 128, 14, 0.013, 2.0e-6, 0.22, 0.15, 1.10),
        (1 << 16, 96, 16, 0.015, 1.0e-6, 0.28, 0.12, 1.15),
        (1 << 17, 64, 14, 0.015, 1.5e-6, 0.22, 0.15, 1.10),
        (1 << 17, 96, 14, 0.013, 1.5e-6, 0.22, 0.15, 1.10),
    ]
    tasks = [(cfg, 1, held) for cfg in configs]
    with mp.get_context("fork").Pool(len(configs)) as pool:
        results = pool.map(_sweep_worker, tasks)
    print("\n=== SWEEP SUMMARY ===", flush=True)
    for cfg, size_mb, dt, (t1, t3, nr, nfp), (rok, rn, hok, hn, aok, an, hnone) in results:
        dim, hidden, epochs, lr, l2, wo, co, nw = cfg
        print(
            f"dim={dim:6d} hid={hidden:3d} ({size_mb:4.2f}MB) ep={epochs} lr={lr} l2={l2} wo={wo} co={co} nw={nw} | "
            f"held top1={t1:.4f} top3={t3:.4f} auto={nr:.4f} fp={nfp:.4f} | "
            f"REAL {rok}/{rn} ({rok/rn:.4f}, hum={hok}/{hn} auto={aok}/{an} wnone={hnone}) [{dt:.0f}s]",
            flush=True,
        )


def main():
    rng = random.Random(20261215)
    data.check()
    if "--sweep" in sys.argv:
        run_sweep()
        return
    if "--quick" in sys.argv:
        idx, lex, con, ptr, T = build_parallel(100000, half=0, seed=20261215)
        model = train_csr(idx, lex, con, ptr, T, epochs=6)
        qmodel, _, _ = quantize(model)
        evaluate(qmodel, data.examples(rng, 4000, half=0), "seen wording (8-bit)")
        evaluate(qmodel, data.examples(rng, 8000, half=1), "held-out wording (8-bit)", by_situation=True)
        evaluate_real(qmodel, "REAL SUITE (quick, 8-bit)", verbose=True)
        return
    if "--held-out" in sys.argv:
        idx, lex, con, ptr, T = build_parallel(600000, half=0, seed=20261215)
        model = train_csr(idx, lex, con, ptr, T, epochs=16)
        qmodel, _, _ = quantize(model)
        held = data.examples(rng, 24000, half=1)
        evaluate(qmodel, data.examples(rng, 6000, half=0), "seen wording (8-bit)")
        evaluate(qmodel, held, "held-out wording (8-bit)", by_language=True, by_situation=True)
        evaluate_real(qmodel, "REAL SUITE (held-out model, 8-bit)", verbose=True)
        return

    # 1. Honest held-out evaluation on strictly disjoint wordings.
    print("=== Held-out evaluation (600,000 train / 24,000 held-out) ===", flush=True)
    idx_h, lex_h, con_h, ptr_h, T_h = build_parallel(600000, half=0, seed=20261215)
    ho_model = train_csr(idx_h, lex_h, con_h, ptr_h, T_h, epochs=16)
    ho_q, _, _ = quantize(ho_model)
    evaluate(ho_q, data.examples(rng, 6000, half=0), "seen wording (8-bit)")
    held = data.examples(rng, 24000, half=1)
    evaluate(ho_q, held, "held-out wording (8-bit)", by_language=True, by_situation=True)
    evaluate_real(ho_q, "REAL SUITE (held-out model, 8-bit)", verbose=True)
    del idx_h, lex_h, con_h, ptr_h, T_h, ho_model, ho_q

    # 2. Final published model trained on ALL wordings (2,000,000 messages)
    #    with two-stage hard-example weighting.
    print("\n=== Training final model on all wordings (2,000,000 messages) ===", flush=True)
    idx, lex, con, ptr, T = build_parallel(2000000, half=None, seed=20261299)

    print("--- Stage 1 (hard-example discovery, 12 epochs) ---", flush=True)
    stage1 = train_csr(idx, lex, con, ptr, T, epochs=12, seed=1)
    p1 = score_csr(stage1, idx, ptr)
    pred_idx = np.argmax(p1, axis=1)
    is_none = T[:, NONE] >= 0.5
    fit_mass = (p1 * (T > 0)).sum(axis=1)
    top_fits = T[np.arange(len(T)), pred_idx] > 0

    hard_none = is_none & ((pred_idx != NONE) | (p1[:, NONE] < 0.85))
    hard_human_none = (~is_none) & ((pred_idx == NONE) | (p1[:, NONE] > 0.15))
    hard_human_cls = (~is_none) & (~hard_human_none) & ((~top_fits) | (fit_mass < 0.65))
    print(
        f"Hard examples in train: {int(hard_none.sum())} hard auto, "
        f"{int(hard_human_none.sum())} human-near-none, "
        f"{int(hard_human_cls.sum())} hard human intents",
        flush=True,
    )
    boost = np.ones(len(T), dtype=np.float32)
    boost[hard_none] = 2.2
    boost[hard_human_none] = 2.5
    boost[hard_human_cls] = 1.8

    print("--- Stage 2 (final model, 24 epochs) ---", flush=True)
    model = train_csr(idx, lex, con, ptr, T, epochs=24, sample_weight=boost, seed=2)
    qmodel, q, scale = quantize(model)
    fresh = data.examples(rng, 24000)
    evaluate(model, fresh, "final, fresh messages (f32)")
    evaluate(qmodel, fresh, "final, fresh messages (8-bit)", by_language=True, by_situation=True)
    evaluate_real(qmodel, "REAL SUITE (final 8-bit)", verbose=True)

    path = HERE / FILE
    write_bin(q, scale, qmodel, path)
    (HERE / "classes.json").write_text(json.dumps(CLASSES, indent=1) + "\n")
    (HERE / "parity.json").write_text(json.dumps(parity(qmodel), ensure_ascii=False, indent=1) + "\n")
    ev = data.examples(random.Random(7), 6000, half=1)
    (HERE / "eval.json").write_text(json.dumps([
        {"subject": s, "body": b, "language": lang, "fits": sorted(t), "main": data.SITUATIONS[sit],
         "none": sit == "automated"}
        for s, b, lang, t, sit, _ in ev], ensure_ascii=False) + "\n")
    digest = hashlib.sha256(path.read_bytes()).hexdigest()
    print(f"{FILE}: {path.stat().st_size} bytes, sha256 {digest}", flush=True)


if __name__ == "__main__":
    main()
