//! Branchement aux cartes son. Le traitement tourne dans le fil du micro ; chaque sortie a sa
//! petite réserve et rattrape toute seule l'écart d'horloge entre les appareils.
mod appareils;
mod entree;
mod horloge;

#[cfg(not(windows))]
#[path = "fausses.rs"]
mod cartes;
#[cfg(windows)]
#[path = "windows.rs"]
mod cartes;

#[cfg(test)]
mod essais;

pub use appareils::{Appareil, Choix, Liste, est_cable, virtuel};
#[cfg(all(test, not(windows)))]
pub use cartes::PRISES;
pub use cartes::{Flux, lister, ouvrir};

use crate::{
    coeur::{Coeur, Partage, Reception},
    noeuds::Recette,
};
use entree::Entree;
use horloge::Sortie;
use ringbuf::{HeapRb, traits::*};
use runavox_moteur::unites::{FREQUENCE, Hertz, Millisecondes, Secondes};
use std::sync::Arc;

/// Windows sert les cartes son toutes les 10 ms.
const LECTURE_HABITUELLE: Millisecondes = Millisecondes(10.0);
const RESERVE_MAX: Secondes = Secondes(1.0);

/// Fréquence de chaque carte.
#[derive(Clone, Copy)]
struct Frequences {
    micro: Hertz,
    jeu: Hertz,
    casque: Hertz,
}

impl Default for Frequences {
    fn default() -> Self {
        Self {
            micro: Hertz(FREQUENCE),
            jeu: Hertz(FREQUENCE),
            casque: Hertz(FREQUENCE),
        }
    }
}

struct Montage {
    entree: Entree,
    jeu: Sortie,
    casque: Sortie,
}

fn monter(
    reception: Reception,
    partage: Arc<Partage>,
    recette: &Recette,
    frequences: Frequences,
) -> Montage {
    let reserve = || HeapRb::new(RESERVE_MAX.echantillons() as usize).split();
    let (vers_jeu, du_jeu) = reserve();
    let (vers_casque, du_casque) = reserve();
    Montage {
        entree: Entree::new(
            Coeur::new(reception, partage, recette),
            frequences.micro,
            vers_jeu,
            vers_casque,
        ),
        jeu: Sortie::new(du_jeu, frequences.jeu, LECTURE_HABITUELLE),
        casque: Sortie::new(du_casque, frequences.casque, LECTURE_HABITUELLE),
    }
}
