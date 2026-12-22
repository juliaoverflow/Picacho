//! Conversations muted or followed through their messages' keywords
//! (RFC 9979 §7.2, §7.6): by another mail app, or by Picacho on another
//! computer. New mail in one is muted or watched here as in a
//! conversation muted or watched here (`Organizing::is_muted`).
//!
//! Read from the cache (`Store::thread_marked`): every cached message
//! carrying `$muted` or `$followed`, by the conversation it's in
//! (`organize::conversation_key`) and the Message-ID it has, so a reply
//! naming it in References is found too. Followed wins over muted.
use super::keywords::Keywords;
use super::model::Mail;
use super::organize::conversation_key;
use super::store::Store;
use super::threading::ThreadOverrides;
use std::collections::HashMap;

/// The muted and followed conversations, by key, with their marked
/// messages.
#[derive(Clone, Debug, Default)]
pub struct ThreadMarks {
    by_key: HashMap<String, Vec<(String, Keywords)>>,
}

impl ThreadMarks {
    /// What the cache holds; none where it can't be read.
    pub fn load(store: &Store, threads: &ThreadOverrides) -> Self {
        Self::of(&store.thread_marked().unwrap_or_default(), threads)
    }
    pub fn of(marked: &[Mail], threads: &ThreadOverrides) -> Self {
        let mut by_key: HashMap<String, Vec<(String, Keywords)>> = HashMap::new();
        for m in marked {
            let k = m
                .keywords()
                .intersection(Keywords::MUTED.union(Keywords::FOLLOWED));
            if k.is_empty() {
                continue;
            }
            let mut keys = vec![conversation_key(m, threads)];
            let own = m.message_id.trim().trim_matches(|c| c == '<' || c == '>');
            if !own.is_empty() {
                keys.push(format!("m:{own}"));
            }
            keys.dedup();
            for key in keys {
                by_key.entry(key).or_default().push((m.id.clone(), k));
            }
        }
        Self { by_key }
    }
    pub fn is_empty(&self) -> bool {
        self.by_key.is_empty()
    }
    /// The keywords marking the conversation of a message with these keys
    /// (`Organizing::conversation_key` and the keys of what it refers to).
    pub fn of_keys<'a>(&self, keys: impl IntoIterator<Item = &'a str>) -> Keywords {
        if self.by_key.is_empty() {
            return Keywords::NONE;
        }
        keys.into_iter()
            .filter_map(|k| self.by_key.get(k))
            .flatten()
            .fold(Keywords::NONE, |all, (_, k)| all.union(*k))
    }
    /// Notes keywords added and removed on messages `ids` of the
    /// conversation with these keys (the first its own), as a mute or
    /// watch made here sets them, until the cache is read again.
    pub fn mark(&mut self, keys: &[String], ids: &[String], add: Keywords, remove: Keywords) {
        let both = Keywords::MUTED.union(Keywords::FOLLOWED);
        let add = add.intersection(both);
        for key in keys {
            if let Some(list) = self.by_key.get_mut(key) {
                for (id, k) in list.iter_mut() {
                    if ids.contains(id) {
                        *k = k.without(remove).union(add);
                    }
                }
                list.retain(|(_, k)| !k.is_empty());
            }
        }
        self.by_key.retain(|_, list| !list.is_empty());
        if let (Some(key), false) = (keys.first(), add.is_empty()) {
            let list = self.by_key.entry(key.clone()).or_default();
            for id in ids {
                if !list.iter().any(|(i, _)| i == id) {
                    list.push((id.clone(), add));
                }
            }
        }
    }
    /// The cached messages of that conversation carrying any of `wanted`.
    pub fn ids<'a>(
        &self,
        keys: impl IntoIterator<Item = &'a str>,
        wanted: Keywords,
    ) -> Vec<String> {
        let mut out: Vec<String> = keys
            .into_iter()
            .filter_map(|k| self.by_key.get(k))
            .flatten()
            .filter(|(_, k)| k.intersects(wanted))
            .map(|(id, _)| id.clone())
            .collect();
        out.sort();
        out.dedup();
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mail(id: &str, message_id: &str, references: &str, k: Keywords) -> Mail {
        let mut m = Mail {
            id: id.into(),
            account: "a".into(),
            message_id: message_id.into(),
            ..Default::default()
        };
        m.set_references(references);
        m.set_keywords(k);
        m
    }

    /// A conversation muted elsewhere mutes a reply arriving later, which
    /// names its start in References; followed wins where both are set.
    #[test]
    fn marks_follow_the_conversation() {
        let threads = ThreadOverrides::default();
        let root = mail("1", "<r@x>", "", Keywords::MUTED);
        let marks = ThreadMarks::of(&[root], &threads);
        let reply = mail("2", "<s@x>", "<r@x>", Keywords::NONE);
        let keys: Vec<String> = std::iter::once(conversation_key(&reply, &threads)).collect();
        assert!(marks.of_keys(keys.iter().map(String::as_str)).muted());
        assert_eq!(
            marks.ids(keys.iter().map(String::as_str), Keywords::MUTED),
            ["1"]
        );

        let followed = mail("3", "<t@x>", "<r@x>", Keywords::FOLLOWED);
        let marks = ThreadMarks::of(
            &[mail("1", "<r@x>", "", Keywords::MUTED), followed],
            &threads,
        );
        let k = marks.of_keys(keys.iter().map(String::as_str));
        assert!(!k.muted() && k.followed());
        assert!(ThreadMarks::default().of_keys(["m:r@x"]).is_empty());
    }
}
