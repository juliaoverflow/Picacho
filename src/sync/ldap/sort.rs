//! Asking the server for people in order of name (RFC 2891), where a limit
//! cuts what it sends: the ones kept are then the first by name, the same
//! each time, rather than whichever it came to first.
//!
//! Sorting is asked for, never required: servers that don't sort ignore
//! the control, and one that fails because of it is asked again without
//! it and not asked to sort again until Picacho restarts.
use super::*;
use std::sync::Mutex;

pub(super) const REQUEST: &str = "1.2.840.113556.1.4.473";
const RESPONSE: &str = "1.2.840.113556.1.4.474";

/// The one key sorted by, as some servers (Active Directory) take only
/// one: every person and group has a `cn` (RFC 4519), while an entry
/// without the key, as many lack a `displayName`, would come last.
const KEY: &str = "cn";
/// caseIgnoreOrderingMatch (RFC 4517 §4.2.12). Named because `cn`'s schema
/// has no ordering rule of its own (RFC 4519 §2.3), and OpenLDAP won't sort
/// by an attribute without one.
const RULE: &str = "2.5.13.3";

/// The most servers remembered for how they sort.
const MAX_SERVERS: usize = 64;

// What a server says of sorting (RFC 2891 §1.2), where it says more than
// about this one search.
const OPERATIONS_ERROR: i64 = 1;
const NO_SUCH_ATTRIBUTE: i64 = 16;
const INAPPROPRIATE_MATCHING: i64 = 18;
const UNWILLING_TO_PERFORM: i64 = 53;

/// How a search asks for its entries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Order {
    /// By name, with the rule named.
    Rule,
    /// By name, however the server orders names: Active Directory takes
    /// only rules of its own.
    ServersOwn,
    /// As the server gives them.
    None,
}

/// How each server sorts, by its address, as learned so far.
static SERVERS: Mutex<Vec<(String, Order)>> = Mutex::new(Vec::new());

fn order_for(address: &str) -> Order {
    let servers = SERVERS.lock().unwrap_or_else(|e| e.into_inner());
    servers
        .iter()
        .find(|(a, _)| a == address)
        .map_or(Order::Rule, |(_, order)| *order)
}

fn remember(address: &str, order: Order) {
    let mut servers = SERVERS.lock().unwrap_or_else(|e| e.into_inner());
    servers.retain(|(a, _)| a != address);
    if servers.len() >= MAX_SERVERS {
        servers.remove(0);
    }
    servers.push((address.to_owned(), order));
}

/// Notes what the root DSE of the server at `address` says: whether it
/// lists its controls, sorting among them, and is Active Directory. What a
/// search already found out stands.
pub(super) fn learn(address: &str, lists_controls: bool, sorts: bool, active_directory: bool) {
    if order_for(address) != Order::Rule {
        return;
    }
    if lists_controls && !sorts {
        remember(address, Order::None);
    } else if active_directory {
        remember(address, Order::ServersOwn);
    }
}

impl Order {
    /// The request control, as sent with each page; empty for none.
    pub(super) fn request(self) -> Vec<u8> {
        let mut out = Vec::new();
        if self == Self::None {
            return out;
        }
        let mut value = Vec::new();
        ber::constructed(&mut value, ber::SEQUENCE, |list| {
            ber::constructed(list, ber::SEQUENCE, |key| {
                ber::tlv(key, ber::OCTET_STRING, KEY.as_bytes());
                if self == Self::Rule {
                    ber::tlv(key, 0x80, RULE.as_bytes());
                }
            });
        });
        control(&mut out, REQUEST, false, &value);
        out
    }

    /// How to ask next time, where the server answered `result` to this.
    fn after(self, result: i64) -> Self {
        match (self, result) {
            (Self::Rule, INAPPROPRIATE_MATCHING | NO_SUCH_ATTRIBUTE) => Self::ServersOwn,
            (
                _,
                INAPPROPRIATE_MATCHING
                | NO_SUCH_ATTRIBUTE
                | OPERATIONS_ERROR
                | STRONGER_AUTH_REQUIRED
                | INSUFFICIENT_ACCESS
                | UNWILLING_TO_PERFORM,
            ) => Self::None,
            // Sorted, or too many or too busy just now.
            _ => self,
        }
    }
}

