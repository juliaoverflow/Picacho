//! A field holding several values (a contact's phone numbers and addresses,
//! an event's guests, a task's tags…): a text field for each value with a
//! button removing it, and a button adding another. Each value is what's
//! written in its field, as it is: nothing is split at commas.
//!
//! Its text fields are made in the window it's shown in (`home`), as text
//! fields follow their window's focus: one added while the editor is in a
//! window of its own is made there, whichever window asked.
use super::item_editors::ItemAction;
use super::*;

/// Several values, a text field each. There's always at least one field.
pub(super) struct MultiInput {
    rows: Vec<Entity<InputState>>,
    placeholder: SharedString,
    /// The window its fields are made in.
    home: AnyWindowHandle,
}

impl MultiInput {
    pub(super) fn new(placeholder: &str, window: &mut Window, cx: &mut App) -> Self {
        Self {
            rows: vec![input(placeholder, false, window, cx)],
            placeholder: placeholder.to_owned().into(),
            home: window.window_handle(),
        }
    }

    pub(super) fn rows(&self) -> &[Entity<InputState>] {
        &self.rows
    }

    /// What's written, a value a field, leaving out empty fields.
    pub(super) fn values(&self, cx: &App) -> Vec<String> {
        self.rows
            .iter()
            .map(|r| r.read(cx).value().trim().to_owned())
            .filter(|v| !v.is_empty())
            .collect()
    }

    /// A field with `text`, made in its home window (`w` when that's it).
    fn made(&self, text: SharedString, w: &mut Window, cx: &mut App) -> Entity<InputState> {
        let placeholder = self.placeholder.clone();
        let make = move |w: &mut Window, cx: &mut App| {
            let row = input(&placeholder, false, w, cx);
            row.update(cx, |i, cx| i.set_value(text, w, cx));
            row
        };
        if w.window_handle() == self.home {
            return make(w, cx);
        }
        let mut made = None;
        let make_there = make.clone();
        let _ = self
            .home
            .update(cx, |_, hw, cx| made = Some(make_there(hw, cx)));
        // Its window is gone: here, until it's made again in the main one.
        made.unwrap_or_else(|| make(w, cx))
    }

    /// Shows `values`, a field each (one empty field for none).
    pub(super) fn set_values(
        &mut self,
        values: impl IntoIterator<Item = String>,
        w: &mut Window,
        cx: &mut App,
    ) {
        let values: Vec<String> = values.into_iter().collect();
        let wanted = values.len().max(1);
        self.rows.truncate(wanted);
        for (i, text) in values
            .into_iter()
            .chain(std::iter::once(String::new()))
            .take(wanted)
            .enumerate()
        {
            match self.rows.get(i) {
                Some(row) => row.update(cx, |r, cx| r.set_text(text, w, cx)),
                None => {
                    let row = self.made(text.into(), w, cx);
                    self.rows.push(row);
                }
            }
        }
    }

    /// Adds an empty field at the end and returns it.
    pub(super) fn add(&mut self, w: &mut Window, cx: &mut App) -> Entity<InputState> {
        let row = self.made(SharedString::default(), w, cx);
        self.rows.push(row.clone());
        row
    }

    /// Removes field `i`; the only one is emptied instead.
    pub(super) fn remove(&mut self, i: usize, w: &mut Window, cx: &mut App) {
        if self.rows.len() > 1 {
            if i < self.rows.len() {
                self.rows.remove(i);
            }
        } else if let Some(row) = self.rows.first() {
            row.update(cx, |r, cx| r.set_text("", w, cx));
        }
    }

    /// Makes its fields again in `window`, with their text, and makes new
    /// ones there from now on.
    pub(super) fn rehome(&mut self, window: &mut Window, cx: &mut App) {
        self.home = window.window_handle();
        let texts: Vec<SharedString> = self.rows.iter().map(|r| r.read(cx).value()).collect();
        self.rows = texts
            .into_iter()
            .map(|text| self.made(text, window, cx))
            .collect();
    }
}

