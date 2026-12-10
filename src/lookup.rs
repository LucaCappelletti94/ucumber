//! The shapes of the generated table and the lookup of a simple unit in it.

use crate::{
    hash::{bucket, hash, slot},
    table::{ATOMS, DISPLACEMENTS, PREFIXES, SLOT_ATOMS, SLOT_PREFIXES},
};

/// A positive rational number whose numerator and denominator are coprime,
/// written as little-endian 64-bit limbs without trailing zero limbs.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Factor {
    /// The numerator.
    pub(crate) numerator: &'static [u64],
    /// The denominator.
    pub(crate) denominator: &'static [u64],
}

/// The exponents of a unit in the seven base units and the arbitrary units.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Dimension {
    /// The exponents of `m`, `s`, `g`, `rad`, `K`, `C` and `cd`.
    pub(crate) base: [i8; 7],
    /// The arbitrary dimension of an arbitrary atom, whose exponent is one.
    pub(crate) arbitrary: Option<u8>,
}

/// One of the functions of the special units (§21), named as the table names
/// it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Function {
    /// `Cel`.
    Celsius,
    /// `degF`.
    Fahrenheit,
    /// `degRe`.
    Reaumur,
    /// `100tan`, also named `tanTimes100`.
    TangentTimes100,
    /// `hpX`.
    HomeopathicDecimal,
    /// `hpC`.
    HomeopathicCentesimal,
    /// `hpM`.
    HomeopathicMillesimal,
    /// `hpQ`.
    HomeopathicQuintamillesimal,
    /// `pH`.
    PotentialOfHydrogen,
    /// `ln`.
    NaturalLogarithm,
    /// `lg`.
    DecimalLogarithm,
    /// `lgTimes2`.
    DecimalLogarithmTimes2,
    /// `sqrt`.
    SquareRoot,
    /// `ld`.
    BinaryLogarithm,
}

/// How a unit relates to the base units.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Scale {
    /// One of the unit is its factor in the base units.
    Ratio,
    /// The function maps a value of the unit to a multiple of the argument.
    Special {
        /// The function.
        function: Function,
        /// The quantity, in the base units, that the function's result counts.
        argument: Factor,
    },
}

/// A prefix (§11).
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Prefix {
    /// The case-sensitive symbol.
    pub(crate) symbol: &'static str,
    /// The factor the prefix multiplies by.
    pub(crate) factor: Factor,
}

/// A base unit or a unit of the table.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Atom {
    /// The case-sensitive symbol.
    pub(crate) symbol: &'static str,
    /// Whether a prefix may precede the symbol.
    pub(crate) metric: bool,
    /// The factor in the base units, one for a special unit.
    pub(crate) factor: Factor,
    /// The exponents in the base units and the arbitrary units.
    pub(crate) dimension: Dimension,
    /// The scale.
    pub(crate) scale: Scale,
}

/// Finds the prefix and atom a simple unit is spelled with.
///
/// The table generator checks that at most one prefix and metric atom spell a
/// symbol and that no such spelling is itself an atom, and writes a perfect
/// hash table over every spelling. Each slot holds the index of its atom and
/// of its prefix, the largest index of the type for none, so the symbol of the
/// one slot a symbol hashes to decides.
pub(crate) fn simple(symbol: &str) -> Option<(Option<&'static Prefix>, &'static Atom)> {
    let hash = hash(symbol.as_bytes());
    let displacement = DISPLACEMENTS.get(bucket(hash, DISPLACEMENTS.len()))?;
    let slot = slot(hash, *displacement, SLOT_ATOMS.len());
    let atom = ATOMS.get(usize::from(*SLOT_ATOMS.get(slot)?))?;
    let prefix = PREFIXES.get(usize::from(*SLOT_PREFIXES.get(slot)?));
    let rest = match prefix {
        Some(prefix) => symbol.strip_prefix(prefix.symbol)?,
        None => symbol,
    };
    (rest == atom.symbol).then_some((prefix, atom))
}

#[cfg(test)]
mod tests {
    use super::{Dimension, Factor, Function, Scale, simple};

    #[test]
    fn an_atom_is_found_without_prefix() {
        let (prefix, atom) = simple("[in_i]").unwrap();
        assert!(prefix.is_none());
        assert_eq!(atom.factor, Factor { numerator: &[127], denominator: &[5000] });
        assert_eq!(atom.dimension, Dimension { base: [1, 0, 0, 0, 0, 0, 0], arbitrary: None });
        assert_eq!(atom.scale, Scale::Ratio);
    }

