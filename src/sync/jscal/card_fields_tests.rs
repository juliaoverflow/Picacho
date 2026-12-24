use super::super::{from_jscontact, to_jscontact};
use super::*;

fn card() -> Value {
    json!({
        "@type": "Card",
        "version": "1.0",
        "uid": "urn:uuid:ana",
        "name": { "full": "Ana Ek" },
        "emails": {
            "e1": { "@type": "EmailAddress", "address": "ana@work.example", "contexts": { "work": true }, "pref": 1 },
            "e2": { "@type": "EmailAddress", "address": "ana@home.example", "contexts": { "private": true, "billing": true } }
        },
        "phones": {
            "p1": { "@type": "Phone", "number": "tel:+46701234567", "features": { "mobile": true, "voice": true } }
        },
        "addresses": {
            "a1": { "@type": "Address", "full": "Storgatan 1, Lund", "contexts": { "private": true }, "timeZone": "Europe/Stockholm" },
            "a2": { "@type": "Address", "coordinates": "geo:55.7,13.19" }
        },
        "localizations": { "sv": { "name/full": "Ana Ek på svenska" }, "de": { "titles/t1/name": "Chefin" } },
        "cryptoKeys": { "k1": { "@type": "CryptoKey", "uri": "data:application/pgp-keys;base64,AAAA" } },
        "media": {
            "m1": { "@type": "Media", "kind": "photo", "uri": "https://example.com/p.jpg" },
            "m2": { "@type": "Media", "kind": "logo", "uri": "https://example.com/l.png" }
        },
        "keywords": { "friends": true, "board": true },
        "titles": {
            "t1": { "@type": "Title", "kind": "title", "name": "Chair" },
            "t2": { "@type": "Title", "kind": "role", "name": "Treasurer" }
        },
        "preferredLanguages": {
            "l1": { "language": "en", "pref": 2 },
            "l2": { "language": "sv", "pref": 1 }
        },
        "calendars": {
            "c1": { "@type": "Calendar", "kind": "calendar", "uri": "https://example.com/cal" },
            "c2": { "@type": "Calendar", "kind": "freeBusy", "uri": "https://example.com/fb" }
        },
        "schedulingAddresses": { "s1": { "uri": "mailto:ana@work.example" } },
        "personalInfo": {
            "i1": { "kind": "expertise", "value": "chemistry", "level": "high" },
            "i2": { "kind": "hobby", "value": "sailing", "level": "medium" },
            "i3": { "kind": "interest", "value": "jazz" }
        },
        "directories": {
            "d1": { "@type": "Directory", "kind": "directory", "uri": "https://example.com/dir" },
            "d2": { "@type": "Directory", "kind": "entry", "uri": "https://example.com/me.vcf" }
        },
        "vCardProps": [["gender", {}, "text", ["O", "non-binary"]], ["x-foo", {}, "text", "bar"]],
        "example.com:foo": { "bar": 1 }
    })
}

#[test]
fn further_properties_are_read_from_jscontact() {
    let c = from_jscontact(&card());
    assert_eq!(c.model, fields::MODEL);
    assert_eq!(c.email_types_of("ana@work.example"), "pref,work");
    assert_eq!(c.email_types_of("ana@home.example"), "home");
    assert_eq!(c.phone_types_of("+46701234567"), "cell");
    assert_eq!(c.address_types_of("Storgatan 1, Lund"), "home");
    assert_eq!(
        c.addresses,
        ["Storgatan 1, Lund"],
        "a position isn't an address"
    );
    assert_eq!(
        c.alt_names,
        [("sv".to_owned(), "Ana Ek på svenska".to_owned())]
    );
    assert_eq!(c.keys, ["data:application/pgp-keys;base64,AAAA"]);
    assert_eq!(c.logo, "https://example.com/l.png");
    assert_eq!(c.photo, "https://example.com/p.jpg");
    assert_eq!(c.categories.len(), 2);
    assert_eq!(c.role, "Treasurer");
    assert_eq!(c.geo, "geo:55.7,13.19");
    assert_eq!(c.tz, "Europe/Stockholm");
    assert_eq!(c.langs, ["sv", "en"]);
    assert_eq!(c.cal_uris, ["https://example.com/cal"]);
    assert_eq!(c.fb_urls, ["https://example.com/fb"]);
    assert_eq!(c.cal_adr_uris, ["mailto:ana@work.example"]);
    assert_eq!(c.expertise, [("expert".to_owned(), "chemistry".to_owned())]);
    assert_eq!(c.hobbies, [("medium".to_owned(), "sailing".to_owned())]);
    assert_eq!(c.interests, [(String::new(), "jazz".to_owned())]);
    assert_eq!(c.org_directories, ["https://example.com/dir"]);
    assert_eq!(
        (c.gender.as_str(), c.gender_identity.as_str()),
        ("O", "non-binary")
    );
    assert_eq!(
        c.js_props,
        [("example.com:foo".to_owned(), "{\"bar\":1}".to_owned())]
    );
}