/// Which editor's field of several values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum MultiField {
    ContactEmails,
    ContactPhones,
    ContactAddresses,
    ContactNicknames,
    ContactLinks,
    ContactPronouns,
    ContactSocial,
    ContactUris,
    ContactAltNames,
    ContactCategories,
    ContactLangs,
    ContactKeys,
    ContactFbUrls,
    ContactCalUris,
    ContactCalAdrUris,
    ContactExpertise,
    ContactHobbies,
    ContactInterests,
    ContactDirectories,
    ContactMembers,
    EventGuests,
    EventParticipants,
    EventPlaces,
    EventResources,
    EventLinks,
    EventConcepts,
    EventGroups,
    EventRelations,
    EventData,
    EventNearby,
    TaskTags,
}

impl MultiField {
    /// Its element id (the fields' are `{id}-{i}`).
    pub(super) fn id(self) -> &'static str {
        match self {
            MultiField::ContactEmails => "contact-emails",
            MultiField::ContactPhones => "contact-phones",
            MultiField::ContactAddresses => "contact-addresses",
            MultiField::ContactNicknames => "contact-nicknames",
            MultiField::ContactLinks => "contact-links",
            MultiField::ContactPronouns => "contact-pronouns",
            MultiField::ContactSocial => "contact-social",
            MultiField::ContactUris => "contact-uris",
            MultiField::ContactAltNames => "contact-alt-names",
            MultiField::ContactCategories => "contact-categories",
            MultiField::ContactLangs => "contact-langs",
            MultiField::ContactKeys => "contact-keys",
            MultiField::ContactFbUrls => "contact-fb-urls",
            MultiField::ContactCalUris => "contact-cal-uris",
            MultiField::ContactCalAdrUris => "contact-cal-adr-uris",
            MultiField::ContactExpertise => "contact-expertise",
            MultiField::ContactHobbies => "contact-hobbies",
            MultiField::ContactInterests => "contact-interests",
            MultiField::ContactDirectories => "contact-directories",
            MultiField::ContactMembers => "contact-members",
            MultiField::EventGuests => "event-guests",
            MultiField::EventParticipants => "event-participants",
            MultiField::EventPlaces => "event-places",
            MultiField::EventResources => "event-resources",
            MultiField::EventLinks => "event-links",
            MultiField::EventConcepts => "event-concepts",
            MultiField::EventGroups => "event-groups",
            MultiField::EventRelations => "event-relations",
            MultiField::EventData => "event-data",
            MultiField::EventNearby => "event-nearby",
            MultiField::TaskTags => "task-tags",
        }
    }

    /// What its button adding a field says.
    fn add_label(self) -> &'static str {
        match self {
            MultiField::ContactEmails => t!("multi-input-add-email"),
            MultiField::ContactPhones => t!("multi-input-add-phone"),
            MultiField::ContactAddresses => t!("multi-input-add-address"),
            MultiField::ContactNicknames => t!("multi-input-add-nickname"),
            MultiField::ContactLinks => t!("multi-input-add-link"),
            MultiField::ContactPronouns => t!("multi-input-add-pronouns"),
            MultiField::ContactSocial => t!("multi-input-add-profile"),
            MultiField::ContactUris => t!("multi-input-add-contact-form"),
            MultiField::ContactAltNames => t!("multi-input-add-alt-name"),
            MultiField::ContactCategories => t!("multi-input-add-category"),
            MultiField::ContactLangs => t!("multi-input-add-language"),
            MultiField::ContactKeys => t!("multi-input-add-key"),
            MultiField::ContactFbUrls => t!("multi-input-add-address"),
            MultiField::ContactCalUris => t!("multi-input-add-address"),
            MultiField::ContactCalAdrUris => t!("multi-input-add-address"),
            MultiField::ContactExpertise => t!("multi-input-add-expertise"),
            MultiField::ContactHobbies => t!("multi-input-add-hobby"),
            MultiField::ContactInterests => t!("multi-input-add-interest"),
            MultiField::ContactDirectories => t!("multi-input-add-address"),
            MultiField::ContactMembers => t!("multi-input-add-member"),
            MultiField::EventGuests => t!("multi-input-add-guest"),
            MultiField::EventParticipants => t!("multi-input-add-participant"),
            MultiField::EventPlaces => t!("multi-input-add-place"),
            MultiField::EventResources => t!("multi-input-add-resource"),
            MultiField::EventLinks => t!("multi-input-add-event-link"),
            MultiField::EventConcepts => t!("multi-input-add-concept"),
            MultiField::EventGroups => t!("multi-input-add-group"),
            MultiField::EventRelations => t!("multi-input-add-relation"),
            MultiField::EventData => t!("multi-input-add-data"),
            MultiField::EventNearby => t!("multi-input-add-nearby"),
            MultiField::TaskTags => t!("multi-input-add-tag"),
        }
    }
}

