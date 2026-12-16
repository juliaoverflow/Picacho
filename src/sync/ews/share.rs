//! Sharing Exchange calendars and contact folders over EWS: a folder's
//! permission set (`folder:PermissionSet`), read with GetFolder and
//! written back whole with UpdateFolder.
//!
//! A calendar's entries are `CalendarPermission`s, whose levels include
//! free/busy ones (`FreeBusyTimeOnly`, `FreeBusyTimeAndSubjectAndLocation`);
//! other folders' are `Permission`s. Levels that read everything are read
//! here (`Reviewer`, and the authors, who also add their own items); those
//! that change everything are read & write (`Editor`, `PublishingEditor`,
//! `Owner`). A custom entry is read by what it may read and change. New
//! access is written as `FreeBusyTimeOnly`, `Reviewer` or `Editor`; an
//! entry whose level already gives the access chosen is left as it is.
//!
//! The organization (`Default`) and people outside it (`Anonymous`) always
//! have an entry: they're listed while they see something, and stopping
//! sharing with them sets theirs to `None`. Every entry is written back as
//! read, by the identities Exchange gave (SID, address, distinguished
//! user), so those not changed stay as they were; the folder's change key
//! makes Exchange refuse the write if the folder changed meanwhile.
use super::{Session, child, children, esc, find, folder_id, text};
use crate::sync::caldav::Share;
use crate::sync::dav::{Access, plain_address};
use anyhow::{Context, Result, bail, ensure};
use roxmltree::Node;

/// The most entries a folder's permissions are read with: more, and the
/// folder isn't written (what wasn't read would be lost).
const MOST: usize = 5000;
/// What each entry says besides who and its level, in the schema's order
/// (BasePermissionType, then ReadItems).
const FIELDS: [&str; 8] = [
    "CanCreateItems",
    "CanCreateSubFolders",
    "IsFolderOwner",
    "IsFolderVisible",
    "IsFolderContact",
    "EditItems",
    "DeleteItems",
    "ReadItems",
];

/// One entry of a folder's permissions.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Entry {
    sid: String,
    smtp: String,
    name: String,
    /// `Default` or `Anonymous`.
    distinguished: String,
    external: String,
    /// Its fields as read (`FIELDS`), written back for a custom level.
    fields: Vec<(&'static str, String)>,
    level: String,
}

impl Entry {
    fn field(&self, name: &str) -> &str {
        self.fields
            .iter()
            .find(|(n, _)| *n == name)
            .map_or("", |(_, v)| v.as_str())
    }
    /// How Picacho names who it is.
    fn principal(&self) -> String {
        if !self.distinguished.is_empty() {
            self.distinguished.to_ascii_lowercase()
        } else if !self.smtp.is_empty() {
            self.smtp.clone()
        } else if !self.sid.is_empty() {
            format!("sid:{}", self.sid)
        } else {
            format!("external:{}", self.external)
        }
    }
    /// The access it gives, if any.
    fn access(&self) -> Option<Access> {
        match self.level.as_str() {
            "Owner" | "PublishingEditor" | "Editor" => Some(Access::ReadWrite),
            "Reviewer" | "Author" | "NoneditingAuthor" | "PublishingAuthor" => Some(Access::Read),
            "FreeBusyTimeOnly" | "FreeBusyTimeAndSubjectAndLocation" => Some(Access::FreeBusy),
            "None" | "Contributor" => None,
            _ => match (self.field("ReadItems"), self.field("EditItems")) {
                ("FullDetails", "All") => Some(Access::ReadWrite),
                ("FullDetails", _) => Some(Access::Read),
                ("TimeOnly" | "TimeAndSubjectAndLocation", _) => Some(Access::FreeBusy),
                _ => None,
            },
        }
    }
    /// Gives it `level` (none of its own fields then).
    fn set(&mut self, level: &str) {
        self.level = level.to_owned();
        self.fields.clear();
    }
    fn xml(&self, calendar: bool) -> String {
        let tag = if calendar {
            "CalendarPermission"
        } else {
            "Permission"
        };
        let mut x = format!("<t:{tag}><t:UserId>");
        for (name, value) in [
            ("SID", &self.sid),
            ("PrimarySmtpAddress", &self.smtp),
            ("DistinguishedUser", &self.distinguished),
            ("ExternalUserIdentity", &self.external),
        ] {
            if !value.is_empty() {
                x.push_str(&format!("<t:{name}>{}</t:{name}>", esc(value)));
            }
        }
        x.push_str("</t:UserId>");
        if self.level == "Custom" {
            for (name, value) in &self.fields {
                x.push_str(&format!("<t:{name}>{}</t:{name}>", esc(value)));
            }
        }
        let level = if calendar {
            "CalendarPermissionLevel"
        } else {
            "PermissionLevel"
        };
        x.push_str(&format!(
            "<t:{level}>{}</t:{level}></t:{tag}>",
            esc(&self.level)
        ));
        x
    }
}

