//! Équilibre des aigus après la gorge.
use crate::{
    effets::{Biquad, Cote},
    unites::{Decibels, DemiTons, Hertz},
};

/// Recoller des périodes perd un peu de l'air de la voix, qui n'est jamais le même deux fois.
const AIR: Hertz = Hertz(3800.0);
const AIR_PERDU: f32 = 1.0;
/// Une grosse voix siffle moins qu'une petite. Sans cette correction, les « s » d'un géant restaient
/// ceux de la personne qui parle, posés sur une voix assombrie : on n'entendait qu'eux.
const AIR_PAR_DEMI_TON: f32 = 0.9;
const AIR_MAX: f32 = 7.0;
/// Une voix naturellement aiguë a des harmoniques plus faibles qu'une voix grave remontée. Sans
/// cette correction, tout ce qui monte sonne criard. Mesuré entre voix d'hommes et de femmes.
const DOUCEUR: Hertz = Hertz(2200.0);
const DOUCEUR_PAR_DEMI_TON: f32 = 0.4;
const DOUCEUR_MAX: f32 = 5.0;
/// On peut monter ou descendre d'autant sans rien corriger.
const TOLERANCE: f32 = 2.0;
/// Une voix descendue garde toute la force de ses graves, qu'une vraie voix grave n'a pas : sans
/// cette correction, elle fait de la boue et couvre ses propres consonnes.
const COFFRE: Hertz = Hertz(170.0);
const COFFRE_PAR_DEMI_TON: f32 = 0.8;
const COFFRE_MAX: f32 = 6.0;

pub(super) struct Eclat {
    air: Biquad,
    douceur: Biquad,
    coffre: Biquad,
    /// Corrections en cours, en décibels, qui rejoignent doucement celles qu'il faut.
    correction_air: f32,
    correction: f32,
    correction_coffre: f32,
}

impl Eclat {
    pub fn new() -> Self {
        let mut air = Biquad::default();
        air.plateau(AIR, Decibels(AIR_PERDU), Cote::Aigus);
        let mut douceur = Biquad::default();
        douceur.plateau(DOUCEUR, Decibels(0.0), Cote::Aigus);
        let mut coffre = Biquad::default();
        coffre.plateau(COFFRE, Decibels(0.0), Cote::Graves);
        Self {
            air,
            douceur,
            coffre,
            correction_air: AIR_PERDU,
            correction: 0.0,
            correction_coffre: 0.0,
        }
    }

    /// `montee` : de combien la voix est montée, ou descendue. À rappeler régulièrement.
    pub fn regler(&mut self, montee: DemiTons) {
        let visee = AIR_PERDU + (AIR_PAR_DEMI_TON * (montee.0 + 1.0)).clamp(-AIR_MAX, 0.0);
        let ecart = visee - self.correction_air;
        if ecart.abs() > 0.01 {
            self.correction_air += 0.05 * ecart;
            self.air
                .plateau(AIR, Decibels(self.correction_air), Cote::Aigus);
        }
        let visee = -(DOUCEUR_PAR_DEMI_TON * (montee.0 - TOLERANCE)).clamp(0.0, DOUCEUR_MAX);
        let ecart = visee - self.correction;
        if ecart.abs() > 0.01 {
            self.correction += 0.05 * ecart;
            self.douceur
                .plateau(DOUCEUR, Decibels(self.correction), Cote::Aigus);
        }
        let visee = (COFFRE_PAR_DEMI_TON * (montee.0 + TOLERANCE)).clamp(-COFFRE_MAX, 0.0);
        let ecart = visee - self.correction_coffre;
        if ecart.abs() > 0.01 {
            self.correction_coffre += 0.05 * ecart;
            self.coffre
                .plateau(COFFRE, Decibels(self.correction_coffre), Cote::Graves);
        }
    }

    pub fn tic(&mut self, x: f32) -> f32 {
        self.coffre.tic(self.douceur.tic(self.air.tic(x)))
    }
}
