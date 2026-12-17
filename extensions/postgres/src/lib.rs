//! The UCUM functions of PostgreSQL.

use std::{fmt::Display, panic::panic_any};

use pgrx::{pg_sys::panic::ErrorReport, prelude::*};
use ucumber::{ConversionError, Unit, ValidationError};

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
    Unit::validate_strict(text).is_ok()
}

/// Whether two units are commensurable.
///
/// # Panics
///
/// With the error of a text that is no unit, which PostgreSQL raises with
/// SQLSTATE `22P02`.
#[pg_extern(immutable, strict, parallel_safe)]
fn ucum_is_commensurable(left: &str, right: &str) -> bool {
    match Unit::validate_commensurable(left, right) {
        Ok(()) => true,
        Err(ValidationError::Incommensurable | ValidationError::NotStrict) => false,
        Err(ValidationError::Unit(error)) => {
            raise(
                PgSqlErrorCode::ERRCODE_INVALID_TEXT_REPRESENTATION,
                error,
                "ucum_is_commensurable",
            )
        }
    }
}

/// A value converted from one unit to another.
///
/// # Panics
///
/// With the error of a text that is no unit, which PostgreSQL raises with
/// SQLSTATE `22P02`, and of a value that does not convert, with SQLSTATE
/// `22003` for a result beyond the range of `float8` and `22023` otherwise.
#[pg_extern(immutable, strict, parallel_safe)]
fn ucum_convert(value: f64, from: &str, to: &str) -> f64 {
    let function = "ucum_convert";
    unit(from, function).convert(value, &unit(to, function)).unwrap_or_else(|error| {
        let code = match error {
            ConversionError::Range => PgSqlErrorCode::ERRCODE_NUMERIC_VALUE_OUT_OF_RANGE,
            ConversionError::Incommensurable
            | ConversionError::NotFinite
            | ConversionError::Domain => PgSqlErrorCode::ERRCODE_INVALID_PARAMETER_VALUE,
        };
        raise(code, error, function)
    })
}

/// Whether two units are equal, so `km` beside `1000.m` is true and `mg`
/// beside `g` false.
///
/// # Panics
///
/// With the error of a text that is no unit, which PostgreSQL raises with
/// SQLSTATE `22P02`.
#[pg_extern(immutable, strict, parallel_safe)]
fn ucum_is_same_unit(left: &str, right: &str) -> bool {
    let function = "ucum_is_same_unit";
    unit(left, function) == unit(right, function)
}

/// Whether a unit is on a ratio scale, where zero means none of the quantity
/// and values add.
///
/// # Panics
///
/// With the error of a text that is no unit, which PostgreSQL raises with
/// SQLSTATE `22P02`.
#[pg_extern(immutable, strict, parallel_safe)]
fn ucum_is_ratio_scale(text: &str) -> bool {
    unit(text, "ucum_is_ratio_scale").is_ratio_scale()
}

/// The coherent unit of a unit, written with `kg` for the gram, so `mmol/L`
/// gives `m-3`, `Cel` gives `K` and `[pH]` gives itself.
///
/// # Panics
///
/// With the error of a text that is no unit, which PostgreSQL raises with
/// SQLSTATE `22P02`.
#[pg_extern(immutable, strict, parallel_safe)]
fn ucum_coherent_unit(text: &str) -> String {
    let coherent = unit(text, "ucum_coherent_unit").coherent();
    if coherent.is_ratio_scale() { coherent.dimension().to_string() } else { coherent.to_string() }
}

/// The unit a text names.
///
/// # Panics
///
/// With the error of a text that is no unit.
fn unit(text: &str, function: &'static str) -> Unit {
    text.parse().unwrap_or_else(|error| {
        raise(PgSqlErrorCode::ERRCODE_INVALID_TEXT_REPRESENTATION, error, function)
    })
}

