//! Balayage en peigne (flanger) : la voix s'ajoute à elle-même, un peu plus tôt puis plus tard.
use super::{Effet, oscillation::Oscillation, retard::LigneRetard};
use crate::{genres::reglages, unites::FREQUENCE};

/// Retard le plus court et étendue du balayage, en échantillons.
const RETARD_MIN: f32 = 30.0;
const BALAYAGE: f32 = 230.0;
/// Le balayage ne monte pas toujours aussi haut.
const AMPLEUR_MIN: f32 = 0.55;

pub(super) struct Tourbillon {
    reglages: reglages::Tourbillon,
    ligne: LigneRetard,
    oscillation: Oscillation,
    retour: f32,
}

impl Effet for Tourbillon {
    type Reglages = reglages::Tourbillon;

    fn new(reglages: &reglages::Tourbillon) -> Self {
        Self {
            reglages: *reglages,
            ligne: LigneRetard::new((RETARD_MIN + BALAYAGE) as usize),
            oscillation: Oscillation::new(0x70BB_1110, AMPLEUR_MIN),
            retour: 0.0,
        }
    }

    fn regler(&mut self, reglages: &reglages::Tourbillon) {
        self.reglages = *reglages;
    }

    fn traiter(&mut self, bloc: &mut [f32]) {
        let force = self.reglages.force.0;
        for x in bloc {
            self.oscillation
                .avancer(self.reglages.vitesse, 1.0 / FREQUENCE);
            self.ligne
                .ecrire(*x + self.retour * self.reglages.resonance.0);
            // Au carré : le balayage s'attarde dans les aigus, là où on l'entend le mieux.
            let balayage = self.oscillation.va_et_vient().powi(2);
            self.retour = self.ligne.lire(RETARD_MIN + BALAYAGE * balayage);
            *x = (*x + self.retour * force) * (1.0 - 0.3 * force);
        }
    }
}
