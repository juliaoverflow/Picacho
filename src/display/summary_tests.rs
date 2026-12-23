use super::tests::{act, frame, two_accounts};
use super::*;
use std::prelude::v1::test;

/// A received message telling of a parcel.
fn shipping(account: &str, id: &str, date: i64, body: &str, html: Option<&str>) -> Mail {
    Mail {
        id: format!("{account}:{id}"),
        account: account.into(),
        folder: Folder::Inbox,
        remote_folder: "INBOX".into(),
        from: "shop@example.com".into(),
        sender: "Example Shop".into(),
        subject: format!("Your order has shipped ({id})"),
        snippet: body.chars().take(80).collect(),
        date,
        body: body.into(),
        html: html.map(String::from).into(),
        message_id: format!("<{id}@{account}.example.com>"),
        ..Mail::default()
    }
}

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

#[gpui::test]
fn the_summary_lists_packages_by_last_update_with_their_stage_and_history(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    let (first, second) = view.read_with(cx, |this, _| {
        (this.accounts[0].id.clone(), this.accounts[1].id.clone())
    });
    let now = chrono::Utc::now().timestamp();
    let mut delivered = shipping(
        &first,
        "s10-delivered",
        now - 86_400,
        "Your parcel RB123456785GB was delivered to your mailbox.",
        None,
    );
    delivered.subject = "Delivered: your parcel".into();
    let mut confirmation = shipping(&first, "order", now, "Order 986578788855 received.", None);
    confirmation.subject = "Thanks for your order".into();
    let mut amazon_shipped = shipping(
        &second,
        "amazon",
        now - 3 * 86_400,
        "Order # 113-1234567-1234567. Your package is on the way.",
        Some(
            r#"<p>Order # 113-1234567-1234567</p><a href="https://www.amazon.com/progress-tracker/package?orderId=113-1234567-1234567">Track package</a>"#,
        ),
    );
    amazon_shipped.subject = "Shipped: \"Kettle\"".into();
    store
        .save_messages(&[
            // Sent first, but its markup says it was updated last.
            shipping(
                &first,
                "ups",
                now - 2 * 86_400 - 3600,
                "Your order is on its way.",
                Some(&format!(
                    r#"<script type="application/ld+json">{{"@type":"ParcelDelivery","trackingNumber":"1Z5R89390357567127","carrier":{{"name":"UPS"}},"deliveryStatus":{{"@type":"DeliveryEvent","name":"OrderInTransit","dateTime":"{}"}}}}</script><p>Your order is on its way.</p>"#,
                    chrono::DateTime::from_timestamp(now - 86_400 - 7200, 0)
                        .unwrap()
                        .to_rfc3339()
                )),
            ),
            shipping(
                &first,
                "s10",
                now - 2 * 86_400,
                "Good news! Tracking number: RB123456785GB",
                None,
            ),
            delivered,
            // Not a parcel: an order confirmation's order number.
            confirmation,
            amazon_shipped,
        ])
        .unwrap();
    frame(cx);
    assert!(
        cx.debug_bounds(leak(format!("nav-{first}-summary")))
            .is_some(),
        "Summary is under the account's Inbox"
    );
    act(&view, Action::OpenSummary(first.clone()), cx);
    frame(cx);
    view.read_with(cx, |this, _| {
        assert!(this.summary_open);
        assert!(this.selected.is_none());
        let listed: Vec<(String, &str, usize)> = this
            .summary
            .iter()
            .map(|t| (t.parcel.title(), t.status_label(), t.history.len()))
            .collect();
        assert_eq!(
            listed,
            [
                ("RB123456785GB".into(), "Delivered", 2),
                ("1Z5R89390357567127".into(), "In transit", 1),
            ]
        );
        assert_eq!(this.summary[0].stage, 4);
        assert_eq!(this.summary[1].stage, 2);
        assert_eq!(this.summary[1].updated, now - 86_400 - 7200);
    });
    assert!(cx.debug_bounds("summary-page").is_some());
    // The Summary shows a Packages widget with the first few, each with
    // its stage; View more… shows them all on a page of their own.
    assert!(cx.debug_bounds("summary-packages-widget").is_some());
    assert!(cx.debug_bounds("summary-widget-stepper-0").is_some());
    assert!(cx.debug_bounds("summary-widget-package-1").is_some());
    assert!(cx.debug_bounds("summary-package-0").is_none());
    // Downloading shipping mail is said within the widget, its Stop link
    // and words inside it however many there are.
    view.update(cx, |this, cx| {
        this.summary_downloads = Some((0, 55_100));
        cx.notify();
    });
    frame(cx);
    let widget = cx.debug_bounds("summary-packages-widget").unwrap();
    for part in ["summary-downloads-stop", "summary-downloads-text"] {
        let b = cx.debug_bounds(part).unwrap();
        assert!(
            b.origin.x >= widget.origin.x
                && b.origin.x + b.size.width <= widget.origin.x + widget.size.width,
            "{part} {b:?} runs out of the widget {widget:?}"
        );
    }
    view.update(cx, |this, cx| {
        this.summary_downloads = None;
        cx.notify();
    });
    frame(cx);
    let more = cx.debug_bounds("summary-view-more").unwrap().center();
    cx.simulate_click(more, Modifiers::none());
    frame(cx);
    assert!(cx.debug_bounds("summary-packages-page").is_some());
    assert!(cx.debug_bounds("summary-packages-widget").is_none());
    // Back returns to the widgets, and View more… comes back here.
    let back = cx.debug_bounds("summary-back").unwrap().center();
    cx.simulate_click(back, Modifiers::none());
    frame(cx);
    assert!(cx.debug_bounds("summary-packages-widget").is_some());
    act(&view, Action::SummaryPackages(true), cx);
    frame(cx);
    assert!(
        cx.debug_bounds("summary-stepper-0").is_some(),
        "each shows its stage"
    );
    // Clicking a parcel shows its whole history; again hides it.
    assert!(cx.debug_bounds("summary-history-0").is_none());
    let row = cx.debug_bounds("summary-package-0").unwrap().center();
    cx.simulate_click(row, Modifiers::none());
    frame(cx);
    assert!(cx.debug_bounds("summary-history-0").is_some());
    assert!(cx.debug_bounds("summary-stages-0").is_some());
    assert!(cx.debug_bounds("summary-event-0-0").is_some());
    assert!(cx.debug_bounds("summary-event-0-1").is_some());
    // Open Email on the older step opens that message in its mailbox.
    let open = cx.debug_bounds("summary-open-0-1").unwrap().center();
    cx.simulate_click(open, Modifiers::none());
    cx.run_until_parked();
    frame(cx);
    view.read_with(cx, |this, _| {
        assert!(!this.summary_open);
        assert_eq!(this.folder, Folder::Inbox);
        assert_eq!(
            this.selected.as_deref(),
            Some(format!("{first}:s10").as_str())
        );
    });
    // The reader shows the open message's tracking number.
    assert!(cx.debug_bounds("parcel-banner-0").is_some());

    // All Accounts' Summary has every account's parcels, the shop's
    // delivery known only by its order among them.
    assert!(
        cx.debug_bounds(leak(format!("nav-{}-summary", fwd::ALL_MAIL)))
            .is_some(),
        "Summary is under All Accounts' Inbox"
    );
    act(&view, Action::OpenSummary(fwd::ALL_MAIL.into()), cx);
    frame(cx);
    view.read_with(cx, |this, _| {
        let listed: Vec<(String, String)> = this
            .summary
            .iter()
            .map(|t| (t.parcel.title(), t.latest().account.clone()))
            .collect();
        assert_eq!(
            listed,
            [
                ("RB123456785GB".into(), first.clone()),
                ("1Z5R89390357567127".into(), first.clone()),
                ("Order 113-1234567-1234567".into(), second.clone()),
            ]
        );
        let order = &this.summary[2];
        assert_eq!(order.status_label(), "Shipped");
        assert!(
            order
                .parcel
                .tracking_url
                .as_deref()
                .is_some_and(|u| u.contains("progress-tracker"))
        );
    });
    // A status set by hand holds, and is saved; hiding tidies a parcel
    // away until it is asked for.
    let key = view.read_with(cx, |this, _| this.summary[1].parcel.key());
    act(
        &view,
        Action::SetParcelStatus(key.clone(), Some(crate::manage::parcels::Status::Delivered)),
        cx,
    );
    act(&view, Action::HideParcel(key.clone(), true), cx);
    // Looked at again from the cache, as after new mail.
    act(&view, Action::OpenSummary(fwd::ALL_MAIL.into()), cx);
    frame(cx);
    view.read_with(cx, |this, _| {
        let t = this.summary.iter().find(|t| t.parcel.key() == key).unwrap();
        assert_eq!(t.status_label(), "Delivered");
        assert!(t.delivered() && t.hidden);
        assert_eq!(this.listed_parcels(false).count(), 2);
    });
    assert!(cx.debug_bounds("summary-widget-package-2").is_none());
    act(&view, Action::SummaryPackages(true), cx);
    frame(cx);
    assert!(cx.debug_bounds("summary-show-hidden").is_some());
    act(&view, Action::ShowHiddenParcels(true), cx);
    frame(cx);
    assert!(cx.debug_bounds("summary-package-2").is_some());
    // Given back to its emails, and shown again.
    act(&view, Action::SetParcelStatus(key.clone(), None), cx);
    act(&view, Action::HideParcel(key.clone(), false), cx);
    view.read_with(cx, |this, _| {
        let t = this.summary.iter().find(|t| t.parcel.key() == key).unwrap();
        assert_eq!(t.status_label(), "In transit");
        assert!(t.manual.is_none() && !t.hidden);
        assert!(this.parcel_overrides().is_empty());
    });
    // The search button finds packages by any word of their number, order,
    // emails or sender, however written; Escape lists them all again.
    frame(cx);
    assert!(cx.debug_bounds("summary-search").is_none());
    let search = cx.debug_bounds("summary-search-button").unwrap().center();
    cx.simulate_click(search, Modifiers::none());
    frame(cx);
    assert!(cx.debug_bounds("summary-search").is_some());
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.parcel_search, "113-1234567", w, cx)
    });
    frame(cx);
    assert!(cx.debug_bounds("summary-package-0").is_some());
    assert!(cx.debug_bounds("summary-package-1").is_none());
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.parcel_search, "rb123456785GB", w, cx)
    });
    frame(cx);
    assert!(cx.debug_bounds("summary-package-0").is_some());
    assert!(cx.debug_bounds("summary-package-1").is_none());
    assert!(
        cx.debug_bounds("summary-in-email-0").is_none(),
        "its number matched"
    );
    // A word only an email's text has: found once the emails are read,
    // and said to be.
    cx.run_until_parked();
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.parcel_search, "MAILBOX", w, cx)
    });
    frame(cx);
    view.read_with(cx, |this, _| {
        assert!(!this.parcel_texts_loading && !this.parcel_texts.is_empty())
    });
    assert!(cx.debug_bounds("summary-package-0").is_some());
    assert!(cx.debug_bounds("summary-package-1").is_none());
    assert!(cx.debug_bounds("summary-in-email-0").is_some());
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.parcel_search, "nothing like it", w, cx)
    });
    frame(cx);
    assert!(cx.debug_bounds("summary-packages-empty").is_some());
    // Escape typed in the field itself.
    cx.simulate_keystrokes("escape");
    frame(cx);
    assert!(cx.debug_bounds("summary-search").is_none());
    assert!(
        cx.debug_bounds("summary-packages-page").is_some(),
        "Escape closes the search first"
    );
    assert!(cx.debug_bounds("summary-package-2").is_some());
    view.read_with(cx, |this, cx| {
        assert_eq!(MailApp::value(&this.parcel_search, cx), "")
    });
    // A name given by hand shows above the parcel's number; a sender given
    // by hand in place of its emails'. Enter saves, Escape keeps.
    act(
        &view,
        Action::EditParcel(key.clone(), ParcelField::Name),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("summary-name-input-1").is_some());
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.parcel_input, "  Graphics card ", w, cx);
        this.commit_parcel_edit(w, cx);
    });
    act(
        &view,
        Action::EditParcel(key.clone(), ParcelField::Sender),
        cx,
    );
    frame(cx);
    view.read_with(cx, |this, cx| {
        assert_eq!(MailApp::value(&this.parcel_input, cx), "Example Shop");
    });
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.parcel_input, "Newegg", w, cx);
        this.commit_parcel_edit(w, cx);
    });
    act(
        &view,
        Action::EditParcel(key.clone(), ParcelField::Name),
        cx,
    );
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.parcel_input, "Not saved", w, cx)
    });
    // Escape typed in the field itself.
    frame(cx);
    cx.simulate_keystrokes("escape");
    // Kept as new mail is looked at.
    act(&view, Action::OpenSummary(fwd::ALL_MAIL.into()), cx);
    act(&view, Action::SummaryPackages(true), cx);
    frame(cx);
    view.read_with(cx, |this, _| {
        assert!(this.parcel_editing.is_none());
        let t = this.summary.iter().find(|t| t.parcel.key() == key).unwrap();
        assert_eq!(t.name.as_deref(), Some("Graphics card"));
        assert_eq!(t.from(), "Newegg");
        assert_eq!(t.parcel.title(), "1Z5R89390357567127");
    });
    assert!(cx.debug_bounds("summary-name-1").is_some());
    // Emptied, it goes back to the emails'.
    act(
        &view,
        Action::EditParcel(key.clone(), ParcelField::Name),
        cx,
    );
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.parcel_input, "", w, cx);
        this.commit_parcel_edit(w, cx);
    });
    act(
        &view,
        Action::EditParcel(key.clone(), ParcelField::Sender),
        cx,
    );
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.parcel_input, "", w, cx);
        this.commit_parcel_edit(w, cx);
    });
    view.read_with(cx, |this, _| {
        let t = this.summary.iter().find(|t| t.parcel.key() == key).unwrap();
        assert!(t.name.is_none() && t.sender.is_none());
        assert!(this.parcel_overrides().is_empty());
    });
    // Right-clicking a parcel offers its statuses, its emails' checked.
    frame(cx);
    let at = cx.debug_bounds("summary-package-0").unwrap().center();
    cx.simulate_mouse_move(at, None, Modifiers::none());
    cx.simulate_event(MouseDownEvent {
        button: MouseButton::Right,
        position: at,
        modifiers: Modifiers::none(),
        click_count: 1,
        first_mouse: false,
    });
    cx.simulate_event(MouseUpEvent {
        button: MouseButton::Right,
        position: at,
        modifiers: Modifiers::none(),
        click_count: 1,
    });
    frame(cx);
    view.read_with(cx, |this, _| {
        let menu = this.menu.as_ref().expect("right-click offers statuses");
        let labels: Vec<(String, bool)> = menu
            .entries
            .iter()
            .filter_map(|e| match e {
                Entry::Item { label, checked, .. } => Some((label.to_string(), *checked)),
                Entry::Separator => None,
            })
            .collect();
        assert_eq!(labels[0], ("Automatic (from emails)".into(), true));
        assert!(labels.iter().any(|(l, _)| l == "Delivered"));
        assert!(labels.iter().any(|(l, _)| l == "Cancelled"));
        assert!(labels.iter().any(|(l, _)| l == "Rename Package…"));
        assert!(labels.iter().any(|(l, _)| l == "Edit Sender…"));
        assert_eq!(labels.last().unwrap().0, "Hide Package");
    });
    // Opening a mailbox leaves the Summary.
    act(
        &view,
        Action::OpenMailbox(first.clone(), Folder::Archive.into()),
        cx,
    );
    view.read_with(cx, |this, _| assert!(!this.summary_open));
    // The Inbox too, though the Summary opened over it.
    act(&view, Action::OpenSummary(first.clone()), cx);
    frame(cx);
    let inbox = cx
        .debug_bounds(leak(format!("nav-{first}-inbox")))
        .unwrap()
        .center();
    cx.simulate_click(inbox, Modifiers::none());
    frame(cx);
    view.read_with(cx, |this, _| {
        assert!(!this.summary_open);
        assert_eq!(this.mailbox(), Folder::Inbox.into());
    });
    assert!(cx.debug_bounds("summary-page").is_none());
    // And All Accounts' row from its Summary.
    act(&view, Action::OpenSummary(fwd::ALL_MAIL.into()), cx);
    act(&view, Action::RefreshAccount(fwd::ALL_MAIL.into()), cx);
    view.read_with(cx, |this, _| {
        assert!(!this.summary_open);
        assert_eq!(this.account.as_deref(), Some(fwd::ALL_MAIL));
    });
}

