//! Search Everything for programs: what programs may read, found and
//! ranked together; zero-access mail and notes never.
use super::*;
use crate::manage::backend::journal::NoteDraft;
use crate::manage::model::{Account, Folder, Mail, Provider};
use std::path::PathBuf;
use std::sync::Arc;

struct Agent {
    backend: Backend,
    dir: PathBuf,
}

impl Agent {
    fn new() -> Self {
        let dir = crate::sys::temp_dir().join(format!("picacho-finding-{}", uuid::Uuid::new_v4()));
        let keys: Arc<crate::manage::vault::MemoryKeys> = Default::default();
        let store = Arc::new(crate::manage::automation::letting_programs(
            Store::open_with_keys(&dir, keys).unwrap(),
        ));
        Self {
            backend: Backend::new(store),
            dir,
        }
    }

    fn find(&self, query: &str, account: Option<&str>, kinds: Vec<FoundKind>) -> Reply {
        answer(
            self,
            Asked::new(Request::Find(FindRequest {
                query: query.into(),
                kinds,
                account: account.map(str::to_owned),
                limit: None,
            })),
        )
    }

    fn account(&self, provider: Provider, email: &str) -> Account {
        let mut a = Account::new(provider);
        a.email = email.into();
        self.store().save_account(&a).unwrap();
        a
    }

    fn mail(&self, a: &Account, n: u32, subject: &str, body: &str) -> String {
        let m = Mail {
            id: format!("{}:INBOX:1:{n}", a.id),
            account: a.id.as_str().into(),
            folder: Folder::Inbox,
            remote_folder: "INBOX".into(),
            uid: n,
            from: "Zoo <keeper@zoo.example>".into(),
            sender: "Zoo".into(),
            subject: subject.into(),
            body: body.into(),
            date: chrono::Utc::now().timestamp() - 86_400,
            message_id: format!("<{n}@zoo.example>"),
            ..Default::default()
        };
        self.store()
            .save_messages(std::slice::from_ref(&m))
            .unwrap();
        m.id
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

fn results(reply: Reply) -> (Vec<FoundItem>, FoundCounts) {
    match reply {
        Reply::Results {
            results,
            counts,
            untrusted_content,
            ..
        } => {
            assert!(untrusted_content);
            (results, counts)
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn everything_programs_may_read_is_found_together() {
    let agent = Agent::new();
    let work = agent.account(Provider::Imap, "me@example.com");
    let proton = agent.account(Provider::Proton, "me@proton.example");
    let id = agent.mail(&work, 1, "Okapi feeding", "The okapi eats at noon.");
    agent.mail(&proton, 2, "Okapi, sealed", "Sealed okapi plans.");
    agent
        .backend
        .add_user_note(&NoteDraft {
            title: "Okapi notes".into(),
            body: "Private okapi note.".into(),
            ..Default::default()
        })
        .unwrap();
    agent
        .backend
        .save_contact(crate::sync::carddav::Card {
            uid: "c1".into(),
            name: "Olga Okapi".into(),
            emails: vec!["olga@zoo.example".into()],
            ..Default::default()
        })
        .unwrap();
    let (found, counts) = results(agent.find("okapi", None, vec![]));
    assert_eq!(counts.messages, 1, "zero-access mail is left out");
    assert_eq!(counts.contacts, 1);
    assert!(found.iter().all(|r| !r.title.contains("notes")), "no notes");
    let message = found.iter().find(|r| r.kind == FoundKind::Message).unwrap();
    assert_eq!(message.id.as_deref(), Some(id.as_str()));
    assert_eq!(message.title, "Okapi feeding");
    assert!(message.snippet.contains("okapi"), "{}", message.snippet);
    let contact = found.iter().find(|r| r.kind == FoundKind::Contact).unwrap();
    assert_eq!(contact.uid.as_deref(), Some("c1"));
    // Only contacts; one account's mail alone.
    let (found, _) = results(agent.find("okapi", None, vec![FoundKind::Contact]));
    assert_eq!(found.len(), 1);
    let (found, counts) = results(agent.find("okapi", Some("me@example.com"), vec![]));
    assert_eq!(counts.contacts, 0);
    assert!(found.iter().all(|r| r.kind == FoundKind::Message));
}

#[test]
fn finding_needs_read_mail_and_words() {
    let agent = Agent::new();
    let mut s = AutomationSettings::load(agent.store());
    s.scope = Some(Scope::ReadMetadata);
    s.save(agent.store()).unwrap();
    match agent.find("okapi", None, vec![]) {
        Reply::Failed { error, .. } => assert_eq!(error, Failure::Scope),
        other => panic!("{other:?}"),
    }
    match Request::Find(FindRequest {
        query: "  ".into(),
        ..Default::default()
    })
    .checked()
    {
        Err(Reply::Failed { error, detail }) => {
            assert_eq!(error, Failure::BadRequest);
            assert_eq!(detail, "query");
        }
        other => panic!("{other:?}"),
    }
    let checked = Request::Find(FindRequest {
        query: "x".into(),
        kinds: vec![FoundKind::Task, FoundKind::Task],
        limit: Some(1000),
        ..Default::default()
    })
    .checked();
    match checked {
        Ok(Request::Find(f)) => {
            assert_eq!(f.kinds, [FoundKind::Task]);
            assert_eq!(f.limit, Some(MAX_FIND));
        }
        other => panic!("{other:?}"),
    }
}
