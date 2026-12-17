use super::*;

#[test]
fn reads_stop_at_the_most_wanted() {
    assert_eq!(next_count(0, 5000), 1000, "a page at a time");
    assert_eq!(next_count(4000, 5000), 1000);
    assert_eq!(next_count(4500, 5000), 500, "only what's left");
    assert_eq!(next_count(5000, 5000), 0);
    assert_eq!(next_count(6000, 5000), 0);
    assert_eq!(next_count(0, 20), 20);
}