/// A folder's permissions, as read.
#[derive(Debug, Default)]
struct Permissions {
    id: String,
    change_key: String,
    /// The folder's element (`CalendarFolder`, `ContactsFolder`…), which
    /// the change is written in.
    kind: String,
    entries: Vec<Entry>,
}

impl Permissions {
    fn calendar(&self) -> bool {
        self.kind == "CalendarFolder"
    }
    /// The level `access` is written as.
    fn level(&self, access: Access) -> Result<&'static str> {
        Ok(match access {
            Access::FreeBusy if self.calendar() => "FreeBusyTimeOnly",
            Access::FreeBusy => bail!(t!("sync-ews-share-only-calendars-have-free-busy")),
            Access::Read => "Reviewer",
            // Offered for Tuta alone: never more here than read and write.
            Access::ReadWrite | Access::Share => "Editor",
        })
    }
    fn xml(&self) -> String {
        let calendar = self.calendar();
        let list = if calendar {
            "CalendarPermissions"
        } else {
            "Permissions"
        };
        let entries: String = self.entries.iter().map(|e| e.xml(calendar)).collect();
        format!(
            r#"<m:UpdateFolder><m:FolderChanges><t:FolderChange><t:FolderId Id="{}" ChangeKey="{}"/><t:Updates><t:SetFolderField><t:FieldURI FieldURI="folder:PermissionSet"/><t:{kind}><t:PermissionSet><t:{list}>{entries}</t:{list}></t:PermissionSet></t:{kind}></t:SetFolderField></t:Updates></t:FolderChange></m:FolderChanges></m:UpdateFolder>"#,
            esc(&self.id),
            esc(&self.change_key),
            kind = self.kind,
        )
    }
}

/// Whether `s` is a word EWS writes (a level, a field's value), not
/// something that could be more than that in XML.
fn word(s: &str) -> bool {
    !s.is_empty() && s.len() <= 64 && s.chars().all(|c| c.is_ascii_alphanumeric())
}

