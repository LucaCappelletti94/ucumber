//! Compares the UCUM crates of crates.io on the UCUM functional tests, exact
//! rounding, hostile texts, the first call of a process and throughput.
//! `report` prints every table as Markdown.

use std::{
    env,
    hint::black_box,
    os::unix::process::ExitStatusExt,
    panic::{AssertUnwindSafe, catch_unwind},
    process::{Command, ExitCode, Stdio},
    str::FromStr,
    thread::sleep,
    time::{Duration, Instant},
};

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{ToPrimitive, Zero};
use roxmltree::Document;
use rust_decimal::Decimal;

/// The operations every crate offers on texts.
trait Engine {
    /// Whether the text is a unit.
    fn validate(&self, unit: &str) -> bool;
    /// Whether two units measure the same kind of quantity, if both are units.
    fn comparable(&self, left: &str, right: &str) -> Option<bool>;
    /// The value in the other unit, if it converts.
    fn convert(&self, value: f64, from: &str, to: &str) -> Option<f64>;
}

struct Ucumber;

impl Engine for Ucumber {
    fn validate(&self, unit: &str) -> bool {
        unit.parse::<ucumber::Unit>().is_ok()
    }
    fn comparable(&self, left: &str, right: &str) -> Option<bool> {
        let left: ucumber::Unit = left.parse().ok()?;
        Some(left.is_commensurable(&right.parse().ok()?))
    }
    fn convert(&self, value: f64, from: &str, to: &str) -> Option<f64> {
        let from: ucumber::Unit = from.parse().ok()?;
        from.convert(value, &to.parse().ok()?).ok()
    }
}

struct Octofhir;

impl Engine for Octofhir {
    fn validate(&self, unit: &str) -> bool {
        octofhir_ucum::validate(unit).is_ok()
    }
    fn comparable(&self, left: &str, right: &str) -> Option<bool> {
        octofhir_ucum::is_comparable(left, right).ok()
    }
    fn convert(&self, value: f64, from: &str, to: &str) -> Option<f64> {
        octofhir_ucum::convert(value, from, to).ok()
    }
}

struct UcumUnits;

impl Engine for UcumUnits {
    fn validate(&self, unit: &str) -> bool {
        ucum_units::validate(unit).is_ok()
    }
    fn comparable(&self, left: &str, right: &str) -> Option<bool> {
        ucum_units::is_comparable(left, right).ok()
    }
    fn convert(&self, value: f64, from: &str, to: &str) -> Option<f64> {
        ucum_units::convert(value, from, to).ok()
    }
}

struct Ucum(ucum::system::UnitSystem<f64>);

impl Engine for Ucum {
    fn validate(&self, unit: &str) -> bool {
        self.0.validate_unit(unit).is_ok()
    }
    fn comparable(&self, left: &str, right: &str) -> Option<bool> {
        Some(self.0.validate_unit(left).ok()? == self.0.validate_unit(right).ok()?)
    }
    fn convert(&self, value: f64, from: &str, to: &str) -> Option<f64> {
        self.0.convert(&self.0.make_quantity(value, from).ok()?, to).ok()
    }
}

/// `tlq-ucum` converts decimals, so a value enters as its shortest decimal.
struct Tlq;

impl Engine for Tlq {
    fn validate(&self, unit: &str) -> bool {
        tlq_ucum::validate(unit).is_ok()
    }
    fn comparable(&self, left: &str, right: &str) -> Option<bool> {
        tlq_ucum::convertible(left, right).ok()
    }
    fn convert(&self, value: f64, from: &str, to: &str) -> Option<f64> {
        let value = Decimal::from_scientific(&format!("{value:e}"))
            .or_else(|_| Decimal::from_str(&value.to_string()))
            .ok()?;
        tlq_ucum::convert_decimal(value, from, to).ok()?.to_string().parse().ok()
    }
}

/// `pubunit` converts exact rationals, so a value enters as its shortest
/// decimal and leaves rounded once.
struct Pubunit(pubunit::Registry);

