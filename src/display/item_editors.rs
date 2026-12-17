//! Adding and editing contacts, tasks and events, in modals: a panel over
//! the main window that is moved by its header, made full size, or opened in
//! a window of its own (where Settings → General says a new one opens), and
//! moved from any of these to the others. A phone shows them covering the
//! screen, as it does the composer; Back closes them.
//!
//! What's being edited is the app's own state (`contact_editing`,
//! `tasks.editing`, `event_editing`, and their fields), as before: this
//! module keeps where each editor is shown, and draws the frame around what
//! the editor gives it (`ItemForm`: its title, fields and buttons). An
//! editor is shown while its state says something is being edited, however
//! that came about: the first drawing after that places it
//! (`sync_item_editors`), and the first after it's done forgets it. The
//! views underneath stay as they are.
//!
//! A text field follows the focus of the window it was made in, so an editor
//! moved to a window of its own gets its fields made again there, with what
//! was written in them, and made again in the main window once it leaves.
use super::multi_input::{MultiField, MultiInput};
use super::*;

/// The preference keeping where editors open (`ItemOpen::key`).
const PREFERENCE: &str = "item_editors";

/// A floating panel's least distance from the frame's edges.
const EDGE: f32 = 16.;
/// How far each panel opened after another sits from it.
const CASCADE: f32 = 28.;
/// A panel's header.
const HEADER_H: f32 = 44.;

/// What an editor edits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum ItemKind {
    Contact,
    Task,
    Event,
}

impl ItemKind {
    pub(super) const ALL: [ItemKind; 3] = [ItemKind::Contact, ItemKind::Task, ItemKind::Event];

    /// Closes it without saving.
    fn cancel(self) -> Action {
        match self {
            ItemKind::Contact => Action::CancelContactEdit,
            ItemKind::Task => Action::Tasks(super::tasks::TaskAction::Cancel),
            ItemKind::Event => Action::CancelEventEdit,
        }
    }

    /// Names its elements (`contact-…`, `task-…`, `event-…`).
    pub(super) fn key(self) -> &'static str {
        match self {
            ItemKind::Contact => "contact",
            ItemKind::Task => "task",
            ItemKind::Event => "event",
        }
    }

    /// A floating panel's size, and its window's.
    fn size(self) -> (f32, f32) {
        match self {
            ItemKind::Contact => (600., 720.),
            ItemKind::Task => (520., 600.),
            ItemKind::Event => (580., 760.),
        }
    }
}

/// Where editors open (Settings → General).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(super) enum ItemOpen {
    /// A panel floating over the main window.
    #[default]
    Panel,
    /// A window of its own.
    Window,
}

impl ItemOpen {
    pub(super) const ALL: [ItemOpen; 2] = [ItemOpen::Panel, ItemOpen::Window];

    fn key(self) -> &'static str {
        match self {
            ItemOpen::Panel => "panel",
            ItemOpen::Window => "window",
        }
    }

    fn from_key(key: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|o| o.key() == key)
            .unwrap_or_default()
    }

    pub(super) fn label(self) -> &'static str {
        match self {
            ItemOpen::Panel => t!("item-editors-open-panel"),
            ItemOpen::Window => t!("item-editors-open-window"),
        }
    }
}

/// Where an open editor is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ItemPlace {
    /// A panel over the main window, where it was moved to.
    Floating,
    /// A panel filling the main window (always, on a phone).
    Maximized,
    /// A window of its own.
    Window,
}

/// What the editors' frames do.
#[derive(Clone, Debug)]
pub(super) enum ItemAction {
    /// Moves an open editor to another place.
    Place(ItemKind, ItemPlace),
    /// Where editors open from now on.
    SetOpen(ItemOpen),
    /// Adds a field to a field of several values (another phone number…).
    AddRow(MultiField),
    /// Removes a field of several values' field `usize`.
    RemoveRow(MultiField, usize),
    /// The calendar the event being edited is saved in (href).
    EventCalendar(String),
    /// Shows the item being edited in another collection of its server
    /// too (href, true), or takes it out of it (false).
    AlsoIn(super::event_server::Editor, String, bool),
    /// Copies the item being edited to another collection of its server
    /// (href).
    CopyTo(super::event_server::Editor, String),
    /// The address book a new contact goes to (source, href).
    ContactBook(String, String),
    /// A Proton contact's sending preferences, as chosen.
    ContactPgp(ContactPgpChoice),
}

