//! Une voix est une chaîne d'effets posés dans l'ordre qu'on veut. Ici : la chaîne elle-même.
//! À côté : la palette d'effets, leur écriture dans les fichiers et les codes, le hasard.
use crate::{
    genres::{Genre, Reglage, Unite, Valeurs},
    unites::Decibels,
};
use serde::{Deserialize, Serialize};
use std::fmt;

mod ecriture;
mod hasard;
mod palette;
mod stockage;

pub use ecriture::{ErreurChaine, ecrite, ecrite_stricte};
pub use palette::{FAMILLES, Famille, MODELES, Modele, modele};

/// Nombre maximal d'effets dans une voix.
pub const MAX_NOEUDS: usize = 16;

/// Bornes du volume d'un effet et de celui d'une voix.
pub const VOLUME_MIN: Decibels = Decibels(-24.0);
pub const VOLUME_MAX: Decibels = Decibels(24.0);

/// Un effet posé dans une chaîne.
#[derive(Clone, Copy)]
pub struct Noeud {
    pub modele: &'static Modele,
    pub actif: bool,
    /// Mélange entre le son d'avant (0) et celui d'après l'effet (1).
    pub dosage: f32,
    /// Volume à la sortie de l'effet, en décibels.
    pub volume: f32,
    pub valeurs: Valeurs,
}

impl Noeud {
    /// La pastille telle quelle, sans retouche.
    #[must_use]
    pub fn de(modele: &'static Modele) -> Self {
        Self {
            modele,
            actif: true,
            dosage: modele.dosage,
            volume: 0.0,
            valeurs: modele.valeurs,
        }
    }

    /// Les réglages dont la valeur n'est plus celle de la pastille.
    fn reglages_changes(&self) -> impl Iterator<Item = (&'static Reglage, f32)> {
        self.modele
            .genre
            .reglages()
            .iter()
            .zip(self.valeurs)
            .zip(self.modele.valeurs)
            .filter(|((_, valeur), origine)| valeur != origine)
            .map(|(change, _)| change)
    }

    /// Vrai si l'effet peut passer de l'un à l'autre en direct, sans être refabriqué.
    fn meme_forme(&self, autre: &Self) -> bool {
        let genre = self.modele.genre;
        // Un choix désigne souvent un son à charger. Pas la gamme ni le ton du chant.
        let memes_choix = || {
            genre == Genre::Chant
                || genre
                    .reglages()
                    .iter()
                    .zip(self.valeurs.iter().zip(&autre.valeurs))
                    .all(|(reglage, (a, b))| !matches!(reglage.unite, Unite::Choix(_)) || a == b)
        };
        genre == autre.modele.genre && self.actif == autre.actif && memes_choix()
    }
}

impl PartialEq for Noeud {
    fn eq(&self, autre: &Self) -> bool {
        self.modele.id == autre.modele.id
            && self.actif == autre.actif
            && self.dosage == autre.dosage
            && self.volume == autre.volume
            && self.valeurs == autre.valeurs
    }
}

impl fmt::Debug for Noeud {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Noeud")
            .field("modele", &self.modele.id)
            .field("actif", &self.actif)
            .field("dosage", &self.dosage)
            .field("volume", &self.volume)
            .field("valeurs", &self.valeurs)
            .finish()
    }
}

/// Une chaîne d'effets, dans l'ordre où le son les traverse.
#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(from = "stockage::RecetteEcrite", into = "stockage::RecetteEcrite")]
pub struct Recette {
    pub noeuds: Vec<Noeud>,
    /// Correction de volume de toute la voix, en décibels.
    pub gain: f32,
}

impl Recette {
    /// Deux chaînes de même forme se règlent en direct ; sinon on en refait une et on fond les deux.
    #[must_use]
    pub fn meme_forme(&self, autre: &Self) -> bool {
        self.noeuds.len() == autre.noeuds.len()
            && self
                .noeuds
                .iter()
                .zip(&autre.noeuds)
                .all(|(a, b)| a.meme_forme(b))
    }
}

/// Volume toujours utilisable, quoi que contienne un fichier ou un code.
pub(crate) fn borner_volume(decibels: f32) -> f32 {
    Decibels(decibels).borner(VOLUME_MIN, VOLUME_MAX).0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_forme_ne_change_que_si_l_effet_est_a_refaire() {
        let forme = |a: &str, b: &str| ecrite(a).unwrap().meme_forme(&ecrite(b).unwrap());
        assert!(forme("geant | cachot", "lutin h=3 | grotte t=0.1"));
        assert!(forme("chant k=Do", "chant k=Sol g=Majeure"));
        assert!(!forme("geant", "geant | cachot"));
        assert!(!forme("geant", "geant coupe"));
        assert!(
            !forme("b-loup", "b-troll"),
            "un autre animal, un autre son à charger"
        );
        assert!(!forme("cachot", "echo"));
    }
}
