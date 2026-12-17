#![doc = include_str!("../README.md")]
#![cfg_attr(not(test), no_std)]

extern crate alloc;

mod conversion;
mod exact;
mod grammar;
mod hash;
mod lookup;
mod natural;
mod ratio;
mod special;
#[cfg(feature = "diesel")]
pub mod sql;
#[cfg(feature = "diesel-sqlite")]
pub mod sqlite;
#[rustfmt::skip]
#[expect(clippy::unreadable_literal, reason = "generated from ucum/ucum-essence.xml")]
mod table;
mod unit;

pub use conversion::ConversionError;
pub use unit::{Dimension, MAXIMUM_LENGTH, Scale, Unit, UnitError, ValidationError};
