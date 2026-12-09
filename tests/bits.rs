//! One checksum over the bits of conversions through every function of the
//! special units and through exact factors. The checksum is the same on every
//! target, `wasm32-wasip1` included, since no result depends on a platform's
//! maths library.

use ucumber::Unit;

const PAIRS: [(&str, &str); 22] = [
    ("Cel", "[degF]"),
    ("[degRe]", "K"),
    ("%[slope]", "deg"),
    ("deg", "%[slope]"),
    ("[hp'_X]", "1"),
    ("1", "[hp'_C]"),
    ("[hp'_M]", "1"),
    ("1", "[hp'_Q]"),
    ("[pH]", "mol/L"),
    ("mol/L", "[pH]"),
    ("Np", "B"),
    ("B", "Np"),
    ("dB[W]", "mW"),
    ("W", "B[kW]"),
    ("B[SPL]", "Pa"),
    ("uV", "B[uV]"),
    ("[m/s2/Hz^(1/2)]", "m2/s3"),
    ("m2/s3", "[m/s2/Hz^(1/2)]"),
    ("bit_s", "1"),
    ("1", "bit_s"),
    ("[in_i]", "m"),
    ("[pi]18.10*-80", "[pi]-18.10*80"),
];

/// FNV-1a over 64-bit words.
fn fold(hash: u64, word: u64) -> u64 {
    word.to_le_bytes()
        .iter()
        .fold(hash, |hash, byte| (hash ^ u64::from(*byte)).wrapping_mul(0x100_0000_01b3))
}

#[test]
fn conversions_give_the_same_bits_on_every_target() {
    let mut hash = 0xcbf2_9ce4_8422_2325;
    for (from, to) in PAIRS {
        let (from, to): (Unit, Unit) = (from.parse().unwrap(), to.parse().unwrap());
        for step in -200..200 {
            let value = f64::from(step) * 0.173;
            let word = from
                .convert(value, &to)
                .map_or_else(|error| 0x7ff8_dead_0000_0000 | u64::from(error as u8), f64::to_bits);
            hash = fold(hash, word);
        }
    }
    assert_eq!(hash, 0xa6b9_022f_29c8_efae);
}
