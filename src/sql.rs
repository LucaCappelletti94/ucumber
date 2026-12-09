//! The UCUM functions declared for Diesel on any backend. `sqlite::register`
//! brings them to a SQLite connection, and the extension `pg_ucumber` to a
//! PostgreSQL server.

use diesel::sql_types::{Bool, Double, Nullable, Text};

#[diesel::declare_sql_function]
extern "SQL" {
    /// Whether a text is a unit, and SQL `NULL` for `NULL`.
    fn ucum_is_valid(text: Nullable<Text>) -> Nullable<Bool>;

    /// Whether a text is a unit in its [strict
    /// spelling](crate::Unit::is_strict), false for text that is no unit, and
    /// SQL `NULL` for `NULL`.
    fn ucum_is_strict(text: Nullable<Text>) -> Nullable<Bool>;

    /// Whether two units are [commensurable](crate::Unit::is_commensurable),
    /// and SQL `NULL` when either is `NULL`. A text that is no unit raises its
    /// [`UnitError`](crate::UnitError).
    fn ucum_is_commensurable(left: Nullable<Text>, right: Nullable<Text>) -> Nullable<Bool>;

    /// A value [converted](crate::Unit::convert) from one unit to another, and
    /// SQL `NULL` when any argument is `NULL`. A text that is no unit raises
    /// its [`UnitError`](crate::UnitError), a value that does not convert its
    /// [`ConversionError`](crate::ConversionError).
    fn ucum_convert(
        value: Nullable<Double>,
        from: Nullable<Text>,
        to: Nullable<Text>,
    ) -> Nullable<Double>;
}
