use super::*;

#[test]
fn streams_count_and_hash_what_they_copy() {
    let received = AtomicU64::new(7);
    let mut out = Vec::new();
    let body = vec![b'a'; 200_000];
    let (size, digest) = stream(&body[..], &mut out, 200_000, &received).unwrap();
    assert_eq!((size, out.len()), (200_000, 200_000));
    assert_eq!(received.load(Ordering::Relaxed), 200_000);
    assert_eq!(digest, <[u8; 32]>::from(Sha256::digest(&body)));
}

#[test]
fn streams_stop_at_the_expected_size() {
    // One byte too many: refused, having written at most `max` bytes.
    let received = AtomicU64::new(0);
    let mut out = Vec::new();
    let body = vec![0u8; 100_001];
    assert!(stream(&body[..], &mut out, 100_000, &received).is_err());
    assert!(out.len() <= 100_000);
    // An empty body is no error here; its size is checked by the caller.
    let (size, _) = stream(&[][..], &mut Vec::new(), 10, &received).unwrap();
    assert_eq!(size, 0);
}
