//! Delegates (calendar proxies, `dav::proxy`): the people the account lets
//! read or change its calendars, and those who let the account read or
//! change theirs, whose calendars are then read beside its own.
use super::{Calendar, Server, client, from_collection, shows_items};
use crate::sync::dav;
use anyhow::{Context, Result, bail, ensure};

/// The most calendars read from other people's homes in one sync.
const MOST_DELEGATED: usize = 100;

/// Someone in a delegation: a delegate of the account, or someone the
/// account is a delegate of.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Delegate {
    /// Their principal, as the server names it.
    pub principal: String,
    pub name: String,
    pub addresses: Vec<String>,
    /// They may change the calendars (else only read them).
    pub writes: bool,
}

impl Delegate {
    /// What to call them: their name, else their address, else their
    /// principal.
    pub fn label(&self) -> String {
        if !self.name.is_empty() {
            self.name.clone()
        } else if let Some(a) = self.addresses.first() {
            a.clone()
        } else {
            self.principal.clone()
        }
    }
}

/// Whether two principal hrefs name the same principal on `base`'s server.
fn same(a: &str, b: &str, base: &url::Url) -> bool {
    match (base.join(a), base.join(b)) {
        (Ok(a), Ok(b)) => {
            a.origin() == b.origin()
                && a.path().trim_end_matches('/') == b.path().trim_end_matches('/')
        }
        _ => a == b,
    }
}

/// `hrefs` (each with whether they write) with their names and
/// addresses, from what was read of them (`info`).
fn named(
    base: &url::Url,
    info: &[dav::proxy::PrincipalInfo],
    hrefs: Vec<(String, bool)>,
) -> Vec<Delegate> {
    hrefs
        .into_iter()
        .map(|(href, writes)| {
            let found = info.iter().find(|i| same(&i.href, &href, base));
            Delegate {
                name: found.map(|f| f.name.clone()).unwrap_or_default(),
                addresses: found.map(|f| f.addresses.clone()).unwrap_or_default(),
                principal: href,
                writes,
            }
        })
        .collect()
}

/// Those `write` and `read` list, each once: write access wins.
fn merged(base: &url::Url, write: Vec<String>, read: Vec<String>) -> Vec<(String, bool)> {
    let mut out: Vec<(String, bool)> = write.into_iter().map(|h| (h, true)).collect();
    for h in read {
        if !out.iter().any(|(o, _)| same(o, &h, base)) {
            out.push((h, false));
        }
    }
    out
}

/// The account's delegates. Fails where the server has no delegation.
pub fn delegates(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
) -> Result<Vec<Delegate>> {
    let c = client(server, password, tls)?;
    let (_, me) = c.principal(&dav::start_url(&server.url, "caldav")?)?;
    let groups = c.proxy_groups(&me)?;
    ensure!(
        groups.read.is_some() || groups.write.is_some(),
        t!("sync-caldav-proxy-the-server-has-no-delegates")
    );
    // Each group's members with their names, by one request where the
    // server expands `group-member-set` (RFC 3253 §3.8).
    let mut info = Vec::new();
    let mut members = |g: &Option<url::Url>| -> Result<Vec<String>> {
        let Some(g) = g else {
            return Ok(Vec::new());
        };
        let (hrefs, found) = c
            .principals_named(g, &[("group-member-set", dav::DAV)])?
            .pop()
            .unwrap_or_default();
        info.extend(found);
        Ok(hrefs)
    };
    let (write, read) = (members(&groups.write)?, members(&groups.read)?);
    let all = merged(&me, write, read);
    let hrefs: Vec<String> = all.iter().map(|(h, _)| h.clone()).collect();
    c.complete(&me, &hrefs, &mut info);
    Ok(named(&me, &info, all))
}