/// One of a Proton contact's sending preferences; `None` is Proton's
/// default.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ContactPgpChoice {
    Encrypt(Option<bool>),
    Sign(Option<bool>),
    Scheme(Option<crate::sync::proton::contact_pgp::Scheme>),
    Mime(Option<crate::sync::proton::contact_pgp::Mime>),
    /// Which address the choices change (its place); `None`: all.
    Address(Option<usize>),
}

/// An open editor's place.
struct Placed {
    kind: ItemKind,
    place: ItemPlace,
    /// Where a floating panel was moved to: its top left corner, in the
    /// frame's coordinates. `None` until it's moved.
    origin: Option<Point<Pixels>>,
    /// Its own window, while it's in one.
    window: Option<AnyWindowHandle>,
}

/// Where the open editors are.
pub(super) struct ItemEditors {
    pub(super) open: ItemOpen,
    /// The open editors, drawn in this order (the last on top).
    placed: Vec<Placed>,
    /// Where in its header a panel being moved was taken hold of.
    grab: Point<Pixels>,
    /// Editors whose fields were made in a window of their own, to be made
    /// in the main window again once they're back in it.
    away: Vec<ItemKind>,
    /// Redraws the app when a field made again changes, as the fields made
    /// with the app do (the time zone's note, the dates' hints).
    watching: Vec<(ItemKind, Subscription)>,
    /// A question was open at the last drawing.
    asked: bool,
    /// The calendar the event being edited is saved in (href).
    pub(super) event_calendar: String,
    /// The address book a new contact goes to (source, href).
    pub(super) contact_book: (String, String),
    /// The sending preferences of the Proton contact being edited, as
    /// chosen; `None` for a contact kept elsewhere.
    pub(super) contact_pgp: Option<crate::manage::backend::proton_contacts::ContactPgpEdit>,
    /// The event editor's fields' scroll, so a part opened below what's
    /// shown (Find a Time) can be brought into view.
    pub(super) event_scroll: ScrollHandle,
}

impl ItemEditors {
    pub(super) fn new(store: &crate::manage::store::Store) -> Self {
        Self {
            open: ItemOpen::from_key(&store.preference(PREFERENCE).unwrap_or_default()),
            placed: vec![],
            grab: Point::default(),
            away: vec![],
            watching: vec![],
            asked: false,
            event_calendar: String::new(),
            contact_book: Default::default(),
            contact_pgp: None,
            event_scroll: ScrollHandle::new(),
        }
    }

    fn placed(&self, kind: ItemKind) -> Option<&Placed> {
        self.placed.iter().find(|p| p.kind == kind)
    }

    /// The editor placed last (drawn on top).
    pub(super) fn last_open(&self) -> Option<ItemKind> {
        self.placed.last().map(|p| p.kind)
    }

    fn placed_mut(&mut self, kind: ItemKind) -> Option<&mut Placed> {
        self.placed.iter_mut().find(|p| p.kind == kind)
    }
}

/// A floating panel's header being dragged.
#[derive(Clone)]
pub(super) struct ItemDrag(pub(super) ItemKind);

/// The picture beside an editor's title.
pub(super) enum ItemMark {
    Icon(&'static str),
    /// A person's initials, from their name.
    Person(String),
}

/// What an editor shows, for its frame to draw around.
pub(super) struct ItemForm {
    /// The form's element id and debug selector.
    pub(super) id: &'static str,
    /// What a screen reader calls the form.
    pub(super) label: String,
    pub(super) title: String,
    pub(super) mark: ItemMark,
    pub(super) fields: Div,
    /// Save, Cancel, Delete…
    pub(super) footer: Div,
    /// What went wrong saving, if something did.
    pub(super) error: Option<String>,
}

impl MailApp {
    /// Whether something of `kind` is being added or edited.
    pub(super) fn item_editing(&self, kind: ItemKind) -> bool {
        match kind {
            ItemKind::Contact => self.contact_editing.is_some(),
            ItemKind::Task => self.tasks.editing.is_some(),
            ItemKind::Event => self.event_editing.is_some(),
        }
    }

    /// Closes `kind`'s editor without saving.
    pub(super) fn stop_editing(&mut self, kind: ItemKind) {
        match kind {
            ItemKind::Contact => self.contact_editing = None,
            ItemKind::Task => {
                self.tasks.editing = None;
                self.tasks.error = None;
            }
            ItemKind::Event => self.event_editing = None,
        }
    }

    /// Where a new editor opens.
    fn first_place(&self) -> ItemPlace {
        if self.mobile.on {
            return ItemPlace::Maximized;
        }
        match self.item_editors.open {
            ItemOpen::Panel => ItemPlace::Floating,
            ItemOpen::Window => ItemPlace::Window,
        }
    }

