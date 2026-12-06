/// 最大公約数 (Greatest Common Divisor)
/// ユークリッド互除法
///
/// 時間計算量: O(log(min(a, b)))
/// 空間計算量: O(log(min(a, b))) (再帰呼び出しの深さ)
///
/// # 使用例
///
/// ```
/// use rust_lib::gcd::gcd;
///
/// assert_eq!(gcd(48, 18), 6);
/// assert_eq!(gcd(100, 25), 25);
/// ```
pub fn gcd(a: usize, b: usize) -> usize {
    if b == 0 {
        return a;
    }
    gcd(b, a % b)
}
