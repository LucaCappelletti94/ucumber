//! Texts built to exhaust a parser, each refused or read within the bounds, on
//! a stack of 2 MiB, the default `max_stack_depth` of a PostgreSQL backend.
//! WASI has no threads, so there the work runs on the main stack of 1 MiB
//! that `wasmtime` gives.

use ucumber::{ConversionError, MAXIMUM_LENGTH, Unit, UnitError};

/// Runs `work` on a stack of 2 MiB.
#[cfg(not(target_os = "wasi"))]
fn on_small_stack<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    std::thread::Builder::new().stack_size(2 << 20).spawn(work).ok()?.join().ok()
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
