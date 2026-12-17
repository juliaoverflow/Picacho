"""Trains Vast Parcel v2, the tracking number model, and writes what the app
downloads.

    python3 train.py                  # auto-uses CUDA GPU if torch+CUDA is installed, else numpy CPU
    python3 train.py --device cuda    # require NVIDIA CUDA GPU
    python3 train.py --device cpu     # force pure-numpy CPU backend
    python3 train.py --sweep          # compare hyperparameters on held-out + real eval

The app finds numbers that have a carrier's format and check digit
(`src/manage/parcels/text.rs`); this model decides from the context around each
candidate whether the message gives it as a tracking number. The embedding is
stored as 8-bit integers with a scale per row (`PICAOTP2` format) and read by
Picacho's native runtime on every platform. After retraining, update the size
and SHA-256 digest of `PARCEL` in `src/manage/local_ai/mod.rs`.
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
import features as F

HERE = Path(__file__).parent

DIM = F.DIM
HIDDEN = 32
THRESHOLD = 0.5
FILE = "parcel-v2.bin"

LEXICAL = (
    "L:", "LP:", "L0:", "L1:", "L2:",
    "R:", "RP:", "R0:", "R1:", "R2:",
    "LB:", "LB0:", "RB:", "RB0:",
    "S:", "SP:", "SB:", "PL:",
)


def _featurize_chunk(msgs):
    idx = []
    lexical = []
    lengths = []
    ys = []
    mask = DIM - 1
    for subject, body, spans in msgs:
        text = (subject + "\n" + body)[:F.MAX_TEXT]
        valid = [(s, e, y) for s, e, y in spans if e <= len(text)]
        nc = len(valid)
        for s, e, y in valid:
            fs = F.features(subject, text, s, e, nc)
            for f in fs:
                idx.append(F.fnv1a(f) & mask)
                lexical.append(f.startswith(LEXICAL))
            lengths.append(len(fs))
            ys.append(y)
    return (
        np.array(idx, np.int32),
        np.array(lexical, bool),
        np.array(lengths, np.int32),
        np.array(ys, np.float32),
    )


def build_dataset(msgs, workers=None):
    """Parallel direct-to-CSR featurization: returns (idx, lexical, ptr, ys)."""
    t0 = time.time()
    n_workers = workers or min(max(os.cpu_count() or 1, 1), 16)
    if len(msgs) < 2000 or n_workers == 1:
        idx, lex, lengths, ys = _featurize_chunk(msgs)
    else:
        chunk_size = max(500, (len(msgs) + n_workers * 4 - 1) // (n_workers * 4))
        chunks = [msgs[i:i + chunk_size] for i in range(0, len(msgs), chunk_size)]
        with Pool(n_workers) as pool:
            parts = pool.map(_featurize_chunk, chunks)
        idx = np.concatenate([p[0] for p in parts])
        lex = np.concatenate([p[1] for p in parts])
        lengths = np.concatenate([p[2] for p in parts])
        ys = np.concatenate([p[3] for p in parts])
    ptr = np.empty(len(lengths) + 1, np.int64)
    ptr[0] = 0
    np.cumsum(lengths, out=ptr[1:])
    print(
        f"built {len(ys)} candidates ({int(ys.sum())} pos, {len(ys) - int(ys.sum())} neg, "
        f"{len(idx)} feats) from {len(msgs)} msgs in {time.time() - t0:.1f}s",
        flush=True,
    )
    return idx.astype(np.int64), lex, ptr, ys


def normalized(idx, ptr, keep):
    """Rows of (row, index, value) as `vector` makes them, from kept features."""
    n = len(ptr) - 1
    rows = np.repeat(np.arange(n, dtype=np.int64), np.diff(ptr))
    rows, idx = rows[keep], idx[keep]
    key = rows * DIM + idx
    uniq, counts = np.unique(key, return_counts=True)
    r = uniq // DIM
    i = uniq % DIM
    c = counts.astype(np.float32)
    norm = np.sqrt(np.bincount(r, weights=c * c, minlength=n)).astype(np.float32)
    v = c / np.maximum(norm[r], 1e-9)
    return r, i, v


class Model:
    def __init__(self, rng, hidden=HIDDEN):
        self.hidden = hidden
        self.E = (rng.standard_normal((DIM, hidden)) * 0.1).astype(np.float32)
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
    import torch.nn.functional as F_nn

    dev = torch.device("cuda:0")
    if not quiet:
        print(f"training on GPU: {torch.cuda.get_device_name(dev)}", flush=True)

    n = len(ys)
    rng = np.random.default_rng(seed)
    model = Model(rng, hidden=hidden)
    torch.manual_seed(seed)
    torch.cuda.manual_seed_all(seed)

    base_w = np.where(ys == 1, pos_weight, 1.0).astype(np.float32)
    if sample_weight is not None:
        base_w = base_w * sample_weight
    idx32 = idx.astype(np.int32, copy=False)
    ptr64 = ptr.astype(np.int64, copy=False)

    # Keep CSR on GPU when it fits comfortably in VRAM; otherwise stream per-chunk from RAM.
    static_bytes = len(idx32) * 5 + len(ptr64) * 8 + n * 8
    free_vram, _ = torch.cuda.mem_get_info(dev)
    on_gpu = static_bytes < int(free_vram * 0.55)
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
                        uniq, counts = torch.unique(rk * DIM + ik, return_counts=True)
                        ur = uniq // DIM
                        ui = uniq % DIM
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
                h = F_nn.relu(pre)
                z = h @ w2 + b2
                losses = F_nn.binary_cross_entropy_with_logits(z, by, reduction="none") * bw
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
    hidden=HIDDEN,
    epochs=14,
    lr=0.015,
    l2=2e-6,
    drop=0.12,
    words_out=0.22,
    pos_weight=1.0,
    sample_weight=None,
    batch=2048,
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
    model = Model(rng, hidden=hidden)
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
        r, i, val = normalized(idx, ptr, keep)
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
                g_E[:, k] = np.bincount(bi, weights=bvals[:, k], minlength=DIM)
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
            print(
                f"epoch {epoch + 1:2d}/{epochs}: loss {total / n:.5f} (lr {rate:.5f}, {time.time() - t_ep:.1f}s)",
                flush=True,
            )
    return model


def score_csr(model, idx, ptr, device="auto"):
    n = len(ptr) - 1
    if n == 0:
        return np.array([], np.float32)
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
                    uniq, counts = torch.unique(row_of * DIM + i_t, return_counts=True)
                    ur = uniq // DIM
                    ui = uniq % DIM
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
    r, i, val = normalized(idx, ptr, np.ones(len(idx), bool))
    _, _, p = model.forward_csr(r, i, val, n)
    return p


def evaluate(model, msgs, name, threshold=THRESHOLD):
    idx_list = []
    lengths = []
    msg_spans = []
    mask = DIM - 1
    for subject, body, spans in msgs:
        text = (subject + "\n" + body)[:F.MAX_TEXT]
        valid = [(s, e, y) for s, e, y in spans if e <= len(text)]
        nc = len(valid)
        lo = len(lengths)
        for s, e, _ in valid:
            fs = F.features(subject, text, s, e, nc)
            for f in fs:
                idx_list.append(F.fnv1a(f) & mask)
            lengths.append(len(fs))
        msg_spans.append((valid, lo, len(lengths)))
    ptr = np.empty(len(lengths) + 1, np.int64)
    ptr[0] = 0
    np.cumsum(np.array(lengths, np.int64), out=ptr[1:])
    probs = score_csr(model, np.array(idx_list, np.int64), ptr)

    tp = fp = fn = 0
    msg_ok = 0
    for valid, lo, hi in msg_spans:
        ok = True
        for (_, _, y), q in zip(valid, probs[lo:hi]):
            pred = q >= threshold
            if pred and y == 1:
                tp += 1
            elif pred and y == 0:
                fp += 1
                ok = False
            elif not pred and y == 1:
                fn += 1
                ok = False
        msg_ok += ok
    precision = tp / max(tp + fp, 1)
    recall = tp / max(tp + fn, 1)
    f1 = 2 * precision * recall / max(precision + recall, 1e-9)
    print(
        f"{name:34}: P={precision:.4f} R={recall:.4f} F1={f1:.4f} "
        f"exact={msg_ok / len(msgs):.4f} (fp={fp}, fn={fn})",
        flush=True,
    )
    return precision, recall, fp, fn


def _find_all_occurrences(text, items):
    occ = []
    for num, y in items:
        at = 0
        while True:
            pos = text.find(num, at)
            if pos < 0:
                break
            occ.append((pos, pos + len(num), num, y))
            at = pos + len(num)
    occ.sort(key=lambda t: t[0])
    return occ


def evaluate_real(model, threshold=THRESHOLD, verbose=True):
    by_cat = defaultdict(lambda: [0, 0, 0, 0])
    failures = []
    for cat, subject, body, items in eval_real.REAL_CASES:
        text = (subject + "\n" + body)[:F.MAX_TEXT]
        occ = _find_all_occurrences(text, items)
        nc = len(occ)
        xs = [F.vector(F.features(subject, text, s, e, nc)) for s, e, _, _ in occ]
        _, probs = model.forward(xs)
        # Aggregate per distinct number as `from_text` deduplicates by number:
        # a number is found if any occurrence of it scores >= threshold.
        want_pos = {num for num, y in items if y == 1}
        best_score = {}
        for (_, _, num, _), q in zip(occ, probs):
            q = float(q)
            if num not in best_score or q > best_score[num]:
                best_score[num] = q
        found = {num for num, q in best_score.items() if q >= threshold}
        fp = len(found - want_pos)
        fn = len(want_pos - found)
        by_cat[cat][1] += 1
        by_cat[cat][2] += fp
        by_cat[cat][3] += fn
        if found == want_pos:
            by_cat[cat][0] += 1
        else:
            failures.append((
                cat,
                subject[:50],
                want_pos,
                found,
                [(num, y, round(best_score[num], 3)) for num, y in items],
            ))
    tot_ok = sum(v[0] for v in by_cat.values())
    tot_n = sum(v[1] for v in by_cat.values())
    tot_fp = sum(v[2] for v in by_cat.values())
    tot_fn = sum(v[3] for v in by_cat.values())
    print(
        f"REAL SUITE (@{threshold:.2f}): {tot_ok}/{tot_n} exact ({tot_ok / tot_n:.3f}), "
        f"fp={tot_fp}, fn={tot_fn}",
        flush=True,
    )
    if verbose:
        for cat, (ok, n, fp, fn) in sorted(by_cat.items()):
            print(f"  {cat:16}: {ok:2d}/{n:2d} exact (fp={fp}, fn={fn})", flush=True)
        for fail in failures:
            print(
                f"  FAIL [{fail[0]}] {fail[1]!r}: want={fail[2]} got={fail[3]} scores={fail[4]}",
                flush=True,
            )
    return tot_ok, tot_n, tot_fp, tot_fn


def quantize(model):
    """The embedding as int8 rows with a scale each; the model with it
    dequantized, so evaluation and parity see what the app runs."""
    scale = np.abs(model.E).max(1) / 127.0
    scale[scale == 0] = 1.0
    q = np.clip(np.round(model.E / scale[:, None]), -127, 127).astype(np.int8)
    out = Model(np.random.default_rng(0), hidden=model.hidden)
    out.E = (q.astype(np.float32) * scale[:, None]).astype(np.float32)
    out.b1, out.w2, out.b2 = model.b1, model.w2, model.b2
    return out, q, scale.astype(np.float32)


def write_bin(q, scale, model, path, threshold=THRESHOLD):
    with open(path, "wb") as f:
        f.write(b"PICAOTP2")
        f.write(struct.pack("<IIf", DIM, model.hidden, threshold))
        f.write(scale.astype("<f4").tobytes())
        f.write(q.astype(np.int8).tobytes())
        f.write(model.b1.astype("<f4").tobytes())
        f.write(model.w2.astype("<f4").tobytes())
        f.write(struct.pack("<f", float(model.b2)))


def parity(model):
    """Examples the app's candidate finder, feature code and runtime must
    reproduce: each listed number is found by the app as a candidate at the
    same place, with the same features, vector and score."""
    cases = [
        ("Your order has shipped",
         "Hi Sam,\n\nYour order is on its way.\nTracking number: 1Z5R89390357567127\nOrder number: 986578788855\n\n© 2026 Example, 500 Main St, Springfield, IL 62701",
         ["1Z5R89390357567127", "986578788855"]),
        ("Invoice 3318810025",
         "Thanks for your payment. Invoice number 3318810025.",
         ["3318810025"]),
        ("Shipped",
         "USPS tracking: 9400 1112 0620 6406 2607 87",
         ["9400 1112 0620 6406 2607 87"]),
        ("Ihre Bestellung wurde versandt",
         "Sendungsnummer: RB123456785GB\nBestellnummer 477179081230",
         ["RB123456785GB", "477179081230"]),
        ("ご注文の商品を発送しました",
         "お問い合わせ伝票番号：TBA000000000000\n注文番号：0073938000549297",
         ["TBA000000000000", "0073938000549297"]),
        ("您的订单已发货",
         "运单号：GM2951173225174494，请注意查收。",
         ["GM2951173225174494"]),
        ("Ваш заказ отправлен",
         "Трек-номер: LX17635036",
         ["LX17635036"]),
        ("Your order has shipped",
         "Carrier\nUPS\nTracking\n1Z5R89390357567127\nOrder\n986578788855",
         ["1Z5R89390357567127", "986578788855"]),
        ("Your order has shipped",
         "Order #: 477179081230 | Tracking #: 986578788855\n\nUnsubscribe\nShop SAS - SIRET 60120172242323",
         ["477179081230", "986578788855", "60120172242323"]),
        ("UPS Ship Notification, Tracking Number 1Z5R89390357567127",
         "Track online: https://www.ups.com/track?tracknum=1Z5R89390357567127\nOrder: https://shop.example/orders/986578788855",
         ["1Z5R89390357567127", "986578788855"]),
        ("Free shipping this weekend!",
         "Shop our sale and get free delivery! Call 3318810025.",
         ["3318810025"]),
        ("Re: Order 477179081230",
         "Shipped! UPS 1Z5R89390357567127.\n\n> Any update on order 477179081230?",
         ["477179081230", "1Z5R89390357567127"]),
    ]
    out = []
    for subject, body, numbers in cases:
        text = (subject + "\n" + body)[:F.MAX_TEXT]
        # Find all occurrences in order so `num_cands` matches Rust's `candidates(&text).len()`.
        occ = []
        for number in numbers:
            at = 0
            while True:
                pos = text.find(number, at)
                if pos < 0:
                    break
                occ.append((pos, pos + len(number), number))
                at = pos + len(number)
        occ.sort(key=lambda t: t[0])
        nc = len(occ)
        rows = []
        for s, e, number in occ:
            f = F.features(subject, text, s, e, nc)
            x = F.vector(f)
            _, p = model.forward([x])
            rows.append({
                "start": s,
                "end": e,
                "number": number,
                "features": f,
                "vector": sorted([i, round(v, 6)] for i, v in x.items()),
                "score": round(float(p[0]), 6),
            })
        out.append({"subject": subject, "body": body, "candidates": rows})
    return out


def run_sweep():
    dev_arg = requested_device()
    rng = random.Random(20261214)
    train_msgs = data.messages(rng, data.parts(held_out=False), 160000)
    held_out = data.messages(rng, data.parts(held_out=True), 10000)
    idx, lex, ptr, ys = build_dataset(train_msgs)

    configs = [
        (16, 1.0, 0.22, 2e-6),
        (32, 1.0, 0.22, 2e-6),
        (32, 1.2, 0.25, 2e-6),
        (32, 0.85, 0.22, 2e-6),
        (48, 1.0, 0.22, 2e-6),
    ]
    for hidden, pw, wo, l2 in configs:
        print(f"\n=== hidden={hidden} pos_weight={pw} words_out={wo} l2={l2} ===", flush=True)
        model = train(
            idx, lex, ptr, ys,
            hidden=hidden, epochs=14, lr=0.015, l2=l2,
            drop=0.12, words_out=wo, pos_weight=pw, quiet=True, device=dev_arg,
        )
        for th in (0.45, 0.5, 0.55):
            print(f"  -- threshold {th:.2f} --", flush=True)
            evaluate(model, held_out, "  held-out wording", threshold=th)
            evaluate_real(model, threshold=th, verbose=(th == 0.5))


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

    rng = random.Random(20261214)

    # 1. Honest held-out evaluation on disjoint templates (75% train / 25% held-out).
    print("=== Held-out template evaluation ===", flush=True)
    train_msgs = data.messages(rng, data.parts(held_out=False), 250000)
    held_out = data.messages(rng, data.parts(held_out=True), 10000)
    idx, lex, ptr, ys = build_dataset(train_msgs)
    model = train(
        idx, lex, ptr, ys,
        hidden=HIDDEN, epochs=14, lr=0.015, l2=2e-6,
        drop=0.12, words_out=0.22, pos_weight=1.0, seed=1, device=dev_arg,
    )
    evaluate(model, train_msgs[:10000], "seen wording")
    evaluate(model, held_out, "held-out wording")
    evaluate_real(model, threshold=THRESHOLD, verbose=True)

    # 2. Final published model trained on ALL templates (500,000 messages, ~1.3M candidates)
    #    with two-stage hard-example weighting.
    print("\n=== Training final model on all templates ===", flush=True)
    all_msgs = data.messages(rng, data.parts(held_out=None), 500000)
    idx, lex, ptr, ys = build_dataset(all_msgs)

    stage1 = train(
        idx, lex, ptr, ys,
        hidden=HIDDEN, epochs=12, lr=0.015, l2=2e-6,
        drop=0.12, words_out=0.22, pos_weight=1.0, seed=1, device=dev_arg,
    )
    p1 = score_csr(stage1, idx, ptr, device=dev_arg)
    hard_neg = (ys == 0) & (p1 >= 0.12)
    hard_pos = (ys == 1) & (p1 < 0.88)
    print(
        f"Hard examples in train: {int(hard_neg.sum())} hard negatives, "
        f"{int(hard_pos.sum())} hard positives",
        flush=True,
    )
    boost = np.ones(len(ys), dtype=np.float32)
    boost[hard_neg] = 2.5
    boost[hard_pos] = 2.0

    model = train(
        idx, lex, ptr, ys,
        hidden=HIDDEN, epochs=20, lr=0.015, l2=2e-6,
        drop=0.12, words_out=0.22, pos_weight=1.0,
        sample_weight=boost, seed=2, device=dev_arg,
    )
    model, q, scale = quantize(model)
    evaluate(model, data.messages(rng, data.parts(held_out=None), 10000), "final, fresh messages (int8)")
    evaluate_real(model, threshold=THRESHOLD, verbose=True)

    path = HERE / FILE
    write_bin(q, scale, model, path)
    (HERE / "parity.json").write_text(json.dumps(parity(model), ensure_ascii=False, indent=1))
    digest = hashlib.sha256(path.read_bytes()).hexdigest()
    print(f"{FILE}: {path.stat().st_size} bytes, sha256 {digest}", flush=True)


if __name__ == "__main__":
    main()
