//! Oscillation dont la vitesse et l'ampleur changent un peu tout le temps : régulière, on
//! entendrait une machine.
use super::hasard::Derive;
use crate::unites::Hertz;
use std::f32::consts::TAU;

/// Écart autour de la vitesse demandée.
const ECART_VITESSE: f32 = 0.3;
/// Changements de direction par oscillation.
const HESITATIONS: f32 = 0.6;

pub(crate) struct Oscillation {
    /// Où en est l'oscillation, en tours.
    phase: f32,
    vitesse: Derive,
    ampleur: Derive,
    /// Plus petite ampleur ; la plus grande est 1.
    ampleur_min: f32,
}

impl Oscillation {
    pub fn new(graine: u32, ampleur_min: f32) -> Self {
        Self {
            phase: 0.0,
            vitesse: Derive::new(graine),
            ampleur: Derive::new(graine.rotate_left(11)),
            ampleur_min,
        }
    }

    /// Avance de `duree` secondes.
    pub fn avancer(&mut self, vitesse: Hertz, duree: f32) {
        let tours = vitesse.0 * duree;
        let ecart = 1.0 + ECART_VITESSE * self.vitesse.avancer(HESITATIONS * tours);
        self.ampleur.avancer(HESITATIONS * tours);
        self.phase = (self.phase + tours * ecart).fract();
    }

    fn ampleur(&self) -> f32 {
        let part = 0.5 + 0.5 * self.ampleur.valeur();
        self.ampleur_min + (1.0 - self.ampleur_min) * part
    }

    /// Entre -1 et 1.
    pub fn sinus(&self) -> f32 {
        self.ampleur() * (self.phase * TAU).sin()
    }

    /// Va de 0 à 1 et revient, en partant de 0.
    pub fn va_et_vient(&self) -> f32 {
        self.ampleur() * (0.5 - 0.5 * (self.phase * TAU).cos())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oscille_a_la_vitesse_demandee_sans_etre_reguliere() {
        let mut oscillation = Oscillation::new(0x7E57_AB1E, 0.3);
        let suite: Vec<f32> = (0..20_000)
            .map(|_| {
                oscillation.avancer(Hertz(5.0), 0.001);
                oscillation.sinus()
            })
            .collect();
        let montees: Vec<usize> = (1..suite.len())
            .filter(|&i| suite[i - 1] < 0.0 && suite[i] >= 0.0)
            .collect();
        assert!((88..=112).contains(&montees.len()), "{}", montees.len());
        let durees: Vec<usize> = montees.windows(2).map(|w| w[1] - w[0]).collect();
        let (court, long) = (durees.iter().min(), durees.iter().max());
        assert!(long.unwrap() - court.unwrap() > 40, "trop régulière");
        assert!(suite.iter().all(|v| v.abs() <= 1.0));
        // Les sommets aussi changent d'une oscillation à l'autre.
        let sommets: Vec<f32> = montees
            .windows(2)
            .map(|w| suite[w[0]..w[1]].iter().fold(0f32, |m, v| m.max(*v)))
            .collect();
        let bas = sommets.iter().fold(1f32, |m, v| m.min(*v));
        let haut = sommets.iter().fold(0f32, |m, v| m.max(*v));
        assert!(haut - bas > 0.3, "{bas} {haut}");
    }
}
