
# Rust競プロライブラリ

競技プログラミング用のユーティリティライブラリです。
提出コードへのコピー・再利用やアルゴリズムの学習・復習を目的としています。
モジュールごとに整理し、テスト・サンプル・ドキュメントを整備しています。

## アルゴリズム一覧

### 数論（Number Theory）

| アルゴリズム | 概要 | 時間計算量 | 空間計算量 |
|---|---|---|---|
| [gcd](src/math.rs) | 最大公約数（ユークリッドの互除法） | O(log min(a, b)) | O(log min(a, b)) |
| [pow](src/math.rs) | 累乗（繰り返し二乗法） | O(log n) | O(1) |
| [mod_pow](src/math.rs) | 累乗の剰余（繰り返し二乗法） | O(log n) | O(1) |

## テスト実行

```bash
cargo test
```

## サンプル実行

```bash
cargo run --example sample_gcd
```

## ドキュメント生成

```bash
cargo doc --open
```
