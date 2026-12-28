//! Avancée régulière d'une oscillation.
use crate::unites::Hertz;
use std::f32::consts::TAU;

/// Où en est une oscillation, en tours, de 0 à 1.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Phase(pub f32);

impl Phase {
    /// Avance d'un échantillon.
    pub fn avancer(&mut self, vitesse: Hertz) {
        self.0 = (self.0 + vitesse.pas()).fract();
    }

    pub fn sinus(self) -> f32 {
        (self.0 * TAU).sin()
    }

    /// Va de 0 à 1 et revient, en partant de 0.
    pub fn va_et_vient(self) -> f32 {
        0.5 - 0.5 * (self.0 * TAU).cos()
    }
}
