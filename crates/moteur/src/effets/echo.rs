//! Répétitions de la voix, de plus en plus sourdes.
use super::{Effet, effacement::Effacement, filtre::Biquad, retard::LigneRetard};
use crate::{
    genres::reglages,
    unites::{Decibels, Hertz, Millisecondes},
};

const DELAI_MAX: Millisecondes = Millisecondes(1040.0);
/// Le délai change comme on fait glisser une bande : au plus d'autant par échantillon. Plus vite,
/// l'écho balaierait toute sa mémoire en grinçant.
const GLISSEMENT_MAX: f32 = 0.6;
/// Ce que l'écho renvoie : des graves répétés font de la boue, des sifflantes répétées crachent.
const COUPE_GRAVES: Hertz = Hertz(220.0);
const COUPE_AIGUS: Hertz = Hertz(6500.0);
/// Plus forte baisse des répétitions pendant qu'on parle.
const EFFACEMENT_MAX: Decibels = Decibels(-12.0);

pub(super) struct Echo {
    reglages: reglages::Echo,
    /// Ce qui entre dans l'écho.
    filtres: [Biquad; 2],
    ligne: LigneRetard,
    effacement: Effacement,
    /// Délai en cours, en échantillons, qui rejoint doucement le réglage.
    delai: f32,
    /// Répétition précédente, privée d'un peu d'aigus.
    retour: f32,
}

impl Effet for Echo {
    type Reglages = reglages::Echo;

    fn new(reglages: &reglages::Echo) -> Self {
        let mut filtres = [Biquad::default(); 2];
        filtres[0].passe_haut(COUPE_GRAVES);
        filtres[1].passe_bas(COUPE_AIGUS);
        Self {
            reglages: *reglages,
            filtres,
            effacement: Effacement::new(EFFACEMENT_MAX),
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
            let entree = self.filtres.iter_mut().fold(*x, |x, f| f.tic(x));
            self.ligne
                .ecrire(entree + self.retour * self.reglages.repetitions.0);
            let presence = self.effacement.tic(*x, self.reglages.effacement);
            *x += echo * self.reglages.force.0 * presence;
        }
    }
}
