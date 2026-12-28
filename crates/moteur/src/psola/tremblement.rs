//! Voix chevrotante. Une vraie gorge ne tremble ni au même rythme ni aussi fort tout le temps.
use crate::{
    effets::oscillation::Oscillation,
    unites::{DemiTons, Hertz},
};

/// Le tremblement va et vient : par moments, il ne reste que cette part de sa force.
const AMPLEUR_MIN: f32 = 0.2;

pub(super) struct Tremblement(Oscillation);

impl Tremblement {
    pub fn new() -> Self {
        Self(Oscillation::new(0x7E57_AB1E, AMPLEUR_MIN))
    }

    /// Avance de `duree` secondes, et donne le facteur à appliquer à la hauteur.
    pub fn avancer(&mut self, force: DemiTons, vitesse: Hertz, duree: f32) -> f32 {
        self.0.avancer(vitesse, duree);
        // Un peu plus fort que demandé, puisqu'il est presque toujours en dessous de son maximum.
        DemiTons(force.0 * 1.3 * self.0.sinus()).ratio()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sans_force_ne_change_rien() {
        let mut tremblement = Tremblement::new();
        assert_eq!(tremblement.avancer(DemiTons(0.0), Hertz(5.0), 0.01), 1.0);
    }
}
