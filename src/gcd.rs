/// 最大公約数 (Greatest Common Divisor)
/// ユークリッド互除法
///
/// # 原理
/// 
/// gcd(a, b) = gcd(b, a % b) ( b != 0)
/// gcd(a, 0) = a
/// 
/// # 計算量
/// 
/// - 時間計算量: O(log(min(a, b)))
/// - 空間計算量: O(log(min(a, b))) (再帰呼び出しの深さ)
/// 
/// ただし a, b > 0 とする
/// どちらかが 0 の場合は O(1)
///
/// # 注意事項
///
/// gcd(0, 0) = 0 とする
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
