//! Reading any text returns, and the strict check refuses exactly the texts
//! the parser refuses, with the same error.

#![no_main]

use libfuzzer_sys::fuzz_target;
use ucumber::Unit;

fuzz_target!(|text: &str| {
    let parsed = text.parse::<Unit>();
    let strict = Unit::is_strict(text);
    assert_eq!(parsed.err(), strict.err());
});