/// The search's `has:otp`, `has:package-update` and `has:receipt` find mail
/// by what its text says, once it is looked at; before, by its subject and
/// preview.
#[gpui::test]
fn the_search_finds_code_mail_and_package_updates(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    let first = view.read_with(cx, |this, _| this.accounts[0].id.clone());
    let now = chrono::Utc::now().timestamp();
    // The code and the tracking number are only in the text.
    let mut code = shipping(
        &first,
        "code",
        now,
        "Your verification code is 482913. It expires in 10 minutes.",
        None,
    );
    code.subject = "Your verification code".into();
    code.from = "no-reply@accounts.example".into();
    code.snippet = "Hi there,".into();
    let mut parcel = shipping(
        &first,
        "parcel",
        now - 3600,
        "Good news! Your package 1Z5R89390357567127 was delivered today.",
        None,
    );
    // Its subject names an order, so its text is read; alone it doesn't
    // say where a package is.
    parcel.subject = "An update on your order".into();
    parcel.snippet = "Hello from Example Shop".into();
    // A receipt, and an ad that only reads like one ("$25 off your order").
    let mut receipt = shipping(&first, "receipt", now - 7200, "Order total: $54.20", None);
    receipt.subject = "Your receipt from Corner Café".into();
    let mut ad = shipping(&first, "ad", now - 9000, "Total: $5.00", None);
    ad.subject = "$25 off your order this weekend".into();
    store.save_messages(&[code, parcel, receipt, ad]).unwrap();
    // Listed afresh, with them.
    act(
        &view,
        Action::OpenMailbox(first.clone(), Folder::Archive.into()),
        cx,
    );
    act(
        &view,
        Action::OpenMailbox(first.clone(), Folder::Inbox.into()),
        cx,
    );
    cx.run_until_parked();
    frame(cx);
    let listed = |cx: &mut VisualTestContext| {
        view.read_with(cx, |this, _| {
            this.visible
                .iter()
                .map(|&i| this.messages[i].id.clone())
                .collect::<Vec<_>>()
        })
    };
    for (query, want) in [
        ("has:otp", format!("{first}:code")),
        ("has:package-update", format!("{first}:parcel")),
        ("has:receipt", format!("{first}:receipt")),
    ] {
        view.update_in(cx, |this, w, cx| MailApp::set(&this.search, query, w, cx));
        cx.run_until_parked();
        frame(cx);
        view.read_with(cx, |this, _| {
            assert!(this.mail_kinds.is_some() && !this.mail_kinds_loading)
        });
        assert_eq!(listed(cx), [want], "{query}");
    }
    // A receipt hidden in the Summary (taken for one wrongly) is no longer
    // found.
    act(&view, Action::OpenSummary(first.clone()), cx);
    cx.run_until_parked();
    let key = view.read_with(cx, |this, _| {
        let l = this
            .receipts
            .iter()
            .find(|l| l.emails[0].mail_id == format!("{first}:receipt"));
        l.expect("the Summary lists the receipt").key()
    });
    act(&view, Action::HideReceipt(key.clone(), true), cx);
    act(
        &view,
        Action::OpenMailbox(first.clone(), Folder::Inbox.into()),
        cx,
    );
    cx.run_until_parked();
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.search, "has:receipt", w, cx)
    });
    cx.run_until_parked();
    frame(cx);
    assert!(listed(cx).is_empty(), "hidden receipts aren't found");
    act(&view, Action::OpenSummary(first.clone()), cx);
    cx.run_until_parked();
    act(&view, Action::HideReceipt(key, false), cx);
    act(
        &view,
        Action::OpenMailbox(first.clone(), Folder::Inbox.into()),
        cx,
    );
    cx.run_until_parked();
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.search, "has:receipt", w, cx)
    });
    cx.run_until_parked();
    frame(cx);
    assert_eq!(listed(cx), [format!("{first}:receipt")]);
    // Left out, with the rest listed.
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.search, "-has:otp", w, cx)
    });
    frame(cx);
    let rest = listed(cx);
    assert!(!rest.contains(&format!("{first}:code")) && rest.contains(&format!("{first}:parcel")));
    // Offered among the search's hints.
    view.update_in(cx, |this, w, cx| MailApp::set(&this.search, "", w, cx));
    view.read_with(cx, |_, _| {
        assert!(
            crate::manage::search::OPERATORS
                .iter()
                .any(|(op, _)| *op == "has:otp")
        );
        assert!(
            crate::manage::search::OPERATORS
                .iter()
                .any(|(op, _)| *op == "has:receipt")
        );
    });
}

