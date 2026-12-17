# ucumber

[![CI](https://github.com/LucaCappelletti94/ucumber/actions/workflows/rust.yml/badge.svg)](https://github.com/LucaCappelletti94/ucumber/actions/workflows/rust.yml)
[![codecov](https://codecov.io/gh/LucaCappelletti94/ucumber/graph/badge.svg)](https://codecov.io/gh/LucaCappelletti94/ucumber)
[![crates.io](https://img.shields.io/crates/v/ucumber.svg)](https://crates.io/crates/ucumber)
[![docs.rs](https://docs.rs/ucumber/badge.svg)](https://docs.rs/ucumber)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](https://github.com/LucaCappelletti94/ucumber/blob/main/LICENSE)
[![MSRV](https://img.shields.io/badge/rustc-1.88-orange.svg)](https://github.com/LucaCappelletti94/ucumber/blob/main/Cargo.toml)

Units of the [Unified Code for Units of Measure](https://ucum.org), read by an [LR(1) grammar](https://github.com/LucaCappelletti94/ucumber/blob/main/grammar/ucum.lalrpop), in `no_std` with `alloc`.

```rust
use ucumber::{Unit, ValidationError};

let microliter: Unit = "uL".parse()?;
let cubic_meter: Unit = "m3".parse()?;
assert_eq!(microliter.convert(250.0, &cubic_meter)?, 2.5e-7);

let celsius: Unit = "Cel".parse()?;
assert_eq!(celsius.convert(100.0, &"[degF]".parse()?)?, 212.0);
assert_eq!("[pH]".parse::<Unit>()?.convert(7.0, &"mol/L".parse()?)?, 1e-7);

let kilometer: Unit = "km".parse()?;
assert_eq!(kilometer.quotient(&"h".parse()?)?, "km/h".parse()?);
assert_eq!("N".parse::<Unit>()?.dimension().to_string(), "kg.m.s-2");

assert_eq!(Unit::validate_strict("kg/(m.s2)"), Ok(()));
assert_eq!(Unit::validate_strict("m+2"), Err(ValidationError::NotStrict));
assert_eq!(Unit::validate_commensurable("mg", "mL"), Err(ValidationError::Incommensurable));
# Ok::<(), Box<dyn std::error::Error>>(())
```

Ratio units, `Cel`, `[degF]` and `[degRe]` convert exactly and round once to the nearest `f64`. The other special units go through their functions in [`libm`](https://crates.io/crates/libm), so every target gives the same bits. A unit is at most 256 bytes, with exponents in -127 to 127 and factors below 2^4096.

The SQL functions `ucum_is_valid`, `ucum_is_strict`, `ucum_is_commensurable`, `ucum_convert`, `ucum_is_same_unit`, `ucum_is_ratio_scale` and `ucum_coherent_unit` come to PostgreSQL as the [extension](https://github.com/LucaCappelletti94/ucumber/tree/main/extensions/postgres) `pg_ucumber`, and the feature `diesel-sqlite` registers them on a SQLite connection through `sqlite::register`. The feature `diesel` declares them for Diesel's query builder on either backend in `ucumber::sql`.

The parser and the unit table are generated from the grammar and from the [UCUM essence table](https://github.com/LucaCappelletti94/ucumber/blob/main/ucum/ucum-essence.xml), which keeps [its own licence](https://github.com/LucaCappelletti94/ucumber/blob/main/ucum/LICENSE.md). The [comparison](https://github.com/LucaCappelletti94/ucumber/tree/main/comparison) measures the crate against the other UCUM crates of crates.io.
