//! CardDAV directories: address books of an organization's people, too
//! large to list, that answer only what is asked for
//! (draft-daboo-carddav-directory-gateway, as Apple's CalendarServer,
//! DAViCal and others serve them). They're found as the principal's
//! `directory-gateway` hrefs, or as address books whose resource type says
//! `directory`, and are searched with an `addressbook-query` whose filter
//! matches names and addresses (RFC 6352 §8.6, §10.5) and asks for a few
//! cards at most (§8.6.1). Never read whole, never written: their people
//! are kept only until the next sync (`DIRECTORY_HREF`), and one edited
//! becomes a copy kept on this device.
use super::{BookLimits, Card, Server, client, list_book, resource_cards, search_query_matching};
use crate::sync::dav;
use anyhow::{Result, ensure};

/// What a card found in a directory has before its href: such a card is
/// read-only, and isn't one of the account's own.
pub const DIRECTORY_HREF: &str = "carddav-directory:";

/// The most directories one server's search asks.
pub const MAX_DIRECTORIES: usize = 8;
/// The longest text looked for.
const MAX_TEXT: usize = 256;

/// The directories among `books` (marked `directory`) and the principal's
/// `gateways`, each once, at most `MAX_DIRECTORIES`.
pub fn directories(books: &[dav::Collection], gateways: &[url::Url]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for href in gateways.iter().map(url::Url::to_string).chain(
        books
            .iter()
            .filter(|b| b.directory)
            .map(|b| b.href.to_string()),
    ) {
        if out.len() >= MAX_DIRECTORIES {
            break;
        }
        if !out.contains(&href) {
            out.push(href);
        }
    }
    out
}

/// A card found in a directory: its href marked (`DIRECTORY_HREF`).
pub fn directory_card(mut card: Card) -> Card {
    if !card.href.starts_with(DIRECTORY_HREF) {
        card.href = format!("{DIRECTORY_HREF}{}", card.href);
    }
    card
}

/// The people in `directories` whose name or address matches `text` (by
/// `match_type`, RFC 6352 §10.5.4), at most `most` in all, each directory
/// asked for what's left. A directory failing doesn't hide another's
/// people; all of them failing fails.
pub(crate) fn search_all(
    client: &dav::Client,
    directories: &[String],
    text: &str,
    most: u32,
    match_type: &str,
) -> Result<Vec<Card>> {
    let text: String = text.trim().chars().take(MAX_TEXT).collect();
    let mut out: Vec<Card> = Vec::new();
    let mut failed = None;
    for href in directories.iter().take(MAX_DIRECTORIES) {
        let left = most.saturating_sub(out.len() as u32);
        if left == 0 {
            break;
        }
        let Ok(at) = url::Url::parse(href) else {
            continue;
        };
        // Directories match fewer properties than books: a name and an
        // address are what each one can.
        let query = search_query_matching(&["FN", "EMAIL"], &text, Some(left), match_type);
        let limits = BookLimits::default();
        match list_book(client, &at, &limits, &query) {
            Ok(found) => {
                for resource in &found {
                    out.extend(
                        resource_cards(&limits, resource)
                            .into_iter()
                            .map(directory_card),
                    );
                }
            }
            Err(e) => failed = Some(e),
        }
    }
    out.truncate(most as usize);
    match failed {
        Some(e) if out.is_empty() => Err(e),
        _ => Ok(out),
    }
}

/// The people in the server's directories (`Server::directories`) whose
/// name or address starts with `text`, at most `most`: for recipients as
/// they're typed. None where it has no directory.
pub fn suggest(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    text: &str,
    most: u32,
) -> Result<Vec<Card>> {
    ensure!(
        !text.trim().is_empty(),
        t!("sync-carddav-write-something-to-look-for")
    );
    if server.directories.is_empty() {
        return Ok(Vec::new());
    }
    let client = client(server, password, tls)?;
    search_all(&client, &server.directories, text, most, "starts-with")
}

#[cfg(test)]
#[path = "directory_tests.rs"]
mod tests;
