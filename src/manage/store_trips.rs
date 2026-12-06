//! The store's side of trips (`trips`): what each message was found to
//! book, kept in `trip_scan` (one row per message looked at, with whether
//! its text had been downloaded and how it was read), so a message is read
//! again only once it is downloaded or the way of reading (`TRIP_SCAN`)
//! changes. Only mail whose subject or sender may be a trip's
//! (`trips::worth_reading`) is read whole; mail not downloaded is read by
//! its subject and preview, and listed to download when its subject says
//! it is a booking.
//!
//! Bounded: a row's findings are at most `TRIP_ROW_BYTES` of JSON (a
//! larger one, which no message's bookings make, is read as none).
use super::*;
use crate::manage::parcels::Sighting;
use crate::manage::trips::{self, Segment, Trip};

/// How messages are read for trips: raise it whenever `trips::find` finds
/// differently, or the Summary keeps the old findings.
pub(super) const TRIP_SCAN: i64 = 1;
/// The most JSON one row's findings are read from.
const TRIP_ROW_BYTES: usize = 256 * 1024;

/// What a look through mail for trips found.
pub struct TripScan {
    /// Trips, soonest first.
    pub trips: Vec<Trip>,
    /// Bookings known only by their headers, newest first: (account,
    /// message id), to download so their details can be read.
    pub to_download: Vec<(String, String)>,
    /// How many messages were looked at.
    pub scanned: usize,
}

/// What `Store::trips_in` found, added up over accounts: the bookings with
/// where each was seen, and mail to download (date, account, message id).
#[derive(Default)]
pub(super) struct TripsFound {
    pub(super) found: Vec<(Segment, Sighting)>,
    to_download: Vec<(i64, String, String)>,
    scanned: usize,
}

impl TripsFound {
    /// The trips found, summed up, and the mail to download newest first.
    pub(super) fn scan(self) -> TripScan {
        let Self {
            found,
            mut to_download,
            scanned,
        } = self;
        to_download.sort_by_key(|a| std::cmp::Reverse(a.0));
        TripScan {
            trips: trips::summarize(found),
            to_download: to_download.into_iter().map(|(_, a, id)| (a, id)).collect(),
            scanned,
        }
    }
}

