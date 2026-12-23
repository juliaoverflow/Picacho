//! Duplicate contacts: cards that seem to be the same person (sharing an
//! email address, a phone number, or a full name), found across every
//! address book, and merged into one card holding what each had.
use super::*;
use crate::sync::carddav::Card;
use std::collections::{HashMap, HashSet};

/// A phone number to compare: its digits, the last nine where it has more
/// (so `+46 70 123 45 67` and `070-123 45 67` are the same number). Too
/// short a number (an extension) isn't compared.
pub(crate) fn phone_key(phone: &str) -> Option<String> {
    let digits: String = phone.chars().filter(char::is_ascii_digit).collect();
    if digits.len() < 6 {
        return None;
    }
    Some(digits[digits.len().saturating_sub(9)..].to_owned())
}

/// A name to compare: its words, lowercase and in order of the alphabet
/// (`López, Ana` is `Ana López`). Only names of two words or more are,
/// so two cards for "Mom" or "Support" aren't taken for one person.
fn name_key(name: &str) -> Option<String> {
    let lower = name.to_lowercase();
    let mut words: Vec<&str> = lower
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    if words.len() < 2 {
        return None;
    }
    words.sort_unstable();
    Some(words.join(" "))
}

/// The cards of `cards` that seem to be the same person, as sets of their
/// places in it (two or more each, in order). Groups are never anyone's
/// duplicate, nor is a card of one already in the set (the same UID).
pub fn duplicate_groups(cards: &[Card]) -> Vec<Vec<usize>> {
    fn root(parent: &mut [usize], i: usize) -> usize {
        let mut r = i;
        while parent[r] != r {
            r = parent[r];
        }
        let mut i = i;
        while parent[i] != r {
            let next = parent[i];
            parent[i] = r;
            i = next;
        }
        r
    }
    let mut parent: Vec<usize> = (0..cards.len()).collect();
    let mut first: HashMap<String, usize> = HashMap::new();
    for (i, card) in cards.iter().enumerate() {
        if card.group {
            continue;
        }
        let keys = card
            .emails
            .iter()
            .map(|e| e.trim().to_lowercase())
            .filter(|e| !e.is_empty())
            .map(|e| format!("e:{e}"))
            .chain(
                card.phones
                    .iter()
                    .filter_map(|p| phone_key(p))
                    .map(|p| format!("p:{p}")),
            )
            .chain(name_key(&card.name).map(|n| format!("n:{n}")));
        for key in keys {
            match first.get(&key) {
                Some(&j) => {
                    let (a, b) = (root(&mut parent, i), root(&mut parent, j));
                    if a != b {
                        parent[a.max(b)] = a.min(b);
                    }
                }
                None => {
                    first.insert(key, i);
                }
            }
        }
    }
    let mut sets: Vec<Vec<usize>> = Vec::new();
    let mut at: HashMap<usize, usize> = HashMap::new();
    for i in 0..cards.len() {
        let r = root(&mut parent, i);
        match at.get(&r) {
            Some(&k) => sets[k].push(i),
            None => {
                at.insert(r, sets.len());
                sets.push(vec![i]);
            }
        }
    }
    sets.into_iter()
        .filter(|set| {
            set.iter()
                .map(|&i| cards[i].uid.as_str())
                .collect::<HashSet<_>>()
                .len()
                > 1
        })
        .collect()
}

/// How much a card holds, to keep the fullest as the one the others are
/// merged into.
fn fullness(card: &Card) -> usize {
    let filled = |s: &str| usize::from(!s.trim().is_empty());
    card.emails.len()
        + card.phones.len()
        + card.addresses.len()
        + card.urls.len()
        + card.nicknames.len()
        + card.impps.len()
        + filled(&card.name)
        + filled(&card.org)
        + filled(&card.title)
        + filled(&card.note)
        + filled(&card.birthday)
        + filled(&card.photo)
        + filled(&card.anniversary)
}

