//! The UCUM functions of SQLite, registered on a Diesel connection.

#![forbid(unsafe_code)]

use alloc::string::{String, ToString};

use diesel::{
    deserialize::{self, FromSql},
    result::QueryResult,
    serialize::{self, Output, ToSql},
    sql_types::{Double, Text},
    sqlite::{Sqlite, SqliteConnection, SqliteFunctionBehavior, SqliteType, SqliteValue},
};

use crate::{
    ConversionError, Unit, UnitError, ValidationError,
    sql::{
        ucum_coherent_unit_utils, ucum_convert_utils, ucum_is_commensurable_utils,
        ucum_is_ratio_scale_utils, ucum_is_same_unit_utils, ucum_is_strict_utils,
        ucum_is_valid_utils,
    },
};

/// Reads a `TEXT` argument and refuses every other storage class.
fn read_text<'value>(
    value: &'value mut SqliteValue<'_, '_, '_>,
) -> deserialize::Result<&'value str> {
    if value.value_type() != Some(SqliteType::Text) {
        return Err("a unit is TEXT".into());
    }
    Ok(value.read_text())
}

/// Whether a `TEXT` argument is a unit.
#[derive(Debug, diesel::deserialize::FromSqlRow)]
struct Validity(bool);

impl FromSql<Text, Sqlite> for Validity {
    fn from_sql(mut value: SqliteValue<'_, '_, '_>) -> deserialize::Result<Self> {
        Ok(Self(read_text(&mut value)?.parse::<Unit>().is_ok()))
    }
}

/// Whether a `TEXT` argument is a unit in its strict spelling.
#[derive(Debug, diesel::deserialize::FromSqlRow)]
struct Strictness(bool);

impl FromSql<Text, Sqlite> for Strictness {
    fn from_sql(mut value: SqliteValue<'_, '_, '_>) -> deserialize::Result<Self> {
        Ok(Self(Unit::validate_strict(read_text(&mut value)?).is_ok()))
    }
}

/// A `TEXT` argument as written, for a function that reads it through a
/// validator.
#[derive(Debug, diesel::deserialize::FromSqlRow)]
struct Written(String);

impl FromSql<Text, Sqlite> for Written {
    fn from_sql(mut value: SqliteValue<'_, '_, '_>) -> deserialize::Result<Self> {
        Ok(Self(read_text(&mut value)?.into()))
    }
}

/// A `TEXT` argument read as a unit, whose error is raised once a function
/// writes its result.
#[derive(Debug, diesel::deserialize::FromSqlRow)]
struct Argument(Result<Unit, UnitError>);

impl FromSql<Text, Sqlite> for Argument {
    fn from_sql(mut value: SqliteValue<'_, '_, '_>) -> deserialize::Result<Self> {
        Ok(Self(read_text(&mut value)?.parse()))
    }
}

/// An `INTEGER` or `REAL` argument read as a value, refusing every other
/// storage class.
#[derive(Debug, diesel::deserialize::FromSqlRow)]
struct Value(f64);

impl FromSql<Double, Sqlite> for Value {
    fn from_sql(mut value: SqliteValue<'_, '_, '_>) -> deserialize::Result<Self> {
        match value.value_type() {
            Some(SqliteType::Long | SqliteType::Double) => Ok(Self(value.read_double())),
            _ => Err("a value is INTEGER or REAL".into()),
        }
    }
}

/// Why a function raises an error.
#[derive(Debug, Clone, Copy, thiserror::Error)]
enum Failure {
    /// A text is no unit.
    #[error(transparent)]
    Unit(#[from] UnitError),
    /// A value does not convert.
    #[error(transparent)]
    Conversion(#[from] ConversionError),
}

/// A result, or the failure raised when it is written.
#[derive(Debug)]
struct Answer<T>(Result<T, Failure>);

impl<T, SqlType> ToSql<SqlType, Sqlite> for Answer<T>
where
    T: ToSql<SqlType, Sqlite>,
    SqlType: diesel::sql_types::SqlType,
{
    fn to_sql<'borrow>(
        &'borrow self,
        output: &mut Output<'borrow, '_, Sqlite>,
    ) -> serialize::Result {
        self.0.as_ref().map_err(|failure| *failure)?.to_sql(output)
    }
}

/// The two units, or the error of the first text that is no unit.
fn both(left: Argument, right: Argument) -> Result<(Unit, Unit), Failure> {
    Ok((left.0?, right.0?))
}

/// The body of `ucum_is_commensurable`.
fn commensurable(left: Option<Written>, right: Option<Written>) -> Option<Answer<bool>> {
    let (left, right) = (left?, right?);
    Some(Answer(match Unit::validate_commensurable(&left.0, &right.0) {
        Ok(()) => Ok(true),
        Err(ValidationError::Incommensurable | ValidationError::NotStrict) => Ok(false),
        Err(ValidationError::Unit(error)) => Err(Failure::Unit(error)),
    }))
}

/// The body of `ucum_convert`.
fn convert(
    value: Option<Value>,
    from: Option<Argument>,
    to: Option<Argument>,
) -> Option<Answer<f64>> {
    let (Value(value), units) = (value?, both(from?, to?));
    Some(Answer(units.and_then(|(from, to)| Ok(from.convert(value, &to)?))))
}

/// The body of `ucum_is_same_unit`.
fn same(left: Option<Argument>, right: Option<Argument>) -> Option<Answer<bool>> {
    let units = both(left?, right?);
    Some(Answer(units.map(|(left, right)| left == right)))
}

/// The body of `ucum_is_ratio_scale`.
fn ratio_scale(text: Option<Argument>) -> Option<Answer<bool>> {
    Some(Answer(text?.0.map(|unit| unit.is_ratio_scale()).map_err(Failure::from)))
}

/// The body of `ucum_coherent_unit`, which writes `kg` for the gram.
fn coherent(text: Option<Argument>) -> Option<Answer<String>> {
    let written = text?.0.map(|unit| {
        let coherent = unit.coherent();
        if coherent.is_ratio_scale() {
            coherent.dimension().to_string()
        } else {
            coherent.to_string()
        }
    });
    Some(Answer(written.map_err(Failure::from)))
}

/// Registers `ucum_is_valid`, `ucum_is_strict`, `ucum_is_commensurable`,
/// `ucum_convert`, `ucum_is_same_unit`, `ucum_is_ratio_scale` and
/// `ucum_coherent_unit` on this connection as deterministic and innocuous, so
/// `CHECK` constraints, generated columns and indexes call them even when the
/// schema is not trusted.
///
/// # Errors
///
/// The database error if SQLite refuses a function.
pub fn register(connection: &mut SqliteConnection) -> QueryResult<()> {
    let behavior = SqliteFunctionBehavior::DETERMINISTIC.union(SqliteFunctionBehavior::INNOCUOUS);
    ucum_is_valid_utils::register_impl_with_behavior(
        connection,
        behavior,
        |text: Option<Validity>| text.map(|text| text.0),
    )?;
    ucum_is_strict_utils::register_impl_with_behavior(
        connection,
        behavior,
        |text: Option<Strictness>| text.map(|text| text.0),
    )?;
    ucum_is_commensurable_utils::register_impl_with_behavior(connection, behavior, commensurable)?;
    ucum_convert_utils::register_impl_with_behavior(connection, behavior, convert)?;
    ucum_is_same_unit_utils::register_impl_with_behavior(connection, behavior, same)?;
    ucum_is_ratio_scale_utils::register_impl_with_behavior(connection, behavior, ratio_scale)?;
    ucum_coherent_unit_utils::register_impl_with_behavior(connection, behavior, coherent)
}
