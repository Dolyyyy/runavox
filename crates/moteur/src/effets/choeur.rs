//! Dédoublement flottant : trois copies de la voix dont le retard balance.
use super::{Effet, phase::Phase, retard::LigneRetard};
use crate::{genres::reglages, unites::Hertz};
use std::f32::consts::TAU;

/// Retard moyen et balancement, en échantillons, puis vitesse et départ du balancement.
const COPIES: [(f32, f32, f32, f32); 3] = [
    (720.0, 190.0, 3.0, 0.0),
    (1010.0, 240.0, 2.0, 2.0),
    (1330.0, 270.0, 4.0, 4.0),
];

pub(super) struct Choeur {
    reglages: reglages::Choeur,
    ligne: LigneRetard,
    phase: Phase,
}

impl Effet for Choeur {
    type Reglages = reglages::Choeur;

    fn new(reglages: &reglages::Choeur) -> Self {
        Self {
            reglages: *reglages,
            ligne: LigneRetard::new(2400),
            phase: Phase::default(),
        }
    }

    fn regler(&mut self, reglages: &reglages::Choeur) {
        self.reglages = *reglages;
    }

    fn traiter(&mut self, bloc: &mut [f32]) {
        let force = self.reglages.force.0;
        let vitesse = Hertz(self.reglages.vitesse.0 / 3.0);
        for x in bloc {
            self.ligne.ecrire(*x);
            self.phase.avancer(vitesse);
            let angle = self.phase.0 * TAU;
            let copies: f32 = COPIES
                .iter()
                .map(|(retard, balancement, vitesse, depart)| {
                    let ecart = (angle * vitesse + depart).sin();
                    self.ligne.lire(retard + balancement * ecart)
                })
                .sum();
            *x = *x * (1.0 - 0.35 * force) + copies * 0.42 * force;
        }
    }
}
