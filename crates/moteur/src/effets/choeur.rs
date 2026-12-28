//! Dédoublement flottant : trois copies de la voix dont le retard erre.
use super::{Effet, filtre::Biquad, hasard::Derive, rampe::Rampe, retard::LigneRetard};
use crate::{
    genres::reglages,
    unites::{FREQUENCE, Hertz, Millisecondes},
};

/// Retard moyen de chaque copie, son errance, et sa vitesse par rapport au réglage.
const COPIES: [(Millisecondes, Millisecondes, f32); 3] = [
    (Millisecondes(14.0), Millisecondes(4.0), 2.0),
    (Millisecondes(23.0), Millisecondes(5.0), 1.4),
    (Millisecondes(29.0), Millisecondes(5.6), 2.6),
];
const RETARD_MAX: Millisecondes = Millisecondes(40.0);
/// Une copie en retard creuse les graves et rend la voix caverneuse : on ne double que le reste.
const COUPE_GRAVES: Hertz = Hertz(400.0);
/// Échantillons entre deux calculs de l'errance.
const PAS: usize = 32;

/// Une copie, dont le retard glisse d'une valeur à l'autre.
struct Copie {
    errance: Derive,
    retard: Rampe,
}

pub(super) struct Choeur {
    reglages: reglages::Choeur,
    ligne: LigneRetard,
    coupe_graves: Biquad,
    copies: [Copie; COPIES.len()],
}

impl Effet for Choeur {
    type Reglages = reglages::Choeur;

    fn new(reglages: &reglages::Choeur) -> Self {
        let mut coupe_graves = Biquad::default();
        coupe_graves.passe_haut(COUPE_GRAVES);
        Self {
            reglages: *reglages,
            ligne: LigneRetard::pour(RETARD_MAX),
            coupe_graves,
            copies: std::array::from_fn(|i| Copie {
                errance: Derive::new(0x00C0_FFEE + 104_729 * i as u32),
                retard: Rampe::new(COPIES[i].0.echantillons()),
            }),
        }
    }

    fn regler(&mut self, reglages: &reglages::Choeur) {
        self.reglages = *reglages;
    }

    fn traiter(&mut self, bloc: &mut [f32]) {
        let force = self.reglages.force.0;
        for bloc in bloc.chunks_mut(PAS) {
            let duree = bloc.len() as f32 / FREQUENCE;
            for (copie, (retard, errance, rythme)) in self.copies.iter_mut().zip(COPIES) {
                let pas = self.reglages.vitesse.0 * rythme * duree;
                let ecart = errance.echantillons() * copie.errance.avancer(pas);
                copie
                    .retard
                    .viser(retard.echantillons() + ecart, bloc.len());
            }
            for x in bloc {
                self.ligne.ecrire(self.coupe_graves.tic(*x));
                let copies: f32 = self
                    .copies
                    .iter_mut()
                    .map(|copie| self.ligne.lire(copie.retard.tic()))
                    .sum();
                *x = *x * (1.0 - 0.35 * force) + copies * 0.42 * force;
            }
        }
    }
}