    /// Where `kind`'s editor is shown, while it's open.
    #[cfg(test)]
    pub(super) fn item_place(&self, kind: ItemKind) -> Option<ItemPlace> {
        if !self.item_editing(kind) {
            return None;
        }
        Some(
            self.item_editors
                .placed(kind)
                .map_or_else(|| self.first_place(), |p| p.place),
        )
    }

    /// What `kind`'s editor shows, while it's open.
    pub(super) fn item_form(&self, kind: ItemKind, cx: &Context<Self>) -> Option<ItemForm> {
        match kind {
            ItemKind::Contact => self.contact_editor(cx),
            ItemKind::Task => self.task_editor(cx),
            ItemKind::Event => self.event_editor(cx),
        }
    }

    pub(super) fn item_action(
        &mut self,
        action: ItemAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            ItemAction::Place(kind, place) => self.place_item(kind, place, w, cx),
            ItemAction::SetOpen(open) => {
                self.item_editors.open = open;
                self.backend
                    .store
                    .set_preference_soon(PREFERENCE, open.key());
            }
            ItemAction::AddRow(field) => self.add_row(field, w, cx),
            ItemAction::RemoveRow(field, i) => self.remove_row(field, i, w, cx),
            ItemAction::EventCalendar(href) => {
                // A new event starts with its calendar's default reminder.
                if self.event_editing.as_deref() == Some("") {
                    self.event_alarm = super::calendar::calendar_defaults(&self.backend, &href)
                        .first()
                        .copied()
                        .or(self.event_alarm);
                }
                self.item_editors.event_calendar = href;
                self.offer_proton_meet();
            }
            ItemAction::AlsoIn(editor, href, on) => self.bind_open_item(editor, href, on, cx),
            ItemAction::CopyTo(editor, href) => self.copy_open_item(editor, href, cx),
            ItemAction::ContactBook(source, href) => {
                let pgp = self.item_editors.contact_pgp.take().unwrap_or_default();
                self.item_editors.contact_pgp = self
                    .backend
                    .proton_contact_pgp(&crate::sync::carddav::Card::default(), &href)
                    .map(|_| pgp);
                self.item_editors.contact_book = (source, href);
            }
            ItemAction::ContactPgp(choice) => {
                if let Some(edit) = self.item_editors.contact_pgp.as_mut() {
                    match choice {
                        ContactPgpChoice::Encrypt(v) => edit.change(|p| p.encrypt = v),
                        ContactPgpChoice::Sign(v) => edit.change(|p| p.sign = v),
                        ContactPgpChoice::Scheme(v) => edit.change(|p| p.scheme = v),
                        ContactPgpChoice::Mime(v) => edit.change(|p| p.mime = v),
                        ContactPgpChoice::Address(i) => edit.chosen = i,
                    }
                }
            }
        }
        cx.notify();
    }

    /// Places editors just opened, forgets those done, and makes the fields
    /// of those back from a window of their own again. Before each drawing
    /// of the main window.
    pub(super) fn sync_item_editors(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        // Each item's lock on its server, taken and let go of with it.
        self.follow_item_editors(cx);
        // Done: their windows close.
        let (open, done): (Vec<Placed>, Vec<Placed>) =
            std::mem::take(&mut self.item_editors.placed)
                .into_iter()
                .partition(|p| self.item_editing(p.kind));
        self.item_editors.placed = open;
        for window in done.into_iter().filter_map(|p| p.window) {
            cx.defer(move |cx| {
                let _ = window.update(cx, |_, w, _| w.remove_window());
            });
        }
        // Back in the main window (or done): their fields, made here again.
        for kind in ItemKind::ALL {
            let windowed = self
                .item_editors
                .placed(kind)
                .is_some_and(|p| p.place == ItemPlace::Window);
            if !windowed && self.item_editors.away.contains(&kind) {
                self.item_editors.away.retain(|k| *k != kind);
                self.make_item_fields(kind, w, cx);
                self.watch_item_fields(kind, cx);
                if self.item_editing(kind) {
                    self.focus_item(kind, w, cx);
                }
            }
        }
        // Just opened.
        for kind in ItemKind::ALL {
            if !self.item_editing(kind) || self.item_editors.placed(kind).is_some() {
                continue;
            }
            let place = self.first_place();
            self.item_editors.placed.push(Placed {
                kind,
                place,
                origin: None,
                window: None,
            });
            match place {
                ItemPlace::Window => self.open_item_window(kind, w, cx),
                // Ready to type in.
                _ => self.focus_item(kind, w, cx),
            }
        }
        // A question asked from an editor's window (Delete?) is in the main
        // window: it comes forward to show it.
        let asked = self.modal.is_some();
        if asked && !self.item_editors.asked {
            let active = cx.active_window();
            let from_editor =
                active.is_some() && self.item_editors.placed.iter().any(|p| p.window == active);
            if from_editor {
                w.activate_window();
            }
        }
        self.item_editors.asked = asked;
    }

