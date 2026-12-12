//! Boxes that scroll inside a page that scrolls too, such as the Developer
//! logs. GPUI hands a wheel gesture to every scrollable element under the
//! pointer, so without this the page moves along with the box.

use std::cell::RefCell;
use std::collections::HashMap;

use gpui::{
    Div, InteractiveElement, ScrollHandle, SharedString, Stateful, StatefulInteractiveElement, div,
    px,
};

/// Each box's scroll state, kept across renders by id so the box can tell
/// whether it has anything to scroll.
#[derive(Default)]
pub(crate) struct ScrollBoxes(RefCell<HashMap<SharedString, ScrollHandle>>);

impl ScrollBoxes {
    /// A box that scrolls up and down and keeps the wheel to itself while
    /// its content overflows. A box whose content fits lets the page
    /// scroll, so it doesn't block the page under the pointer.
    pub(crate) fn column(&self, id: impl Into<SharedString>) -> Stateful<Div> {
        let id = id.into();
        let handle = self.0.borrow_mut().entry(id.clone()).or_default().clone();
        div()
            .id(id)
            .track_scroll(&handle)
            .overflow_y_scroll()
            .on_scroll(move |_, _, cx| {
                if handle.max_offset().y > px(0.) {
                    cx.stop_propagation();
                }
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{
        Context, IntoElement, ParentElement, Pixels, Point, Render, ScrollDelta, ScrollEvent,
        Styled, TestAppContext, VisualTestContext, Window, point,
    };

    struct Page {
        page: ScrollHandle,
        boxes: ScrollBoxes,
        lines: usize,
    }

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let line = |i: usize| div().h(px(20.)).child(format!("line {i}"));
            div()
                .id("page")
                .size_full()
                .track_scroll(&self.page)
                .overflow_y_scroll()
                .child(
                    self.boxes
                        .column("box")
                        .debug_selector(|| "box".into())
                        .flex_shrink_0()
                        .max_h(px(100.))
                        .children((0..self.lines).map(line)),
                )
                .children((0..200).map(line))
        }
    }

    fn wheel(lines: usize, cx: &mut TestAppContext) -> (Pixels, Pixels) {
        let window = cx.add_window(|_, _| Page {
            page: ScrollHandle::new(),
            boxes: ScrollBoxes::default(),
            lines,
        });
        let view = window.root(cx).unwrap();
        let cx = VisualTestContext::from_window(window.into(), cx).into_mut();
        cx.run_until_parked();
        let at: Point<Pixels> = cx.debug_bounds("box").unwrap().center();
        cx.simulate_event(ScrollEvent {
            position: at,
            delta: ScrollDelta::Pixels(point(px(0.), px(-40.))),
            ..Default::default()
        });
        cx.run_until_parked();
        view.read_with(cx, |page, _| {
            let inner = page.boxes.0.borrow()["box"].offset().y;
            (inner, page.page.offset().y)
        })
    }

    #[gpui::test]
    fn the_wheel_over_a_full_box_scrolls_only_the_box(cx: &mut TestAppContext) {
        let (inner, page) = wheel(20, cx);
        assert!(inner < px(0.), "{inner:?}");
        assert_eq!(page, px(0.));
    }

    #[gpui::test]
    fn the_wheel_over_a_box_that_fits_scrolls_the_page(cx: &mut TestAppContext) {
        let (inner, page) = wheel(2, cx);
        assert_eq!(inner, px(0.));
        assert!(page < px(0.), "{page:?}");
    }
}
