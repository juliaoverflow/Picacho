//! A calendar's own time zones (VTIMEZONE): observance rules with
//! INTERVAL, COUNT, BYSETPOS, several BYDAY or BYMONTHDAY values, and
//! FREQs other than YEARLY.
use super::*;

/// When `local` (`YYYYMMDDTHHMMSS`) in the zone `zone` defines is, in UTC.
fn utc_of(zone: &str, local: &str) -> String {
    let text = format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\n{zone}BEGIN:VEVENT\r\nUID:x\r\nDTSTART;TZID=Custom/Zone:{local}\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n"
    );
    let e = parse(&text).events.remove(0);
    DateTime::from_timestamp(e.start, 0)
        .unwrap()
        .format("%Y%m%dT%H%M%S")
        .to_string()
}

fn zone(observances: &str) -> String {
    format!("BEGIN:VTIMEZONE\r\nTZID:Custom/Zone\r\n{observances}END:VTIMEZONE\r\n")
}

const STANDARD_NOVEMBER: &str = "BEGIN:STANDARD\r\nDTSTART:19701101T020000\r\nTZOFFSETFROM:-0400\r\nTZOFFSETTO:-0500\r\nRRULE:FREQ=YEARLY;BYMONTH=11;BYDAY=1SU\r\nEND:STANDARD\r\n";

/// "The second Sunday" as older Outlook and Lotus Notes write it: a
/// Sunday among the 8th to the 14th.
#[test]
fn weekdays_among_month_days() {
    let z = zone(&format!(
        "BEGIN:DAYLIGHT\r\nDTSTART:19700308T020000\r\nTZOFFSETFROM:-0500\r\nTZOFFSETTO:-0400\r\nRRULE:FREQ=YEARLY;BYMONTH=3;BYDAY=SU;BYMONTHDAY=8,9,10,11,12,13,14\r\nEND:DAYLIGHT\r\n{STANDARD_NOVEMBER}"
    ));
    // 8 March 2026 is the second Sunday: summer time from 02:00.
    assert_eq!(utc_of(&z, "20260307T120000"), "20260307T170000");
    assert_eq!(utc_of(&z, "20260308T120000"), "20260308T160000");
    assert_eq!(utc_of(&z, "20261101T120000"), "20261101T170000");
}

/// Several weekdays, narrowed by BYSETPOS: the last weekend day of
/// March.
#[test]
fn set_positions_pick_among_weekdays() {
    let z = zone(&format!(
        "BEGIN:DAYLIGHT\r\nDTSTART:19700301T020000\r\nTZOFFSETFROM:-0500\r\nTZOFFSETTO:-0400\r\nRRULE:FREQ=YEARLY;BYMONTH=3;BYDAY=SA,SU;BYSETPOS=-1\r\nEND:DAYLIGHT\r\n{STANDARD_NOVEMBER}"
    ));
    // 29 March 2026 is a Sunday, the month's last weekend day.
    assert_eq!(utc_of(&z, "20260328T120000"), "20260328T170000");
    assert_eq!(utc_of(&z, "20260329T120000"), "20260329T160000");
}

/// INTERVAL=2: summer time every other year only.
#[test]
fn intervals_skip_years() {
    let z = zone(
        "BEGIN:DAYLIGHT\r\nDTSTART:20260601T000000\r\nTZOFFSETFROM:+0100\r\nTZOFFSETTO:+0200\r\nRRULE:FREQ=YEARLY;INTERVAL=2;BYMONTH=6;BYMONTHDAY=1\r\nEND:DAYLIGHT\r\nBEGIN:STANDARD\r\nDTSTART:19701001T000000\r\nTZOFFSETFROM:+0200\r\nTZOFFSETTO:+0100\r\nRRULE:FREQ=YEARLY;BYMONTH=10;BYMONTHDAY=1\r\nEND:STANDARD\r\n",
    );
    assert_eq!(utc_of(&z, "20260701T120000"), "20260701T100000");
    assert_eq!(utc_of(&z, "20270701T120000"), "20270701T110000");
    assert_eq!(utc_of(&z, "20280701T120000"), "20280701T100000");
}