    /// Moves `kind`'s open editor to `place`.
    fn place_item(
        &mut self,
        kind: ItemKind,
        place: ItemPlace,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.mobile.on || !self.item_editing(kind) {
            return;
        }
        if self.item_editors.placed(kind).is_none() {
            let first = self.first_place();
            self.item_editors.placed.push(Placed {
                kind,
                place: first,
                origin: None,
                window: None,
            });
        }
        let Some(p) = self.item_editors.placed_mut(kind) else {
            return;
        };
        if p.place == place {
            if let Some(window) = p.window {
                let _ = window.update(cx, |_, w, _| w.activate_window());
            }
            return;
        }
        let left = p.window.take();
        p.place = place;
        let moved_fields = left.is_some() || place == ItemPlace::Window;
        if let Some(window) = left {
            // Its fields are made here again at the next drawing, and
            // focused then.
            cx.defer(move |cx| {
                let _ = window.update(cx, |_, w, _| w.remove_window());
            });
            w.activate_window();
        }
        if place == ItemPlace::Window {
            self.open_item_window(kind, w, cx);
        }
        // On top of the other panels.
        if let Some(i) = self.item_editors.placed.iter().position(|p| p.kind == kind) {
            let p = self.item_editors.placed.remove(i);
            self.item_editors.placed.push(p);
        }
        if !moved_fields {
            self.focus_item(kind, w, cx);
        }
    }

    /// Puts the cursor in the editor's first field.
    fn focus_item(&self, kind: ItemKind, w: &mut Window, cx: &mut App) {
        let first = match kind {
            ItemKind::Contact => self.contact_name.get(w, cx).clone(),
            ItemKind::Task => self.tasks.title.clone(),
            ItemKind::Event => self.event_title.get(w, cx).clone(),
        };
        first.update(cx, |i, cx| i.focus(w, cx));
    }

    /// Opens `kind`'s editor in a window of its own: once the app is done
    /// with what it's doing, as the window draws as soon as it opens, and
    /// draws the app's editor.
    fn open_item_window(&mut self, kind: ItemKind, w: &mut Window, cx: &mut Context<Self>) {
        let app = cx.entity();
        let main = w.window_handle();
        let title = self
            .item_form(kind, cx)
            .map(|f| f.title)
            .unwrap_or_default();
        cx.defer(move |cx| {
            let (width, height) = kind.size();
            let bounds = Bounds::centered(None, size(px(width), px(height)), cx);
            let weak = app.downgrade();
            let made: Rc<std::cell::RefCell<Option<Entity<ItemWindow>>>> = Rc::default();
            let out = made.clone();
            let opened = cx.open_window(
                window::detached_options(title.into(), bounds),
                move |window, cx| {
                    let view = cx.new(|_| ItemWindow {
                        app: weak,
                        main,
                        kind,
                        ready: false,
                    });
                    *out.borrow_mut() = Some(view.clone());
                    cx.new(|cx| Root::new(view, window, cx))
                },
            );
            cx.spawn(async move |cx| {
                let opened = opened.await;
                cx.update(|cx| {
                    let Ok(handle) = opened else {
                        // No window: a panel instead.
                        app.update(cx, |this, cx| {
                            if let Some(p) = this.item_editors.placed_mut(kind) {
                                p.place = ItemPlace::Floating;
                            }
                            cx.notify();
                        });
                        return;
                    };
                    let window: AnyWindowHandle = handle.into();
                    app.update(cx, |this, cx| {
                        // Done or moved meanwhile.
                        let wanted = this
                            .item_editors
                            .placed(kind)
                            .is_some_and(|p| p.place == ItemPlace::Window && p.window.is_none());
                        if !wanted {
                            let _ = window.update(cx, |_, w, _| w.remove_window());
                            return;
                        }
                        if let Some(p) = this.item_editors.placed_mut(kind) {
                            p.window = Some(window);
                        }
                        let _ = window.update(cx, |_, w, cx| {
                            this.make_item_fields(kind, w, cx);
                        });
                        if !this.item_editors.away.contains(&kind) {
                            this.item_editors.away.push(kind);
                        }
                        this.watch_item_fields(kind, cx);
                        if let Some(view) = made.borrow_mut().take() {
                            view.update(cx, |v, cx| {
                                v.ready = true;
                                cx.notify();
                            });
                        }
                        let _ = window.update(cx, |_, w, cx| this.focus_item(kind, w, cx));
                        cx.notify();
                    });
                    let gone = app.downgrade();
                    let _ = window.update(cx, |_, w, cx| {
                        // Closing the window closes the editor, as its X does.
                        w.on_window_should_close(cx, move |_, cx| {
                            let _ = gone.update(cx, |this, cx| {
                                if let Some(p) = this.item_editors.placed_mut(kind) {
                                    p.window = None;
                                }
                                this.stop_editing(kind);
                                cx.notify();
                            });
                            true
                        });
                    });
                })
            })
            .detach();
        });
    }

