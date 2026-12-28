//! Le volume palpite.
use super::{Effet, oscillation::Oscillation};
use crate::{genres::reglages, unites::FREQUENCE};

/// Même au plus calme, on entend encore palpiter.
const AMPLEUR_MIN: f32 = 0.6;

pub(super) struct Battement {
    reglages: reglages::Battement,
    oscillation: Oscillation,
}

impl Effet for Battement {
    type Reglages = reglages::Battement;

    fn new(reglages: &reglages::Battement) -> Self {
        Self {
            reglages: *reglages,
            oscillation: Oscillation::new(0x0BA7_7E3E, AMPLEUR_MIN),
        }
    }

    fn regler(&mut self, reglages: &reglages::Battement) {
        self.reglages = *reglages;
    }

    fn traiter(&mut self, bloc: &mut [f32]) {
        for x in bloc {
            self.oscillation
                .avancer(self.reglages.vitesse, 1.0 / FREQUENCE);
            *x *= 1.0 - self.reglages.force.0 * self.oscillation.va_et_vient();
        }
    }
}