/// The sort result among a search's response `controls`. One that can't be
/// read is taken as none: the entries are good whatever their order.
pub(super) fn answer(controls: &[(String, Vec<u8>)]) -> Option<i64> {
    let (_, value) = controls.iter().find(|(kind, _)| kind == RESPONSE)?;
    let result = ber::Reader::new(value).expect(ber::SEQUENCE).ok()?;
    result
        .children()
        .expect(ber::ENUMERATED)
        .ok()?
        .integer()
        .ok()
}

/// Whether a search that ended as `found` could have done better without
/// sorting: refused for a reason that isn't plainly another, or stopped by
/// a limit before the first entry, as sorting needs them all first.
fn hurt_by_sorting(found: &Found) -> bool {
    match &found.failed {
        Some(outcome) => !matches!(
            outcome.code,
            NO_SUCH_OBJECT | REFERRAL | UNAVAILABLE | INVALID_CREDENTIALS
        ),
        None => found.more && found.entries.is_empty(),
    }
}

/// `Session::search` over `session`, asking for the entries by name. Where
/// that fails, asks again as if sorting didn't exist, on a connection of
/// `door`'s if this one broke.
pub(super) fn search(
    door: &Door<'_>,
    session: &mut Session,
    q: &Query<'_>,
) -> Result<(Vec<Entry>, bool)> {
    let order = order_for(&session.address);
    if order == Order::None {
        return session.search(q);
    }
    match session.run(q, order) {
        Ok(found) if !hurt_by_sorting(&found) => {
            let next = found.sorted.map_or(order, |result| order.after(result));
            if next != order {
                remember(&session.address, next);
            }
            return found.finish(q.base);
        }
        Ok(_) => {}
        Err(_) => *session = door.open()?,
    }
    let found = session.run(q, Order::None)?;
    if found.failed.is_none() {
        remember(&session.address, Order::None);
    }
    found.finish(q.base)
}

/// How the server at `address` is asked to sort (tests).
#[cfg(test)]
pub(super) fn known(address: &str) -> Order {
    order_for(address)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_control_is_encoded_as_rfc_2891_defines() {
        let value = |order: Order| {
            let out = order.request();
            let control = ber::Reader::new(&out).expect(ber::SEQUENCE).unwrap();
            let mut c = control.children();
            assert_eq!(c.expect(ber::OCTET_STRING).unwrap().text(), REQUEST);
            // Not critical, so left out.
            let value = c.expect(ber::OCTET_STRING).unwrap().body.to_vec();
            assert!(c.next().unwrap().is_none());
            value
        };
        let rule = [
            &[0x30, 0x10, 0x30, 0x0e, 0x04, 2][..],
            b"cn",
            &[0x80, 8],
            b"2.5.13.3",
        ]
        .concat();
        assert_eq!(value(Order::Rule), rule);
        assert_eq!(
            value(Order::ServersOwn),
            [0x30, 0x06, 0x30, 0x04, 0x04, 2, b'c', b'n']
        );
        assert!(Order::None.request().is_empty());
    }

    #[test]
    fn answers_are_read_or_taken_as_none() {
        let with = |value: &[u8]| answer(&[(RESPONSE.to_owned(), value.to_vec())]);
        assert_eq!(with(&[0x30, 3, 0x0a, 1, 0]), Some(0));
        // With the attribute at fault.
        assert_eq!(with(&[0x30, 7, 0x0a, 1, 16, 0x80, 2, b'c', b'n']), Some(16));
        assert_eq!(with(&[]), None);
        assert_eq!(with(&[0x30, 3, 0x04, 1, 0]), None);
        assert_eq!(with(&[0x30, 9, 0x0a]), None);
        assert_eq!(answer(&[]), None);
        assert_eq!(Order::Rule.after(18), Order::ServersOwn);
        assert_eq!(Order::ServersOwn.after(18), Order::None);
        assert_eq!(Order::Rule.after(53), Order::None);
        for passing in [0, 3, 11, 51] {
            assert_eq!(Order::Rule.after(passing), Order::Rule);
        }
    }

    #[test]
    fn a_servers_root_dse_says_how_to_ask() {
        learn("ad.test:389", true, true, true);
        assert_eq!(known("ad.test:389"), Order::ServersOwn);
        learn("plain.test:389", true, false, false);
        assert_eq!(known("plain.test:389"), Order::None);
        // A root DSE that lists no controls says nothing of them.
        learn("quiet.test:389", false, false, false);
        assert_eq!(known("quiet.test:389"), Order::Rule);
        // What a search found out stands.
        remember("failed.test:389", Order::None);
        learn("failed.test:389", true, true, true);
        assert_eq!(known("failed.test:389"), Order::None);
    }
}
