//! Attachments the server converts as mail arrives (`convert`, RFC 6558,
//! with RFC 5259's parameters), as an action and as a test of whether it
//! worked: checked in a script written by hand, and left as it is otherwise.
use super::sieve_args::{check_value, is_dynamic};
use super::sieve_parse::Arg;
use anyhow::{Result, ensure};

/// §2 and §2.2: `convert <quoted-from-media-type: string>
/// <quoted-to-media-type: string> <transcoding-params: string-list>`, the
/// same as an action and as a test, in a `foreverypart` or outside one.
pub(super) fn check(args: &[Arg]) -> Result<()> {
    let [from, to, Arg::Strings(params)] = args else {
        anyhow::bail!(t!("sync-sieve-parse-convert-takes"));
    };
    ensure!(
        matches!((from, to), (Arg::Strings(_), Arg::Strings(_))),
        t!("sync-sieve-parse-convert-takes")
    );
    for media_type in [from, to] {
        check_value("convert", Some(media_type), "\"image/jpeg\"", is_media_type)?;
    }
    for param in params.iter().filter(|p| !is_dynamic(p)) {
        ensure!(
            is_param(param),
            t!(
                "sync-sieve-parse-write-it-like",
                argument = "convert",
                example = "[\"pix-x=320\", \"pix-y=240\"]"
            )
        );
    }
    Ok(())
}

/// `type/subtype` (RFC 5259's `concrete-mime-type`): no `*`, which RFC 6558
/// has no meaning for.
fn is_media_type(text: &str) -> bool {
    // RFC 6838 §4.2's names.
    let is_name = |name: &str| {
        name.starts_with(|c: char| c.is_ascii_alphanumeric())
            && name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"!#$&-^_.+".contains(&b))
    };
    text.split_once('/')
        .is_some_and(|(kind, subtype)| is_name(kind) && is_name(subtype))
}

/// `name=value`, the value perhaps empty.
fn is_param(text: &str) -> bool {
    text.split_once('=').is_some_and(|(name, _)| {
        !name.is_empty() && !name.contains(|c: char| c.is_whitespace() || c.is_control())
    })
}

#[cfg(test)]
mod tests {
    use crate::sync::sieve_parse::{check, read};

    /// §3's examples. Example 4 requires `redirect`, which every server has
    /// without listing it.
    const EXAMPLES: [&str; 4] = [
        r#"require ["convert"];
convert "image/tiff" "image/jpeg" ["pix-x=320","pix-y=240"];"#,
        r#"require ["mime", "fileinto", "convert"];
if header :mime :anychild :contenttype
          "Content-Type" "image/tiff"
{
 if (convert "image/tiff" "image/jpeg" ["pix-x=320","pix-y=240"])
 {
  fileinto "INBOX.pics";
 }
}"#,
        r#"require ["mime", "foreverypart", "fileinto", "convert"];
foreverypart
{
  if header :mime :param "filename" :contains
            "Content-Disposition" "inline"
  {
    if size :over "500K"
    {
     convert "image/tiff" "image/jpeg" ["pix-x=640","pix-y=480"];
    } else {
     convert "image/tiff" "image/jpeg" ["pix-x=320","pix-y=240"];
    }
  }
}"#,
        r#"require ["mime", "foreverypart",
         "fileinto", "redirect", "convert"];
if header :mime :anychild :contenttype
          "Content-Type" "image/tiff"
{
  convert "image/tiff" "image/jpeg" ["pix-x=640","pix-y=480"];
  fileinto "INBOX.pics";
}
foreverypart
{
  if header :mime :param "filename" :contains
            "Content-Disposition" "inline"
  {
    convert "image/jpeg" "image/jpeg" ["pix-x=320","pix-y=240"];
  }
}
if exists "Mobile-Link"
{
  redirect "joe@mobile.example.com";
}
if header :mime :anychild :contenttype
          "Content-Type" "image/tiff"
{
  fileinto "Tiff";
}"#,
    ];

    #[test]
    fn the_rfcs_examples_pass_and_arent_rules() {
        for (example, parts) in EXAMPLES.iter().zip([1, 1, 1, 4]) {
            check(example, &[]).unwrap_or_else(|e| panic!("{example}: {e:#}"));
            let read = read(example).unwrap();
            assert!(read.filters.rules.is_empty(), "{example}");
            assert_eq!(read.left_out, parts, "{example}");
        }
        let server = ["mime", "fileinto"].map(String::from);
        let e = format!("{:#}", check(EXAMPLES[1], &server).unwrap_err());
        assert!(e.contains("“convert”"), "{e}");
    }

    /// Beside another action or a test, a conversion keeps the whole from
    /// being a rule.
    #[test]
    fn conversions_arent_dropped_from_rules() {
        let convert = "convert \"image/heic\" \"image/jpeg\" [\"pix-x=640\"]";
        for script in [
            format!("if header :is \"subject\" \"x\" {{ {convert}; discard; }}"),
            format!("if {convert} {{ discard; }}"),
            format!("if not {convert} {{ discard; }}"),
            format!("if allof (header :is \"subject\" \"x\", {convert}) {{ discard; }}"),
        ] {
            check(&format!("require \"convert\"; {script}"), &[]).unwrap();
            let read = read(&script).unwrap();
            assert!(read.filters.rules.is_empty(), "{script}");
            assert_eq!(read.left_out, 1, "{script}");
        }
    }

    #[test]
    fn convert_mistakes_are_named() {
        let error = |script: &str| {
            format!(
                "{:#}",
                check(
                    &format!("require [\"convert\", \"variables\"];\n{script}"),
                    &[]
                )
                .unwrap_err()
            )
        };
        for args in [
            "",
            "\"image/tiff\"",
            "\"image/tiff\" \"image/jpeg\"",
            "\"image/tiff\" \"image/jpeg\" 320",
            "\"image/tiff\" \"image/jpeg\" [\"pix-x=320\"] \"x\"",
            ":copy \"image/tiff\" \"image/jpeg\" [\"pix-x=320\"]",
        ] {
            let e = error(&format!("convert {args};"));
            assert!(
                e.starts_with("Line 2: ") && e.contains("“convert” takes"),
                "{args}: {e}"
            );
        }
        for args in [
            "\"tiff\" \"image/jpeg\" \"pix-x=320\"",
            "\"image/tiff\" \"image/*\" \"pix-x=320\"",
            "[\"image/tiff\", \"image/png\"] \"image/jpeg\" \"pix-x=320\"",
        ] {
            let e = error(&format!("if convert {args} {{ keep; }}"));
            assert!(e.contains("image/jpeg"), "{args}: {e}");
        }
        let e = error("convert \"image/tiff\" \"image/jpeg\" [\"pix-x=320\", \"pix-y\"];");
        assert!(e.contains("pix-x=320"), "{e}");
        check(
            "require [\"convert\", \"variables\"]; convert \"image/${from}\" \"${to}\" [\"${size}\"];",
            &[],
        )
        .unwrap();
        let e = format!(
            "{:#}",
            check("convert \"a/b\" \"c/d\" \"e=f\";", &[]).unwrap_err()
        );
        assert!(e.contains("“convert” needs"), "{e}");
    }
}
