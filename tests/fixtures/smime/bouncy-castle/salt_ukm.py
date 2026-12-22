"""Turns a message Interop.java wrote with a ukm into what RFC 8418 says.

Bouncy Castle 1.86 puts the ukm in the ECC-CMS-SharedInfo but leaves it out as
HKDF's salt, which section 2.2 requires ("if ukm is provided, then salt =
ukm"). This opens its message, checks that, and wraps the same content key
again with the salt: python3 salt_ukm.py x25519.key IN OUT (needs the
`cryptography` package).
"""

import base64
import sys

from cryptography.hazmat.primitives import hashes, keywrap
from cryptography.hazmat.primitives.asymmetric.x25519 import X25519PublicKey
from cryptography.hazmat.primitives.kdf.hkdf import HKDF
from cryptography.hazmat.primitives.serialization import load_pem_private_key

UKM = bytes(range(32))


def tlv(tag, value):
    return bytes([tag, len(value)]) + value


key_file, source, target = sys.argv[1:]
key = load_pem_private_key(open(key_file, "rb").read(), None)
lines = open(source).read().split("\n")
der = base64.b64decode("".join(l for l in lines if not l.startswith("-")))
at = der.index(bytes.fromhex("300506032b656e032100")) + 10
secret = key.exchange(X25519PublicKey.from_public_bytes(der[at : at + 32]))
wrapped = der.index(b"\x04\x28", at + 32) + 2
wrap = tlv(0x30, tlv(6, bytes.fromhex("60864801650304012d")))
bits = tlv(0xA2, tlv(4, (256).to_bytes(4, "big")))
info = tlv(0x30, wrap + tlv(0xA0, tlv(4, UKM)) + bits)


def kek(salt):
    return HKDF(hashes.SHA256(), 32, salt, info).derive(secret)


content_key = keywrap.aes_key_unwrap(kek(None), der[wrapped : wrapped + 40])
again = keywrap.aes_key_wrap(kek(UKM), content_key)
der = der[:wrapped] + again + der[wrapped + 40 :]
text = base64.b64encode(der).decode()
body = "\n".join(text[i : i + 64] for i in range(0, len(text), 64))
open(target, "w").write(f"-----BEGIN CMS-----\n{body}\n-----END CMS-----\n")
