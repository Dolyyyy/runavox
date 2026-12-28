//! Voix chevrotante : une oscillation dont la vitesse et l'ampleur changent un peu tout le temps.
use crate::{
    effets::hasard::Derive,
    unites::{DemiTons, Hertz},
};
use std::f32::consts::TAU;

/// Écart autour de la vitesse et de l'ampleur demandées. Sans lui, on entend une machine.
const ECART_VITESSE: f32 = 0.22;
const ECART_AMPLEUR: f32 = 0.35;
/// Changements de direction par oscillation.
const HESITATIONS: f32 = 0.6;

pub(super) struct Tremblement {
    /// Où en est l'oscillation, en tours.
    phase: f32,
    vitesse: Derive,
    ampleur: Derive,
}

impl Tremblement {
    pub fn new() -> Self {
        Self {
            phase: 0.0,
            vitesse: Derive::new(0x7E57_AB1E),
            ampleur: Derive::new(0x1CEB_00DA),
        }
    }

    /// Avance de `duree` secondes, et donne le facteur à appliquer à la hauteur.
    pub fn avancer(&mut self, force: DemiTons, vitesse: Hertz, duree: f32) -> f32 {
        let tours = vitesse.0 * duree;
        let vitesse = 1.0 + ECART_VITESSE * self.vitesse.avancer(HESITATIONS * tours);
        let ampleur = 1.0 + ECART_AMPLEUR * self.ampleur.avancer(HESITATIONS * tours);
        self.phase = (self.phase + tours * vitesse).fract();
        DemiTons(force.0 * ampleur * (self.phase * TAU).sin()).ratio()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oscille_a_la_vitesse_demandee_sans_etre_regulier() {
        let mut tremblement = Tremblement::new();
        let pas = 0.001;
        let suite: Vec<f32> = (0..20_000)
            .map(|_| tremblement.avancer(DemiTons(1.0), Hertz(5.0), pas).log2() * 12.0)
            .collect();
        let montees: Vec<usize> = (1..suite.len())
            .filter(|&i| suite[i - 1] < 0.0 && suite[i] >= 0.0)
            .collect();
        assert!((90..=110).contains(&montees.len()), "{}", montees.len());
        let durees: Vec<usize> = montees.windows(2).map(|w| w[1] - w[0]).collect();
        let (court, long) = (durees.iter().min(), durees.iter().max());
        assert!(long.unwrap() - court.unwrap() > 20, "trop régulier");
        assert!(suite.iter().all(|v| v.abs() <= 1.0 + ECART_AMPLEUR));
    }

    #[test]
    fn sans_force_ne_change_rien() {
        let mut tremblement = Tremblement::new();
        assert_eq!(tremblement.avancer(DemiTons(0.0), Hertz(5.0), 0.01), 1.0);
    }
}
