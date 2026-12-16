//! Sharing Exchange calendars through Microsoft Graph: a calendar's
//! `calendarPermissions`.
//!
//! Each permission gives someone (by address) or the whole organization
//! ("My Organization", which can't be removed, only set to `none`) a role:
//! `freeBusyRead` and `limitedRead` (times, subjects and places) are
//! free/busy here, `read` is read, and `write` and the delegate roles are
//! read & write. A role that already gives the access chosen is kept, so
//! a delegate stays one while read & write is what's chosen.
//!
//! Microsoft Graph has no permissions for contact folders: address books
//! of Microsoft 365 accounts aren't shared from Picacho.
use super::Session;
use crate::sync::caldav::Share;
use crate::sync::dav::{Access, plain_address};
use crate::sync::rest::{escape, not_found};
use anyhow::{Result, bail, ensure};
use serde_json::{Value, json};

/// The most permissions read: Exchange allows far fewer.
const MOST: usize = 5000;

fn text(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_owned()
}

/// The access a role gives, if any.
fn access_of(role: &str) -> Option<Access> {
    match role {
        "freeBusyRead" | "limitedRead" => Some(Access::FreeBusy),
        "read" => Some(Access::Read),
        "write" | "delegateWithoutPrivateEventAccess" | "delegateWithPrivateEventAccess" => {
            Some(Access::ReadWrite)
        }
        _ => None,
    }
}

/// The roles `access` may be given as, the closest first.
fn roles_of(access: Access) -> &'static [&'static str] {
    match access {
        Access::FreeBusy => &["freeBusyRead", "limitedRead"],
        Access::Read => &["read"],
        // Offered for Tuta alone: never more here than read and write.
        Access::ReadWrite | Access::Share => &["write"],
    }
}

/// A permission's principal here: its address, or for one without (the
/// organization's) `id:` and its id.
fn principal_of(p: &Value) -> String {
    let address = text(&p["emailAddress"]["address"]);
    if address.is_empty() {
        format!("id:{}", text(&p["id"]))
    } else {
        address
    }
}

/// Whether permission `p` is the one `principal` names.
fn names(p: &Value, principal: &str) -> bool {
    principal_of(p).eq_ignore_ascii_case(principal)
}

/// The role to give `p` for `access`: the closest it allows, where it
/// says which it allows.
fn allowed_role(p: &Value, access: Access) -> Result<&'static str> {
    let allowed: Vec<&str> = p["allowedRoles"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    roles_of(access)
        .iter()
        .copied()
        .find(|r| allowed.is_empty() || allowed.contains(r))
        .ok_or_else(|| anyhow::anyhow!(t!("sync-graph-share-exchange-doesnt-allow-that-access")))
}

impl Session {
    fn permissions_path(calendar: &str) -> String {
        format!("/me/calendars/{}/calendarPermissions", escape(calendar))
    }
    fn permissions(&self, calendar: &str) -> Result<Vec<Value>> {
        self.all_pages(&Self::permissions_path(calendar), MOST)
    }

    /// Who `calendar` (its id) is shared with; `me`, the account's own
    /// address, isn't a share.
    pub fn calendar_shares(&self, calendar: &str, me: &str) -> Result<Vec<Share>> {
        Ok(self
            .permissions(calendar)?
            .iter()
            .filter_map(|p| {
                let access = access_of(p["role"].as_str().unwrap_or_default())?;
                let address = text(&p["emailAddress"]["address"]);
                if address.eq_ignore_ascii_case(me) {
                    return None;
                }
                let name = text(&p["emailAddress"]["name"]);
                Some(Share {
                    principal: principal_of(p),
                    name: if name.is_empty() && address.is_empty() {
                        t!("sync-graph-share-your-organization").to_owned()
                    } else {
                        name
                    },
                    addresses: if address.is_empty() {
                        Vec::new()
                    } else {
                        vec![address]
                    },
                    access,
                })
            })
            .collect())
    }