/// The Summary's Receipts widget lists the newest receipts with what was
/// spent this month; its page lists them all by month, each opening its
/// email, and one hidden stays hidden.
#[gpui::test]
fn the_summary_lists_receipts_with_what_was_spent(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    let first = view.read_with(cx, |this, _| this.accounts[0].id.clone());
    let now = chrono::Utc::now().timestamp();
    let receipt = |id: &str, date: i64, subject: &str, sender: &str, body: &str| {
        let mut m = shipping(&first, id, date, body, None);
        m.subject = subject.into();
        m.sender = sender.into();
        m
    };
    store
        .save_messages(&[
            receipt(
                "cafe",
                now - 60,
                "Your receipt from Corner Café",
                "Corner Café",
                "Latte\nTotal: $4.50",
            ),
            receipt(
                "order",
                now - 120,
                "Thanks for your order #A-12345",
                "Gadget Store",
                "Charger  $110.00\nShipping  $10.00\nOrder total: $120.00",
            ),
            // The same order's receipt, later: one purchase.
            receipt(
                "order-receipt",
                now - 90,
                "Receipt for order #A-12345",
                "Gadget Store",
                "Amount paid: $120.00",
            ),
            receipt(
                "refund",
                now - 30,
                "Your refund from Corner Café",
                "Corner Café",
                "Refund total: $4.50",
            ),
            receipt("news", now, "Weekly deals", "Gadget Store", "Total: $5.00"),
            receipt(
                "due",
                now,
                "Your invoice is overdue",
                "Power Co",
                "Amount due: $50.00",
            ),
        ])
        .unwrap();
    act(&view, Action::OpenSummary(first.clone()), cx);
    cx.run_until_parked();
    frame(cx);
    view.read_with(cx, |this, _| {
        let listed: Vec<(&str, Option<String>, usize)> = this
            .receipts
            .iter()
            .map(|l| {
                (
                    l.merchant.as_str(),
                    l.receipt.total.as_ref().map(|t| t.show()),
                    l.emails.len(),
                )
            })
            .collect();
        assert_eq!(
            listed,
            [
                ("Corner Café", Some("$4.50".into()), 1),
                ("Corner Café", Some("$4.50".into()), 1),
                ("Gadget Store", Some("$120.00".into()), 2),
            ]
        );
        assert_eq!(
            this.receipts[0].receipt.kind,
            crate::manage::receipts::Kind::Refund
        );
    });
    assert!(cx.debug_bounds("summary-receipts-widget").is_some());
    assert!(cx.debug_bounds("summary-widget-receipt-2").is_some());
    assert!(cx.debug_bounds("summary-receipts-count").is_some());
    // View more… shows every one by month; Back returns.
    let more = cx.debug_bounds("summary-receipts-more").unwrap().center();
    cx.simulate_click(more, Modifiers::none());
    frame(cx);
    assert!(cx.debug_bounds("summary-receipts-page").is_some());
    assert!(cx.debug_bounds("summary-receipts-widget").is_none());
    assert!(cx.debug_bounds("summary-receipts-month-0").is_some());
    assert!(cx.debug_bounds("summary-receipts-month-total-0").is_some());
    assert!(cx.debug_bounds("summary-receipt-2").is_some());
    // A receipt that lists what it charged for shows it under its row.
    assert!(cx.debug_bounds("summary-receipt-details-0").is_none());
    assert!(cx.debug_bounds("summary-receipt-lines-2").is_none());
    let details = cx
        .debug_bounds("summary-receipt-details-2")
        .unwrap()
        .center();
    cx.simulate_click(details, Modifiers::none());
    frame(cx);
    assert!(cx.debug_bounds("summary-receipt-lines-2").is_some());
    assert!(cx.debug_bounds("summary-receipt-line-2-2").is_some());
    assert!(cx.debug_bounds("summary-receipt-line-2-3").is_none());
    view.read_with(cx, |this, _| {
        let lines: Vec<(String, String)> = this.receipts[2]
            .receipt
            .lines
            .iter()
            .map(|l| (l.label.clone(), l.amount.show()))
            .collect();
        assert_eq!(
            lines,
            [
                ("Charger".into(), "$110.00".into()),
                ("Shipping".into(), "$10.00".into()),
                ("Order total".into(), "$120.00".into()),
            ]
        );
    });
    let details = cx
        .debug_bounds("summary-receipt-details-2")
        .unwrap()
        .center();
    cx.simulate_click(details, Modifiers::none());
    frame(cx);
    assert!(cx.debug_bounds("summary-receipt-lines-2").is_none());
    let back = cx.debug_bounds("summary-back").unwrap().center();
    cx.simulate_click(back, Modifiers::none());
    frame(cx);
    assert!(cx.debug_bounds("summary-receipts-widget").is_some());
    // Hidden, it is left out, and stays so when looked at again.
    let key = view.read_with(cx, |this, _| this.receipts[1].key());
    act(&view, Action::HideReceipt(key.clone(), true), cx);
    act(&view, Action::OpenSummary(first.clone()), cx);
    cx.run_until_parked();
    act(&view, Action::SummaryReceipts(true), cx);
    frame(cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.listed_receipts(false).count(), 2)
    });
    assert!(cx.debug_bounds("summary-receipt-2").is_none());
    act(&view, Action::ShowHiddenReceipts(true), cx);
    frame(cx);
    assert!(cx.debug_bounds("summary-receipt-2").is_some());
    act(&view, Action::HideReceipt(key, false), cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.listed_receipts(false).count(), 3)
    });
    // The search finds receipts by who was paid, order or amount; by what
    // their emails say once read; Escape lists them all again.
    frame(cx);
    assert!(cx.debug_bounds("summary-receipts-search").is_none());
    let search = cx
        .debug_bounds("summary-receipts-search-button")
        .unwrap()
        .center();
    cx.simulate_click(search, Modifiers::none());
    frame(cx);
    assert!(cx.debug_bounds("summary-receipts-search").is_some());
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.receipt_search, "gadget", w, cx)
    });
    frame(cx);
    assert!(cx.debug_bounds("summary-receipt-0").is_some());
    assert!(cx.debug_bounds("summary-receipt-1").is_none());
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.receipt_search, "A-12345", w, cx)
    });
    frame(cx);
    assert!(cx.debug_bounds("summary-receipt-0").is_some());
    assert!(cx.debug_bounds("summary-receipt-1").is_none());
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.receipt_search, "4.50", w, cx)
    });
    frame(cx);
    assert!(cx.debug_bounds("summary-receipt-1").is_some());
    assert!(cx.debug_bounds("summary-receipt-2").is_none());
    assert!(cx.debug_bounds("summary-receipt-in-email-0").is_none());
    cx.run_until_parked();
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.receipt_search, "latte", w, cx)
    });
    frame(cx);
    view.read_with(cx, |this, _| {
        assert!(!this.parcel_texts_loading && !this.parcel_texts.is_empty())
    });
    assert!(cx.debug_bounds("summary-receipt-0").is_some());
    assert!(cx.debug_bounds("summary-receipt-1").is_none());
    assert!(cx.debug_bounds("summary-receipt-in-email-0").is_some());
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.receipt_search, "nothing like it", w, cx)
    });
    frame(cx);
    assert!(cx.debug_bounds("summary-receipts-empty").is_some());
    cx.simulate_keystrokes("escape");
    frame(cx);
    assert!(cx.debug_bounds("summary-receipts-search").is_none());
    assert!(
        cx.debug_bounds("summary-receipts-page").is_some(),
        "Escape closes the search first"
    );
    assert!(cx.debug_bounds("summary-receipt-2").is_some());
    view.read_with(cx, |this, cx| {
        assert_eq!(MailApp::value(&this.receipt_search, cx), "")
    });
    // Clicking one opens its email.
    frame(cx);
    let row = cx.debug_bounds("summary-receipt-0").unwrap().center();
    cx.simulate_click(row, Modifiers::none());
    cx.run_until_parked();
    frame(cx);
    view.read_with(cx, |this, _| {
        assert!(!this.summary_open);
        assert_eq!(
            this.selected.as_deref(),
            Some(format!("{first}:refund").as_str())
        );
    });
}

