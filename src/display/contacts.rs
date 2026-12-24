//! Contacts: the address book the composer suggests from, as a view of its
//! own (from the sidebar), with its settings in Settings → Contacts. A
//! CardDAV server (Fastmail, iCloud, Nextcloud, Radicale…) is read from, and
//! vCard files can be imported and the whole book exported.
use super::item_editors::{ContactPgpChoice, ItemAction, ItemForm, ItemKind, ItemMark};
use super::multi_input::MultiField;
use super::*;

#[path = "ldap_password.rs"]
pub(super) mod ldap_password;

/// The widest the Contacts view's list grows: its people are edited in a
/// panel or a window, not beside it.
const CONTACTS_WIDTH: f32 = 760.;

/// The grammatical genders a card can name (GRAMGENDER, RFC 9554 §3.2).
const GRAMMATICAL_GENDERS: [&str; 6] = [
    "animate",
    "common",
    "feminine",
    "inanimate",
    "masculine",
    "neuter",
];

/// A social profile as written in the editor: "service: profile", or the
/// profile alone.
pub(super) fn write_social(service: &str, profile: &str) -> String {
    if service.is_empty() {
        profile.to_owned()
    } else {
        format!("{service}: {profile}")
    }
}

/// A social profile written as `write_social` writes it: (service,
/// profile). A URI alone (`https://…`) has no service; `Service: name`
/// does.
pub(super) fn read_social(line: &str) -> Option<(String, String)> {
    let line = line.trim();
    if line.is_empty() {
        return None;
    }
    match line.split_once(':') {
        // A URI's scheme isn't a service: `https://…`, `xmpp:…`.
        Some((service, rest))
            if !rest.starts_with("//")
                && rest.starts_with(' ')
                && !service.trim().is_empty()
                && !rest.trim().is_empty() =>
        {
            Some((service.trim().to_owned(), rest.trim().to_owned()))
        }
        _ => Some((String::new(), line.to_owned())),
    }
}

/// Every contacts source's cards, each with its source's id, as the view
/// shows them: without their vCards (see `MailApp::contact_cards`).
pub(super) type SourcedCards = std::rc::Rc<Vec<(String, crate::sync::carddav::Card)>>;

impl MailApp {
    /// The Contacts view: who's in the address book, found by typing, and
    /// the one being added or edited, beside the list on a wide window and
    /// above it on a narrow one. The address books' settings are behind
    /// the header's gear.
    pub(super) fn contacts_page(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let heading = |text: &str| {
            div()
                .id("contacts-heading")
                .role(Role::Heading)
                .text_size(c.ts(22.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(text.to_owned())
        };
        if self.cal.manage {
            return self.view_settings_page(
                (
                    "contacts-manage-done",
                    t!("contacts-contacts"),
                    Action::Calendar(super::calendar_views::CalAction::Manage(false)),
                ),
                ("contacts-heading", t!("contacts-contacts-settings")),
                self.contacts_settings_page(cx),
                cx,
            );
        }
        // The workspace's address books, or the one chosen.
        let all = self.contact_cards();
        let (cards, labels, filter) = self.contacts_by_book(&all, cx);
        let count = crate::manage::backend::contacts::people(cards.iter().copied()).len();
        let header = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x_3()
            .gap_y_2()
            .child(
                div()
                    .flex_1()
                    .min_w(px(200.))
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(heading(t!("contacts-contacts")))
                    .child(
                        div()
                            .id("contacts-summary")
                            .debug_selector(|| "contacts-summary".into())
                            .text_size(c.ts(12.5))
                            .text_color(rgb(c.muted))
                            .child(t!(
                                "contacts-in-your-address-book-the-composer",
                                count = count
                            )),
                    ),
            )
            .child(self.icon_action(
                "contacts-manage",
                t!("contacts-contacts-settings"),
                "settings",
                Action::Calendar(super::calendar_views::CalAction::Manage(true)),
                cx,
            ))
            .when(self.contact_editing.is_none(), |d| {
                d.child(self.button(
                    "contact-new",
                    t!("contacts-new-contact-2"),
                    "plus",
                    Action::NewContact,
                    true,
                    cx,
                ))
            });
        // An editor shows what went wrong saving itself.
        let error = self
            .contacts_error
            .clone()
            .filter(|_| !self.item_editing(ItemKind::Contact))
            .map(|e| {
                div()
                    .id("contacts-view-error")
                    .px_3()
                    .py_2()
                    .rounded(px(radius_md()))
                    .bg(rgb(c.soft))
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.danger))
                    .child(e)
            });
        div()
            .w_full()
            .max_w(px(CONTACTS_WIDTH))
            .flex()
            .flex_col()
            .gap_5()
            .child(header)
            .children(error)
            .child(self.contacts_tabs(cx))
            .children(filter.filter(|_| {
                self.crm.company.is_none()
                    && self.crm.tab != super::relationships::ContactsTab::KeepInTouch
            }))
            .child(
                self.crm_page(&cards, cx)
                    .unwrap_or_else(|| self.people_list(&cards, &labels, cx)),
            )
            .into_any_element()
    }

