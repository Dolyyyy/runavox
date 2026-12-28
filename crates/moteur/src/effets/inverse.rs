//! Petits bouts de voix rejoués à l'envers. Déclaré, mais encore sans effet.
use super::Effet;
use crate::genres::reglages;

pub(super) struct Inverse;

impl Effet for Inverse {
    type Reglages = reglages::Inverse;

    fn new(_: &reglages::Inverse) -> Self {
        Self
    }

    fn regler(&mut self, _: &reglages::Inverse) {}

    fn traiter(&mut self, _: &mut [f32]) {}
}
