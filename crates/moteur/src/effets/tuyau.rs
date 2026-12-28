//! Enfermé dans un objet creux : un écho si court qu'il devient une note.
use super::{Effet, retard::LigneRetard};
use crate::genres::reglages;

/// Assez pour le plus long tuyau, à 40 Hz.
const LONGUEUR_MAX: usize = 1300;

pub(super) struct Tuyau {
    reglages: reglages::Tuyau,
    ligne: LigneRetard,
    /// Longueur en cours, qui rejoint doucement le réglage.
    longueur: f32,
    paroi: f32,
}

impl Effet for Tuyau {
    type Reglages = reglages::Tuyau;

    fn new(reglages: &reglages::Tuyau) -> Self {
        Self {
            reglages: *reglages,
            ligne: LigneRetard::new(LONGUEUR_MAX),
            longueur: reglages.note.periode(),
            paroi: 0.0,
        }
    }

    fn regler(&mut self, reglages: &reglages::Tuyau) {
        self.reglages = *reglages;
    }

    fn traiter(&mut self, bloc: &mut [f32]) {
        let force = self.reglages.resonance.0;
        let visee = self.reglages.note.periode();
        let retour = 0.35 + 0.6 * force;
        // Plus le tuyau résonne, moins on le nourrit : le volume reste le même.
        let entree = (1.0 - retour * retour).sqrt();
        for x in bloc {
            self.longueur += 0.0005 * (visee - self.longueur);
            let renvoye = self.ligne.lire(self.longueur);
            self.paroi += 0.5 * (renvoye - self.paroi);
            self.ligne.ecrire(*x * entree - self.paroi * retour);
            *x = *x * (1.0 - 0.55 * force) + renvoye * 1.5 * force;
        }
    }
}
