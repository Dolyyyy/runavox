//! Répétitions de la voix, de plus en plus sourdes.
use super::{Effet, retard::LigneRetard};
use crate::{genres::reglages, unites::Millisecondes};

const DELAI_MAX: Millisecondes = Millisecondes(1040.0);
/// Le délai change comme on fait glisser une bande : au plus d'autant par échantillon. Plus vite,
/// l'écho balaierait toute sa mémoire en grinçant.
const GLISSEMENT_MAX: f32 = 0.6;

pub(super) struct Echo {
    reglages: reglages::Echo,
    ligne: LigneRetard,
    /// Délai en cours, en échantillons, qui rejoint doucement le réglage.
    delai: f32,
    /// Répétition précédente, privée d'un peu d'aigus.
    retour: f32,
}

impl Effet for Echo {
    type Reglages = reglages::Echo;

    fn new(reglages: &reglages::Echo) -> Self {
        Self {
            reglages: *reglages,
            ligne: LigneRetard::pour(DELAI_MAX),
            delai: reglages.delai.echantillons(),
            retour: 0.0,
        }
    }

    fn regler(&mut self, reglages: &reglages::Echo) {
        self.reglages = *reglages;
    }

    fn traiter(&mut self, bloc: &mut [f32]) {
        let vise = self.reglages.delai.echantillons();
        for x in bloc {
            let glissement = 0.0005 * (vise - self.delai);
            self.delai += glissement.clamp(-GLISSEMENT_MAX, GLISSEMENT_MAX);
            let echo = self.ligne.lire(self.delai);
            self.retour += 0.35 * (echo - self.retour);
            self.ligne
                .ecrire(*x + self.retour * self.reglages.repetitions.0);
            *x += echo * self.reglages.force.0;
        }
    }
}
