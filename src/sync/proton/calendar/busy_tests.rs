use super::*;

#[test]
fn busy_times_are_clipped_to_the_range_and_merged() {
    let busy = merged_busy(
        [
            (50, 150),
            (140, 200),
            (200, 260),
            (400, 500),
            (900, 1_000),
            (300, 300),
        ],
        100,
        950,
    );
    assert_eq!(busy, [(100, 260), (400, 500), (900, 950)]);
    assert!(merged_busy([(0, 10)], 100, 200).is_empty());
}

#[test]
fn proton_says_whose_busy_time_it_can_show() {
    let open: BusySchedule = serde_json::from_value(json!({
        "IsDataAccessible": true,
        "BusyTimeSlots": [{"Start": 1_700_000_000, "End": 1_700_003_600}],
        "More": false,
    }))
    .unwrap();
    assert!(open.is_data_accessible && !open.more);
    assert_eq!(open.busy_time_slots.unwrap().len(), 1);
    let closed: BusySchedule = serde_json::from_value(json!({
        "IsDataAccessible": false,
        "BusyTimeSlots": null,
    }))
    .unwrap();
    assert!(!closed.is_data_accessible && closed.busy_time_slots.is_none());
}

#[test]
fn a_busy_list_is_bounded() {
    let many = (0..(MAX_SLOTS as i64 * 3)).map(|i| (i * 10, i * 10 + 5));
    assert_eq!(merged_busy(many, 0, i64::MAX).len(), MAX_SLOTS);
}
