# Signatures on attached documents

Signatures on files attached to mail, and whether they are qualified under eIDAS: PDFs (PAdES, ETSI EN 319 142-1), XML files (XAdES, ETSI EN 319 132-1, and plain XMLDSig), CMS files (CAdES, ETSI EN 319 122-1) and containers (ASiC, ETSI EN 319 162-1).
The code is `manage/esign.rs` and `manage/esign/`, the CMS part `manage/smime/document.rs`, `cades.rs` and `evidence.rs`, and the view `display/esign.rs`.

## What is said, and on what

`esign::DocumentSignature` answers each question apart from the others.
Nothing is said of the signer, certificate or time of a signature that doesn't match.

| Field | What it is based on |
|---|---|
| `Integrity::Intact` | The digests match and the signature over them verifies with the key of the certificate it carries, which its signed properties name where they name one. |
| `Integrity::Altered` | A digest or the signature doesn't match. |
| `Integrity::Unchecked` | It wasn't checked: SHA-1 or MD5, an algorithm, transform or SubFilter not read here, a damaged or missing part, or files outside this one. |
| `Coverage` | The bytes (PDF), elements (XML) or files (containers, detached signatures) the matching digests were taken of. |
| `of`, `leaves` | The files a signature in a container, or beside the file it is of, covers and doesn't. |
| `Voucher::Device` | OpenSSL builds a chain to the authorities S/MIME trusts (`smime::trusted_builder`), at the time the certificate is judged at. |
| `Voucher::List` | A `CA/QC` service on its issuer's country's trusted list issued it, and the list says it is qualified. |
| `Fault` | The certificate's own dates, key usage, purposes (`document::signs_documents`: a website's certificate signs no documents) and key length. |
| `Revocation::Good` | An OCSP answer or a current CRL from the issuer of each certificate in the chain that was verified, up to the root or listed service it ends at, asked now or kept and still current. |
| `Revocation::GoodThen` | The same, from what the file carries or from after the fact, for the time the signature is shown to be from. |
| `Revocation::RevokedLater` | Revoked, but after the signature is shown to have been there. |
| `Stamp::proven` | An RFC 3161 timestamp of this signature matches, and its authority is on its country's list as a granted `TSA/QTST` service, or was issued under one or under an authority the device trusts, its certificate valid and not revoked at a time the timestamp itself is shown to be from. |
| `Qualified::Signature`, `Seal` | The list says the certificate is qualified for it and its key is in a qualified device (ETSI TS 119 615 §4.4, §4.5), the certificate has no fault, and it wasn't revoked when it signed (`Revocation::settled`; `NotPublished` counts, RFC 9608). |
| `Qualified::Former` | The same by Directive 1999/93/EC, for what is shown to be from before eIDAS applied. |
| `Qualified::Unknown` | Any of those isn't known, with which. |

The certificate is judged at the time of a proven timestamp, else now.
A certificate that has ended is `Good` only where the CRL says it still names those that ended since then (expiredCertsOnCRL), or the OCSP answer goes back that far (archive cutoff): authorities may drop ended certificates from their lists (RFC 5280 §3.3).
Without a verified chain nobody is asked, as what an authority nobody vouches for says is worth nothing.
The time the signer's computer gave is shown as that, and nothing is judged by it.

## Long-term validation

`esign/proof.rs` is ETSI EN 319 102-1 §5.5 and §5.6: whether a certificate was good when it was used, though it has ended or been revoked since.
`smime::evidence::Evidence` is what a signature carries: timestamps, certificates, CRLs and OCSP answers, each with a bit for every timestamp that is over it (`Stamps`).

- Timestamps are judged the ones over others first (§5.6.3.4 step 5).
  One that is proven gives everything it is over a proof of existence at its time; what no proven timestamp is over is only shown to be from now.
- A list or answer counts only once its signature by the certificate's issuer, or a responder it delegated to, is checked, for a time while that signer's certificate was valid, and where it is shown to be from before that certificate ended (§5.6.2.4 step 1).
  One signed with SHA-1 or MD5 doesn't count.
- One that came with the file clears a certificate only where it was issued at or after the time a proven timestamp shows for what the certificate signed (`Heard::carried`).
  This is stricter than the standard, which takes one that was still fresh then: whoever signs chooses what the file carries, and can leave out that the certificate was revoked since.
  Without a proven timestamp the file clears nothing, and only issuers asked now make `Revocation::Good`.
  What says a certificate was revoked counts wherever it is from.
- The same goes for a timestamp's own certificate, from the time a timestamp over that one shows.
- `Proof::slid` is the validation time sliding process (§5.6.2.2), over the verified chain from the top: control time goes back to when a certificate was revoked, or to when the newest list was issued where that is no longer fresh.

Freshness is a CRL's nextUpdate, and an OCSP answer's or seven days.
The evidence comes from:

- PDFs: the DSS, its VRI dictionaries, and Adobe's revocationInfoArchival attribute.
  A document timestamp is over an object where the object ends inside its ByteRange; the DSS is read as each document timestamp found it, too.
