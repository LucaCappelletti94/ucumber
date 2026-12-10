//! Texts built to exhaust a parser, each refused or read within the bounds, on
//! a stack of 16 KiB, as small as a microcontroller's. Unoptimised builds get
//! 128 KiB for the frames of the generated parser. WASI has no threads, so
//! there the work runs on the main stack of 1 MiB that `wasmtime` gives.

use ucumber::{ConversionError, MAXIMUM_LENGTH, Unit, UnitError};

/// Runs `work` on a small stack.
#[cfg(not(target_os = "wasi"))]
fn on_small_stack<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    let kibibytes = if cfg!(debug_assertions) { 128 } else { 16 };
    std::thread::Builder::new().stack_size(kibibytes << 10).spawn(work).ok()?.join().ok()
}

/// Runs `work` on the main stack.
#[cfg(target_os = "wasi")]
fn on_small_stack<T>(work: impl FnOnce() -> T) -> Option<T> {
    Some(work())
}

#[test]
fn hostile_texts_are_refused_or_bounded() {
    let count = 100_000;
    let too_long = |text: String| (text.clone(), Err(UnitError::TooLong { length: text.len() }));
    let cases = [
        too_long(format!("{}m{}", "(".repeat(count), ")".repeat(count))),
        too_long(format!("m{}", ".m".repeat(count))),
        too_long(format!("m{}", "/m".repeat(count))),
        too_long("/".repeat(count)),
        ("m2147483648".to_owned(), Err(UnitError::Exponent)),
        ("m99999999999999999999".to_owned(), Err(UnitError::Exponent)),
        ("10*99999".to_owned(), Err(UnitError::Exponent)),
        too_long(format!("{{{}}}", "a".repeat(1_000_000))),
        ("m-128".to_owned(), Err(UnitError::Exponent)),
        ("m127.m127".to_owned(), Err(UnitError::Exponent)),
        ("m64.m64".to_owned(), Err(UnitError::Exponent)),
        ("10*308.10*308".to_owned(), Err(UnitError::Exponent)),
        too_long(format!("m{}", ".m-1.m".repeat(count))),
        too_long(format!("m{}", "/m/m-1".repeat(count))),
    ];
    for (text, expected) in cases {
        let label: String = text.chars().take(24).collect();
        let parsed = on_small_stack(move || text.parse::<Unit>().map(drop));
        assert_eq!(parsed, Some(expected), "{label}");
    }
}

#[test]
fn the_deepest_and_widest_texts_within_the_bound_are_read() {
    let depth = (MAXIMUM_LENGTH - 1) / 2;
    let nested = format!("{}m{}", "(".repeat(depth), ")".repeat(depth));
    let product = format!("m{}", ".m-1.m".repeat((MAXIMUM_LENGTH - 1) / 6));
    let huge = "10*127.".repeat(9);
    let (nested, product, converted) = on_small_stack(move || {
        let nested = nested.parse::<Unit>().unwrap();
        let product = product.parse::<Unit>().unwrap();
        let huge: Unit = huge.trim_end_matches('.').parse().unwrap();
        (nested, product, huge.convert(1.0, &"1".parse().unwrap()))
    })
    .unwrap();
    assert_eq!(nested, "m".parse().unwrap());
    assert_eq!(product, "m".parse().unwrap());
    assert_eq!(converted, Err(ConversionError::Range));
}

#[test]
fn every_kind_of_conversion_runs_on_the_small_stack() {
    let convert = |value: f64, from: &str, to: &str| {
        from.parse::<Unit>().unwrap().convert(value, &to.parse().unwrap())
    };
    for (value, from, to) in [
        (250.0, "uL", "m3"),
        (100.0, "Cel", "[degF]"),
        (1e-7, "mol/L", "[pH]"),
        (2.0, "kg.m2/(s3.A)", "V"),
        (1.0, "[pi]18.10*-80", "[pi]-18.10*80"),
    ] {
        let expected = convert(value, from, to);
        assert_eq!(on_small_stack(move || convert(value, from, to)), Some(expected), "{from}");
    }
}