impl Engine for Pubunit {
    fn validate(&self, unit: &str) -> bool {
        self.0.validate(unit).is_ok()
    }
    fn comparable(&self, left: &str, right: &str) -> Option<bool> {
        let left = self.0.reduce(left).ok()?;
        Some(left.dimension() == self.0.reduce(right).ok()?.dimension())
    }
    fn convert(&self, value: f64, from: &str, to: &str) -> Option<f64> {
        let value: pubunit::Rational = format!("{value:e}").parse().ok()?;
        let converted = self.0.convert(&value, from, to).ok()?.to_string();
        match converted.split_once('/') {
            Some((numerator, denominator)) => {
                BigRational::new(numerator.parse().ok()?, denominator.parse().ok()?).to_f64()
            }
            None => converted.parse().ok(),
        }
    }
}

/// The crates, `ucumber` first.
const ENGINES: [&str; 6] =
    ["ucumber", "octofhir-ucum", "ucum-units", "ucum", "tlq-ucum", "pubunit"];

fn engine(name: &str) -> Option<Box<dyn Engine>> {
    Some(match name {
        "ucumber" => Box::new(Ucumber),
        "octofhir-ucum" => Box::new(Octofhir),
        "ucum-units" => Box::new(UcumUnits),
        "ucum" => Box::new(Ucum(ucum::system::UnitSystem::default())),
        "tlq-ucum" => Box::new(Tlq),
        "pubunit" => {
            Box::new(Pubunit(
                pubunit::Registry::ucum().with_annotations(pubunit::Annotations::Ucum),
            ))
        }
        _ => return None,
    })
}

fn engines() -> Vec<(&'static str, Box<dyn Engine>)> {
    ENGINES.iter().filter_map(|name| Some((*name, engine(name)?))).collect()
}

/// Prints the header of a Markdown table.
fn header(columns: &[&str]) {
    println!("| {} |", columns.join(" | "));
    println!("|{}", "---|".repeat(columns.len()));
}

const TESTS: &str = include_str!("../../tests/data/UcumFunctionalTests.xml");

/// The cases of one section of the functional tests.
fn cases(section: &str) -> Vec<Vec<(String, String)>> {
    let Ok(document) = Document::parse(TESTS) else { return Vec::new() };
    document
        .descendants()
        .filter(|node| {
            node.has_tag_name("case")
                && node.parent().is_some_and(|parent| parent.has_tag_name(section))
        })
        .map(|case| {
            case.attributes()
                .map(|attribute| (attribute.name().to_owned(), attribute.value().to_owned()))
                .collect()
        })
        .collect()
}

fn attribute<'case>(case: &'case [(String, String)], name: &str) -> &'case str {
    case.iter().find(|(key, _)| key == name).map_or("", |(_, value)| value)
}

/// Whether a result matches an outcome to the decimals the outcome writes, as
/// `FHIR/Ucum-java` checks it.
fn matches(result: f64, outcome: &str) -> bool {
    let Ok(expected) = outcome.parse::<f64>() else { return false };
    let decimals = outcome
        .split_once('.')
        .map_or(0, |(_, fraction)| fraction.chars().take_while(char::is_ascii_digit).count());
    let tolerance = 0.51 / 10_f64.powi(i32::try_from(decimals).unwrap_or(i32::MAX));
    (result - expected).abs() <= tolerance + expected.abs() * 1e-15
}

