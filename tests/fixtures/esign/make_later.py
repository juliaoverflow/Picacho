# /// script
# requires-python = ">=3.12"
# dependencies = ["pyhanko==0.29.1", "cryptography", "lxml"]
# ///
"""Makes `later/`: files signed in 2021 whose signer's certificate has ended
since, with what they carry to show it was good then (PAdES, XAdES and CAdES
at the LT and LTA levels), containers (ASiC), CMS files, and PDFs added to
after signing. `uv run make_later.py` in this folder; needs xmlsec1 and
openssl. As in make.py, the signatures are theirs, pyHanko's and
cryptography's, and the keys are thrown away."""

import asyncio, base64, datetime, hashlib, io, os, subprocess, tempfile, zipfile
from cryptography import x509
from cryptography.hazmat.primitives import hashes, serialization
from cryptography.hazmat.primitives.asymmetric import ec, rsa
from cryptography.x509 import ocsp
from cryptography.x509.oid import ExtendedKeyUsageOID as EKU, NameOID, ObjectIdentifier

UTC = datetime.timezone.utc


def day(text):
    return datetime.datetime.fromisoformat(text).replace(tzinfo=UTC)


work = tempfile.mkdtemp()
os.makedirs("later", exist_ok=True)


def write(name, data):
    with open(f"later/{name}", "wb") as f:
        f.write(data if isinstance(data, bytes) else data.encode())


# Certificates: an authority for signers and one for timestamps, each to be
# on the tests' trusted list.

