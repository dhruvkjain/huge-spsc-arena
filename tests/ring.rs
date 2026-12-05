use huge_spsc_arena::IndexRing;

#[test]
fn ring_uses_full_capacity_then_wraps() {
    let ring = IndexRing::with_capacity(8);

    for i in 0..8 {
        ring.push(i).unwrap();
    }
    assert!(ring.push(99).is_err(), "ring must report full");
    assert_eq!(ring.len(), 8);

    let mut out = [0u32; 3];
    assert_eq!(ring.drain_batch(&mut out), 3);
    assert_eq!(out, [0, 1, 2]);

    ring.push(8).unwrap();
    ring.push(9).unwrap();
    ring.push(10).unwrap();
    assert!(ring.push(11).is_err());

    let mut out = [0u32; 8];
    assert_eq!(ring.drain_batch(&mut out), 8);
    assert_eq!(out, [3, 4, 5, 6, 7, 8, 9, 10]);
    assert!(ring.is_empty());
}

#[test]
fn ring_pop_is_fifo() {
    let ring = IndexRing::with_capacity(4);
    ring.push(1).unwrap();
    ring.push(2).unwrap();
    assert_eq!(ring.pop(), Some(1));
    assert_eq!(ring.pop(), Some(2));
    assert_eq!(ring.pop(), None);
}
