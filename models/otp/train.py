"""Trains Veil OTP v2, the sign-in code model, and writes what the app downloads.

    python3 train.py                  # auto-uses CUDA GPU if torch+CUDA is installed, else numpy CPU
    python3 train.py --device cuda    # require NVIDIA CUDA GPU
    python3 train.py --device cpu     # force pure-numpy CPU backend
    python3 train.py --quick          # fast check on held-out + 214-case real eval
    python3 train.py --held-out       # full 600k held-out + real eval without writing model
    python3 train.py --sweep          # compare hyperparameters and thresholds on held-out + real eval

The model scores one candidate at a time from its v2 features (`features.py`):
a bag of hashed context, concept, structural, and contrast features averaged into
a hidden layer, and a logistic output. The embedding is stored as 8-bit integers
with a scale per row (`PICAOTP2` format) and read by Picacho's native runtime
on every platform.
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
from features import DIM, MAX_TEXT, candidates, features, fnv1a, make_msg_cache, vector

HIDDEN = 96
THRESHOLD = 0.55
POS_WEIGHT = 0.70
FILE = "otp-v2.bin"
HERE = Path(__file__).parent

LEXICAL = (
    "L:", "LP:", "L0:", "L1:", "L2:",
    "R:", "RP:", "R0:", "R1:", "R2:",
    "LB:", "LB0:", "RB:", "RB0:",
    "S:", "SP:", "SB:",
)


def _templates_for(half, include_digests):
    if half is None:
        return data.POSITIVE + data.POSITIVE_MORE, data.NEGATIVE + data.NEGATIVE_MORE
    halves = [
        data.split(t)
        for t in (data.POSITIVE, data.POSITIVE_MORE, data.NEGATIVE, data.NEGATIVE_MORE)
    ]
    if half == 0:
        return halves[0][0] + halves[1][0], halves[2][0] + halves[3][0]
    if include_digests:
        return halves[0][1], halves[2][1]
    return halves[1][1], halves[3][1]


def _gen_and_featurize(args):
    seed, n_msgs, half, include_digests, dim = args
    rng = random.Random(seed)
    pos_t, neg_t = _templates_for(half, include_digests)
    idx = []
    lexical = []
    lengths = []
    ys = []
    missed = 0
    mask = dim - 1
    for _ in range(n_msgs):
        subject, body, code = data.one_message(
            rng, pos_t, neg_t, include_digests=include_digests, half=half
        )
        text = (subject + "\n" + body)[:MAX_TEXT]
        cands = candidates(text)
        nc = len(cands)
        mcache = make_msg_cache(subject, text) if nc > 1 else None
        found = False
        for ci, (s, e) in enumerate(cands):
            label = 1 if code is not None and text[s:e] == code else 0
            found |= bool(label)
            fs = features(subject, text, s, e, nc, ci, _msg_cache=mcache)
            for f in fs:
                idx.append(fnv1a(f) & mask)
                lexical.append(f.startswith(LEXICAL))
            lengths.append(len(fs))
            ys.append(label)
        if code is not None and not found:
            missed += 1
    return (
        np.array(idx, np.int32),
        np.array(lexical, bool),
        np.array(lengths, np.int32),
        np.array(ys, np.float32),
        missed,
    )


def build_parallel(n_msgs, half=None, include_digests=True, seed=20261216, dim=DIM, workers=None):
    """Generates and featurizes `n_msgs` directly to CSR across worker processes."""
    t0 = time.time()
    n_workers = workers or min(max(os.cpu_count() or 1, 1), 20)
    chunks = n_workers * 2 if n_msgs >= 10000 else 1
    per = n_msgs // chunks
    rem = n_msgs % chunks
    tasks = [
        (seed + c * 1000003, per + (1 if c < rem else 0), half, include_digests, dim)
        for c in range(chunks)
    ]
    if chunks == 1:
        parts = [_gen_and_featurize(tasks[0])]
    else:
        with Pool(n_workers) as pool:
            parts = pool.map(_gen_and_featurize, tasks)
    idx = np.concatenate([p[0] for p in parts])
    lex = np.concatenate([p[1] for p in parts])
    lengths = np.concatenate([p[2] for p in parts])
    ys = np.concatenate([p[3] for p in parts])
    missed = sum(p[4] for p in parts)
    ptr = np.empty(len(lengths) + 1, np.int64)
    ptr[0] = 0
    np.cumsum(lengths, out=ptr[1:])
    print(
        f"built {len(ys):,} candidates ({int(ys.sum()):,} pos, {len(ys) - int(ys.sum()):,} neg, "
        f"{missed} missed, {len(idx):,} feats) from {n_msgs:,} msgs in {time.time() - t0:.1f}s",
        flush=True,
    )
    return idx, lex, ptr, ys, missed


def normalized(idx, ptr, keep, dim=DIM):
    """Rows of (row, index, value) as `vector` makes them, from kept features."""
    n = len(ptr) - 1
    rows = np.repeat(np.arange(n, dtype=np.int64), np.diff(ptr))
    rows, idx = rows[keep], idx[keep].astype(np.int64, copy=False)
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
        self.E = (rng.standard_normal((dim, hidden)) * 0.1).astype(np.float32)
        self.b1 = np.zeros(hidden, np.float32)
        self.w2 = (rng.standard_normal(hidden) * 0.1).astype(np.float32)
        self.b2 = np.float32(0.0)

    def forward_csr(self, rows, idx, val, n):
        vals = self.E[idx] * val[:, None]
        pre = np.empty((n, self.hidden), np.float32)
        for k in range(self.hidden):
            pre[:, k] = np.bincount(rows, weights=vals[:, k], minlength=n)
        pre += self.b1
        h = np.maximum(pre, 0)
        z = np.clip(h @ self.w2 + self.b2, -40.0, 40.0)
        return pre, h, 1.0 / (1.0 + np.exp(-z))

    def forward(self, xs):
        rows, idx, val = [], [], []
        for row, x in enumerate(xs):
            for i, v in x.items():
                rows.append(row)
                idx.append(i)
                val.append(v)
        r = np.array(rows, np.int64)
        i = np.array(idx, np.int64)
        v = np.array(val, np.float32)
        pre, h, p = self.forward_csr(r, i, v, len(xs))
        return (i, v, r, pre, h), p

    def params(self):
        return [self.E, self.b1, self.w2, np.array([self.b2], np.float32)]


def resolve_device(requested="auto"):
    """Returns ('cuda', torch) when using an NVIDIA GPU, or ('cpu', None) for NumPy."""
    if requested == "cpu":
        return "cpu", None
    try:
        import torch
    except ImportError:
        if requested == "cuda":
            sys.exit("--device cuda requires PyTorch with CUDA installed")
        return "cpu", None
    if torch.cuda.is_available():
        return "cuda", torch
    if requested == "cuda":
        sys.exit("--device cuda requested, but torch.cuda.is_available() is False")
    return "cpu", None


def requested_device():
    for i, arg in enumerate(sys.argv):
        if arg == "--device" and i + 1 < len(sys.argv):
            return sys.argv[i + 1]
        if arg.startswith("--device="):
            return arg.split("=", 1)[1]
    return "auto"


def _train_cuda(
    torch,
    idx,
    lexical,
    ptr,
    ys,
    *,
    dim,
    hidden,
    epochs,
    lr,
    l2,
    drop,
    words_out,
    pos_weight,
    sample_weight,
    batch,
    seed,
    quiet,
):
    """GPU-resident Adam trainer using PyTorch CUDA (same network and math as CPU)."""
    import torch.nn.functional as F

    dev = torch.device("cuda:0")
    if not quiet:
        print(f"training on GPU: {torch.cuda.get_device_name(dev)}", flush=True)

    n = len(ys)
    rng = np.random.default_rng(seed)
    model = Model(rng, hidden=hidden, dim=dim)
    torch.manual_seed(seed)
    torch.cuda.manual_seed_all(seed)

    base_w = np.where(ys == 1, pos_weight, 1.0).astype(np.float32)
    if sample_weight is not None:
        base_w = base_w * sample_weight
    idx32 = idx.astype(np.int32, copy=False)
    ptr64 = ptr.astype(np.int64, copy=False)

    static_bytes = len(idx32) * 5 + len(ptr64) * 8 + n * 8
    free_vram, _ = torch.cuda.mem_get_info(dev)
    on_gpu = static_bytes < int(free_vram * 0.65)
    if not quiet:
        print(
            f"dataset size {static_bytes / (1024**3):.2f} GiB, free VRAM {free_vram / (1024**3):.2f} GiB "
            f"-> {'GPU-resident' if on_gpu else 'streaming'}",
            flush=True,
        )
    if on_gpu:
        idx_g = torch.from_numpy(idx32).to(dev)
        lex_g = torch.from_numpy(lexical).to(dev)
        ptr_g = torch.from_numpy(ptr64).to(dev)
        ys_g = torch.from_numpy(ys).to(dev)
        bw_g = torch.from_numpy(base_w).to(dev)

    E = torch.nn.Parameter(torch.from_numpy(model.E.copy()).to(dev))
    b1 = torch.nn.Parameter(torch.from_numpy(model.b1.copy()).to(dev))
    w2 = torch.nn.Parameter(torch.from_numpy(model.w2.copy()).to(dev))
    b2 = torch.nn.Parameter(torch.tensor(float(model.b2), device=dev, dtype=torch.float32))
    opt = torch.optim.Adam(
        [
            {"params": [E, w2], "weight_decay": l2},
            {"params": [b1, b2], "weight_decay": 0.0},
        ],
        lr=lr,
    )

    chunk = batch * 16

    for epoch in range(epochs):
        t_ep = time.time()
        rate = lr * (0.5 * (1.0 + np.cos(np.pi * epoch / epochs)) * 0.9 + 0.1)
        for pg in opt.param_groups:
            pg["lr"] = rate

        perm = torch.randperm(n, device=dev) if on_gpu else rng.permutation(n)
        total_loss = torch.zeros((), device=dev)

        for c0 in range(0, n, chunk):
            sel = perm[c0:c0 + chunk]
            cn = len(sel)
            with torch.no_grad():
                if on_gpu:
                    st = ptr_g[sel]
                    ln = ptr_g[sel + 1] - st
                    tot = int(ln.sum().item())
                    if tot > 0:
                        off = torch.cumsum(ln, 0) - ln
                        r_t = torch.repeat_interleave(torch.arange(cn, device=dev, dtype=torch.int64), ln)
                        pos = torch.arange(tot, device=dev, dtype=torch.int64) + torch.repeat_interleave(st - off, ln)
                        i_t = idx_g[pos].to(torch.int64)
                        l_t = lex_g[pos]
                    by_all = ys_g[sel]
                    bw_all = bw_g[sel]
                else:
                    st = ptr64[sel]
                    ln = (ptr64[sel + 1] - st).astype(np.int64)
                    tot = int(ln.sum())
                    if tot > 0:
                        off = np.cumsum(ln) - ln
                        pos = np.arange(tot, dtype=np.int64) + np.repeat(st - off, ln)
                        r_t = torch.from_numpy(np.repeat(np.arange(cn, dtype=np.int32), ln)).to(dev, dtype=torch.int64)
                        i_t = torch.from_numpy(idx32[pos]).to(dev, dtype=torch.int64)
                        l_t = torch.from_numpy(lexical[pos]).to(dev)
                    by_all = torch.from_numpy(ys[sel]).to(dev)
                    bw_all = torch.from_numpy(base_w[sel]).to(dev)

                edges = torch.arange(0, cn + batch, batch, device=dev, dtype=torch.int64)
                if tot > 0:
                    keep = torch.rand(tot, device=dev) >= drop
                    if words_out > 0:
                        wordless = torch.rand(cn, device=dev) < words_out
                        keep &= ~(l_t & wordless[r_t])
                    rk = r_t[keep]
                    ik = i_t[keep]
                    if rk.numel() > 0:
                        uniq, counts = torch.unique(rk * dim + ik, return_counts=True)
                        ur = uniq // dim
                        ui = uniq % dim
                        c = counts.to(torch.float32)
                        norm_sq = torch.zeros(cn, device=dev, dtype=torch.float32)
                        norm_sq.index_add_(0, ur, c * c)
                        val = c / torch.sqrt(norm_sq[ur].clamp_min(1e-18))
                        bounds = torch.searchsorted(ur, edges).cpu().tolist()
                    else:
                        ur = ui = torch.empty(0, device=dev, dtype=torch.int64)
                        val = torch.empty(0, device=dev, dtype=torch.float32)
                        bounds = [0] * len(edges)
                else:
                    ur = ui = torch.empty(0, device=dev, dtype=torch.int64)
                    val = torch.empty(0, device=dev, dtype=torch.float32)
                    bounds = [0] * len(edges)

            for b in range(len(bounds) - 1):
                lo, hi = bounds[b], bounds[b + 1]
                first = b * batch
                count = min(batch, cn - first)
                if count <= 0:
                    continue
                br = ur[lo:hi] - first
                bi = ui[lo:hi]
                bv = val[lo:hi]
                by = by_all[first:first + count]
                bw = bw_all[first:first + count]

                opt.zero_grad(set_to_none=True)
                pre = b1.unsqueeze(0).expand(count, -1).clone()
                if br.numel() > 0:
                    pre.index_add_(0, br, E[bi] * bv.unsqueeze(1))
                h = F.relu(pre)
                z = h @ w2 + b2
                losses = F.binary_cross_entropy_with_logits(z, by, reduction="none") * bw
                loss = losses.mean()
                loss.backward()
                opt.step()
                total_loss += losses.detach().sum()

        if not quiet:
            torch.cuda.synchronize()
            print(
                f"epoch {epoch + 1:2d}/{epochs}: loss {float(total_loss) / n:.5f} "
                f"(lr {rate:.5f}, {time.time() - t_ep:.2f}s)",
                flush=True,
            )

    model.E = E.detach().cpu().numpy().astype(np.float32)
    model.b1 = b1.detach().cpu().numpy().astype(np.float32)
    model.w2 = w2.detach().cpu().numpy().astype(np.float32)
    model.b2 = np.float32(b2.detach().cpu().item())
    if on_gpu:
        del idx_g, lex_g, ptr_g, ys_g, bw_g
    del E, b1, w2, b2, opt
    torch.cuda.empty_cache()
    return model


def train(
    idx,
    lexical,
    ptr,
    ys,
    *,
    dim=DIM,
    hidden=HIDDEN,
    epochs=14,
    lr=0.015,
    l2=2e-6,
    drop=0.12,
    words_out=0.22,
    pos_weight=POS_WEIGHT,
    sample_weight=None,
    batch=4096,
    seed=1,
    quiet=False,
    device="auto",
):
    """Vectorized Adam with cosine decay, feature dropout, and lexical dropout.
    Uses PyTorch CUDA when available; otherwise pure NumPy on CPU."""
    dev, torch = resolve_device(device)
    if dev == "cuda":
        return _train_cuda(
            torch,
            idx,
            lexical,
            ptr,
            ys,
            dim=dim,
            hidden=hidden,
            epochs=epochs,
            lr=lr,
            l2=l2,
            drop=drop,
            words_out=words_out,
            pos_weight=pos_weight,
            sample_weight=sample_weight,
            batch=batch,
            seed=seed,
            quiet=quiet,
        )
    n = len(ys)
    row_of = np.repeat(np.arange(n, dtype=np.int64), np.diff(ptr))
    rng = np.random.default_rng(seed)
    model = Model(rng, hidden=hidden, dim=dim)
    m = [np.zeros_like(p) for p in model.params()]
    v = [np.zeros_like(p) for p in model.params()]
    base_w = np.where(ys == 1, pos_weight, 1.0).astype(np.float32)
    if sample_weight is not None:
        base_w = base_w * sample_weight
    step = 0
    g_E = np.empty_like(model.E)
    for epoch in range(epochs):
        t_ep = time.time()
        keep = rng.random(len(idx)) >= drop
        if words_out > 0:
            wordless = rng.random(n) < words_out
            keep &= ~(lexical & wordless[row_of])
        r, i, val = normalized(idx, ptr, keep, dim=dim)
        perm = rng.permutation(n)
        rank = np.empty(n, np.int64)
        rank[perm] = np.arange(n)
        order = np.argsort(rank[r], kind="stable")
        r, i, val = rank[r][order], i[order], val[order]
        bounds = np.searchsorted(r, np.arange(0, n + batch, batch))
        total = 0.0
        rate = lr * (0.5 * (1.0 + np.cos(np.pi * epoch / epochs)) * 0.9 + 0.1)
        for b in range(len(bounds) - 1):
            lo, hi = bounds[b], bounds[b + 1]
            first = b * batch
            count = min(batch, n - first)
            if count <= 0:
                continue
            br, bi, bv = r[lo:hi] - first, i[lo:hi], val[lo:hi]
            sel = perm[first:first + count]
            by = ys[sel]
            bw = base_w[sel]
            pre, h, p = model.forward_csr(br, bi, bv, count)
            total += float(-(bw * (by * np.log(p + 1e-7) + (1.0 - by) * np.log(1.0 - p + 1e-7))).sum())
            dz = bw * (p - by) / count
            g_w2 = h.T @ dz + l2 * model.w2
            g_b2 = dz.sum()
            dh = np.outer(dz, model.w2) * (pre > 0)
            g_b1 = dh.sum(0)
            bvals = dh[br] * bv[:, None]
            for k in range(hidden):
                g_E[:, k] = np.bincount(bi, weights=bvals[:, k], minlength=dim)
            g_E += l2 * model.E
            step += 1
            bc1 = np.float32(1.0 - 0.9 ** step)
            bc2 = np.float32(1.0 - 0.999 ** step)
            step_lr = np.float32(rate * (bc2 ** 0.5) / bc1)
            grads = [g_E, g_b1, g_w2, np.array([g_b2], np.float32)]
            params = model.params()
            for k, (p_, g) in enumerate(zip(params, grads)):
                m[k] *= 0.9
                m[k] += 0.1 * g
                v[k] *= 0.999
                v[k] += 0.001 * (g * g)
                p_ -= step_lr * m[k] / (np.sqrt(v[k]) + 1e-8)
            model.b2 = np.float32(params[3][0])
        if not quiet:
            print(f"epoch {epoch + 1:2d}/{epochs}: loss {total / n:.5f} (lr {rate:.5f}, {time.time() - t_ep:.1f}s)", flush=True)
    return model


def score_csr(model, idx, ptr, device="auto"):
    n = len(ptr) - 1
    if n == 0:
        return np.array([], np.float32)
    dim = model.dim
    dev, torch = resolve_device(device)
    if dev == "cuda":
        with torch.no_grad():
            d = torch.device("cuda:0")
            E = torch.from_numpy(model.E).to(d)
            b1 = torch.from_numpy(model.b1).to(d)
            w2 = torch.from_numpy(model.w2).to(d)
            b2 = torch.tensor(float(model.b2), device=d, dtype=torch.float32)
            out = np.empty(n, np.float32)
            chunk = 65536
            for lo in range(0, n, chunk):
                hi = min(lo + chunk, n)
                m = hi - lo
                p_sub = ptr[lo:hi + 1] - ptr[lo]
                i_sub = idx[ptr[lo]:ptr[hi]].astype(np.int32, copy=False)
                pre = b1.unsqueeze(0).expand(m, -1).clone()
                if len(i_sub) > 0:
                    row_of = torch.from_numpy(np.repeat(np.arange(m, dtype=np.int32), np.diff(p_sub))).to(d, dtype=torch.int64)
                    i_t = torch.from_numpy(i_sub).to(d, dtype=torch.int64)
                    uniq, counts = torch.unique(row_of * dim + i_t, return_counts=True)
                    ur = uniq // dim
                    ui = uniq % dim
                    c = counts.to(torch.float32)
                    norm_sq = torch.zeros(m, device=d, dtype=torch.float32)
                    norm_sq.index_add_(0, ur, c * c)
                    val = c / torch.sqrt(norm_sq[ur].clamp_min(1e-18))
                    pre.index_add_(0, ur, E[ui] * val.unsqueeze(1))
                z = torch.relu(pre) @ w2 + b2
                out[lo:hi] = torch.sigmoid(z).cpu().numpy()
            del E, b1, w2, b2
            torch.cuda.empty_cache()
            return out
    r, i, val = normalized(idx, ptr, np.ones(len(idx), bool), dim=dim)
    _, _, p = model.forward_csr(r, i, val, n)
    return p


def evaluate(model, msgs, name, threshold=THRESHOLD, device="auto"):
    tp = fp = fn = 0
    msg_ok = 0
    spans = []
    idx_list = []
    lengths = []
    mask = model.dim - 1
    for subject, body, code in msgs:
        text = (subject + "\n" + body)[:MAX_TEXT]
        cands = candidates(text)
        nc = len(cands)
        mcache = make_msg_cache(subject, text) if nc > 1 else None
        start_i = len(lengths)
        for ci, (s, e) in enumerate(cands):
            fs = features(subject, text, s, e, nc, ci, _msg_cache=mcache)
            for f in fs:
                idx_list.append(fnv1a(f) & mask)
            lengths.append(len(fs))
        spans.append((text, cands, code, start_i, len(lengths)))
    if lengths:
        ptr = np.empty(len(lengths) + 1, np.int64)
        ptr[0] = 0
        np.cumsum(np.array(lengths, np.int64), out=ptr[1:])
        probs = score_csr(model, np.array(idx_list, np.int32), ptr, device=device)
    else:
        probs = np.array([])
    for text, cands, code, lo, hi in spans:
        found = {text[s:e] for (s, e), q in zip(cands, probs[lo:hi]) if q >= threshold}
        want = {code} if code else set()
        tp += len(found & want)
        fp += len(found - want)
        fn += len(want - found)
        msg_ok += found == want
    precision = tp / max(tp + fp, 1)
    recall = tp / max(tp + fn, 1)
    f1 = 2 * precision * recall / max(precision + recall, 1e-9)
    print(
        f"{name:38}: P={precision:.4f} R={recall:.4f} F1={f1:.4f} "
        f"exact={msg_ok / len(msgs):.4f} (fp={fp}, fn={fn})",
        flush=True,
    )
    return precision, recall, fp, fn


def evaluate_real(model, threshold=THRESHOLD, verbose=True):
    by_cat = defaultdict(lambda: [0, 0, 0, 0])
    failures = []
    worst_neg = []
    worst_pos = []
    for cat, subject, body, want in eval_real.REAL_CASES:
        text = (subject + "\n" + body)[:MAX_TEXT]
        cands = candidates(text)
        nc = len(cands)
        found = set()
        scored = []
        if cands:
            xs = [vector(features(subject, text, s, e, nc, ci), dim=model.dim) for ci, (s, e) in enumerate(cands)]
            _, p = model.forward(xs)
            scored = [(text[s:e], float(q)) for (s, e), q in zip(cands, p)]
            found = {c for c, q in scored if q >= threshold}
            for c, q in scored:
                if c in want:
                    worst_pos.append((q, cat, subject[:40], c))
                else:
                    worst_neg.append((q, cat, subject[:40], c))
        fp = len(found - want)
        fn = len(want - found)
        by_cat[cat][1] += 1
        by_cat[cat][2] += fp
        by_cat[cat][3] += fn
        if found == want:
            by_cat[cat][0] += 1
        else:
            failures.append((cat, subject[:50], want, found, [(c, round(q, 3)) for c, q in scored]))
    tot_ok = sum(v[0] for v in by_cat.values())
    tot_n = sum(v[1] for v in by_cat.values())
    tot_fp = sum(v[2] for v in by_cat.values())
    tot_fn = sum(v[3] for v in by_cat.values())
    print(f"REAL SUITE (@{threshold:.2f}): {tot_ok}/{tot_n} exact ({tot_ok/tot_n:.4f}), fp={tot_fp}, fn={tot_fn}", flush=True)
    if verbose:
        for cat, (ok, n, fp, fn) in sorted(by_cat.items()):
            print(f"  {cat:15}: {ok:2d}/{n:2d} exact (fp={fp}, fn={fn})", flush=True)
        for fail in failures:
            print(f"  FAIL [{fail[0]}] {fail[1]!r}: want={fail[2]} got={fail[3]} scores={fail[4]}", flush=True)
        worst_neg.sort(reverse=True)
        worst_pos.sort()
        print("  Top-5 highest-scoring negatives:", [(round(q, 3), cat, c, s) for q, cat, s, c in worst_neg[:5]], flush=True)
        print("  Top-5 lowest-scoring positives :", [(round(q, 3), cat, c, s) for q, cat, s, c in worst_pos[:5]], flush=True)
    return tot_ok, tot_n, tot_fp, tot_fn


def quantize(model):
    """The embedding as int8 rows with a scale each; the model with it
    dequantized, so evaluation and parity see what the app runs."""
    scale = np.abs(model.E).max(1) / 127.0
    scale[scale == 0] = 1.0
    q = np.clip(np.round(model.E / scale[:, None]), -127, 127).astype(np.int8)
    out = Model(np.random.default_rng(0), hidden=model.hidden, dim=model.dim)
    out.E = (q.astype(np.float32) * scale[:, None]).astype(np.float32)
    out.b1, out.w2, out.b2 = model.b1, model.w2, model.b2
    return out, q, scale.astype(np.float32)


def write_bin(q, scale, model, path, threshold=THRESHOLD):
    with open(path, "wb") as f:
        f.write(b"PICAOTP2")
        f.write(struct.pack("<IIf", model.dim, model.hidden, threshold))
        f.write(scale.astype("<f4").tobytes())
        f.write(q.astype(np.int8).tobytes())
        f.write(model.b1.astype("<f4").tobytes())
        f.write(model.w2.astype("<f4").tobytes())
        f.write(struct.pack("<f", float(model.b2)))


def parity(model):
    """Examples the app's feature code and runtime must reproduce."""
    cases = [
        ("Your Example verification code", "Hi Sam,\n\nYour verification code is 482913.\n\nIt expires in 10 minutes.\n\n© 2026 Example, 1600 Amphitheatre Parkway, Mountain View, CA 94043"),
        ("G-551203 is your Google verification code", "G-551203 is your Google verification code."),
        ("Your order #839201 has shipped", "Tracking number: 1Z999AA10123456784\nCall 1-800-555-0199 or visit us. Total: $45.10"),
        ("Código de verificación", "Tu código es 773 210. Caduca pronto. Pedido 99120 enviado."),
        ("Ihr Bestätigungscode", "Ihr Code lautet: AB12CD\nÜbermittelt am 2026-03-04 – Größe 9000"),
        ("", "Join Zoom meeting ID 812 3456 7890 Passcode: 123456"),
        ("登录验证", "您的验证码是482913，5分钟内有效。订单号：20260304"),
        ("認証コード", "認証コードは ４８２９１３ です。お問い合わせ：0120-123-456"),
        ("رمز التحقق", "رمز التحقق الخاص بك هو ١٢٣٤٥٦ صالح لمدة 10 دقائق"),
        ("Код подтверждения", "Ваш код: 7731. Заказ №558120 отправлен."),
        ("รหัส OTP", "รหัส OTP ของคุณคือ 482913 (อ้างอิง: SAVE20)"),
        ("Order", "Ref 123456AB, code x123456y, and 4829 1301"),
        ("We received a sign in request for your account", "Sign in to Bluesky\nWe received a sign-in request for the account\n@juliaoverflow.com.\nUse the code below to sign in.\nBAJ6K-654XM\nIf this wasn't you, we recommend taking steps to\nprotect your account by\nchanging your password.\nBluesky, the social internet"),
        ("Your license key", "License key: AB12C-DE34F-GH56J\nCall 800-555-0199. ZIP 94043-1351."),
        ("Roblox", "こんにちは。\n\n293393は、ご自身またはお子様のアカウントに対してリクエストされたRobloxのワンタイムコードです。ログインするには、このコードをログイン画面に入力してください。このコードは15分で期限切れになります。"),
        ("", "Hallo,\n\ndies ist ein einmaliger Roblox-Code, der für ein Konto angefordert wurde, das dir oder deinem Kind gehört: 456360. Gib ihn im Anmeldebildschirm ein, um dich anzumelden. Der Code ist 15 Minuten lang gültig."),
        ("Your verification code", "Hi Sam,\n\nEnter this code to sign in:\n\n4 8 2 9 1 3\n\nIt expires in 10 minutes.\n\nAcme Inc., 548 Market St, San Francisco, CA 94104"),
        ("Sign in to Linear", "Use the code below:\n\nA\nB\n1\n2\nC\nD\n\nValid for 10 minutes."),
        ("Quora Digest: Why do programmers write so much boilerplate code?", "Why do programmers write so much boilerplate code?\nAnswered by Alex · 2024\nSharing code across teams requires verification. 14200 views · 1250 upvotes · Share\n\nThis email was sent by Quora (605 Castro Street, Mountain View, CA 94041)."),
        ("Verify your billing address", "Please confirm your ZIP code: 62701 in Springfield, IL 62704. Visit https://acme.test/u/928374"),
        ("Reservation confirmed", "Your Airbnb stay in Austin is confirmed!\n\nConfirmation code\nHM4K9X2P\n\nCheck-in: Friday, Mar 14."),
        ("Your exclusive code is ready", "Use the code below at checkout to save 25%:\n\nSAVE2026\n\nValid through Friday."),
        ("Sign in to Notion", "Click the link below to sign in to Notion:\nhttps://notion.so/login?token=918273\n\nOr enter this temporary login code:\n\n482913\n\nExpires in 10 minutes.\n\nNotion Labs, Inc., 2300 Harrison Street, San Francisco, CA 94110"),
        ("Verify your account", "Please click the link to verify your email.\n\nQuestions? Reply to support-482913@verify.acme.com.\n\nMonzo Bank Ltd, 5 Appold Street, London EC2A 2AG. Unsubscribe."),
        ("Quick survey", "Rate how easy it was to sign in:\n\n1 2 3 4 5\n\nThanks!"),
        ("Free Delivery | Use Code: TIME2EAT", "SanDisk Ultra 128GB microSDXC. Call (415) 555-0199. Ship to Springfield, IL, US 62701."),
    ]
    out = []
    for subject, body in cases:
        text = (subject + "\n" + body)[:MAX_TEXT]
        cands = candidates(text)
        nc = len(cands)
        rows = []
        for ci, (s, e) in enumerate(cands):
            f = features(subject, text, s, e, nc, ci)
            x = vector(f, dim=model.dim)
            _, p = model.forward([x])
            rows.append({
                "start": s,
                "end": e,
                "code": text[s:e],
                "features": f,
                "vector": sorted([i, round(v, 6)] for i, v in x.items()),
                "score": round(float(p[0]), 6),
            })
        out.append({"subject": subject, "body": body, "candidates": rows})
    return out


