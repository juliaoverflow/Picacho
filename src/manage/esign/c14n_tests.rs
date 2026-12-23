use super::super::xml::{ATTACHMENT, parse};
use super::{Method, bytes, write};
use crate::manage::smime::budget::Budget;

const C14N: &str = "http://www.w3.org/TR/2001/REC-xml-c14n-20010315";
const C14N11: &str = "http://www.w3.org/2006/12/xml-c14n11";
const EXCLUSIVE: &str = "http://www.w3.org/2001/10/xml-exc-c14n#";

fn document(xml: &str, uri: &str) -> String {
    let doc = parse(xml, ATTACHMENT, &Budget::new()).unwrap();
    String::from_utf8(
        bytes(
            doc.root(),
            &Method::of(uri, None).unwrap(),
            usize::MAX,
            &Budget::new(),
        )
        .unwrap(),
    )
    .unwrap()
}

/// The element with this local name, on its own.
fn element(xml: &str, name: &str, uri: &str, list: Option<&str>) -> std::io::Result<String> {
    let doc = parse(xml, ATTACHMENT, &Budget::new()).unwrap();
    let node = doc
        .descendants()
        .find(|n| n.tag_name().name() == name)
        .unwrap();
    let out = bytes(
        node,
        &Method::of(uri, list).unwrap(),
        usize::MAX,
        &Budget::new(),
    )?;
    Ok(String::from_utf8(out).unwrap())
}

fn with_comments(uri: &str) -> String {
    format!("{}#WithComments", uri.trim_end_matches('#'))
}

/// Canonical XML 1.0's own examples (§3), without the DTDs Picacho refuses:
/// what they add (a default attribute) is written in, and what depends on
/// one (attributes of type ID and NMTOKENS) left out.
#[test]
fn the_specifications_examples() {
    let xml = "<?xml version=\"1.0\"?>\n\n<?xml-stylesheet   href=\"doc.xsl\"\n   type=\"text/xsl\"   ?>\n\n\n<doc>Hello, world!<!-- Comment 1 --></doc>\n\n<?pi-without-data     ?>\n\n<!-- Comment 2 -->\n\n<!-- Comment 3 -->\n";
    let uncommented = "<?xml-stylesheet href=\"doc.xsl\"\n   type=\"text/xsl\"   ?>\n<doc>Hello, world!</doc>\n<?pi-without-data?>";
    let commented = "<?xml-stylesheet href=\"doc.xsl\"\n   type=\"text/xsl\"   ?>\n<doc>Hello, world!<!-- Comment 1 --></doc>\n<?pi-without-data?>\n<!-- Comment 2 -->\n<!-- Comment 3 -->";

    let whitespace = "<doc>\n   <clean>   </clean>\n   <dirty>   A   B   </dirty>\n   <mixed>\n      A\n      <clean>   </clean>\n      B\n      <dirty>   A   B   </dirty>\n      C\n   </mixed>\n</doc>";

    let tags = r#"<doc>
   <e1   />
   <e2   ></e2>
   <e3   name = "elem3"   id="elem3"   />
   <e4   name="elem4"   id="elem4"   ></e4>
   <e5 a:attr="out" b:attr="sorted" attr2="all" attr="I'm"
      xmlns:b="http://www.ietf.org"
      xmlns:a="http://www.w3.org"
      xmlns="http://example.org"/>
   <e6 xmlns="" xmlns:a="http://www.w3.org">
      <e7 xmlns="http://www.ietf.org">
         <e8 xmlns="" xmlns:a="http://www.w3.org">
            <e9 xmlns="" xmlns:a="http://www.ietf.org" attr="default"/>
         </e8>
      </e7>
   </e6>
</doc>"#;
    let tags_out = r#"<doc>
   <e1></e1>
   <e2></e2>
   <e3 id="elem3" name="elem3"></e3>
   <e4 id="elem4" name="elem4"></e4>
   <e5 xmlns="http://example.org" xmlns:a="http://www.w3.org" xmlns:b="http://www.ietf.org" attr="I'm" attr2="all" b:attr="sorted" a:attr="out"></e5>
   <e6 xmlns:a="http://www.w3.org">
      <e7 xmlns="http://www.ietf.org">
         <e8 xmlns="">
            <e9 xmlns:a="http://www.ietf.org" attr="default"></e9>
         </e8>
      </e7>
   </e6>
</doc>"#;

    let characters = r#"<doc>
   <text>First line&#x0d;&#10;Second line</text>
   <value>&#x32;</value>
   <compute><![CDATA[value>"0" && value<"10" ?"valid":"error"]]></compute>
   <compute expr='value>"0" &amp;&amp; value&lt;"10" ?"valid":"error"'>valid</compute>
   <norm attr=' &apos;   &#x20;&#13;&#xa;&#9;   &apos; '/>
</doc>"#;
    let characters_out = r#"<doc>
   <text>First line&#xD;
Second line</text>
   <value>2</value>
   <compute>value&gt;"0" &amp;&amp; value&lt;"10" ?"valid":"error"</compute>
   <compute expr="value>&quot;0&quot; &amp;&amp; value&lt;&quot;10&quot; ?&quot;valid&quot;:&quot;error&quot;">valid</compute>
   <norm attr=" '    &#xD;&#xA;&#x9;   ' "></norm>
</doc>"#;
    for uri in [C14N, C14N11] {
        assert_eq!(document(xml, uri), uncommented);
        assert_eq!(document(xml, &with_comments(uri)), commented);
        assert_eq!(document(whitespace, uri), whitespace);
        assert_eq!(document(tags, uri), tags_out);
        assert_eq!(document(characters, uri), characters_out);
    }
    // §3.6: written in UTF-8 whatever it was read from.
    let latin = b"<?xml version=\"1.0\" encoding=\"ISO-8859-1\"?>\n<doc>\xa9</doc>";
    let text = super::super::xml::text_of(latin, ATTACHMENT).unwrap();
    assert_eq!(document(&text, C14N), "<doc>\u{a9}</doc>");
}