/// Raises an error with its SQLSTATE in PostgreSQL.
///
/// # Panics
///
/// Always, with an [`ErrorReport`] that PostgreSQL raises.
#[track_caller]
fn raise(code: PgSqlErrorCode, error: impl Display, function: &'static str) -> ! {
    panic_any(ErrorReport::new(code, error.to_string(), function))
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
        for (left, right, same) in [("km", "1000.m", true), ("mg", "g", false), ("Cel", "K", false)]
        {
            let query = format!("SELECT ucum_is_same_unit('{left}', '{right}')");
            assert_eq!(one(&query)?, Some(same), "{left} {right}");
        }
        for (text, ratio, coherent) in [
            ("N", true, "kg.m.s-2"),
            ("mmol/L", true, "m-3"),
            ("Cel", false, "K"),
            ("[pH]", false, "[pH]"),
        ] {
            assert_eq!(
                one(&format!("SELECT ucum_is_ratio_scale('{text}')"))?,
                Some(ratio),
                "{text}"
            );
            let query = format!("SELECT ucum_coherent_unit('{text}')");
            assert_eq!(one::<String>(&query)?.as_deref(), Some(coherent), "{text}");
        }
        let stored = "SELECT ucum_convert(37, 'Cel', ucum_coherent_unit('Cel'))";
        assert_eq!(one(stored)?, Some(310.15), "{stored}");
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
            "SELECT ucum_is_same_unit(NULL, 'm')::text",
            "SELECT ucum_is_same_unit('m', NULL)::text",
            "SELECT ucum_is_ratio_scale(NULL)::text",
            "SELECT ucum_coherent_unit(NULL)",
        ] {
            assert_eq!(one::<String>(query)?, None, "{query}");
        }
        Ok(())
    }

    /// The SQLSTATE and the message a statement raises, if it raises.
    fn raised(statement: &str) -> Result<Option<String>, spi::Error> {
        Spi::run(
            "CREATE OR REPLACE FUNCTION raised(statement text) RETURNS text LANGUAGE plpgsql AS $$
             BEGIN
                 EXECUTE statement;
                 RETURN NULL;
             EXCEPTION WHEN OTHERS THEN
                 RETURN SQLSTATE || ' ' || SQLERRM;
             END $$",
        )?;
        one(&format!("SELECT raised($statement${statement}$statement$)"))
    }

    #[pg_test]
    fn failures_raise_their_cause_and_code() -> Result<(), spi::Error> {
        Spi::run("CREATE TABLE masses (unit text CHECK (ucum_is_commensurable(unit, 'g')))")?;
        let unknown = "22P02 bytes 0 to 7 name no unit";
        let too_long = format!("SELECT ucum_is_commensurable('{}', 'm')", "m".repeat(257));
        let special = "22P02 a special unit takes no exponent and stands in no product or quotient";
        let domain = "22023 the value lies outside the domain of a special unit's function";
        for (statement, expected) in [
            ("SELECT ucum_is_commensurable('furlong', 'm')", unknown),
            ("SELECT ucum_is_commensurable('m', 'furlong')", unknown),
            ("SELECT ucum_convert(1, 'furlong', 'm')", unknown),
            ("SELECT ucum_convert(1, 'm', 'furlong')", unknown),
            ("SELECT ucum_is_same_unit('furlong', 'm')", unknown),
            ("SELECT ucum_is_same_unit('m', 'furlong')", unknown),
            ("SELECT ucum_is_ratio_scale('furlong')", unknown),
            ("SELECT ucum_coherent_unit('furlong')", unknown),
            ("INSERT INTO masses VALUES ('furlong')", unknown),
            (
                "INSERT INTO masses VALUES ('mL')",
                "23514 new row for relation \"masses\" violates check constraint \"masses_unit_check\"",
            ),
            ("SELECT ucum_convert(1, 'm..s', 'm')", "22P02 the unit breaks the grammar at byte 2"),
            (too_long.as_str(), "22P02 the unit is 257 bytes long, more than the 256 read"),
            ("SELECT ucum_convert(1, 'm128', 'm')", "22P02 an exponent lies outside -127 to 127"),
            (
                "SELECT ucum_convert(1, '[pi]20', '1')",
                "22P02 the factor of the unit needs more than 4096 bits",
            ),
            ("SELECT ucum_convert(1, 'Cel2', 'K')", special),
            (
                "SELECT ucum_convert(1, 'mg', 'mL')",
                "22023 the units measure different kinds of quantity",
            ),
            ("SELECT ucum_convert('NaN', 'm', 'km')", "22023 the value is not finite"),
            ("SELECT ucum_convert('-Infinity', 'm', 'km')", "22023 the value is not finite"),
            ("SELECT ucum_convert(0, 'mol/L', '[pH]')", domain),
            (
                "SELECT ucum_convert(1e308, 'km', 'm')",
                "22003 the value lies beyond the range of f64",
            ),
        ] {
            assert_eq!(raised(statement)?.as_deref(), Some(expected), "{statement}");
        }
        Ok(())
    }

    #[pg_test]
    fn an_index_on_a_conversion_answers_queries() -> Result<(), spi::Error> {
        Spi::run(
            "CREATE TABLE doses (amount float8, unit text);
             CREATE INDEX doses_grams ON doses (ucum_convert(amount, unit, 'g'));
             INSERT INTO doses SELECT amount, 'mg' FROM generate_series(1, 1000) AS amount;
             ANALYZE doses;
             SET LOCAL enable_seqscan = off",
        )?;
        let query = "SELECT amount FROM doses WHERE ucum_convert(amount, unit, 'g') = 0.25";
        let plan = one::<pgrx::Json>(&format!("EXPLAIN (FORMAT JSON) {query}"))?;
        assert!(plan.is_some_and(|plan| plan.0.to_string().contains("doses_grams")), "{query}");
        assert_eq!(one::<f64>(query)?, Some(250.0));
        Ok(())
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