    /// The address books' settings: the CardDAV server, other accounts'
    /// address books, and vCard files. Settings → Contacts, and the
    /// Contacts view's gear.
    pub(super) fn contacts_settings_page(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        // The cards as drawn (cached), not read again from the store.
        let workspace = self.workspace().filter(|w| w.contacts.is_some());
        let local_cards = self.contact_cards().iter().any(|(source, card)| {
            workspace.is_none_or(|w| w.shows_contacts(source))
                && !crate::manage::backend::contacts::from_server(card)
        });
        let server = self.backend.primary_contacts_server();
        let first = server.is_some();
        let busy = self.contacts_busy;
        let labelled = |text: &'static str, id: &'static str, input: &Entity<InputState>| {
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .text_size(c.ts(12.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(c.muted))
                        .child(text),
                )
                .child(div().id(id).child(field(Input::new(input), c, busy)))
        };
        let server_rows = if let Some(server) = server {
            let synced = self
                .backend
                .contacts_synced()
                .and_then(|t| chrono::DateTime::from_timestamp(t, 0))
                .map(|t| {
                    t.with_timezone(&chrono::Local)
                        .local(t!("dates-month-day-time"))
                })
                .unwrap_or_else(|| t!("contacts-never").to_owned());
            let account = self
                .backend
                .contacts_mail_account()
                .filter(|_| server.jmap_account.is_empty())
                .and_then(|id| self.accounts.iter().find(|a| a.id == id));
            let directory = server.ldap.clone();
            Rows::new()
                .row(
                    self.setting_row(
                        &server.url,
                        &t!(
                            "contacts-signed-in-as-read-read-again",
                            how = if account.is_some() {
                                "account"
                            } else if directory.as_ref().is_some_and(|d| d.kerberos) {
                                "kerberos"
                            } else if server.bearer {
                                "browser"
                            } else if server.user.is_empty() {
                                "anonymous"
                            } else {
                                "password"
                            },
                            user = server.user,
                            email = account.map(|a| a.email.as_str()).unwrap_or_default(),
                            synced = synced
                        ),
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_2()
                            .child(
                                self.button(
                                    "contacts-sync",
                                    if busy {
                                        t!("contacts-reading")
                                    } else {
                                        t!("contacts-read-now")
                                    },
                                    "refresh",
                                    Action::SyncContacts,
                                    false,
                                    cx,
                                )
                                .when(busy, |d| d.opacity(0.6)),
                            )
                            .child(self.button(
                                "contacts-disconnect",
                                t!("contacts-disconnect"),
                                "close",
                                Action::DisconnectContacts,
                                false,
                                cx,
                            )),
                    ),
                )
                // A directory is read-only: no books to make or rename.
                .when_some(directory.as_ref(), |rows, dir| {
                    rows.row(self.ldap_rows("", &server, dir, cx))
                })
                .when_some(self.carddav_directory_row("", &server, cx), |rows, row| {
                    rows.row(row)
                })
                .when(directory.is_none(), |rows| {
                    rows.row(
                        self.setting_row(
                            t!("contacts-new-address-book"),
                            "",
                            div()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap_2()
                                .child(
                                    div()
                                        .id("address-book-name")
                                        .w(px(200.))
                                        .max_w_full()
                                        .child(field(
                                            Input::new(self.collection_name.shown(cx)),
                                            c,
                                            busy,
                                        )),
                                )
                                .child(self.button(
                                    "address-book-create",
                                    t!("contacts-make-address-book"),
                                    "plus",
                                    Action::CreateAddressBook,
                                    false,
                                    cx,
                                )),
                        ),
                    )
                    .row(self.address_books_list(&server, cx))
                })
                // Changes made offline waiting, and what couldn't be done
                // of them.
                .when_some(
                    self.offline_rows(
                        "contacts-offline".into(),
                        self.backend.contacts_changes_waiting(),
                        self.backend.contacts_offline_problems(),
                        self.backend.contacts_queues(),
                        cx,
                    ),
                    |rows, offline| rows.row(offline),
                )
        } else {
            Rows::new().row(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .max_w(px(420.))
                    .child(
                        div()
                            .text_size(c.ts(12.))
                            .text_color(rgb(c.muted))
                            .child(t!("contacts-read-and-edit-your-address-books")),
                    )
                    .children(self.jmap_sources("contacts-jmap", Action::ConnectJmapContacts, cx))
                    .child(labelled(
                        t!("contacts-server"),
                        "contacts-url",
                        self.contacts_url.shown(cx),
                    ))
                    .child(self.ldap_hint())
                    .child(labelled(
                        t!("contacts-user-name"),
                        "contacts-user",
                        self.contacts_user.shown(cx),
                    ))
                    .child(labelled(
                        t!("contacts-password"),
                        "contacts-password",
                        &self.contacts_password,
                    ))
                    .child(labelled(
                        t!("contacts-client-id"),
                        "contacts-client-id",
                        self.contacts_client_id.shown(cx),
                    ))
                    .children(self.contacts_kerberos_switch(cx))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_2()
                            .child(
                                self.button(
                                    "contacts-connect",
                                    if busy {
                                        t!("contacts-connecting")
                                    } else {
                                        t!("contacts-connect")
                                    },
                                    "plus",
                                    Action::ConnectContacts,
                                    true,
                                    cx,
                                )
                                .when(busy, |d| d.opacity(0.6)),
                            )
                            .child(
                                self.button(
                                    "contacts-connect-browser",
                                    t!("contacts-sign-in-with-browser"),
                                    "",
                                    Action::ConnectContactsInBrowser,
                                    false,
                                    cx,
                                )
                                .when(busy, |d| d.opacity(0.6)),
                            ),
                    ),
            )
        };
        let server_rows = server_rows.when_some(self.contacts_error.clone(), |rows, e| {
            rows.row(
                div()
                    .id("contacts-error")
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.danger))
                    .child(e),
            )
        });
        let files = Rows::new().row(
            self.setting_row(
                t!("contacts-vcard-files"),
                t!("contacts-files-hint"),
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .child(self.button(
                        "contacts-import",
                        t!("contacts-import"),
                        "upload",
                        Action::ImportContacts,
                        false,
                        cx,
                    ))
                    .child(self.button(
                        "contacts-export",
                        t!("contacts-export"),
                        "download",
                        Action::ExportContacts,
                        false,
                        cx,
                    ))
                    .child(self.button(
                        "contacts-export-csv",
                        t!("contacts-export-csv"),
                        "download",
                        Action::ExportContactsCsv,
                        false,
                        cx,
                    ))
                    .child(self.button(
                        "contacts-export-ldif",
                        t!("contacts-export-ldif"),
                        "download",
                        Action::ExportContactsLdif,
                        false,
                        cx,
                    ))
                    .child(self.button(
                        "contacts-export-vcard21",
                        t!("contacts-export-vcard21"),
                        "download",
                        Action::ExportContactsVcard21,
                        false,
                        cx,
                    ))
                    .when(local_cards, |d| {
                        d.child(self.button(
                            "contacts-clear",
                            t!("contacts-remove-those-on-this-computer"),
                            "trash",
                            Action::ClearImportedContacts,
                            false,
                            cx,
                        ))
                    }),
            ),
        );
        self.settings_column()
            .child(self.settings_group(t!("contacts-contacts-server-carddav"), server_rows))
            .when(first || !self.backend.contacts_sources().is_empty(), |d| {
                d.child(self.contacts_sources_group(first, cx))
            })
            .children(
                self.source_certificates_group(
                    crate::manage::backend::pim_sources::Pim::Contacts,
                    cx,
                ),
            )
            .child(self.settings_group(t!("contacts-files"), files))
            .child(self.settings_group(t!("contacts-duplicates"), self.duplicate_rows(cx)))
            .into_any_element()
    }

    /// Settings → Contacts' Duplicates: finding people kept twice, and
    /// each set found with what it would merge into and a button to.
    fn duplicate_rows(&self, cx: &Context<Self>) -> Rows {
        let c = self.colors();
        let found = self.contact_duplicates.as_deref();
        let control = div()
            .flex()
            .flex_wrap()
            .gap_2()
            .child(self.button(
                "contacts-find-duplicates",
                t!("contacts-find-duplicates"),
                "people",
                Action::FindDuplicateContacts,
                false,
                cx,
            ))
            .when(found.is_some_and(|f| f.len() > 1), |d| {
                d.child(self.button(
                    "contacts-merge-all",
                    t!("contacts-merge-all"),
                    "",
                    Self::ask(
                        t!("contacts-merge-all-title"),
                        t!("contacts-merge-all-body", n = found.map_or(0, <[_]>::len)),
                        t!("contacts-merge-all"),
                        Action::MergeAllDuplicates,
                    ),
                    false,
                    cx,
                ))
            })
            .when(found.is_some(), |d| {
                d.child(self.button(
                    "contacts-duplicates-close",
                    t!("contacts-duplicates-close"),
                    "",
                    Action::CloseDuplicates,
                    false,
                    cx,
                ))
            });
        let caption = match found {
            None => t!("contacts-duplicates-hint").to_owned(),
            Some([]) => t!("contacts-no-duplicates").to_owned(),
            Some(sets) => t!("contacts-duplicates-found", n = sets.len()),
        };
        let mut rows =
            Rows::new().row(self.setting_row(t!("contacts-duplicates-title"), &caption, control));
        // A long list is merged a set at a time from its start, or all at once.
        const SHOWN: usize = 50;
        for (i, set) in found.unwrap_or_default().iter().take(SHOWN).enumerate() {
            let uids: Vec<String> = set.iter().map(|card| card.uid.clone()).collect();
            let people = div()
                .flex_1()
                .min_w(px(200.))
                .flex()
                .flex_col()
                .gap(px(2.))
                .children(set.iter().enumerate().map(|(k, card)| {
                    let name = if card.name.is_empty() {
                        card.emails.first().cloned().unwrap_or_default()
                    } else {
                        card.name.clone()
                    };
                    let reach = card
                        .emails
                        .iter()
                        .chain(card.phones.iter())
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(", ");
                    div()
                        .flex()
                        .gap_2()
                        .min_w_0()
                        .text_size(c.ts(12.5))
                        .child(
                            div()
                                .flex_shrink_0()
                                .when(k == 0, |d| d.font_weight(FontWeight::SEMIBOLD))
                                .child(name),
                        )
                        .child(
                            div()
                                .min_w_0()
                                .truncate()
                                .text_color(rgb(c.muted))
                                .child(reach),
                        )
                }));
            rows = rows.row(
                div()
                    .id(SharedString::from(format!("contacts-duplicate-{i}")))
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_3()
                    .child(people)
                    .child(self.button(
                        format!("contacts-merge-{i}"),
                        t!("contacts-merge"),
                        "",
                        Action::MergeContacts(uids),
                        false,
                        cx,
                    )),
            );
        }
        rows
    }

    /// Settings → Contacts: the address books beside the first (other
    /// accounts'), each to read again or remove, and where more are added.
    fn contacts_sources_group(&self, first: bool, cx: &Context<Self>) -> Div {
        let c = self.colors();
        let busy = self.contacts_busy;
        let mut rows = Rows::new();
        for (id, server, synced) in self.backend.contacts_sources() {
            let when = synced
                .and_then(|t| chrono::DateTime::from_timestamp(t, 0))
                .map(|t| {
                    t.with_timezone(&chrono::Local)
                        .local(t!("dates-month-day-time"))
                })
                .unwrap_or_else(|| t!("contacts-never").to_owned());
            let kind = if server.ldap.is_some() {
                "ldap"
            } else if !server.google_account.is_empty() {
                "google"
            } else if !server.proton_account.is_empty() {
                "proton"
            } else if !server.graph_account.is_empty() || !server.ews_account.is_empty() {
                "exchange"
            } else if !server.jmap_account.is_empty() {
                "jmap"
            } else {
                "carddav"
            };
            rows = rows.row(
                self.setting_row(
                    &self.backend.contacts_source_label(&id),
                    &t!("contacts-source-caption", kind = kind, synced = when),
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_2()
                        .child(self.button(
                            SharedString::from(format!("contacts-source-sync-{id}")),
                            t!("contacts-read-now"),
                            "refresh",
                            Action::SyncContactsSource(id.clone()),
                            false,
                            cx,
                        ))
                        .child(self.button(
                            SharedString::from(format!("contacts-source-remove-{id}")),
                            t!("contacts-remove"),
                            "close",
                            Action::RemoveContactsSource(id.clone()),
                            false,
                            cx,
                        )),
                ),
            );
            if let Some(dir) = &server.ldap {
                rows = rows.row(self.ldap_rows(&id, &server, dir, cx));
            }
            if let Some(row) = self.carddav_directory_row(&id, &server, cx) {
                rows = rows.row(row);
            }
        }
        if first {
            let labelled = |text: &'static str, id: &'static str, input: &Entity<InputState>| {
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_size(c.ts(12.))
                            .text_color(rgb(c.muted))
                            .child(text),
                    )
                    .child(div().id(id).child(field(Input::new(input), c, busy)))
            };
            rows = rows.row(
                div()
                    .id("contacts-add-account")
                    .flex()
                    .flex_col()
                    .gap_3()
                    .max_w(px(420.))
                    .child(
                        div()
                            .text_size(c.ts(12.))
                            .text_color(rgb(c.muted))
                            .child(t!("contacts-add-another-account")),
                    )
                    .children(self.jmap_sources(
                        "contacts-add-jmap",
                        Action::ConnectJmapContacts,
                        cx,
                    ))
                    .child(labelled(
                        t!("contacts-server"),
                        "contacts-url",
                        self.contacts_url.shown(cx),
                    ))
                    .child(self.ldap_hint())
                    .child(labelled(
                        t!("contacts-user-name"),
                        "contacts-user",
                        self.contacts_user.shown(cx),
                    ))
                    .child(labelled(
                        t!("contacts-password"),
                        "contacts-password",
                        &self.contacts_password,
                    ))
                    .child(labelled(
                        t!("contacts-client-id"),
                        "contacts-client-id",
                        self.contacts_client_id.shown(cx),
                    ))
                    .children(self.contacts_kerberos_switch(cx))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_2()
                            .child(
                                self.button(
                                    "contacts-connect",
                                    if busy {
                                        t!("contacts-connecting")
                                    } else {
                                        t!("contacts-add-address-books")
                                    },
                                    "plus",
                                    Action::ConnectContacts,
                                    false,
                                    cx,
                                )
                                .when(busy, |d| d.opacity(0.6)),
                            )
                            .child(
                                self.button(
                                    "contacts-connect-browser",
                                    t!("contacts-sign-in-with-browser"),
                                    "",
                                    Action::ConnectContactsInBrowser,
                                    false,
                                    cx,
                                )
                                .when(busy, |d| d.opacity(0.6)),
                            ),
                    ),
            );
        }
        self.settings_group(t!("contacts-more-address-books"), rows)
    }

    /// Handles Contacts settings' actions.
    pub(super) fn contacts_action(
        &mut self,
        action: Action,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            Action::ConnectContacts => {
                let server = crate::sync::carddav::Server {
                    url: self.contacts_url.read(cx).value().trim().to_owned(),
                    user: self.contacts_user.read(cx).value().trim().to_owned(),
                    ..Default::default()
                };
                let password = self.contacts_password.read(cx).value().to_string();
                // Not kept on screen; the keychain has it once it works.
                self.contacts_password
                    .update(cx, |input, cx| input.set_text("", w, cx));
                // With contacts set up already, this server goes beside them.
                let another = self.backend.primary_contacts_server().is_some();
                let kerberos = self.contacts_kerberos;
                self.contacts_run(cx, move |b| {
                    // A directory, signed in to as set.
                    let connect = || {
                        if crate::sync::ldap::is_ldap(&server.url) {
                            b.connect_ldap_contacts(&server.url, &server.user, &password, kerberos)
                        } else {
                            b.connect_contacts(server.clone(), &password)
                        }
                    };
                    let n = if another {
                        b.add_contacts_source(connect)?
                    } else {
                        connect()?
                    };
                    Ok(t!("contacts-read-contacts", n = n))
                });
            }
            Action::ConnectContactsInBrowser => {
                let url = self.contacts_url.read(cx).value().trim().to_owned();
                if url.is_empty() {
                    self.contacts_error = Some(t!("contacts-write-the-servers-address").into());
                    cx.notify();
                    return;
                }
                let user = self.contacts_user.read(cx).value().trim().to_owned();
                let client = self.contacts_client_id.read(cx).value().trim().to_owned();
                let another = self.backend.primary_contacts_server().is_some();
                self.contacts_run(cx, move |b| {
                    let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
                    let n = if another {
                        b.add_contacts_source(|| {
                            b.connect_contacts_in_browser(&url, &user, &client, cancel)
                        })?
                    } else {
                        b.connect_contacts_in_browser(&url, &user, &client, cancel)?
                    };
                    Ok(t!("contacts-read-contacts", n = n))
                });
            }
            Action::SyncContacts => {
                self.contacts_run(cx, |b| {
                    b.sync_contacts()
                        .map(|n| t!("contacts-read-contacts", n = n))
                });
            }
            Action::DisconnectContacts => {
                self.contacts_run(cx, |b| {
                    b.disconnect_contacts()
                        .map(|()| t!("contacts-server-disconnected").into())
                });
            }
            Action::ClearImportedContacts => {
                self.contacts_run(cx, |b| {
                    b.clear_imported_contacts()
                        .map(|()| t!("contacts-imported-removed").into())
                });
            }
            Action::ImportContacts => {
                let picker = cx.prompt_for_paths(PathPromptOptions {
                    files: true,
                    directories: false,
                    multiple: true,
                    prompt: Some(t!("contacts-import-2").into()),
                });
                cx.spawn(async move |this, cx| {
                    if let Ok(Ok(Some(paths))) = picker.await {
                        let _ = this.update(cx, |this, cx| {
                            this.contacts_run(cx, move |b| {
                                b.import_contacts(&paths)
                                    .map(|n| t!("contacts-imported-contacts", n = n))
                            });
                        });
                    }
                })
                .detach();
            }
            Action::ExportContacts
            | Action::ExportContactsCsv
            | Action::ExportContactsLdif
            | Action::ExportContactsVcard21 => {
                use crate::sync::carddav::files::Format;
                let start = self.save_start();
                let name = match action {
                    Action::ExportContactsCsv => t!("contacts-contacts-csv"),
                    Action::ExportContactsLdif => t!("contacts-contacts-ldif"),
                    _ => t!("contacts-contacts-vcf"),
                };
                // vCard 2.1 whatever the file is named; the others by its name.
                let v21 = matches!(action, Action::ExportContactsVcard21);
                self.ask_save_file(start, name, cx, move |this, mut target, cx| {
                    this.contacts_run(cx, move |b| {
                        let n = if v21 {
                            b.export_contacts_as(target.path(), Format::VCard21)?
                        } else {
                            b.export_contacts(target.path())?
                        };
                        target.commit()?;
                        Ok(t!("contacts-exported-contacts", n = n))
                    });
                });
            }
            Action::FindDuplicateContacts => {
                self.task(
                    cx,
                    |b| Ok(b.duplicate_contacts()),
                    |this, found, cx| {
                        match found {
                            Ok(found) => this.contact_duplicates = Some(found),
                            Err(e) => this.contacts_error = Some(format!("{e:#}")),
                        }
                        cx.notify();
                    },
                );
            }
            Action::MergeContacts(uids) => {
                if let Some(sets) = &mut self.contact_duplicates {
                    sets.retain(|set| !set.iter().any(|card| uids.contains(&card.uid)));
                }
                self.contacts_run(cx, move |b| {
                    let kept = b.merge_contacts(&uids)?;
                    Ok(t!("contacts-merged", n = uids.len(), name = kept.name))
                });
            }
            Action::MergeAllDuplicates => {
                let sets: Vec<Vec<String>> = self
                    .contact_duplicates
                    .replace(Vec::new())
                    .unwrap_or_default()
                    .into_iter()
                    .map(|set| set.into_iter().map(|card| card.uid).collect())
                    .collect();
                self.contacts_run(cx, move |b| {
                    for uids in &sets {
                        b.merge_contacts(uids)?;
                    }
                    Ok(t!("contacts-merged-all", n = sets.len()))
                });
            }
            Action::CloseDuplicates => self.contact_duplicates = None,
            Action::ConnectJmapContacts(id) => {
                let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
                    return;
                };
                let another = self.backend.primary_contacts_server().is_some();
                self.contacts_run(cx, move |b| {
                    let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
                    let n = if another {
                        b.add_contacts_source(|| b.use_mail_account_for_contacts(&a, cancel))?
                    } else {
                        b.use_mail_account_for_contacts(&a, cancel)?
                    };
                    Ok(t!("contacts-read-contacts-from", n = n, email = a.email))
                });
            }
            Action::ToggleContactsKerberos => self.contacts_kerberos = !self.contacts_kerberos,
            Action::LdapLive(id, live) => {
                self.contacts_run(cx, move |b| {
                    b.in_contacts_source(&id, || b.set_ldap_live(live))?;
                    Ok(if live {
                        t!("contacts-ldap-live-on")
                    } else {
                        t!("contacts-ldap-live-off")
                    }
                    .to_owned())
                });
            }
            Action::LdapOffline(id, count) => {
                self.contacts_run(cx, move |b| {
                    let n = b.in_contacts_source(&id, || b.set_ldap_offline(count))?;
                    Ok(t!("contacts-read-contacts", n = n))
                });
            }
            Action::SyncContactsSource(id) => {
                self.contacts_run(cx, move |b| {
                    let n = b.in_contacts_source(&id, || b.sync_contacts())?;
                    Ok(t!("contacts-read-contacts", n = n))
                });
            }
            Action::RemoveContactsSource(id) => {
                self.contacts_run(cx, move |b| {
                    b.remove_contacts_source(&id)?;
                    Ok(t!("contacts-address-book-removed").into())
                });
            }
            Action::SearchServerContacts => {
                let text = self.contact_filter.read(cx).value().trim().to_owned();
                self.contacts_run(cx, move |b| {
                    let n = b.search_server_contacts(&text)?;
                    Ok(match n {
                        0 => t!("contacts-the-server-has-no-one-else").to_owned(),
                        1 => t!("contacts-found-1-more-on-the-server").to_owned(),
                        n => t!("contacts-found-more-on-the-server", n = n),
                    })
                });
            }
            Action::ListAddressBooks => {
                if self.contacts_busy {
                    return;
                }
                self.contacts_busy = true;
                // The storage with them; not worth failing the list for.
                self.task(
                    cx,
                    |b| Ok((b.address_books()?, b.contacts_quota().ok().flatten())),
                    |this, result, cx| {
                        this.contacts_busy = false;
                        match result {
                            Ok((books, quota)) => {
                                this.address_books = Some(books);
                                this.contacts_quota = quota;
                            }
                            Err(e) => this.contacts_error = Some(format!("{e:#}")),
                        }
                        cx.notify();
                    },
                );
            }
            Action::RenameAddressBook(href) => {
                let name = self.collection_name.read(cx).value().trim().to_owned();
                if name.is_empty() {
                    self.contacts_error = Some(t!("contacts-write-the-new-name-in-the").into());
                    cx.notify();
                    return;
                }
                self.collection_name
                    .update(w, cx, |i, w, cx| i.set_text("", w, cx));
                if let Some(books) = &mut self.address_books {
                    for b in books.iter_mut().filter(|b| b.0 == href) {
                        b.1 = name.clone();
                    }
                }
                self.contacts_run(cx, move |b| {
                    b.rename_address_book(&href, &name)?;
                    Ok(t!("contacts-renamed-the-address-book", name = name))
                });
            }
            Action::TutaListInvitation(id, accept) => {
                self.contacts_run(cx, move |b| {
                    b.answer_tuta_list_invitation(&id, accept)?;
                    Ok(if accept {
                        t!("contacts-tuta-list-accepted")
                    } else {
                        t!("tuta-calendars-declined")
                    }
                    .to_owned())
                });
                // Read again: the accepted list is one to share on.
                self.address_books = None;
            }
            Action::DeleteAddressBook(href) => {
                if let Some(books) = &mut self.address_books {
                    books.retain(|b| b.0 != href);
                }
                self.contacts_run(cx, move |b| {
                    let joined = b.joined_book(&href);
                    b.delete_address_book(&href)?;
                    Ok(if joined {
                        t!("zero-access-left-book")
                    } else {
                        t!("contacts-deleted-the-address-book")
                    }
                    .into())
                });
            }
            Action::CreateAddressBook => {
                let name = self.collection_name.read(cx).value().trim().to_owned();
                self.collection_name
                    .update(w, cx, |i, w, cx| i.set_text("", w, cx));
                self.contacts_run(cx, move |b| {
                    b.create_address_book(&name)?;
                    Ok(t!("contacts-made-the-address-book", name = name))
                });
            }
            Action::NewContact => self.edit_contact(None, w, cx),
            Action::EditContact(uid) => {
                let card = self.backend.contacts().into_iter().find(|c| c.uid == uid);
                self.edit_contact(card, w, cx);
            }
            Action::CancelContactEdit => self.contact_editing = None,
            Action::SaveContact => {
                let Some(uid) = self.contact_editing.clone() else {
                    return;
                };
                let value =
                    |i: &Entity<InputState>, cx: &Context<Self>| i.read(cx).value().to_string();
                let mut card = self
                    .backend
                    .contacts()
                    .into_iter()
                    .find(|c| !uid.is_empty() && c.uid == uid)
                    .unwrap_or_default();
                crate::sync::carddav::upgrade(&mut card);
                card.name = value(self.contact_name.get(w, cx), cx);
                // A value a field, as written, its labels before it.
                (card.emails, card.email_types) =
                    contact_fields::read_typed_rows(self.contact_emails.values(cx));
                (card.phones, card.phone_types) =
                    contact_fields::read_typed_rows(self.contact_phones.values(cx));
                card.org = value(self.contact_org.get(w, cx), cx).trim().to_owned();
                card.note = value(self.contact_note.get(w, cx), cx).trim().to_owned();
                (card.addresses, card.address_types) =
                    contact_fields::read_typed_rows(self.contact_addresses.values(cx));
                card.birthday = value(self.contact_birthday.get(w, cx), cx)
                    .trim()
                    .to_owned();
                card.title = value(self.contact_title.get(w, cx), cx).trim().to_owned();
                card.nicknames = self.contact_nicknames.values(cx);
                card.anniversary = value(self.contact_anniversary.get(w, cx), cx)
                    .trim()
                    .to_owned();
                // Web pages (http/https) and chat addresses (any other URI).
                let (urls, impps): (Vec<String>, Vec<String>) = self
                    .contact_links
                    .values(cx)
                    .into_iter()
                    .partition(|l| l.starts_with("http://") || l.starts_with("https://"));
                (card.urls, card.impps) = (urls, impps);
                // Grammatical gender: one of RFC 9554 §3.2's, or none.
                let gender = value(self.contact_gender.get(w, cx), cx)
                    .trim()
                    .to_lowercase();
                if !gender.is_empty() && !GRAMMATICAL_GENDERS.contains(&gender.as_str()) {
                    self.contacts_error = Some(t!("contacts-grammatical-gender-is-one-of").into());
                    cx.notify();
                    return;
                }
                card.gram_gender = gender;
                card.pronouns = self.contact_pronouns.values(cx);
                card.language = value(self.contact_language.get(w, cx), cx)
                    .trim()
                    .to_owned();
                card.social = self
                    .contact_social
                    .values(cx)
                    .iter()
                    .filter_map(|s| read_social(s))
                    .collect();
                card.birth_place = value(self.contact_birth_place.get(w, cx), cx)
                    .trim()
                    .to_owned();
                card.death_place = value(self.contact_death_place.get(w, cx), cx)
                    .trim()
                    .to_owned();
                card.death_date = value(self.contact_death_date.get(w, cx), cx)
                    .trim()
                    .to_owned();
                card.contact_uris = self.contact_uris.values(cx);
                if let Err(e) = self.read_contact_extras(&mut card, w, cx) {
                    self.contacts_error = Some(e);
                    cx.notify();
                    return;
                }
                // A group's members, by address: the UIDs of those people,
                // and an address of no one's as a `mailto:` (RFC 6350
                // §6.6.5). Tuta's contact lists hold addresses: each as
                // typed.
                let members = self.contact_members.values(cx);
                let tuta_list = crate::sync::tuta::lists::list_group(&card.href).is_some();
                if !members.is_empty() || card.group {
                    let all = self.backend.contacts();
                    card.group = !members.is_empty() || tuta_list;
                    card.members = members
                        .iter()
                        .filter_map(|m| {
                            let address = crate::sync::tuta::lists::clean_address(m);
                            if tuta_list && let Some(a) = &address {
                                return Some(format!("mailto:{a}"));
                            }
                            all.iter()
                                .find(|c| {
                                    c.emails.iter().any(|e| e.eq_ignore_ascii_case(m))
                                        || c.name.eq_ignore_ascii_case(m)
                                })
                                .map(|c| c.uid.clone())
                                .or_else(|| address.map(|a| format!("mailto:{a}")))
                        })
                        .collect();
                }
                self.contact_editing = None;
                // A new one in the address book chosen.
                let (source, book) = self.item_editors.contact_book.clone();
                let new = uid.is_empty();
                // Written where something was chosen: a card left as it
                // was is saved as it was.
                let pgp = self
                    .item_editors
                    .contact_pgp
                    .take()
                    .and_then(|e| e.for_save(&card.emails));
                self.contacts_run(cx, move |b| {
                    let card = match pgp {
                        Some(pgp) if !card.group => b.with_contact_pgp(card, &pgp)?,
                        _ => card,
                    };
                    let saved = if new {
                        b.save_contact_in(card, &source, &book)
                    } else {
                        b.save_contact(card)
                    };
                    saved.map(|c| t!("contacts-saved", name = c.name))
                });
            }
            Action::RemoveContact(uid) => {
                self.contact_editing = None;
                self.contacts_run(cx, move |b| {
                    b.delete_contact(&uid)
                        .map(|()| t!("contacts-contact-deleted").into())
                });
            }
            _ => {}
        }
    }

    /// Under the server's address: what to write for an LDAP directory.
    fn ldap_hint(&self) -> Stateful<Div> {
        let c = self.colors();
        div()
            .id("contacts-ldap-hint")
            .text_size(c.ts(11.5))
            .text_color(rgb(c.muted))
            .child(t!("contacts-ldap-hint"))
    }

    /// Under the password: sign in to a directory with Kerberos instead.
    /// Not on phones, which have no Kerberos ticket to use.
    fn contacts_kerberos_switch(&self, cx: &Context<Self>) -> Option<Div> {
        (!cfg!(any(target_os = "android", target_os = "ios"))).then(|| {
            self.switch_setting(
                t!("contacts-ldap-kerberos"),
                t!("contacts-ldap-kerberos-hint"),
                "contacts-kerberos".into(),
                self.contacts_kerberos,
                Action::ToggleContactsKerberos,
                cx,
            )
        })
    }

    /// A directory's settings: who it takes the sign-in for, how many of
    /// its people are kept here, whether it's asked as recipients are
    /// typed, and its password.
    fn ldap_rows(
        &self,
        id: &str,
        server: &crate::sync::carddav::Server,
        dir: &crate::sync::ldap::Directory,
        cx: &Context<Self>,
    ) -> Div {
        div()
            .flex()
            .flex_col()
            .gap_3()
            .children(self.ldap_identity(server))
            .child(self.ldap_offline_row(id, dir.offline, cx))
            .child(self.switch_setting(
                t!("contacts-ldap-live"),
                t!("contacts-ldap-live-hint"),
                format!("contacts-ldap-live-{id}"),
                dir.live,
                Action::LdapLive(id.to_owned(), !dir.live),
                cx,
            ))
            .children(self.ldap_password_row(id, server, cx))
    }

    /// A CardDAV server's directories (`carddav::directory`): whether
    /// they're asked as recipients are typed. None without one.
    fn carddav_directory_row(
        &self,
        id: &str,
        server: &crate::sync::carddav::Server,
        cx: &Context<Self>,
    ) -> Option<Div> {
        (server.ldap.is_none() && !server.directories.is_empty()).then(|| {
            let live = !server.directory_quiet;
            self.switch_setting(
                t!("contacts-ldap-live"),
                t!("contacts-ldap-live-hint"),
                format!("contacts-carddav-live-{id}"),
                live,
                Action::LdapLive(id.to_owned(), !live),
                cx,
            )
        })
    }

    /// How many of directory `id`'s people are kept for offline use, as
    /// a choice.
    fn ldap_offline_row(&self, id: &str, offline: u32, cx: &Context<Self>) -> Div {
        let options = [0u32, 1000, 5000, crate::sync::ldap::MAX_OFFLINE]
            .into_iter()
            .map(|n| {
                let label = if n == 0 {
                    t!("contacts-ldap-search-only").to_owned()
                } else {
                    t!("contacts-ldap-people", n = n)
                };
                (label, Action::LdapOffline(id.to_owned(), n), n == offline)
            })
            .collect();
        self.setting(
            t!("contacts-ldap-kept-offline"),
            t!("contacts-ldap-kept-offline-hint"),
            self.segmented(&format!("contacts-ldap-offline-{id}"), options, cx),
        )
    }

    /// The server's address books, with Rename (to the name in the field
    /// above) and Delete; listed when asked.
    fn address_books_list(
        &self,
        server: &crate::sync::carddav::Server,
        cx: &Context<Self>,
    ) -> AnyElement {
        let c = self.colors();
        let Some(books) = &self.address_books else {
            return self
                .setting(
                    t!("contacts-address-books"),
                    t!("contacts-rename-or-delete-the-servers-address"),
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(div().flex().child(self.button(
                            "address-books-list",
                            t!("contacts-show"),
                            "list",
                            Action::ListAddressBooks,
                            false,
                            cx,
                        )))
                        // Waiting for an answer, so not behind Show.
                        .children(self.dav_book_invitations_view(cx)),
                )
                .into_any_element();
        };
        let shares = self.backend.shares_address_books();
        // Tuta shares its contact lists, never its contacts.
        let tuta = !server.tuta_account.is_empty();
        let mut list = div().id("address-books").flex().flex_col().gap_2();
        for (href, name, writable) in books {
            let default = server.book == *href;
            // Someone else's: left, not renamed, deleted or shared on.
            let joined = self.backend.joined_book(href);
            let shares = shares && (!tuta || crate::sync::tuta::lists::list_group(href).is_some());
            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(div().truncate().text_size(c.ts(13.)).child(if default {
                                t!("contacts-new-contacts-go-here", name = name)
                            } else {
                                name.clone()
                            }))
                            // What its owner says it's for (RFC 6352 §6.2.1).
                            .children(
                                server
                                    .books
                                    .get(href)
                                    .map(|l| l.description.as_str())
                                    .filter(|d| !d.is_empty())
                                    .map(|d| {
                                        div()
                                            .id(SharedString::from(format!(
                                                "address-book-description-{href}"
                                            )))
                                            .truncate()
                                            .text_size(c.ts(11.5))
                                            .text_color(rgb(c.muted))
                                            .child(d.to_owned())
                                    }),
                            ),
                    )
                    .when(*writable && shares && !joined, |d| {
                        d.child(self.button(
                            format!("address-book-share-{href}"),
                            t!("sharing-share"),
                            "",
                            Action::OpenSharing(
                                sharing::ShareKind::AddressBook,
                                href.clone(),
                                name.clone(),
                            ),
                            false,
                            cx,
                        ))
                    })
                    .when(joined, |d| {
                        d.child(
                            self.button(
                                format!("address-book-leave-{href}"),
                                t!("calendar-leave"),
                                "",
                                Self::ask(
                                    t!("zero-access-leave-book-title"),
                                    t!("zero-access-leave-book-body", name = Self::named(name)),
                                    t!("calendar-leave"),
                                    Action::DeleteAddressBook(href.clone()),
                                ),
                                false,
                                cx,
                            )
                            .text_color(rgb(c.danger)),
                        )
                    })
                    .when(*writable && !joined, |d| {
                        d.child(self.button(
                            format!("address-book-rename-{href}"),
                            t!("contacts-rename"),
                            "",
                            Action::RenameAddressBook(href.clone()),
                            false,
                            cx,
                        ))
                        .child(
                            self.button(
                                format!("address-book-delete-{href}"),
                                t!("contacts-delete"),
                                "",
                                Self::ask(
                                    t!("contacts-delete-address-book-title"),
                                    t!(
                                        "contacts-delete-address-book-body",
                                        name = Self::named(name)
                                    ),
                                    t!("contacts-delete"),
                                    Action::DeleteAddressBook(href.clone()),
                                ),
                                false,
                                cx,
                            )
                            .text_color(rgb(c.danger)),
                        )
                    }),
            );
            list = list.children(self.sharing_panel(sharing::ShareKind::AddressBook, href, cx));
        }
        if tuta {
            list = list.child(self.tuta_list_invitations_view(cx));
        }
        list = list.children(self.dav_book_invitations_view(cx));
        let storage = self.contacts_quota.map(|(used, left)| {
            let mb = |b: u64| b as f64 / 1_048_576.0;
            t!(
                "contacts-the-server-keeps-mb-of-yours",
                used = format!("{:.0}", mb(used)),
                left = format!("{:.0}", mb(left))
            )
        });
        self.setting(
            t!("contacts-address-books"),
            &{
                let rename = t!("contacts-rename-uses-the-name-written-in");
                match storage {
                    Some(storage) => crate::i18n::sentences(rename, &storage),
                    None => rename.to_owned(),
                }
            },
            list,
        )
        .into_any_element()
    }
    /// Tuta: what's shared, and the invitations to other people's contact
    /// lists, each to accept or decline.
    fn tuta_list_invitations_view(&self, cx: &Context<Self>) -> Div {
        let c = self.colors();
        let muted = |text: String| {
            div()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(text)
        };
        let mut out = div()
            .flex()
            .flex_col()
            .gap_2()
            .child(muted(t!("contacts-tuta-shares-lists").to_owned()));
        let invitations = self.backend.tuta_list_invitations();
        if invitations.is_empty() {
            return out;
        }
        out = out.child(
            div()
                .text_size(c.ts(13.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(t!("contacts-tuta-list-invitations")),
        );
        for (i, inv) in invitations.into_iter().enumerate() {
            out = out.child(
                div()
                    .id(SharedString::from(format!("tuta-list-invitation-{i}")))
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(div().text_size(c.ts(13.)).child(t!(
                        "tuta-calendars-invitation",
                        name = inv.name.clone(),
                        from = inv.from.clone()
                    )))
                    .when(inv.address != inv.from, |d| {
                        d.child(muted(inv.address.clone()))
                    })
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_2()
                            .child(muted(t!(
                                "tuta-calendars-invitation-access",
                                access = sharing::access_label(inv.access)
                            )))
                            .child(self.button(
                                format!("tuta-list-accept-{i}"),
                                t!("tuta-calendars-accept"),
                                "check",
                                Action::TutaListInvitation(inv.id.clone(), true),
                                false,
                                cx,
                            ))
                            .child(self.button(
                                format!("tuta-list-decline-{i}"),
                                t!("tuta-calendars-decline"),
                                "",
                                Action::TutaListInvitation(inv.id.clone(), false),
                                false,
                                cx,
                            )),
                    ),
            );
        }
        out
    }
    pub(super) fn contacts_run(
        &mut self,
        cx: &mut Context<Self>,
        job: impl FnOnce(Arc<Backend>) -> anyhow::Result<String> + Send + 'static,
    ) {
        if self.contacts_busy {
            return;
        }
        self.contacts_busy = true;
        self.contacts_error = None;
        self.task(cx, job, |this, result, cx| {
            this.contacts_busy = false;
            // Suggestions are gathered again with the new address book.
            this.contacts_cache.borrow_mut().take();
            this.watch_directories();
            match result {
                Ok(done) => this.notice(done, false, cx),
                Err(e) => this.contacts_error = Some(format!("{e:#}")),
            }
        });
    }

    /// Reads the address book from its server once at startup, quietly.
    pub(super) fn sync_contacts_at_start(&mut self, cx: &mut Context<Self>) {
        if self.backend.contacts_server().is_none() {
            return;
        }
        self.task(
            cx,
            |b| b.sync_contacts(),
            |this, result, _| {
                if result.is_ok() {
                    this.contacts_cache.borrow_mut().take();
                }
            },
        );
    }

    pub(super) fn edit_contact(
        &mut self,
        card: Option<crate::sync::carddav::Card>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut card = card.unwrap_or_default();
        crate::sync::carddav::upgrade(&mut card);
        for (input, text) in [
            (&self.contact_name, card.name.clone()),
            (&self.contact_org, card.org.clone()),
            (&self.contact_note, card.note.clone()),
            (&self.contact_birthday, card.birthday.clone()),
            (&self.contact_title, card.title.clone()),
            (&self.contact_anniversary, card.anniversary.clone()),
            (&self.contact_gender, card.gram_gender.clone()),
            (&self.contact_language, card.language.clone()),
            (&self.contact_birth_place, card.birth_place.clone()),
            (&self.contact_death_place, card.death_place.clone()),
            (&self.contact_death_date, card.death_date.clone()),
        ] {
            input.update(w, cx, |i, w, cx| i.set_text(text, w, cx));
        }
        // A field a value.
        let members: Vec<String> = {
            let all = self.backend.contacts();
            card.members
                .iter()
                .filter_map(|uid| {
                    let Some(c) = all.iter().find(|c| &c.uid == uid) else {
                        return uid
                            .get(..7)
                            .filter(|p| p.eq_ignore_ascii_case("mailto:"))
                            .map(|_| uid[7..].to_owned());
                    };
                    c.emails.first().cloned().or_else(|| Some(c.name.clone()))
                })
                .collect()
        };
        let social = card
            .social
            .iter()
            .map(|(service, profile)| write_social(service, profile));
        let links = card.urls.iter().chain(&card.impps).cloned();
        let emails = card
            .emails
            .iter()
            .map(|e| contact_fields::write_labelled(card.email_types_of(e), e));
        self.contact_emails.set_values(emails, w, cx);
        let phones = card
            .phones
            .iter()
            .map(|p| contact_fields::write_labelled(card.phone_types_of(p), p));
        self.contact_phones.set_values(phones, w, cx);
        let addresses = card
            .addresses
            .iter()
            .map(|a| contact_fields::write_labelled(card.address_types_of(a), a));
        self.contact_addresses.set_values(addresses, w, cx);
        self.show_contact_extras(&card, w, cx);
        self.contact_nicknames
            .set_values(card.nicknames.clone(), w, cx);
        self.contact_links.set_values(links, w, cx);
        self.contact_pronouns
            .set_values(card.pronouns.clone(), w, cx);
        self.contact_social.set_values(social, w, cx);
        self.contact_uris
            .set_values(card.contact_uris.clone(), w, cx);
        self.contact_members.set_values(members, w, cx);
        if card.uid.is_empty() {
            self.item_editors.contact_book = self.backend.default_address_book();
        }
        self.item_editors.contact_pgp = self
            .backend
            .proton_contact_pgp(&card, &self.item_editors.contact_book.1);
        self.contacts_error = None;
        self.contact_editing = Some(card.uid);
    }

    /// A Proton contact's sending preferences: whether mail to them is
    /// encrypted and signed, and how, when it goes through Proton.
    fn contact_pgp_rows(&self, cx: &Context<Self>) -> Option<Stateful<Div>> {
        use crate::sync::proton::contact_pgp::{Mime, Scheme};
        let edit = self.item_editors.contact_pgp.as_ref()?;
        let pgp = edit.shown();
        let c = self.colors();
        let pick = |choice: ContactPgpChoice| Action::Items(ItemAction::ContactPgp(choice));
        let three = |id: &str,
                     current: Option<bool>,
                     on: &str,
                     off: &str,
                     make: fn(Option<bool>) -> ContactPgpChoice| {
            self.segmented(
                id,
                [
                    (t!("contacts-pgp-default"), None),
                    (on, Some(true)),
                    (off, Some(false)),
                ]
                .into_iter()
                .map(|(label, v)| (label.to_owned(), pick(make(v)), current == v))
                .collect(),
                cx,
            )
            .w_auto()
        };
        let schemes = self
            .segmented(
                "contact-pgp-scheme",
                [
                    (t!("contacts-pgp-default"), None),
                    (t!("contacts-pgp-mime"), Some(Scheme::Mime)),
                    (t!("contacts-pgp-inline"), Some(Scheme::Inline)),
                ]
                .into_iter()
                .map(|(label, v)| {
                    (
                        label.to_owned(),
                        pick(ContactPgpChoice::Scheme(v)),
                        pgp.scheme == v,
                    )
                })
                .collect(),
                cx,
            )
            .w_auto();
        let mimes = self
            .segmented(
                "contact-pgp-mime",
                [
                    (t!("contacts-pgp-default"), None),
                    (t!("contacts-pgp-plain"), Some(Mime::Plain)),
                    (t!("contacts-pgp-html"), Some(Mime::Html)),
                ]
                .into_iter()
                .map(|(label, v)| {
                    (
                        label.to_owned(),
                        pick(ContactPgpChoice::Mime(v)),
                        pgp.mime == v,
                    )
                })
                .collect(),
                cx,
            )
            .w_auto();
        // Each address apart, where there are several.
        let addresses = (edit.each.len() > 1).then(|| {
            let options = std::iter::once((t!("contacts-pgp-all").to_owned(), None))
                .chain(
                    edit.each
                        .iter()
                        .enumerate()
                        .map(|(i, (email, _))| (email.clone(), Some(i))),
                )
                .map(|(label, i)| (label, pick(ContactPgpChoice::Address(i)), edit.chosen == i))
                .collect();
            self.setting(
                t!("contacts-pgp-for"),
                "",
                self.dropdown("contact-pgp-address", options, cx),
            )
        });
        let note = if pgp.pinned > 0 {
            t!("contacts-pgp-pinned")
        } else {
            t!("contacts-pgp-pins")
        };
        Some(
            div()
                .id("contact-pgp")
                .debug_selector(|| "contact-pgp".into())
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .text_size(c.ts(12.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(c.muted))
                        .child(t!("contacts-pgp")),
                )
                .children(addresses)
                .child(self.setting(
                    t!("contacts-pgp-encrypt"),
                    note,
                    three(
                        "contact-pgp-encrypt",
                        pgp.encrypt,
                        t!("contacts-pgp-always"),
                        t!("contacts-pgp-never"),
                        ContactPgpChoice::Encrypt,
                    ),
                ))
                .child(self.setting(
                    t!("contacts-pgp-sign"),
                    "",
                    three(
                        "contact-pgp-sign",
                        pgp.sign,
                        t!("contacts-pgp-always"),
                        t!("contacts-pgp-never"),
                        ContactPgpChoice::Sign,
                    ),
                ))
                .child(self.setting(t!("contacts-pgp-scheme"), "", schemes))
                .child(self.setting(
                    t!("contacts-pgp-mime-type"),
                    t!("contacts-pgp-mime-type-caption"),
                    mimes,
                )),
        )
    }

    /// The contact being added or edited, for its frame
    /// (`item_editors.rs`) to show.
    pub(super) fn contact_editor(&self, cx: &Context<Self>) -> Option<ItemForm> {
        let c = self.colors();
        let busy = self.contacts_busy;
        let uid = self.contact_editing.as_ref()?;
        let labelled = |text: &'static str, id: &'static str, input: &Entity<InputState>| {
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
                        .child(text),
                )
                .child(div().id(id).debug_selector(move || id.into()).child(field(
                    Input::new(input),
                    c,
                    busy,
                )))
        };
        // Two short fields side by side, one under the other when narrow.
        let pair = |a: Div, b: Div| div().flex().flex_wrap().gap_4().child(a).child(b);
        let name = Self::value(&self.contact_name, cx);
        let title = if uid.is_empty() {
            t!("contacts-new-contact-2").to_owned()
        } else if name.trim().is_empty() {
            t!("contacts-edit-contact-2").to_owned()
        } else {
            name.trim().to_owned()
        };
        let mark = if uid.is_empty() || name.trim().is_empty() {
            ItemMark::Icon("contact")
        } else {
            ItemMark::Person(name.clone())
        };
        // Fields of several values each take the width, as they grow.
        let multi = |f: MultiField, label: &str| self.multi_field(f, label, busy, cx);
        let fields = div()
            .flex()
            .flex_col()
            .gap_4()
            .children(self.item_lock_note(super::event_server::Editor::Contact))
            // The contact's server's other address books: shown in, or
            // copied to.
            .children(self.item_server_rows(super::event_server::Editor::Contact, cx))
            .child(labelled(
                t!("contacts-name"),
                "contact-name",
                self.contact_name.shown(cx),
            ))
            .child(multi(MultiField::ContactAltNames, t!("contacts-alt-names")))
            .children(self.contact_book_row(uid, cx))
            .child(multi(
                MultiField::ContactEmails,
                t!("contacts-email-addresses"),
            ))
            .children(self.contact_pgp_rows(cx))
            .children(self.contact_crm_rows(uid, cx))
            .child(multi(
                MultiField::ContactPhones,
                t!("contacts-phone-numbers"),
            ))
            .child(
                div()
                    .text_size(c.ts(11.5))
                    .text_color(rgb(c.muted))
                    .child(t!("contacts-labels-hint")),
            )
            .child(pair(
                labelled(
                    t!("contacts-organization"),
                    "contact-org",
                    self.contact_org.shown(cx),
                ),
                labelled(
                    t!("contacts-job-title"),
                    "contact-title",
                    self.contact_title.shown(cx),
                ),
            ))
            .child(multi(
                MultiField::ContactAddresses,
                t!("contacts-postal-addresses"),
            ))
            .child(pair(
                labelled(
                    t!("contacts-birthday"),
                    "contact-birthday",
                    self.contact_birthday.shown(cx),
                ),
                labelled(
                    t!("contacts-anniversary"),
                    "contact-anniversary",
                    self.contact_anniversary.shown(cx),
                ),
            ))
            .child(multi(MultiField::ContactLinks, t!("contacts-web-and-chat")))
            .child(multi(
                MultiField::ContactSocial,
                t!("contacts-social-profiles"),
            ))
            .child(multi(
                MultiField::ContactNicknames,
                t!("contacts-nicknames"),
            ))
            .child(multi(MultiField::ContactPronouns, t!("contacts-pronouns")))
            .child(pair(
                labelled(
                    t!("contacts-grammatical-gender"),
                    "contact-gender",
                    self.contact_gender.shown(cx),
                ),
                labelled(
                    t!("contacts-language"),
                    "contact-language",
                    self.contact_language.shown(cx),
                ),
            ))
            .child(multi(MultiField::ContactUris, t!("contacts-contact-uris")))
            .child(pair(
                labelled(
                    t!("contacts-birthplace"),
                    "contact-birth-place",
                    self.contact_birth_place.shown(cx),
                ),
                labelled(
                    t!("contacts-place-of-death"),
                    "contact-death-place",
                    self.contact_death_place.shown(cx),
                ),
            ))
            .child(labelled(
                t!("contacts-date-of-death"),
                "contact-death-date",
                self.contact_death_date.shown(cx),
            ))
            .child(self.contact_extras_rows(busy, cx))
            .child(labelled(
                t!("contacts-note"),
                "contact-note",
                self.contact_note.shown(cx),
            ))
            .child(multi(
                MultiField::ContactMembers,
                t!("contacts-members-makes-it-a-group"),
            ));
        let footer = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .when(!uid.is_empty(), |d| {
                d.child(
                    self.button(
                        "contact-delete",
                        t!("contacts-delete"),
                        "trash",
                        Self::ask(
                            t!("contacts-delete-contact-title"),
                            t!("contacts-delete-contact-body", name = Self::named(&name)),
                            t!("contacts-delete"),
                            Action::RemoveContact(uid.clone()),
                        ),
                        false,
                        cx,
                    )
                    .text_color(rgb(c.danger)),
                )
            })
            // Where it's kept.
            .child(
                div()
                    .flex_1()
                    .min_w(px(120.))
                    .text_size(c.ts(11.5))
                    .text_color(rgb(c.muted))
                    .child(
                        if self
                            .backend
                            .contacts_server()
                            .is_some_and(|s| s.ldap.is_none())
                        {
                            t!("contacts-saved-to-your-contacts-server")
                        } else {
                            t!("contacts-saved-on-this-computer")
                        },
                    ),
            )
            .child(self.button(
                "contact-cancel",
                t!("contacts-cancel"),
                "",
                Action::CancelContactEdit,
                false,
                cx,
            ))
            .child(self.button(
                "contact-save",
                t!("contacts-save"),
                "check",
                Action::SaveContact,
                true,
                cx,
            ));
        Some(ItemForm {
            id: "contact-editor",
            label: if uid.is_empty() {
                t!("contacts-new-contact")
            } else {
                t!("contacts-edit-contact")
            }
            .to_owned(),
            title,
            mark,
            fields: fields.children(
                (!uid.is_empty())
                    .then(|| {
                        use crate::manage::note_links::Linked;
                        let to: Vec<Linked> = std::iter::once(Linked::Contact(uid.clone()))
                            .chain(
                                self.contact_emails
                                    .values(cx)
                                    .into_iter()
                                    .map(|e| Linked::Address(e.trim().to_lowercase())),
                            )
                            .collect();
                        self.linked_notes(
                            "contact",
                            &to,
                            Some(notes::About::Contact(uid.clone())),
                            cx,
                        )
                    })
                    .flatten(),
            ),
            footer,
            error: self.contacts_error.clone(),
        })
    }

    /// The cards Contacts lists: the workspace's, of the address book
    /// chosen if one is; with each card's book's name (by uid) and the
    /// choice of book, where there's more than one.
    fn contacts_by_book<'a>(
        &self,
        all: &'a [(String, crate::sync::carddav::Card)],
        cx: &Context<Self>,
    ) -> (
        Vec<&'a crate::sync::carddav::Card>,
        HashMap<String, String>,
        Option<AnyElement>,
    ) {
        use crate::manage::backend::Backend;
        let workspace = self.workspace().filter(|w| w.contacts.is_some());
        let shows = |id: &str| workspace.is_none_or(|w| w.shows_contacts(id));
        // Borrowed from the cached cards: the view draws often, and cards
        // carry their vCards and photos.
        let all: Vec<&'a (String, crate::sync::carddav::Card)> =
            all.iter().filter(|(source, _)| shows(source)).collect();
        let mut books: Vec<crate::manage::backend::contacts::AddressBook> = Vec::new();
        for b in self.backend.address_book_list() {
            if !shows(&b.source) {
                continue;
            }
            // A JMAP server's cards don't say which of its books they're
            // in: its books are listed as one, the account.
            if b.href.starts_with("jmap:") {
                if !books.iter().any(|k| k.source == b.source) {
                    books.push(crate::manage::backend::contacts::AddressBook {
                        href: String::new(),
                        name: if b.account.is_empty() {
                            t!("manage-contacts-contacts").into()
                        } else {
                            b.account.clone()
                        },
                        ..b
                    });
                }
                continue;
            }
            books.push(b);
        }
        if books.len() < 2 {
            return (
                all.into_iter().map(|(_, c)| c).collect(),
                HashMap::new(),
                None,
            );
        }
        let accounts = books
            .iter()
            .map(|b| b.account.as_str())
            .collect::<std::collections::BTreeSet<_>>()
            .len();
        let name = |b: &crate::manage::backend::contacts::AddressBook| {
            if accounts > 1 && !b.account.is_empty() {
                format!("{} · {}", b.name, b.account)
            } else {
                b.name.clone()
            }
        };
        // A chosen book no longer there lists every one.
        let chosen = self
            .cal
            .contacts_book
            .clone()
            .filter(|(s, h)| books.iter().any(|b| &b.source == s && &b.href == h));
        let mut labels = HashMap::new();
        let mut cards = Vec::new();
        for (source, card) in all {
            let book = Backend::book_of(&books, source, card);
            if let Some((s, h)) = &chosen
                && book.is_none_or(|b| &b.source != s || &b.href != h)
            {
                continue;
            }
            if let Some(book) = book {
                labels.insert(card.uid.clone(), name(book));
            }
            cards.push(card);
        }
        let mut row = div()
            .id("contacts-books")
            .debug_selector(|| "contacts-books".into())
            .role(Role::Group)
            .aria_label(t!("contacts-address-book"))
            .flex()
            .flex_wrap()
            .gap_2()
            .child(self.choice_chip(
                "contacts-books-all".into(),
                t!("contacts-all-address-books").into(),
                String::new(),
                None,
                chosen.is_none(),
                Action::Calendar(super::calendar_views::CalAction::ContactsBook(None)),
                cx,
            ));
        for (i, b) in books.iter().enumerate() {
            let on = chosen
                .as_ref()
                .is_some_and(|(s, h)| *s == b.source && *h == b.href);
            row = row.child(self.choice_chip(
                format!("contacts-books-{i}"),
                b.name.clone(),
                if accounts > 1 {
                    b.account.clone()
                } else {
                    String::new()
                },
                None,
                on,
                Action::Calendar(super::calendar_views::CalAction::ContactsBook(Some((
                    b.source.clone(),
                    b.href.clone(),
                )))),
                cx,
            ));
        }
        (cards, labels, Some(row.into_any_element()))
    }

    /// Where the contact is kept, where there's more than one address book:
    /// a choice of those that take new contacts for a new one, and the book
    /// it's in for one already kept.
    fn contact_book_row(&self, uid: &str, cx: &Context<Self>) -> Option<AnyElement> {
        let c = self.colors();
        let books = self.backend.address_book_list();
        if books.len() < 2 {
            return None;
        }
        let accounts = books
            .iter()
            .map(|b| b.account.as_str())
            .collect::<std::collections::BTreeSet<_>>()
            .len();
        let label = div()
            .text_size(c.ts(12.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgb(c.muted))
            .child(t!("contacts-address-book"));
        let named = |b: &crate::manage::backend::contacts::AddressBook| {
            if accounts > 1 && !b.account.is_empty() {
                (b.name.clone(), b.account.clone())
            } else {
                (b.name.clone(), String::new())
            }
        };
        if !uid.is_empty() {
            // Kept where it is.
            let (source, card) = self
                .backend
                .contacts_by_source(|_| true)
                .into_iter()
                .find(|(_, card)| card.uid == uid)?;
            let book = crate::manage::backend::Backend::book_of(&books, &source, &card)?;
            let (name, account) = named(book);
            let text = if account.is_empty() {
                name
            } else {
                format!("{name} · {account}")
            };
            return Some(
                div()
                    .id("contact-book")
                    .debug_selector(|| "contact-book".into())
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(label)
                    .child(
                        div()
                            .text_size(c.ts(13.))
                            .text_color(rgb(c.text))
                            .child(text),
                    )
                    .into_any_element(),
            );
        }
        let chosen = &self.item_editors.contact_book;
        let mut row = div()
            .id("contact-book")
            .debug_selector(|| "contact-book".into())
            .role(Role::RadioGroup)
            .aria_label(t!("contacts-address-book"))
            .flex()
            .flex_wrap()
            .gap_2();
        for (i, b) in books.iter().filter(|b| b.writable).enumerate() {
            let on = chosen.0 == b.source && chosen.1 == b.href;
            let (name, account) = named(b);
            row = row.child(self.choice_chip(
                format!("contact-book-{i}"),
                name,
                account,
                None,
                on,
                Action::Items(super::item_editors::ItemAction::ContactBook(
                    b.source.clone(),
                    b.href.clone(),
                )),
                cx,
            ));
        }
        Some(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(label)
                .child(row)
                .into_any_element(),
        )
    }

    /// The address book: a field to find someone, and the people in it by
    /// the first letter of their names, each opening for editing.
    fn people_list(
        &self,
        cards: &[&crate::sync::carddav::Card],
        books: &HashMap<String, String>,
        cx: &Context<Self>,
    ) -> AnyElement {
        let c = self.colors();
        let busy = self.contacts_busy;
        let filter = self.contact_filter.read(cx).value().trim().to_lowercase();
        let mut shown: Vec<&crate::sync::carddav::Card> = cards
            .iter()
            .copied()
            .filter(|card| {
                filter.is_empty()
                    || card.name.to_lowercase().contains(&filter)
                    || card
                        .emails
                        .iter()
                        .any(|e| e.to_lowercase().contains(&filter))
                    || card.org.to_lowercase().contains(&filter)
            })
            .collect();
        let shown_name = |card: &crate::sync::carddav::Card| {
            if card.name.is_empty() {
                card.emails.first().cloned().unwrap_or_default()
            } else {
                card.name.clone()
            }
        };
        shown.sort_by_key(|card| shown_name(card).to_lowercase());
        let total = shown.len();
        shown.truncate(200);
        let search = (!cards.is_empty()).then(|| self.contact_search());
        let list = div()
            .id("contacts-list")
            .debug_selector(|| "contacts-list".into())
            .role(Role::List)
            .aria_label(t!("contacts-people"))
            .rounded(px(radius_lg()))
            .border_1()
            .border_color(rgb(c.border))
            .bg(rgb(c.raised))
            .overflow_hidden()
            .flex()
            .flex_col();
        let list = if shown.is_empty() {
            list.child(
                div()
                    .py_10()
                    .px_6()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .size(px(44.))
                            .rounded_full()
                            .bg(rgb(c.soft))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(icon_el(
                                if cards.is_empty() { "people" } else { "search" },
                                20.,
                                c.accent,
                            )),
                    )
                    .child(div().text_size(c.ts(13.)).text_color(rgb(c.muted)).child(
                        if cards.is_empty() {
                            t!("contacts-no-contacts-yet")
                        } else {
                            t!("contacts-no-one-matches")
                        },
                    ))
                    // Somewhere to bring them from.
                    .when(cards.is_empty(), |d| {
                        d.child(
                            div()
                                .flex()
                                .flex_wrap()
                                .justify_center()
                                .gap_2()
                                .child(self.button(
                                    "contacts-empty-import",
                                    t!("contacts-import"),
                                    "upload",
                                    Action::ImportContacts,
                                    false,
                                    cx,
                                ))
                                .child(self.button(
                                    "contacts-empty-connect",
                                    t!("contacts-contacts-settings"),
                                    "settings",
                                    Action::Calendar(super::calendar_views::CalAction::Manage(
                                        true,
                                    )),
                                    false,
                                    cx,
                                )),
                        )
                    })
                    // A CardDAV server can be asked for more (RFC 6352 §8.6),
                    // and directories (LDAP, Microsoft's, a JMAP server's
                    // people) searched.
                    .when(
                        !filter.is_empty() && self.backend.searches_server_contacts(),
                        |d| {
                            d.child(self.button(
                                "contacts-search-server",
                                t!("contacts-search-the-server"),
                                "search",
                                Action::SearchServerContacts,
                                busy,
                                cx,
                            ))
                        },
                    ),
            )
        } else {
            let mut list = list;
            let mut letter: Option<char> = None;
            for (i, card) in shown.into_iter().enumerate() {
                let name = shown_name(card);
                // Under its first letter, as address books list people.
                let first = name
                    .chars()
                    .next()
                    .filter(|ch| ch.is_alphabetic())
                    .map(|ch| ch.to_uppercase().next().unwrap_or(ch))
                    .unwrap_or('#');
                if letter != Some(first) {
                    list = list.child(
                        div()
                            .px_4()
                            .pt(px(if letter.is_some() { 10. } else { 8. }))
                            .pb_1()
                            .when(letter.is_some(), |d| {
                                d.border_t_1().border_color(rgb(c.border))
                            })
                            .text_size(c.ts(11.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(c.accent))
                            .child(first.to_string()),
                    );
                    letter = Some(first);
                }
                let detail = [
                    card.emails.first().cloned().unwrap_or_default(),
                    card.org.clone(),
                ]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" · ");
                let more = card.emails.len().saturating_sub(1);
                let uid = card.uid.clone();
                let on = self.contact_editing.as_deref() == Some(card.uid.as_str());
                let mark = match self.contact_photo(card, cx) {
                    Some(image) => img(image).size(px(34.)).rounded_full().into_any_element(),
                    None if card.group => div()
                        .size(px(34.))
                        .flex_shrink_0()
                        .rounded_full()
                        .bg(rgb(c.soft))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(icon_el("people", 16., Hue::Violet.ink(c)))
                        .into_any_element(),
                    None => {
                        avatar(&initials(&name), 34., person_index(&name), c).into_any_element()
                    }
                };
                list = list.child(
                    div()
                        .id(SharedString::from(format!("contact-{i}")))
                        .debug_selector(move || format!("contact-{i}"))
                        .role(Role::ListItem)
                        .aria_label(format!("{name}, {}", card.emails.join(", ")))
                        .aria_selected(on)
                        .aria_position_in_set(i + 1)
                        .aria_size_of_set(total)
                        .focusable()
                        .tab_stop(true)
                        .focus_visible(move |s| s.border_2().border_color(rgb(c.accent)))
                        .px_3()
                        .py(px(8.))
                        .cursor_pointer()
                        .when(on, |d| d.bg(rgb(c.soft)))
                        .when(!on, |d| d.hover(move |s| s.bg(rgb(c.surface))))
                        .flex()
                        .items_center()
                        .gap_3()
                        .child(mark)
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .gap(px(1.))
                                .child(
                                    div()
                                        .text_size(c.ts(13.5))
                                        .font_weight(FontWeight::MEDIUM)
                                        .truncate()
                                        .child(name),
                                )
                                .when(!detail.is_empty(), |d| {
                                    d.child(
                                        div()
                                            .text_size(c.ts(11.5))
                                            .text_color(rgb(c.muted))
                                            .truncate()
                                            .child(detail),
                                    )
                                }),
                        )
                        // The address book it's in, where there are several.
                        .children(books.get(&card.uid).map(|book| {
                            div()
                                .flex_shrink_0()
                                .max_w(px(160.))
                                .truncate()
                                .text_size(c.ts(11.))
                                .text_color(rgb(c.muted))
                                .child(book.clone())
                        }))
                        // More addresses than the one shown.
                        .when(more > 0, |d| {
                            d.child(
                                div()
                                    .px(px(6.))
                                    .rounded_full()
                                    .bg(rgb(c.soft))
                                    .text_size(c.ts(11.))
                                    .text_color(rgb(c.muted))
                                    .child(format!("+{more}")),
                            )
                        })
                        .on_click(cx.listener(move |this, _, w, cx| {
                            this.handle(Action::EditContact(uid.clone()), w, cx)
                        })),
                );
            }
            list
        };
        div()
            .flex()
            .flex_col()
            .gap_3()
            .children(search)
            .child(list)
            .when(total > 200, |d| {
                d.child(
                    div()
                        .px_1()
                        .text_size(c.ts(11.5))
                        .text_color(rgb(c.muted))
                        .child(t!("contacts-showing-200-of-type-to-narrow", total = total)),
                )
            })
            .into_any_element()
    }
}