/// The validation and conversion cases of the functional tests, with each
/// disagreement on standard error.
fn functional() {
    let validations = cases("validation");
    let conversions = cases("conversion");
    header(&[
        "crate",
        &format!("validations agreed of {}", validations.len()),
        &format!("conversions agreed of {}", conversions.len()),
    ]);
    for (name, engine) in engines() {
        let wrong_validations: Vec<_> = validations
            .iter()
            .filter(|case| {
                engine.validate(attribute(case, "unit")) != (attribute(case, "valid") == "true")
            })
            .collect();
        let wrong_conversions: Vec<_> = conversions
            .iter()
            .filter(|case| {
                let value = attribute(case, "value").parse().unwrap_or(f64::NAN);
                let converted =
                    engine.convert(value, attribute(case, "srcUnit"), attribute(case, "dstUnit"));
                !converted.is_some_and(|converted| matches(converted, attribute(case, "outcome")))
            })
            .collect();
        println!(
            "| {name} | {} | {} |",
            validations.len() - wrong_validations.len(),
            conversions.len() - wrong_conversions.len()
        );
        for case in wrong_validations.iter().chain(&wrong_conversions) {
            eprintln!("{name} disagrees on {case:?}");
        }
    }
}

/// Pairs on which readings of UCUM differ.
const PAIRS: [(&str, &str); 10] = [
    ("Cel", "K"),
    ("[pH]", "mol/L"),
    ("Hz", "/s"),
    ("Hz", "rad/s"),
    ("mol", "1"),
    ("[IU]", "[iU]"),
    ("[IU]/L", "[iU]/mL"),
    ("[IU]", "1"),
    ("mg{total}", "mg"),
    ("dB", "1"),
];

fn semantics() {
    let engines = engines();
    let mut columns = vec!["commensurable"];
    columns.extend(engines.iter().map(|(name, _)| *name));
    header(&columns);
    for (left, right) in PAIRS {
        let answers: Vec<&str> = engines
            .iter()
            .map(|(_, engine)| {
                match engine.comparable(left, right) {
                    Some(true) => "yes",
                    Some(false) => "no",
                    None => "error",
                }
            })
            .collect();
        println!("| `{left}`, `{right}` | {} |", answers.join(" | "));
    }
}

/// The decimal prefixes as their power of ten.
const PREFIXES: [(&str, i32); 21] = [
    ("", 0),
    ("Y", 24),
    ("Z", 21),
    ("E", 18),
    ("P", 15),
    ("T", 12),
    ("G", 9),
    ("M", 6),
    ("k", 3),
    ("h", 2),
    ("da", 1),
    ("d", -1),
    ("c", -2),
    ("m", -3),
    ("u", -6),
    ("n", -9),
    ("p", -12),
    ("f", -15),
    ("a", -18),
    ("z", -21),
    ("y", -24),
];

const ATOMS: [&str; 12] = ["m", "g", "s", "L", "mol", "Pa", "J", "W", "V", "Hz", "N", "Bq"];

/// A fraction as its numerator and denominator.
type Fraction = (i64, i64);

/// Temperature scales with `kelvin = (value + offset) · scale`.
const TEMPERATURES: [(&str, Fraction, Fraction); 5] = [
    ("K", (0, 1), (1, 1)),
    ("Cel", (27315, 100), (1, 1)),
    ("[degF]", (45967, 100), (5, 9)),
    ("[degR]", (0, 1), (5, 9)),
    ("[degRe]", (21852, 100), (5, 4)),
];

fn fraction((numerator, denominator): Fraction) -> BigRational {
    BigRational::new(numerator.into(), denominator.into())
}

fn ten_to(power: i32) -> BigRational {
    let magnitude = BigRational::from_integer(BigInt::from(10).pow(power.unsigned_abs()));
    if power < 0 { magnitude.recip() } else { magnitude }
}

/// Values as a clinical record writes them, and deterministic arbitrary ones.
fn values() -> Vec<f64> {
    let mut values = vec![
        0.1, 0.2, 0.3, 1.1, 2.5, 6.3, 7.4, 36.6, 37.5, 98.6, 101.3, 120.0, 250.0, 0.025, 1.0e-3,
        4.5e6, 1.73, 0.9, 5.5, 140.0, 3.25, 72.5, 1013.25, 0.07, 12.34,
    ];
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    for _ in 0..75 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let fraction = (state >> 11) as f64 / (1_u64 << 53) as f64;
        let exponent = i32::try_from(state % 13).unwrap_or(0) - 6;
        values.push((1.0 + fraction) * 10_f64.powi(exponent));
    }
    values
}

