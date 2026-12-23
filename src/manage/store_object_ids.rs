//! The store's side of OBJECTID+ (`sync::imap_objectid`): whose ids the
//! account's are.
use super::*;

impl Store {
    /// Notes `account_id` (ACCOUNTID) as the account whose ids `account`'s
    /// rows have. Where it was another, theirs are forgotten: they may name
    /// other messages and mailboxes now
    /// (draft-ietf-mailmaint-imap-objectid-bis §4).
    pub fn ids_belong_to(&self, account: &str, account_id: &str) -> Result<()> {
        let key = format!("objectid_account:{account}");
        let before = self.preference(&key);
        if before.as_deref() == Some(account_id) {
            return Ok(());
        }
        if before.is_some() {
            let mut db = self.write();
            let tx = db.transaction()?;
            tx.execute(
                "UPDATE messages SET data=json_remove(data,'$.email_id') WHERE account=?1 AND json_extract(data,'$.email_id') <> ''",
                [account],
            )?;
            tx.execute(
                "UPDATE mailbox_state SET data=json_remove(data,'$.mailbox_id') WHERE account=?1 AND json_extract(data,'$.mailbox_id') <> ''",
                [account],
            )?;
            tx.commit()?;
        }
        self.set_preference(&key, account_id)
    }
}