    /// Shares `calendar` with `principal` (an address, or a permission
    /// as listed) with `access`; `None` stops sharing it with them.
    pub fn share_calendar(
        &self,
        calendar: &str,
        principal: &str,
        access: Option<Access>,
        me: &str,
    ) -> Result<()> {
        ensure!(
            !principal.eq_ignore_ascii_case(me),
            t!("sync-graph-share-its-yours-already")
        );
        let permissions = self.permissions(calendar)?;
        let found = permissions.iter().find(|p| names(p, principal));
        let one = |p: &Value| {
            Self::p(&format!(
                "{}/{}",
                Self::permissions_path(calendar),
                escape(&text(&p["id"]))
            ))
        };
        match (found, access) {
            (Some(p), Some(access)) => {
                if access_of(p["role"].as_str().unwrap_or_default()) == Some(access) {
                    return Ok(());
                }
                self.rest
                    .patch(&one(p), &json!({"role": allowed_role(p, access)?}))?;
            }
            // The organization's can't be removed: it sees nothing instead.
            (Some(p), None) if p["isRemovable"].as_bool() == Some(false) => {
                if p["role"].as_str() != Some("none") {
                    self.rest.patch(&one(p), &json!({"role": "none"}))?;
                }
            }
            (Some(p), None) => match self.rest.delete(&one(p)) {
                Err(e) if not_found(&e) => {}
                other => other?,
            },
            (None, Some(access)) => {
                let Some(address) = plain_address(principal) else {
                    bail!(t!("sync-graph-share-not-an-address"));
                };
                self.rest.post(
                    &Self::p(&Self::permissions_path(calendar)),
                    &json!({
                        "emailAddress": {"address": address},
                        "isRemovable": true,
                        "role": roles_of(access)[0],
                    }),
                )?;
            }
            (None, None) => {}
        }
        Ok(())
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::sync::graph::tests::{Fake, serve};
    use crate::sync::rest::test_server::{Answer, Request, json as answer};

    /// The fake's calendar permissions (`/me/calendars/{id}/calendarPermissions`).
    pub(crate) fn respond(f: &mut Fake, r: &Request, parts: &[&str]) -> Answer {
        let missing = || {
            answer(
                404,
                json!({"error": {"code": "ErrorItemNotFound", "message": "Not found"}}),
            )
        };
        let listed = |f: &Fake, calendar: &str| -> Vec<Value> {
            f.permissions
                .iter()
                .filter(|p| p["calendar"] == calendar)
                .cloned()
                .collect()
        };
        match (r.method.as_str(), parts) {
            ("GET", ["me", "calendars", cal, "calendarPermissions"]) => {
                answer(200, json!({"value": listed(f, cal)}))
            }
            ("POST", ["me", "calendars", cal, "calendarPermissions"]) => {
                let mut p = r.json();
                let address = p["emailAddress"]["address"].as_str().unwrap_or_default();
                if address.ends_with("@outside.example") {
                    return answer(
                        400,
                        json!({"error": {"code": "ErrorInvalidUser", "message": "Not a user"}}),
                    );
                }
                p["id"] = format!("perm{}", f.permissions.len() + 1).into();
                p["calendar"] = (*cal).into();
                p["allowedRoles"] = json!(["none", "freeBusyRead", "limitedRead", "read", "write"]);
                f.permissions.push(p.clone());
                answer(201, p)
            }
            ("PATCH", ["me", "calendars", cal, "calendarPermissions", id]) => {
                let role = r.json()["role"].clone();
                let Some(p) = f
                    .permissions
                    .iter_mut()
                    .find(|p| p["calendar"] == *cal && p["id"] == *id)
                else {
                    return missing();
                };
                let allowed = p["allowedRoles"].as_array().cloned().unwrap_or_default();
                if !allowed.is_empty() && !allowed.contains(&role) {
                    return answer(
                        400,
                        json!({"error": {"code": "ErrorInvalidRequest", "message": "Role not allowed"}}),
                    );
                }
                p["role"] = role;
                answer(200, p.clone())
            }
            ("DELETE", ["me", "calendars", cal, "calendarPermissions", id]) => {
                let before = f.permissions.len();
                f.permissions
                    .retain(|p| !(p["calendar"] == *cal && p["id"] == *id));
                if f.permissions.len() == before {
                    return missing();
                }
                answer(204, Value::Null)
            }
            _ => answer(
                400,
                json!({"error": {"code": "BadRequest", "message": "unknown"}}),
            ),
        }
    }

    #[test]
    fn calendar_permissions_are_read_and_changed() {
        let mut fake = Fake::new();
        fake.permissions = vec![
            json!({"id": "org", "calendar": "cal1", "emailAddress": {"name": "My Organization"},
                   "isRemovable": false, "isInsideOrganization": true, "role": "freeBusyRead",
                   "allowedRoles": ["none", "freeBusyRead", "limitedRead", "read"]}),
            json!({"id": "p-bo", "calendar": "cal1", "emailAddress": {"name": "Bo Berg", "address": "bo@corp.example"},
                   "isRemovable": true, "role": "delegateWithPrivateEventAccess",
                   "allowedRoles": ["none", "freeBusyRead", "limitedRead", "read", "write",
                                    "delegateWithoutPrivateEventAccess", "delegateWithPrivateEventAccess"]}),
            json!({"id": "p-other", "calendar": "cal2", "emailAddress": {"address": "cy@corp.example"}, "role": "read"}),
        ];
        let (server, fake) = serve(fake);
        let s = Session::open(
            &server.base,
            "token",
            native_tls::TlsConnector::new().unwrap(),
        )
        .unwrap();
        let me = "qa@corp.example";
        let list = s.calendar_shares("cal1", me).unwrap();
        let got: Vec<(&str, &str, Access)> = list
            .iter()
            .map(|s| (s.principal.as_str(), s.name.as_str(), s.access))
            .collect();
        assert_eq!(
            got,
            [
                ("id:org", "My Organization", Access::FreeBusy),
                ("bo@corp.example", "Bo Berg", Access::ReadWrite),
            ]
        );
        // A delegate is read & write already: kept a delegate.
        s.share_calendar("cal1", "BO@corp.example", Some(Access::ReadWrite), me)
            .unwrap();
        assert_eq!(
            fake.lock().unwrap().permissions[1]["role"],
            "delegateWithPrivateEventAccess"
        );
        s.share_calendar("cal1", "bo@corp.example", Some(Access::Read), me)
            .unwrap();
        s.share_calendar("cal1", "dee@corp.example", Some(Access::FreeBusy), me)
            .unwrap();
        // The organization can't be removed: it sees nothing instead, and
        // isn't listed then.
        s.share_calendar("cal1", "id:org", None, me).unwrap();
        // Nor given what it isn't allowed.
        assert!(
            s.share_calendar("cal1", "id:org", Some(Access::ReadWrite), me)
                .is_err()
        );
        let list = s.calendar_shares("cal1", me).unwrap();
        let got: Vec<(&str, Access)> = list
            .iter()
            .map(|s| (s.principal.as_str(), s.access))
            .collect();
        assert_eq!(
            got,
            [
                ("bo@corp.example", Access::Read),
                ("dee@corp.example", Access::FreeBusy)
            ]
        );
        {
            let f = fake.lock().unwrap();
            assert_eq!(f.permissions[0]["role"], "none");
            let dee = f
                .permissions
                .iter()
                .find(|p| p["emailAddress"]["address"] == "dee@corp.example")
                .unwrap();
            assert_eq!(dee["role"], "freeBusyRead");
            assert_eq!(dee["isRemovable"], true);
        }
        s.share_calendar("cal1", "bo@corp.example", None, me)
            .unwrap();
        s.share_calendar("cal1", "nobody@corp.example", None, me)
            .unwrap();
        assert_eq!(s.calendar_shares("cal1", me).unwrap().len(), 1);
        // Not with yourself, nor what isn't an address; the server's
        // refusal is said.
        assert!(
            s.share_calendar("cal1", me, Some(Access::Read), me)
                .is_err()
        );
        assert!(
            s.share_calendar("cal1", "dee\"@x", Some(Access::Read), me)
                .is_err()
        );
        assert!(
            s.share_calendar("cal1", "eve@outside.example", Some(Access::Read), me)
                .is_err()
        );
        // The other calendar's are its own.
        assert_eq!(s.calendar_shares("cal2", me).unwrap().len(), 1);
    }
}
