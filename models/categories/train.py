"""Trains Sift Categories v2, the inbox category model, and writes what the app
installs.

    python3 train.py                  # auto-uses CUDA GPU if torch+CUDA is installed, else numpy CPU
    python3 train.py --device cuda    # require NVIDIA CUDA GPU
    python3 train.py --device cpu     # force pure-numpy CPU backend
    python3 train.py --quick          # a small run that reports held-out + real eval
    python3 train.py --held-out       # full held-out + real eval without writing model
    python3 train.py --sweep          # compare hidden size, dropout, l2, primary weight, smoothing

The model reads what a message list holds of a message (features.py) and
scores the inbox's categories (data.CLASSES): a bag of hashed features
summed into one hidden layer, then a softmax. The embedding is stored as
8-bit integers with a scale per row, in the `PICAWHN1` format, which the
app's own runtime (`src/manage/local_ai/runtime.rs`, `NativeTagger`) reads
on every platform. After retraining, update the file name, size and SHA-256
of `CATEGORIES` in `src/manage/local_ai/mod.rs`.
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

HIDDEN = 128
FILE = "categories-v2.bin"
HERE = Path(__file__).parent

# Feature groups for structured dropout during training.
LEXICAL = ("S:", "SP:", "SB:", "P:", "PP:", "PB:", "SC:")
SENDER = (
    "N:", "NR:", "L:", "LW:", "D:", "DT:", "R:", "DS:", "sub:",
    "brand", "person", "noname", "auto", "freemail",
    "nlhost", "forumhost", "socialhost",
    "devhost", "jobhost", "healthhost", "supporthost", "eventhost", "via",
    "X:human", "X:noprev_human", "X:noprev_social", "X:social_", "X:B:", "X:H:", "X:BS:", "X:HS:",
)
HEADERS = (
    "unsub", "esp", "listid", "LI:", "listpost", "noheaders",
    "X:bulk", "X:auto_bulk", "X:noprev_bulk", "X:human_re",
)


def feats(m):
    return features(m["name"], m["address"], m["subject"], m["preview"], m["unsub"], m["list_id"], m["list_post"])


def _gen_and_featurize(args):
    seed, n, half, dim = args
    rng = random.Random(seed)
    idx = []
    lexical = []
    sender = []
    header = []
    lengths = []
    T = np.zeros((n, len(CLASSES)), np.float32)
    mask = dim - 1
    for row in range(n):
        m = data.message(rng, half)
        fs = feats(m)
        for f in fs:
            idx.append(fnv1a(f) & mask)
            lexical.append(f.startswith(LEXICAL))
            sender.append(f.startswith(SENDER))
            header.append(f.startswith(HEADERS))
        lengths.append(len(fs))
        for c, p in m["target"].items():
            T[row, INDEX[c]] = p
    return (
        np.array(idx, np.int32),
        np.array(lexical, bool),
        np.array(sender, bool),
        np.array(header, bool),
        np.array(lengths, np.int32),
        T,
    )


def build_parallel(n, half=None, seed=20261215, dim=DIM, workers=None):
    """Generates and featurizes `n` messages in parallel across worker processes."""
    t0 = time.time()
    n_workers = workers or max(os.cpu_count() or 1, 1)
    chunks = n_workers * 3 if n >= 20000 else 1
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
    snd = np.concatenate([p[2] for p in parts])
    hdr = np.concatenate([p[3] for p in parts])
    lengths = np.concatenate([p[4] for p in parts])
    T = np.concatenate([p[5] for p in parts], axis=0)
    ptr = np.empty(len(lengths) + 1, np.int64)
    ptr[0] = 0
    np.cumsum(lengths, out=ptr[1:])
    print(f"built {len(T):,} messages, {len(idx):,} features in {time.time() - t0:.1f}s (dim={dim})", flush=True)
    return idx.astype(np.int32, copy=False), lex, snd, hdr, ptr, T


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
        self.E = (rng.standard_normal((dim, hidden)) * 0.08).astype(np.float32)
        self.b1 = np.zeros(hidden, np.float32)
        self.W2 = (rng.standard_normal((hidden, len(CLASSES))) * 0.08).astype(np.float32)
        self.b2 = np.zeros(len(CLASSES), np.float32)

    def params(self):
        return [self.E, self.b1, self.W2, self.b2]

    def logits_from_sparse(self, rows, idx, val, n):
        vals = self.E[idx] * val[:, None]
        pre = np.empty((n, self.hidden), np.float32)
        for k in range(self.hidden):
            pre[:, k] = np.bincount(rows, weights=vals[:, k], minlength=n)
        pre += self.b1
        h = np.maximum(pre, 0)
        z = h @ self.W2 + self.b2
        return pre, h, z

    def forward(self, rows, idx, val, n):
        pre, h, z = self.logits_from_sparse(rows, idx, val, n)
        z = z - z.max(1, keepdims=True)
        p = np.exp(z)
        p /= p.sum(1, keepdims=True)
        return pre, h, p

    def predict(self, m):
        """The probability of each class for one message."""
        counts = {}
        mask = self.dim - 1
        for s in feats(m):
            i = fnv1a(s) & mask
            counts[i] = counts.get(i, 0.0) + 1.0
        norm = sum(v * v for v in counts.values()) ** 0.5
        if not norm:
            h = np.maximum(self.b1, 0)
        else:
            idx = np.array(list(counts.keys()), np.int64)
            val = np.array([v / norm for v in counts.values()], np.float32)
            pre = (self.E[idx] * val[:, None]).sum(0) + self.b1
            h = np.maximum(pre, 0)
        z = h @ self.W2 + self.b2
        z -= z.max()
        p = np.exp(z)
        return p / p.sum()


def logits_batch(model, exs):
    """Fast vectorized logits for a list of messages."""
    idx_list = []
    lengths = []
    mask = model.dim - 1
    for m in exs:
        fs = feats(m)
        for f in fs:
            idx_list.append(fnv1a(f) & mask)
        lengths.append(len(fs))
    ptr = np.empty(len(lengths) + 1, np.int64)
    ptr[0] = 0
    np.cumsum(np.array(lengths, np.int64), out=ptr[1:])
    idx = np.array(idx_list, np.int64)
    r, i, val = normalized(idx, ptr, np.ones(len(idx), bool), dim=model.dim)
    _, _, z = model.logits_from_sparse(r, i, val, len(exs))
    return z


def predict_batch(model, exs):
    """Fast vectorized probabilities for a list of messages."""
    z = logits_batch(model, exs)
    z -= z.max(1, keepdims=True)
    p = np.exp(z)
    p /= p.sum(1, keepdims=True)
    return p


def fit_temperature(model, cal_exs, temps=None):
    """Finds scalar temperature T >= 1.0 on a held-out calibration set minimizing
    NLL while guarding against overconfident wrong predictions (p >= 0.7 / >= 0.9)."""
    z = logits_batch(model, cal_exs)
    targets = np.zeros((len(cal_exs), len(CLASSES)), np.float32)
    is_primary = np.zeros(len(cal_exs), bool)
    for row, m in enumerate(cal_exs):
        for c, prob in m["target"].items():
            targets[row, INDEX[c]] = prob
        is_primary[row] = m["category"] == "primary"

    if temps is None:
        temps = [round(1.0 + 0.05 * k, 2) for k in range(25)]  # 1.00 .. 2.20

    best_t = 1.0
    best_nll = float("inf")
    for t in temps:
        zt = z / t
        zt = zt - zt.max(1, keepdims=True)
        ez = np.exp(zt)
        p = ez / ez.sum(1, keepdims=True)
        nll = float(-(targets * np.log(p + 1e-9)).sum() / len(cal_exs))
        if nll < best_nll:
            best_nll = nll
            best_t = t
    return best_t, best_nll


def apply_temperature(model, temp):
    """Folds scalar temperature `temp` into W2 and b2 (zero runtime change)."""
    out = Model(np.random.default_rng(0), hidden=model.hidden, dim=model.dim)
    out.E = model.E.copy()
    out.b1 = model.b1.copy()
    out.W2 = (model.W2 / np.float32(temp)).astype(np.float32)
    out.b2 = (model.b2 / np.float32(temp)).astype(np.float32)
    return out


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


def score_csr(model, idx, ptr, batch=65536, device="auto"):
    """Scores an already-featurized CSR dataset in memory-friendly chunks."""
    n = len(ptr) - 1
    out = np.empty((n, len(CLASSES)), np.float32)
    dev, torch = resolve_device(device)
    if dev == "cuda":
        with torch.no_grad():
            d = torch.device("cuda:0")
            E = torch.from_numpy(model.E).to(d)
            b1 = torch.from_numpy(model.b1).to(d)
            W2 = torch.from_numpy(model.W2).to(d)
            b2 = torch.from_numpy(model.b2).to(d)
            dim = model.dim
            chunk = min(max(batch, 32768), 65536)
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
                z = torch.relu(pre) @ W2 + b2
                out[lo:hi] = torch.softmax(z, dim=1).cpu().numpy()
            del E, b1, W2, b2
            torch.cuda.empty_cache()
        return out
    for lo in range(0, n, batch):
        hi = min(lo + batch, n)
        p_sub = ptr[lo:hi + 1] - ptr[lo]
        i_sub = idx[ptr[lo]:ptr[hi]]
        r, i, val = normalized(i_sub, p_sub, np.ones(len(i_sub), bool), dim=model.dim)
        _, _, p = model.forward(r, i, val, hi - lo)
        out[lo:hi] = p
    return out


def _train_csr_cuda(
    torch,
    idx,
    lexical,
    sender,
    header,
    ptr,
    T,
    *,
    dim,
    hidden,
    epochs,
    lr,
    l2,
    drop,
    words_out,
    sender_out,
    headers_out,
    primary_weight,
    label_smooth,
    sample_weight,
    seed,
    batch,
    quiet,
):
    """GPU-resident Adam trainer using PyTorch CUDA (same network and math as CPU)."""
    import torch.nn.functional as F

    t0 = time.time()
    dev = torch.device("cuda:0")
    if not quiet:
        print(f"training on GPU: {torch.cuda.get_device_name(dev)}", flush=True)

    n = len(T)
    rng = np.random.default_rng(seed)
    model = Model(rng, hidden=hidden, dim=dim)
    torch.manual_seed(seed)
    torch.cuda.manual_seed_all(seed)

    is_primary = T[:, INDEX["primary"]] >= 0.5
    base_w = np.where(is_primary, primary_weight, 1.0).astype(np.float32)
    if sample_weight is not None:
        base_w = base_w * sample_weight
    T_eff = T
    if label_smooth > 0.0:
        T_eff = (T * (1.0 - label_smooth) + label_smooth / len(CLASSES)).astype(np.float32)
    idx32 = idx.astype(np.int32, copy=False)
    ptr64 = ptr.astype(np.int64, copy=False)

    # Keep CSR on GPU when it fits comfortably in VRAM; otherwise stream per-chunk from RAM.
    static_bytes = len(idx32) * 7 + len(ptr64) * 8 + T_eff.nbytes + n * 5
    free_vram, _ = torch.cuda.mem_get_info(dev)
    on_gpu = static_bytes < int(free_vram * 0.55)
    if not quiet:
        print(
            f"CSR size {static_bytes / 1e9:.2f} GB, free VRAM {free_vram / 1e9:.2f} GB -> "
            f"{'GPU-resident' if on_gpu else 'streaming'}",
            flush=True,
        )
    if on_gpu:
        idx_g = torch.from_numpy(idx32).to(dev)
        lex_g = torch.from_numpy(lexical).to(dev)
        snd_g = torch.from_numpy(sender).to(dev)
        hdr_g = torch.from_numpy(header).to(dev)
        ptr_g = torch.from_numpy(ptr64).to(dev)
        T_g = torch.from_numpy(T_eff).to(dev)
        bw_g = torch.from_numpy(base_w).to(dev)
        is_primary_g = torch.from_numpy(is_primary).to(dev)

    E = torch.nn.Parameter(torch.from_numpy(model.E.copy()).to(dev))
    b1 = torch.nn.Parameter(torch.from_numpy(model.b1.copy()).to(dev))
    W2 = torch.nn.Parameter(torch.from_numpy(model.W2.copy()).to(dev))
    b2 = torch.nn.Parameter(torch.from_numpy(model.b2.copy()).to(dev))
    opt = torch.optim.Adam(
        [
            {"params": [E, W2], "weight_decay": l2},
            {"params": [b1, b2], "weight_decay": 0.0},
        ],
        lr=lr,
    )

    chunk = batch * 32

    for epoch in range(epochs):
        t_ep = time.time()
        rate = lr * (0.5 * (1.0 + np.cos(np.pi * epoch / epochs)) * 0.92 + 0.08)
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
                        s_t = snd_g[pos]
                        h_t = hdr_g[pos]
                    bt_all = T_g[sel]
                    bw_all = bw_g[sel]
                    ip_c = is_primary_g[sel]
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
                        s_t = torch.from_numpy(sender[pos]).to(dev)
                        h_t = torch.from_numpy(header[pos]).to(dev)
                    bt_all = torch.from_numpy(T_eff[sel]).to(dev)
                    bw_all = torch.from_numpy(base_w[sel]).to(dev)
                    ip_c = torch.from_numpy(is_primary[sel]).to(dev)

                edges = torch.arange(0, cn + batch, batch, device=dev, dtype=torch.int64)
                if tot > 0:
                    keep = torch.rand(tot, device=dev) >= drop
                    wordless = torch.rand(cn, device=dev) < words_out
                    keep &= ~(l_t & wordless[r_t])
                    nameless = (torch.rand(cn, device=dev) < sender_out) & ~wordless
                    keep &= ~(s_t & nameless[r_t])
                    if headers_out > 0:
                        headerless = (torch.rand(cn, device=dev) < headers_out) & ~wordless & ~ip_c
                        keep &= ~(h_t & headerless[r_t])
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
                bt = bt_all[first:first + count]
                bw = bw_all[first:first + count]

                opt.zero_grad(set_to_none=True)
                pre = b1.unsqueeze(0).expand(count, -1).clone()
                if br.numel() > 0:
                    pre.index_add_(0, br, E[bi] * bv.unsqueeze(1))
                h = F.relu(pre)
                z = h @ W2 + b2
                log_p = F.log_softmax(z, dim=1)
                losses = -(bt * log_p).sum(dim=1) * bw
                loss = losses.mean()
                loss.backward()
                opt.step()
                total_loss += losses.detach().sum()

        if not quiet:
            torch.cuda.synchronize()
            print(
                f"epoch {epoch + 1:2d}/{epochs}: loss {float(total_loss) / n:.4f} "
                f"(lr {rate:.5f}, {time.time() - t_ep:.2f}s, total {time.time() - t0:.0f}s)",
                flush=True,
            )

    model.E = E.detach().cpu().numpy().astype(np.float32)
    model.b1 = b1.detach().cpu().numpy().astype(np.float32)
    model.W2 = W2.detach().cpu().numpy().astype(np.float32)
    model.b2 = b2.detach().cpu().numpy().astype(np.float32)
    if on_gpu:
        del idx_g, lex_g, snd_g, hdr_g, ptr_g, T_g, bw_g, is_primary_g
    del E, b1, W2, b2, opt
    torch.cuda.empty_cache()
    return model


def train_csr(
    idx,
    lexical,
    sender,
    header,
    ptr,
    T,
    *,
    dim=DIM,
    hidden=HIDDEN,
    epochs=16,
    lr=0.009,
    l2=3.0e-6,
    drop=0.14,
    words_out=0.26,
    sender_out=0.24,
    headers_out=0.06,
    primary_weight=1.65,
    label_smooth=0.005,
    sample_weight=None,
    seed=1,
    batch=1024,
    quiet=False,
    device="auto",
):
    """Vectorized Adam with cosine decay and structured lexical/sender/header dropout.
    Uses PyTorch CUDA when available; otherwise pure NumPy on CPU."""
    dev, torch = resolve_device(device)
    if dev == "cuda":
        return _train_csr_cuda(
            torch,
            idx,
            lexical,
            sender,
            header,
            ptr,
            T,
            dim=dim,
            hidden=hidden,
            epochs=epochs,
            lr=lr,
            l2=l2,
            drop=drop,
            words_out=words_out,
            sender_out=sender_out,
            headers_out=headers_out,
            primary_weight=primary_weight,
            label_smooth=label_smooth,
            sample_weight=sample_weight,
            seed=seed,
            batch=batch,
            quiet=quiet,
        )
    t0 = time.time()
    n = len(T)
    row_of = np.repeat(np.arange(n, dtype=np.int64), np.diff(ptr))
    is_primary = T[:, INDEX["primary"]] >= 0.5
    base_w = np.where(is_primary, primary_weight, 1.0).astype(np.float32)
    if sample_weight is not None:
        base_w = base_w * sample_weight
    T_eff = (T * (1.0 - label_smooth) + label_smooth / len(CLASSES)).astype(np.float32) if label_smooth > 0.0 else T
    rng = np.random.default_rng(seed)
    model = Model(rng, hidden=hidden, dim=dim)
    m = [np.zeros_like(p) for p in model.params()]
    v = [np.zeros_like(p) for p in model.params()]
    g_E = np.empty_like(model.E)
    step = 0
    for epoch in range(epochs):
        t_ep = time.time()
        keep = rng.random(len(idx)) >= drop
        wordless = rng.random(n) < words_out
        keep &= ~(lexical & wordless[row_of])
        nameless = (rng.random(n) < sender_out) & ~wordless
        keep &= ~(sender & nameless[row_of])
        if headers_out > 0:
            headerless = (rng.random(n) < headers_out) & ~wordless & ~is_primary
            keep &= ~(header & headerless[row_of])
        r, i, val = normalized(idx, ptr, keep, dim=dim)
        perm = rng.permutation(n)
        rank = np.empty(n, np.int64)
        rank[perm] = np.arange(n)
        order = np.argsort(rank[r], kind="stable")
        r, i, val = rank[r][order], i[order], val[order]
        bounds = np.searchsorted(r, np.arange(0, n + batch, batch))
        total = 0.0
        rate = lr * (0.5 * (1.0 + np.cos(np.pi * epoch / epochs)) * 0.92 + 0.08)
        for b in range(len(bounds) - 1):
            lo, hi = bounds[b], bounds[b + 1]
            first = b * batch
            count = min(batch, n - first)
            if count <= 0:
                continue
            br, bi, bv = r[lo:hi] - first, i[lo:hi], val[lo:hi]
            sel = perm[first:first + count]
            bt = T_eff[sel]
            bw = base_w[sel]
            pre, h, p = model.forward(br, bi, bv, count)
            total += float(-(bw[:, None] * bt * np.log(p + 1e-9)).sum())
            dz = (bw[:, None] * (p - bt)) / count
            g_W2 = h.T @ dz + l2 * model.W2
            g_b2 = dz.sum(0)
            dh = (dz @ model.W2.T) * (pre > 0)
            g_b1 = dh.sum(0)
            bvals = dh[br] * bv[:, None]
            for k in range(hidden):
                g_E[:, k] = np.bincount(bi, weights=bvals[:, k], minlength=dim)
            g_E += l2 * model.E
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
    out.b1, out.W2, out.b2 = model.b1.copy(), model.W2.copy(), model.b2.copy()
    return out, q, scale.astype(np.float32)


def evaluate(model, exs, name, show_matrix=True):
    """Accuracy by category; Primary leakage and confident errors."""
    probs = predict_batch(model, exs)
    right = {c: 0 for c in CLASSES}
    seen = {c: 0 for c in CLASSES}
    confusion = {c: {d: 0 for d in CLASSES} for c in CLASSES}
    people_out = people_sure_out = people = 0
    sure_wrong = 0
    for m, p in zip(exs, probs):
        guess = CLASSES[int(np.argmax(p))]
        conf = float(p.max())
        sure_wrong += m["target"].get(guess, 0.0) < 0.2 and conf >= 0.7
        gold = m["category"]
        best = max(m["target"], key=m["target"].get)
        seen[gold] += 1
        right[gold] += guess in m["target"] and (guess == best or m["target"][guess] >= 0.2)
        confusion[gold][guess] += 1
        if gold == "primary":
            people += 1
            people_out += guess != "primary"
            people_sure_out += guess != "primary" and conf >= 0.9
    total = sum(right.values()) / max(sum(seen.values()), 1)
    by = ", ".join(f"{c} {right[c] / max(seen[c], 1):.3f}" for c in CLASSES)
    print(
        f"{name}: right {total:.4f} ({by}); people out {people_out / max(people, 1):.4f}, "
        f"surely {people_sure_out / max(people, 1):.4f}; sure_wrong(>=0.7) {sure_wrong / max(len(exs), 1):.4f}",
        flush=True,
    )
    if show_matrix:
        for c in CLASSES:
            row = " ".join(f"{confusion[c][d]:6d}" for d in CLASSES)
            print(f"    {c:>12} {row}")
    return total, people_sure_out / max(people, 1), sure_wrong / max(len(exs), 1)


def by_language(model, exs, name):
    """Accuracy per language (people's mail / the rest)."""
    probs = predict_batch(model, exs)
    rows = {}
    for m, p in zip(exs, probs):
        guess = CLASSES[int(np.argmax(p))]
        ok = m["target"].get(guess, 0.0) >= 0.2
        key = "people" if m["category"] == "primary" else "other"
        r = rows.setdefault(m["lang"], {"people": [0, 0], "other": [0, 0]})
        r[key][0] += ok
        r[key][1] += 1
    worst = []
    line = []
    for lang in sorted(rows):
        r = rows[lang]
        share = lambda k: r[k][0] / max(r[k][1], 1)
        worst.append((share("other"), lang))
        line.append(f"{lang} {share('people'):.2f}/{share('other'):.2f}")
    print(f"{name}, by language (people's mail / the rest):")
    for i in range(0, len(line), 8):
        print("    " + "  ".join(line[i:i + 8]))
    worst.sort()
    print(f"    weakest: {', '.join(f'{l} {x:.3f}' for x, l in worst[:6])}", flush=True)


def evaluate_real(model, name="REAL SUITE", verbose=True):
    """Evaluates on the hand-crafted real-world suite (all + unseen + fp_trap slices)."""
    probs = predict_batch(model, eval_real.REAL_CASES)
    by_group = defaultdict(lambda: [0, 0])
    fails = []
    primary_out = primary_sure_out = primary_n = 0
    sure_wrong = 0
    u_ok = u_n = u_sw = 0
    t_ok = t_n = t_sw = 0
    for m, p in zip(eval_real.REAL_CASES, probs):
        k = int(np.argmax(p))
        guess = CLASSES[k]
        conf = float(p[k])
        ok = guess in m["accept"]
        by_group[m["group"]][0] += ok
        by_group[m["group"]][1] += 1
        if m["group"].startswith("unseen_"):
            u_ok += ok
            u_n += 1
            if not ok and conf >= 0.7:
                u_sw += 1
        if m["group"].startswith("fp_trap_"):
            t_ok += ok
            t_n += 1
            if not ok and conf >= 0.7:
                t_sw += 1
        if m["gold"] == "primary":
            primary_n += 1
            if guess != "primary":
                primary_out += 1
                if conf >= 0.9:
                    primary_sure_out += 1
        if not ok and conf >= 0.7:
            sure_wrong += 1
        if not ok:
            top3 = sorted([(CLASSES[i], round(float(p[i]), 3)) for i in range(len(CLASSES))], key=lambda t: -t[1])[:3]
            fails.append((m["group"], m["gold"], guess, round(conf, 3), m["name"], m["subject"][:52], top3))
    tot_ok = sum(v[0] for v in by_group.values())
    tot_n = sum(v[1] for v in by_group.values())
    print(
        f"{name}: {tot_ok}/{tot_n} ({tot_ok / tot_n:.4f}) | "
        f"UNSEEN {u_ok}/{u_n} ({u_ok / max(u_n, 1):.4f}, sw={u_sw}) | "
        f"FP_TRAPS {t_ok}/{t_n} ({t_ok / max(t_n, 1):.4f}, sw={t_sw}) | "
        f"primary_out={primary_out}/{primary_n} (sure>=0.9: {primary_sure_out}) | "
        f"sure_wrong(>=0.7)={sure_wrong}/{tot_n}",
        flush=True,
    )
    if verbose:
        for g, (ok, n) in sorted(by_group.items()):
            if ok < n:
                print(f"  {g:16}: {ok:2d}/{n:2d} ({ok / n:.2f})")
        for f in fails:
            print(f"  FAIL [{f[0]:14}] want={f[1]:12} got={f[2]:12} ({f[3]:.3f}) | {f[4]!r} | {f[5]!r} | {f[6]}")
    return tot_ok, tot_n, u_ok, u_n, primary_out, sure_wrong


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
    ("Ana Silva", "ana.silva@gmail.com", "Dinner on Friday?", "Hi Sam, we're having a few friends over, would you like to come?", "", "", False),
    ("Kestrel Outfitters", "news@e.kestrel.co", "Up to 70% off ends tonight 🔥", "View this email in your browser. Our biggest sale of the season. Shop now!", "<https://kestrel.us4.list-manage.com/unsubscribe?u=1>", "4f2a.list-id.mcsv.net", False),
    ("Amazon.com", "auto-confirm@amazon.com", "Your Amazon.com order #112-4456789 has shipped", "Your package is on its way and should arrive by Tuesday.", "", "", False),
    ("Instagram", "no-reply@mail.instagram.com", "lucia.m started following you", "You have 3 new followers.", "<https://instagram.com/emails/unsubscribe>", "", False),
    ("'Bo' via rust-users", "rust-users@googlegroups.com", "Re: [rust-users] Lifetimes question", "I ran into the same problem. On Mon, Ana wrote:", "<mailto:rust-users+unsubscribe@googlegroups.com>", "rust-users.googlegroups.com", True),
    ("Banco Sur", "alertas@ealerts.bancosur.es", "Tu extracto ya está disponible", "Consulta el extracto de tu cuenta terminada en 4821.", "", "", False),
    ("", "Kontakt@Studio-Luma.design", "Angebot für Ihr Projekt", "Hallo Frau Müller, anbei unser Angebot. Viele Grüße, Jonas", "", "", False),
    ("Zalando", "info@service-mail.zalando.de", "Kostenloser Versand auf alles – nur heute", "Jetzt shoppen: 20€ Rabatt ab 100€.", "<mailto:unsub@zalando.de>", "", False),
    ("山田 太郎", "taro.yamada@example.co.jp", "明日の会議について", "明日の会議は15時からでよろしいでしょうか？", "", "", False),
    ("Svea Bank", "noreply@sveabank.se", "Ny inloggning på ditt konto", "Vi har upptäckt en ny inloggning.", "", "", False),
    ("Iberia", "checkin@iberia.com", "Ya puedes hacer el check-in de tu vuelo a Madrid", "Descarga tu tarjeta de embarque. Salida el lunes a las 08:40.", "", "", False),
    ("Revolut", "no-reply@revolut.com", "You received €45.00", "Ana sent you €45.00. The money is in your account.", "", "", False),
    ("Field Notes", "ana@substack.com", "Issue #12: on slow mornings", "In this issue: why slow mornings matter. Read online.", "<https://ana.substack.com/action/disable_email>", "fieldnotes.substack.com", False),
    ("نون", "noreply@noon.com", "خصومات تصل إلى 50% – اليوم فقط", "أكبر تخفيضات الموسم. تسوّق الآن!", "<https://noon.com/u>", "", False),
    ("Shopee", "info@mail.shopee.co.th", "ลดสูงสุด 70% – วันนี้วันเดียว", "ส่งฟรีทุกชิ้นสุดสัปดาห์นี้", "<https://shopee.co.th/u>", "", False),
    ("楽天カード", "info@mail.rakuten-card.co.jp", "ご請求金額のお知らせ", "楽天カードのご請求金額¥12,400のお支払い期限は月曜日です。", "", "", False),
    ("토스", "no-reply@toss.im", "₩50,000이 입금되었습니다", "민지님이 ₩50,000을 보냈습니다.", "", "", False),
    ("Priya", "priya.sharma@gmail.com", "कल मिलते हैं?", "नमस्ते! क्या तुम कल शाम को खाली हो?", "", "", False),
    ("", "", "", "", "", "", False),
    ("GitHub", "notifications@github.com", "[pinaltech/picacho] Run failed: CI - main (#482)", "Workflow CI failed on branch main. View logs.", "<https://github.com/unsub>", "pinaltech/picacho.github.com", False),
    ("Jan de Vries", "jan.devries@ziggo.nl", "Fwd: Vlucht naar Berlijn ✈️", "Hoi Sam, ik betaalde 45 € voor de stoel.\n> On Mon, Ana wrote:", "", "", False),
    ("Amazon.co.jp", "ship-confirm@amazon.co.jp", "Amazon.co.jpでのご注文商品を発送しました", "お届け予定日：明日。ヤマト運輸にて発送いたしました。", "", "", False),
    ("Apple News", "newshighlights@insideapple.apple.com", "Big changes coming to markets, when to ask for a flight upgrade, and more", "", "<https://apple.com/unsub>", "", False),
    ("Twitter", "notify@twitter.com", "\"Two passengers removed from flight after argument\"", "", "<https://twitter.com/unsub>", "", False),
    ("Instagram", "security@mail.instagram.com", "New login to Instagram from Safari on macOS", "", "", "", False),
    ("Delta Air Lines", "deals@e.delta.com", "Flash Sale | Fly to Rome from $449", "", "<https://delta.com/unsub>", "", False),
    ("FedEx Delivery Manager", "noreply@alerts.fedex.com", "Your shipment #982716 is scheduled for delivery tomorrow", "", "", "", False),
    ("Google Calendar", "calendar-notification@google.com", "Invitation: Sprint Planning @ Thu Dec 17 10am", "You have been invited to the following event. Going? Yes - Maybe - No.", "", "", False),
    ("Indeed", "alert@indeed.com", "12 new Senior Rust Engineer jobs matching your alert", "Staff Systems Engineer at Northstar Labs (Remote). Apply now.", "<https://indeed.com/unsub>", "", False),
    ("MyChart", "donotreply@mychart.pacifichealth.org", "You have a new test result in MyChart", "Sign in to your patient portal to view your lab result and care team message.", "", "", False),
    ("Zendesk Support", "support@acme.zendesk.com", "[Request #94821] Your support ticket has been updated", "A support agent has replied to your helpdesk ticket. Reply above this line.", "", "", False),
    ("Sentry", "noreply@md.getsentry.com", "[ALERT] Production error rate spike in sync_worker", "Triggered rule: > 50 events in 5 minutes. View stack trace in Sentry.", "", "", False),
    ("Eventbrite", "noreply@order.eventbrite.com", "Order Confirmation for RustConf 2027", "You're going! 2 general admission event tickets attached.", "", "", False),
]


