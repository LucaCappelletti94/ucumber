//! Converting any value between any two units returns a finite value or the
//! error its inputs call for. A unit converts a value of its domain to itself
//! unchanged, and conversions between ratio scales keep the sign and the order
//! of values.

#![no_main]

use libfuzzer_sys::fuzz_target;
use ucumber::{ConversionError, Unit};

/// The 21 special units and ratio units that share their dimensions.
const UNITS: [&str; 34] = [
    "%[slope]",
    "B",
    "B[10.nV]",
    "B[SPL]",
    "B[V]",
    "B[W]",
    "B[kW]",
    "B[mV]",
    "B[uV]",
    "Cel",
    "Np",
    "[degF]",
    "[degRe]",
    "[hp'_C]",
    "[hp'_M]",
    "[hp'_Q]",
    "[hp'_X]",
    "[m/s2/Hz^(1/2)]",
    "[p'diop]",
    "[pH]",
    "bit_s",
    "mCel",
    "dB[W]",
    "K",
    "deg",
    "1",
    "mol/L",
    "W",
    "V",
    "Pa",
    "m2/s3",
    "[pi]18.10*-80",
    "[pi]-18.10*80",
    "10*-127.10*-127.10*-127",
];

/// A unit of the list, or the text when the index runs past it.
fn unit(index: u8, text: &str) -> Option<Unit> {
    UNITS.get(usize::from(index)).copied().unwrap_or(text).parse().ok()
}

fuzz_target!(|input: (u8, u8, f64, f64, &str, &str)| {
    let (from, to, value, other, from_text, to_text) = input;
    let (Some(from), Some(to)) = (unit(from, from_text), unit(to, to_text)) else { return };
    let converted = from.convert(value, &to);
    match converted {
        Ok(converted) => assert!(converted.is_finite()),
        Err(ConversionError::Incommensurable) => assert!(!from.is_commensurable(&to)),
        Err(ConversionError::NotFinite) => assert!(!value.is_finite()),
        Err(ConversionError::Domain) => {
            assert!(from.is_commensurable(&to) && value.is_finite());
            assert!(!from.is_ratio_scale() || !to.is_ratio_scale());
        }
        Err(ConversionError::Range) => assert!(from.is_commensurable(&to) && value.is_finite()),
    }
    if value.is_finite() {
        match from.convert(value, &from) {
            Ok(same) => assert_eq!(same, value),
            Err(ConversionError::Domain) => {
                assert!(matches!(
                    converted,
                    Err(ConversionError::Domain | ConversionError::Incommensurable)
                ))
            }
            Err(error) => panic!("{error:?}"),
        }
    }
    let Ok(converted) = converted else { return };
    if !from.is_ratio_scale() || !to.is_ratio_scale() {
        return;
    }
    assert_eq!(converted.is_sign_negative(), value.is_sign_negative());
    if let Ok(other_converted) = from.convert(other, &to) {
        if value <= other {
            assert!(converted <= other_converted);
        } else {
            assert!(converted >= other_converted);
        }
    }
});
