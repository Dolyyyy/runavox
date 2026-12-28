//! Équilibre des aigus après la gorge.
use crate::{
    effets::{Biquad, Cote},
    unites::{Decibels, DemiTons, Hertz},
};

/// Recoller des périodes perd un peu de l'air de la voix, qui n'est jamais le même deux fois.
const AIR: (Hertz, Decibels) = (Hertz(5000.0), Decibels(1.5));
/// Une voix naturellement aiguë a des harmoniques plus faibles qu'une voix grave remontée. Sans
/// cette correction, tout ce qui monte sonne criard. Mesuré entre voix d'hommes et de femmes.
const DOUCEUR: Hertz = Hertz(2200.0);
const DOUCEUR_PAR_DEMI_TON: f32 = 0.4;
const DOUCEUR_MAX: f32 = 5.0;
/// On peut monter d'autant sans rien corriger.
const TOLERANCE: f32 = 2.0;

pub(super) struct Eclat {
    air: Biquad,
    douceur: Biquad,
    /// Correction en cours, en décibels, qui rejoint doucement celle qu'il faut.
    correction: f32,
}

impl Eclat {
    pub fn new() -> Self {
        let mut air = Biquad::default();
        air.plateau(AIR.0, AIR.1, Cote::Aigus);
        let mut douceur = Biquad::default();
        douceur.plateau(DOUCEUR, Decibels(0.0), Cote::Aigus);
        Self {
            air,
            douceur,
            correction: 0.0,
        }
    }

    /// `montee` : de combien la voix est montée. À rappeler régulièrement.
    pub fn regler(&mut self, montee: DemiTons) {
        let visee = -(DOUCEUR_PAR_DEMI_TON * (montee.0 - TOLERANCE)).clamp(0.0, DOUCEUR_MAX);
        let ecart = visee - self.correction;
        if ecart.abs() > 0.01 {
            self.correction += 0.05 * ecart;
            self.douceur
                .plateau(DOUCEUR, Decibels(self.correction), Cote::Aigus);
        }
    }

    pub fn tic(&mut self, x: f32) -> f32 {
        self.douceur.tic(self.air.tic(x))
    }
}
