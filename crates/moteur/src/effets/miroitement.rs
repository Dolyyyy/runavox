//! Résonance dont chaque écho monte d'une octave. Déclaré, mais encore sans effet.
use super::Effet;
use crate::genres::reglages;

pub(super) struct Miroitement;

impl Effet for Miroitement {
    type Reglages = reglages::Miroitement;

    fn new(_: &reglages::Miroitement) -> Self {
        Self
    }

    fn regler(&mut self, _: &reglages::Miroitement) {}

    fn traiter(&mut self, _: &mut [f32]) {}
}