#[test]
fn an_unchanged_card_sends_none_of_them() {
    let v = card();
    let c = from_jscontact(&v);
    let patch = to_jscontact(&c, Some(&v));
    for key in [
        "emails",
        "phones",
        "addresses",
        "localizations",
        "cryptoKeys",
        "media",
        "keywords",
        "titles",
        "preferredLanguages",
        "calendars",
        "schedulingAddresses",
        "personalInfo",
        "directories",
        "vCardProps",
        "example.com:foo",
    ] {
        assert!(!patch.contains_key(key), "{key} sent: {patch:?}");
    }
}

#[test]
fn changed_further_properties_are_patched_keeping_the_rest() {
    let v = card();
    let mut c = from_jscontact(&v);
    c.email_types = vec![
        ("ana@work.example".into(), "work".into()),
        ("ana@home.example".into(), "home,pref".into()),
    ];
    c.phone_types = vec![("+46701234567".into(), "fax,work".into())];
    c.alt_names = vec![("ja".into(), "アナ".into())];
    c.keys.push("https://example.com/ana.cer".into());
    c.logo.clear();
    c.sound = "https://example.com/hi.ogg".into();
    c.categories = vec!["board".into()];
    c.role = "Chair".into();
    c.geo = "geo:59.33,18.07".into();
    c.tz.clear();
    c.langs = vec!["en".into()];
    c.fb_urls.clear();
    c.cal_adr_uris.clear();
    c.expertise = vec![("beginner".into(), "law".into())];
    c.org_directories.clear();
    c.gender = "F".into();
    c.gender_identity.clear();
    c.js_props = vec![("example.com:new".into(), "[1,2]".into())];
    let p = to_jscontact(&c, Some(&v));
    // Labels: the same entries, relabelled; contexts vCard lacks stay.
    assert_eq!(p["emails"]["e1"]["contexts"], json!({ "work": true }));
    assert!(p["emails"]["e1"].get("pref").is_none());
    assert_eq!(
        p["emails"]["e2"]["contexts"],
        json!({ "billing": true, "private": true })
    );
    assert_eq!(p["emails"]["e2"]["pref"], 1);
    assert_eq!(
        p["phones"]["p1"]["features"],
        json!({ "fax": true, "voice": true })
    );
    assert_eq!(p["phones"]["p1"]["contexts"], json!({ "work": true }));
    // Other languages: the name's go, others' patches stay.
    assert_eq!(p["localizations"]["ja"]["name"]["full"], "アナ");
    assert!(p["localizations"].get("sv").is_none());
    assert_eq!(p["localizations"]["de"]["titles/t1/name"], "Chefin");
    assert_eq!(p["cryptoKeys"].as_object().unwrap().len(), 2);
    assert_eq!(p["cryptoKeys"]["k1"]["mediaType"], "application/pgp-keys");
    // The photo stays; the logo goes; the sound comes.
    assert_eq!(p["media"]["m1"]["kind"], "photo");
    assert!(p["media"].get("m2").is_none());
    assert_eq!(p["media"]["sound"]["uri"], "https://example.com/hi.ogg");
    assert_eq!(p["keywords"], json!({ "board": true }));
    assert_eq!(p["titles"]["t1"]["name"], "Chair");
    assert_eq!(p["titles"]["role"]["name"], "Chair");
    assert!(p["titles"].get("t2").is_none());
    assert_eq!(p["addresses"]["a2"]["coordinates"], "geo:59.33,18.07");
    assert!(p["addresses"]["a1"].get("timeZone").is_none());
    assert_eq!(p["addresses"]["a1"]["full"], "Storgatan 1, Lund");
    assert_eq!(p["preferredLanguages"]["l1"]["language"], "en");
    assert_eq!(p["calendars"].as_object().unwrap().len(), 1);
    assert_eq!(p["schedulingAddresses"], Value::Null);
    assert_eq!(p["personalInfo"]["i1"]["level"], "low");
    assert_eq!(p["personalInfo"].as_object().unwrap().len(), 3);
    assert_eq!(p["directories"]["d2"]["kind"], "entry", "an entry stays");
    assert!(p["directories"].get("d1").is_none());
    assert_eq!(
        p["vCardProps"],
        json!([
            ["x-foo", {}, "text", "bar"],
            ["gender", {}, "text", ["F", ""]]
        ])
    );
    assert_eq!(p["example.com:foo"], Value::Null);
    assert_eq!(p["example.com:new"], json!([1, 2]));
    // What was patched reads back as the card.
    let mut after = v.as_object().unwrap().clone();
    for (k, value) in &p {
        if value.is_null() {
            after.remove(k);
        } else {
            after.insert(k.clone(), value.clone());
        }
    }
    let back = from_jscontact(&Value::Object(after));
    assert_eq!(back.email_types, c.email_types);
    assert_eq!(back.phone_types_of("+46701234567"), "fax,work");
    assert_eq!(back.alt_names, c.alt_names);
    assert_eq!(back.keys, c.keys);
    assert_eq!(back.sound, c.sound);
    assert_eq!(back.role, c.role);
    assert_eq!(back.geo, c.geo);
    assert_eq!(back.tz, "");
    assert_eq!(back.expertise, c.expertise);
    assert_eq!(back.gender, "F");
    assert_eq!(back.js_props, c.js_props);
}

