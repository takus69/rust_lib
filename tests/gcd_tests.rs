use rust_lib::gcd::gcd;

#[test]
fn test_basic_cases() {
    assert_eq!(gcd(48, 18), 6);
    assert_eq!(gcd(100, 25), 25);
    assert_eq!(gcd(17, 13), 1);
}

#[test]
fn test_zero_cases() {
    assert_eq!(gcd(0, 5), 5);
    assert_eq!(gcd(5, 0), 5);
    assert_eq!(gcd(0, 0), 0);
}

#[test]
fn test_edge_cases() {
    assert_eq!(gcd(18, 48), 6);
    assert_eq!(gcd(7, 7), 7);
    assert_eq!(gcd(usize::MAX, 1), 1);
}
