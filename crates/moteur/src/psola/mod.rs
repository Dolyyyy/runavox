//! Changement de voix par recollage de périodes (PSOLA). On découpe la voix période par
//! période puis on les repose plus serrées (aigu) ou plus espacées (grave). Le timbre,
//! c'est-à-dire la taille apparente du personnage, se règle à part en étirant chaque période.
mod air;
mod anneau;
mod eclat;
mod gamme;
mod grain;
mod habitude;
mod hauteur;
mod marques;
mod reglages;
mod synthese;
#[cfg(test)]
mod tests;
mod tremblement;

use habitude::adapter;
pub use habitude::{fixer_habitude, habitude};
pub use reglages::{Couche, Couches, Gorge, MAX_COUCHES};

use crate::{
    effets::hasard::Hasard,
    unites::{DemiTons, FREQUENCE, Part},
};
use air::Air;
use anneau::Anneau;
use eclat::Eclat;
use grain::Source;
use hauteur::{Detecteur, Voisement};
use marques::Marques;
use synthese::{Contexte, Reperes, Tete};
use tremblement::Tremblement;

/// Fréquence d'échantillonnage, en hertz.
pub const FE: f32 = FREQUENCE;
/// Retard ajouté par le changement de voix, en échantillons (40 ms).
pub const RETARD: usize = 1920;
/// La hauteur est mesurée tous les 256 échantillons, les grains posés tous les 64.
const PAS_DETECTION: u64 = 256;
const PAS_POSE: u64 = 64;
/// Chemin fait à chaque échantillon vers le dosage demandé.
const LISSAGE: f32 = 0.003;

/// Facteur à appliquer à une fréquence pour la déplacer de tant de demi-tons.
#[must_use]
pub fn ratio(demi_tons: f32) -> f32 {
    DemiTons(demi_tons).ratio()
}

/// Place du sommet de la parabole qui passe par trois valeurs voisines, entre -0,5 et 0,5 autour de
/// celle du milieu.
fn sommet_parabole([avant, milieu, apres]: [f32; 3]) -> f32 {
    let courbure = avant - 2.0 * milieu + apres;
    if courbure < -1e-9 {
        (0.5 * (avant - apres) / courbure).clamp(-0.5, 0.5)
    } else {
        0.0
    }
}

/// La gorge : entend une voix, en rend une autre 40 ms plus tard.
pub struct Psola {
    air: Air,
    entree: Anneau,
    sortie: Anneau,
    detecteur: Detecteur,
    marques: Marques,
    tetes: [Tete; MAX_COUCHES + 1],
    reperes: Reperes,
    hasard: Hasard,
    /// Échantillons reçus depuis le début.
    recus: u64,
    tremblement: Tremblement,
    eclat: Eclat,
    /// Part de voix nue en cours, qui rejoint doucement celle qu'on demande.
    voix_nue: Option<f32>,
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
            air: Air::new(),
            entree: Anneau::new(),
            sortie: Anneau::new(),
            detecteur: Detecteur::new(),
            marques: Marques::new(),
            tetes: std::array::from_fn(Tete::new),
            reperes: Reperes::default(),
            hasard: Hasard::new(0x1234_5678),
            recus: 0,
            tremblement: Tremblement::new(),
            eclat: Eclat::new(),
            voix_nue: None,
            f0: 0.0,
        }
    }

    pub fn traiter(&mut self, bloc: &mut [f32], gorge: &Gorge) {
        for x in bloc {
            let place = self.recus as usize;
            self.entree.ecrire(place, self.air.retenir(place, *x));
            self.detecteur.ecouter(*x);
            self.recus += 1;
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
        let sortie = self.recus as f64 - RETARD as f64;
        let duree = PAS_POSE as f32 / FE;
        let habitude = habitude();
        let contexte = Contexte {
            source: Source {
                voix: &self.entree,
                aigus: self.air.aigus(),
            },
            gorge,
            habitude,
            montee: adapter(gorge.hauteur, gorge.adaptation, habitude),
            vibrato: self
                .tremblement
                .avancer(gorge.vibrato, gorge.vitesse_vibrato, duree),
            duree,
            sortie: (sortie, sortie + PAS_POSE as f64),
            periode_en_vue: self.detecteur.plus_longue_depuis(sortie),
        };
        self.eclat.regler(contexte.montee);
        let principale = Couche {
            volume: Part(1.0),
            ..Couche::default()
        };
        let voix = std::iter::once(&principale).chain(gorge.couches.liste());
        let besoin = self
            .tetes
            .iter()
            .zip(voix.clone())
            .map(|(tete, couche)| tete.echeance(&contexte, couche))
            .fold(sortie, f64::max);
        self.marques
            .avancer(&contexte.source, self.recus, besoin, &self.detecteur);
        for (tete, couche) in self.tetes.iter_mut().zip(voix) {
            tete.avancer(
                &contexte,
                &self.marques,
                couche,
                &mut self.reperes,
                &mut self.hasard,
                &mut self.sortie,
            );
        }
        let etirement = contexte.taille(&Couche::default()).ratio();
        let (marque, _) = self.marques.autour(sortie);
        self.air.regler(etirement, marque.chantant);
    }

    fn sortir(&mut self, voix_nue: Part) -> f32 {
        let Some(place) = (self.recus as usize).checked_sub(RETARD).filter(|&p| p > 0) else {
            return 0.0;
        };
        let transformee = self
            .eclat
            .tic(self.sortie.vider(place) + self.air.rendre(place));
        let part = self.voix_nue.get_or_insert(voix_nue.0);
        *part += LISSAGE * (voix_nue.0 - *part);
        transformee * (1.0 - *part) + self.air.intacte(place) * *part
    }
}
