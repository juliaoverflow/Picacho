// Locks as apps take them: exclusive and shared, on items, collections and
// names not taken yet; changes refused without the token, or with another
// app's; the If header's lists, tags, Not and ETags.
use super::super::tests::{EVENT, Repo, ask, body};
use super::*;
use std::sync::Arc;

fn with_headers(
    repo: &Repo,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: &str,
) -> Response {
    let mut r = Request {
        method: method.into(),
        path: path.into(),
        body: body.as_bytes().to_vec(),
        ..Default::default()
    };
    for (name, value) in headers {
        let v = Some((*value).to_owned());
        match *name {
            "If" => r.if_header = v,
            "Lock-Token" => r.lock_token = v,
            "Timeout" => r.timeout = v,
            "Depth" => r.depth = value.parse().ok().or(Some(u8::MAX)),
            "If-Match" => r.if_match = v,
            _ => unreachable!("{name}"),
        }
    }
    handle(repo, &r)
}

const EXCLUSIVE: &str = r#"<?xml version="1.0"?><d:lockinfo xmlns:d="DAV:"><d:lockscope><d:exclusive/></d:lockscope><d:locktype><d:write/></d:locktype><d:owner><d:href>mailto:ana@example.org</d:href></d:owner></d:lockinfo>"#;
const SHARED: &str = r#"<d:lockinfo xmlns:d="DAV:"><d:lockscope><d:shared/></d:lockscope><d:locktype><d:write/></d:locktype></d:lockinfo>"#;

fn token(r: &Response) -> String {
    r.headers
        .iter()
        .find(|(n, _)| *n == "Lock-Token")
        .map(|(_, v)| v.trim_matches(['<', '>']).to_owned())
        .expect("a Lock-Token")
}

#[test]
fn an_exclusive_lock_keeps_others_out_until_let_go() {
    let repo = Repo::with(&[("cal1", "e1.ics", EVENT)]);
    let ana = repo.as_app("ana");
    let bo = repo.as_app("bo");
    let item = "/dav/calendars/cal1/e1.ics";
    let locked = with_headers(&ana, "LOCK", item, &[("Timeout", "Second-60")], EXCLUSIVE);
    assert_eq!(locked.status, 200, "{}", body(&locked));
    let t = token(&locked);
    assert!(t.starts_with("opaquelocktoken:"));
    let b = body(&locked);
    assert!(b.contains("<d:exclusive/>") && b.contains("mailto:ana@example.org"));
    assert!(b.contains(&format!("<d:lockroot><d:href>{item}</d:href>")));

    // Another lock, by anyone, conflicts.
    let again = with_headers(&bo, "LOCK", item, &[], EXCLUSIVE);
    assert_eq!(again.status, 423);
    assert!(body(&again).contains("no-conflicting-lock"));
    assert_eq!(with_headers(&bo, "LOCK", item, &[], SHARED).status, 423);

    // A change without the token is refused, saying which lock.
    let put = |repo: &Repo, headers: &[(&str, &str)]| {
        with_headers(repo, "PUT", item, headers, EVENT).status
    };
    assert_eq!(put(&ana, &[]), 423);
    let refused = with_headers(&ana, "DELETE", item, &[], "");
    assert!(body(&refused).contains("<d:lock-token-submitted><d:href>/dav/calendars/cal1/e1.ics"));
    // The token is the holder's alone.
    let submitted = format!("(<{t}>)");
    assert_eq!(put(&bo, &[("If", &submitted)]), 423);
    assert_eq!(put(&ana, &[("If", &submitted)]), 204);
    // A token not on it makes the If header fail.
    assert_eq!(put(&ana, &[("If", "(<opaquelocktoken:nope>)")]), 412);

    // PROPFIND shows it.
    let found = ask(
        &bo,
        "PROPFIND",
        item,
        Some(0),
        r#"<d:propfind xmlns:d="DAV:"><d:prop><d:lockdiscovery/><d:supportedlock/></d:prop></d:propfind>"#,
    );
    let b = body(&found);
    assert!(b.contains("<d:activelock>") && b.contains(&t), "{b}");
    assert!(b.contains("<d:lockentry><d:lockscope><d:shared/>"));

    // Let go: by its holder, with its token, at a path it covers.
    let unlock = |repo: &Repo, token: &str| {
        with_headers(repo, "UNLOCK", item, &[("Lock-Token", token)], "").status
    };
    assert_eq!(unlock(&bo, &format!("<{t}>")), 403);
    assert_eq!(unlock(&ana, "<opaquelocktoken:nope>"), 409);
    assert_eq!(unlock(&ana, &format!("<{t}>")), 204);
    assert_eq!(put(&bo, &[]), 204);
}