/// A long Packages page builds only the parcels in view, and the others
/// come into view as it scrolls.
#[gpui::test]
fn long_package_pages_build_only_what_shows(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    let first = view.read_with(cx, |this, _| this.accounts[0].id.clone());
    let now = chrono::Utc::now().timestamp();
    store
        .save_messages(&[shipping(
            &first,
            "s1",
            now - 3600,
            "Your parcel RB123456785GB is on its way.",
            None,
        )])
        .unwrap();
    act(&view, Action::OpenSummary(first.clone()), cx);
    frame(cx);
    // Three hundred, from the one found: each a parcel of its own.
    view.update(cx, |this, cx| {
        let one = this.summary[0].clone();
        this.summary = (0..300)
            .map(|i| {
                let mut t = one.clone();
                t.parcel.tracking_number = format!("RB{i:09}GB");
                t
            })
            .collect();
        cx.notify();
    });
    act(&view, Action::SummaryPackages(true), cx);
    frame(cx);
    assert!(cx.debug_bounds("summary-packages-page").is_some());
    assert!(cx.debug_bounds("summary-package-0").is_some());
    assert!(
        cx.debug_bounds("summary-package-299").is_none(),
        "not built out of view"
    );
    // Scrolled to the end, the last one shows.
    view.update(cx, |this, cx| {
        let state = this
            .summary_lists
            .borrow()
            .get("packages")
            .unwrap()
            .0
            .clone();
        // Row 299 is the list's item 300 (its top is item 0).
        state.scroll_to(gpui::ListOffset {
            item_ix: 300,
            offset_in_item: px(0.),
        });
        cx.notify();
    });
    frame(cx);
    frame(cx);
    assert!(cx.debug_bounds("summary-package-299").is_some());
    assert!(cx.debug_bounds("summary-package-0").is_none());
}