impl MailApp {
    /// The field Contacts finds people (and companies) by.
    pub(super) fn contact_search(&self) -> Div {
        let c = self.colors();
        div()
            .h(px(if self.mobile.on {
                super::mobile::TOUCH
            } else {
                38.
            }))
            .px_3()
            .flex()
            .items_center()
            .gap_2()
            .rounded(px(radius_md()))
            .border_1()
            .border_color(rgb(c.border))
            .bg(rgb(c.raised))
            .child(icon_el("search", 15., c.muted))
            .child(
                div()
                    .id("contact-filter")
                    .debug_selector(|| "contact-filter".into())
                    .flex_1()
                    .min_w_0()
                    .child(
                        Input::new(&self.contact_filter)
                            .appearance(false)
                            .when(c.touch, |i| i.text_size(c.ts(16.))),
                    ),
            )
    }
}

/// The side of a contact's picture as kept: twice the list's 34-point
/// avatar, for a 2× screen.
const PHOTO_SIDE: u32 = 68;
/// The most contacts' pictures kept (the list shows 200 at most).
const PHOTOS_KEPT: usize = 400;

/// The contacts' pictures as the list draws them: decoded once, off the
/// window's thread, and made avatar-sized. Decoded from the card on each
/// frame at their own size (a 1000-pixel photo is 4 MB), they filled GPUI's
/// image cache and the window's atlas, and stayed there.
#[derive(Default)]
pub(super) struct ContactPhotos {
    /// By card UID: which picture (`photo_key`), and it drawn (None while
    /// it's decoded, or where it doesn't decode).
    shown: HashMap<String, (u64, Option<Arc<RenderImage>>)>,
}

