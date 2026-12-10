# Comparison

ucumber against the UCUM crates of crates.io, each called through its text API: `octofhir-ucum` 0.9.3, `ucum-units` 0.1.0, `ucum` 0.2.0, `tlq-ucum` 0.1.10 and `pubunit` 0.1.0.

```sh
cargo run --release --manifest-path comparison/Cargo.toml -- report
```

The functional tests are those of `FHIR/Ucum-java` in `tests/data`. The exact cases convert 100 values between prefixed forms of 12 metric units and between 5 temperature scales. An input such as `6.3` is either its binary value or the decimal it prints as, and each crate rounds exactly for at most one of the two readings. Each hostile text runs in a fresh process with a limit of 20 s. Times are medians on one core of an AMD Ryzen Threadripper PRO 5975WX, measured at ucumber `df6cd07`.

## The UCUM functional tests

| crate | validations agreed of 558 | conversions agreed of 30 |
|---|---|---|
| ucumber | 558 | 30 |
| octofhir-ucum | 557 | 30 |
| ucum-units | 556 | 30 |
| ucum | 558 | 30 |
| tlq-ucum | 524 | 29 |
| pubunit | 555 | 30 |

## Commensurability

| commensurable | ucumber | octofhir-ucum | ucum-units | ucum | tlq-ucum | pubunit |
|---|---|---|---|---|---|---|
| `Cel`, `K` | yes | yes | yes | yes | yes | yes |
| `[pH]`, `mol/L` | yes | yes | yes | yes | no | error |
| `Hz`, `/s` | yes | yes | yes | yes | yes | yes |
| `Hz`, `rad/s` | no | no | no | no | no | no |
| `mol`, `1` | yes | yes | yes | yes | no | yes |
| `[IU]`, `[iU]` | yes | yes | no | yes | yes | error |
| `[IU]/L`, `[iU]/mL` | yes | yes | no | yes | yes | error |
| `[IU]`, `1` | no | no | no | no | yes | error |
| `mg{total}`, `mg` | yes | yes | yes | yes | error | yes |
| `dB`, `1` | yes | yes | yes | yes | error | error |

## Exact rounding

| crate | exact for the binary input, of 6800 | exact for the decimal input | largest relative error | refused | panicked |
|---|---|---|---|---|---|
| ucumber | 6800 | 6112 | 0.0e0 | 0 | 0 |
| octofhir-ucum | 6112 | 6800 | 0.0e0 | 0 | 0 |
| ucum-units | 3161 | 3118 | 5.7e-8 | 0 | 0 |
| ucum | 3191 | 3162 | 4.1e-8 | 0 | 0 |
| tlq-ucum | 4135 | 4490 | 1.0e0 | 608 | 377 |
| pubunit | 6112 | 6800 | 0.0e0 | 0 | 0 |

## Hostile texts

| text | ucumber | octofhir-ucum | ucum-units | ucum | tlq-ucum | pubunit |
|---|---|---|---|---|---|---|
| 100k nested parentheses | refused, 4 µs | refused, 155 µs | refused, 51 µs | refused, 17 µs | **abort** | refused, 1 µs |
| 10k nested parentheses | refused, 6 µs | refused, 67 µs | refused, 53 µs | refused, 6 µs | **abort** | refused, 1 µs |
| 100k products | refused, 6 µs | refused, 6.8 ms | **abort** | refused, 34 µs | accepted, 39.7 ms | refused, 1 µs |
| 100k quotients | refused, 5 µs | refused, 138 µs | **abort** | refused, 34 µs | accepted, 39.3 ms | refused, 3 µs |
| 100k solidi | refused, 2 µs | refused, 160 µs | refused, 5 µs | refused, 3 µs | refused, 73 µs | refused, 0 µs |
| cancelling products | refused, 1 µs | accepted, 43.3 ms | **abort** | refused, 150 µs | accepted, 82.2 ms | refused, 1 µs |
| exponent 2^31 | refused, 6 µs | refused, 75 µs | refused, 8 µs | refused, 2 µs | refused, 4 µs | refused, 3 µs |
| exponent 10^20 | refused, 6 µs | refused, 65 µs | refused, 6 µs | refused, 0 µs | refused, 4 µs | refused, 3 µs |
| `10*99999` | refused, 5 µs | accepted, 11 µs | accepted, 122 µs | refused, 0 µs | accepted, 489.2 ms | refused, 3 µs |
| `m127.m127` | refused, 10 µs | refused, 16 µs | accepted, 129 µs | refused, 1 µs | accepted, 490 µs | refused, 1 µs |
| `10*308.10*308` | refused, 5 µs | accepted, 17 µs | accepted, 129 µs | refused, 0 µs | accepted, 578 µs | refused, 0 µs |
| 1 MB annotation | refused, 2 µs | accepted, 1.2 ms | accepted, 718 µs | accepted, 475 µs | refused, 721 µs | refused, 0 µs |
| `[pi]9.[pi]-9` 19 times | accepted, 892 µs | accepted, 79 µs | accepted, 132 µs | accepted, 12 µs | accepted, 109.9 ms | accepted, 140 µs |

## Speed

| crate | validate a clinical unit (ns) | convert between clinical units (ns) | first validation and conversion of a process (µs) |
|---|---|---|---|
| ucumber | 503 | 1195 | 22 |
| octofhir-ucum | 405 | 1595 | 33 |
| ucum-units | 211 | 366 | 223 |
| ucum | 156 | 257 | 192 |
| tlq-ucum | 7235 | 13238 | 808 |
| pubunit | 606 | 4347 | 1155 |