#[test]
fn shared_locks_refresh_and_depth_infinity_on_collections() {
    let repo = Repo::with(&[("cal1", "e1.ics", EVENT)]);
    let ana = repo.as_app("ana");
    let bo = repo.as_app("bo");
    let collection = "/dav/calendars/cal1/";
    let first = with_headers(&ana, "LOCK", collection, &[], SHARED);
    assert_eq!(first.status, 200);
    assert!(body(&first).contains("<d:depth>infinity</d:depth>"));
    let second = with_headers(&bo, "LOCK", collection, &[], SHARED);
    assert_eq!(second.status, 200, "shared locks share");
    assert_eq!(
        with_headers(&bo, "LOCK", "/dav/calendars/cal1/e1.ics", &[], EXCLUSIVE).status,
        423,
        "a member of a collection locked at depth infinity"
    );
    // A member changed needs every lock on it: both apps' tokens, each
    // submitted by its holder, so neither alone may.
    let (ta, tb) = (token(&first), token(&second));
    let both = format!("(<{ta}>) (<{tb}>)");
    let put = with_headers(
        &ana,
        "PUT",
        "/dav/calendars/cal1/n.ics",
        &[("If", &both)],
        EVENT,
    );
    assert_eq!(put.status, 423);
    assert!(body(&put).contains("/dav/calendars/cal1/"));
    assert_eq!(
        with_headers(
            &bo,
            "UNLOCK",
            collection,
            &[("Lock-Token", &format!("<{tb}>"))],
            ""
        )
        .status,
        204
    );
    let mine = format!("(<{ta}>)");
    assert_eq!(
        with_headers(
            &ana,
            "PUT",
            "/dav/calendars/cal1/n.ics",
            &[("If", &mine)],
            EVENT
        )
        .status,
        201
    );

    // Refreshed with no body, its token in If: a new timeout.
    let refreshed = with_headers(
        &ana,
        "LOCK",
        collection,
        &[("If", &mine), ("Timeout", "Infinite, Second-4100000000")],
        "",
    );
    assert_eq!(refreshed.status, 200);
    assert!(body(&refreshed).contains(&format!("<d:timeout>Second-{MAX_LOCK_SECONDS}")));
    assert_eq!(
        with_headers(&bo, "LOCK", collection, &[("If", &mine)], "").status,
        412,
        "another app's lock isn't refreshed"
    );
    assert_eq!(with_headers(&ana, "LOCK", collection, &[], "").status, 400);

    // Depth 0 guards who's in it, not what they hold.
    let repo = Repo::with(&[("cal1", "e1.ics", EVENT)]);
    let ana = repo.as_app("ana");
    let shallow = with_headers(&ana, "LOCK", collection, &[("Depth", "0")], EXCLUSIVE);
    assert!(body(&shallow).contains("<d:depth>0</d:depth>"));
    assert_eq!(
        with_headers(&ana, "PUT", "/dav/calendars/cal1/e1.ics", &[], EVENT).status,
        204
    );
    assert_eq!(
        with_headers(&ana, "PUT", "/dav/calendars/cal1/new.ics", &[], EVENT).status,
        423
    );
    assert_eq!(
        with_headers(&ana, "LOCK", collection, &[("Depth", "1")], EXCLUSIVE).status,
        400
    );
}

#[test]
fn a_name_not_taken_is_held_and_deletes_let_go() {
    let repo = Repo::with(&[("cal1", "e1.ics", EVENT)]);
    let ana = repo.as_app("ana");
    let bo = repo.as_app("bo");
    let name = "/dav/calendars/cal1/soon.ics";
    let held = with_headers(&ana, "LOCK", name, &[], EXCLUSIVE);
    assert_eq!(held.status, 200);
    assert_eq!(ask(&ana, "GET", name, None, "").status, 404, "nothing made");
    assert_eq!(with_headers(&bo, "PUT", name, &[], EVENT).status, 423);
    let t = format!("(<{}>)", token(&held));
    assert_eq!(
        with_headers(&ana, "PUT", name, &[("If", &t)], EVENT).status,
        201
    );
    assert_eq!(
        with_headers(&ana, "DELETE", name, &[("If", &t)], "").status,
        204
    );
    assert!(repo.locks().on(name).is_empty(), "deleted, its lock goes");
    // Not where there's no collection, nor for a read-only one.
    assert_eq!(
        with_headers(&ana, "LOCK", "/dav/calendars/none/x.ics", &[], EXCLUSIVE).status,
        409
    );
    assert_eq!(with_headers(&ana, "LOCK", name, &[], "<nope/>").status, 400);
    // One app holds so many at most.
    let cy = repo.as_app("cy");
    for i in 0..MAX_LOCKS_PER_APP {
        let path = format!("/dav/calendars/cal1/n{i}.ics");
        assert_eq!(with_headers(&cy, "LOCK", &path, &[], SHARED).status, 200);
    }
    assert_eq!(
        with_headers(&cy, "LOCK", "/dav/calendars/cal1/last.ics", &[], SHARED).status,
        503
    );
    assert_eq!(
        with_headers(&bo, "LOCK", "/dav/calendars/cal1/last.ics", &[], SHARED).status,
        200
    );
    assert_eq!(
        with_headers(&ana, "LOCK", "/dav/", &[], EXCLUSIVE).status,
        405
    );
    repo.0.lock().unwrap().read_only = true;
    assert_eq!(with_headers(&ana, "LOCK", name, &[], EXCLUSIVE).status, 403);
}

