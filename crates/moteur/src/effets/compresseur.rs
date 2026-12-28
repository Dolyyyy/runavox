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
/// Les « s » et les « ch » ne montrent pas leur force au volume, mais l'oreille les entend très bien :
/// ils comptent double, sinon le compresseur les remonte avec les murmures et ils percent.
const SIFFLANTES: Hertz = Hertz(4500.0);
const POIDS_DES_SIFFLANTES: f32 = 2.2;

pub(super) struct Compresseur {
    reglages: reglages::Compresseur,
    volume: Suiveur,
    /// Rondeur ajoutée dans le grave par la chaleur.
    rondeur: Biquad,
    sifflantes: Biquad,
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
        let mut sifflantes = Biquad::default();
        sifflantes.passe_haut(SIFFLANTES);
        Self {
            reglages: *reglages,
            volume: Suiveur::new(0.006, 0.00025),
            rondeur,
            sifflantes,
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
            let siffle = self.sifflantes.tic(son).abs() * POIDS_DES_SIFFLANTES;
            let entendu = son.abs().max(siffle);
            let volume = 20.0 * (self.volume.suivre(entendu) + 1e-5).log10();
            let presse = son * courbe.gain(volume).gain();
            *x = presse + ((presse * 1.6).tanh() / 1.35 - presse) * chaleur;
        }
    }
}