def run_sweep():
    dev_arg = requested_device()
    rng = random.Random(20261216)
    pos_en_ho, neg_en_ho = _templates_for(1, True)
    pos_more_ho, neg_more_ho = _templates_for(1, False)
    test_en = data.messages(rng, pos_en_ho, neg_en_ho, 10000, include_digests=True, half=1)
    test_more = data.messages(rng, pos_more_ho, neg_more_ho, 10000, include_digests=False, half=1)
    idx, lex, ptr, ys, _ = build_parallel(400000, half=0, include_digests=True, seed=20261216)

    configs = [
        (32, 0.70, 0.22, 2e-6),
        (64, 0.70, 0.22, 2e-6),
        (64, 0.55, 0.22, 2e-6),
        (64, 0.85, 0.22, 2e-6),
        (64, 0.70, 0.28, 3e-6),
        (96, 0.70, 0.22, 2e-6),
    ]
    for hidden, pw, wo, l2 in configs:
        print(f"\n=== hidden={hidden} pos_weight={pw} words_out={wo} l2={l2} ===", flush=True)
        model = train(
            idx, lex, ptr, ys,
            hidden=hidden, epochs=14, lr=0.015, l2=l2,
            drop=0.12, words_out=wo, pos_weight=pw, quiet=True, device=dev_arg,
        )
        qmodel, _, _ = quantize(model)
        for th in (0.50, 0.55, 0.60, 0.65):
            print(f"  -- threshold {th:.2f} (int8) --", flush=True)
            evaluate(qmodel, test_en, "  held-out English", threshold=th, device=dev_arg)
            evaluate(qmodel, test_more, "  held-out other langs", threshold=th, device=dev_arg)
            evaluate_real(qmodel, threshold=th, verbose=(th == 0.55))