#[test]
fn if_headers_are_read_with_their_tags_negations_and_etags() {
    let lists = parse_if(
        r#"<http://localhost/dav/calendars/cal1/e1.ics> (<opaquelocktoken:a> ["v1"]) (Not <DAV:no-lock>) ([W/"v2"])"#,
    )
    .unwrap();
    assert_eq!(lists.len(), 3);
    assert_eq!(
        lists[0].resource.as_deref(),
        Some("/dav/calendars/cal1/e1.ics")
    );
    assert_eq!(
        lists[0].conditions,
        vec![
            (false, Condition::Token("opaquelocktoken:a".into())),
            (false, Condition::ETag("\"v1\"".into())),
        ]
    );
    assert_eq!(
        lists[1].conditions,
        vec![(true, Condition::Token("DAV:no-lock".into()))]
    );
    for bad in ["", "()", "(<a>", "<a> x", "(Nope)", "([\"a\""] {
        assert!(parse_if(bad).is_none(), "{bad}");
    }
    assert!(parse_if(&"(<a>)".repeat(MAX_IF)).is_none());
    assert!(parse_if(&"(<a>)".repeat(MAX_CONDITIONS + 1)).is_none());

    let repo = Repo::with(&[("cal1", "e1.ics", EVENT)]);
    let item = "/dav/calendars/cal1/e1.ics";
    let put = |header: &str| with_headers(&repo, "PUT", item, &[("If", header)], EVENT).status;
    assert_eq!(put("([\"v0\"])"), 412);
    assert_eq!(put("([\"v1\"])"), 204);
    // The item is at "v2" now: a list holding is enough.
    assert_eq!(put("([\"v1\"]) (Not [\"v1\"])"), 204);
    assert_eq!(put("(Not <DAV:no-lock>)"), 204);
    assert_eq!(
        put("</dav/calendars/cal1/e1.ics> ([\"v4\"])"),
        204,
        "tagged with the item itself"
    );
    assert_eq!(put("</dav/calendars/cal1/other.ics> ([\"v5\"])"), 412);
    assert_eq!(put("(garbage"), 400);
}

#[test]
fn locks_kept_somewhere_come_back_until_their_time() {
    let kept: Arc<std::sync::Mutex<Vec<Lock>>> = Default::default();
    let keeper = |kept: &Arc<std::sync::Mutex<Vec<Lock>>>| -> Keeper {
        let kept = kept.clone();
        Box::new(move |held: &[Lock]| *kept.lock().unwrap() = held.to_vec())
    };
    let repo = Repo::with(&[("cal1", "e1.ics", EVENT)]);
    let repo = Repo(
        repo.0.clone(),
        Arc::new(Locks::kept(Vec::new(), keeper(&kept))),
        "ana".into(),
    );
    let item = "/dav/calendars/cal1/e1.ics";
    let locked = with_headers(&repo, "LOCK", item, &[("Timeout", "Second-60")], EXCLUSIVE);
    let t = token(&locked);
    assert_eq!(kept.lock().unwrap().len(), 1, "kept as it's taken");

    // Served again from what was kept: the lock still holds, by its holder.
    let again = Repo(
        repo.0.clone(),
        Arc::new(Locks::kept(kept.lock().unwrap().clone(), keeper(&kept))),
        "bo".into(),
    );
    assert_eq!(with_headers(&again, "PUT", item, &[], EVENT).status, 423);
    let as_ana = Repo(again.0.clone(), again.1.clone(), "ana".into());
    assert_eq!(
        with_headers(
            &as_ana,
            "UNLOCK",
            item,
            &[("Lock-Token", &format!("<{t}>"))],
            ""
        )
        .status,
        204
    );
    assert!(kept.lock().unwrap().is_empty(), "let go, kept no longer");

    // Past their time, or given longer than any lock is: not taken back.
    let mut stale = vec![Lock {
        token: "opaquelocktoken:old".into(),
        root: item.into(),
        deep: false,
        exclusive: true,
        owner: String::new(),
        holder: "ana".into(),
        expires: now_ms() - 1,
    }];
    stale.push(Lock {
        token: "opaquelocktoken:forever".into(),
        expires: now_ms() + (MAX_LOCK_SECONDS + 60) * 1000,
        ..stale[0].clone()
    });
    let back = Locks::kept(stale, keeper(&kept));
    assert!(back.on(item).is_empty());
}