#[test]
fn a_new_card_has_them_all() {
    let c = Card {
        uid: "new".into(),
        name: "Bo".into(),
        emails: vec!["bo@example.se".into()],
        email_types: vec![("bo@example.se".into(), "home".into())],
        geo: "geo:1,2".into(),
        tz: "+01:00".into(),
        hobbies: vec![("low".into(), "golf".into())],
        js_props: vec![
            ("example.com:a/b".into(), "true".into()),
            ("name/full".into(), "\"not a vendor's\"".into()),
        ],
        ..Default::default()
    };
    let p = to_jscontact(&c, None);
    assert_eq!(
        p["emails"]["emails1"]["contexts"],
        json!({ "private": true })
    );
    assert_eq!(p["addresses"]["where"]["coordinates"], "geo:1,2");
    assert_eq!(p["addresses"]["where"]["timeZone"], "+01:00");
    assert_eq!(p["personalInfo"]["i1"]["kind"], "hobby");
    assert_eq!(p["example.com:a"], json!({ "b": true }));
    assert!(!p.contains_key("name/full"));
    let back = from_jscontact(&Value::Object(p));
    assert_eq!(back.geo, "geo:1,2");
    assert!(back.addresses.is_empty());
}

#[test]
fn jscontact_cards_keep_their_labels() {
    let v = json!({
        "@type": "Card", "version": "1.0", "uid": "u1",
        "name": { "components": [{ "kind": "given", "value": "Sophie" }, { "kind": "surname", "value": "Chen" }] },
        "emails": {
            "work": { "@type": "EmailAddress", "address": "s.chen@work.example", "contexts": { "work": true }, "pref": 2 },
            "home": { "@type": "EmailAddress", "address": "sophie@example.com", "pref": 1 }
        },
        "phones": { "m": { "@type": "Phone", "number": "tel:+1 555 0100", "features": { "mobile": true } } },
        "organizations": { "o": { "name": "Acme", "units": [{ "name": "Research" }] } }
    });
    let card = from_jscontact(&v);
    assert_eq!(card.name, "Sophie Chen");
    assert_eq!(card.emails, ["sophie@example.com", "s.chen@work.example"]);
    assert_eq!(card.phones, ["+1 555 0100"]);
    assert_eq!(card.org, "Acme, Research");
    let mut edited = card.clone();
    edited.emails.push("new@example.com".into());
    let patch = to_jscontact(&edited, Some(&v));
    // The work address keeps its key and contexts; the name is unchanged.
    assert_eq!(patch["emails"]["work"]["contexts"]["work"], true);
    assert_eq!(patch["emails"]["emails3"]["address"], "new@example.com");
    assert!(!patch.contains_key("name") && !patch.contains_key("organizations"));
    // The phones didn't change: not sent, so the server keeps them.
    assert!(!patch.contains_key("phones"));
    let mut phoned = card.clone();
    phoned.phones.push("+1 555 0199".into());
    let patch = to_jscontact(&phoned, Some(&v));
    assert_eq!(patch["phones"]["m"]["features"]["mobile"], true);
}

