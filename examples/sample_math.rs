use rust_lib::math::{gcd, mod_pow, pow};

fn main() {
    println!("gcd(48, 18) = {}", gcd(48, 18));
    println!("pow(2, 10) = {}", pow(2, 10));
    println!("mod_pow(2, 10, 1000) = {}", mod_pow(2, 10, 1000));
}
