//! The UCUM functions through SQLite's SQL interface.

use std::error::Error;

use diesel::{
    connection::SimpleConnection,
    dsl::sql,
    prelude::*,
    sql_types::{Double, Nullable, Text},
};
use ucumber::{
    sql::{
        ucum_coherent_unit, ucum_convert, ucum_is_commensurable, ucum_is_ratio_scale,
        ucum_is_same_unit, ucum_is_strict, ucum_is_valid,
    },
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
    for (left, right, same) in [("km", "1000.m", true), ("mg", "g", false), ("Cel", "K", false)] {
        let answer = diesel::select(ucum_is_same_unit(Some(left), Some(right)))
            .get_result::<Option<bool>>(connection)?;
        assert_eq!(answer, Some(same), "{left} {right}");
    }
    for (text, ratio, coherent) in [
        ("N", true, "kg.m.s-2"),
        ("mmol/L", true, "m-3"),
        ("Cel", false, "K"),
        ("[pH]", false, "[pH]"),
    ] {
        let answer =
            diesel::select((ucum_is_ratio_scale(Some(text)), ucum_coherent_unit(Some(text))))
                .get_result::<(Option<bool>, Option<String>)>(connection)?;
        assert_eq!(answer, (Some(ratio), Some(coherent.to_owned())), "{text}");
    }
    let stored =
        diesel::select(ucum_convert(Some(37.0), Some("Cel"), ucum_coherent_unit(Some("Cel"))))
            .get_result::<Option<f64>>(connection)?;
    assert_eq!(stored, Some(310.15));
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
    let answer = diesel::select((
        ucum_is_same_unit(none, Some("m")),
        ucum_is_same_unit(Some("m"), none),
        ucum_is_same_unit(none, Some("furlong")),
        ucum_is_ratio_scale(none),
        ucum_coherent_unit(none),
    ))
    .get_result::<(Option<bool>, Option<bool>, Option<bool>, Option<bool>, Option<String>)>(
        connection,
    )?;
    assert_eq!(answer, (None, None, None, None, None));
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
    for unit in ["furlong", "m..s", "Cel2"] {
        let expected = convert(1.0, unit, "m", connection).map(|_| ());
        let same = diesel::select(ucum_is_same_unit(Some(unit), Some("m")))
            .get_result::<Option<bool>>(connection)
            .map_err(|error| error.to_string());
        assert_eq!(same.map(|_| ()), expected, "{unit}");
        let same = diesel::select(ucum_is_same_unit(Some("m"), Some(unit)))
            .get_result::<Option<bool>>(connection)
            .map_err(|error| error.to_string());
        assert_eq!(same.map(|_| ()), expected, "{unit}");
        let ratio = diesel::select(ucum_is_ratio_scale(Some(unit)))
            .get_result::<Option<bool>>(connection)
            .map_err(|error| error.to_string());
        assert_eq!(ratio.map(|_| ()), expected, "{unit}");
        let coherent = diesel::select(ucum_coherent_unit(Some(unit)))
            .get_result::<Option<String>>(connection)
            .map_err(|error| error.to_string());
        assert_eq!(coherent.map(|_| ()), expected, "{unit}");
    }
    assert_eq!(
        convert(1.0, "mg", "mL", connection),
        Err("the units measure different kinds of quantity".into())
    );
    assert_eq!(
        convert(0.0, "mol/L", "[pH]", connection),
        Err("the value lies outside the domain of a special unit's function".into())
    );
    assert_eq!(
        convert(1e308, "km", "m", connection),
        Err("the value lies beyond the range of f64".into())
    );
    let too_long = "m".repeat(257);
    for (from, message) in [
        ("m..s", "the unit breaks the grammar at byte 2"),
        (too_long.as_str(), "the unit is 257 bytes long, more than the 256 read"),
        ("m128", "an exponent lies outside -127 to 127"),
        ("[pi]20", "the factor of the unit needs more than 4096 bits"),
        ("Cel2", "a special unit takes no exponent and stands in no product or quotient"),
    ] {
        assert_eq!(convert(1.0, from, "m", connection), Err(message.into()), "{from}");
    }
    let infinite =
        diesel::select(ucum_convert(sql::<Nullable<Double>>("9e999"), Some("m"), Some("km")))
            .get_result::<Option<f64>>(connection)
            .map_err(|error| error.to_string());
    assert_eq!(infinite, Err("the value is not finite".into()));
    Ok(())
}

/// A step of a query plan.
#[derive(QueryableByName)]
struct Step {
    /// What the step does.
    #[diesel(sql_type = Text)]
    detail: String,
}

#[test]
fn an_index_on_a_conversion_answers_queries() -> Result<(), Box<dyn Error>> {
    let connection = &mut connection()?;
    connection.batch_execute(
        "CREATE TABLE amounts (amount REAL NOT NULL, unit TEXT NOT NULL);
         CREATE INDEX amounts_grams ON amounts (ucum_convert(amount, unit, 'g'));
         INSERT INTO amounts VALUES (250, 'mg'), (2, 'kg')",
    )?;
    let query = "SELECT amount FROM amounts WHERE ucum_convert(amount, unit, 'g') = 0.25";
    let plan = diesel::sql_query(format!("EXPLAIN QUERY PLAN {query}")).load::<Step>(connection)?;
    assert!(plan.iter().any(|step| step.detail.contains("USING INDEX amounts_grams")), "{query}");
    let amount =
        diesel::select(sql::<Double>(&format!("({query})"))).get_result::<f64>(connection)?;
    assert_eq!(amount, 250.0);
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