/// A long Receipts page builds only what shows: its months' headings and
/// receipts come into view, in order, as it scrolls.
#[gpui::test]
fn long_receipt_pages_build_only_what_shows(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    let first = view.read_with(cx, |this, _| this.accounts[0].id.clone());
    let now = chrono::Utc::now().timestamp();
    let mut m = shipping(&first, "cafe", now - 60, "Latte\nTotal: $4.50", None);
    m.subject = "Your receipt from Corner Café".into();
    m.sender = "Corner Café".into();
    store.save_messages(&[m]).unwrap();
    act(&view, Action::OpenSummary(first.clone()), cx);
    cx.run_until_parked();
    frame(cx);
    // 240 receipts, 20 a month for a year back, newest first.
    view.update(cx, |this, cx| {
        let one = this.receipts[0].clone();
        this.receipts = (0..240)
            .map(|i| {
                let mut l = one.clone();
                l.receipt.order = Some(format!("A-{i}"));
                l.date = now - (i as i64 / 20) * 31 * 86_400 - (i as i64 % 20) * 60;
                l
            })
            .collect();
        cx.notify();
    });
    act(&view, Action::SummaryReceipts(true), cx);
    frame(cx);
    // The list's rows, as the page made them: each month's heading, then its
    // receipts (a month, by its first second, holds 20 here unless the
    // months fall otherwise, as they may near a month's end).
    let headings = view.read_with(cx, |this, _| {
        this.summary_rows
            .borrow()
            .iter()
            .filter(|(at, _)| *at == usize::MAX)
            .count()
    });
    assert!((12..=13).contains(&headings), "{headings} months");
    assert!(cx.debug_bounds("summary-receipts-page").is_some());
    assert!(cx.debug_bounds("summary-receipts-month-0").is_some());
    assert!(cx.debug_bounds("summary-receipts-month-total-0").is_some());
    assert!(cx.debug_bounds("summary-receipt-0").is_some());
    assert!(
        cx.debug_bounds("summary-receipt-239").is_none(),
        "not built out of view"
    );
    assert!(cx.debug_bounds("summary-receipts-month-11").is_none());
    // At the end: the last month's heading and the last receipt.
    let last_heading = view.read_with(cx, |this, _| {
        this.summary_rows
            .borrow()
            .iter()
            .rposition(|(at, _)| *at == usize::MAX)
            .unwrap()
    });
    view.update(cx, |this, cx| {
        let state = this
            .summary_lists
            .borrow()
            .get("receipts")
            .unwrap()
            .0
            .clone();
        // The page's top is the list's first item.
        state.scroll_to(gpui::ListOffset {
            item_ix: 1 + last_heading,
            offset_in_item: px(0.),
        });
        cx.notify();
    });
    frame(cx);
    frame(cx);
    let month = leak(format!("summary-receipts-month-{}", headings - 1));
    assert!(cx.debug_bounds(month).is_some());
    assert!(cx.debug_bounds("summary-receipt-0").is_none());
    // Its receipts follow it, in order; the last at the very end.
    let first_after = view.read_with(cx, |this, _| {
        this.summary_rows.borrow()[last_heading + 1..]
            .iter()
            .filter(|(at, _)| *at != usize::MAX)
            .count()
    });
    let first_of_month = leak(format!("summary-receipt-{}", 240 - first_after));
    assert!(cx.debug_bounds(first_of_month).is_some());
    view.update(cx, |this, cx| {
        let state = this
            .summary_lists
            .borrow()
            .get("receipts")
            .unwrap()
            .0
            .clone();
        let end = state.item_count() - 1;
        state.scroll_to(gpui::ListOffset {
            item_ix: end,
            offset_in_item: px(0.),
        });
        cx.notify();
    });
    frame(cx);
    frame(cx);
    assert!(cx.debug_bounds("summary-receipt-239").is_some());
}

