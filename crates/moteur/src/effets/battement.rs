//! Le volume palpite.
use super::{Effet, phase::Phase};
use crate::genres::reglages;

pub(super) struct Battement {
    reglages: reglages::Battement,
    phase: Phase,
}

impl Effet for Battement {
    type Reglages = reglages::Battement;

    fn new(reglages: &reglages::Battement) -> Self {
        Self {
            reglages: *reglages,
            phase: Phase::default(),
        }
    }

    fn regler(&mut self, reglages: &reglages::Battement) {
        self.reglages = *reglages;
    }

    fn traiter(&mut self, bloc: &mut [f32]) {
        for x in bloc {
            self.phase.avancer(self.reglages.vitesse);
            *x *= 1.0 - self.reglages.force.0 * self.phase.va_et_vient();
        }
    }
}