/// A GetFolder answer's folder and its permissions.
fn parse(answer: &str) -> Result<Permissions> {
    let doc = roxmltree::Document::parse(answer)?;
    let folders = find(doc.root(), "Folders").context(t!("sync-ews-share-no-such-folder"))?;
    let folder = folders
        .children()
        .find(|n| n.is_element())
        .context(t!("sync-ews-share-no-such-folder"))?;
    let kind = folder.tag_name().name().to_owned();
    ensure!(
        matches!(
            kind.as_str(),
            "CalendarFolder" | "ContactsFolder" | "Folder"
        ),
        t!("sync-ews-share-this-folder-isnt-shared")
    );
    let id_node = child(folder, "FolderId").context(t!("sync-ews-share-no-such-folder"))?;
    let mut out = Permissions {
        id: id_node.attribute("Id").unwrap_or_default().to_owned(),
        change_key: id_node
            .attribute("ChangeKey")
            .unwrap_or_default()
            .to_owned(),
        kind,
        entries: Vec::new(),
    };
    ensure!(!out.id.is_empty(), t!("sync-ews-share-no-such-folder"));
    let set = child(folder, "PermissionSet");
    let list: Vec<Node> = set
        .into_iter()
        .flat_map(|s| s.children())
        .filter(|n| matches!(n.tag_name().name(), "CalendarPermissions" | "Permissions"))
        .flat_map(|l| l.children())
        .filter(|n| matches!(n.tag_name().name(), "CalendarPermission" | "Permission"))
        .collect();
    ensure!(
        list.len() <= MOST,
        t!("sync-ews-share-too-many-entries", most = MOST)
    );
    for p in list {
        let user = child(p, "UserId");
        let id = |name: &str| user.map(|u| text(u, name)).unwrap_or_default();
        let level = children(p, "CalendarPermissionLevel")
            .chain(children(p, "PermissionLevel"))
            .find_map(|n| n.text())
            .unwrap_or("None")
            .trim()
            .to_owned();
        let fields = FIELDS
            .iter()
            .filter_map(|name| Some((*name, child(p, name)?.text()?.trim().to_owned())))
            .filter(|(_, v)| word(v))
            .collect();
        let entry = Entry {
            sid: id("SID"),
            smtp: id("PrimarySmtpAddress"),
            name: id("DisplayName"),
            distinguished: id("DistinguishedUser"),
            external: id("ExternalUserIdentity"),
            fields,
            level: if word(&level) { level } else { "None".into() },
        };
        // Exchange names each entry somehow; one it doesn't can't be
        // written back.
        ensure!(
            [
                &entry.sid,
                &entry.smtp,
                &entry.distinguished,
                &entry.external
            ]
            .iter()
            .any(|s| !s.is_empty()),
            t!("sync-ews-share-an-entry-names-no-one")
        );
        out.entries.push(entry);
    }
    Ok(out)
}

impl Session {
    fn permissions(&self, folder: &str) -> Result<Permissions> {
        let answer = self.call(
            &format!(
                r#"<m:GetFolder><m:FolderShape><t:BaseShape>IdOnly</t:BaseShape><t:AdditionalProperties><t:FieldURI FieldURI="folder:PermissionSet"/></t:AdditionalProperties></m:FolderShape><m:FolderIds>{}</m:FolderIds></m:GetFolder>"#,
                folder_id(folder)
            ),
            &[],
        )?;
        parse(&answer)
    }

    /// Who `folder` (an id, or `calendar`/`contacts`) is shared with;
    /// `me`, the mailbox's own address, isn't a share.
    pub fn folder_shares(&self, folder: &str, me: &str) -> Result<Vec<Share>> {
        let p = self.permissions(folder)?;
        Ok(p.entries
            .iter()
            .filter(|e| e.smtp.is_empty() || !e.smtp.eq_ignore_ascii_case(me))
            .filter_map(|e| {
                let access = e.access()?;
                let name = match e.distinguished.as_str() {
                    "Default" => t!("sync-ews-share-everyone-in-your-organization").to_owned(),
                    "Anonymous" => t!("sync-ews-share-people-outside-your-organization").to_owned(),
                    _ => e.name.clone(),
                };
                Some(Share {
                    principal: e.principal(),
                    name,
                    addresses: if e.smtp.is_empty() {
                        Vec::new()
                    } else {
                        vec![e.smtp.clone()]
                    },
                    access,
                })
            })
            .collect())
    }