/// A conversion with the nearest `f64` to its exact result, reading the input
/// as its binary value and as its shortest decimal.
struct Exact {
    value: f64,
    from: String,
    to: String,
    binary: f64,
    decimal: f64,
}

fn exact_cases() -> Vec<Exact> {
    let mut cases = Vec::new();
    for value in values() {
        let Some(binary) = BigRational::from_float(value) else { continue };
        let decimal = decimal_rational(&format!("{value:e}"));
        for (index, atom) in ATOMS.iter().enumerate() {
            for exponent in [1_i32, 2, 3, -1] {
                let spread = usize::try_from(exponent.unsigned_abs()).unwrap_or(0);
                let (from_prefix, from_power) =
                    PREFIXES[(index * 7 + spread * 3 + 1) % PREFIXES.len()];
                let (to_prefix, to_power) =
                    PREFIXES[(index * 5 + spread * 11 + 4) % PREFIXES.len()];
                let suffix = if exponent == 1 { String::new() } else { exponent.to_string() };
                let ratio = ten_to(from_power * exponent) / ten_to(to_power * exponent);
                cases.push(Exact {
                    value,
                    from: format!("{from_prefix}{atom}{suffix}"),
                    to: format!("{to_prefix}{atom}{suffix}"),
                    binary: round(&(&binary * &ratio)),
                    decimal: round(&(&decimal * &ratio)),
                });
            }
        }
        for (from, from_offset, from_scale) in TEMPERATURES {
            for (to, to_offset, to_scale) in TEMPERATURES.into_iter().filter(|(to, ..)| *to != from)
            {
                let exact = |input: &BigRational| {
                    round(
                        &((input + fraction(from_offset)) * fraction(from_scale)
                            / fraction(to_scale)
                            - fraction(to_offset)),
                    )
                };
                cases.push(Exact {
                    value,
                    from: from.to_owned(),
                    to: to.to_owned(),
                    binary: exact(&binary),
                    decimal: exact(&decimal),
                });
            }
        }
    }
    cases
}

/// The rational a decimal text such as `6.3e0` writes.
fn decimal_rational(text: &str) -> BigRational {
    let (mantissa, exponent) = text.split_once('e').unwrap_or((text, "0"));
    let exponent: i32 = exponent.parse().unwrap_or(0);
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let digits: BigInt = format!("{whole}{fraction}").parse().unwrap_or_default();
    BigRational::from_integer(digits)
        * ten_to(exponent - i32::try_from(fraction.len()).unwrap_or(0))
}

fn round(exact: &BigRational) -> f64 {
    if exact.is_zero() { 0.0 } else { exact.to_f64().unwrap_or(f64::NAN) }
}

fn same(converted: f64, exact: f64) -> bool {
    converted.to_bits() == exact.to_bits() || (converted == 0.0 && exact == 0.0)
}

/// The error relative to the nearer of the two exact results.
fn relative_error(converted: f64, case: &Exact) -> f64 {
    let off = |exact: f64| {
        if exact == 0.0 { converted.abs() } else { ((converted - exact) / exact).abs() }
    };
    off(case.binary).min(off(case.decimal))
}

fn exactness() {
    std::panic::set_hook(Box::new(|_| {}));
    let cases = exact_cases();
    header(&[
        "crate",
        &format!("exact for the binary input, of {}", cases.len()),
        "exact for the decimal input",
        "largest relative error",
        "refused",
        "panicked",
    ]);
    for (name, engine) in engines() {
        let (mut binary, mut decimal, mut refused, mut panicked) = (0, 0, 0, 0);
        let mut worst = 0.0_f64;
        for case in &cases {
            match catch_unwind(AssertUnwindSafe(|| {
                engine.convert(case.value, &case.from, &case.to)
            })) {
                Ok(Some(converted)) => {
                    binary += usize::from(same(converted, case.binary));
                    decimal += usize::from(same(converted, case.decimal));
                    worst = worst.max(relative_error(converted, case));
                }
                Ok(None) => refused += 1,
                Err(_) => panicked += 1,
            }
        }
        println!("| {name} | {binary} | {decimal} | {worst:.1e} | {refused} | {panicked} |");
    }
    drop(std::panic::take_hook());
}

