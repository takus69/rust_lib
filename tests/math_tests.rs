use rust_lib::math::{gcd, mod_pow, pow};

#[test]
fn test_gcd() {
    assert_eq!(gcd(48, 18), 6);
    assert_eq!(gcd(100, 25), 25);
    assert_eq!(gcd(17, 13), 1);
    assert_eq!(gcd(0, 5), 5);
    assert_eq!(gcd(5, 0), 5);
    assert_eq!(gcd(0, 0), 0);
    assert_eq!(gcd(18, 48), 6);
    assert_eq!(gcd(7, 7), 7);
    assert_eq!(gcd(usize::MAX, 1), 1);
}

#[test]
fn test_pow() {
    assert_eq!(pow(2, 10), 1024);
    assert_eq!(pow(3, 4), 81);
    assert_eq!(pow(2, 5), 32);
    assert_eq!(pow(5, 0), 1);
    assert_eq!(pow(0, 0), 1);
    assert_eq!(pow(0, 5), 0);
    assert_eq!(pow(1, 100), 1);
    assert_eq!(pow(usize::MAX, 1), usize::MAX);
}

#[test]
fn test_mod_pow() {
    assert_eq!(mod_pow(2, 10, 1000), 24);
    assert_eq!(mod_pow(3, 4, 7), 4);
    assert_eq!(mod_pow(2, 5, 7), 4);
    assert_eq!(mod_pow(5, 0, 7), 1);
    assert_eq!(mod_pow(0, 0, 7), 1);
    assert_eq!(mod_pow(0, 5, 7), 0);
    assert_eq!(mod_pow(5, 0, 1), 0);
    assert_eq!(mod_pow(5, 10, 1), 0);
    assert_eq!(mod_pow(14, 3, 7), 0);
    assert_eq!(mod_pow(10, 9, 998_244_353), 1_755_647);
}