impl ContactPhotos {
    /// Lets every picture go, out of the windows' atlases too.
    fn forget(&mut self) {
        for (_, (_, image)) in self.shown.drain() {
            if let Some(image) = image {
                crate::display::textures::retire_rendered(image);
            }
        }
    }
}

/// Which picture `photo` is, told apart cheaply on each frame: its length
/// and its ends (a picture changed changes them).
fn photo_key(photo: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let bytes = photo.as_bytes();
    let mut h = std::collections::hash_map::DefaultHasher::new();
    bytes.len().hash(&mut h);
    bytes[..bytes.len().min(256)].hash(&mut h);
    bytes[bytes.len().saturating_sub(256)..].hash(&mut h);
    h.finish()
}

/// A contact's photo's bytes as a square avatar to draw, where they
/// decode.
fn photo_avatar(bytes: &[u8]) -> Option<Arc<RenderImage>> {
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    reader.limits(super::tools::preview_limits());
    let image = reader.decode().ok()?;
    let image = image.resize_to_fill(
        PHOTO_SIDE,
        PHOTO_SIDE,
        image::imageops::FilterType::Triangle,
    );
    let mut rgba = image.to_rgba8();
    for pixel in rgba.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(rgba)])))
}

impl MailApp {
    /// `card`'s picture, avatar-sized, once decoded: asked for here (off
    /// the window's thread) the first time it's drawn.
    fn contact_photo(
        &self,
        card: &crate::sync::carddav::Card,
        cx: &Context<Self>,
    ) -> Option<Arc<RenderImage>> {
        if card.photo.is_empty() {
            return None;
        }
        let key = photo_key(&card.photo);
        let mut photos = self.contact_photos.borrow_mut();
        if let Some((kept, image)) = photos.shown.get(&card.uid)
            && *kept == key
        {
            return image.clone();
        }
        if photos.shown.len() >= PHOTOS_KEPT {
            photos.forget();
        }
        if let Some((_, Some(old))) = photos.shown.insert(card.uid.clone(), (key, None)) {
            crate::display::textures::retire_rendered(old);
        }
        drop(photos);
        let uid = card.uid.clone();
        let photo = card.photo.clone();
        // One given by address is fetched on threads of its own first.
        let fetching = self.backend.fetch_contact_photo(&photo);
        cx.spawn(async move |this, cx| {
            let remote = match fetching {
                Some(fetching) => match fetching.await {
                    Ok(Some(bytes)) => Some(bytes),
                    _ => return,
                },
                None => None,
            };
            let decoding = cx.background_executor().spawn(async move {
                match remote {
                    Some(bytes) => photo_avatar(&bytes),
                    None => photo_avatar(&crate::sync::carddav::photo_data(&photo)?),
                }
            });
            let Some(image) = decoding.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                let mut photos = this.contact_photos.borrow_mut();
                match photos.shown.get_mut(&uid) {
                    Some((kept, slot)) if *kept == key && slot.is_none() => {
                        *slot = Some(image);
                        cx.notify();
                    }
                    _ => crate::display::textures::retire_rendered(image),
                }
            });
        })
        .detach();
        None
    }

    /// The Contacts view closed: its pictures go.
    pub(super) fn forget_contact_photos(&mut self) {
        self.contact_photos.get_mut().forget();
        self.contact_cards.get_mut().take();
    }

    /// Every contacts source's cards (source id, card), read from the store
    /// only when its preferences changed since last time: the view asks as
    /// it draws. Only changes to the cards or the sources count, not the
    /// other preferences written as mail syncs.
    pub(super) fn contact_cards(&self) -> SourcedCards {
        let revision = self.backend.store.records_revision();
        if let Some((seen, cards)) = &*self.contact_cards.borrow()
            && *seen == revision
        {
            return cards.clone();
        }
        // Kept for as long as the window is open: without the server's
        // vCard and the photo as first read, which the view doesn't show
        // and which repeat the photo (editing reads the card again).
        let mut cards = self.backend.contacts_by_source(|_| true);
        for (_, card) in &mut cards {
            card.vcard = String::new();
            card.photo_read = String::new();
        }
        let cards = std::rc::Rc::new(cards);
        *self.contact_cards.borrow_mut() = Some((revision, cards.clone()));
        cards
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    /// A Tuta contact list's members are addresses: shown as they are,
    /// and kept as typed when saved, contact or not.
    #[gpui::test]
    fn contact_list_members_stay_addresses(cx: &mut gpui::TestAppContext) {
        use super::super::tests::{act, frame, open, store};
        let (view, cx) = open(store(), cx);
        view.update(cx, |this, _| {
            this.backend
                .save_contact(crate::sync::carddav::Card {
                    uid: "ana".into(),
                    name: "Ana".into(),
                    emails: vec!["ana@home.example".into(), "ana@work.example".into()],
                    ..Default::default()
                })
                .unwrap();
            this.backend
                .save_contact(crate::sync::tuta::lists::list_card(
                    "grp",
                    "Team",
                    &["ana@work.example".into(), "cy@example.org".into()],
                ))
                .unwrap();
        });
        act(&view, Action::EditContact("tuta-list-grp".into()), cx);
        frame(cx);
        view.update(cx, |this, cx| {
            assert_eq!(
                this.contact_members.values(cx),
                ["ana@work.example", "cy@example.org"]
            );
        });
        act(&view, Action::SaveContact, cx);
        cx.run_until_parked();
        view.update(cx, |this, _| {
            let list = this
                .backend
                .contacts()
                .into_iter()
                .find(|c| c.href == "tuta-list:grp")
                .unwrap();
            assert!(list.group);
            assert_eq!(
                list.members,
                ["mailto:ana@work.example", "mailto:cy@example.org"],
                "not Ana's first address"
            );
        });
    }

    #[test]
    fn social_profiles_read_as_written() {
        assert_eq!(
            read_social(" Mastodon: @ana@example.social "),
            Some(("Mastodon".into(), "@ana@example.social".into()))
        );
        assert_eq!(
            read_social("https://example.social/@ana"),
            Some((String::new(), "https://example.social/@ana".into()))
        );
        assert_eq!(
            read_social("xmpp:ana@example.org"),
            Some((String::new(), "xmpp:ana@example.org".into()))
        );
        assert_eq!(read_social("  "), None);
        for (service, profile) in [("GitHub", "ana"), ("", "https://example.org/ana")] {
            assert_eq!(
                read_social(&write_social(service, profile)),
                Some((service.into(), profile.into()))
            );
        }
    }
}
