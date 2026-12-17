//! Reading any text returns, and the strict check refuses exactly the texts
//! the parser refuses, with the same error.

#![no_main]

use libfuzzer_sys::fuzz_target;
use ucumber::{Unit, ValidationError};

fuzz_target!(|text: &str| {
    let parsed = text.parse::<Unit>();
    let refused = match Unit::validate_strict(text) {
        Err(ValidationError::Unit(error)) => Some(error),
        Ok(()) | Err(ValidationError::NotStrict | ValidationError::Incommensurable) => None,
    };
    assert_eq!(parsed.err(), refused);
});
