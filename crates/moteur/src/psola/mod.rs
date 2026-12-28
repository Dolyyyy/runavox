//! Changement de voix par recollage de périodes (PSOLA). On découpe la voix période par
//! période puis on les repose plus serrées (aigu) ou plus espacées (grave). Le timbre,
//! c'est-à-dire la taille apparente du personnage, se règle à part en étirant chaque période.
mod anneau;
mod gamme;
mod habitude;
mod hauteur;
mod marques;
mod reglages;
mod synthese;

pub use habitude::{fixer_habitude, habitude};
pub use reglages::{Couche, Gorge, MAX_COUCHES};

use crate::{
    effets::hasard::Hasard,
    unites::{DemiTons, FREQUENCE, Part},
};
use anneau::Anneau;
use hauteur::{Detecteur, Voisement};
use marques::Marques;
use synthese::{Contexte, Tete};

/// Fréquence d'échantillonnage, en hertz.
pub const FE: f32 = FREQUENCE;
/// Retard ajouté par le changement de voix, en échantillons (40 ms).
pub const RETARD: usize = 1920;
/// La hauteur est mesurée tous les 256 échantillons, les grains posés tous les 64.
const PAS_DETECTION: u64 = 256;
const PAS_POSE: u64 = 64;

/// Facteur à appliquer à une fréquence pour la déplacer de tant de demi-tons.
#[must_use]
pub fn ratio(demi_tons: f32) -> f32 {
    DemiTons(demi_tons).ratio()
}

/// La gorge : entend une voix, en rend une autre 40 ms plus tard.
pub struct Psola {
    entree: Anneau,
    sortie: Anneau,
    detecteur: Detecteur,
    marques: Marques,
    tetes: [Tete; MAX_COUCHES + 1],
    hasard: Hasard,
    /// Échantillons reçus depuis le début.
    recus: u64,
    temps: f32,
    phase_vibrato: f32,
    /// Hauteur de la voix reçue, en hertz ; 0 quand elle n'en a pas.
    pub f0: f32,
}

impl Default for Psola {
    fn default() -> Self {
        Self::new()
    }
}

impl Psola {
    #[must_use]
    pub fn new() -> Self {
        Self {
            entree: Anneau::new(),
            sortie: Anneau::new(),
            detecteur: Detecteur::new(),
            marques: Marques::new(),
            tetes: std::array::from_fn(Tete::new),
            hasard: Hasard::new(0x1234_5678),
            recus: 0,
            temps: 0.0,
            phase_vibrato: 0.0,
            f0: 0.0,
        }
    }

    pub fn traiter(&mut self, bloc: &mut [f32], gorge: &Gorge) {
        for x in bloc {
            self.entree.ecrire(self.recus as usize, *x);
            self.detecteur.ecouter(*x);
            self.recus += 1;
            self.phase_vibrato = (self.phase_vibrato + gorge.vitesse_vibrato.pas()).fract();
            self.temps = (self.temps + 1.0 / FE) % 3600.0;
            if self.recus.is_multiple_of(PAS_DETECTION) {
                self.mesurer();
            }
            if self.recus.is_multiple_of(PAS_POSE) {
                self.poser(gorge);
            }
            *x = self.sortir(gorge.voix_nue);
        }
    }

    fn mesurer(&mut self) {
        self.detecteur.mesurer();
        self.f0 = match self.detecteur.voisement() {
            Voisement::Voise(periode) => FE / periode,
            Voisement::Sourd => 0.0,
        };
    }

    /// Pose tous les grains qui touchent les 64 prochains échantillons à sortir.
    fn poser(&mut self, gorge: &Gorge) {
        self.marques
            .avancer(&self.entree, self.recus, self.detecteur.voisement());
        let contexte = Contexte {
            son: &self.entree,
            marques: &self.marques,
            gorge,
            habitude: habitude(),
            temps: self.temps,
            phase_vibrato: self.phase_vibrato,
        };
        let principale = Couche {
            volume: Part(1.0),
            ..Couche::default()
        };
        let retard = RETARD as f64;
        let fin = self.recus as f64 - retard + PAS_POSE as f64 + retard * 0.53;
        let voix = std::iter::once(&principale).chain(gorge.couches());
        for (tete, couche) in self.tetes.iter_mut().zip(voix) {
            tete.avancer(&contexte, couche, fin, &mut self.hasard, &mut self.sortie);
        }
    }

    fn sortir(&mut self, voix_nue: Part) -> f32 {
        let Some(place) = (self.recus as usize).checked_sub(RETARD).filter(|&p| p > 0) else {
            return 0.0;
        };
        self.sortie.vider(place) * (1.0 - voix_nue.0) + self.entree.a(place) * voix_nue.0
    }
}