/// Which of `cards` the others are merged into: one on a server first (it
/// stays in sync there), then the fullest, then the first.
pub fn keeper(cards: &[Card]) -> usize {
    (0..cards.len())
        .max_by_key(|&i| {
            (
                crate::manage::backend::contacts::from_server(&cards[i]),
                fullness(&cards[i]),
                std::cmp::Reverse(i),
            )
        })
        .unwrap_or(0)
}

/// `cards` as one card: the keeper (`keeper`) with every other's email
/// addresses, numbers, postal addresses, web pages and other lists added
/// where it hasn't them, what it leaves empty filled in from the others,
/// and their notes added to its own.
pub fn merged(cards: &[Card]) -> Card {
    // Every card's properties as its vCard has them, kept from before
    // they were read or not.
    let cards: Vec<Card> = cards
        .iter()
        .cloned()
        .map(|mut c| {
            crate::sync::carddav::upgrade(&mut c);
            c
        })
        .collect();
    let cards = cards.as_slice();
    let k = keeper(cards);
    let mut out = cards.get(k).cloned().unwrap_or_default();
    fn add_all(to: &mut Vec<String>, from: &[String], same: impl Fn(&str, &str) -> bool) {
        for v in from {
            if !v.trim().is_empty() && !to.iter().any(|t| same(t, v)) {
                to.push(v.clone());
            }
        }
    }
    fn add_pairs(to: &mut Vec<(String, String)>, from: &[(String, String)]) {
        for v in from {
            if !to.contains(v) {
                to.push(v.clone());
            }
        }
    }
    fn fill(to: &mut String, from: &str) {
        if to.trim().is_empty() && !from.trim().is_empty() {
            *to = from.to_owned();
        }
    }
    let exact = |a: &str, b: &str| a == b;
    let caseless = |a: &str, b: &str| a.trim().eq_ignore_ascii_case(b.trim());
    for (i, other) in cards.iter().enumerate() {
        if i == k {
            continue;
        }
        fill(&mut out.name, &other.name);
        add_all(&mut out.emails, &other.emails, caseless);
        add_all(&mut out.phones, &other.phones, |a, b| {
            match (phone_key(a), phone_key(b)) {
                (Some(x), Some(y)) => x == y,
                _ => a.trim() == b.trim(),
            }
        });
        add_all(&mut out.addresses, &other.addresses, caseless);
        add_all(&mut out.nicknames, &other.nicknames, caseless);
        add_all(&mut out.urls, &other.urls, exact);
        add_all(&mut out.impps, &other.impps, caseless);
        add_all(&mut out.pronouns, &other.pronouns, caseless);
        add_all(&mut out.contact_uris, &other.contact_uris, exact);
        add_pairs(&mut out.related, &other.related);
        add_pairs(&mut out.social, &other.social);
        // Labels go with the values merged; a value's own stay.
        for (list, from) in [
            (&mut out.email_types, &other.email_types),
            (&mut out.phone_types, &other.phone_types),
            (&mut out.address_types, &other.address_types),
        ] {
            for (value, types) in from {
                if !list.iter().any(|(v, _)| v.eq_ignore_ascii_case(value)) {
                    list.push((value.clone(), types.clone()));
                }
            }
        }
        add_pairs(&mut out.alt_names, &other.alt_names);
        add_all(&mut out.keys, &other.keys, exact);
        add_all(&mut out.categories, &other.categories, caseless);
        add_all(&mut out.langs, &other.langs, caseless);
        add_all(&mut out.fb_urls, &other.fb_urls, exact);
        add_all(&mut out.cal_uris, &other.cal_uris, exact);
        add_all(&mut out.cal_adr_uris, &other.cal_adr_uris, caseless);
        add_all(&mut out.org_directories, &other.org_directories, exact);
        add_pairs(&mut out.expertise, &other.expertise);
        add_pairs(&mut out.hobbies, &other.hobbies);
        add_pairs(&mut out.interests, &other.interests);
        add_pairs(&mut out.js_props, &other.js_props);
        fill(&mut out.logo, &other.logo);
        fill(&mut out.sound, &other.sound);
        fill(&mut out.role, &other.role);
        fill(&mut out.geo, &other.geo);
        fill(&mut out.tz, &other.tz);
        if out.gender.is_empty() && out.gender_identity.is_empty() {
            out.gender = other.gender.clone();
            out.gender_identity = other.gender_identity.clone();
        }
        fill(&mut out.org, &other.org);
        fill(&mut out.title, &other.title);
        fill(&mut out.birthday, &other.birthday);
        fill(&mut out.anniversary, &other.anniversary);
        fill(&mut out.gram_gender, &other.gram_gender);
        fill(&mut out.language, &other.language);
        fill(&mut out.birth_place, &other.birth_place);
        fill(&mut out.death_place, &other.death_place);
        fill(&mut out.death_date, &other.death_date);
        if out.photo.trim().is_empty() && !other.photo.trim().is_empty() {
            out.photo = other.photo.clone();
            out.photo_blob = other.photo_blob.clone();
            out.photo_read = other.photo_read.clone();
        }
        let note = other.note.trim();
        if !note.is_empty() && !out.note.contains(note) {
            out.note = if out.note.trim().is_empty() {
                note.to_owned()
            } else {
                format!("{}\n\n{note}", out.note.trim_end())
            };
        }
    }
    out
}

