//! 数学 (Mathematics)
//!
//! 競技プログラミングで使用する数学関連のアルゴリズム。

/// 最大公約数 (Greatest Common Divisor)
/// ユークリッド互除法
///
/// # 原理
///
/// - `gcd(a, b) = gcd(b, a % b)`` ( b != 0)
/// - `gcd(a, 0) = a``
///
/// # 計算量
///
/// - 時間計算量: O(log(min(a, b)))
/// - 空間計算量: O(log(min(a, b))) (再帰呼び出しの深さ)
///
/// ただし `a, b > 0` とする
/// どちらかが 0 の場合は O(1)
///
/// # 注意事項
///
/// `gcd(0, 0) = 0` とする
///
/// # 使用例
///
/// ```
/// use rust_lib::math::gcd;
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

/// 累乗 (Power)
///
/// 繰り返し二乗法
///
/// # 原理
///
/// 指数 n を二進数で表現し、必要な累乗を掛け合わせる。
///
/// - n が偶数: `x^n = (x^2)^(n/2)`
/// - n が奇数: `x^n = x * (x^2)^((n-1)/2)`
///
/// # 計算量
///
/// - 時間計算量: O(log n)
/// - 空間計算量: O(1)
///
/// n = 0 の場合は O(1)。
///
/// # 注意事項
///
/// - 計算結果が usize の範囲内であること。
/// - `pow(x, 0) = 1` とする。
/// - `pow(0, 0) = 1` とする。
///
/// # 使用例
///
/// ```
/// use rust_lib::math::pow;
///
/// assert_eq!(pow(2, 10), 1024);
/// assert_eq!(pow(3, 4), 81);
/// ```
pub fn pow(mut x: usize, mut n: usize) -> usize {
    let mut ret = 1;
    while n > 0 {
        if n & 1 == 1 {
            ret *= x;
        }
        n >>= 1;
        if n > 0 {
            x *= x;
        }
    }
    ret
}

/// 累乗の剰余 (Modular Exponentiation)
///
/// 繰り返し二乗法
///
/// # 原理
///
/// 繰り返し二乗法の各乗算で剰余を取る。
///
/// - `(a * b) % m = ((a % m) * (b % m)) % m`
/// - n が偶数: `x^n = (x^2)^(n/2)`
/// - n が奇数: `x^n = x * (x^2)^((n-1)/2)`
///
/// # 計算量
///
/// - 時間計算量: O(log n)
/// - 空間計算量: O(1)
///
/// n = 0 の場合は O(1)。
///
/// # 注意事項
///
/// - m > 0 であること。
/// - 途中の乗算が usize の範囲内であること。
/// - `mod_pow(x, 0, m) = 1 % m` とする。
/// - m = 1 の場合は常に 0 を返す。
///
/// # 使用例
///
/// ```
/// use rust_lib::math::mod_pow;
///
/// assert_eq!(mod_pow(2, 10, 1000), 24);
/// assert_eq!(mod_pow(3, 4, 7), 4);
/// ```
pub fn mod_pow(mut x: usize, mut n: usize, m: usize) -> usize {
    let mut ret = 1 % m;
    x %= m;
    while n > 0 {
        if n & 1 == 1 {
            ret = ret * x % m;
        }
        x = x * x % m;
        n >>= 1;
    }
    ret
}