/// Texts built to exhaust a parser, each named.
fn hostile_cases() -> Vec<(&'static str, String)> {
    let count = 100_000;
    vec![
        ("100k nested parentheses", format!("{}m{}", "(".repeat(count), ")".repeat(count))),
        ("10k nested parentheses", format!("{}m{}", "(".repeat(10_000), ")".repeat(10_000))),
        ("100k products", format!("m{}", ".m".repeat(count))),
        ("100k quotients", format!("m{}", "/m".repeat(count))),
        ("100k solidi", "/".repeat(count)),
        ("cancelling products", format!("m{}", ".m-1.m".repeat(count))),
        ("exponent 2^31", "m2147483648".to_owned()),
        ("exponent 10^20", "m99999999999999999999".to_owned()),
        ("`10*99999`", "10*99999".to_owned()),
        ("`m127.m127`", "m127.m127".to_owned()),
        ("`10*308.10*308`", "10*308.10*308".to_owned()),
        ("1 MB annotation", format!("{{{}}}", "a".repeat(1_000_000))),
        ("`[pi]9.[pi]-9` 19 times", "[pi]9.[pi]-9.".repeat(19).trim_end_matches('.').to_owned()),
    ]
}

/// Reads one hostile text with one crate, for `report` to watch.
fn hostile(name: &str, index: usize) -> ExitCode {
    let (Some(engine), Some((_, text))) = (engine(name), hostile_cases().into_iter().nth(index))
    else {
        return ExitCode::FAILURE;
    };
    let start = Instant::now();
    let valid = engine.validate(&text);
    println!("{} {}", if valid { "accepted" } else { "refused" }, start.elapsed().as_micros());
    ExitCode::SUCCESS
}

/// Runs this program with `arguments` and returns its standard output, or why
/// it did not finish.
fn child(arguments: &[&str], limit: Duration) -> Result<String, String> {
    let program = env::current_exe().map_err(|error| error.to_string())?;
    let mut child = Command::new(program)
        .args(arguments)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| error.to_string())?;
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait().map_err(|error| error.to_string())? {
            let output = child.wait_with_output().map_err(|error| error.to_string())?;
            return match (status.code(), status.signal()) {
                (Some(0), _) => Ok(String::from_utf8_lossy(&output.stdout).into_owned()),
                (Some(101), _) => Err("panic".to_owned()),
                (_, Some(6)) => Err("abort".to_owned()),
                (_, Some(11)) => Err("segmentation fault".to_owned()),
                (code, signal) => Err(format!("exit {code:?}, signal {signal:?}")),
            };
        }
        if start.elapsed() > limit {
            drop(child.kill());
            drop(child.wait());
            return Err(format!("over {} s", limit.as_secs()));
        }
        sleep(Duration::from_millis(5));
    }
}

fn hostile_table() {
    let mut columns = vec!["text"];
    columns.extend(ENGINES);
    header(&columns);
    for (index, (label, _)) in hostile_cases().iter().enumerate() {
        let cells: Vec<String> = ENGINES
            .iter()
            .map(|name| {
                match child(&["hostile", name, &index.to_string()], Duration::from_secs(20)) {
                    Ok(output) => {
                        let mut words = output.split_whitespace();
                        let verdict = words.next().unwrap_or_default();
                        let micros: f64 =
                            words.next().and_then(|time| time.parse().ok()).unwrap_or(0.0);
                        if micros >= 1000.0 {
                            format!("{verdict}, {:.1} ms", micros / 1000.0)
                        } else {
                            format!("{verdict}, {micros} µs")
                        }
                    }
                    Err(reason) => format!("**{reason}**"),
                }
            })
            .collect();
        println!("| {label} | {} |", cells.join(" | "));
    }
}

