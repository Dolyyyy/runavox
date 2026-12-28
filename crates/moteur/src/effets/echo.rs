//! Répétitions de la voix, de plus en plus sourdes.
use super::{Effet, retard::LigneRetard};
use crate::{genres::reglages, unites::Millisecondes};

const DELAI_MAX: Millisecondes = Millisecondes(1040.0);

pub(super) struct Echo {
    reglages: reglages::Echo,
    ligne: LigneRetard,
    /// Délai en cours, qui rejoint doucement le réglage.
    delai: Millisecondes,
    /// Répétition précédente, privée d'un peu d'aigus.
    retour: f32,
}

impl Effet for Echo {
    type Reglages = reglages::Echo;

    fn new(reglages: &reglages::Echo) -> Self {
        Self {
            reglages: *reglages,
            ligne: LigneRetard::pour(DELAI_MAX),
            delai: reglages.delai,
            retour: 0.0,
        }
    }

    fn regler(&mut self, reglages: &reglages::Echo) {
        self.reglages = *reglages;
    }

    fn traiter(&mut self, bloc: &mut [f32]) {
        for x in bloc {
            self.delai.0 += 0.0005 * (self.reglages.delai.0 - self.delai.0);
            let echo = self.ligne.lire(self.delai.echantillons());
            self.retour += 0.35 * (echo - self.retour);
            self.ligne
                .ecrire(*x + self.retour * self.reglages.repetitions.0);
            *x += echo * self.reglages.force.0;
        }
    }
}
