//! Contacts for programs: searched and read from the store, kept to the
//! gate, never a photo, notes with secrets hidden.
use super::*;
use crate::manage::model::{Account, Provider};
use crate::sync::carddav::{Card, Server};
use std::path::PathBuf;
use std::sync::Arc;

/// The process answering: a backend over a store of its own.
struct Agent {
    backend: Backend,
    dir: PathBuf,
}

impl Agent {
    fn new() -> Self {
        let dir = crate::sys::temp_dir().join(format!("picacho-contacts-{}", uuid::Uuid::new_v4()));
        let keys: Arc<crate::manage::vault::MemoryKeys> = Default::default();
        let store = Arc::new(crate::manage::automation::letting_programs(
            Store::open_with_keys(&dir, keys).unwrap(),
        ));
        let agent = Self {
            backend: Backend::new(store),
            dir,
        };
        agent.set_scope(Scope::ReadBody);
        agent
    }

    fn set_scope(&self, scope: Scope) {
        let mut s = AutomationSettings::load(self.store());
        s.scope = Some(scope);
        s.save(self.store()).unwrap();
    }

    fn cards(&self, cards: &[Card]) {
        self.store()
            .set_preference("contacts", &serde_json::to_string(cards).unwrap())
            .unwrap();
    }

    fn ask(&self, request: Request) -> Reply {
        answer(self, Asked::new(request))
    }
}

impl Drop for Agent {
    fn drop(&mut self) {
        let _ = crate::sys::fs::remove_dir_all(&self.dir);
    }
}

impl Host for Agent {
    fn store(&self) -> &Store {
        &self.backend.store
    }
    fn answerer(&self) -> Answerer {
        Answerer::CommandLine
    }
    fn lock(&self) -> Reply {
        Reply::Locked { was_locked: false }
    }
    fn sync(&self, _: Option<Vec<String>>) -> Reply {
        Reply::Synced { accounts: vec![] }
    }
    fn open(&self, _: String) -> bool {
        false
    }
    fn backend(&self) -> Option<&Backend> {
        Some(&self.backend)
    }
}

fn card(uid: &str, name: &str, email: &str) -> Card {
    Card {
        uid: uid.into(),
        name: name.into(),
        emails: vec![email.into()],
        ..Card::default()
    }
}

/// Bo (with a photo, a number and a note holding a password), Ana, and
/// the Team (a group).
fn people() -> Vec<Card> {
    vec![
        Card {
            phones: vec!["+1 (555) 010-0199".into()],
            org: "Example Corp".into(),
            note: "Door code: password=hunter22".into(),
            photo: "data:image/png;base64,AAAA".into(),
            addresses: vec!["1 Main St\nSpringfield".into()],
            birthday: "1990-04-01".into(),
            related: vec![("spouse".into(), "Cy".into())],
            ..card("bo", "Bo Lee", "bo@example.org")
        },
        card("ana", "ana Silva", "ana@example.com"),
        Card {
            group: true,
            members: vec!["ana".into(), "bo".into()],
            emails: Vec::new(),
            ..card("team", "Team", "")
        },
    ]
}

fn contacts_of(reply: Reply) -> (Vec<ContactInfo>, usize, Option<String>) {
    match reply {
        Reply::Contacts {
            contacts,
            total,
            next_cursor,
            ..
        } => (contacts, total, next_cursor),
        other => panic!("contacts: {other:?}"),
    }
}

fn search(query: &str) -> Request {
    Request::ContactsSearch(ContactsSearchRequest {
        query: query.into(),
        ..ContactsSearchRequest::default()
    })
}

