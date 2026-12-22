use super::*;
use std::prelude::v1::test;

#[test]
fn values_are_read_without_regard_to_case() {
    for (value, wanted) in [
        ("voice-message", MessageContext::Voice),
        (" Fax-Message ", MessageContext::Fax),
        ("PAGER-MESSAGE", MessageContext::Pager),
        ("multimedia-message", MessageContext::Multimedia),
        ("text-message", MessageContext::Text),
        ("none", MessageContext::None),
        ("", MessageContext::None),
        ("video-message", MessageContext::None),
        ("voice-message; x=1", MessageContext::None),
    ] {
        assert_eq!(MessageContext::parse(value), wanted, "{value}");
        if let Some(written) = wanted.header_value() {
            assert_eq!(MessageContext::parse(written), wanted);
        }
    }
    // Ordinary mail has nothing to mark.
    assert_eq!(MessageContext::Text.mark(), None);
    assert_eq!(MessageContext::None.mark(), None);
    assert_eq!(MessageContext::Fax.mark(), Some(("print", "Fax")));
}

/// A recording made here, alone, makes a voice message; anything written
/// beside it, or another file, makes it mail with a recording.
#[test]
fn a_recording_alone_is_a_voice_message() {
    let recorded = Draft {
        attachments: vec!["/drafts/1/Voice note.opus".into()],
        voice_note: "Voice note.opus".into(),
        signature: "Bo\nExample Ltd".into(),
        body: "\n\n-- \nBo\nExample Ltd\n\nOn Mon, 23 Nov 2026, Ana wrote:\n> Call me?".into(),
        ..Draft::default()
    };
    assert_eq!(of_draft(&recorded), MessageContext::Voice);
    let written = Draft {
        body: format!("See the recording.{}", recorded.body),
        ..recorded.clone()
    };
    assert_eq!(of_draft(&written), MessageContext::None);
    let mut two = recorded.clone();
    two.attachments.push("/drafts/1/plan.pdf".into());
    assert_eq!(of_draft(&two), MessageContext::None);
    let attached = Draft {
        voice_note: String::new(),
        ..recorded.clone()
    };
    assert_eq!(of_draft(&attached), MessageContext::None);
    // Forwarded, a message stays what it was.
    let fax = Draft {
        forwarding: true,
        context: MessageContext::Fax,
        ..recorded
    };
    assert_eq!(of_draft(&fax), MessageContext::Fax);
}
