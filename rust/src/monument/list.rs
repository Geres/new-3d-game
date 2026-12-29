//! Усі види пам'ятників і будівель за расами.
use super::kit::*;
use super::*;

const ALL: [&[&str]; 10] = [el::KINDS, dk::KINDS, gn::KINDS, or::KINDS, gb::KINDS, un::KINDS, an::KINDS, dm::KINDS, misc::KINDS, hu::KINDS];
const N: usize = {
    let (mut n, mut i) = (0, 0);
    while i < ALL.len() {
        n += ALL[i].len();
        i += 1;
    }
    n
};
const FLAT: [&str; N] = {
    let mut o = [""; N];
    let (mut n, mut i) = (0, 0);
    while i < ALL.len() {
        let mut j = 0;
        while j < ALL[i].len() {
            o[n] = ALL[i][j];
            n += 1;
            j += 1;
        }
        i += 1;
    }
    o
};
pub const KINDS: &[&str] = &FLAT;

/// Будує вид. Дрібне й будинки мають кілька різновидів за зерном, головні пам'ятники завжди однакові.
pub fn make(kind: &str, seed: u64) -> Option<Kit> {
    let one = kind.ends_with("_big") || kind.rsplit('_').next().is_some_and(|q| q.starts_with('m') && q.len() == 2);
    let h = kind.bytes().fold(7u64, |a, b| a.wrapping_mul(131) + b as u64);
    let mut k = Kit::new(h ^ (if one { 0 } else { seed % 4 } << 40));
    let (race, what) = kind.split_once('_')?;
    let f = match race {
        "el" => el::make,
        "dk" => dk::make,
        "gn" => gn::make,
        "or" => or::make,
        "gb" => gb::make,
        "un" => un::make,
        "an" => an::make,
        "dm" => dm::make,
        "hu" => hu::make,
        _ => misc::make,
    };
    f(&mut k, if matches!(race, "salt" | "drown" | "ash") { kind } else { what }).then_some(k)
}
