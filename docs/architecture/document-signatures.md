# Signatures on attached documents

Signatures on PDFs (PAdES, ETSI EN 319 142-1) and XML files (XAdES, ETSI EN 319 132-1, and plain XMLDSig) attached to mail, and whether they are qualified under eIDAS.
The code is `manage/esign.rs` and `manage/esign/`, the CMS part `manage/smime/document.rs`, and the view `display/esign.rs`.

## What is said, and on what

`esign::DocumentSignature` answers each question apart from the others.
Nothing is said of the signer, certificate or time of a signature that doesn't match.

| Field | What it is based on |
|---|---|
| `Integrity::Intact` | The digests match and the signature over them verifies with the key of the certificate it carries, which its signed properties name where they name one. |
| `Integrity::Altered` | A digest or the signature doesn't match. |
| `Integrity::Unchecked` | It wasn't checked: SHA-1 or MD5, an algorithm, transform or SubFilter not read here, a damaged or missing part, or files outside this one. |
| `Coverage` | The bytes (PDF) or elements (XML) the matching digests were taken of. |
| `Voucher::Device` | OpenSSL builds a chain to the authorities S/MIME trusts (`smime::trusted_builder`), at the time the certificate is judged at. |
| `Voucher::List` | A `CA/QC` service on its issuer's country's trusted list issued it, and the list says it is qualified. |
| `Fault` | The certificate's own dates, key usage, purposes (`document::signs_documents`: a website's certificate signs no documents) and key length. |
| `Revocation::Good` | An OCSP answer or a current CRL from the issuer of each certificate in the chain that was verified, up to the root or listed service it ends at, asked now or kept and still current. |
| `Stamp::proven` | An RFC 3161 timestamp of this signature matches, and its authority's certificate is on its country's list as a granted `TSA/QTST` service, or was issued under one or under an authority the device trusts and is known not to be revoked. |
| `Qualified::Signature`, `Seal` | The list says the certificate is qualified for it and its key is in a qualified device (ETSI TS 119 615 §4.4, §4.5), the certificate has no fault, and revocation is `Good` or `NotPublished` (RFC 9608). |
| `Qualified::Former` | The same by Directive 1999/93/EC, for what is shown to be from before eIDAS applied. |
| `Qualified::Unknown` | Any of those isn't known, with which. |

The certificate is judged at the time of a proven timestamp, else now.
A certificate that has ended is `Good` only where the CRL says it still names those that ended since then (expiredCertsOnCRL), or the OCSP answer goes back that far (archive cutoff): authorities may drop ended certificates from their lists (RFC 5280 §3.3).
Without a verified chain nobody is asked, as what an authority nobody vouches for says is worth nothing.
The time the signer's computer gave is shown as that, and nothing is judged by it.

## PDF

`esign/pdf.rs` reads the file as bytes: each `/ByteRange` key's dictionary is parsed from the object around it, whatever the cross-reference table says.
The range must start at 0 and leave out its own dictionary's `Contents` and nothing else, so a signature wrapped around other content isn't checked at all.
What follows the range was added later (`Coverage::AddedTo`); what it is isn't looked into, so a later signature or validation data (DSS) says so too.
`smime::document::check` checks the CMS: one signer, detached, content type `id-data`, SHA-2 or SHA-3, and the certificate its ESS attribute names.
Document timestamps (`ETSI.RFC3161`) count for the signatures before them.

## XML

`esign/xml.rs` refuses a DTD (so there are no entities, inside or out), bounds size, nodes, depth and namespace declarations before roxmltree parses, and keeps names as written.
`esign/c14n.rs` is Canonical XML 1.0 and 1.1 and Exclusive C14N, with and without comments, for whole subtrees.
An `xml:base` that 1.1 would join from outside the subtree is an error, which makes the signature unchecked.
`esign/xmldsig.rs` checks SignedInfo's signature before any digest, resolves only ids that are unique in the document, and runs the `enveloped-signature`, `base64` and canonicalization transforms.
Two XPath expressions signing software uses to leave signatures out are recognized as written; no other is evaluated.
Coverage comes from the nodes the digests were taken of: the root is `Whole`, an inner element `Part`, and an object in the signature that no digest covers makes it `Part`.
So do a processing instruction outside a signed root (a stylesheet), elements beside signed base64, and anything but the signature's own elements in KeyInfo or the unsigned properties.
Comments aren't content: a signature with no comments in its canonicalization doesn't cover them, and is still `Whole`.
XAdES properties count only where a digest covers them, and a second set beside the signed one makes the signature `Damaged`.
Work is bounded for each file (`MAX_WORK`: bytes gone over, bytes written, namespaces looked through), and before the parser runs for each element's attributes, as nothing here needs a signature that matches.

## Trusted lists

`esign/trusted_list.rs` reads ETSI TS 119 612 lists and follows TS 119 615.
The LOTL's signer must be one of the certificates of Official Journal C/2026/1944, pinned by SHA-256 (`JOURNAL`), or one reached from them through the pivot LOTLs it names.
A country's list must be signed by a certificate the LOTL gives for it.
What is parsed is the document whose signature was checked.
A new Journal notice is followed without a new version (PRO-4.1.4-16 and -17): while the LOTL still names the known one below it, the certificates of the pivot right after the new notice, or the LOTL's own where there is no pivot since, are taken as the notice's.
The LOTL that first named each new notice is kept (`eu-notice-1.xml`) and checked again from the pinned one whenever it is needed, so nothing depends on the cache being left alone.
Whoever doesn't use Check Online while both notices are listed, or clears the cache after the old one is taken off, needs a version with the new one: change `JOURNAL_URL` and `JOURNAL` together, and check them against the notice itself.

Certificates issued before 1 July 2016, and signatures from before it, go by Directive 1999/93/EC's rules (PRO-4.4.4-33, PRO-4.5.4-03).
One qualifier TS 119 615 doesn't mention there, `QCForLegalPerson`, makes it unknown.
The United Kingdom's list is the last one the EU published, which the LOTL still points to and names the signers of; a list without a NextUpdate is the last, and says nothing of what came after it was issued.
`esign/lists.rs` keeps the files in `trusted-lists/` in the cache as they came, checks their signatures whenever they are read from disk, never takes one with a lower sequence number, and stops using one at its NextUpdate.

## Network

Reading mail checks with what is on the device (`Backend::signed_documents`), and only attachments already downloaded, of mail that isn't encrypted (decrypting it again could ask for a security key).
**Check Online** (`Backend::check_signed_document`) asks OCSP responders and CRL distribution points, then downloads the LOTL and the lists of the signer's issuer's and the timestamping authority's countries, unless kept ones are under a day old.
A certificate's first three addresses of each kind are asked, no address twice, and none after a minute (`esign/online.rs`).
Requests go the account's way (`sync::proxy::scope`) through `smime::revocation::HttpFetcher`, which refuses local addresses.

## Not read

- Detached XAdES, ASiC containers and CAdES files (`.p7m`).
- Revocation data and certificates kept in a PDF's DSS or XAdES' unsigned properties (the LT and LTA levels): an ended certificate is `Unknown` even where they would show it was good.
- What a PDF's later revisions changed, and its DocMDP permissions.
- XPath and XSLT transforms, manifests, `Reference`s without a URI, and `#xpointer(…)`.
- The trusted lists of countries outside the EU and EEA.