def der(tag, *parts):
    body = b"".join(parts)
    n = len(body)
    length = bytes([n]) if n < 128 else (lambda b: bytes([0x80 | len(b)]) + b)(n.to_bytes((n.bit_length() + 7) // 8, "big"))
    return bytes([tag]) + length + body


QCS = bytes.fromhex("04008e4601")
QC = x509.UnrecognizedExtension(ObjectIdentifier("1.3.6.1.5.5.7.1.3"), der(0x30, der(0x30, der(6, QCS + b"\x01")), der(0x30, der(6, QCS + b"\x04")), der(0x30, der(6, QCS + b"\x06"), der(0x30, der(6, QCS + b"\x06\x01")))))


def key(kind="ec"):
    return rsa.generate_private_key(65537, 2048) if kind == "rsa" else ec.generate_private_key(ec.SECP256R1())


def name(common):
    return x509.Name([x509.NameAttribute(NameOID.COUNTRY_NAME, "EE"), x509.NameAttribute(NameOID.ORGANIZATION_NAME, "Picacho Tests"), x509.NameAttribute(NameOID.COMMON_NAME, common)])


def certificate(common, k, by=None, ca=False, start="2019-01-01", end="2056-01-01", extra=(), crl=None):
    issuer, issuer_key = (by[0].subject, by[1]) if by else (name(common), k)
    b = x509.CertificateBuilder().subject_name(name(common)).issuer_name(issuer).public_key(k.public_key()).serial_number(x509.random_serial_number()).not_valid_before(day(start)).not_valid_after(day(end))
    b = b.add_extension(x509.BasicConstraints(ca, None), critical=True)
    usage = dict(digital_signature=not ca, content_commitment=not ca, key_encipherment=False, data_encipherment=False, key_agreement=False, key_cert_sign=ca, crl_sign=ca, encipher_only=False, decipher_only=False)
    b = b.add_extension(x509.KeyUsage(**usage), critical=True)
    b = b.add_extension(x509.SubjectKeyIdentifier.from_public_key(k.public_key()), critical=False)
    b = b.add_extension(x509.AuthorityKeyIdentifier.from_issuer_public_key(issuer_key.public_key()), critical=False)
    if crl:
        b = b.add_extension(x509.CRLDistributionPoints([x509.DistributionPoint([x509.UniformResourceIdentifier(crl)], None, None, None)]), critical=False)
    for e, critical in extra:
        b = b.add_extension(e, critical=critical)
    return b.sign(issuer_key, hashes.SHA256())


def pem(c):
    return c.public_bytes(serialization.Encoding.PEM)


def raw(c):
    return c.public_bytes(serialization.Encoding.DER)


SIGNERS, STAMPS = "http://crl.example.org/signers.crl", "http://crl.example.org/stamps.crl"
ca_key, tsa_ca_key = key(), key()
ca = certificate("Signers CA", ca_key, ca=True)
tsa_ca = certificate("Stamps CA", tsa_ca_key, ca=True)
ana_key, bo_key, stamp_key, ended_key, archive_key, ocsp_key = key("rsa"), key(), key("rsa"), key("rsa"), key("rsa"), key()
ana = certificate("Ana", ana_key, (ca, ca_key), start="2020-01-01", end="2022-01-01", extra=[(QC, False)], crl=SIGNERS)
bo = certificate("Bo", bo_key, (ca, ca_key), crl=SIGNERS)
STAMPING = (x509.ExtendedKeyUsage([EKU.TIME_STAMPING]), True)
stamp = certificate("Clock", stamp_key, (tsa_ca, tsa_ca_key), start="2020-01-01", extra=[STAMPING], crl=STAMPS)
ended = certificate("Ended Clock", ended_key, (tsa_ca, tsa_ca_key), start="2020-01-01", end="2023-01-01", extra=[STAMPING], crl=STAMPS)
archive = certificate("Archive Clock", archive_key, (tsa_ca, tsa_ca_key), extra=[STAMPING], crl=STAMPS)
responder = certificate("Responder", ocsp_key, (ca, ca_key), start="2021-01-01", end="2021-12-01", extra=[(x509.ExtendedKeyUsage([EKU.OCSP_SIGNING]), False), (x509.OCSPNoCheck(), False)])
for n, c in {"ca": ca, "tsa-ca": tsa_ca, "ana": ana, "bo": bo}.items():
    write(f"{n}.pem", pem(c))


def revocation_list(by, by_key, at, days=30, revoked=()):
    b = x509.CertificateRevocationListBuilder().issuer_name(by.subject).last_update(day(at)).next_update(day(at) + datetime.timedelta(days))
    for c, when in revoked:
        b = b.add_revoked_certificate(x509.RevokedCertificateBuilder().serial_number(c.serial_number).revocation_date(day(when)).build())
    return b.sign(by_key, hashes.SHA256())


SIGNED, ARCHIVED = day("2021-06-01T12:00:00"), day("2021-07-01T12:00:00")
signers_then = revocation_list(ca, ca_key, "2021-06-10")
stamps_then = revocation_list(tsa_ca, tsa_ca_key, "2021-06-10")
# What Check Online gets on 1 June 2026.
write("stamps-now.crl", raw(revocation_list(tsa_ca, tsa_ca_key, "2026-05-20")))
write("signers-now.crl", raw(revocation_list(ca, ca_key, "2026-05-20")))
b = ocsp.OCSPResponseBuilder().add_response(cert=ana, issuer=ca, algorithm=hashes.SHA256(), cert_status=ocsp.OCSPCertStatus.GOOD, this_update=day("2021-06-10"), next_update=day("2021-06-12"), revocation_time=None, revocation_reason=None)
made = b.responder_id(ocsp.OCSPResponderEncoding.HASH, responder).certificates([responder]).sign(ocsp_key, hashes.SHA256()).public_bytes(serialization.Encoding.DER)


def answered(response, at):
    """The same answer, made at another time: cryptography takes today's."""
    from asn1crypto import ocsp as asn1_ocsp

    r = asn1_ocsp.OCSPResponse.load(response)
    basic = r["response_bytes"]["response"].parsed
    data = basic["tbs_response_data"]
    data["produced_at"] = at
    basic["signature"] = ocsp_key.sign(data.dump(force=True), ec.ECDSA(hashes.SHA256()))
    r["response_bytes"]["response"] = basic
    return r.dump(force=True)


answer = answered(made, day("2021-06-10"))
write("answer.ocsp", answer)

# Timestamps, by pyHanko.

from asn1crypto import algos, cms, core, crl as asn1_crl, keys, x509 as asn1_x509  # noqa: E402
from pyhanko.pdf_utils import generic  # noqa: E402
from pyhanko.pdf_utils.incremental_writer import IncrementalPdfFileWriter  # noqa: E402
from pyhanko.pdf_utils.reader import PdfFileReader  # noqa: E402
from pyhanko.sign import fields, signers as ph, timestamps  # noqa: E402
from pyhanko.sign.validation.dss import DocumentSecurityStore  # noqa: E402
from pyhanko_certvalidator.registry import SimpleCertificateStore  # noqa: E402


def asn1(c):
    return asn1_x509.Certificate.load(raw(c))


def asn1_key(k):
    return keys.PrivateKeyInfo.load(k.private_bytes(serialization.Encoding.DER, serialization.PrivateFormat.PKCS8, serialization.NoEncryption()))


def store(*certs):
    s = SimpleCertificateStore()
    for c in certs:
        s.register(asn1(c))
    return s


stamper = timestamps.DummyTimeStamper(asn1(stamp), asn1_key(stamp_key), certs_to_embed=store(tsa_ca), fixed_dt=SIGNED)
ended_stamper = timestamps.DummyTimeStamper(asn1(ended), asn1_key(ended_key), certs_to_embed=store(tsa_ca), fixed_dt=SIGNED)
archiver = timestamps.DummyTimeStamper(asn1(archive), asn1_key(archive_key), certs_to_embed=store(tsa_ca), fixed_dt=ARCHIVED)


def token(who, over):
    return asyncio.run(who.async_timestamp(hashlib.sha256(over).digest(), "sha256"))


# PDFs.

FONT = b"<</Type/Font/Subtype/Type1/BaseFont/Helvetica>>"


def plain_pdf(form=False):
    objects = [b"<</Type/Catalog/Pages 2 0 R" + (b"/AcroForm<</Fields[5 0 R]/DA(/F 12 Tf)/DR<</Font<</F 6 0 R>>>>>>" if form else b"") + b">>", b"<</Type/Pages/Kids[3 0 R]/Count 1>>", b"<</Type/Page/Parent 2 0 R/MediaBox[0 0 200 100]/Contents 4 0 R/Resources<</Font<</F 6 0 R>>>>" + (b"/Annots[5 0 R]" if form else b"") + b">>", b"<</Length 41>>stream\nBT /F 18 Tf 20 50 Td (I agree to 100) Tj ET\nendstream", b"<</Type/Annot/Subtype/Widget/FT/Tx/T(place)/Rect[20 10 120 30]/P 3 0 R/F 4>>" if form else b"null", FONT]
    out, places = b"%PDF-1.7\n", []
    for i, o in enumerate(objects):
        places.append(len(out))
        out += f"{i + 1} 0 obj".encode() + o + b"endobj\n"
    xref = len(out)
    out += f"xref\n0 {len(objects) + 1}\n0000000000 65535 f \n".encode() + b"".join(f"{p:010} 00000 n \n".encode() for p in places)
    return out + f"trailer<</Size {len(objects) + 1}/Root 1 0 R>>\nstartxref\n{xref}\n%%EOF\n".encode()


def writer(source):
    return IncrementalPdfFileWriter(io.BytesIO(source))


def sign_pdf(source, who=(ana, ana_key), field="Sig", stamped=stamper, **more):
    signer = ph.SimpleSigner(asn1(who[0]), asn1_key(who[1]), store(ca))
    meta = ph.PdfSignatureMetadata(field_name=field, subfilter=fields.SigSeedSubFilter.PADES, md_algorithm="sha256", **more)
    out = io.BytesIO()
    ph.PdfSigner(meta, signer, timestamper=stamped).sign_pdf(writer(source), output=out)
    return out.getvalue()


def with_store(source, certs, crls, ocsps=()):
    out = io.BytesIO(source)
    from asn1crypto import ocsp as asn1_ocsp
    DocumentSecurityStore.add_dss(out, sig_contents=None, certs=[asn1(c) for c in certs], crls=[asn1_crl.CertificateList.load(raw(c)) for c in crls], ocsps=[asn1_ocsp.OCSPResponse.load(o) for o in ocsps])
    return out.getvalue()


def with_stamp(source, who):
    out = io.BytesIO()
    ph.PdfTimeStamper(who).timestamp_pdf(writer(source), "sha256", output=out)
    return out.getvalue()


def saved(w):
    out = io.BytesIO()
    w.write(out)
    return out.getvalue()


stamped = sign_pdf(plain_pdf())
long_term = with_store(stamped, [ca, tsa_ca], [signers_then, stamps_then])
write("pades-lt.pdf", long_term)
write("pades-lta.pdf", with_stamp(long_term, archiver))
# The timestamp's own certificate has ended too.
write("pades-lta-ended.pdf", with_stamp(with_store(sign_pdf(plain_pdf(), stamped=ended_stamper), [ca, tsa_ca], [signers_then, stamps_then]), archiver))
# The list from the time says she had been revoked after signing, or before.
for n, when in (("later", "2021-06-05"), ("before", "2021-05-05")):
    lists = [revocation_list(ca, ca_key, "2021-06-10", revoked=[(ana, when)]), stamps_then]
    write(f"pades-revoked-{n}.pdf", with_stamp(with_store(stamped, [ca, tsa_ca], lists), archiver))

# Added to after signing (by Bo, whose certificate hasn't ended).
by_bo = dict(who=(bo, bo_key), stamped=None)
form = sign_pdf(plain_pdf(form=True), **by_bo)


def filled(source):
    w = writer(source)
    field = w.root["/AcroForm"]["/Fields"][0]
    look = generic.StreamObject({generic.pdf_name("/Type"): generic.pdf_name("/XObject"), generic.pdf_name("/Subtype"): generic.pdf_name("/Form"), generic.pdf_name("/BBox"): generic.ArrayObject(map(generic.NumberObject, (0, 0, 100, 20)))}, stream_data=b"/Tx BMC EMC")
    field["/V"] = generic.pdf_string("Tallinn")
    field["/AP"] = generic.DictionaryObject({generic.pdf_name("/N"): w.add_object(look)})
    w.update_container(field)
    return saved(w)


def commented(source, **more):
    w = writer(source)
    page = w.root["/Pages"]["/Kids"][0]
    note = generic.DictionaryObject({generic.pdf_name("/Type"): generic.pdf_name("/Annot"), generic.pdf_name("/Subtype"): generic.pdf_name("/Text"), generic.pdf_name("/Rect"): generic.ArrayObject(map(generic.NumberObject, (150, 70, 170, 90))), generic.pdf_name("/Contents"): generic.pdf_string("Please check.")})
    for k, v in more.items():
        note[generic.pdf_name("/" + k)] = v
    if "/Annots" in page:
        page["/Annots"].append(w.add_object(note))
    else:
        page["/Annots"] = generic.ArrayObject([w.add_object(note)])
    w.update_container(page["/Annots"])
    w.update_container(page)
    return saved(w)


def rewritten(source):
    w = writer(source)
    page = w.root["/Pages"]["/Kids"][0]
    page["/Contents"] = w.add_object(generic.StreamObject(stream_data=b"BT /F 18 Tf 20 50 Td (I agree to 900) Tj ET"))
    w.update_container(page)
    return saved(w)


def redefined(source):
    """The page isn't touched, the font it is written in is."""
    w = writer(source)
    font = w.root["/Pages"]["/Kids"][0]["/Resources"]["/Font"]["/F"]
    font["/BaseFont"] = generic.pdf_name("/Symbol")
    w.update_container(font)
    return saved(w)


write("form.pdf", form)
write("form-filled.pdf", filled(form))
write("form-commented.pdf", commented(form))
write("form-rewritten.pdf", rewritten(form))
write("form-redefined.pdf", redefined(form))
write("form-script.pdf", commented(form, A=generic.DictionaryObject({generic.pdf_name("/S"): generic.pdf_name("/JavaScript"), generic.pdf_name("/JS"): generic.pdf_string("app.alert(1)")})))
write("form-signed-filled.pdf", filled(sign_pdf(form, field="Second", **by_bo)))
for level in fields.MDPPerm:
    certified = sign_pdf(plain_pdf(form=True), certify=True, docmdp_permissions=level, **by_bo)
    n = level.value
    write(f"certified-{n}-filled.pdf", filled(certified))
    write(f"certified-{n}-commented.pdf", commented(certified))
    write(f"certified-{n}-stamped.pdf", with_stamp(with_store(certified, [ca], [signers_then]), archiver))
w = writer(plain_pdf(form=True))
lock = fields.FieldMDPSpec(fields.FieldMDPAction.INCLUDE, fields=["place"])
fields.append_signature_field(w, fields.SigFieldSpec("Sig", field_mdp_spec=lock))
write("locked-filled.pdf", filled(sign_pdf(saved(w), **by_bo)))

# XAdES, by xmlsec1, with what is added to it canonicalized by libxml2.

from lxml import etree  # noqa: E402

DS, X132, X141 = "http://www.w3.org/2000/09/xmldsig#", "http://uri.etsi.org/01903/v1.3.2#", "http://uri.etsi.org/01903/v1.4.1#"
C14N, EXCLUSIVE, SHA256 = "http://www.w3.org/TR/2001/REC-xml-c14n-20010315", "http://www.w3.org/2001/10/xml-exc-c14n#", "http://www.w3.org/2001/04/xmlenc#sha256"


def b64(data):
    return base64.b64encode(data).decode()


def xades(who, k, references, objects="", wrap="{}", signed="2021-06-01T12:00:00Z"):
    algorithm = "ecdsa" if isinstance(k, ec.EllipticCurvePrivateKey) else "rsa"
    properties = f'<ds:Reference URI="#props" Type="http://uri.etsi.org/01903#SignedProperties"><ds:Transforms><ds:Transform Algorithm="{C14N}"/></ds:Transforms><ds:DigestMethod Algorithm="{SHA256}"/><ds:DigestValue/></ds:Reference>'
    qualifying = f'<ds:Object><xades:QualifyingProperties xmlns:xades="{X132}" xmlns:x141="{X141}" Target="#sig"><xades:SignedProperties Id="props"><xades:SignedSignatureProperties><xades:SigningTime>{signed}</xades:SigningTime><xades:SigningCertificateV2><xades:Cert><xades:CertDigest><ds:DigestMethod Algorithm="{SHA256}"/><ds:DigestValue>{b64(who.fingerprint(hashes.SHA256()))}</ds:DigestValue></xades:CertDigest></xades:Cert></xades:SigningCertificateV2></xades:SignedSignatureProperties></xades:SignedProperties></xades:QualifyingProperties></ds:Object>'
    template = wrap.format(f'<ds:Signature xmlns:ds="{DS}" Id="sig"><ds:SignedInfo><ds:CanonicalizationMethod Algorithm="{C14N}"/><ds:SignatureMethod Algorithm="http://www.w3.org/2001/04/xmldsig-more#{algorithm}-sha256"/>{references}{properties}</ds:SignedInfo><ds:SignatureValue/><ds:KeyInfo><ds:X509Data><ds:X509Certificate>{b64(raw(who))}</ds:X509Certificate></ds:X509Data></ds:KeyInfo>{objects}{qualifying}</ds:Signature>')
    paths = [os.path.join(work, n) for n in ("in.xml", "key.pem", "out.xml")]
    open(paths[0], "w").write(template)
    open(paths[1], "wb").write(k.private_bytes(serialization.Encoding.PEM, serialization.PrivateFormat.PKCS8, serialization.NoEncryption()))
    maps = []
    for uri, data in (("Contract%201.txt", CONTRACT), ("annex/heat.txt", ANNEX)):
        path = os.path.join(work, uri.replace("/", "-"))
        open(path, "wb").write(data)
        maps += [f"--url-map:{uri}", path]
    subprocess.run(["xmlsec1", "--sign", "--lax-key-search", "--enabled-reference-uris", "empty,same-doc,local,remote", *maps, "--id-attr:Id", f"{X132}:SignedProperties", "--id-attr:Id", f"{DS}:Object", "--privkey-pem", paths[1], "--output", paths[2], paths[0]], check=True, cwd=work)
    return open(paths[2], "rb").read()


def reference(uri):
    return f'<ds:Reference URI="{uri}"><ds:DigestMethod Algorithm="{SHA256}"/><ds:DigestValue/></ds:Reference>'


def canonical(node, exclusive=False):
    return etree.tostring(node, method="c14n", exclusive=exclusive, with_comments=False)


def stamp_property(tag, who, over):
    return f'<{tag}><ds:CanonicalizationMethod xmlns:ds="{DS}" Algorithm="{C14N}"/><xades:EncapsulatedTimeStamp>{b64(token(who, over).dump())}</xades:EncapsulatedTimeStamp></{tag}>'


def add(signature, *properties):
    """Adds unsigned properties at the end, in the document they are in."""
    q = signature.find(f".//{{{X132}}}QualifyingProperties")
    unsigned = q.find(f"{{{X132}}}UnsignedProperties/{{{X132}}}UnsignedSignatureProperties")
    if unsigned is None:
        unsigned = etree.SubElement(etree.SubElement(q, f"{{{X132}}}UnsignedProperties"), f"{{{X132}}}UnsignedSignatureProperties")
    for p in properties:
        # Parsed where its prefixes mean what they do there.
        held = etree.fromstring(f'<r xmlns:xades="{X132}" xmlns:x141="{X141}" xmlns:ds="{DS}">{p}</r>')
        unsigned.append(held[0])


def imprint(signature, referenced):
    """EN 319 132-1 §5.5.2.3."""
    out = b"".join(referenced)
    for n in ("SignedInfo", "SignatureValue", "KeyInfo"):
        out += canonical(signature.find(f"{{{DS}}}{n}"))
    for p in signature.find(f".//{{{X132}}}UnsignedSignatureProperties"):
        out += canonical(p)
    for o in signature.findall(f"{{{DS}}}Object"):
        if o.find(f"{{{X132}}}QualifyingProperties") is None:
            out += canonical(o)
    return out


def encapsulated(kind, *values):
    return "".join(f"<xades:{kind}>{b64(v)}</xades:{kind}>" for v in values)


def long_term_xades(signed, referenced, archived=True):
    doc = etree.fromstring(signed)
    signature = doc if doc.tag == f"{{{DS}}}Signature" else doc.find(f".//{{{DS}}}Signature")
    add(signature, stamp_property("xades:SignatureTimeStamp", stamper, canonical(signature.find(f"{{{DS}}}SignatureValue"))))
    add(signature, f"<xades:CertificateValues>{encapsulated('EncapsulatedX509Certificate', raw(ca))}</xades:CertificateValues>", f"<xades:RevocationValues><xades:OCSPValues>{encapsulated('EncapsulatedOCSPValue', answer)}</xades:OCSPValues></xades:RevocationValues>", f"<x141:TimeStampValidationData><xades:CertificateValues>{encapsulated('EncapsulatedX509Certificate', raw(tsa_ca))}</xades:CertificateValues><xades:RevocationValues><xades:CRLValues>{encapsulated('EncapsulatedCRLValue', raw(stamps_then))}</xades:CRLValues></xades:RevocationValues></x141:TimeStampValidationData>")
    if archived:
        properties = canonical(signature.find(f".//{{{X132}}}SignedProperties"))
        add(signature, stamp_property("x141:ArchiveTimeStamp", archiver, imprint(signature, [*referenced(signature), properties])))
    return etree.tostring(doc, xml_declaration=True, encoding="UTF-8")


CONTRACT = b"The rent is 100 a month.\n"
ANNEX = b"Heating is extra.\n"
PAYLOAD = '<ds:Object Id="payload"><Agreement xmlns="">Agreed.</Agreement></ds:Object>'
inside = xades(ana, ana_key, reference("#payload"), PAYLOAD)
payload = lambda s: [canonical(s.find(f"{{{DS}}}Object"))]  # noqa: E731
write("xades-lt.xml", long_term_xades(inside, payload, archived=False))
write("xades-lta.xml", long_term_xades(inside, payload))

# Beside the file they are of.

write("Contract 1.txt", CONTRACT)


def digest(data):
    return b64(hashlib.sha256(data).digest())


write("Contract 1.txt.xades", xades(bo, bo_key, reference("Contract%201.txt")))


def cms_sign(data, *who, detached=True, form="DER"):
    paths = [os.path.join(work, n) for n in ("data", "out")]
    open(paths[0], "wb").write(data)
    args = []
    for i, (c, k) in enumerate(who):
        p = os.path.join(work, f"{i}.pem")
        open(p, "wb").write(pem(c) + k.private_bytes(serialization.Encoding.PEM, serialization.PrivateFormat.PKCS8, serialization.NoEncryption()))
        args += ["-signer", p]
    subprocess.run(["openssl", "cms", "-sign", "-binary", "-in", paths[0], "-out", paths[1], "-outform", form, "-md", "sha256", *args, *([] if detached else ["-nodetach"])], check=True)
    return open(paths[1], "rb").read()


write("Contract 1.txt.p7s", cms_sign(CONTRACT, (bo, bo_key)))
inner = cms_sign(CONTRACT, (bo, bo_key), (ana, ana_key), detached=False)
write("Contract.txt.p7m", inner)
write("Contract.txt.p7m.p7m", b"-----BEGIN CMS-----\n" + base64.encodebytes(cms_sign(inner, (bo, bo_key), detached=False)) + b"-----END CMS-----\n")

# CAdES with an archive timestamp (EN 319 122-1 §5.5), put together with
# asn1crypto.


class HashIndex(core.Sequence):
    _fields = [("algorithm", algos.DigestAlgorithm), ("certificates", core.SequenceOf, {"spec": core.OctetString}), ("revocation", core.SequenceOf, {"spec": core.OctetString}), ("attributes", core.SequenceOf, {"spec": core.OctetString})]


def attribute(oid, *values):
    return der(0x30, core.ObjectIdentifier(oid).dump(), der(0x31, *values))


def cades_lta(data, archived=True):
    signed = cms.ContentInfo.load(cms_sign(data, (ana, ana_key), detached=False))["content"]
    info = signed["signer_infos"][0]
    certs = [raw(ana), raw(ca), raw(tsa_ca)]
    crls = [raw(signers_then), raw(stamps_then)]
    first = token(stamper, info["signature"].native).dump()
    attributes = [attribute("1.2.840.113549.1.9.16.2.14", first)]
    fields_ = [info[n].dump() for n in ("version", "sid", "digest_algorithm", "signed_attrs", "signature_algorithm", "signature")]
    if archived:
        sha = lambda b: hashlib.sha256(b).digest()  # noqa: E731
        index = HashIndex({"algorithm": {"algorithm": "sha256"}, "certificates": [sha(c) for c in certs], "revocation": [sha(c) for c in crls], "attributes": [sha(core.ObjectIdentifier("1.2.840.113549.1.9.16.2.14").dump() + first)]}).dump()
        over = signed["encap_content_info"]["content_type"].dump() + sha(data) + b"".join(fields_) + index
        t = token(archiver, over)
        stamped_ = t["content"]["signer_infos"][0]
        body = b"".join(stamped_[n].dump() for n in ("version", "sid", "digest_algorithm", "signed_attrs", "signature_algorithm", "signature"))
        body = der(0x30, body, der(0xA1, attribute("0.4.0.19122.1.5", index)))
        c = t["content"]
        parts = [c[n].dump() for n in ("version", "digest_algorithms", "encap_content_info", "certificates")]
        t = der(0x30, core.ObjectIdentifier("1.2.840.113549.1.7.2").dump(), der(0xA0, der(0x30, *parts, der(0x31, body))))
        attributes.append(attribute("0.4.0.1733.2.4", t))
    signer = der(0x30, *fields_, der(0xA1, *attributes))
    parts = [signed[n].dump() for n in ("version", "digest_algorithms", "encap_content_info")]
    content = der(0x30, *parts, der(0xA0, *certs), der(0xA1, *crls), der(0x31, signer))
    return der(0x30, core.ObjectIdentifier("1.2.840.113549.1.7.2").dump(), der(0xA0, content))


write("cades-lt.txt.p7m", cades_lta(CONTRACT, archived=False))
write("cades-lta.txt.p7m", cades_lta(CONTRACT))

# Containers.


def container(name, kind, files):
    out = io.BytesIO()
    with zipfile.ZipFile(out, "w") as z:
        z.writestr(zipfile.ZipInfo("mimetype"), f"application/vnd.etsi.asic-{kind}+zip")
        for n, data in files.items():
            z.writestr(zipfile.ZipInfo(n), data, zipfile.ZIP_DEFLATED)
    write(name, out.getvalue())


ASIC = "http://uri.etsi.org/02918/v1.2.1#"
WRAP = f'<asic:XAdESSignatures xmlns:asic="{ASIC}">{{}}</asic:XAdESSignatures>'
both = {"Contract 1.txt": CONTRACT, "annex/heat.txt": ANNEX}
refs = reference("Contract%201.txt") + reference("annex/heat.txt")
container("simple-cades.asics", "s", {"Contract 1.txt": CONTRACT, "META-INF/signature.p7s": cms_sign(CONTRACT, (bo, bo_key))})
container("simple-xades.asics", "s", {"Contract 1.txt": CONTRACT, "META-INF/signatures.xml": xades(bo, bo_key, reference("Contract%201.txt"), wrap=WRAP)})
signed = xades(bo, bo_key, refs, wrap=WRAP)
container("extended-xades.asice", "e", {**both, "META-INF/signatures0.xml": signed})
container("extended-more.asice", "e", {**both, "note.txt": b"Not agreed on.\n", "META-INF/signatures0.xml": signed})
container("extended-changed.asice", "e", {**both, "annex/heat.txt": b"Heating is included.\n", "META-INF/signatures0.xml": signed})
container("extended-xades-lta.asice", "e", {**both, "META-INF/signatures0.xml": long_term_xades(xades(ana, ana_key, refs, wrap=WRAP), lambda s: [CONTRACT, ANNEX])})


def manifest(signature, kind, files):
    rows = "".join(f'<asic:DataObjectReference URI="{n.replace(" ", "%20")}"><ds:DigestMethod Algorithm="{SHA256}"/><ds:DigestValue>{digest(d)}</ds:DigestValue></asic:DataObjectReference>' for n, d in files.items())
    return f'<?xml version="1.0" encoding="UTF-8"?><asic:ASiCManifest xmlns:asic="{ASIC}" xmlns:ds="{DS}"><asic:SigReference URI="{signature}" MimeType="{kind}"/>{rows}</asic:ASiCManifest>'.encode()


listed = manifest("META-INF/signature001.p7s", "application/pkcs7-signature", both)


def detached_long_term(data):
    """CAdES with its validation data, but no archive timestamp of its own."""
    info = cms.ContentInfo.load(cades_lta(data, archived=False))
    signed = info["content"]
    parts = [signed[n].dump() for n in ("version", "digest_algorithms")]
    encap = der(0x30, core.ObjectIdentifier("1.2.840.113549.1.7.1").dump())
    rest = [signed[n].dump() for n in ("certificates", "crls", "signer_infos")]
    return der(0x30, core.ObjectIdentifier("1.2.840.113549.1.7.2").dump(), der(0xA0, der(0x30, *parts, encap, *rest)))


signature = detached_long_term(listed)
files = {**both, "META-INF/ASiCManifest001.xml": listed, "META-INF/signature001.p7s": signature}
container("extended-cades.asice", "e", files)
archive_list = manifest("META-INF/timestamp001.tst", "application/vnd.etsi.timestamp-token", files)
container("extended-cades-lta.asice", "e", {**files, "META-INF/ASiCArchiveManifest.xml": archive_list, "META-INF/timestamp001.tst": token(archiver, archive_list).dump()})