    /// Makes `kind`'s fields again in `window`, with their text.
    fn make_item_fields(&mut self, kind: ItemKind, window: &mut Window, cx: &mut App) {
        // Single-line fields, notes (multi-line) and fields of several values.
        // Fields made when first needed (`LazyInput`) are made here, in
        // the editor's window.
        type Fields<'a> = (
            Vec<&'a mut LazyInput>,
            Vec<&'a mut Entity<InputState>>,
            Option<&'a mut Entity<TextareaState>>,
            Vec<&'a mut MultiInput>,
        );
        let (lazy, fields, notes, multis): Fields = match kind {
            ItemKind::Contact => {
                let (extra_lazy, extra_multis) = self.contact_extras.fields_mut();
                (
                    vec![
                        &mut self.contact_name,
                        &mut self.contact_org,
                        &mut self.contact_note,
                        &mut self.contact_birthday,
                        &mut self.contact_title,
                        &mut self.contact_anniversary,
                        &mut self.contact_gender,
                        &mut self.contact_language,
                        &mut self.contact_birth_place,
                        &mut self.contact_death_place,
                        &mut self.contact_death_date,
                    ]
                    .into_iter()
                    .chain(extra_lazy)
                    .collect(),
                    Vec::new(),
                    None,
                    vec![
                        &mut self.contact_emails,
                        &mut self.contact_phones,
                        &mut self.contact_addresses,
                        &mut self.contact_nicknames,
                        &mut self.contact_links,
                        &mut self.contact_members,
                        &mut self.contact_pronouns,
                        &mut self.contact_social,
                        &mut self.contact_uris,
                    ]
                    .into_iter()
                    .chain(extra_multis)
                    .collect(),
                )
            }
            ItemKind::Task => (
                Vec::new(),
                vec![&mut self.tasks.title, &mut self.tasks.due],
                Some(&mut self.tasks.notes),
                vec![&mut self.tasks.tags],
            ),
            ItemKind::Event => {
                let (extra_lazy, extra_multis) = self.event_extras.fields_mut();
                (
                    vec![
                        &mut self.event_title,
                        &mut self.event_start,
                        &mut self.event_end,
                        &mut self.event_location,
                    ]
                    .into_iter()
                    .chain(extra_lazy)
                    .collect(),
                    vec![
                        &mut self.event_zone,
                        &mut self.cal.interval,
                        &mut self.cal.month_day,
                        &mut self.cal.count,
                        &mut self.cal.until,
                    ],
                    Some(&mut self.event_notes),
                    std::iter::once(&mut self.event_guests)
                        .chain(extra_multis)
                        .collect(),
                )
            }
        };
        for multi in multis {
            multi.rehome(window, cx);
        }
        for field in lazy {
            field.rehome(window, cx);
        }
        for field in fields {
            let (text, placeholder) = {
                let state = field.read(cx);
                (state.value(), state.presentation().placeholder().clone())
            };
            let made = input(&placeholder, false, window, cx);
            made.update(cx, |state, cx| state.set_value(text, window, cx));
            *field = made;
        }
        if let Some(notes) = notes {
            let (text, placeholder) = {
                let state = notes.read(cx);
                (state.value(), state.presentation().placeholder().clone())
            };
            let made = super::notes_field::notes_area(&placeholder, window, cx);
            made.update(cx, |state, cx| state.set_value(text, window, cx));
            *notes = made;
        }
    }

    fn watch_item_fields(&mut self, kind: ItemKind, cx: &mut Context<Self>) {
        self.item_editors.watching.retain(|(k, _)| *k != kind);
        let fields = match kind {
            ItemKind::Contact => self.contact_name.made().into_iter().cloned().collect(),
            ItemKind::Task => vec![self.tasks.due.clone()],
            ItemKind::Event => [self.event_start.made(), self.event_end.made()]
                .into_iter()
                .flatten()
                .cloned()
                .chain([self.event_zone.clone()])
                .collect(),
        };
        for field in fields {
            let watch = cx.subscribe(&field, |_, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            });
            self.item_editors.watching.push((kind, watch));
        }
    }

    // Drawing.

    /// One of the frame's controls: an icon button moving the editor.
    fn place_button(
        &self,
        kind: ItemKind,
        place: ItemPlace,
        icon: &'static str,
        label: &str,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let which = match place {
            ItemPlace::Floating => "panel",
            ItemPlace::Maximized => "full",
            ItemPlace::Window => "window",
        };
        self.icon_action(
            format!("{}-editor-to-{which}", kind.key()),
            label,
            icon,
            Action::Items(ItemAction::Place(kind, place)),
            cx,
        )
    }

    /// The controls moving an editor shown at `place` elsewhere, and its X.
    fn item_controls(&self, kind: ItemKind, place: ItemPlace, cx: &Context<Self>) -> Div {
        let mut row = div().flex().items_center().gap(px(2.)).flex_shrink_0();
        // A phone keeps them covering the screen.
        if !self.mobile.on {
            let window = || {
                self.place_button(
                    kind,
                    ItemPlace::Window,
                    "popout",
                    t!("item-editors-open-in-new-window"),
                    cx,
                )
            };
            row = match place {
                ItemPlace::Floating => row
                    .child(self.place_button(
                        kind,
                        ItemPlace::Maximized,
                        "expand",
                        t!("item-editors-full-size"),
                        cx,
                    ))
                    .child(window()),
                ItemPlace::Maximized => row
                    .child(self.place_button(
                        kind,
                        ItemPlace::Floating,
                        "shrink",
                        t!("item-editors-exit-full-size"),
                        cx,
                    ))
                    .child(window()),
                // Its window's title bar has its own.
                ItemPlace::Window => row,
            };
        }
        row.child(self.icon_action(
            format!("{}-editor-close", kind.key()),
            t!("item-editors-close"),
            "close",
            kind.cancel(),
            cx,
        ))
    }

    /// An editor's mark, `size` across.
    fn item_mark(&self, mark: &ItemMark, size: f32) -> AnyElement {
        let c = self.colors();
        match mark {
            ItemMark::Person(name) => {
                avatar(&initials(name), size, person_index(name), c).into_any_element()
            }
            ItemMark::Icon(icon) => div()
                .size(px(size))
                .flex_shrink_0()
                .rounded_full()
                .bg(rgb(c.soft))
                .flex()
                .items_center()
                .justify_center()
                .child(icon_el(icon, (size * 0.45).round(), c.accent))
                .into_any_element(),
        }
    }

    /// What went wrong saving, above the editor's buttons.
    fn item_error(&self, kind: ItemKind, error: Option<String>) -> Option<Stateful<Div>> {
        let c = self.colors();
        let error = error?;
        Some(
            div()
                .id(SharedString::from(format!("{}-editor-error", kind.key())))
                .debug_selector(move || format!("{}-editor-error", kind.key()))
                .px_3()
                .py_2()
                .rounded(px(radius_md()))
                .bg(rgb(c.soft))
                .text_size(c.ts(12.))
                .text_color(rgb(c.danger))
                .child(error),
        )
    }

    /// An editor's frame: a header with its title and
    /// controls (where a floating panel is taken hold of to move it), its
    /// fields scrolling under it, and its buttons kept in view below.
    pub(super) fn item_panel(
        &self,
        kind: ItemKind,
        place: ItemPlace,
        form: ItemForm,
        header: Option<Stateful<Div>>,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors();
        let id = form.id;
        let header = header.unwrap_or_else(|| {
            let mut header = div()
                .id(SharedString::from(format!("{}-editor-header", kind.key())))
                .debug_selector(move || format!("{}-editor-header", kind.key()))
                .h(px(HEADER_H))
                .flex_shrink_0()
                .pl_4()
                .pr_1()
                .flex()
                .items_center()
                .gap_2()
                .border_b_1()
                .border_color(rgb(c.border))
                .child(self.item_mark(&form.mark, 26.))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_size(c.ts(13.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(form.title.clone()),
                )
                .child(self.item_controls(kind, place, cx));
            if place == ItemPlace::Floating {
                // Taken hold of to move the panel around the window.
                let app = cx.weak_entity();
                header = header
                    .cursor_move()
                    .on_drag(ItemDrag(kind), move |_, offset, _, cx| {
                        let _ = app.update(cx, |this, _| this.item_editors.grab = offset);
                        cx.new(|_| super::composer::NoPreview)
                    });
            }
            header
        });
        div()
            .id(id)
            .debug_selector(move || id.into())
            .role(Role::Form)
            .aria_label(form.label)
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(c.raised))
            .child(header)
            .child(
                div()
                    .id(SharedString::from(format!("{}-editor-fields", kind.key())))
                    .when(kind == ItemKind::Event, |d| {
                        d.track_scroll(&self.item_editors.event_scroll)
                    })
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px_5()
                    .py_4()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(form.fields)
                    .children(self.item_error(kind, form.error)),
            )
            .child(
                form.footer
                    .flex_shrink_0()
                    .px_5()
                    .py_3()
                    .border_t_1()
                    .border_color(rgb(c.border))
                    .bg(rgb(c.surface)),
            )
    }

    /// A floating panel's size in a frame `vw` by `vh`.
    fn panel_size(kind: ItemKind, vw: f32, vh: f32) -> (f32, f32) {
        let (w, h) = kind.size();
        (
            w.min(vw - 2. * EDGE).max(0.),
            h.min(vh - TITLEBAR_HEIGHT - 2. * EDGE).max(HEADER_H),
        )
    }

    /// Keeps a panel's top left corner where its header stays in the frame.
    fn clamp_panel(o: Point<Pixels>, w: f32, vw: f32, vh: f32) -> (f32, f32) {
        let x = f32::from(o.x).clamp(0., (vw - w).max(0.));
        let y = f32::from(o.y).clamp(TITLEBAR_HEIGHT, (vh - HEADER_H).max(TITLEBAR_HEIGHT));
        (x, y)
    }

    /// Floating and full-size editors over the main window.
    pub(super) fn item_editor_layer(&self, window: &Window, cx: &Context<Self>) -> Vec<AnyElement> {
        if self.mobile.on {
            return vec![];
        }
        let c = self.colors();
        let frame = window::content_size(window);
        let (vw, vh) = (f32::from(frame.width), f32::from(frame.height));
        let mut out = vec![];
        let mut cascade = 0.;
        for p in &self.item_editors.placed {
            if !matches!(p.place, ItemPlace::Floating | ItemPlace::Maximized) {
                continue;
            }
            let Some(form) = self.item_form(p.kind, cx) else {
                continue;
            };
            let kind = p.kind;
            // Pressed: on top of the other panels.
            let raise = cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                let placed = &mut this.item_editors.placed;
                if placed.last().is_some_and(|p| p.kind != kind)
                    && let Some(i) = placed.iter().position(|p| p.kind == kind)
                {
                    let p = placed.remove(i);
                    placed.push(p);
                    cx.notify();
                }
            });
            let panel = self.item_panel(kind, p.place, form, None, cx);
            if p.place == ItemPlace::Maximized {
                out.push(
                    div()
                        .absolute()
                        .inset_0()
                        .top(px(TITLEBAR_HEIGHT))
                        .bg(rgba(0x101c2c55))
                        .occlude()
                        .on_mouse_down(MouseButton::Left, raise)
                        .flex()
                        .p(px(20.))
                        .child(
                            div()
                                .id(SharedString::from(format!("{}-editor-full", kind.key())))
                                .debug_selector(move || format!("{}-editor-panel", kind.key()))
                                .size_full()
                                .rounded(px(radius_lg()))
                                .border_1()
                                .border_color(rgb(c.border))
                                .shadow_2xl()
                                .overflow_hidden()
                                .child(panel),
                        )
                        .into_any_element(),
                );
                continue;
            }
            let (w, h) = Self::panel_size(kind, vw, vh);
            let (x, y) = match p.origin {
                // Where it was dragged to, on the screen, whichever way the
                // layout reads (a right-to-left one places it from the right).
                Some(o) => {
                    let (x, y) = Self::clamp_panel(o, w, vw, vh);
                    if window.layout_direction().is_rtl() {
                        (vw - w - x, y)
                    } else {
                        (x, y)
                    }
                }
                None => {
                    let at = point(
                        px((vw - w) / 2. + cascade),
                        px(TITLEBAR_HEIGHT + EDGE + cascade),
                    );
                    cascade += CASCADE;
                    Self::clamp_panel(at, w, vw, vh)
                }
            };
            out.push(
                div()
                    .id(SharedString::from(format!("{}-editor-float", kind.key())))
                    .debug_selector(move || format!("{}-editor-panel", kind.key()))
                    .absolute()
                    .left(px(x))
                    .top(px(y))
                    .w(px(w))
                    .h(px(h))
                    .occlude()
                    .on_mouse_down(MouseButton::Left, raise)
                    .rounded(px(radius_lg()))
                    .border_1()
                    .border_color(rgb(c.border))
                    .shadow_2xl()
                    .overflow_hidden()
                    .child(panel)
                    .into_any_element(),
            );
        }
        out
    }

    /// Follows the pointer while a floating panel's header is dragged.
    pub(super) fn drag_item(
        &mut self,
        e: &DragMoveEvent<ItemDrag>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let kind = e.drag(cx).0;
        // The pointer is in the window's coordinates; panels are placed in
        // the frame's (`composer_layer` says why they differ).
        let frame = window::content_bounds(w);
        let (vw, vh) = (f32::from(frame.size.width), f32::from(frame.size.height));
        let (width, _) = Self::panel_size(kind, vw, vh);
        let grab = self.item_editors.grab;
        let Some(p) = self.item_editors.placed_mut(kind) else {
            return;
        };
        let (x, y) = Self::clamp_panel(e.event.position - grab - frame.origin, width, vw, vh);
        p.origin = Some(point(px(x), px(y)));
        cx.notify();
    }
}

