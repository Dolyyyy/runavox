//! Filtre du second ordre, d'après les formules de Robert Bristow-Johnson.
use crate::unites::{Decibels, FREQUENCE, Hertz};
use std::f32::consts::{SQRT_2, TAU};

/// Au-delà, les formules s'approchent trop de la moitié de la fréquence d'échantillonnage.
const COUPURE_MAX: f32 = 21_000.0;

/// Une cellule de filtre. Éteinte tant qu'on n'a pas choisi sa forme.
#[derive(Clone, Copy, Debug, Default)]
pub struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
}

/// Coefficients avant normalisation.
struct Coefficients {
    b: [f32; 3],
    a: [f32; 3],
}

/// Côté du spectre que relève ou abaisse un plateau.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cote {
    Graves,
    Aigus,
}

impl Biquad {
    /// Coupe en dessous de `coupure`, 12 dB par octave.
    pub fn passe_haut(&mut self, coupure: impl Into<Hertz>) {
        let (sinus, cosinus) = angle(coupure.into());
        let alpha = sinus / SQRT_2;
        self.regler(&Coefficients {
            b: [
                (1.0 + cosinus) / 2.0,
                -(1.0 + cosinus),
                (1.0 + cosinus) / 2.0,
            ],
            a: [1.0 + alpha, -2.0 * cosinus, 1.0 - alpha],
        });
    }

    /// Coupe au-dessus de `coupure`, 12 dB par octave.
    pub fn passe_bas(&mut self, coupure: impl Into<Hertz>) {
        let (sinus, cosinus) = angle(coupure.into());
        let alpha = sinus / SQRT_2;
        self.regler(&Coefficients {
            b: [(1.0 - cosinus) / 2.0, 1.0 - cosinus, (1.0 - cosinus) / 2.0],
            a: [1.0 + alpha, -2.0 * cosinus, 1.0 - alpha],
        });
    }

    /// Ne garde qu'une bande autour de `centre` ; plus `finesse` est grande, plus elle est étroite.
    pub fn passe_bande(&mut self, centre: impl Into<Hertz>, finesse: f32) {
        let (sinus, cosinus) = angle(centre.into());
        let alpha = sinus / (2.0 * finesse);
        self.regler(&Coefficients {
            b: [alpha, 0.0, -alpha],
            a: [1.0 + alpha, -2.0 * cosinus, 1.0 - alpha],
        });
    }

    /// Bosse ou creux autour de `centre`.
    pub(super) fn cloche(&mut self, centre: Hertz, finesse: f32, gain: Decibels) {
        let amplitude = 10f32.powf(gain.0 / 40.0);
        let (sinus, cosinus) = angle(centre);
        let alpha = sinus / (2.0 * finesse);
        self.regler(&Coefficients {
            b: [
                1.0 + alpha * amplitude,
                -2.0 * cosinus,
                1.0 - alpha * amplitude,
            ],
            a: [
                1.0 + alpha / amplitude,
                -2.0 * cosinus,
                1.0 - alpha / amplitude,
            ],
        });
    }

    /// Relève ou abaisse tout un côté du spectre.
    pub(crate) fn plateau(&mut self, coupure: Hertz, gain: Decibels, cote: Cote) {
        let a = 10f32.powf(gain.0 / 40.0);
        let (sinus, c) = angle(coupure);
        let signe = match cote {
            Cote::Graves => 1.0,
            Cote::Aigus => -1.0,
        };
        let c = c * signe;
        let pente = 2.0 * a.sqrt() * sinus / SQRT_2;
        self.regler(&Coefficients {
            b: [
                a * ((a + 1.0) - (a - 1.0) * c + pente),
                signe * 2.0 * a * ((a - 1.0) - (a + 1.0) * c),
                a * ((a + 1.0) - (a - 1.0) * c - pente),
            ],
            a: [
                (a + 1.0) + (a - 1.0) * c + pente,
                signe * -2.0 * ((a - 1.0) + (a + 1.0) * c),
                (a + 1.0) + (a - 1.0) * c - pente,
            ],
        });
    }

    #[inline]
    pub fn tic(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }

    /// Change la forme sans toucher à la mémoire : le son ne s'interrompt pas.
    fn regler(&mut self, c: &Coefficients) {
        let [a0, a1, a2] = c.a;
        self.b0 = c.b[0] / a0;
        self.b1 = c.b[1] / a0;
        self.b2 = c.b[2] / a0;
        self.a1 = a1 / a0;
        self.a2 = a2 / a0;
    }
}

/// Sinus et cosinus de l'angle parcouru en un échantillon.
fn angle(frequence: Hertz) -> (f32, f32) {
    (TAU * frequence.0.min(COUPURE_MAX) / FREQUENCE).sin_cos()
}