#[test]
fn what_the_editor_takes_goes_both_ways() {
    let card = Card {
        name: "Zoë Quill".into(),
        title: "Editor".into(),
        role: "Chair".into(),
        nicknames: vec!["Zo".into(), "Quilly".into()],
        urls: vec!["https://quill.example/".into()],
        impps: vec!["xmpp:zoe@example.com".into()],
        social: vec![("Mastodon".into(), "https://example.com/@zoe".into())],
        contact_uris: vec!["mailto:office@quill.example".into()],
        birthday: "1990-04-05".into(),
        anniversary: "2015-06-07".into(),
        related: vec![("friend".into(), "Sam".into())],
        ..Card::default()
    };
    let same = |a: &Card, b: &Card| {
        assert_eq!(
            (&a.title, &a.role, &a.nicknames),
            (&b.title, &b.role, &b.nicknames)
        );
        assert_eq!(
            (&a.urls, &a.impps, &a.social, &a.contact_uris),
            (&b.urls, &b.impps, &b.social, &b.contact_uris)
        );
        assert_eq!(
            (&a.birthday, &a.anniversary, &a.related),
            (&b.birthday, &b.anniversary, &b.related)
        );
    };
    let made = Value::Object(to_jscontact(&card, None));
    let read = from_jscontact(&made);
    same(&read, &card);
    // Unchanged: none of them are sent.
    let sent = to_jscontact(&read, Some(&made));
    for key in [
        "titles",
        "nicknames",
        "links",
        "onlineServices",
        "anniversaries",
        "relatedTo",
    ] {
        assert!(!sent.contains_key(key), "{key}: {sent:?}");
    }
    // One of two kept in a map changed: the other stays.
    let mut edited = read.clone();
    edited.title = "Chief editor".into();
    edited.role = "Member".into();
    edited.urls.clear();
    edited.impps.push("sip:zoe@example.com".into());
    edited.anniversary = "--06-08".into();
    edited.related.clear();
    let mut now = made.clone();
    for (key, value) in to_jscontact(&edited, Some(&made)) {
        now[&key] = value;
    }
    same(&from_jscontact(&now), &edited);
}

/// Another server's ids, and what it says of an entry besides, outlast an
/// edit of the entries next to it.
#[test]
fn edits_leave_what_they_dont_touch() {
    let v = json!({
        "@type": "Card", "version": "2.0", "uid": "u", "name": { "full": "Zoë" },
        "titles": { "t1": { "kind": "role", "name": "Chair" } },
        "nicknames": { "n1": { "name": "Zo", "contexts": { "private": true } } },
        "links": {
            "u1": { "kind": "contact", "uri": "mailto:office@quill.example" },
            "u2": { "uri": "https://quill.example/", "label": "Shop" },
        },
        "onlineServices": {
            "s1": { "vCardName": "impp", "uri": "xmpp:zoe@example.com", "label": "Home" },
            "i1": { "service": "Mastodon", "uri": "https://example.com/@zoe", "contexts": { "work": true } },
        },
        "anniversaries": {
            "w1": { "kind": "birth", "date": { "year": 1990, "month": 4, "day": 5 } },
            "x": { "kind": "wedding", "date": { "year": 2015, "month": 6, "day": 7 }, "place": { "full": "Lund" } },
        },
        "relatedTo": { "Sam": { "relation": { "friend": true, "colleague": true } } },
    });
    let read = from_jscontact(&v);
    let mut edited = read.clone();
    edited.title = "Editor".into();
    edited.nicknames.push("Quilly".into());
    edited.urls.push("https://two.example/".into());
    edited
        .contact_uris
        .push("https://quill.example/write".into());
    edited.impps.push("sip:zoe@example.com".into());
    edited.social.push(("Pix".into(), "zoe".into()));
    edited.anniversary = "2015-06-08".into();
    edited.related.push(("friend".into(), "Bo".into()));
    let mut now = v.clone();
    for (key, value) in to_jscontact(&edited, Some(&v)) {
        now[&key] = value;
    }
    for at in [
        "/titles/t1/name",
        "/nicknames/n1/contexts",
        "/links/u1/uri",
        "/links/u2/label",
        "/onlineServices/s1/label",
        "/onlineServices/s1/uri",
        "/onlineServices/i1/contexts",
        "/onlineServices/i1/uri",
        "/anniversaries/w1",
        "/anniversaries/x/place",
        "/relatedTo/Sam",
    ] {
        assert_eq!(now.pointer(at), v.pointer(at), "{at}: {now}");
    }
    let back = from_jscontact(&now);
    assert_eq!(
        (&back.title, &back.role, &back.nicknames, &back.anniversary),
        (
            &edited.title,
            &read.role,
            &edited.nicknames,
            &edited.anniversary
        )
    );
    assert_eq!(
        (&back.urls, &back.impps, &back.contact_uris, &back.birthday),
        (
            &edited.urls,
            &edited.impps,
            &edited.contact_uris,
            &read.birthday
        )
    );
    assert!(back.social.len() == 2 && edited.social.iter().all(|s| back.social.contains(s)));
    assert!(
        edited.related.iter().all(|r| back.related.contains(r)),
        "{:?}",
        back.related
    );
    // Text that isn't a date takes nothing away.
    let mut odd = read.clone();
    odd.anniversary = "2015-13-40".into();
    let sent = to_jscontact(&odd, Some(&v));
    assert!(
        sent.get("anniversaries")
            .is_none_or(|a| *a == v["anniversaries"]),
        "{sent:?}"
    );
}