/// Opens `id`'s Summary in a window `width` wide.
fn open_overview(view: &Entity<MailApp>, id: &str, width: f32, cx: &mut VisualTestContext) {
    cx.simulate_resize(size(px(width), px(1400.)));
    act(view, Action::OpenSummary(id.into()), cx);
    frame(cx);
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    frame(cx);
    let at = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} was not drawn"))
        .center();
    cx.simulate_click(at, Modifiers::none());
}

/// The briefing's text, and each link's text and where it leads.
fn brief(view: &Entity<MailApp>, cx: &mut VisualTestContext) -> (String, Vec<(String, Action)>) {
    view.read_with(cx, |this, _| {
        let b = this.overview_brief();
        let links = b
            .links
            .iter()
            .map(|(r, a, _)| (b.text[r.clone()].to_owned(), a.clone()))
            .collect();
        (b.text, links)
    })
}

fn link_to(links: &[(String, Action)], text: &str) -> Action {
    links
        .iter()
        .find(|(t, _)| t == text)
        .unwrap_or_else(|| {
            panic!(
                "no link {text:?} in {:?}",
                links.iter().map(|l| &l.0).collect::<Vec<_>>()
            )
        })
        .1
        .clone()
}

#[gpui::test]
fn the_briefing_says_whats_there_and_each_fact_leads_where_its_found(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    let first = view.read_with(cx, |this, _| this.accounts[0].id.clone());
    let now = chrono::Utc::now().timestamp();
    let mut receipt = shipping(&first, "receipt", now - 60, "Order total: $54.20", None);
    receipt.subject = "Your receipt from Corner Café".into();
    store.save_messages(&[receipt]).unwrap();
    view.update(cx, |this, _| {
        this.follow_ups.insert(
            first.clone(),
            vec![crate::manage::backend::FollowUp {
                message_id: "<late@x>".into(),
                subject: "Budget".into(),
                to: "alex@example.com".into(),
                sent: now - 3 * 86_400,
                due: now - 60,
                reminded: true,
                changed: 0,
            }],
        );
    });
    open_overview(&view, &first, 1500., cx);
    for selector in [
        "overview-greeting",
        "summary-account",
        "overview-brief",
        "overview-activity",
        "summary-packages-widget",
        "summary-receipts-widget",
    ] {
        assert!(cx.debug_bounds(selector).is_some(), "{selector}");
    }
    let unread = view.read_with(cx, |this, _| {
        let inbox = Mailbox::from(Folder::Inbox).key();
        this.unread
            .get(&(first.clone(), inbox))
            .copied()
            .unwrap_or(0)
    });
    assert!(unread > 0, "the demo mail is unread");
    let (text, links) = brief(&view, cx);
    // Prose, each fact once, and what there's nothing to say about left out.
    assert!(
        text.starts_with(&format!(
            "{unread} unread messages are waiting in your inbox."
        )),
        "{text}"
    );
    assert!(
        text.contains("You're waiting on a reply, and it's overdue."),
        "{text}"
    );
    assert!(
        text.contains("You've spent $54.20 this month, on one receipt."),
        "{text}"
    );
    for absent in ["package", "snoozed", "Next up", "digest"] {
        assert!(!text.contains(absent), "{absent} in {text}");
    }
    // The overdue one stands out.
    view.read_with(cx, |this, _| {
        let b = this.overview_brief();
        let late: Vec<&str> = b
            .links
            .iter()
            .filter(|(_, _, tone)| *tone == super::overview::Tone::Late)
            .map(|(r, _, _)| &b.text[r.clone()])
            .collect();
        assert_eq!(late, ["it's overdue"]);
    });
    // Each fact opens where it's found.
    act(&view, link_to(&links, "$54.20"), cx);
    view.read_with(cx, |this, _| {
        assert!(this.summary_open && this.summary_receipts)
    });
    act(&view, Action::SummaryReceipts(false), cx);
    act(&view, link_to(&links, "a reply"), cx);
    view.read_with(cx, |this, _| {
        assert!(this.waiting_open && !this.summary_open)
    });
    open_overview(&view, &first, 1500., cx);
    act(
        &view,
        link_to(&links, &format!("{unread} unread messages")),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert!(!this.summary_open && !this.waiting_open);
        assert_eq!(this.account.as_deref(), Some(first.as_str()));
        assert_eq!(this.folder, Folder::Inbox);
    });
    // Nothing left to tell of: one quiet sentence.
    view.update(cx, |this, _| {
        this.follow_ups.clear();
        this.unread.clear();
        this.receipts.clear();
    });
    open_overview(&view, &first, 1500., cx);
    view.update(cx, |this, _| {
        this.unread.clear();
        this.receipts.clear();
    });
    let (text, links) = brief(&view, cx);
    assert_eq!(text, "Nothing is waiting on you today.");
    assert!(links.is_empty());
}

