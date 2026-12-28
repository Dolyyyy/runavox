//! Effets de tonalité : égaliseur, filtre et résonance. De simples suites de filtres.
use super::{
    Effet,
    filtre::{Biquad, Cote},
};
use crate::{
    genres::{Pente, reglages},
    unites::Hertz,
};

/// Largeur des bosses de l'égaliseur : environ une octave et demie.
const LARGE: f32 = 0.9;
/// Bosse étroite de la résonance.
const ETROITE: f32 = 2.2;

fn filtrer(filtres: &mut [Biquad], bloc: &mut [f32]) {
    for x in bloc {
        *x = filtres.iter_mut().fold(*x, |x, filtre| filtre.tic(x));
    }
}

/// Cinq bandes de tonalité.
pub(super) struct Egaliseur([Biquad; 5]);

impl Effet for Egaliseur {
    type Reglages = reglages::Egaliseur;

    fn new(reglages: &reglages::Egaliseur) -> Self {
        let mut effet = Self(Default::default());
        effet.regler(reglages);
        effet
    }

    fn regler(&mut self, reglages: &reglages::Egaliseur) {
        let [graves, bas_mediums, mediums, presence, aigus] = &mut self.0;
        graves.plateau(Hertz(150.0), reglages.graves, Cote::Graves);
        bas_mediums.cloche(Hertz(380.0), LARGE, reglages.bas_mediums);
        mediums.cloche(Hertz(1200.0), LARGE, reglages.mediums);
        presence.cloche(Hertz(3400.0), LARGE, reglages.presence);
        aigus.plateau(Hertz(7000.0), reglages.aigus, Cote::Aigus);
    }

    fn traiter(&mut self, bloc: &mut [f32]) {
        filtrer(&mut self.0, bloc);
    }
}

/// Coupe les graves et les aigus, deux fois de suite quand la pente est franche.
pub(super) struct Filtre {
    filtres: [Biquad; 4],
    pente: Pente,
}

impl Effet for Filtre {
    type Reglages = reglages::Filtre;

    fn new(reglages: &reglages::Filtre) -> Self {
        let mut effet = Self {
            filtres: Default::default(),
            pente: reglages.pente,
        };
        effet.regler(reglages);
        effet
    }

    fn regler(&mut self, reglages: &reglages::Filtre) {
        let [haut_1, bas_1, haut_2, bas_2] = &mut self.filtres;
        for filtre in [haut_1, haut_2] {
            filtre.passe_bas(reglages.haut);
        }
        for filtre in [bas_1, bas_2] {
            filtre.passe_haut(reglages.bas);
        }
    }

    fn traiter(&mut self, bloc: &mut [f32]) {
        let utiles = match self.pente {
            Pente::Franche => 4,
            Pente::Douce => 2,
        };
        filtrer(&mut self.filtres[..utiles], bloc);
    }
}

/// Une bosse étroite dans le spectre.
pub(super) struct Resonance(Biquad);

impl Effet for Resonance {
    type Reglages = reglages::Resonance;

    fn new(reglages: &reglages::Resonance) -> Self {
        let mut effet = Self(Biquad::default());
        effet.regler(reglages);
        effet
    }

    fn regler(&mut self, reglages: &reglages::Resonance) {
        self.0.cloche(reglages.endroit, ETROITE, reglages.resonance);
    }

    fn traiter(&mut self, bloc: &mut [f32]) {
        filtrer(std::slice::from_mut(&mut self.0), bloc);
    }
}