- XAdES (`esign/xades.rs`): CertificateValues, RevocationValues, TimeStampValidationData and AnyValidationData; SignatureTimeStamp and ArchiveTimeStamp (the 1.4.1 namespace's), with or without Include.
- CAdES (`smime/cades.rs`): the SignedData's certificates and crls, certificate-values and revocation-values, and archive-time-stamp-v3 with either ats-hash-index.
- ASiC: an ASiCArchiveManifest's timestamp is over every file whose digest in it matches.

The archive timestamps of XAdES 1.3.2 and CAdES' older ones are said to be timestamps that couldn't be checked.
An OCSP responder's own certificate isn't asked about (RFC 6960 §4.2.2.2.1 leaves that to policy), and algorithms are judged by today's standards alone, so one that was still fine then doesn't count.

## PDF

`esign/pdf.rs` reads the file as bytes: each `/ByteRange` key's dictionary is parsed from the object around it, whatever the cross-reference table says.
The range must start at 0 and leave out its own dictionary's `Contents` and nothing else, so a signature wrapped around other content isn't checked at all.
What follows the range was added later (`Coverage::AddedTo`).
`smime::document::check` checks the CMS: one signer, detached, content type `id-data`, SHA-2 or SHA-3, and the certificate its ESS attribute names.
Document timestamps (`ETSI.RFC3161`) count for the signatures before them.

`esign/pdf_changes.rs` says what was added (`Later`), comparing the file as signed with the file as it is, as `esign/pdf_file.rs` reads both, strictly by their cross-reference sections.
Two things leave the document as it was (`Later::harmless`), and every object new or different must be part of one:

- another signature or document timestamp that was looked at and matches, in a new field at the end of the form without a size, a look or anything else but its name, and that field at the end of a page's annotations;
- a DSS, the streams it leads to, and the versions in `Extensions`.

None of those objects may be one the document as signed refers to, whether it was there or not, its DSS aside (`Changes::used`): put there later, it would show where that refers to it.
Every byte after the signature must belong to an object or section listed there, and an object stream may hold nothing unlisted.
Anything else is `Later::changed`, and so is whatever can't be read this way: a visible signature field, new metadata, dates or form resources (many signing programs write some with a second signature), an encrypted file's object streams, a section old readers would read differently (a new XRefStm).
`filled` and `comments` say what kind of change some of it is, never that it is no more than that.
`Later::forbidden` is DocMDP's P, FieldMDP's fields and the signature field's own Lock, of this signature.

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
What it takes is bounded (Limits), and before the parser runs for each element's attributes, as nothing here needs a signature that matches.

`Reference`s to other files are followed only where there are some: in a container, or among the message's attachments (`xmldsig::Files`).
A signed manifest's references must all match too.

## Containers and CMS files

`esign/read.rs` takes each attachment by its kind.
`esign/asic.rs` opens a container of at most 1,000 files, 100 MB each and 160 MB together, and none whose central directory and local headers disagree, or name a file twice.
A name with `..`, a backslash, a colon or a leading slash, two that show or are kept as the same, and a folder with content are refused.
Files are found by the name the zip has.
Only META-INF's files with the names the standard gives them are metadata (`Meta::of`); any other that isn't covered is in `leaves`.
ASiC-S and ASiC-E are read with XAdES and with CAdES; a container with nothing but a timestamp or an evidence record has no signer, and shows nothing.

A CMS file with its content inside (`.p7m`) is unwrapped up to four times, DER or base64, and `Backend::signed_content` writes the content out to be opened as an attachment is.
A detached `.p7s` is of the one attachment it is named after, and a XAdES file of the one its reference names.
No other is tried, and where two show the same name neither is taken: the signature would then be of another file than the reader thinks.
The file is named under the headline, closed or open.
`smime.p7s` and `smime.p7m` are S/MIME's own and left to it.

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

Reading mail checks with what is on the device (`Backend::signed_documents`), and only attachments already downloaded.
Encrypted mail's are taken when the message is decrypted to be read (`note_signed_files`), and kept in memory until they are looked at: decrypting it again could ask for a security key.
At most 64 MB wait, and what was found is kept for the 32 messages opened last.
**Check Online** (`Backend::check_signed_document`) asks OCSP responders and CRL distribution points, then downloads the LOTL and the lists of the signer's issuer's and the timestamping authority's countries, unless kept ones are under a day old.
A certificate's first three addresses of each kind are asked, no address twice, and none after a minute (`esign/online.rs`).
Requests go the account's way (`sync::proxy::scope`) through `smime::revocation::HttpFetcher`, which refuses local addresses.

## Limits

Reading a file spends from one `Budget` (`smime/budget.rs`), handed to everything that reads it: steps (objects, elements, entries), bytes gone over, bytes kept or inflated, and six seconds.
It is spent inside loops, as a small file can name one thing any number of times; once any of it runs out, all of it has, and the file "would take too long to check" (`Unchecked::TooMuch`), whatever was made out before.
Judging the certificates has another one, and a message's files have fifteen seconds together.
Nothing recurses without a limit on how deep, and a PDF without a signature isn't read further than looking for one.

`hostile_tests.rs` reads files made to break this in a process of their own, with little memory.
`mutation_tests.rs` changes the fixtures at random and holds what is said against simple checks of its own; run it longer after changing a reader:

```sh
PICACHO_MUTATION_SECONDS=1200 cargo test -q --locked whatever_is_done_for_long -- --ignored --nocapture
```

## Not read

- Evidence records (RFC 4998, RFC 6283), XAdES' distributed properties outside the signature, and signed files' own signatures inside a container.
- Containers with another name than ASiC's (`.zip`, signed OpenDocument files).
- What stands behind a certificate issued by several authorities: the one chain OpenSSL verified is asked about.
- XPath and XSLT transforms, manifests nobody signed, and `#xpointer(…)`.
- The trusted lists of countries outside the EU and EEA, the last one of the United Kingdom aside.
- Files in mail kept in Local Folders, which has a viewer of its own.
