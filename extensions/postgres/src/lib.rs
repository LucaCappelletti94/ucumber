//! The UCUM functions of PostgreSQL.

use std::error::Error;

use pgrx::prelude::*;
use ucumber::Unit;

pgrx::pg_module_magic!(name, version);

/// Whether a text is a unit.
#[pg_extern(immutable, strict, parallel_safe)]
fn ucum_is_valid(text: &str) -> bool {
    text.parse::<Unit>().is_ok()
}

/// Whether a text is a unit in its strict spelling, and false for text that
/// is no unit.
#[pg_extern(immutable, strict, parallel_safe)]
fn ucum_is_strict(text: &str) -> bool {
    Unit::is_strict(text).unwrap_or(false)
}

/// Whether two units are commensurable.
///
/// # Errors
///
/// The error of a text that is no unit.
#[pg_extern(immutable, strict, parallel_safe)]
fn ucum_is_commensurable(left: &str, right: &str) -> Result<bool, Box<dyn Error>> {
    Ok(left.parse::<Unit>()?.is_commensurable(&right.parse()?))
}

/// A value converted from one unit to another.
///
/// # Errors
///
/// The error of a text that is no unit or of a value that does not convert.
#[pg_extern(immutable, strict, parallel_safe)]
fn ucum_convert(value: f64, from: &str, to: &str) -> Result<f64, Box<dyn Error>> {
    Ok(from.parse::<Unit>()?.convert(value, &to.parse()?)?)
}

#[cfg(any(test, feature = "pg_test"))]
#[pg_schema]
mod tests {
    use pgrx::prelude::*;

    /// The one value a query returns.
    fn one<T: IntoDatum + FromDatum>(query: &str) -> Result<Option<T>, spi::Error> {
        Spi::get_one(query)
    }

    #[pg_test]
    fn the_functions_answer() -> Result<(), spi::Error> {
        for (text, valid, strict) in [
            ("uL", true, true),
            ("kg/(m.s2)", true, true),
            ("m+2", true, false),
            ("(m)", true, false),
            ("m+", false, false),
            ("furlong", false, false),
            ("", false, false),
        ] {
            assert_eq!(one(&format!("SELECT ucum_is_valid('{text}')"))?, Some(valid), "{text}");
            assert_eq!(one(&format!("SELECT ucum_is_strict('{text}')"))?, Some(strict), "{text}");
        }
        for (left, right, commensurable) in
            [("Cel", "K", true), ("mg", "mL", false), ("[pH]", "mol/L", true)]
        {
            let query = format!("SELECT ucum_is_commensurable('{left}', '{right}')");
            assert_eq!(one(&query)?, Some(commensurable), "{left} {right}");
        }
        for (value, from, to, expected) in [
            (250.0, "uL", "m3", 2.5e-7),
            (100.0, "Cel", "[degF]", 212.0),
            (7.0, "[pH]", "mol/L", 1e-7),
        ] {
            let query = format!("SELECT ucum_convert({value}, '{from}', '{to}')");
            assert_eq!(one(&query)?, Some(expected), "{value} {from} {to}");
        }
        Ok(())
    }

    #[pg_test]
    fn null_gives_null() -> Result<(), spi::Error> {
        for query in [
            "SELECT ucum_is_valid(NULL)::text",
            "SELECT ucum_is_strict(NULL)::text",
            "SELECT ucum_is_commensurable(NULL, 'm')::text",
            "SELECT ucum_is_commensurable('m', NULL)::text",
            "SELECT ucum_is_commensurable(NULL, 'furlong')::text",
            "SELECT ucum_convert(NULL, 'm', 'km')::text",
            "SELECT ucum_convert(1, NULL, 'km')::text",
            "SELECT ucum_convert(1, 'm', NULL)::text",
        ] {
            assert_eq!(one::<String>(query)?, None, "{query}");
        }
        Ok(())
    }

    #[pg_test(error = "bytes 0 to 7 name no unit")]
    fn an_unknown_left_unit_raises() {
        Spi::run("SELECT ucum_is_commensurable('furlong', 'm')").unwrap_or_default();
    }

    #[pg_test(error = "bytes 0 to 7 name no unit")]
    fn an_unknown_target_unit_raises() {
        Spi::run("SELECT ucum_convert(1, 'm', 'furlong')").unwrap_or_default();
    }

    #[pg_test(error = "the units measure different kinds of quantity")]
    fn incommensurable_units_raise() {
        Spi::run("SELECT ucum_convert(1, 'mg', 'mL')").unwrap_or_default();
    }

    #[pg_test(error = "the value lies outside the domain of a special unit's function")]
    fn a_value_outside_a_function_raises() {
        Spi::run("SELECT ucum_convert(0, 'mol/L', '[pH]')").unwrap_or_default();
    }

    #[pg_test]
    fn constraints_and_generated_columns_call_them() -> Result<(), spi::Error> {
        Spi::run(
            "CREATE TABLE doses (
                 amount float8 NOT NULL,
                 unit text NOT NULL CHECK (ucum_is_valid(unit) AND ucum_is_commensurable(unit, 'g')),
                 grams float8 GENERATED ALWAYS AS (ucum_convert(amount, unit, 'g')) STORED
             );
             INSERT INTO doses (amount, unit) VALUES (250, 'mg'), (2, 'kg')",
        )?;
        let grams = one::<Vec<f64>>("SELECT array_agg(grams ORDER BY amount DESC) FROM doses")?;
        assert_eq!(grams, Some(vec![0.25, 2000.0]));
        Ok(())
    }

    #[pg_test(
        error = "new row for relation \"masses\" violates check constraint \"masses_unit_check\""
    )]
    fn a_constraint_refuses_another_quantity() {
        Spi::run(
            "CREATE TABLE masses (unit text CHECK (ucum_is_commensurable(unit, 'g')));
             INSERT INTO masses VALUES ('mL')",
        )
        .unwrap_or_default();
    }
}

/// The hooks `cargo pgrx test` calls.
#[cfg(test)]
pub mod pg_test {
    /// Prepares nothing.
    pub fn setup(_options: Vec<&str>) {}

    /// No settings in `postgresql.conf`.
    #[must_use]
    pub fn postgresql_conf_options() -> Vec<&'static str> {
        vec![]
    }
}
