# /// script
# requires-python = ">=3.12"
# dependencies = ["pyhanko==0.29.1", "cryptography", "lxml"]
# ///
"""Makes the signed files here: `uv run make.py` in this folder. Needs
xmlsec1. The signatures are xmlsec1's and pyHanko's, not Picacho's, so the
tests check it against others. The keys are thrown away."""

import base64, datetime, hashlib, io, os, subprocess, tempfile
from cryptography import x509
from cryptography.hazmat.primitives import hashes, serialization
from cryptography.hazmat.primitives.asymmetric import ec, rsa
from cryptography.x509.oid import ExtendedKeyUsageOID as EKU, NameOID, ObjectIdentifier

UTC = datetime.timezone.utc
START = datetime.datetime(2026, 1, 1, tzinfo=UTC)
END = datetime.datetime(2056, 1, 1, tzinfo=UTC)
SIGNED = datetime.datetime(2026, 6, 1, 12, 0, tzinfo=UTC)
work = tempfile.mkdtemp()


def write(name, data):
    os.makedirs(os.path.dirname(name) or ".", exist_ok=True)
    with open(name, "wb") as f:
        f.write(data if isinstance(data, bytes) else data.encode())


# Certificates.

def der(tag, *parts):
    body = b"".join(parts)
    n = len(body)
    length = bytes([n]) if n < 128 else (lambda b: bytes([0x80 | len(b)]) + b)(n.to_bytes((n.bit_length() + 7) // 8, "big"))
    return bytes([tag]) + length + body


def oid(dotted):
    return ObjectIdentifier(dotted) and der(6, encode_oid(dotted))


def encode_oid(dotted):
    a, b, *rest = map(int, dotted.split("."))
    out = bytes([a * 40 + b])
    for n in rest:
        part = [n & 127]
        while n := n >> 7:
            part.append(n & 127 | 128)
        out += bytes(reversed(part))
    return out


def qc_statements(*kinds, device=True):
    parts = [der(0x30, oid("0.4.0.1862.1.1"))]
    if device:
        parts.append(der(0x30, oid("0.4.0.1862.1.4")))
    if kinds:
        parts.append(der(0x30, oid("0.4.0.1862.1.6"), der(0x30, *map(oid, kinds))))
    return x509.UnrecognizedExtension(ObjectIdentifier("1.3.6.1.5.5.7.1.3"), der(0x30, *parts))


ESIGN, ESEAL = "0.4.0.1862.1.6.1", "0.4.0.1862.1.6.2"


def key(kind="rsa"):
    return ec.generate_private_key(ec.SECP256R1()) if kind == "ec" else rsa.generate_private_key(65537, 2048)


def certificate(name, public, issuer=None, ca=False, country="EE", extra=(), start=START, end=END, serial=None):
    subject = x509.Name([x509.NameAttribute(NameOID.COUNTRY_NAME, country), x509.NameAttribute(NameOID.ORGANIZATION_NAME, "Picacho Tests"), x509.NameAttribute(NameOID.COMMON_NAME, name)])
    by, by_key = issuer or (None, public)
    b = x509.CertificateBuilder().subject_name(subject).issuer_name(by.subject if by else subject)
    b = b.public_key(public.public_key()).serial_number(serial or x509.random_serial_number()).not_valid_before(start).not_valid_after(end)
    b = b.add_extension(x509.BasicConstraints(ca, None), critical=True)
    usage = dict(digital_signature=False, content_commitment=not ca, key_encipherment=False, data_encipherment=False, key_agreement=False, key_cert_sign=ca, crl_sign=ca, encipher_only=False, decipher_only=False)
    b = b.add_extension(x509.KeyUsage(**usage), critical=True)
    b = b.add_extension(x509.SubjectKeyIdentifier.from_public_key(public.public_key()), critical=False)
    b = b.add_extension(x509.AuthorityKeyIdentifier.from_issuer_public_key(by_key.public_key()), critical=False)
    if by:
        b = b.add_extension(x509.CRLDistributionPoints([x509.DistributionPoint([x509.UniformResourceIdentifier(f"http://crl.example.org/{by.subject.get_attributes_for_oid(NameOID.COMMON_NAME)[0].value.replace(' ', '-').lower()}.crl")], None, None, None)]), critical=False)
    for extension, critical in extra:
        b = b.add_extension(extension, critical=critical)
    return b.sign(by_key, hashes.SHA256())


def pem(c):
    return c.public_bytes(serialization.Encoding.PEM)


root_key, ca_key, other_key = key(), key(), key()
root = certificate("Test Root", root_key, ca=True)
ca = certificate("Test Issuing CA", ca_key, (root, root_key), ca=True)
other = certificate("Unlisted CA", other_key, ca=True)
by = (ca, ca_key)
signers = {
    "ana": (key(), dict(extra=[(qc_statements(ESIGN), False)])),
    "seal": (key("ec"), dict(extra=[(qc_statements(ESEAL), False)])),
    "software": (key("ec"), dict(extra=[(qc_statements(ESIGN, device=False), False)])),
    "plain": (key("ec"), {}),
}
certs = {name: (certificate(name.title(), k, by, **options), k) for name, (k, options) in signers.items()}
stranger_key = key("ec")
certs["stranger"] = (certificate("Stranger", stranger_key, (other, other_key)), stranger_key)
tsa_key = key()
tsa = certificate("Test Time", tsa_key, by, extra=[(x509.ExtendedKeyUsage([EKU.TIME_STAMPING]), True)])
lotl_key, next_key, list_key = key(), key(), key()
lotl_cert = certificate("Test List of Lists", lotl_key, country="LU")
next_cert = certificate("Test List of Lists 2", next_key, country="LU")
list_cert = certificate("Test List", list_key)
for name, c in {"root": root, "ca": ca, "tsa": tsa, "lotl": lotl_cert, "next-lotl": next_cert, **{n: c for n, (c, _) in certs.items()}}.items():
    write(f"certs/{name}.pem", pem(c))



def revocation_list(name, *revoked):
    b = x509.CertificateRevocationListBuilder().issuer_name(ca.subject).last_update(START).next_update(END)
    for c in revoked:
        b = b.add_revoked_certificate(x509.RevokedCertificateBuilder().serial_number(c.serial_number).revocation_date(SIGNED).build())
    write(f"certs/{name}.crl", b.sign(ca_key, hashes.SHA256()).public_bytes(serialization.Encoding.DER))


revocation_list("none-revoked")
revocation_list("ana-revoked", certs["ana"][0])

# XML.

ALGORITHMS = {"rsa": "http://www.w3.org/2001/04/xmldsig-more#rsa-sha256", "ec": "http://www.w3.org/2001/04/xmldsig-more#ecdsa-sha256"}
C14N = "http://www.w3.org/TR/2001/REC-xml-c14n-20010315"
C14N11 = "http://www.w3.org/2006/12/xml-c14n11"
EXCLUSIVE = "http://www.w3.org/2001/10/xml-exc-c14n#"
SHA256 = "http://www.w3.org/2001/04/xmlenc#sha256"
ENVELOPED = '<ds:Transform Algorithm="http://www.w3.org/2000/09/xmldsig#enveloped-signature"/>'


def transform(uri):
    return f'<ds:Transform Algorithm="{uri}"/>'


def reference(uri, transforms, digest=SHA256, more=""):
    return f'<ds:Reference URI="{uri}"{more}><ds:Transforms>{transforms}</ds:Transforms><ds:DigestMethod Algorithm="{digest}"/><ds:DigestValue/></ds:Reference>'


def signature(who, references, method=EXCLUSIVE, objects="", xades=True, algorithm=None, named=None, id="sig"):
    cert, k = certs.get(who) or {"lotl": (lotl_cert, lotl_key), "next": (next_cert, next_key), "list": (list_cert, list_key)}[who]
    algorithm = algorithm or ALGORITHMS["ec" if isinstance(k, ec.EllipticCurvePrivateKey) else "rsa"]
    if xades:
        digest = base64.b64encode((named or cert).fingerprint(hashes.SHA256())).decode()
        objects += f'<ds:Object><xades:QualifyingProperties xmlns:xades="http://uri.etsi.org/01903/v1.3.2#" Target="#{id}"><xades:SignedProperties Id="{id}-props"><xades:SignedSignatureProperties><xades:SigningTime>2026-06-01T14:00:00+02:00</xades:SigningTime><xades:SigningCertificateV2><xades:Cert><xades:CertDigest><ds:DigestMethod Algorithm="{SHA256}"/><ds:DigestValue>{digest}</ds:DigestValue></xades:CertDigest></xades:Cert></xades:SigningCertificateV2></xades:SignedSignatureProperties></xades:SignedProperties></xades:QualifyingProperties></ds:Object>'
        references += reference(f"#{id}-props", transform(method), more=' Type="http://uri.etsi.org/01903#SignedProperties"')
    return f'<ds:Signature xmlns:ds="http://www.w3.org/2000/09/xmldsig#" Id="{id}"><ds:SignedInfo><ds:CanonicalizationMethod Algorithm="{method}"/><ds:SignatureMethod Algorithm="{algorithm}"/>{references}</ds:SignedInfo><ds:SignatureValue Id="{id}-value"/><ds:KeyInfo><ds:X509Data><ds:X509Certificate>{base64.b64encode(cert.public_bytes(serialization.Encoding.DER)).decode()}</ds:X509Certificate></ds:X509Data></ds:KeyInfo>{objects}</ds:Signature>', k


def sign(name, template, k, node=None):
    paths = [os.path.join(work, n) for n in ("in.xml", "key.pem", "out.xml")]
    write(paths[0], template)
    write(paths[1], k.private_bytes(serialization.Encoding.PEM, serialization.PrivateFormat.PKCS8, serialization.NoEncryption()))
    ids = [a for n in ("http://uri.etsi.org/01903/v1.3.2#:SignedProperties", "http://www.w3.org/2000/09/xmldsig#:Object", "http://www.w3.org/2000/09/xmldsig#:Signature", "urn:example:invoice:Lines") for a in ("--id-attr:Id", n)]
    subprocess.run(["xmlsec1", "--sign", "--lax-key-search", *ids, *(["--node-id", node] if node else []), "--privkey-pem", paths[1], "--output", paths[2], paths[0]], check=True)
    out = open(paths[2], "rb").read()
    if name:
        write(name, out)
    return out.decode()


INVOICE = '<?xml version="1.0" encoding="UTF-8"?>\n<!-- An invoice -->\n<inv:Invoice xmlns:inv="urn:example:invoice" xmlns="urn:example:default" xmlns:x="urn:example:unused" number="17">\n  <inv:Lines Id="lines"><Line amount="1&#9;000">Café &amp; tea</Line></inv:Lines>\n  <Total currency="EUR">1000</Total>\n  {}\n</inv:Invoice>\n'
PSS = "http://www.w3.org/2007/05/xmldsig-more#sha256-rsa-MGF1"


def enveloped(name, who, method, uri="", signature_only=False, **more):
    s, k = signature(who, reference(uri, ENVELOPED + transform(method)), method, **more)
    return sign(name, INVOICE.format(s), k)


enveloped("xml/enveloped.xml", "ana", EXCLUSIVE)
enveloped("xml/enveloped-c14n.xml", "ana", C14N)
enveloped("xml/enveloped-c14n11.xml", "seal", C14N11)
enveloped("xml/enveloped-pss.xml", "ana", EXCLUSIVE, algorithm=PSS)
enveloped("xml/plain-dsig.xml", "plain", EXCLUSIVE, xades=False)
enveloped("xml/stranger.xml", "stranger", EXCLUSIVE)
enveloped("xml/other-certificate-named.xml", "ana", EXCLUSIVE, named=ca)
enveloped("xml/sha1.xml", "ana", EXCLUSIVE, algorithm="http://www.w3.org/2000/09/xmldsig#rsa-sha1")
for method, n in ((EXCLUSIVE, "exclusive"), (C14N, "inclusive")):
    s, k = signature("ana", reference("#lines", transform(method)), method)
    sign(f"xml/part-{n}.xml", INVOICE.format(s), k)
XPATH = '<ds:Transform Algorithm="http://www.w3.org/TR/1999/REC-xpath-19991116"><ds:XPath>not(ancestor-or-self::ds:Signature)</ds:XPath></ds:Transform>'
FILTER2 = '<ds:Transform Algorithm="http://www.w3.org/2002/06/xmldsig-filter2"><f:XPath xmlns:f="http://www.w3.org/2002/06/xmldsig-filter2" Filter="subtract">/descendant::ds:Signature</f:XPath></ds:Transform>'
one, k1 = signature("ana", reference("", XPATH + transform(EXCLUSIVE)), id="one")
two, k2 = signature("seal", reference("", FILTER2 + transform(EXCLUSIVE)), id="two")
half = sign(None, INVOICE.format(one + two), k1, "one")
sign("xml/two-signers.xml", half, k2, "two")
payload = '<ds:Object Id="payload"><Payload xmlns="">Agreed.</Payload></ds:Object>'
s, k = signature("ana", reference("#payload", transform(EXCLUSIVE)), objects=payload)
sign("xml/enveloping.xml", s, k)
binary = f'<ds:Object Id="payload" Encoding="http://www.w3.org/2000/09/xmldsig#base64">{base64.b64encode(b"Agreed.").decode()}</ds:Object>'
s, k = signature("ana", reference("#payload", transform("http://www.w3.org/2000/09/xmldsig#base64")), objects=binary)
sign("xml/enveloping-base64.xml", s, k)

# Trusted lists (ETSI TS 119 612), of the shape the EU's have.

TSL = "http://uri.etsi.org/02231/v2#"
SVC = "http://uri.etsi.org/TrstSvc"


def b64(c):
    return base64.b64encode(c.public_bytes(serialization.Encoding.DER)).decode()


def scheme(territory, kind, number, more="", update="2056-01-01T00:00:00Z"):
    return f'<SchemeInformation><TSLVersionIdentifier>6</TSLVersionIdentifier><TSLSequenceNumber>{number}</TSLSequenceNumber><TSLType>{SVC}/TrustedList/TSLType/{kind}</TSLType><SchemeOperatorName><Name xml:lang="en">Test Operator</Name></SchemeOperatorName>{more}<SchemeTerritory>{territory}</SchemeTerritory><ListIssueDateTime>2026-05-01T00:00:00Z</ListIssueDateTime><NextUpdate><dateTime>{update}</dateTime></NextUpdate>'


def pointer(territory, kind, location, *signers):
    ids = "".join(f"<ServiceDigitalIdentity><DigitalId><X509Certificate>{b64(c)}</X509Certificate></DigitalId></ServiceDigitalIdentity>" for c in signers)
    return f'<OtherTSLPointer><ServiceDigitalIdentities>{ids}</ServiceDigitalIdentities><TSLLocation>{location}</TSLLocation><AdditionalInformation><OtherInformation><TSLType>{SVC}/TrustedList/TSLType/{kind}</TSLType></OtherInformation><OtherInformation><SchemeTerritory>{territory}</SchemeTerritory></OtherInformation><OtherInformation><a:MimeType xmlns:a="http://uri.etsi.org/02231/v2/additionaltypes#">application/vnd.etsi.tsl+xml</a:MimeType></OtherInformation></AdditionalInformation></OtherTSLPointer>'


def trusted_list(body):
    return f'<?xml version="1.0" encoding="UTF-8"?>\n<TrustServiceStatusList xmlns="{TSL}" TSLTag="http://uri.etsi.org/19612/TSLTag" Id="tsl">{body}{{}}</TrustServiceStatusList>'


def sign_list(name, who, body):
    s, k = signature(who, reference("", ENVELOPED + transform(EXCLUSIVE)), xades=True)
    sign(name, trusted_list(body).format(s), k)


def service(kind, c, status, since, extensions="", history=""):
    identity = f"<ServiceDigitalIdentity><DigitalId><X509Certificate>{b64(c)}</X509Certificate></DigitalId></ServiceDigitalIdentity>"
    return f'<TSPService><ServiceInformation><ServiceTypeIdentifier>{SVC}/Svctype/{kind}</ServiceTypeIdentifier><ServiceName><Name xml:lang="en">Test Service</Name></ServiceName>{identity}<ServiceStatus>{SVC}/TrustedList/Svcstatus/{status}</ServiceStatus><StatusStartingTime>{since}</StatusStartingTime>{extensions}</ServiceInformation>{history}</TSPService>'


FOR_SIGNATURES = "".join(f'<Extension Critical="true"><AdditionalServiceInformation><URI xml:lang="en">{SVC}/TrustedList/SvcInfoExt/{n}</URI></AdditionalServiceInformation></Extension>' for n in ("ForeSignatures", "ForeSeals"))
SERVICES = service("CA/QC", ca, "granted", "2025-01-01T00:00:00Z", f"<ServiceInformationExtensions>{FOR_SIGNATURES}</ServiceInformationExtensions>") + service("TSA/QTST", tsa, "granted", "2025-01-01T00:00:00Z")


def provider(services):
    return f'</SchemeInformation><TrustServiceProviderList><TrustServiceProvider><TSPInformation><TSPName><Name xml:lang="et">Testid</Name><Name xml:lang="en">Picacho  tests</Name></TSPName></TSPInformation><TSPServices>{services}</TSPServices></TrustServiceProvider></TrustServiceProviderList>'


LOTL = "https://ec.europa.eu/tools/lotl/eu-lotl.xml"
OJ = "https://eur-lex.europa.eu/eli/C/2026/1944/oj"
uris = f'<SchemeInformationURI><URI xml:lang="en">{OJ}</URI></SchemeInformationURI>'
pointers = f'<PointersToOtherTSL>{pointer("EU", "EUlistofthelists", LOTL, lotl_cert)}{pointer("EE", "EUgeneric", "https://lists.example.org/ee.xml", list_cert)}{pointer("UK", "EUgeneric", "https://lists.example.org/uk.xml", list_cert)}</PointersToOtherTSL>'
sign_list("lists/lotl.xml", "lotl", scheme("EU", "EUlistofthelists", 1, uris) + pointers + "</SchemeInformation>")
PIVOT = "https://ec.europa.eu/tools/lotl/eu-lotl-pivot-2.xml"
both = f'<PointersToOtherTSL>{pointer("EU", "EUlistofthelists", LOTL, lotl_cert, next_cert)}</PointersToOtherTSL>'
sign_list("lists/eu-lotl-pivot-2.xml", "lotl", scheme("EU", "EUlistofthelists", 2, uris) + both + "</SchemeInformation>")
pivoted = uris.replace("<URI ", f'<URI xml:lang="en">{PIVOT}</URI><URI ', 1)
sign_list("lists/lotl-pivoted.xml", "next", scheme("EU", "EUlistofthelists", 3, pivoted) + both + "</SchemeInformation>")
sign_list("lists/ee.xml", "list", scheme("EE", "EUgeneric", 1) + provider(SERVICES))
sign_list("lists/ee-expired.xml", "list", scheme("EE", "EUgeneric", 1, update="2026-05-02T00:00:00Z") + provider(SERVICES))
sign_list("lists/ee-wrong-signer.xml", "ana", scheme("EE", "EUgeneric", 1) + provider(SERVICES))
withdrawn = service("CA/QC", ca, "withdrawn", "2026-03-01T00:00:00Z")
sign_list("lists/ee-withdrawn.xml", "list", scheme("EE", "EUgeneric", 1) + provider(withdrawn))

# PDFs, signed by pyHanko.

from pyhanko.keys import load_cert_from_pemder  # noqa: E402
from pyhanko.pdf_utils.incremental_writer import IncrementalPdfFileWriter  # noqa: E402
from pyhanko.sign import fields, signers as ph, timestamps  # noqa: E402
from pyhanko_certvalidator.registry import SimpleCertificateStore  # noqa: E402
from asn1crypto import keys, x509 as asn1_x509  # noqa: E402


def asn1(c):
    return asn1_x509.Certificate.load(c.public_bytes(serialization.Encoding.DER))


def asn1_key(k):
    return keys.PrivateKeyInfo.load(k.private_bytes(serialization.Encoding.DER, serialization.PrivateFormat.PKCS8, serialization.NoEncryption()))


store = SimpleCertificateStore()
store.register(asn1(ca))


def plain_pdf():
    objects = [b"<</Type/Catalog/Pages 2 0 R>>", b"<</Type/Pages/Kids[3 0 R]/Count 1>>", b"<</Type/Page/Parent 2 0 R/MediaBox[0 0 200 100]/Contents 4 0 R/Resources<</Font<</F<</Type/Font/Subtype/Type1/BaseFont/Helvetica>>>>>>>>", b"<</Length 41>>stream\nBT /F 18 Tf 20 50 Td (I agree to 100) Tj ET\nendstream"]
    out, places = b"%PDF-1.7\n", []
    for i, o in enumerate(objects):
        places.append(len(out))
        out += f"{i + 1} 0 obj".encode() + o + b"endobj\n"
    xref = len(out)
    out += f"xref\n0 {len(objects) + 1}\n0000000000 65535 f \n".encode() + b"".join(f"{p:010} 00000 n \n".encode() for p in places)
    return out + f"trailer<</Size {len(objects) + 1}/Root 1 0 R>>\nstartxref\n{xref}\n%%EOF\n".encode()


stamper = timestamps.DummyTimeStamper(asn1(tsa), asn1_key(tsa_key), certs_to_embed=store, fixed_dt=SIGNED)


def sign_pdf(name, source, who, field="Sig", kind=fields.SigSeedSubFilter.PADES, stamp=None):
    c, k = certs[who]
    signer = ph.SimpleSigner(asn1(c), asn1_key(k), store)
    meta = ph.PdfSignatureMetadata(field_name=field, subfilter=kind, md_algorithm="sha256")
    out = io.BytesIO()
    ph.PdfSigner(meta, signer, timestamper=stamp).sign_pdf(IncrementalPdfFileWriter(io.BytesIO(source)), output=out)
    if name:
        write(name, out.getvalue())
    return out.getvalue()


base = plain_pdf()
write("pdf/unsigned.pdf", base)
first = sign_pdf("pdf/pades.pdf", base, "ana")
sign_pdf("pdf/pades-timestamp.pdf", base, "ana", stamp=stamper)
sign_pdf("pdf/pkcs7.pdf", base, "plain", kind=fields.SigSeedSubFilter.ADOBE_PKCS7_DETACHED)
sign_pdf("pdf/two-signers.pdf", first, "seal", field="Second")
out = io.BytesIO()
ph.PdfTimeStamper(stamper).timestamp_pdf(IncrementalPdfFileWriter(io.BytesIO(first)), "sha256", output=out)
write("pdf/document-timestamp.pdf", out.getvalue())