    /// Shares `folder` with `principal` (an address, or an entry as
    /// listed) with `access`; `None` stops sharing it with them.
    pub fn share_folder(
        &self,
        folder: &str,
        principal: &str,
        access: Option<Access>,
        me: &str,
    ) -> Result<()> {
        ensure!(
            !principal.eq_ignore_ascii_case(me),
            t!("sync-ews-share-its-yours-already")
        );
        let mut p = self.permissions(folder)?;
        let at = p
            .entries
            .iter()
            .position(|e| e.principal().eq_ignore_ascii_case(principal));
        match (at, access) {
            (Some(i), Some(access)) => {
                if p.entries[i].access() == Some(access) {
                    return Ok(());
                }
                let level = p.level(access)?;
                p.entries[i].set(level);
            }
            (Some(i), None) => {
                if !p.entries[i].distinguished.is_empty() {
                    if p.entries[i].access().is_none() {
                        return Ok(());
                    }
                    p.entries[i].set("None");
                } else {
                    p.entries.remove(i);
                }
            }
            (None, Some(access)) => {
                let Some(address) = plain_address(principal) else {
                    bail!(t!("sync-ews-share-not-an-address"));
                };
                let level = p.level(access)?;
                p.entries.push(Entry {
                    smtp: address,
                    level: level.to_owned(),
                    ..Default::default()
                });
            }
            (None, None) => return Ok(()),
        }
        self.call(&p.xml(), &[])?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CALENDAR: &str = r#"<s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/"><s:Body><m:GetFolderResponse xmlns:m="http://schemas.microsoft.com/exchange/services/2006/messages" xmlns:t="http://schemas.microsoft.com/exchange/services/2006/types"><m:ResponseMessages><m:GetFolderResponseMessage ResponseClass="Success"><m:ResponseCode>NoError</m:ResponseCode><m:Folders><t:CalendarFolder><t:FolderId Id="AAMkCal=" ChangeKey="ck1"/><t:PermissionSet><t:CalendarPermissions>
<t:CalendarPermission><t:UserId><t:DistinguishedUser>Default</t:DistinguishedUser></t:UserId><t:CanCreateItems>false</t:CanCreateItems><t:CanCreateSubFolders>false</t:CanCreateSubFolders><t:IsFolderOwner>false</t:IsFolderOwner><t:IsFolderVisible>false</t:IsFolderVisible><t:IsFolderContact>false</t:IsFolderContact><t:EditItems>None</t:EditItems><t:DeleteItems>None</t:DeleteItems><t:ReadItems>TimeOnly</t:ReadItems><t:CalendarPermissionLevel>FreeBusyTimeOnly</t:CalendarPermissionLevel></t:CalendarPermission>
<t:CalendarPermission><t:UserId><t:DistinguishedUser>Anonymous</t:DistinguishedUser></t:UserId><t:CalendarPermissionLevel>None</t:CalendarPermissionLevel></t:CalendarPermission>
<t:CalendarPermission><t:UserId><t:SID>S-1-5-21-1</t:SID><t:PrimarySmtpAddress>bo@corp.example</t:PrimarySmtpAddress><t:DisplayName>Bo Berg</t:DisplayName></t:UserId><t:CalendarPermissionLevel>Reviewer</t:CalendarPermissionLevel></t:CalendarPermission>
<t:CalendarPermission><t:UserId><t:SID>S-1-5-21-2</t:SID><t:DisplayName>Cy (left)</t:DisplayName></t:UserId><t:CanCreateItems>true</t:CanCreateItems><t:CanCreateSubFolders>false</t:CanCreateSubFolders><t:IsFolderOwner>false</t:IsFolderOwner><t:IsFolderVisible>true</t:IsFolderVisible><t:IsFolderContact>false</t:IsFolderContact><t:EditItems>All</t:EditItems><t:DeleteItems>Owned</t:DeleteItems><t:ReadItems>FullDetails</t:ReadItems><t:CalendarPermissionLevel>Custom</t:CalendarPermissionLevel></t:CalendarPermission>
</t:CalendarPermissions></t:PermissionSet></t:CalendarFolder></m:Folders></m:GetFolderResponseMessage></m:ResponseMessages></m:GetFolderResponse></s:Body></s:Envelope>"#;

    #[test]
    fn permissions_are_read_as_access() -> Result<()> {
        let p = parse(CALENDAR)?;
        assert!(p.calendar());
        assert_eq!((p.id.as_str(), p.change_key.as_str()), ("AAMkCal=", "ck1"));
        let got: Vec<(String, Option<Access>)> = p
            .entries
            .iter()
            .map(|e| (e.principal(), e.access()))
            .collect();
        assert_eq!(
            got,
            [
                ("default".into(), Some(Access::FreeBusy)),
                ("anonymous".into(), None),
                ("bo@corp.example".into(), Some(Access::Read)),
                ("sid:S-1-5-21-2".into(), Some(Access::ReadWrite)),
            ]
        );
        Ok(())
    }

    #[test]
    fn permissions_are_written_back_as_read() -> Result<()> {
        let mut p = parse(CALENDAR)?;
        let xml = p.xml();
        assert!(xml.contains(r#"<t:FolderId Id="AAMkCal=" ChangeKey="ck1"/>"#));
        assert!(xml.contains("<t:CalendarFolder><t:PermissionSet><t:CalendarPermissions>"));
        // Known levels alone; a custom one with its fields, in order.
        assert!(xml.contains("<t:CalendarPermission><t:UserId><t:DistinguishedUser>Default</t:DistinguishedUser></t:UserId><t:CalendarPermissionLevel>FreeBusyTimeOnly</t:CalendarPermissionLevel></t:CalendarPermission>"));
        assert!(xml.contains("<t:UserId><t:SID>S-1-5-21-1</t:SID><t:PrimarySmtpAddress>bo@corp.example</t:PrimarySmtpAddress></t:UserId><t:CalendarPermissionLevel>Reviewer</t:CalendarPermissionLevel>"));
        assert!(xml.contains("<t:UserId><t:SID>S-1-5-21-2</t:SID></t:UserId><t:CanCreateItems>true</t:CanCreateItems><t:CanCreateSubFolders>false</t:CanCreateSubFolders><t:IsFolderOwner>false</t:IsFolderOwner><t:IsFolderVisible>true</t:IsFolderVisible><t:IsFolderContact>false</t:IsFolderContact><t:EditItems>All</t:EditItems><t:DeleteItems>Owned</t:DeleteItems><t:ReadItems>FullDetails</t:ReadItems><t:CalendarPermissionLevel>Custom</t:CalendarPermissionLevel>"));
        assert!(
            roxmltree::Document::parse(&format!(
                r#"<x xmlns:m="{}" xmlns:t="{}">{xml}</x>"#,
                super::super::MESSAGES,
                super::super::TYPES
            ))
            .is_ok()
        );
        // A changed entry loses its custom fields.
        p.entries[3].set("Reviewer");
        assert!(p.xml().contains("<t:UserId><t:SID>S-1-5-21-2</t:SID></t:UserId><t:CalendarPermissionLevel>Reviewer</t:CalendarPermissionLevel>"));
        // A contact folder's are Permissions, without free/busy.
        p.kind = "ContactsFolder".into();
        assert!(
            p.xml()
                .contains("<t:ContactsFolder><t:PermissionSet><t:Permissions><t:Permission>")
        );
        assert!(p.level(Access::FreeBusy).is_err());
        Ok(())
    }

    #[test]
    fn hostile_answers_are_refused_or_kept_as_words() {
        // An entry naming no one couldn't be written back.
        let nameless = CALENDAR.replace("<t:DistinguishedUser>Anonymous</t:DistinguishedUser>", "");
        assert!(parse(&nameless).is_err());
        // A level that isn't a word is no access, and isn't written as given.
        let odd = CALENDAR.replace(
            "<t:CalendarPermissionLevel>Reviewer</t:CalendarPermissionLevel>",
            "<t:CalendarPermissionLevel>Rev&lt;/t:x&gt;</t:CalendarPermissionLevel>",
        );
        let p = parse(&odd).unwrap();
        assert_eq!(p.entries[2].level, "None");
        assert!(!p.xml().contains("</t:x>"));
        // Identities are escaped.
        let mut p = parse(CALENDAR).unwrap();
        p.entries[2].smtp = "a<b@c".into();
        assert!(p.xml().contains("a&lt;b@c"));
        // Not a folder that's shared.
        assert!(parse(&CALENDAR.replace("CalendarFolder>", "SearchFolder>")).is_err());
        let many = format!(
            "<m:Folders><t:CalendarFolder xmlns:t=\"t\"><t:FolderId Id=\"x\"/><t:PermissionSet><t:CalendarPermissions>{}</t:CalendarPermissions></t:PermissionSet></t:CalendarFolder></m:Folders>",
            "<t:CalendarPermission><t:UserId><t:SID>S</t:SID></t:UserId></t:CalendarPermission>"
                .repeat(MOST + 1)
        );
        let many = format!("<r xmlns:m=\"m\">{many}</r>");
        assert!(parse(&many).is_err());
    }
}
