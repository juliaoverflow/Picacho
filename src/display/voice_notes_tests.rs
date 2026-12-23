//! Marking up pictures in the composer (`composer/markup.rs`), voice notes
//! recorded there (`composer/voice.rs`) and played in the reader
//! (`voice_notes.rs`).
use super::attachment_preview_tests::seeded_with;
use super::tests::{act, frame, two_accounts};
use super::voice_notes::VoiceAction;
use super::*;
use std::prelude::v1::test;

fn white_png(w: u32, h: u32) -> Vec<u8> {
    let mut out = Vec::new();
    image::RgbImage::from_pixel(w, h, image::Rgb([255, 255, 255]))
        .write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png)
        .unwrap();
    out
}

/// Where a picture `w` by `h` is drawn in the mark-up view's stage.
fn picture_in(stage: Bounds<Pixels>, w: f32, h: f32) -> Bounds<Pixels> {
    let scale = (f32::from(stage.size.width) / w).min(f32::from(stage.size.height) / h);
    let (dw, dh) = (w * scale, h * scale);
    Bounds::new(
        point(
            stage.origin.x + px((f32::from(stage.size.width) - dw) / 2.),
            stage.origin.y + px((f32::from(stage.size.height) - dh) / 2.),
        ),
        size(px(dw), px(dh)),
    )
}

fn drag(cx: &mut VisualTestContext, from: Point<Pixels>, to: Point<Pixels>) {
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    frame(cx);
}

/// A picture of yours is marked up into a copy of the draft's own: what's
/// redacted is black in the file sent, a mark undone isn't drawn, and the
/// original isn't touched.
#[gpui::test]
fn marking_up_a_picture_redacts_the_drafts_copy(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    view.update_in(cx, |this, w, cx| this.new_compose(0, w, cx));
    let composer = view.read_with(cx, |this, _| this.composers[0].clone());
    let dir = crate::sys::temp_dir().join(format!("picacho-markup-{}", uuid::Uuid::new_v4()));
    crate::sys::fs::create_dir_all(&dir).unwrap();
    let mine = dir.join("account.png");
    crate::sys::fs::write(&mine, white_png(100, 50)).unwrap();
    composer.update_in(cx, |c, w, cx| {
        c.set_formatted(false, w, cx);
        c.add_files(vec![mine.clone()], cx);
    });
    frame(cx);
    let pencil = cx
        .debug_bounds("compose-markup-0")
        .expect("a picture offers Mark Up");
    cx.simulate_click(pencil.center(), Modifiers::none());
    cx.run_until_parked();
    frame(cx);
    let stage = cx.debug_bounds("markup-stage").expect("the mark-up view");
    let picture = picture_in(stage, 100., 50.);
    let at = |x: f32, y: f32| {
        point(
            picture.origin.x + picture.size.width * x,
            picture.origin.y + picture.size.height * y,
        )
    };
    // Highlighted, then taken back.
    let highlight = cx.debug_bounds("markup-highlight").unwrap();
    cx.simulate_click(highlight.center(), Modifiers::none());
    drag(cx, at(0.6, 0.1), at(0.9, 0.9));
    let undo = cx.debug_bounds("compose-markup-undo").unwrap();
    cx.simulate_click(undo.center(), Modifiers::none());
    frame(cx);
    // Redact, the tool it opens with.
    let redact = cx.debug_bounds("markup-redact").unwrap();
    cx.simulate_click(redact.center(), Modifiers::none());
    drag(cx, at(0.1, 0.1), at(0.5, 0.9));
    let done = cx.debug_bounds("markup-done").unwrap();
    cx.simulate_click(done.center(), Modifiers::none());
    cx.run_until_parked();
    frame(cx);
    assert!(cx.debug_bounds("markup").is_none(), "closed once written");
    let sent = composer.read_with(cx, |c, _| c.draft.attachments.clone());
    assert_eq!(sent.len(), 1);
    assert_ne!(sent[0], mine, "a copy of the draft's own");
    assert_eq!(sent[0].file_name(), mine.file_name());
    assert_eq!(crate::sys::fs::read(&mine).unwrap(), white_png(100, 50));
    let bytes = crate::manage::sealed_files::read(&sent[0]).unwrap();
    let out = image::load_from_memory(&bytes).unwrap().to_rgb8();
    assert_eq!(out.get_pixel(30, 25).0, [0, 0, 0]);
    assert_eq!(
        out.get_pixel(80, 25).0,
        [255, 255, 255],
        "the highlight undone"
    );
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

/// A picture in a formatted message is marked up from the toolbar while
/// selected; a GIF comes back as a PNG, and the text shows it by its new
/// name.
#[gpui::test]
fn a_picture_in_the_text_is_marked_up_and_renamed(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    view.update_in(cx, |this, w, cx| this.new_compose(0, w, cx));
    let composer = view.read_with(cx, |this, _| this.composers[0].clone());
    let dir = crate::sys::temp_dir().join(format!("picacho-markup-{}", uuid::Uuid::new_v4()));
    crate::sys::fs::create_dir_all(&dir).unwrap();
    let gif = dir.join("chart.gif");
    let mut bytes = Vec::new();
    image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(
        40,
        40,
        image::Rgb([255, 255, 255]),
    ))
    .write_to(
        &mut std::io::Cursor::new(&mut bytes),
        image::ImageFormat::Gif,
    )
    .unwrap();
    crate::sys::fs::write(&gif, &bytes).unwrap();
    composer.update_in(cx, |c, w, cx| {
        c.set_formatted(true, w, cx);
        c.add_files(vec![gif.clone()], cx);
        c.place_pictures(std::slice::from_ref(&gif), w, cx);
    });
    cx.run_until_parked();
    frame(cx);
    assert!(cx.debug_bounds("compose-markup-picture").is_none());
    let picture = composer.read_with(cx, |c, cx| c.rich.read(cx).picture_rects())[0];
    cx.simulate_click(picture.center(), Modifiers::none());
    frame(cx);
    let button = cx
        .debug_bounds("compose-markup-picture")
        .expect("Mark Up on the toolbar");
    cx.simulate_click(button.center(), Modifiers::none());
    cx.run_until_parked();
    frame(cx);
    let stage = cx.debug_bounds("markup-stage").unwrap();
    let shown = picture_in(stage, 40., 40.);
    let at = |x: f32, y: f32| {
        point(
            shown.origin.x + shown.size.width * x,
            shown.origin.y + shown.size.height * y,
        )
    };
    let crop = cx.debug_bounds("markup-crop").unwrap();
    cx.simulate_click(crop.center(), Modifiers::none());
    drag(cx, at(0., 0.), at(0.5, 0.5));
    let done = cx.debug_bounds("markup-done").unwrap();
    cx.simulate_click(done.center(), Modifiers::none());
    cx.run_until_parked();
    let (files, html) = composer.read_with(cx, |c, cx| {
        (c.draft.attachments.clone(), c.rich.read(cx).html())
    });
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].file_name().unwrap(), "chart.png");
    assert!(html.contains("src=\"file:chart.png\""), "{html}");
    let out = crate::manage::sealed_files::read(&files[0]).unwrap();
    assert_eq!(image::load_from_memory(&out).unwrap().width(), 20);
    assert!(gif.exists(), "yours is left alone");
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