impl MailApp {
    pub(super) fn multi(&self, field: MultiField) -> &MultiInput {
        match field {
            MultiField::ContactEmails => &self.contact_emails,
            MultiField::ContactPhones => &self.contact_phones,
            MultiField::ContactAddresses => &self.contact_addresses,
            MultiField::ContactNicknames => &self.contact_nicknames,
            MultiField::ContactLinks => &self.contact_links,
            MultiField::ContactPronouns => &self.contact_pronouns,
            MultiField::ContactSocial => &self.contact_social,
            MultiField::ContactUris => &self.contact_uris,
            MultiField::ContactAltNames => &self.contact_extras.alt_names,
            MultiField::ContactCategories => &self.contact_extras.categories,
            MultiField::ContactLangs => &self.contact_extras.langs,
            MultiField::ContactKeys => &self.contact_extras.keys,
            MultiField::ContactFbUrls => &self.contact_extras.fb_urls,
            MultiField::ContactCalUris => &self.contact_extras.cal_uris,
            MultiField::ContactCalAdrUris => &self.contact_extras.cal_adr_uris,
            MultiField::ContactExpertise => &self.contact_extras.expertise,
            MultiField::ContactHobbies => &self.contact_extras.hobbies,
            MultiField::ContactInterests => &self.contact_extras.interests,
            MultiField::ContactDirectories => &self.contact_extras.directories,
            MultiField::ContactMembers => &self.contact_members,
            MultiField::EventGuests => &self.event_guests,
            MultiField::EventParticipants => &self.event_extras.participants,
            MultiField::EventPlaces => &self.event_extras.places,
            MultiField::EventResources => &self.event_extras.resources,
            MultiField::EventLinks => &self.event_extras.links,
            MultiField::EventConcepts => &self.event_extras.concepts,
            MultiField::EventGroups => &self.event_extras.groups,
            MultiField::EventRelations => &self.event_extras.relations,
            MultiField::EventData => &self.event_extras.data,
            MultiField::EventNearby => &self.event_extras.nearby,
            MultiField::TaskTags => &self.tasks.tags,
        }
    }

    pub(super) fn multi_mut(&mut self, field: MultiField) -> &mut MultiInput {
        match field {
            MultiField::ContactEmails => &mut self.contact_emails,
            MultiField::ContactPhones => &mut self.contact_phones,
            MultiField::ContactAddresses => &mut self.contact_addresses,
            MultiField::ContactNicknames => &mut self.contact_nicknames,
            MultiField::ContactLinks => &mut self.contact_links,
            MultiField::ContactPronouns => &mut self.contact_pronouns,
            MultiField::ContactSocial => &mut self.contact_social,
            MultiField::ContactUris => &mut self.contact_uris,
            MultiField::ContactAltNames => &mut self.contact_extras.alt_names,
            MultiField::ContactCategories => &mut self.contact_extras.categories,
            MultiField::ContactLangs => &mut self.contact_extras.langs,
            MultiField::ContactKeys => &mut self.contact_extras.keys,
            MultiField::ContactFbUrls => &mut self.contact_extras.fb_urls,
            MultiField::ContactCalUris => &mut self.contact_extras.cal_uris,
            MultiField::ContactCalAdrUris => &mut self.contact_extras.cal_adr_uris,
            MultiField::ContactExpertise => &mut self.contact_extras.expertise,
            MultiField::ContactHobbies => &mut self.contact_extras.hobbies,
            MultiField::ContactInterests => &mut self.contact_extras.interests,
            MultiField::ContactDirectories => &mut self.contact_extras.directories,
            MultiField::ContactMembers => &mut self.contact_members,
            MultiField::EventGuests => &mut self.event_guests,
            MultiField::EventParticipants => &mut self.event_extras.participants,
            MultiField::EventPlaces => &mut self.event_extras.places,
            MultiField::EventResources => &mut self.event_extras.resources,
            MultiField::EventLinks => &mut self.event_extras.links,
            MultiField::EventConcepts => &mut self.event_extras.concepts,
            MultiField::EventGroups => &mut self.event_extras.groups,
            MultiField::EventRelations => &mut self.event_extras.relations,
            MultiField::EventData => &mut self.event_extras.data,
            MultiField::EventNearby => &mut self.event_extras.nearby,
            MultiField::TaskTags => &mut self.tasks.tags,
        }
    }