/// COUNT: summer time in its first two years, then never again.
#[test]
fn counts_end_rules() {
    let z = zone(
        "BEGIN:DAYLIGHT\r\nDTSTART:20200405T020000\r\nTZOFFSETFROM:+1000\r\nTZOFFSETTO:+1100\r\nRRULE:FREQ=YEARLY;BYMONTH=4;BYDAY=1SU;COUNT=2\r\nEND:DAYLIGHT\r\nBEGIN:STANDARD\r\nDTSTART:19701001T030000\r\nTZOFFSETFROM:+1100\r\nTZOFFSETTO:+1000\r\nRRULE:FREQ=YEARLY;BYMONTH=10;BYDAY=1SU\r\nEND:STANDARD\r\n",
    );
    assert_eq!(utc_of(&z, "20200501T120000"), "20200501T010000");
    assert_eq!(utc_of(&z, "20210501T120000"), "20210501T010000");
    assert_eq!(utc_of(&z, "20220501T120000"), "20220501T020000");
    // A COUNT of billions is worked out only so far.
    let started = std::time::Instant::now();
    let huge = zone(
        "BEGIN:DAYLIGHT\r\nDTSTART:16010101T020000\r\nTZOFFSETFROM:+1000\r\nTZOFFSETTO:+1100\r\nRRULE:FREQ=YEARLY;BYMONTH=1,2,3,4,5,6,7,8,9,10,11,12;BYDAY=SU,MO,TU,WE,TH,FR,SA;COUNT=4000000000\r\nEND:DAYLIGHT\r\n",
    );
    let many = (0..50).map(|_| huge.clone()).collect::<String>();
    utc_of(&many, "20260101T120000");
    assert!(started.elapsed() < std::time::Duration::from_secs(10));
}

/// An observance without a rule begins once, however long ago: a zone
/// that moved its offset in 2011 keeps it.
#[test]
fn single_onsets_stay_in_force() {
    let z = zone(
        "BEGIN:STANDARD\r\nDTSTART:19700101T000000\r\nTZOFFSETFROM:+0300\r\nTZOFFSETTO:+0300\r\nEND:STANDARD\r\nBEGIN:STANDARD\r\nDTSTART:20110327T020000\r\nTZOFFSETFROM:+0300\r\nTZOFFSETTO:+0400\r\nEND:STANDARD\r\n",
    );
    assert_eq!(utc_of(&z, "20100601T120000"), "20100601T090000");
    assert_eq!(utc_of(&z, "20260601T120000"), "20260601T080000");
}

/// MONTHLY and WEEKLY observance rules: an offset that flips each month,
/// or every other week.
#[test]
fn rules_other_than_yearly() {
    let monthly = zone(
        "BEGIN:DAYLIGHT\r\nDTSTART:20260101T000000\r\nTZOFFSETFROM:+0000\r\nTZOFFSETTO:+0100\r\nRRULE:FREQ=MONTHLY;BYMONTHDAY=1\r\nEND:DAYLIGHT\r\nBEGIN:STANDARD\r\nDTSTART:20260115T000000\r\nTZOFFSETFROM:+0100\r\nTZOFFSETTO:+0000\r\nRRULE:FREQ=MONTHLY;BYMONTHDAY=15\r\nEND:STANDARD\r\n",
    );
    assert_eq!(utc_of(&monthly, "20261105T120000"), "20261105T110000");
    assert_eq!(utc_of(&monthly, "20261120T120000"), "20261120T120000");
    assert_eq!(utc_of(&monthly, "20261203T120000"), "20261203T110000");
    let weekly = zone(
        "BEGIN:DAYLIGHT\r\nDTSTART:20260105T000000\r\nTZOFFSETFROM:+0000\r\nTZOFFSETTO:+0100\r\nRRULE:FREQ=WEEKLY;INTERVAL=2;BYDAY=MO\r\nEND:DAYLIGHT\r\nBEGIN:STANDARD\r\nDTSTART:20260112T000000\r\nTZOFFSETFROM:+0100\r\nTZOFFSETTO:+0000\r\nRRULE:FREQ=WEEKLY;INTERVAL=2;BYDAY=MO\r\nEND:STANDARD\r\n",
    );
    // 2 March 2026 is eight weeks after 5 January: summer that week.
    assert_eq!(utc_of(&weekly, "20260304T120000"), "20260304T110000");
    assert_eq!(utc_of(&weekly, "20260311T120000"), "20260311T120000");
}
