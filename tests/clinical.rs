//! The units, reductions and conversions that clinical records need, and the
//! malformed texts they must refuse.

use std::error::Error;

use ucumber::{ConversionError, Unit, UnitError};

fn unit(text: &str) -> Result<Unit, UnitError> {
    text.parse()
}

/// Asserts a relative error within `tolerance`.
fn assert_close(converted: f64, expected: f64, tolerance: f64, label: &str) {
    assert!(
        ((converted - expected) / expected).abs() <= tolerance,
        "{label}: {converted:e}, wanted {expected:e}"
    );
}

#[test]
fn clinical_units_are_read() -> Result<(), UnitError> {
    for text in [
        "uL",
        "Cel",
        "mg/kg/min",
        "{rpm}",
        "mmol/L",
        "g",
        "1",
        "%",
        "[pH]",
        "mL{total}",
        "{cells}/uL",
        "/min",
        "kg.m2/s3",
        "m3",
        "[degF]",
        "K",
        "ug/(kg.h)",
        "mL/min/{1.73_m2}",
        "10*3/uL",
        "mm[Hg]",
        "[iU]/L",
        "/{rpm}",
    ] {
        unit(text)?;
    }
    Ok(())
}

#[test]
fn malformed_units_are_refused() {
    for text in [
        "foo",
        "mg/",
        "Kg",
        "{rpm",
        "mg per kg",
        "",
        " mg",
        "mg ",
        "m g",
        "mg /kg",
        "mg\n",
        "mg\0",
        "µL",
        "mg/kg/",
        "rpm",
        "{rp}m}",
        "{a b}",
        "m{µ}",
        "2mg",
        "mg^2",
        "mg**2",
        "m²",
    ] {
        assert!(text.parse::<Unit>().is_err(), "{text:?}");
    }
}

#[test]
fn units_reduce_to_their_factor_in_the_base_units() -> Result<(), Box<dyn Error>> {
    for (text, factor, base) in [
        ("uL", 1e-9, "m3"),
        ("mg/kg/min", 1e-6 / 60.0, "s-1"),
        ("{rpm}", 1.0, "1"),
        ("N", 1000.0, "m.s-2.g"),
        ("V", 1000.0, "m2.s-2.g.C-1"),
        ("lm", 1.0, "rad2.cd"),
        ("K", 1.0, "K"),
        ("%", 0.01, "1"),
        ("mmol/L", 6.022_140_76e23, "m-3"),
    ] {
        let (unit, base) = (unit(text)?, unit(base)?);
        assert!(unit.is_ratio_scale(), "{text}");
        assert_close(unit.convert(1.0, &base)?, factor, f64::EPSILON, text);
    }
    let celsius = unit("Cel")?;
    assert!(!celsius.is_ratio_scale());
    assert!(celsius.is_commensurable(&unit("K")?));
    Ok(())
}

#[test]
fn commensurability_follows_the_dimension() -> Result<(), UnitError> {
    for (left, right, commensurable) in [
        ("uL", "m3", true),
        ("mg", "g", true),
        ("mg", "m", false),
        ("mg/kg/min", "Hz", true),
        ("Cel", "K", true),
        ("mmol/L", "/L", true),
        ("{rpm}", "1", true),
        ("[iU]", "g", false),
        ("g", "mL", false),
    ] {
        assert_eq!(unit(left)?.is_commensurable(&unit(right)?), commensurable, "{left} {right}");
    }
    Ok(())
}

#[test]
fn clinical_values_convert() -> Result<(), Box<dyn Error>> {
    for (value, from, to, expected) in [
        (250.0, "uL", "m3", 2.5e-7),
        (25.0, "Cel", "K", 298.15),
        (298.15, "K", "Cel", 25.0),
        (6.0, "h", "s", 21600.0),
        (4.1, "g", "kg", 0.0041),
        (98.6, "[degF]", "Cel", 37.0),
        (1.0, "mg/kg/min", "g/g/s", 1e-6 / 60.0),
        (120.0, "mm[Hg]", "kPa", 15.998_64),
        (7.0, "[pH]", "mol/L", 1e-7),
        (1.0, "{rpm}", "1", 1.0),
    ] {
        let converted = unit(from)?.convert(value, &unit(to)?)?;
        // The decimal inputs differ from the values they write, so 298.15 K is
        // 24.999999999999977 Cel.
        assert_close(converted, expected, 1e-12, &format!("{value} {from} to {to}"));
    }
    assert_eq!(unit("mg")?.convert(1.0, &unit("mL")?), Err(ConversionError::Incommensurable));
    Ok(())
}