/// The first validation and conversion of a fresh process.
fn cold(name: &str) -> ExitCode {
    let start = Instant::now();
    let Some(engine) = engine(name) else { return ExitCode::FAILURE };
    black_box(engine.validate(black_box("mg/dL")));
    black_box(engine.convert(black_box(98.6), black_box("[degF]"), black_box("Cel")));
    println!("{}", start.elapsed().as_nanos());
    ExitCode::SUCCESS
}

const CLINICAL: [&str; 24] = [
    "mg/dL",
    "mmol/L",
    "10*3/uL",
    "10*9/L",
    "g/dL",
    "mL/min/{1.73_m2}",
    "[iU]/L",
    "mm[Hg]",
    "Cel",
    "[degF]",
    "kg",
    "[lb_av]",
    "cm",
    "[in_i]",
    "kg/m2",
    "/min",
    "ug/(kg.h)",
    "%",
    "mL",
    "U/L",
    "meq/L",
    "ng/mL",
    "pg/mL",
    "fL",
];

const CLINICAL_CONVERSIONS: [(f64, &str, &str); 12] = [
    (98.6, "[degF]", "Cel"),
    (37.5, "Cel", "[degF]"),
    (180.0, "[lb_av]", "kg"),
    (70.0, "[in_i]", "cm"),
    (120.0, "mm[Hg]", "kPa"),
    (5.4, "mmol/L", "umol/L"),
    (4.5, "10*3/uL", "10*9/L"),
    (13.5, "g/dL", "g/L"),
    (250.0, "uL", "mL"),
    (60.0, "/min", "/s"),
    (2.5, "mg/kg", "ug/g"),
    (100.0, "km/h", "m/s"),
];

/// The median time of one call over passes of 100 ms.
fn time(mut pass: impl FnMut() -> usize) -> f64 {
    for _ in 0..3 {
        black_box(pass());
    }
    let mut samples: Vec<f64> = (0..15)
        .map(|_| {
            let start = Instant::now();
            let mut calls = 0;
            while start.elapsed() < Duration::from_millis(100) {
                calls += pass();
            }
            start.elapsed().as_secs_f64() * 1e9 / calls as f64
        })
        .collect();
    samples.sort_by(f64::total_cmp);
    samples[samples.len() / 2]
}

fn speed() {
    header(&[
        "crate",
        "validate a clinical unit (ns)",
        "convert between clinical units (ns)",
        "first validation and conversion of a process (µs)",
    ]);
    for (name, engine) in engines() {
        let validate = time(|| {
            for unit in CLINICAL {
                black_box(engine.validate(black_box(unit)));
            }
            CLINICAL.len()
        });
        let convert = time(|| {
            for (value, from, to) in CLINICAL_CONVERSIONS {
                black_box(engine.convert(black_box(value), black_box(from), black_box(to)));
            }
            CLINICAL_CONVERSIONS.len()
        });
        let mut firsts: Vec<f64> = (0..21)
            .filter_map(|_| child(&["cold", name], Duration::from_secs(20)).ok())
            .filter_map(|output| output.trim().parse::<f64>().ok())
            .collect();
        firsts.sort_by(f64::total_cmp);
        let first = firsts.get(firsts.len() / 2).map_or(f64::NAN, |nanos| nanos / 1000.0);
        println!("| {name} | {validate:.0} | {convert:.0} | {first:.0} |");
    }
}

fn report() {
    println!("### The UCUM functional tests\n");
    functional();
    println!("\n### Commensurability\n");
    semantics();
    println!("\n### Exact rounding\n");
    exactness();
    println!("\n### Hostile texts\n");
    hostile_table();
    println!("\n### Speed\n");
    speed();
}

fn main() -> ExitCode {
    let arguments: Vec<String> = env::args().skip(1).collect();
    match arguments.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["report"] => report(),
        ["hostile", name, index] => return hostile(name, index.parse().unwrap_or(usize::MAX)),
        ["cold", name] => return cold(name),
        _ => {
            eprintln!("usage: report");
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}
