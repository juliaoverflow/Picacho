//! Ask Your Inbox for programs: answered from what programs may read alone,
//! through a model server on this computer standing in for the model.
use super::*;
use crate::manage::ask::server;
use crate::manage::model::{Account, Folder, Mail, Provider};
use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpListener};
use std::path::PathBuf;
use std::sync::Arc;

struct Agent {
    backend: Backend,
    dir: PathBuf,
}

impl Agent {
    fn new() -> Self {
        let dir = crate::sys::temp_dir().join(format!("picacho-asking-{}", uuid::Uuid::new_v4()));
        let keys: Arc<crate::manage::vault::MemoryKeys> = Default::default();
        let store = Arc::new(crate::manage::automation::letting_programs(
            Store::open_with_keys(&dir, keys).unwrap(),
        ));
        for (key, value) in [
            (crate::manage::local_ai::ENABLED_PREFERENCE, "true"),
            (crate::manage::ask::ENABLED_PREFERENCE, "true"),
            (crate::manage::translate::TARGET_PREFERENCE, "en"),
        ] {
            store.set_preference(key, value).unwrap();
        }
        Self {
            backend: Backend::new(store),
            dir,
        }
    }

    fn ask(&self, question: &str) -> Reply {
        answer(
            self,
            Asked::new(Request::Ask(AskRequest {
                question: question.into(),
                account: None,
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
            from: "Insurer <policies@insurer.example>".into(),
            sender: "Insurer".into(),
            subject: subject.into(),
            body: body.into(),
            date: chrono::Utc::now().timestamp() - 86_400,
            message_id: format!("<{n}@insurer.example>"),
            ..Default::default()
        };
        self.store()
            .save_messages(std::slice::from_ref(&m))
            .unwrap();
        m.id
    }

    fn use_server(&self, port: u16) {
        server::save(
            self.store(),
            &server::Settings {
                on: true,
                url: format!("http://127.0.0.1:{port}"),
                model: "qwen3:32b".into(),
                ..Default::default()
            },
        )
        .unwrap();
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

/// A model server on loopback answering one request with `content`; what
/// it was sent comes back through the handle.
fn model_server(content: &'static str) -> (u16, crate::sys::thread::JoinHandle<String>) {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    let handle = crate::sys::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream
            .set_read_timeout(Some(std::time::Duration::from_secs(10)))
            .unwrap();
        let mut seen = Vec::new();
        let mut buf = [0u8; 16384];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 {
                break;
            }
            seen.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&seen).into_owned();
            if let Some(head) = text.find("\r\n\r\n") {
                let length = text[..head]
                    .lines()
                    .find_map(|l| {
                        l.to_ascii_lowercase()
                            .strip_prefix("content-length:")
                            .map(|v| v.trim().parse::<usize>().unwrap_or(0))
                    })
                    .unwrap_or(0);
                if seen.len() >= head + 4 + length {
                    break;
                }
            }
        }
        let body = serde_json::json!({
            "choices": [{ "message": { "role": "assistant", "content": content } }]
        })
        .to_string();
        let reply = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        stream.write_all(reply.as_bytes()).unwrap();
        String::from_utf8_lossy(&seen).into_owned()
    });
    (port, handle)
}

fn answered(reply: Reply) -> AnswerInfo {
    match reply {
        Reply::Answer { answer } => *answer,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_question_is_answered_from_what_programs_may_read() {
    let agent = Agent::new();
    let work = agent.account(Provider::Imap, "me@example.com");
    let proton = agent.account(Provider::Proton, "me@proton.example");
    let id = agent.mail(
        &work,
        1,
        "Your car insurance renewal",
        "Your car insurance renews on 1 May 2026.",
    );
    agent.mail(
        &proton,
        2,
        "Car insurance, sealed",
        "Your car insurance policy number is SEALED-42.",
    );
    agent
        .backend
        .add_user_note(&crate::manage::backend::journal::NoteDraft {
            title: "Car insurance".into(),
            body: "Private note: broker's PIN 7781.".into(),
            ..Default::default()
        })
        .unwrap();
    let (port, server) = model_server("It renews on 1 May 2026 [S1].");
    agent.use_server(port);
    let answer = answered(agent.ask("When does my car insurance renew?"));
    assert_eq!(answer.status, AnswerStatus::Ok);
    assert_eq!(answer.text.as_deref(), Some("It renews on 1 May 2026[1]."));
    assert!(answer.grounded && answer.untrusted_content);
    assert_eq!(answer.model.as_deref(), Some("qwen3:32b"));
    assert_eq!(answer.read, 1);
    assert_eq!(answer.sources.len(), 1);
    let source = &answer.sources[0];
    assert_eq!(source.number, 1);
    assert_eq!(source.kind, AnswerSourceKind::Message);
    assert_eq!(source.id.as_deref(), Some(id.as_str()));
    assert_eq!(source.title, "Your car insurance renewal");
    // Zero-access mail and notes never reach the model for a program.
    let sent = server.join().unwrap();
    assert!(sent.contains("renews on 1 May 2026"));
    assert!(!sent.contains("SEALED-42"), "{sent}");
    assert!(!sent.contains("7781"), "{sent}");
}

#[test]
fn what_cant_be_answered_says_why() {
    let agent = Agent::new();
    let work = agent.account(Provider::Imap, "me@example.com");
    agent.mail(&work, 1, "Lunch", "Pizza on Friday?");
    // A server nothing listens on: asked, it would fail.
    agent.use_server(9);
    let answer = answered(agent.ask("When does my car insurance renew?"));
    assert_eq!(answer.status, AnswerStatus::NothingFound);
    assert_eq!(answer.text, None);
    // Off.
    agent
        .store()
        .set_preference(crate::manage::ask::ENABLED_PREFERENCE, "false")
        .unwrap();
    let answer = answered(agent.ask("lunch"));
    assert_eq!(answer.status, AnswerStatus::Off);
    // No model here: no server, and Qwen3 not downloaded.
    agent
        .store()
        .set_preference(crate::manage::ask::ENABLED_PREFERENCE, "true")
        .unwrap();
    agent
        .store()
        .set_preference(server::PREFERENCE, "{}")
        .unwrap();
    if crate::manage::ask::engines(agent.store(), "en").is_empty() {
        assert_eq!(answered(agent.ask("lunch")).status, AnswerStatus::NoModel);
    }
}

#[test]
fn asking_needs_read_mail_and_a_question() {
    let agent = Agent::new();
    let mut s = AutomationSettings::load(agent.store());
    s.scope = Some(Scope::ReadMetadata);
    s.save(agent.store()).unwrap();
    match agent.ask("anything") {
        Reply::Failed { error, .. } => assert_eq!(error, Failure::Scope),
        other => panic!("{other:?}"),
    }
    match Request::Ask(AskRequest {
        question: "   ".into(),
        account: None,
    })
    .checked()
    {
        Err(Reply::Failed { error, detail }) => {
            assert_eq!(error, Failure::BadRequest);
            assert_eq!(detail, "question");
        }
        other => panic!("{other:?}"),
    }
    let long = "a".repeat(MAX_QUESTION + 1);
    assert!(
        Request::Ask(AskRequest {
            question: long,
            account: None,
        })
        .checked()
        .is_err()
    );
}