#[gpui::test]
fn follow_ups_and_snoozed_mail_show_in_the_overview(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    let first = view.read_with(cx, |this, _| this.accounts[0].id.clone());
    let now = chrono::Utc::now().timestamp();
    view.update(cx, |this, _| {
        let follow = |id: &str, due: i64| crate::manage::backend::FollowUp {
            message_id: format!("<{id}@x>"),
            subject: format!("About {id}"),
            to: "Alex Morgan <alex@example.com>".into(),
            sent: now - 3 * 86_400,
            due,
            reminded: false,
            changed: 0,
        };
        this.follow_ups.insert(
            first.clone(),
            vec![follow("late", now - 60), follow("soon", now + 86_400)],
        );
        let snoozed: Vec<crate::manage::backend::Snoozed> =
            serde_json::from_value(serde_json::json!([
                {"message_id": "<z@x>", "subject": "Back later", "sender": "Daniel",
                 "until": now + 3600, "folder": "Picacho/Snoozed"},
                {"message_id": "<far@x>", "subject": "Much later", "sender": "Daniel",
                 "until": now + 30 * 86_400, "folder": "Picacho/Snoozed"}
            ]))
            .unwrap();
        this.snoozed.insert(first.clone(), snoozed);
    });
    open_overview(&view, &first, 1500., cx);
    for selector in [
        "overview-waiting",
        "overview-waiting-0",
        "overview-waiting-1",
        "overview-coming-up",
        "overview-snoozed-0",
    ] {
        assert!(cx.debug_bounds(selector).is_some(), "{selector}");
    }
    let (text, _) = brief(&view, cx);
    assert!(text.contains("A snoozed message comes back at "), "{text}");
    assert!(
        text.contains("You're waiting on 2 replies, and one is overdue."),
        "{text}"
    );
    // Coming back within the week only; and no calendar to open.
    assert!(cx.debug_bounds("overview-snoozed-1").is_none());
    assert!(cx.debug_bounds("overview-open-calendar").is_none());
    // A row of Waiting for Replies opens Waiting For.
    click(cx, "overview-waiting-0");
    view.read_with(cx, |this, _| assert!(this.waiting_open));
}

#[gpui::test]
fn the_overview_shows_the_calendars_next_events_and_the_inboxs_activity(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    let first = view.read_with(cx, |this, _| this.accounts[0].id.clone());
    let now = chrono::Utc::now().timestamp();
    let calendars = serde_json::json!([{"href": "/cal/w/", "name": "Work", "color": "#3B82F6"},
                                       {"href": "/cal/h/", "name": "Hidden", "color": "#000000"}]);
    store
        .set_preference("calendars", &calendars.to_string())
        .unwrap();
    let event = |uid: &str, cal: &str| {
        serde_json::json!({"calendar": cal, "href": format!("/{uid}"), "etag": "",
            "event": {"uid": uid, "summary": format!("Event {uid}"), "location": "", "description": "",
                      "start": now + 3600, "end": now + 7200, "all_day": false, "organizer": null,
                      "attendees": [], "sequence": 0, "recurrence": "", "cancelled": false, "utc": true}})
    };
    store
        .set_preference(
            "calendar_events",
            &serde_json::json!([event("a", "/cal/w/"), event("b", "/cal/h/")]).to_string(),
        )
        .unwrap();
    // The Calendar view hides one calendar: so does the overview.
    store
        .set_preference(
            super::calendar_views::HIDDEN_CALENDARS,
            &serde_json::json!(["/cal/h/"]).to_string(),
        )
        .unwrap();
    // Inbox mail of today and two days ago, from one sender and another.
    let mail = |id: &str, age: i64, from: &str| Mail {
        id: format!("{first}:act-{id}"),
        account: first.as_str().into(),
        folder: Folder::Inbox,
        remote_folder: "INBOX".into(),
        from: from.into(),
        sender: from.split('@').next().unwrap_or_default().into(),
        subject: format!("Hello {id}"),
        date: now - age,
        message_id: format!("<act-{id}@x>"),
        ..Mail::default()
    };
    store
        .save_messages(&[
            mail("1", 60, "ana@example.com"),
            mail("2", 120, "ana@example.com"),
            mail("3", 2 * 86_400, "bo@example.com"),
        ])
        .unwrap();
    open_overview(&view, &first, 1500., cx);
    for selector in [
        "overview-coming-up",
        "overview-event-0",
        "overview-open-calendar",
        "overview-activity",
        "overview-bar-13",
        "overview-sender-0",
    ] {
        assert!(cx.debug_bounds(selector).is_some(), "{selector}");
    }
    assert!(cx.debug_bounds("overview-event-1").is_none(), "hidden");
    let (text, links) = brief(&view, cx);
    assert!(text.contains("Next up is Event a at "), "{text}");
    assert!(matches!(
        links
            .iter()
            .find(|(t, _)| t.starts_with("Event a"))
            .map(|l| &l.1),
        Some(Action::Calendar(_))
    ));
    view.read_with(cx, |this, _| {
        let a = this.summary_overview.activity.as_ref().unwrap();
        // The demo mail counts too: at least what was added here.
        assert!(a.this_week >= 3);
        assert!(a.days[ACTIVITY_DAYS_FOR_TESTS - 1] >= 2, "today's");
        assert!(
            a.senders
                .iter()
                .any(|(name, n, _)| name == "ana" && *n == 2)
        );
    });
    // An event opens the Calendar.
    click(cx, "overview-event-0");
    view.read_with(cx, |this, _| {
        assert_eq!(
            this.app_view,
            Some(super::calendar_views::AppView::Calendar)
        )
    });
}

const ACTIVITY_DAYS_FOR_TESTS: usize = super::overview::ACTIVITY_DAYS;

#[gpui::test]
fn the_overview_makes_two_columns_where_theres_room(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    let first = view.read_with(cx, |this, _| this.accounts[0].id.clone());
    open_overview(&view, &first, 1600., cx);
    let activity = cx.debug_bounds("overview-activity").unwrap();
    let receipts = cx.debug_bounds("summary-receipts-widget").unwrap();
    let packages = cx.debug_bounds("summary-packages-widget").unwrap();
    let page = cx.debug_bounds("summary-page").unwrap();
    // Nothing coming up or waited on: the left column takes Activity from
    // the right's top, and Packages and Receipts stand beside it.
    assert!(packages.left() > activity.left() + px(300.), "{packages:?}");
    assert!(activity.left() < page.left() + px(100.), "{activity:?}");
    assert_eq!(receipts.left(), packages.left());
    assert_eq!(packages.top(), activity.top());
    // Narrow, one column, every widget at its left.
    open_overview(&view, &first, 820., cx);
    let activity = cx.debug_bounds("overview-activity").unwrap();
    let brief = cx.debug_bounds("overview-brief").unwrap();
    assert_eq!(activity.left(), brief.left());
    for s in ["overview-brief", "summary-receipts-widget"] {
        let b = cx.debug_bounds(s).unwrap();
        let page = cx.debug_bounds("summary-page").unwrap();
        assert!(b.right() <= page.right(), "{s} {b:?} in {page:?}");
    }
}

/// A flight booking's email: two flights from `out` days on, a week apart.
fn flights_booked(account: &str, id: &str, out: i64) -> Mail {
    let now = chrono::Utc::now();
    let day = |d: i64| {
        (now + chrono::Duration::days(d))
            .format("%a, %b %-d, %Y")
            .to_string()
    };
    let body = format!(
        "Confirmation number: K7XQ2M\n\n{}\nFlight UA 1234\nSan Francisco (SFO) to Honolulu (HNL)\nDepart 8:30 AM    Arrive 11:05 AM\nSeat 14C\nTerminal 3 · Gate F12\nBoarding 7:50 AM\n\n{}\nFlight UA 1235\nHonolulu (HNL) to San Francisco (SFO)\nDepart 1:30 PM    Arrive 9:45 PM\nSeat 22A",
        day(out),
        day(out + 7)
    );
    Mail {
        id: format!("{account}:{id}"),
        account: account.into(),
        folder: Folder::Inbox,
        remote_folder: "INBOX".into(),
        from: "unitedairlines@united.com".into(),
        sender: "United".into(),
        subject: "Your flight confirmation".into(),
        snippet: body.chars().take(80).collect(),
        date: now.timestamp() - 3600,
        body: Some(body).into(),
        message_id: format!("<{id}@united.com>"),
        ..Mail::default()
    }
}

