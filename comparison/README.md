# Comparison

ucumber against the UCUM crates of crates.io, each called through its text API: `octofhir-ucum` 0.9.3, `ucum-units` 0.1.0, `ucum` 0.2.0, `tlq-ucum` 0.1.10 and `pubunit` 0.1.0.

```sh
cargo run --release --manifest-path comparison/Cargo.toml -- report
```

The functional tests are those of `FHIR/Ucum-java` in `tests/data`. The exact cases convert 100 values between prefixed forms of 12 metric units and between 5 temperature scales. An input such as `6.3` is either its binary value or the decimal it prints as, and each crate rounds exactly for at most one of the two readings. Each hostile text runs in a fresh process with a limit of 20 s. Times are medians on one core of an AMD Ryzen Threadripper PRO 5975WX, measured at ucumber `548d502`.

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
| 100k nested parentheses | refused, 3 µs | refused, 150 µs | refused, 48 µs | refused, 10 µs | **abort** | refused, 1 µs |
| 10k nested parentheses | refused, 3 µs | refused, 66 µs | refused, 57 µs | refused, 14 µs | **abort** | refused, 5 µs |
| 100k products | refused, 3 µs | refused, 7.2 ms | **abort** | refused, 36 µs | accepted, 38.6 ms | refused, 1 µs |
| 100k quotients | refused, 4 µs | refused, 132 µs | **abort** | refused, 36 µs | accepted, 39.7 ms | refused, 1 µs |
| 100k solidi | refused, 2 µs | refused, 155 µs | refused, 6 µs | refused, 2 µs | refused, 52 µs | refused, 0 µs |
| cancelling products | refused, 1 µs | accepted, 44.6 ms | **abort** | refused, 148 µs | accepted, 78.3 ms | refused, 3 µs |
| exponent 2^31 | refused, 9 µs | refused, 68 µs | refused, 7 µs | refused, 0 µs | refused, 8 µs | refused, 1 µs |
| exponent 10^20 | refused, 6 µs | refused, 62 µs | refused, 5 µs | refused, 0 µs | refused, 4 µs | refused, 3 µs |
| `10*99999` | refused, 6 µs | accepted, 9 µs | accepted, 133 µs | refused, 0 µs | accepted, 482.1 ms | refused, 3 µs |
| `m127.m127` | refused, 8 µs | refused, 26 µs | accepted, 138 µs | refused, 1 µs | accepted, 465 µs | refused, 3 µs |
| `10*308.10*308` | refused, 6 µs | accepted, 10 µs | accepted, 118 µs | refused, 0 µs | accepted, 565 µs | refused, 1 µs |
| 1 MB annotation | refused, 4 µs | accepted, 1.2 ms | accepted, 726 µs | accepted, 474 µs | refused, 596 µs | refused, 2 µs |
| `[pi]9.[pi]-9` 19 times | accepted, 93 µs | accepted, 77 µs | accepted, 128 µs | accepted, 13 µs | accepted, 107.5 ms | accepted, 135 µs |

## Speed

| crate | validate a clinical unit (ns) | convert between clinical units (ns) | first validation and conversion of a process (µs) |
|---|---|---|---|
| ucumber | 290 | 636 | 21 |
| octofhir-ucum | 403 | 1558 | 31 |
| ucum-units | 215 | 359 | 215 |
| ucum | 147 | 255 | 193 |
| tlq-ucum | 7247 | 13154 | 798 |
| pubunit | 616 | 4392 | 1182 |