/// A voice note still being attached holds sending back.
#[gpui::test]
fn sending_waits_for_a_voice_note(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    view.update_in(cx, |this, w, cx| this.new_compose(0, w, cx));
    let composer = view.read_with(cx, |this, _| this.composers[0].clone());
    composer.update_in(cx, |c, w, cx| c.fill("ana@example.com", "Hi", w, cx));
    cx.run_until_parked();
    composer.update_in(cx, |c, w, cx| {
        c.attaching_voice_note_for_tests();
        c.request_send(w, cx);
    });
    cx.run_until_parked();
    view.read_with(cx, |this, cx| {
        assert_eq!(this.composers.len(), 1, "not sent");
        assert_eq!(
            this.composers[0].read(cx).error.as_deref(),
            Some(t!("voice-note-still-recording"))
        );
    });
}

/// An Ogg Opus attachment gets a player in the reader; Play reads it and
/// draws its waveform.
#[gpui::test]
fn a_voice_note_plays_in_the_reader_with_its_waveform(cx: &mut TestAppContext) {
    let rate = 16_000;
    // Silence, then a tone: the waveform rises.
    let samples: Vec<f32> = (0..rate * 2)
        .map(|i| {
            if i < rate {
                0.
            } else {
                (i as f32 * 300. * std::f32::consts::TAU / rate as f32).sin() * 0.6
            }
        })
        .collect();
    let opus = crate::manage::voice_note::encode(&samples, rate as u32).unwrap();
    let (view, cx, _) = seeded_with(cx, &[("Voice note.opus", "audio/ogg", opus)]);
    frame(cx);
    assert!(cx.debug_bounds("voice-note-play-0").is_some());
    act(&view, Action::VoiceNote(VoiceAction::Toggle(0)), cx);
    frame(cx);
    let peaks = view
        .read_with(cx, |this, _| this.voice_note_peaks())
        .expect("read and decoded");
    assert_eq!(peaks.len(), crate::manage::voice_note::BARS);
    let half = peaks.len() / 2;
    assert!(peaks[..half - 2].iter().all(|p| *p < 0.1), "{peaks:?}");
    assert!(peaks[half + 2..].iter().all(|p| *p > 0.8), "{peaks:?}");
    assert!(cx.debug_bounds("voice-note-wave-0").is_some());
}
