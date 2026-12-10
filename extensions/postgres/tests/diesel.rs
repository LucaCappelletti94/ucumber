//! The UCUM functions of the extension, called through Diesel on the server
//! at `DATABASE_URL`.

use std::{env, error::Error};

use diesel::{connection::SimpleConnection, prelude::*};
use ucumber::sql::{
    ucum_coherent_unit, ucum_convert, ucum_is_commensurable, ucum_is_ratio_scale,
    ucum_is_same_unit, ucum_is_strict, ucum_is_valid,
};

#[test]
fn diesel_calls_the_extension() -> Result<(), Box<dyn Error>> {
    let connection = &mut PgConnection::establish(&env::var("DATABASE_URL")?)?;
    connection.batch_execute("CREATE EXTENSION IF NOT EXISTS pg_ucumber")?;
    let answer = diesel::select((
        ucum_is_valid(Some("kg/(m.s2)")),
        ucum_is_strict(Some("m+2")),
        ucum_is_commensurable(Some("Cel"), Some("K")),
        ucum_convert(Some(100.0), Some("Cel"), Some("[degF]")),
        ucum_convert(None::<f64>, Some("m"), Some("km")),
    ))
    .get_result::<(Option<bool>, Option<bool>, Option<bool>, Option<f64>, Option<f64>)>(
        connection,
    )?;
    assert_eq!(answer, (Some(true), Some(false), Some(true), Some(212.0), None));
    let answer = diesel::select((
        ucum_is_same_unit(Some("km"), Some("1000.m")),
        ucum_is_ratio_scale(Some("Cel")),
        ucum_coherent_unit(Some("mmol/L")),
    ))
    .get_result::<(Option<bool>, Option<bool>, Option<String>)>(connection)?;
    assert_eq!(answer, (Some(true), Some(false), Some("m-3".to_owned())));
    let refused = diesel::select(ucum_convert(Some(1.0), Some("m"), Some("g")))
        .get_result::<Option<f64>>(connection)
        .map_err(|error| error.to_string());
    assert_eq!(refused, Err("the units measure different kinds of quantity".to_owned()));
    Ok(())
}
