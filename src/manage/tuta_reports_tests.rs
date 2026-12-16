use super::*;
use safe_email_bridge::ids::IdTuple;

#[test]
fn only_tutas_mail_is_reported_and_bounded() {
    let mut a = Account::new(Provider::Tuta);
    a.id = "acct".into();
    let tuta_row = |i: usize| Mail {
        id: super::super::tuta::row_id(&a, &IdTuple::new("L", i.to_string())),
        ..Default::default()
    };
    let mut mails: Vec<Mail> = (0..MAX_REPORTED + 5).map(tuta_row).collect();
    mails.insert(
        0,
        Mail {
            id: "acct:local:1".into(),
            ..Default::default()
        },
    );
    let picked = reportable(&a, &mails);
    assert_eq!(picked.len(), MAX_REPORTED);
    assert!(picked.iter().all(|m| m.id.starts_with("acct:tuta:")));
}

#[test]
fn moves_to_spam_are_reported_only_when_set_to() {
    assert!(reports_move(Folder::Junk, ReportMoved::Automatically));
    assert!(!reports_move(Folder::Junk, ReportMoved::Ask));
    assert!(!reports_move(Folder::Junk, ReportMoved::Never));
    assert!(!reports_move(Folder::Trash, ReportMoved::Automatically));
    assert!(!reports_move(Folder::Archive, ReportMoved::Automatically));
}

#[test]
fn reports_are_tutas_kinds() {
    assert_eq!(Report::Spam.kind(), ReportType::Spam);
    assert_eq!(Report::Phishing.kind(), ReportType::Phishing);
}