impl Store {
    /// Every trip `accounts`' cached mail tells of, outside Sent, Drafts
    /// and Spam, soonest first (see `trips::summarize`), and the booking
    /// mail known only by its headers, to download (newest first). The
    /// Summary looks for them with its parcels and receipts
    /// (`summary_scan`).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn trips(&self, accounts: &[String]) -> Result<TripScan> {
        let mut out = TripsFound::default();
        for account in accounts {
            let listed = self.scan_rows(account)?;
            self.trips_in(account, &listed, &mut out)?;
        }
        Ok(out.scan())
    }

    /// `trips` for one account, whose messages are `listed`, added to `out`.
    pub(super) fn trips_in(
        &self,
        account: &str,
        listed: &[ScanRow],
        out: &mut TripsFound,
    ) -> Result<()> {
        let download_since = chrono::Utc::now().timestamp() - PARCEL_DOWNLOAD_DAYS * 86_400;
        // What was found before, without the text of the many messages
        // where nothing was ("[]").
        let cached: HashMap<String, (bool, i64, Option<String>)> = {
            let db = self.read();
            let mut q = db.prepare_cached(
                "SELECT id, state, version, data FROM trip_scan WHERE account=?1",
            )?;
            q.query_map([account], |r| {
                let data: String = r.get(3)?;
                let data = (data != "[]" && data.len() <= TRIP_ROW_BYTES).then_some(data);
                Ok((
                    r.get::<_, String>(0)?,
                    (r.get::<_, i64>(1)? != 0, r.get(2)?, data),
                ))
            })?
            .collect::<rusqlite::Result<_>>()?
        };
        let mut fresh: Vec<(String, bool, Vec<Segment>)> = Vec::new();
        let mut results: HashMap<String, Vec<Segment>> = HashMap::new();
        let mut unread: Vec<&ScanRow> = Vec::new();
        for row in listed {
            if row.pending || matches!(row.folder(), Folder::Sent | Folder::Drafts | Folder::Junk) {
                continue;
            }
            out.scanned += 1;
            let from = row.sender_line();
            if !row.content
                && row.date >= download_since
                && trips::worth_downloading(&row.subject, &from)
            {
                out.to_download
                    .push((row.date, account.to_owned(), row.id.clone()));
            }
            match cached.get(&row.id) {
                Some((state, v, data)) if *state == row.content && *v == TRIP_SCAN => {
                    let list: Vec<Segment> = data
                        .as_deref()
                        .and_then(|d| serde_json::from_str(d).ok())
                        .unwrap_or_default();
                    results.insert(row.id.clone(), list);
                }
                // Nothing in its subject or sender is about a trip: not
                // worth reading whole.
                _ if !trips::worth_reading(&row.subject, &from) => {
                    fresh.push((row.id.clone(), row.content, Vec::new()));
                    results.insert(row.id.clone(), Vec::new());
                }
                _ if row.content => unread.push(row),
                _ => {
                    let list = trips::find(&trips::MailText {
                        subject: &row.subject,
                        text: &row.snippet,
                        html: None,
                        from: &from,
                        sent: row.date,
                    });
                    fresh.push((row.id.clone(), false, list.clone()));
                    results.insert(row.id.clone(), list);
                }
            }
        }
        // In batches, so other work gets the cache in between; each batch's
        // sources inflated, parsed and read on several threads.
        self.source_batches(unread.iter().map(|r| r.id.as_str()), PARCEL_BATCH, |rows| {
            let read = parallel_map(rows, |(id, data, raw, source)| {
                let raw = unpack_scan(raw, source);
                let list = serde_json::from_str::<Mail>(&data)
                    .ok()
                    .map(|mail| {
                        let from = format!("{} <{}>", mail.sender, mail.from);
                        let sent = mail.date;
                        let read = ParcelText::of(mail, raw.as_deref());
                        trips::find(&trips::MailText {
                            subject: &read.mail.subject,
                            text: read.text(),
                            html: read.mail.html.as_deref(),
                            from: &from,
                            sent,
                        })
                    })
                    .unwrap_or_default();
                (id, list)
            });
            for (id, list) in read {
                fresh.push((id.clone(), true, list.clone()));
                results.insert(id, list);
            }
            Ok(())
        })?;
        // What was found in mail that is gone goes too, by its id.
        let present: HashSet<&str> = listed.iter().map(|r| r.id.as_str()).collect();
        let gone: Vec<&String> = cached
            .keys()
            .filter(|id| !present.contains(id.as_str()))
            .collect();
        if !fresh.is_empty() || !gone.is_empty() {
            let mut db = self.write();
            let tx = db.transaction()?;
            {
                let mut put = tx.prepare_cached(
                    "INSERT OR REPLACE INTO trip_scan (id, account, state, version, data) VALUES (?1, ?2, ?3, ?4, ?5)",
                )?;
                for (id, content, list) in &fresh {
                    put.execute(params![
                        id,
                        account,
                        i64::from(*content),
                        TRIP_SCAN,
                        serde_json::to_string(list)?
                    ])?;
                }
                let mut forget =
                    tx.prepare_cached("DELETE FROM trip_scan WHERE id=?1 AND account=?2")?;
                for id in gone {
                    forget.execute(params![id, account])?;
                }
            }
            tx.commit()?;
        }
        for row in listed {
            let Some(list) = results.remove(&row.id) else {
                continue;
            };
            for segment in list {
                out.found.push((
                    segment,
                    Sighting {
                        account: account.to_owned(),
                        mail_id: row.id.clone(),
                        message_id: row.message_id.clone(),
                        mailbox: row.mailbox(),
                        subject: row.subject.clone(),
                        sender: if row.sender.is_empty() {
                            row.from.clone()
                        } else {
                            row.sender.clone()
                        },
                        sent: row.date,
                    },
                ));
            }
        }
        Ok(())
    }
}