    /// Adds a field to `field`, ready to type in.
    pub(super) fn add_row(&mut self, field: MultiField, w: &mut Window, cx: &mut Context<Self>) {
        let row = self.multi_mut(field).add(w, cx);
        row.update(cx, |i, cx| i.focus(w, cx));
    }

    pub(super) fn remove_row(
        &mut self,
        field: MultiField,
        i: usize,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.multi_mut(field).remove(i, w, cx);
    }

    /// `field` with its `label`: its fields, each with a button removing
    /// it (or, alone, emptying it), and a button adding another.
    pub(super) fn multi_field(
        &self,
        which: MultiField,
        label: &str,
        busy: bool,
        cx: &Context<Self>,
    ) -> Div {
        let c = self.colors();
        let id = which.id();
        let multi = self.multi(which);
        let only = multi.rows().len() == 1;
        let mut rows = div()
            .id(id)
            .debug_selector(move || id.into())
            .role(Role::Group)
            .aria_label(label.to_owned())
            .flex()
            .flex_col()
            .gap_2();
        for (i, row) in multi.rows().iter().enumerate() {
            let empty = row.read(cx).value().trim().is_empty();
            let remove = (!only || !empty).then(|| {
                self.icon_action(
                    format!("{id}-remove-{i}"),
                    t!("multi-input-remove"),
                    "minus",
                    Action::Items(ItemAction::RemoveRow(which, i)),
                    cx,
                )
            });
            rows = rows.child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(
                        div()
                            .id(SharedString::from(format!("{id}-{i}")))
                            .debug_selector(move || format!("{id}-{i}"))
                            .flex_1()
                            .min_w_0()
                            .child(field(Input::new(row), c, busy)),
                    )
                    // The same room with or without the button, so the
                    // fields line up.
                    .child(
                        div()
                            .w(px(if self.mobile.on {
                                super::mobile::TOUCH
                            } else {
                                30.
                            }))
                            .flex_shrink_0()
                            .children(remove),
                    ),
            );
        }
        let add_id = format!("{id}-add");
        let add = div()
            .id(SharedString::from(add_id.clone()))
            .debug_selector(move || add_id.clone())
            .role(Role::Button)
            .aria_label(which.add_label())
            .self_start()
            .h(px(if self.mobile.on {
                super::mobile::TOUCH
            } else {
                26.
            }))
            .px_1()
            .flex()
            .items_center()
            .gap_1()
            .rounded(px(radius_sm()))
            .cursor_pointer()
            .text_size(c.ts(12.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgb(c.accent))
            .hover(move |s| s.bg(rgb(c.soft)))
            .child(icon_el("plus", 13., c.accent))
            .child(which.add_label())
            .on_click(cx.listener(move |this, _, w, cx| {
                this.handle(Action::Items(ItemAction::AddRow(which)), w, cx)
            }));
        div()
            .flex_1()
            .min_w(px(200.))
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .text_size(c.ts(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(c.muted))
                    .child(label.to_owned()),
            )
            .child(rows)
            .child(add)
    }
}