impl Backend {
    /// Contacts across every address book that seem to be the same person,
    /// each set with the card the others would be merged into first.
    pub fn duplicate_contacts(&self) -> Vec<Vec<Card>> {
        let cards = self.contacts();
        duplicate_groups(&cards)
            .into_iter()
            .map(|set| {
                let mut set: Vec<Card> = set.into_iter().map(|i| cards[i].clone()).collect();
                let k = keeper(&set);
                set.swap(0, k);
                set
            })
            .collect()
    }

    /// Merges the contacts `uids` into one (`merged`): it is saved where the
    /// card kept is, the others are deleted, and groups that had any of
    /// them have the one kept instead. Returns the card as saved.
    pub fn merge_contacts(&self, uids: &[String]) -> Result<Card> {
        let all = self.contacts();
        let mut cards: Vec<Card> = Vec::new();
        for uid in uids {
            if let Some(card) = all.iter().find(|c| &c.uid == uid)
                && !cards.iter().any(|c| c.uid == card.uid)
            {
                cards.push(card.clone());
            }
        }
        ensure!(
            cards.len() >= 2,
            t!("manage-contacts-merge-choose-two-or-more")
        );
        let card = merged(&cards);
        let kept = card.uid.clone();
        let saved = self.save_contact(card)?;
        let gone: HashSet<String> = cards
            .iter()
            .map(|c| c.uid.clone())
            .filter(|u| *u != kept)
            .collect();
        for uid in &gone {
            self.delete_contact(uid)?;
        }
        for mut group in self
            .contacts()
            .into_iter()
            .filter(|c| c.group && c.members.iter().any(|m| gone.contains(m)))
        {
            let mut members: Vec<String> = Vec::new();
            for m in std::mem::take(&mut group.members) {
                let m = if gone.contains(&m) {
                    saved.uid.clone()
                } else {
                    m
                };
                if !members.contains(&m) {
                    members.push(m);
                }
            }
            group.members = members;
            self.save_contact(group)?;
        }
        Ok(saved)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(uid: &str, name: &str, emails: &[&str], phones: &[&str]) -> Card {
        Card {
            uid: uid.into(),
            name: name.into(),
            emails: emails.iter().map(|e| e.to_string()).collect(),
            phones: phones.iter().map(|p| p.to_string()).collect(),
            ..Default::default()
        }
    }

    #[test]
    fn duplicates_are_found_by_address_number_or_full_name() {
        let cards = [
            card("1", "Ana López", &["ana@example.org"], &[]),
            card("2", "Bo Ek", &[], &["+46 70 123 45 67"]),
            card("3", "Ana", &["ANA@example.org"], &[]),
            card("4", "Robert Ek", &[], &["070-123 45 67"]),
            card("5", "López, Ana", &["ana.l@work.example"], &[]),
            card("6", "Mom", &[], &[]),
            card("7", "Mom", &[], &[]),
            card("8", "Cy Ng", &["cy@example.net"], &[]),
            Card {
                group: true,
                ..card("9", "Ana López", &[], &[])
            },
        ];
        assert_eq!(duplicate_groups(&cards), [vec![0, 2, 4], vec![1, 3]]);
    }

    #[test]
    fn duplicates_merge_into_the_fullest_server_card() {
        let mut a = card("a", "Ana", &["ana@example.org"], &["+46 70 1234567"]);
        a.note = "Met at the fair".into();
        let mut b = card(
            "b",
            "Ana López",
            &["Ana@Example.org", "ana@work.example"],
            &["070-123 45 67", "08-555 55"],
        );
        b.href = "/book/b.vcf".into();
        b.org = "Pinal".into();
        b.note = "Likes tea".into();
        b.birthday = "1990-01-31".into();
        let mut c = card("c", "", &[], &[]);
        c.title = "Engineer".into();
        c.note = "Met at the fair".into();
        let cards = [a, b, c];
        assert_eq!(keeper(&cards), 1, "on the server");
        let m = merged(&cards);
        assert_eq!(m.uid, "b");
        assert_eq!(m.href, "/book/b.vcf");
        assert_eq!(m.name, "Ana López");
        assert_eq!(m.emails, ["Ana@Example.org", "ana@work.example"]);
        assert_eq!(m.phones, ["070-123 45 67", "08-555 55"]);
        assert_eq!(m.org, "Pinal");
        assert_eq!(m.title, "Engineer");
        assert_eq!(m.birthday, "1990-01-31");
        assert_eq!(m.note, "Likes tea\n\nMet at the fair");
    }

    #[test]
    fn contacts_kept_here_are_merged_and_their_groups_follow() -> Result<()> {
        let path = crate::sys::temp_dir().join(format!("picacho-merge-{}", uuid::Uuid::new_v4()));
        let b = Backend::new(Arc::new(Store::open(&path)?));
        for c in [
            card("a", "Ana López", &["ana@example.org"], &[]),
            card("b", "Ana", &["ana@example.org", "ana@work.example"], &[]),
            card("c", "Cy Ng", &["cy@example.net"], &[]),
            Card {
                group: true,
                members: vec!["b".into(), "c".into(), "a".into()],
                ..card("g", "Friends", &[], &[])
            },
        ] {
            b.save_contact(c)?;
        }
        let dups = b.duplicate_contacts();
        assert_eq!(dups.len(), 1);
        let uids: Vec<String> = dups[0].iter().map(|c| c.uid.clone()).collect();
        assert_eq!(uids.len(), 2);
        let kept = b.merge_contacts(&uids)?;
        assert_eq!(kept.emails, ["ana@example.org", "ana@work.example"]);
        let left: Vec<String> = b.contacts().into_iter().map(|c| c.uid).collect();
        assert_eq!(left.len(), 3, "{left:?}");
        assert!(left.contains(&kept.uid));
        let group = b.contacts().into_iter().find(|c| c.group).unwrap();
        assert_eq!(group.members.len(), 2, "{:?}", group.members);
        assert!(group.members.contains(&kept.uid));
        assert!(b.duplicate_contacts().is_empty());
        assert!(b.merge_contacts(&[kept.uid]).is_err());
        let _ = crate::sys::fs::remove_dir_all(&path);
        Ok(())
    }
}
