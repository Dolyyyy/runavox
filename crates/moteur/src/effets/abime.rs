//! Vieille machine : moins d'échantillons, moins de niveaux.
use super::Effet;
use crate::genres::reglages;

pub(super) struct Abime {
    reglages: reglages::Abime,
    /// Échantillons depuis la dernière valeur tenue.
    compte: f32,
    tenu: f32,
}

impl Effet for Abime {
    type Reglages = reglages::Abime;

    fn new(reglages: &reglages::Abime) -> Self {
        Self {
            reglages: *reglages,
            compte: 0.0,
            tenu: 0.0,
        }
    }

    fn regler(&mut self, reglages: &reglages::Abime) {
        self.reglages = *reglages;
    }

    fn traiter(&mut self, bloc: &mut [f32]) {
        let force = self.reglages.force.0;
        let tenue = 1.0 + force * 22.0;
        let niveaux = 2f32.powf(15.0 - force * 11.0);
        for x in bloc {
            self.compte += 1.0;
            if self.compte >= tenue {
                self.compte -= tenue;
                self.tenu = (*x * niveaux).round() / niveaux;
            }
            *x = self.tenu;
        }
    }
}
