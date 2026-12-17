//! The UCUM functions declared for Diesel on any backend. `sqlite::register`
//! brings them to a SQLite connection, and the extension `pg_ucumber` to a
//! PostgreSQL server.

use diesel::sql_types::{Bool, Double, Nullable, Text};

#[diesel::declare_sql_function]
extern "SQL" {
    /// Whether a text is a unit, and SQL `NULL` for `NULL`.
    fn ucum_is_valid(text: Nullable<Text>) -> Nullable<Bool>;

    /// Whether a text is a unit in its [strict
    /// spelling](crate::Unit::validate_strict), false for text that is no unit,
    /// and SQL `NULL` for `NULL`.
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

    /// Whether two units are [equal](crate::Unit), so `km` beside `1000.m` is
    /// true and `mg` beside `g` false, and SQL `NULL` when either is `NULL`. A
    /// text that is no unit raises its [`UnitError`](crate::UnitError).
    fn ucum_is_same_unit(left: Nullable<Text>, right: Nullable<Text>) -> Nullable<Bool>;

    /// Whether a unit is on a [ratio scale](crate::Unit::is_ratio_scale), and
    /// SQL `NULL` for `NULL`. A text that is no unit raises its
    /// [`UnitError`](crate::UnitError).
    fn ucum_is_ratio_scale(text: Nullable<Text>) -> Nullable<Bool>;

    /// The [coherent unit](crate::Unit::coherent) of a unit, written with
    /// `kg` for the gram, so `mmol/L` gives `m-3` and `Cel` gives `K`, and SQL
    /// `NULL` for `NULL`. A text that is no unit raises its
    /// [`UnitError`](crate::UnitError).
    fn ucum_coherent_unit(text: Nullable<Text>) -> Nullable<Text>;
}