/// Exclusive XML Canonicalization's examples (§2.1, §2.2), which also show
/// what Canonical XML does with the same.
#[test]
fn an_element_taken_from_two_documents() {
    let pdu = "<n0:pdu xmlns:n0=\"http://a.example\"><n1:elem1 xmlns:n1=\"http://b.example\">content</n1:elem1></n0:pdu>";
    assert_eq!(
        element(pdu, "elem1", C14N, None).unwrap(),
        "<n1:elem1 xmlns:n0=\"http://a.example\" xmlns:n1=\"http://b.example\">content</n1:elem1>"
    );
    assert_eq!(
        element(pdu, "elem1", EXCLUSIVE, None).unwrap(),
        "<n1:elem1 xmlns:n1=\"http://b.example\">content</n1:elem1>"
    );

    let first = "<n0:local xmlns:n0=\"foo:bar\" xmlns:n3=\"ftp://example.org\"><n1:elem2 xmlns:n1=\"http://example.net\" xml:lang=\"en\"><n3:stuff xmlns:n3=\"ftp://example.org\"/></n1:elem2></n0:local>";
    let second = "<n2:pdu xmlns:n1=\"http://example.com\" xmlns:n2=\"http://foo.example\" xml:lang=\"fr\" xml:space=\"retain\"><n1:elem2 xmlns:n1=\"http://example.net\" xml:lang=\"en\"><n3:stuff xmlns:n3=\"ftp://example.org\"/></n1:elem2></n2:pdu>";
    for uri in [C14N, C14N11] {
        assert_eq!(
            element(first, "elem2", uri, None).unwrap(),
            "<n1:elem2 xmlns:n0=\"foo:bar\" xmlns:n1=\"http://example.net\" xmlns:n3=\"ftp://example.org\" xml:lang=\"en\"><n3:stuff></n3:stuff></n1:elem2>"
        );
        assert_eq!(
            element(second, "elem2", uri, None).unwrap(),
            "<n1:elem2 xmlns:n1=\"http://example.net\" xmlns:n2=\"http://foo.example\" xml:lang=\"en\" xml:space=\"retain\"><n3:stuff xmlns:n3=\"ftp://example.org\"></n3:stuff></n1:elem2>"
        );
    }
    for xml in [first, second] {
        assert_eq!(
            element(xml, "elem2", EXCLUSIVE, None).unwrap(),
            "<n1:elem2 xmlns:n1=\"http://example.net\" xml:lang=\"en\"><n3:stuff xmlns:n3=\"ftp://example.org\"></n3:stuff></n1:elem2>"
        );
    }
    // A listed prefix is declared as Canonical XML would.
    assert_eq!(
        element(first, "elem2", EXCLUSIVE, Some("n0 n3 gone #default")).unwrap(),
        "<n1:elem2 xmlns:n0=\"foo:bar\" xmlns:n1=\"http://example.net\" xmlns:n3=\"ftp://example.org\" xml:lang=\"en\"><n3:stuff></n3:stuff></n1:elem2>"
    );
}

