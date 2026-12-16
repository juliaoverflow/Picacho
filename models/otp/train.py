"""Trains Veil OTP v2, the sign-in code model, and writes what the app downloads.

    python3 train.py            # numpy only: otp-v2.bin and parity.json
    python3 train.py --coreml   # also otp-v2.mlmodel (needs coremltools)
    python3 train.py --sweep    # compare hyperparameters and thresholds on held-out + real eval

The model scores one candidate at a time from its v2 features (`features.py`):
a bag of hashed context, concept, and structural features averaged into a small
hidden layer, and a logistic output. `otp-v2.bin` is read by Picacho's native
runtime; `otp-v2.mlmodel` is the same network for Core ML on Apple platforms.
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
from features import DIM, MAX_TEXT, candidates, features, fnv1a, vector

HIDDEN = 32
THRESHOLD = 0.5
FILE = "otp-v2.bin"
COREML_FILE = "otp-v2.mlmodel"
HERE = Path(__file__).parent

LEXICAL = (
    "L:", "LP:", "L0:", "L1:", "L2:",
    "R:", "RP:", "R0:", "R1:", "R2:",
    "LB:", "LB0:", "RB:", "RB0:",
    "S:", "SP:", "SB:",
)


def _featurize_chunk(msgs):
    idx = []
    lexical = []
    lengths = []
    ys = []
    missed = 0
    mask = DIM - 1
    for subject, body, code in msgs:
        text = (subject + "\n" + body)[:MAX_TEXT]
        cands = candidates(text)
        nc = len(cands)
        found = False
        for s, e in cands:
            label = 1 if code is not None and text[s:e] == code else 0
            found |= bool(label)
            fs = features(subject, text, s, e, nc)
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


def build_dataset(msgs, workers=None):
    """Parallel direct-to-CSR featurization: returns (idx, lexical, ptr, ys, missed)."""
    t0 = time.time()
    n_workers = workers or min(max(os.cpu_count() or 1, 1), 16)
    if len(msgs) < 2000 or n_workers == 1:
        idx, lex, lengths, ys, missed = _featurize_chunk(msgs)
    else:
        chunk_size = max(500, (len(msgs) + n_workers * 4 - 1) // (n_workers * 4))
        chunks = [msgs[i:i + chunk_size] for i in range(0, len(msgs), chunk_size)]
        with Pool(n_workers) as pool:
            parts = pool.map(_featurize_chunk, chunks)
        idx = np.concatenate([p[0] for p in parts])
        lex = np.concatenate([p[1] for p in parts])
        lengths = np.concatenate([p[2] for p in parts])
        ys = np.concatenate([p[3] for p in parts])
        missed = sum(p[4] for p in parts)
    ptr = np.empty(len(lengths) + 1, np.int64)
    ptr[0] = 0
    np.cumsum(lengths, out=ptr[1:])
    print(f"built {len(ys)} candidates ({int(ys.sum())} pos, {missed} missed, "
          f"{len(idx)} feats) from {len(msgs)} msgs in {time.time() - t0:.1f}s", flush=True)
    return idx.astype(np.int64), lex, ptr, ys, missed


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
):
    """Vectorized Adam with cosine decay, feature dropout, and lexical dropout."""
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
            print(f"epoch {epoch + 1:2d}/{epochs}: loss {total / n:.5f} (lr {rate:.5f}, {time.time() - t_ep:.1f}s)", flush=True)
    return model


def score_csr(model, idx, ptr):
    n = len(ptr) - 1
    if n == 0:
        return np.array([], np.float32)
    r, i, val = normalized(idx, ptr, np.ones(len(idx), bool))
    _, _, p = model.forward_csr(r, i, val, n)
    return p


def evaluate(model, msgs, name, threshold=THRESHOLD):
    tp = fp = fn = 0
    msg_ok = 0
    spans = []
    idx_list = []
    lengths = []
    mask = DIM - 1
    for subject, body, code in msgs:
        text = (subject + "\n" + body)[:MAX_TEXT]
        cands = candidates(text)
        nc = len(cands)
        start_i = len(lengths)
        for s, e in cands:
            fs = features(subject, text, s, e, nc)
            for f in fs:
                idx_list.append(fnv1a(f) & mask)
            lengths.append(len(fs))
        spans.append((text, cands, code, start_i, len(lengths)))
    if lengths:
        ptr = np.empty(len(lengths) + 1, np.int64)
        ptr[0] = 0
        np.cumsum(np.array(lengths, np.int64), out=ptr[1:])
        probs = score_csr(model, np.array(idx_list, np.int64), ptr)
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
    print(f"{name:38}: P={precision:.4f} R={recall:.4f} F1={f1:.4f} "
          f"exact={msg_ok / len(msgs):.4f} (fp={fp}, fn={fn})", flush=True)
    return precision, recall, fp, fn


def evaluate_real(model, threshold=THRESHOLD, verbose=True):
    by_cat = defaultdict(lambda: [0, 0, 0, 0])
    failures = []
    for cat, subject, body, want in eval_real.REAL_CASES:
        text = (subject + "\n" + body)[:MAX_TEXT]
        cands = candidates(text)
        nc = len(cands)
        found = set()
        scored = []
        if cands:
            _, p = model.forward([vector(features(subject, text, s, e, nc)) for s, e in cands])
            scored = [(text[s:e], float(q)) for (s, e), q in zip(cands, p)]
            found = {c for c, q in scored if q >= threshold}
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
    print(f"REAL SUITE (@{threshold:.2f}): {tot_ok}/{tot_n} exact ({tot_ok/tot_n:.3f}), fp={tot_fp}, fn={tot_fn}", flush=True)
    if verbose:
        for cat, (ok, n, fp, fn) in sorted(by_cat.items()):
            print(f"  {cat:15}: {ok:2d}/{n:2d} exact (fp={fp}, fn={fn})", flush=True)
        for fail in failures:
            print(f"  FAIL [{fail[0]}] {fail[1]!r}: want={fail[2]} got={fail[3]} scores={fail[4]}", flush=True)
    return tot_ok, tot_n, tot_fp, tot_fn


def write_bin(model, path, threshold=THRESHOLD):
    with open(path, "wb") as f:
        f.write(b"PICAOTP1")
        f.write(struct.pack("<IIf", DIM, model.hidden, threshold))
        f.write(model.E.astype("<f4").tobytes())
        f.write(model.b1.astype("<f4").tobytes())
        f.write(model.w2.astype("<f4").tobytes())
        f.write(struct.pack("<f", float(model.b2)))


def write_coreml(model, path):
    import coremltools as ct
    from coremltools.models import datatypes
    from coremltools.models.neural_network import NeuralNetworkBuilder
    from coremltools.proto import FeatureTypes_pb2

    builder = NeuralNetworkBuilder(
        [("features", datatypes.Array(DIM))],
        [("probability", datatypes.Array(1))],
    )
    builder.add_inner_product(
        "hidden", W=model.E.T.copy(), b=model.b1, input_channels=DIM,
        output_channels=model.hidden, has_bias=True,
        input_name="features", output_name="hidden_pre",
    )
    builder.add_activation("relu", "RELU", "hidden_pre", "hidden")
    builder.add_inner_product(
        "logit", W=model.w2.reshape(1, model.hidden), b=np.array([model.b2]),
        input_channels=model.hidden, output_channels=1, has_bias=True,
        input_name="hidden", output_name="logit",
    )
    builder.add_activation("sigmoid", "SIGMOID", "logit", "probability")
    spec = builder.spec
    float32 = FeatureTypes_pb2.ArrayFeatureType.FLOAT32
    spec.description.input[0].type.multiArrayType.dataType = float32
    spec.description.output[0].type.multiArrayType.dataType = float32
    spec.description.metadata.shortDescription = (
        "Picacho: whether a number in an email is a sign-in or verification code.")
    spec.description.metadata.license = "MIT"
    ct.utils.save_spec(spec, str(path))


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
        ("Verify your billing address", "Please confirm your ZIP code: 85140 in Phoenix, AZ 85001. Visit https://acme.test/u/928374"),
    ]
    out = []
    for subject, body in cases:
        text = (subject + "\n" + body)[:MAX_TEXT]
        cands = candidates(text)
        nc = len(cands)
        rows = []
        for s, e in cands:
            f = features(subject, text, s, e, nc)
            x = vector(f)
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


def coreml_ready():
    if "--coreml" not in sys.argv:
        return
    if sys.version_info >= (3, 14):
        sys.exit(f"--coreml needs Python 3.13 or older (coremltools has no build for "
                 f"{sys.version_info.major}.{sys.version_info.minor}): see README.md, Training.")
    try:
        import coremltools  # noqa: F401
    except ImportError:
        sys.exit("--coreml needs coremltools: see README.md, Training.")


def run_sweep():
    rng = random.Random(20261214)
    halves = [data.split(t) for t in
              (data.POSITIVE, data.POSITIVE_MORE, data.NEGATIVE, data.NEGATIVE_MORE)]
    pos_train = halves[0][0] + halves[1][0]
    neg_train = halves[2][0] + halves[3][0]
    train_msgs = data.messages(rng, pos_train, neg_train, 120000)
    test_en = data.messages(rng, halves[0][1], halves[2][1], 5000)
    test_more = data.messages(rng, halves[1][1], halves[3][1], 5000, include_digests=False)
    idx, lex, ptr, ys, _ = build_dataset(train_msgs)

    for hidden, pw, wo in [(16, 1.0, 0.2), (32, 1.0, 0.22), (32, 0.8, 0.25), (32, 1.2, 0.25)]:
        print(f"\n=== hidden={hidden} pos_weight={pw} words_out={wo} ===", flush=True)
        model = train(idx, lex, ptr, ys, hidden=hidden, epochs=12, pos_weight=pw, words_out=wo, quiet=True)
        for th in (0.4, 0.5, 0.6):
            print(f"  -- threshold {th:.2f} --", flush=True)
            evaluate(model, test_en, "  held-out English", threshold=th)
            evaluate(model, test_more, "  held-out other langs", threshold=th)
            evaluate_real(model, threshold=th, verbose=(th == 0.5))


def main():
    if "--sweep" in sys.argv:
        run_sweep()
        return

    coreml_ready()
    rng = random.Random(20261214)
    # 1. Held-out evaluation on disjoint templates (English + other languages)
    halves = [data.split(t) for t in
              (data.POSITIVE, data.POSITIVE_MORE, data.NEGATIVE, data.NEGATIVE_MORE)]
    pos_train = halves[0][0] + halves[1][0]
    neg_train = halves[2][0] + halves[3][0]
    train_msgs = data.messages(rng, pos_train, neg_train, 200000)
    test_en = data.messages(rng, halves[0][1], halves[2][1], 6000)
    test_more = data.messages(rng, halves[1][1], halves[3][1], 6000, include_digests=False)
    idx, lex, ptr, ys, _ = build_dataset(train_msgs)
    model = train(idx, lex, ptr, ys, hidden=HIDDEN, epochs=14, lr=0.015, l2=2e-6, drop=0.12, words_out=0.22, pos_weight=1.0)
    evaluate(model, train_msgs[:6000], "seen wording")
    evaluate(model, test_en, "held-out wording, English")
    evaluate(model, test_more, "held-out wording, other languages")
    evaluate_real(model, threshold=THRESHOLD, verbose=True)

    # 2. Final model trained on ALL templates with 400,000 messages (~1.6M+ candidates)
    #    plus one round of hard-example boosting on training misclassifications.
    print("\n=== Training final model on all templates ===", flush=True)
    everything = (data.POSITIVE + data.POSITIVE_MORE, data.NEGATIVE + data.NEGATIVE_MORE)
    all_msgs = data.messages(rng, *everything, 400000)
    idx, lex, ptr, ys, _ = build_dataset(all_msgs)

    stage1 = train(idx, lex, ptr, ys, hidden=HIDDEN, epochs=10, lr=0.015, l2=2e-6, drop=0.12, words_out=0.22, pos_weight=1.0, seed=1)
    p1 = score_csr(stage1, idx, ptr)
    hard_neg = (ys == 0) & (p1 >= 0.15)
    hard_pos = (ys == 1) & (p1 < 0.85)
    print(f"Hard examples in train: {int(hard_neg.sum())} hard negatives, {int(hard_pos.sum())} hard positives", flush=True)
    boost = np.ones(len(ys), dtype=np.float32)
    boost[hard_neg] = 2.5
    boost[hard_pos] = 2.0

    model = train(
        idx, lex, ptr, ys, hidden=HIDDEN, epochs=18, lr=0.015, l2=2e-6,
        drop=0.12, words_out=0.22, pos_weight=1.0, sample_weight=boost, seed=2,
    )
    evaluate(model, data.messages(rng, *everything, 10000), "final, fresh messages")
    evaluate_real(model, threshold=THRESHOLD, verbose=True)

    write_bin(model, HERE / FILE)
    (HERE / "parity.json").write_text(json.dumps(parity(model), ensure_ascii=False, indent=1))
    if "--coreml" in sys.argv:
        write_coreml(model, HERE / COREML_FILE)
    for name in [FILE, COREML_FILE]:
        path = HERE / name
        if path.exists():
            digest = hashlib.sha256(path.read_bytes()).hexdigest()
            print(f"{name}: {path.stat().st_size} bytes, sha256 {digest}", flush=True)


if __name__ == "__main__":
    main()