    #[test]
    fn a_prefixed_symbol_splits_into_prefix_and_metric_atom() {
        let (prefix, atom) = simple("km").unwrap();
        assert_eq!(prefix.unwrap().factor, Factor { numerator: &[1000], denominator: &[1] });
        assert_eq!(atom.symbol, "m");
        let (prefix, atom) = simple("Kibit").unwrap();
        assert_eq!(prefix.unwrap().factor, Factor { numerator: &[1024], denominator: &[1] });
        assert_eq!(atom.symbol, "bit");
    }

    #[test]
    fn an_atom_that_starts_like_a_prefix_is_not_split() {
        assert_eq!(simple("cd").unwrap().0, None);
        assert_eq!(simple("Pa").unwrap().0, None);
        assert_eq!(simple("dB").unwrap().1.symbol, "B");
        assert_eq!(simple("daL").unwrap().1.symbol, "L");
    }

    #[test]
    fn a_prefix_before_a_non_metric_atom_is_refused() {
        assert_eq!(simple("k[in_i]"), None);
        assert_eq!(simple("kh"), None);
        assert_eq!(simple("k"), None);
        assert_eq!(simple(""), None);
    }

    #[test]
    fn a_definition_through_pi_is_exact() {
        let (_, oersted) = simple("Oe").unwrap();
        let pi = &simple("[pi]").unwrap().1.factor;
        assert_eq!(oersted.dimension.base, [-1, -1, 0, 0, 0, 1, 0]);
        // 250/π with π = P/10^64 is 25·10^65/P, already reduced since P is odd
        // and not a multiple of 5.
        assert_eq!(
            oersted.factor.numerator,
            &[0, 11_788_124_071_024_281_338, 14_445_886_369_365_122_525, 398_272_977]
        );
        assert_eq!(oersted.factor.denominator, pi.numerator);
    }

    #[test]
    fn a_special_unit_carries_its_function_and_argument() {
        let (prefix, celsius) = simple("mCel").unwrap();
        assert_eq!(prefix.unwrap().symbol, "m");
        assert_eq!(celsius.factor, Factor { numerator: &[1], denominator: &[1] });
        assert_eq!(celsius.dimension.base, [0, 0, 0, 0, 1, 0, 0]);
        assert_eq!(
            celsius.scale,
            Scale::Special {
                function: Function::Celsius,
                argument: Factor { numerator: &[1], denominator: &[1] }
            }
        );
        let (_, fahrenheit) = simple("[degF]").unwrap();
        assert_eq!(
            fahrenheit.scale,
            Scale::Special {
                function: Function::Fahrenheit,
                argument: Factor { numerator: &[5], denominator: &[9] }
            }
        );
        let (_, slope) = simple("%[slope]").unwrap();
        let (_, diopter) = simple("[p'diop]").unwrap();
        let Scale::Special { function, .. } = slope.scale else { panic!("{slope:?}") };
        assert_eq!(function, Function::TangentTimes100);
        let Scale::Special { function, .. } = diopter.scale else { panic!("{diopter:?}") };
        assert_eq!(function, Function::TangentTimes100);
        let (_, sound) = simple("B[SPL]").unwrap();
        assert_eq!(
            sound.scale,
            Scale::Special {
                function: Function::DecimalLogarithmTimes2,
                argument: Factor { numerator: &[1], denominator: &[50] }
            }
        );
        assert_eq!(sound.dimension.base, [-1, -2, 1, 0, 0, 0, 0]);
    }

    #[test]
    fn arbitrary_atoms_have_their_own_dimension_unless_defined_by_another() {
        let international = simple("[IU]").unwrap().1;
        let international_lower = simple("[iU]").unwrap().1;
        let colony = simple("[CFU]").unwrap().1;
        assert!(international.dimension.arbitrary.is_some());
        assert_eq!(international.dimension, international_lower.dimension);
        assert_ne!(international.dimension.arbitrary, colony.dimension.arbitrary);
        assert_eq!(colony.dimension.base, [0; 7]);
        assert_eq!(simple("k[IU]").unwrap().1.symbol, "[IU]");
    }
}