/// The same document as libxml2 writes it (`tests/fixtures/esign/c14n`).
#[test]
fn libxml2_writes_the_same() {
    macro_rules! fixture {
        ($name:literal) => {
            include_str!(concat!("../../../tests/fixtures/esign/c14n/", $name))
        };
    }
    let xml = fixture!("mixed.xml");
    for uri in [C14N, C14N11] {
        assert_eq!(document(xml, uri), fixture!("mixed.inclusive"));
        assert_eq!(
            document(xml, &with_comments(uri)),
            fixture!("mixed.inclusive-comments")
        );
    }
    assert_eq!(document(xml, EXCLUSIVE), fixture!("mixed.exclusive"));
    assert_eq!(
        document(xml, &with_comments(EXCLUSIVE)),
        fixture!("mixed.exclusive-comments")
    );
    let doc = parse(xml, ATTACHMENT, &Budget::new()).unwrap();
    let method = Method::of(EXCLUSIVE, Some("a unused c")).unwrap();
    assert_eq!(
        String::from_utf8(bytes(doc.root(), &method, usize::MAX, &Budget::new()).unwrap()).unwrap(),
        fixture!("mixed.exclusive-list")
    );
}

/// Canonical XML 1.1 §2.4: `xml:id` isn't inherited, and `xml:base` would
/// have to be joined.
#[test]
fn the_versions_differ_in_what_an_element_inherits() {
    let xml = "<a xml:id=\"i\" xml:lang=\"en\"><b/></a>";
    assert_eq!(
        element(xml, "b", C14N, None).unwrap(),
        "<b xml:id=\"i\" xml:lang=\"en\"></b>"
    );
    assert_eq!(
        element(xml, "b", C14N11, None).unwrap(),
        "<b xml:lang=\"en\"></b>"
    );
    assert_eq!(element(xml, "b", EXCLUSIVE, None).unwrap(), "<b></b>");
    let based = "<a xml:base=\"http://example.org/\"><b/></a>";
    assert!(element(based, "b", C14N11, None).is_err());
    assert_eq!(
        element(based, "b", C14N, None).unwrap(),
        "<b xml:base=\"http://example.org/\"></b>"
    );
}

#[test]
fn what_cant_be_written_right_isnt() {
    // A relative namespace name (Canonical XML §1.3).
    assert!(element("<a xmlns=\"relative\"/>", "a", C14N, None).is_err());
    // Skipped elements leave what is around them.
    let doc = parse("<a> <b><c/></b> <d/></a>", ATTACHMENT, &Budget::new()).unwrap();
    let mut out = Vec::new();
    let method = Method::of(EXCLUSIVE, None).unwrap();
    write(
        doc.root(),
        &method,
        &|n| n.has_tag_name("b"),
        &mut out,
        &Budget::new(),
    )
    .unwrap();
    assert_eq!(out, b"<a>  <d></d></a>");
    assert!(Method::of("http://www.w3.org/TR/1999/REC-xslt-19991116", None).is_none());
}

/// Many elements each repeating a long namespace: refused past a limit
/// rather than written out.
#[test]
fn a_small_document_cant_become_a_huge_one() {
    let uri = format!("urn:{}", "x".repeat(1_000));
    let xml = format!("<r xmlns:a=\"{uri}\">{}</r>", "<a:b/>".repeat(100_000));
    assert!(xml.len() < 1 << 20);
    let doc = parse(&xml, ATTACHMENT, &Budget::new()).unwrap();
    let method = Method::of(EXCLUSIVE, None).unwrap();
    assert!(
        write(
            doc.root(),
            &method,
            &|_| false,
            &mut std::io::sink(),
            &Budget::of(1_000_000, 16 << 20)
        )
        .is_err()
    );
}

/// What stays in memory is held to its size, and paid for, as it is
/// written.
#[test]
fn what_is_kept_is_bounded_and_paid_for() {
    let uri = format!("urn:{}", "x".repeat(1_000));
    let xml = format!("<r xmlns:a=\"{uri}\">{}</r>", "<a:b/>".repeat(5_000));
    let doc = parse(&xml, ATTACHMENT, &Budget::new()).unwrap();
    let method = Method::of(EXCLUSIVE, None).unwrap();
    let budget = Budget::new();
    let room = budget.room();
    let whole = bytes(doc.root(), &method, usize::MAX, &budget).unwrap();
    assert!(whole.len() > 5_000_000);
    assert_eq!(room - budget.room(), 2 * whole.len());
    assert!(bytes(doc.root(), &method, whole.len(), &budget).is_ok());
    assert!(bytes(doc.root(), &method, whole.len() - 1, &budget).is_err());
    // Until there is no room.
    while bytes(doc.root(), &method, usize::MAX, &budget).is_ok() {}
    assert!(budget.spent() && budget.room() < 2 * whole.len());
}
