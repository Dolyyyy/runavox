//! Voix qui crache.
use super::{Effet, filtre::Biquad};
use crate::{genres::reglages, unites::Hertz};

/// La saturation est dissymétrique, donc décalée : on recentre le son.
const RECENTRAGE: Hertz = Hertz(30.0);

pub(super) struct Saturation {
    reglages: reglages::Saturation,
    recentrage: Biquad,
    brillance: Biquad,
}

impl Effet for Saturation {
    type Reglages = reglages::Saturation;

    fn new(reglages: &reglages::Saturation) -> Self {
        let mut effet = Self {
            reglages: *reglages,
            recentrage: Biquad::default(),
            brillance: Biquad::default(),
        };
        effet.recentrage.passe_haut(RECENTRAGE);
        effet.regler(reglages);
        effet
    }

    fn regler(&mut self, reglages: &reglages::Saturation) {
        self.reglages = *reglages;
        self.brillance.passe_bas(reglages.brillance);
    }

    fn traiter(&mut self, bloc: &mut [f32]) {
        let force = self.reglages.force.0;
        let poussee = 1.0 + force * force * 30.0;
        let compensation = 1.0 / (1.0 + force * 3.2);
        for x in bloc {
            let sature = (*x * poussee + 0.12 * force).tanh() * compensation;
            *x = self.brillance.tic(self.recentrage.tic(sature));
        }
    }
}