#[gpui::test]
fn the_summary_shows_trips_as_cards_and_adds_them_to_the_calendar(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    let first = view.read_with(cx, |this, _| this.accounts[0].id.clone());
    store
        .save_messages(&[flights_booked(&first, "trip", 3)])
        .unwrap();
    act(&view, Action::OpenSummary(first.clone()), cx);
    cx.run_until_parked();
    frame(cx);
    // The widget: the trip ahead, and what's next in it.
    assert!(cx.debug_bounds("summary-trips-widget").is_some());
    assert!(cx.debug_bounds("summary-widget-trip-0").is_some());
    assert!(cx.debug_bounds("summary-widget-trip-next-0").is_some());
    let key = view.read_with(cx, |this, _| {
        assert_eq!(this.trips.len(), 1);
        let t = &this.trips[0];
        assert_eq!(t.segments.len(), 2);
        assert_eq!(t.title(), "Trip to Honolulu");
        assert_eq!(t.segments[0].segment.gate.as_deref(), Some("F12"));
        // The briefing says when it starts.
        let brief = this.overview_brief().text;
        assert!(brief.contains("Your trip to Honolulu starts"), "{brief}");
        t.key()
    });
    // The page: the trip's card, its bookings a timeline.
    let more = cx.debug_bounds("summary-trips-more").unwrap().center();
    cx.simulate_click(more, Modifiers::none());
    frame(cx);
    assert!(cx.debug_bounds("summary-trips-page").is_some());
    assert!(cx.debug_bounds("summary-trips-upcoming").is_some());
    assert!(cx.debug_bounds("summary-trip-0").is_some());
    assert!(cx.debug_bounds("summary-segment-0-0").is_some());
    assert!(cx.debug_bounds("summary-segment-0-1").is_some());
    assert!(cx.debug_bounds("summary-segment-facts-0-0").is_some());
    assert!(cx.debug_bounds("summary-segment-code-0-0").is_some());
    // No calendar connected: Add to Calendar saves a calendar file.
    assert!(cx.debug_bounds("summary-trips-no-calendar").is_some());
    let dir = crate::sys::temp_dir().join(format!("picacho-trip-{}", uuid::Uuid::new_v4()));
    crate::sys::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("trip.ics");
    let add = cx.debug_bounds("summary-trip-calendar-0").unwrap().center();
    cx.simulate_click(add, Modifiers::none());
    let chosen = file.clone();
    cx.simulate_new_path_selection(move |_| Some(chosen));
    cx.run_until_parked();
    let ics = crate::sys::fs::read_to_string(&file).unwrap();
    assert_eq!(ics.matches("BEGIN:VEVENT").count(), 2, "{ics}");
    assert!(ics.contains("SUMMARY:Flight UA 1234: SFO → HNL"), "{ics}");
    assert!(ics.contains("TZID=America/Los_Angeles"), "{ics}");
    // One booking alone.
    let file = dir.join("flight.ics");
    let segment = view.read_with(cx, |this, _| this.trips[0].segments[1].key());
    act(
        &view,
        Action::AddTripToCalendar(key.clone(), Some(segment)),
        cx,
    );
    let chosen = file.clone();
    cx.simulate_new_path_selection(move |_| Some(chosen));
    cx.run_until_parked();
    let ics = crate::sys::fs::read_to_string(&file).unwrap();
    assert_eq!(ics.matches("BEGIN:VEVENT").count(), 1);
    assert!(ics.contains("UA 1235"));
    crate::sys::fs::remove_dir_all(&dir).ok();
    // Back to the widgets.
    let back = cx.debug_bounds("summary-back").unwrap().center();
    cx.simulate_click(back, Modifiers::none());
    frame(cx);
    assert!(cx.debug_bounds("summary-trips-widget").is_some());
    // Hidden, it is left out, and stays so when looked at again.
    act(&view, Action::HideTrip(key.clone(), true), cx);
    act(&view, Action::OpenSummary(first.clone()), cx);
    cx.run_until_parked();
    frame(cx);
    assert!(cx.debug_bounds("summary-widget-trip-0").is_none());
    assert!(cx.debug_bounds("summary-trips-empty").is_some());
    act(&view, Action::SummaryTrips(true), cx);
    frame(cx);
    assert!(cx.debug_bounds("summary-trip-0").is_none());
    act(&view, Action::ShowHiddenTrips(true), cx);
    frame(cx);
    assert!(cx.debug_bounds("summary-trip-0").is_some());
    act(&view, Action::HideTrip(key.clone(), false), cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.listed_trips(false).count(), 1)
    });
    // Escape goes back to the widgets.
    act(&view, Action::SummaryTrips(false), cx);
    view.read_with(cx, |this, _| assert!(!this.summary_trips));

    // A booking already in the calendar (added from here before) says so.
    let uid = view.read_with(cx, |this, _| {
        crate::manage::trips::calendar::uid(&this.trips[0].segments[0].segment)
    });
    let set = |key: &str, value: String| store.set_preference(key, &value).unwrap();
    set(
        "calendar_server",
        serde_json::to_string(&crate::sync::caldav::Server {
            url: "http://127.0.0.1:9".into(),
            user: "ana".into(),
            ..Default::default()
        })
        .unwrap(),
    );
    set(
        "calendars",
        serde_json::to_string(&[crate::sync::caldav::Calendar {
            href: "/cal/home/".into(),
            name: "Home".into(),
            writable: true,
            ..Default::default()
        }])
        .unwrap(),
    );
    set(
        "calendar_events",
        serde_json::to_string(&[crate::sync::caldav::Stored {
            event: crate::sync::ical::Event {
                uid: uid.clone(),
                summary: "Flight UA 1234: SFO → HNL".into(),
                start: 1,
                end: 2,
                ..Default::default()
            },
            calendar: "/cal/home/".into(),
            href: "/cal/home/flight.ics".into(),
            ..Default::default()
        }])
        .unwrap(),
    );
    act(&view, Action::OpenSummary(first.clone()), cx);
    cx.run_until_parked();
    act(&view, Action::SummaryTrips(true), cx);
    frame(cx);
    view.read_with(cx, |this, _| assert!(this.trips_in_calendar.contains(&uid)));
    assert!(cx.debug_bounds("summary-trips-no-calendar").is_none());
}
