//! The four UCUM functions through SQLite's SQL interface.

use std::error::Error;

use diesel::{
    connection::SimpleConnection,
    dsl::sql,
    prelude::*,
    sql_types::{Double, Nullable, Text},
};
use ucumber::{
    sql::{ucum_convert, ucum_is_commensurable, ucum_is_strict, ucum_is_valid},
    sqlite::register,
};

diesel::table! {
    /// Doses with a unit that measures mass.
    doses (rowid) {
        /// The row.
        rowid -> BigInt,
        /// The dose in grams.
        grams -> Nullable<Double>,
    }
}

/// An in-memory connection with the functions registered.
fn connection() -> Result<SqliteConnection, Box<dyn Error>> {
    let mut connection = SqliteConnection::establish(":memory:")?;
    register(&mut connection)?;
    Ok(connection)
}

#[test]
fn the_functions_answer() -> Result<(), Box<dyn Error>> {
    let connection = &mut connection()?;
    for (text, valid, strict) in [
        ("uL", true, true),
        ("kg/(m.s2)", true, true),
        ("m+2", true, false),
        ("(m)", true, false),
        ("m+", false, false),
        ("furlong", false, false),
        ("", false, false),
    ] {
        let answer = diesel::select((ucum_is_valid(Some(text)), ucum_is_strict(Some(text))))
            .get_result::<(Option<bool>, Option<bool>)>(connection)?;
        assert_eq!(answer, (Some(valid), Some(strict)), "{text}");
    }
    for (left, right, commensurable) in
        [("Cel", "K", true), ("mg", "mL", false), ("[pH]", "mol/L", true)]
    {
        let answer = diesel::select(ucum_is_commensurable(Some(left), Some(right)))
            .get_result::<Option<bool>>(connection)?;
        assert_eq!(answer, Some(commensurable), "{left} {right}");
    }
    for (value, from, to, expected) in
        [(250.0, "uL", "m3", 2.5e-7), (100.0, "Cel", "[degF]", 212.0), (7.0, "[pH]", "mol/L", 1e-7)]
    {
        let converted = diesel::select(ucum_convert(Some(value), Some(from), Some(to)))
            .get_result::<Option<f64>>(connection)?;
        assert_eq!(converted, Some(expected), "{value} {from} {to}");
    }
    Ok(())
}

#[test]
fn null_gives_null() -> Result<(), Box<dyn Error>> {
    let connection = &mut connection()?;
    let none = None::<&str>;
    let answer = diesel::select((
        ucum_is_valid(none),
        ucum_is_strict(none),
        ucum_is_commensurable(none, Some("m")),
        ucum_is_commensurable(Some("m"), none),
        ucum_is_commensurable(none, Some("furlong")),
        ucum_convert(None::<f64>, Some("m"), Some("km")),
        ucum_convert(Some(1.0), none, Some("km")),
        ucum_convert(Some(1.0), Some("m"), none),
    ))
    .get_result::<(
        Option<bool>,
        Option<bool>,
        Option<bool>,
        Option<bool>,
        Option<bool>,
        Option<f64>,
        Option<f64>,
        Option<f64>,
    )>(connection)?;
    assert_eq!(answer, (None, None, None, None, None, None, None, None));
    Ok(())
}

#[test]
fn failures_raise_their_cause() -> Result<(), Box<dyn Error>> {
    let connection = &mut connection()?;
    let commensurable = |left: &str, right: &str, connection: &mut SqliteConnection| {
        diesel::select(ucum_is_commensurable(Some(left), Some(right)))
            .get_result::<Option<bool>>(connection)
            .map_err(|error| error.to_string())
    };
    let convert = |value: f64, from: &str, to: &str, connection: &mut SqliteConnection| {
        diesel::select(ucum_convert(Some(value), Some(from), Some(to)))
            .get_result::<Option<f64>>(connection)
            .map_err(|error| error.to_string())
    };
    let unknown = "bytes 0 to 7 name no unit";
    assert_eq!(commensurable("furlong", "m", connection), Err(unknown.into()));
    assert_eq!(commensurable("m", "furlong", connection), Err(unknown.into()));
    assert_eq!(convert(1.0, "furlong", "m", connection), Err(unknown.into()));
    assert_eq!(convert(1.0, "m", "furlong", connection), Err(unknown.into()));
    assert_eq!(
        convert(1.0, "mg", "mL", connection),
        Err("the units measure different kinds of quantity".into())
    );
    assert_eq!(
        convert(0.0, "mol/L", "[pH]", connection),
        Err("the value lies outside the domain of a special unit's function".into())
    );
    Ok(())
}

#[test]
fn arguments_of_another_storage_class_are_refused() -> Result<(), Box<dyn Error>> {
    let connection = &mut connection()?;
    for expression in ["1", "1.5", "x'6d'"] {
        let valid = diesel::select(ucum_is_valid(sql::<Nullable<Text>>(expression)))
            .get_result::<Option<bool>>(connection);
        assert!(valid.is_err(), "{expression}: {valid:?}");
        let converted =
            diesel::select(ucum_convert(Some(1.0), sql::<Nullable<Text>>(expression), Some("m")))
                .get_result::<Option<f64>>(connection);
        assert!(converted.is_err(), "{expression}: {converted:?}");
    }
    for expression in ["'2'", "'abc'", "x'00'"] {
        let converted = diesel::select(ucum_convert(
            sql::<Nullable<Double>>(expression),
            Some("km"),
            Some("m"),
        ))
        .get_result::<Option<f64>>(connection);
        assert!(converted.is_err(), "{expression}: {converted:?}");
    }
    for (expression, expected) in [("2", 2000.0), ("2.5", 2500.0)] {
        let converted = diesel::select(ucum_convert(
            sql::<Nullable<Double>>(expression),
            Some("km"),
            Some("m"),
        ))
        .get_result::<Option<f64>>(connection)?;
        assert_eq!(converted, Some(expected), "{expression}");
    }
    Ok(())
}

#[test]
fn an_untrusted_schema_calls_them() -> Result<(), Box<dyn Error>> {
    let connection = &mut connection()?;
    connection.set_trusted_schema(false)?;
    connection.batch_execute(
        "CREATE TABLE doses (
             amount REAL NOT NULL,
             unit TEXT NOT NULL CHECK (ucum_is_valid(unit) AND ucum_is_commensurable(unit, 'g')),
             grams REAL GENERATED ALWAYS AS (ucum_convert(amount, unit, 'g'))
         );
         INSERT INTO doses (amount, unit) VALUES (250, 'mg'), (2, 'kg')",
    )?;
    let grams =
        doses::table.order(doses::rowid).select(doses::grams).load::<Option<f64>>(connection)?;
    assert_eq!(grams, [Some(0.25), Some(2000.0)]);
    for unit in ["mL", "furlong"] {
        let refused = connection
            .batch_execute(&format!("INSERT INTO doses (amount, unit) VALUES (1, '{unit}')"));
        assert!(refused.is_err(), "{unit}: {refused:?}");
    }
    Ok(())
}