def main():
    if "--sweep" in sys.argv:
        run_sweep()
        return

    dev_arg = requested_device()
    dev, torch = resolve_device(dev_arg)
    if dev == "cuda":
        print(f"using CUDA device: {torch.cuda.get_device_name(0)}", flush=True)
    else:
        print("using CPU (NumPy)", flush=True)

    rng = random.Random(20261216)
    pos_en_ho, neg_en_ho = _templates_for(1, True)
    pos_more_ho, neg_more_ho = _templates_for(1, False)

    if "--quick" in sys.argv:
        idx, lex, ptr, ys, _ = build_parallel(120000, half=0, include_digests=True, seed=20261216)
        model = train(idx, lex, ptr, ys, hidden=HIDDEN, epochs=10, pos_weight=POS_WEIGHT, device=dev_arg)
        qmodel, _, _ = quantize(model)
        evaluate(qmodel, data.messages(rng, pos_en_ho, neg_en_ho, 6000, include_digests=True, half=1), "held-out English (int8)", device=dev_arg)
        evaluate(qmodel, data.messages(rng, pos_more_ho, neg_more_ho, 6000, include_digests=False, half=1), "held-out other langs (int8)", device=dev_arg)
        evaluate_real(qmodel, threshold=THRESHOLD, verbose=True)
        return

    # 1. Honest held-out evaluation on strictly disjoint templates & compositional pools (600,000 msgs)
    print("=== Held-out evaluation (600,000 train / 20,000 held-out) ===", flush=True)
    idx_h, lex_h, ptr_h, ys_h, _ = build_parallel(600000, half=0, include_digests=True, seed=20261216)
    ho_model = train(
        idx_h, lex_h, ptr_h, ys_h,
        hidden=HIDDEN, epochs=16, lr=0.015, l2=2e-6,
        drop=0.12, words_out=0.22, pos_weight=POS_WEIGHT, device=dev_arg,
    )
    ho_q, _, _ = quantize(ho_model)
    test_en = data.messages(rng, pos_en_ho, neg_en_ho, 10000, include_digests=True, half=1)
    test_more = data.messages(rng, pos_more_ho, neg_more_ho, 10000, include_digests=False, half=1)
    evaluate(ho_q, test_en, "held-out wording, English (int8)", device=dev_arg)
    evaluate(ho_q, test_more, "held-out wording, other langs (int8)", device=dev_arg)
    evaluate_real(ho_q, threshold=THRESHOLD, verbose=True)
    del idx_h, lex_h, ptr_h, ys_h, ho_model, ho_q
    if "--held-out" in sys.argv:
        return

    # 2. Final model trained on ALL templates & compositional pools: 2,500,000 messages (~8.5M candidates)
    #    with two-stage asymmetric hard-negative / hard-positive boosting.
    print("\n=== Training final model on ALL templates (2,500,000 messages) ===", flush=True)
    idx, lex, ptr, ys, _ = build_parallel(2500000, half=None, include_digests=True, seed=20261299)

    print("--- Stage 1 (hard-example discovery, 12 epochs) ---", flush=True)
    stage1 = train(
        idx, lex, ptr, ys,
        hidden=HIDDEN, epochs=12, lr=0.015, l2=2e-6,
        drop=0.12, words_out=0.22, pos_weight=POS_WEIGHT, seed=1, device=dev_arg,
    )
    p1 = score_csr(stage1, idx, ptr, device=dev_arg)
    med_neg = (ys == 0) & (p1 >= 0.08) & (p1 < 0.30)
    hard_neg = (ys == 0) & (p1 >= 0.30)
    hard_pos = (ys == 1) & (p1 < 0.85)
    print(
        f"Hard examples in train: {int(med_neg.sum()):,} med-neg, "
        f"{int(hard_neg.sum()):,} hard-neg, {int(hard_pos.sum()):,} hard-pos",
        flush=True,
    )
    boost = np.ones(len(ys), dtype=np.float32)
    boost[med_neg] = 3.0
    boost[hard_neg] = 5.5
    boost[hard_pos] = 2.0
    del stage1, p1

    print("--- Stage 2 (final model, 22 epochs) ---", flush=True)
    model = train(
        idx, lex, ptr, ys,
        hidden=HIDDEN, epochs=22, lr=0.015, l2=2e-6,
        drop=0.12, words_out=0.22, pos_weight=POS_WEIGHT,
        sample_weight=boost, seed=2, device=dev_arg,
    )
    qmodel, q, scale = quantize(model)
    pos_all, neg_all = _templates_for(None, True)
    fresh = data.messages(rng, pos_all, neg_all, 20000, include_digests=True, half=None)
    evaluate(model, fresh, "final, fresh messages (f32)", device=dev_arg)
    evaluate(qmodel, fresh, "final, fresh messages (int8)", device=dev_arg)
    evaluate_real(qmodel, threshold=THRESHOLD, verbose=True)

    path = HERE / FILE
    write_bin(q, scale, qmodel, path, threshold=THRESHOLD)
    (HERE / "parity.json").write_text(json.dumps(parity(qmodel), ensure_ascii=False, indent=1) + "\n")
    digest = hashlib.sha256(path.read_bytes()).hexdigest()
    print(f"{FILE}: {path.stat().st_size} bytes, sha256 {digest}", flush=True)


if __name__ == "__main__":
    main()
