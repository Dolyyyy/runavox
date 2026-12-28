//! Modulation en anneau : la voix est multipliée par une note.
use super::{Effet, phase::Phase};
use crate::genres::reglages;

pub(super) struct Metal {
    reglages: reglages::Metal,
    note: Phase,
}

impl Effet for Metal {
    type Reglages = reglages::Metal;

    fn new(reglages: &reglages::Metal) -> Self {
        Self {
            reglages: *reglages,
            note: Phase::default(),
        }
    }

    fn regler(&mut self, reglages: &reglages::Metal) {
        self.reglages = *reglages;
    }

    fn traiter(&mut self, bloc: &mut [f32]) {
        let force = self.reglages.force.0;
        for x in bloc {
            self.note.avancer(self.reglages.note);
            *x = *x * (1.0 - force) + *x * self.note.sinus() * 1.4 * force;
        }
    }
}