/// Makes `principal` the account's delegate, who may change its calendars
/// (`Some(true)`) or only read them (`Some(false)`); `None` makes them no
/// delegate.
pub fn set_delegate(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    principal: &str,
    writes: Option<bool>,
) -> Result<()> {
    let c = client(server, password, tls)?;
    let (_, me) = c.principal(&dav::start_url(&server.url, "caldav")?)?;
    ensure!(
        !same(principal, me.as_str(), &me),
        t!("sync-caldav-proxy-not-your-own-delegate")
    );
    let groups = c.proxy_groups(&me)?;
    for (group, wanted) in [
        (&groups.read, writes == Some(false)),
        (&groups.write, writes == Some(true)),
    ] {
        let Some(group) = group else {
            if wanted {
                bail!(t!("sync-caldav-proxy-the-server-has-no-delegates"));
            }
            continue;
        };
        let mut members = c.group_members(group)?;
        let had = members.iter().any(|m| same(m, principal, &me));
        members.retain(|m| !same(m, principal, &me));
        if wanted {
            members.push(principal.to_owned());
        }
        if had || wanted {
            c.set_group_members(group, &members)
                .context(t!("sync-caldav-proxy-the-server-didnt-change-it"))?;
        }
    }
    Ok(())
}

/// Those `me` is a read and a write delegate of, and what was read of
/// them, by one `expand-property` report where the server answers it.
fn proxies_for(
    c: &dav::Client,
    me: &url::Url,
) -> Result<(Vec<String>, Vec<String>, Vec<dav::proxy::PrincipalInfo>)> {
    let mut found = c.principals_named(
        me,
        &[
            ("calendar-proxy-read-for", dav::sharing::CALENDARSERVER),
            ("calendar-proxy-write-for", dav::sharing::CALENDARSERVER),
        ],
    )?;
    let (write, write_info) = found.pop().unwrap_or_default();
    let (read, mut info) = found.pop().unwrap_or_default();
    info.extend(write_info);
    Ok((read, write, info))
}

/// Those who made the account their delegate.
pub fn delegators(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
) -> Result<Vec<Delegate>> {
    let c = client(server, password, tls)?;
    let (_, me) = c.principal(&dav::start_url(&server.url, "caldav")?)?;
    let (read, write, mut info) = proxies_for(&c, &me)?;
    let all = merged(&me, write, read);
    let hrefs: Vec<String> = all.iter().map(|(h, _)| h.clone()).collect();
    c.complete(&me, &hrefs, &mut info);
    Ok(named(&me, &info, all))
}

/// The calendars of `wanted` (principals the account is a delegate of;
/// others left out), each named with its owner's name, changeable only
/// where the account is their write delegate and the server lets it.
pub fn delegated_calendars(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    wanted: &[String],
) -> Result<Vec<Calendar>> {
    if wanted.is_empty() {
        return Ok(Vec::new());
    }
    let c = client(server, password, tls)?;
    let (_, me) = c.principal(&dav::start_url(&server.url, "caldav")?)?;
    let (read, write, mut info) = proxies_for(&c, &me)?;
    let shown: Vec<(String, bool)> = merged(&me, write, read)
        .into_iter()
        .filter(|(h, _)| wanted.iter().any(|w| same(w, h, &me)))
        .collect();
    let hrefs: Vec<String> = shown.iter().map(|(h, _)| h.clone()).collect();
    c.complete(&me, &hrefs, &mut info);
    let mut out: Vec<Calendar> = Vec::new();
    for (href, writes) in shown {
        let Some(info) = info.iter().find(|i| same(&i.href, &href, &me)) else {
            continue;
        };
        let owner = Delegate {
            principal: href,
            name: info.name.clone(),
            addresses: info.addresses.clone(),
            writes,
        };
        for home in &info.calendar_homes {
            // One home failing is that home's trouble.
            let Ok(found) = c.calendars_at(home) else {
                continue;
            };
            for collection in found.into_iter().filter(shows_items) {
                if out.len() >= MOST_DELEGATED {
                    return Ok(out);
                }
                let mut cal = from_collection(collection);
                if out.iter().any(|o| o.href == cal.href) {
                    continue;
                }
                cal.name = format!("{} ({})", cal.name, owner.label());
                cal.writable &= owner.writes;
                cal.no_sharing = true;
                cal.joined = false;
                cal.keeps_default_alarms = false;
                cal.delegated_by = owner.principal.clone();
                cal.delegated_address = owner.addresses.first().cloned().unwrap_or_default();
                cal.delegated_name = owner.name.clone();
                out.push(cal);
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
#[path = "proxy_tests.rs"]
mod tests;
