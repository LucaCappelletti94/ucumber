//! Converting any value between any two units returns a finite value or the
//! error its inputs call for.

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

fuzz_target!(|input: (u8, u8, f64, &str, &str)| {
    let (from, to, value, from_text, to_text) = input;
    let (Some(from), Some(to)) = (unit(from, from_text), unit(to, to_text)) else { return };
    match from.convert(value, &to) {
        Ok(converted) => assert!(converted.is_finite()),
        Err(ConversionError::Incommensurable) => assert!(!from.is_commensurable(&to)),
        Err(ConversionError::NotFinite) => assert!(!value.is_finite()),
        Err(ConversionError::Domain | ConversionError::Range) => {
            assert!(from.is_commensurable(&to) && value.is_finite());
        }
    }
});
