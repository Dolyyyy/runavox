//! Rend la voix dense et proche : les murmures remontent, les cris se calment.
use super::{
    Effet,
    filtre::{Biquad, Cote},
    suiveur::Suiveur,
};
use crate::{
    genres::reglages,
    unites::{Decibels, Hertz},
};

/// Loin sous le seuil, c'est du bruit de fond : on arrête de le remonter.
const SOUS_LE_SEUIL: f32 = 22.0;

pub(super) struct Compresseur {
    reglages: reglages::Compresseur,
    volume: Suiveur,
    /// Rondeur ajoutée dans le grave par la chaleur.
    rondeur: Biquad,
}

/// Courbe du compresseur, tout en décibels.
struct Courbe {
    seuil: f32,
    /// Part du dépassement qui est retirée.
    reduction: f32,
    rattrapage: f32,
}

impl Courbe {
    fn new(force: f32) -> Self {
        let seuil = -20.0 - 16.0 * force;
        let reduction = 1.0 - 1.0 / (1.5 + 5.0 * force);
        Self {
            seuil,
            reduction,
            rattrapage: -seuil * reduction * 0.62,
        }
    }

    fn gain(&self, volume: f32) -> Decibels {
        let dessus = (volume - self.seuil).max(0.0) * self.reduction;
        let fond = ((self.seuil - SOUS_LE_SEUIL - volume).max(0.0) * 0.8).min(self.rattrapage);
        Decibels(-dessus + self.rattrapage - fond)
    }
}

impl Effet for Compresseur {
    type Reglages = reglages::Compresseur;

    fn new(reglages: &reglages::Compresseur) -> Self {
        let mut rondeur = Biquad::default();
        rondeur.plateau(Hertz(180.0), Decibels(3.0), Cote::Graves);
        Self {
            reglages: *reglages,
            volume: Suiveur::new(0.006, 0.00025),
            rondeur,
        }
    }

    fn regler(&mut self, reglages: &reglages::Compresseur) {
        self.reglages = *reglages;
    }

    fn traiter(&mut self, bloc: &mut [f32]) {
        let courbe = Courbe::new(self.reglages.force.0);
        let chaleur = self.reglages.chaleur.0;
        for x in bloc {
            let son = *x + (self.rondeur.tic(*x) - *x) * chaleur;
            let volume = 20.0 * (self.volume.suivre(son) + 1e-5).log10();
            let presse = son * courbe.gain(volume).gain();
            *x = presse + ((presse * 1.6).tanh() / 1.35 - presse) * chaleur;
        }
    }
}
