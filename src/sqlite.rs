//! The UCUM functions of SQLite, registered on a Diesel connection.

#![forbid(unsafe_code)]

use diesel::{
    deserialize::{self, FromSql},
    result::QueryResult,
    serialize::{self, Output, ToSql},
    sql_types::{Bool, Double, Nullable, Text},
    sqlite::{Sqlite, SqliteConnection, SqliteFunctionBehavior, SqliteType, SqliteValue},
};

use crate::{ConversionError, Unit, UnitError};

#[diesel::declare_sql_function]
extern "SQL" {
    /// Whether a text is a unit, and SQL `NULL` for `NULL`.
    fn ucum_is_valid(text: Nullable<Text>) -> Nullable<Bool>;

    /// Whether a text is a unit in its [strict spelling](Unit::is_strict),
    /// false for text that is no unit, and SQL `NULL` for `NULL`.
    fn ucum_is_strict(text: Nullable<Text>) -> Nullable<Bool>;

    /// Whether two units are [commensurable](Unit::is_commensurable), and SQL
    /// `NULL` when either is `NULL`. A text that is no unit raises its
    /// [`UnitError`].
    fn ucum_is_commensurable(left: Nullable<Text>, right: Nullable<Text>) -> Nullable<Bool>;

    /// A value [converted](Unit::convert) from one unit to another, and SQL
    /// `NULL` when any argument is `NULL`. A text that is no unit raises its
    /// [`UnitError`], a value that does not convert its [`ConversionError`].
    fn ucum_convert(
        value: Nullable<Double>,
        from: Nullable<Text>,
        to: Nullable<Text>,
    ) -> Nullable<Double>;
}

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
        Ok(Self(Unit::is_strict(read_text(&mut value)?).unwrap_or(false)))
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
fn commensurable(left: Option<Argument>, right: Option<Argument>) -> Option<Answer<bool>> {
    let units = both(left?, right?);
    Some(Answer(units.map(|(left, right)| left.is_commensurable(&right))))
}

/// The body of `ucum_convert`.
fn convert(
    value: Option<f64>,
    from: Option<Argument>,
    to: Option<Argument>,
) -> Option<Answer<f64>> {
    let (value, units) = (value?, both(from?, to?));
    Some(Answer(units.and_then(|(from, to)| Ok(from.convert(value, &to)?))))
}

/// Registers `ucum_is_valid`, `ucum_is_strict`, `ucum_is_commensurable` and
/// `ucum_convert` on this connection as deterministic and innocuous, so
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
    ucum_convert_utils::register_impl_with_behavior(connection, behavior, convert)
}