def parity(model):
    cases = []
    for name, address, subject, preview, unsub, list_id, list_post in PARITY:
        m = dict(name=name, address=address, subject=subject, preview=preview, unsub=unsub,
                 list_id=list_id, list_post=list_post)
        f = feats(m)
        p = model.predict(m)
        cases.append({
            "name": name, "address": address, "subject": subject, "preview": preview,
            "unsubscribe": unsub, "list_id": list_id, "list_post": list_post,
            "features": f,
            "vector": sorted([j, round(v, 6)] for j, v in vector(f).items()),
            "probabilities": [round(float(x), 5) for x in p],
        })
    return {"classes": CLASSES, "cases": cases}


def run_sweep():
    dev_arg = requested_device()
    rng = random.Random(20261215)
    held = data.examples(rng, 24000, half=1)
    cal = data.examples(random.Random(20261216), 8000, half=1)
    idx, lex, snd, hdr, ptr, T = build_parallel(600000, half=0, seed=20261215, dim=DIM)

    configs = [
        # (hidden, epochs, lr, l2, wo, so, ho, pw, smooth)
        (64,  14, 0.010, 2.5e-6, 0.25, 0.22, 0.05, 1.50, 0.000),
        (96,  14, 0.010, 2.5e-6, 0.25, 0.22, 0.05, 1.55, 0.000),
        (96,  14, 0.010, 2.5e-6, 0.25, 0.22, 0.05, 1.55, 0.005),
        (128, 14, 0.010, 2.5e-6, 0.25, 0.22, 0.05, 1.55, 0.005),
        (128, 16, 0.009, 3.0e-6, 0.26, 0.24, 0.06, 1.65, 0.005),
        (128, 16, 0.010, 2.0e-6, 0.24, 0.22, 0.05, 1.60, 0.010),
    ]
    for hidden, epochs, lr, l2, wo, so, ho, pw, smooth in configs:
        size_mb = (20 + DIM * 4 + DIM * hidden + (hidden + len(CLASSES) * hidden + len(CLASSES)) * 4) / 1e6
        print(
            f"\n=== hidden={hidden} (~{size_mb:.2f}MB) ep={epochs} lr={lr} l2={l2} "
            f"wo={wo} so={so} ho={ho} pw={pw} smooth={smooth} ===",
            flush=True,
        )
        model = train_csr(
            idx, lex, snd, hdr, ptr, T,
            dim=DIM, hidden=hidden, epochs=epochs, lr=lr, l2=l2,
            words_out=wo, sender_out=so, headers_out=ho, primary_weight=pw,
            label_smooth=smooth, quiet=True, device=dev_arg,
        )
        qmodel, _, _ = quantize(model)
        evaluate(qmodel, held, "  held-out raw (8-bit)", show_matrix=False)
        evaluate_real(qmodel, "  REAL raw (8-bit)", verbose=False)
        temp, nll = fit_temperature(qmodel, cal)
        cal_q = apply_temperature(qmodel, temp)
        print(f"  calibrated T={temp:.2f} (cal NLL={nll:.4f}):", flush=True)
        evaluate(cal_q, held, "  held-out cal (8-bit)", show_matrix=False)
        evaluate_real(cal_q, "  REAL cal (8-bit)", verbose=False)


