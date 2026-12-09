//! Units of the Unified Code for Units of Measure, parsed by the grammar in
//! `grammar/ucum.lalrpop`.
#![cfg_attr(not(test), no_std)]

extern crate alloc;

mod conversion;
mod exact;
mod grammar;
mod lookup;
mod natural;
mod ratio;
mod special;
#[rustfmt::skip]
#[expect(clippy::unreadable_literal, reason = "generated from ucum/ucum-essence.xml")]
mod table;
mod unit;

pub use conversion::ConversionError;
pub use unit::{MAXIMUM_LENGTH, Unit, UnitError};