/// The root view of an editor's own window. What it shows is the app's
/// editor, drawn by the app.
pub(super) struct ItemWindow {
    app: WeakEntity<MailApp>,
    /// The main window, where the editor goes back to.
    main: AnyWindowHandle,
    kind: ItemKind,
    /// The editor's fields were made in this window.
    ready: bool,
}

impl ItemWindow {
    /// Does `action` in the main window, where the app's editors are kept.
    fn in_main(app: WeakEntity<MailApp>, main: AnyWindowHandle, action: Action, cx: &mut App) {
        let _ = main.update(cx, move |_, w, cx| {
            let _ = app.update(cx, |this, cx| this.handle(action, w, cx));
        });
    }
}

impl Render for ItemWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (kind, main, ready) = (self.kind, self.main, self.ready);
        let Some(app) = self.app.upgrade() else {
            return div().into_any_element();
        };
        let (c, form) = app.update(cx, |this, cx| {
            (
                this.colors(),
                ready
                    .then(|| {
                        this.drawn_with_fields(window, cx, |this, _, cx| this.item_form(kind, cx))
                    })
                    .flatten(),
            )
        });
        if let Some(form) = &form {
            window::set_title(window, &form.title);
        }
        if super::applock::covered(cx) {
            return super::applock::cover(c, window).into_any_element();
        }
        let weak = self.app.clone();
        // Closing the window closes the editor, as its X does.
        let close = {
            let weak = weak.clone();
            move |w: &mut Window, cx: &mut App| {
                let _ = weak.update(cx, |this, cx| {
                    this.stop_editing(kind);
                    cx.notify();
                });
                w.remove_window();
            }
        };
        let on_close = {
            let close = close.clone();
            move |_: &ClickEvent, w: &mut Window, cx: &mut App| close(w, cx)
        };
        let base = div()
            .key_context("Detached")
            .map(|d| window::window_frame(d, c, window))
            .map(|d| window::detached_insets(d, window))
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(c.surface))
            .text_color(rgb(c.text))
            .font_family(theme::ui_font())
            .text_size(px(14.))
            .on_action(move |_: &CloseWindow, w, cx| close(w, cx));
        let Some(form) = form else {
            let bar = window::detached_bar("item-window-titlebar", c);
            return base
                .child(window::detached_titlebar(bar, c, on_close, window, cx))
                .into_any_element();
        };
        let dock = div()
            .id("item-window-dock")
            .debug_selector(|| "item-window-dock".into())
            .role(Role::Button)
            .aria_label(t!("item-editors-move-into-main-window"))
            .size(px(28.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(radius_sm()))
            .cursor_pointer()
            .hover(move |s| s.bg(rgb(c.soft)))
            .child(icon_el("shrink", 15., c.muted))
            .tooltip(|w, cx| Tooltip::new(t!("item-editors-move-into-main-window")).build(w, cx))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(move |_, _, cx| {
                Self::in_main(
                    weak.clone(),
                    main,
                    Action::Items(ItemAction::Place(kind, ItemPlace::Floating)),
                    cx,
                );
            });
        let icon = match kind {
            ItemKind::Contact => "contact",
            ItemKind::Task => "tasks",
            ItemKind::Event => "calendar",
        };
        let bar = window::detached_bar("item-window-titlebar", c)
            .child(icon_el(icon, 15., c.muted))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(px(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(form.title.clone()),
            )
            .child(dock);
        let header = window::detached_titlebar(bar, c, on_close, window, cx);
        let body = app.update(cx, |this, cx| {
            this.item_panel(kind, ItemPlace::Window, form, Some(header), cx)
        });
        base.child(body)
            .children(super::announce::live_regions(window, cx))
            .into_any_element()
    }
}