#[test]
fn contacts_are_found_by_their_words_by_name() {
    let agent = Agent::new();
    agent.cards(&people());
    let (all, total, _) = contacts_of(agent.ask(search("")));
    assert_eq!(total, 3);
    let names: Vec<&str> = all.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, ["ana Silva", "Bo Lee", "Team"]);
    assert!(all[2].group);
    // Every word, anywhere: name, organization, address, digits of a
    // number.
    for (query, found) in [
        ("bo", vec!["bo"]),
        ("EXAMPLE corp", vec!["bo"]),
        ("example", vec!["ana", "bo"]),
        ("555-0200", vec![]),
        ("555-0100", vec!["bo"]),
        ("0100199", vec!["bo"]),
        ("silva ana", vec!["ana"]),
        ("nobody", vec![]),
    ] {
        let (contacts, ..) = contacts_of(agent.ask(search(query)));
        let ids: Vec<&str> = contacts.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(ids, found, "{query}");
    }
    let (bo, ..) = contacts_of(agent.ask(search("bo")));
    assert_eq!(bo[0].emails, ["bo@example.org"]);
    assert_eq!(bo[0].phones, ["+1 (555) 010-0199"]);
    assert_eq!(bo[0].account, "");
    // A page at a time.
    let (page, _, next) = contacts_of(agent.ask(Request::ContactsSearch(ContactsSearchRequest {
        limit: 2,
        ..ContactsSearchRequest::default()
    })));
    assert_eq!(page.len(), 2);
    let (rest, ..) = contacts_of(agent.ask(Request::ContactsSearch(ContactsSearchRequest {
        cursor: next,
        ..ContactsSearchRequest::default()
    })));
    assert_eq!(rest.len(), 1);
    assert_eq!(rest[0].id, "team");
}

#[test]
fn a_contact_is_read_whole_but_its_photo_and_secrets() {
    let agent = Agent::new();
    agent.cards(&people());
    let Reply::Contact { contact } =
        agent.ask(Request::ContactsGet(ContactRequest { id: " bo ".into() }))
    else {
        panic!("a contact");
    };
    assert_eq!(contact.name, "Bo Lee");
    assert!(contact.has_photo);
    assert!(!serde_json::to_string(&contact).unwrap().contains("base64"));
    assert!(!contact.note.contains("hunter22"), "{}", contact.note);
    assert_eq!(contact.birthday, "1990-04-01");
    assert_eq!(contact.addresses, ["1 Main St Springfield"]);
    assert_eq!(contact.related[0].kind, "spouse");
    let Reply::Contact { contact } =
        agent.ask(Request::ContactsGet(ContactRequest { id: "team".into() }))
    else {
        panic!("a group");
    };
    assert!(contact.group);
    assert_eq!(contact.members, ["ana", "bo"]);
    let reply = agent.ask(Request::ContactsGet(ContactRequest { id: "cy".into() }));
    assert_eq!(reply, Reply::failed(Failure::NoSuchContact, "cy"));
    // The dry run looks it up.
    let dry = answer(
        &agent,
        Asked {
            dry_run: true,
            ..Asked::new(Request::ContactsGet(ContactRequest { id: "cy".into() }))
        },
    );
    assert_eq!(dry, Reply::failed(Failure::NoSuchContact, "cy"));
    // Contacts need Read mail.
    agent.set_scope(Scope::ReadMetadata);
    assert_eq!(
        agent.ask(search("bo")),
        Reply::failed(Failure::Scope, "read_body")
    );
}

#[test]
fn hidden_and_zero_access_sources_are_left_out() {
    let agent = Agent::new();
    let mut a = Account::new(Provider::Gmail);
    a.email = "ana@gmail.example".into();
    agent.store().save_account(&a).unwrap();
    agent.cards(&people());
    let set_server = |server: Server| {
        agent
            .store()
            .set_preference("contacts_server", &serde_json::to_string(&server).unwrap())
            .unwrap()
    };
    set_server(Server {
        url: "https://people.example".into(),
        google_account: a.id.clone(),
        ..Server::default()
    });
    let (found, ..) = contacts_of(agent.ask(search("")));
    assert_eq!(found.len(), 3);
    assert_eq!(found[0].account, "ana@gmail.example");
    // The account turned off for programs.
    let mut s = AutomationSettings::load(agent.store());
    s.accounts = Some(Vec::new());
    s.save(agent.store()).unwrap();
    let (found, ..) = contacts_of(agent.ask(search("")));
    assert!(found.is_empty());
    assert_eq!(
        agent.ask(Request::ContactsGet(ContactRequest { id: "bo".into() })),
        Reply::failed(Failure::NoSuchContact, "bo")
    );
    // A zero-access source's cards never reach programs.
    s.accounts = None;
    s.save(agent.store()).unwrap();
    set_server(Server {
        url: "https://proton.example".into(),
        proton_account: a.id.clone(),
        ..Server::default()
    });
    let (found, ..) = contacts_of(agent.ask(search("")));
    assert!(found.is_empty());
}
