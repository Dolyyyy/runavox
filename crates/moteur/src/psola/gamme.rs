//! Notes d'une gamme, pour la voix chantée.
use crate::{
    genres::{Gamme, Ton},
    unites::Hertz,
};

/// Le la du diapason et son numéro.
const LA: (f32, f32) = (440.0, 69.0);

impl Gamme {
    /// Demi-tons de la gamme, comptés depuis sa première note.
    const fn degres(self) -> &'static [i32] {
        match self {
            Self::Chromatique => &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
            Self::Majeure => &[0, 2, 4, 5, 7, 9, 11],
            Self::Mineure => &[0, 2, 3, 5, 7, 8, 10],
            Self::Pentatonique => &[0, 3, 5, 7, 10],
        }
    }
}

/// Note de la gamme la plus proche.
pub(super) fn accrocher(frequence: Hertz, gamme: Gamme, ton: Ton) -> Hertz {
    let numero = LA.1 + 12.0 * (frequence.0 / LA.0).log2();
    let octave = (numero / 12.0).floor() as i32 - 1;
    let mut mieux = numero;
    let mut ecart = f32::MAX;
    for octave in octave..=octave + 2 {
        for degre in gamme.degres() {
            let note = (octave * 12 + degre + ton as i32) as f32;
            if (note - numero).abs() < ecart {
                ecart = (note - numero).abs();
                mieux = note;
            }
        }
    }
    Hertz(LA.0 * 2f32.powf((mieux - LA.1) / 12.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_note_la_plus_proche_est_dans_la_gamme() {
        let accroche = |f, gamme, ton| accrocher(Hertz(f), gamme, ton).0;
        assert!((accroche(445.0, Gamme::Chromatique, Ton::Do) - 440.0).abs() < 0.01);
        // Do# n'existe pas en do majeur : 275 Hz va au do (261,6) ou au ré (293,7).
        assert!((accroche(275.0, Gamme::Majeure, Ton::Do) - 261.63).abs() < 0.1);
        assert!((accroche(275.0, Gamme::Majeure, Ton::DoDiese) - 277.18).abs() < 0.1);
    }
}
