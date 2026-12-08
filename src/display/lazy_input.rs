//! Text fields made when first needed rather than with the window.
//!
//! The window owns a field for every editor and settings page (a contact's
//! dozen, an event's, the calendar and address book sign-ins, the key
//! tools…), and a text field is some 12 KB however empty: hundreds of
//! kilobytes held from launch for pages most sessions never open. A
//! `LazyInput` is made the first time something writes to it (`get`, with
//! the window) or draws it: drawn before it exists, the frame is drawn
//! again once it has been made (`MailApp::render`), so the frame shown has
//! the real field. Read before it exists, it reads empty, as the field
//! would.
use super::*;
use std::cell::{Cell, OnceCell};

thread_local! {
    /// A field asked to be drawn before it was made, this frame.
    static WANTED: Cell<bool> = const { Cell::new(false) };
}

/// What a field not made yet is drawn as, in a frame drawn again: one for
/// the app.
struct StandIn(Entity<InputState>);
impl Global for StandIn {}

pub(super) struct LazyInput {
    field: OnceCell<Entity<InputState>>,
    placeholder: Box<dyn Fn() -> String>,
    masked: bool,
    /// Asked to be drawn before it was made.
    wanted: Cell<bool>,
}

impl LazyInput {
    /// A field with this placeholder (worded when it's made, in the
    /// language shown then), its text hidden where `masked`.
    pub(super) fn new(placeholder: impl Fn() -> String + 'static, masked: bool) -> Self {
        Self {
            field: OnceCell::new(),
            placeholder: Box::new(placeholder),
            masked,
            wanted: Cell::new(false),
        }
    }
    /// The field, made now if it isn't yet.
    pub(super) fn get(&self, w: &mut Window, cx: &mut App) -> &Entity<InputState> {
        self.field
            .get_or_init(|| input(&(self.placeholder)(), self.masked, w, cx))
    }
    /// The field, if it has been made.
    pub(super) fn made(&self) -> Option<&Entity<InputState>> {
        self.field.get()
    }
    /// The field to draw: until it's made, a stand-in, and the frame is
    /// drawn again with the field (`realize`).
    pub(super) fn shown<'a>(&'a self, cx: &'a App) -> &'a Entity<InputState> {
        if let Some(field) = self.field.get() {
            return field;
        }
        self.wanted.set(true);
        WANTED.set(true);
        &cx.global::<StandIn>().0
    }
    /// The field, or—not made yet—an empty one: for reading it.
    pub(super) fn entity<'a>(&'a self, cx: &'a App) -> &'a Entity<InputState> {
        match self.field.get() {
            Some(field) => field,
            None => &cx.global::<StandIn>().0,
        }
    }
    /// The field's state, empty until it's made.
    pub(super) fn read<'a>(&'a self, cx: &'a App) -> &'a InputState {
        self.entity(cx).read(cx)
    }
    /// The field, made now if it isn't yet, changed by `f`.
    pub(super) fn update<R>(
        &self,
        w: &mut Window,
        cx: &mut App,
        f: impl FnOnce(&mut InputState, &mut Window, &mut Context<InputState>) -> R,
    ) -> R {
        let field = self.get(w, cx).clone();
        field.update(cx, |s, cx| f(s, w, cx))
    }
    /// Its entity's id (tests: the field it is now).
    #[cfg(test)]
    pub(super) fn entity_id(&self) -> EntityId {
        self.made().expect("the field was made").entity_id()
    }
    /// Its text: empty until it's made.
    pub(super) fn text(&self, cx: &App) -> String {
        self.made()
            .map(|f| f.read(cx).value().to_string())
            .unwrap_or_default()
    }
    /// Made again in window `w`, keeping its text: a field belongs to the
    /// window it was made in (an editor moved to a window of its own).
    pub(super) fn rehome(&mut self, w: &mut Window, cx: &mut App) {
        let text = self.made().map(|f| f.read(cx).value());
        let made = input(&(self.placeholder)(), self.masked, w, cx);
        if let Some(text) = text {
            made.update(cx, |s, cx| s.set_value(text, w, cx));
        }
        self.field = OnceCell::from(made);
    }
    /// Makes it if it was asked to be drawn. Whether it was.
    fn realize(&self, w: &mut Window, cx: &mut App) -> bool {
        if self.wanted.replace(false) {
            self.get(w, cx);
            true
        } else {
            false
        }
    }
    /// Makes the stand-in fields not made yet are drawn as, once for the
    /// app.
    pub(super) fn prepare(w: &mut Window, cx: &mut App) {
        if !cx.has_global::<StandIn>() {
            let stand_in = cx.new(|cx| InputState::new(w, cx));
            cx.set_global(StandIn(stand_in));
        }
    }
    /// Whether a field not made yet was asked to be drawn since this was
    /// last asked; asking clears it.
    pub(super) fn any_wanted() -> bool {
        WANTED.replace(false)
    }
    /// Makes the fields of `fields` that were asked to be drawn.
    pub(super) fn realize_all<'a>(
        fields: impl IntoIterator<Item = &'a LazyInput>,
        w: &mut Window,
        cx: &mut App,
    ) -> bool {
        let mut any = false;
        for f in fields {
            any |= f.realize(w, cx);
        }
        any
    }
}

/// A text field read and written by `MailApp::value` and `MailApp::set`:
/// made, or made when first written.
pub(super) trait TextField {
    fn field_text(&self, cx: &App) -> String;
    fn field_set(&self, value: SharedString, w: &mut Window, cx: &mut App);
}

impl<M: InputModeKind> TextField for Entity<gpui_base::input::InputBaseState<M>> {
    fn field_text(&self, cx: &App) -> String {
        self.read(cx).value().to_string()
    }
    fn field_set(&self, value: SharedString, w: &mut Window, cx: &mut App) {
        self.update(cx, |s, cx| s.set_text(value, w, cx));
    }
}

impl TextField for LazyInput {
    fn field_text(&self, cx: &App) -> String {
        self.text(cx)
    }
    fn field_set(&self, value: SharedString, w: &mut Window, cx: &mut App) {
        // Nothing to write into a field never made.
        if value.is_empty() && self.made().is_none() {
            return;
        }
        self.get(w, cx).update(cx, |s, cx| s.set_text(value, w, cx));
    }
}