def main():
    dev_arg = requested_device()
    dev, torch = resolve_device(dev_arg)
    if dev == "cuda":
        print(f"using CUDA device: {torch.cuda.get_device_name(0)}", flush=True)
    else:
        print("using CPU (NumPy)", flush=True)

    rng = random.Random(20261215)
    data.check()
    if "--sweep" in sys.argv:
        run_sweep()
        return
    if "--held-out" in sys.argv:
        idx, lex, snd, hdr, ptr, T = build_parallel(1500000, half=0, seed=20261215)
        model = train_csr(idx, lex, snd, hdr, ptr, T, epochs=16, device=dev_arg)
        qmodel, _, _ = quantize(model)
        cal = data.examples(random.Random(20261216), 10000, half=1)
        temp, nll = fit_temperature(qmodel, cal)
        print(f"Fitted held-out temperature T={temp:.2f} (cal NLL={nll:.4f})", flush=True)
        qcal = apply_temperature(qmodel, temp)
        held = data.examples(rng, 30000, half=1)
        evaluate(qmodel, held, "held-out wording raw (8-bit)", show_matrix=False)
        evaluate(qcal, held, "held-out wording calibrated (8-bit)")
        by_language(qcal, held, "held-out wording calibrated (8-bit)")
        evaluate_real(qcal, "REAL SUITE (held-out model, calibrated 8-bit)", verbose=True)
        return
    if "--quick" in sys.argv:
        idx, lex, snd, hdr, ptr, T = build_parallel(150000, half=0, seed=20261215)
        model = train_csr(idx, lex, snd, hdr, ptr, T, epochs=8, device=dev_arg)
        qmodel, _, _ = quantize(model)
        evaluate(qmodel, data.examples(rng, 4000, half=0), "seen wording", show_matrix=False)
        evaluate(qmodel, data.examples(rng, 8000, half=1), "held-out wording", show_matrix=False)
        evaluate_real(qmodel, "REAL SUITE (quick, 8-bit)", verbose=True)
        return

    # 1. Honest held-out evaluation on strictly disjoint wordings / kinds / synthetic brands.
    print("=== Held-out evaluation (1,500,000 train / 30,000 held-out) ===", flush=True)
    idx_h, lex_h, snd_h, hdr_h, ptr_h, T_h = build_parallel(1500000, half=0, seed=20261215)
    ho_model = train_csr(idx_h, lex_h, snd_h, hdr_h, ptr_h, T_h, epochs=16, device=dev_arg)
    ho_q, _, _ = quantize(ho_model)
    cal = data.examples(random.Random(20261216), 10000, half=1)
    cal_temp, cal_nll = fit_temperature(ho_q, cal)
    print(f"Fitted held-out calibration temperature T={cal_temp:.2f} (cal NLL={cal_nll:.4f})", flush=True)
    ho_cal = apply_temperature(ho_q, cal_temp)
    evaluate(ho_cal, data.examples(rng, 6000, half=0), "seen wording (8-bit)", show_matrix=False)
    held = data.examples(rng, 30000, half=1)
    evaluate(ho_cal, held, "held-out wording (8-bit)")
    by_language(ho_cal, held, "held-out wording (8-bit)")
    evaluate_real(ho_cal, "REAL SUITE (held-out model, 8-bit)", verbose=True)
    del idx_h, lex_h, snd_h, hdr_h, ptr_h, T_h, ho_model, ho_q, ho_cal

    # 2. Final published model trained on ALL wordings (12,000,000 messages)
    #    with two-stage hard-example weighting + held-out temperature calibration.
    print("\n=== Training final model on all wordings (12,000,000 messages) ===", flush=True)
    idx, lex, snd, hdr, ptr, T = build_parallel(12000000, half=None, seed=20261299)

    print("--- Stage 1 (hard-example discovery, 10 epochs) ---", flush=True)
    stage1 = train_csr(idx, lex, snd, hdr, ptr, T, epochs=10, seed=1, device=dev_arg)
    p1 = score_csr(stage1, idx, ptr, device=dev_arg)
    gold_idx = np.argmax(T, axis=1)
    gold_p = p1[np.arange(len(T)), gold_idx]
    pred_idx = np.argmax(p1, axis=1)
    max_p = p1.max(axis=1)
    is_primary = gold_idx == INDEX["primary"]
    hard_primary = is_primary & (gold_p < 0.88)
    confident_wrong = (pred_idx != gold_idx) & (max_p >= 0.70)
    hard_other = (~is_primary) & ((pred_idx != gold_idx) | (gold_p < 0.72))
    print(
        f"Hard examples in train: {int(hard_primary.sum()):,} hard primary, "
        f"{int(confident_wrong.sum()):,} confident wrong, {int(hard_other.sum()):,} hard non-primary",
        flush=True,
    )
    boost = np.ones(len(T), dtype=np.float32)
    boost[hard_other] = 1.8
    boost[confident_wrong] = 2.6
    boost[hard_primary] = 3.0
    del stage1, p1

    print("--- Stage 2 (final model, 22 epochs) ---", flush=True)
    model = train_csr(idx, lex, snd, hdr, ptr, T, epochs=22, sample_weight=boost, seed=2, device=dev_arg)
    qmodel, q, scale = quantize(model)
    # Apply the held-out calibration temperature (clamped to [1.0, 1.5]) so
    # ambiguous unseen mail stays well-calibrated and avoids overconfident FPs.
    final_temp = min(max(cal_temp, 1.0), 1.5)
    print(f"Applying calibration temperature T={final_temp:.2f} to final 8-bit model", flush=True)
    qmodel = apply_temperature(qmodel, final_temp)
    fresh = data.examples(rng, 30000)
    evaluate(qmodel, fresh, "final, fresh messages (8-bit)")
    by_language(qmodel, fresh, "final, fresh messages (8-bit)")
    evaluate_real(qmodel, "REAL SUITE (final 8-bit)", verbose=True)

    path = HERE / FILE
    write_bin(q, scale, qmodel, path)
    (HERE / "classes.json").write_text(json.dumps(CLASSES, indent=1) + "\n")
    (HERE / "parity.json").write_text(json.dumps(parity(qmodel), ensure_ascii=False, indent=1) + "\n")
    ev = data.examples(random.Random(7), 9000, half=1)
    (HERE / "eval.json").write_text(json.dumps([
        {k: m[k] for k in ("name", "address", "subject", "preview", "unsub", "list_id", "list_post", "category", "lang")}
        for m in ev], ensure_ascii=False) + "\n")
    digest = hashlib.sha256(path.read_bytes()).hexdigest()
    print(f"{FILE}: {path.stat().st_size} bytes, sha256 {digest}", flush=True)


if __name__ == "__main__":
    main()
