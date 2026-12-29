//! Ce qui tourne dans le fil audio : micro -> nettoyage -> voix -> bruitages -> sorties.
//!
//! Rien ici n'alloue, ne libère ni n'attend : les tampons sont réservés d'avance, et ce qui ne
//! sert plus repart vers l'appli par la `liaison`.
mod bruitages;
mod dictaphone;
mod liaison;
mod mixage;
mod nettoyage;
mod partage;
mod prise;
mod temoin;
mod transformation;

#[cfg(test)]
mod essais;

pub use bruitages::{Depart, EnCours};
pub use liaison::{Commande, Ordre, Reception, liaison};
pub use partage::{Partage, Volumes, verrou};
pub use prise::{DUREE_MAX as PRISE_MAX, Source};

use crate::noeuds::Recette;
use bruitages::Table;
use liaison::Rebut;
use mixage::{Mixage, Sources};
use nettoyage::Nettoyage;
use prise::Prise;
use std::sync::{Arc, atomic::Ordering::Relaxed};
use temoin::Temoin;
use transformation::Transformation;

/// On travaille par morceaux de cette taille au plus, quelle que soit la carte son.
pub const TAILLE_BLOC: usize = 1024;

/// Valeur qui rejoint sa cible en une dizaine de millisecondes : un réglage ne saute jamais.
struct Glissant(f32);

impl Glissant {
    const VITESSE: f32 = 0.0025;

    fn new(depart: f32) -> Self {
        Self(depart)
    }
    fn valeur(&self) -> f32 {
        self.0
    }
    fn vers(&mut self, cible: f32) -> f32 {
        self.0 += Self::VITESSE * (cible - self.0);
        self.0
    }
}

fn fini(x: f32) -> f32 {
    if x.is_finite() { x } else { 0.0 }
}

struct Tampons {
    nue: Vec<f32>,
    transformee: Vec<f32>,
    bruitages: Vec<f32>,
    pour_moi: Vec<f32>,
    phrase_casque: Vec<f32>,
    phrase_jeu: Vec<f32>,
}

impl Tampons {
    fn new() -> Self {
        let vide = || vec![0.0; TAILLE_BLOC];
        Self {
            nue: vide(),
            transformee: vide(),
            bruitages: vide(),
            pour_moi: vide(),
            phrase_casque: vide(),
            phrase_jeu: vide(),
        }
    }
}

pub struct Coeur {
    reception: Reception,
    pub partage: Arc<Partage>,
    nettoyage: Nettoyage,
    temoin: Temoin,
    transformation: Transformation,
    table: Table,
    prise: Prise,
    mixage: Mixage,
    tampons: Tampons,
}

impl Coeur {
    pub fn new(reception: Reception, partage: Arc<Partage>, recette: &Recette) -> Self {
        partage.remettre_a_zero();
        Self {
            reception,
            nettoyage: Nettoyage::new(&partage),
            temoin: Temoin::new(),
            transformation: Transformation::new(recette),
            table: Table::new(),
            prise: Prise::default(),
            mixage: Mixage::new(&partage),
            tampons: Tampons::new(),
            partage,
        }
    }

    /// `micro` : son du micro. `jeu` : ce qui part au jeu. `casque` : ce qu'on entend soi-même.
    /// Les trois ont la même longueur.
    pub fn traiter(&mut self, micro: &[f32], jeu: &mut [f32], casque: &mut [f32]) {
        for ((micro, jeu), casque) in micro
            .chunks(TAILLE_BLOC)
            .zip(jeu.chunks_mut(TAILLE_BLOC))
            .zip(casque.chunks_mut(TAILLE_BLOC))
        {
            self.traiter_bloc(micro, jeu, casque);
        }
    }

    fn traiter_bloc(&mut self, micro: &[f32], jeu: &mut [f32], casque: &mut [f32]) {
        self.suivre_ordres();
        let longueur = micro.len();
        self.partage.recus.fetch_add(longueur as u32, Relaxed);
        let nue = &mut self.tampons.nue[..longueur];
        let transformee = &mut self.tampons.transformee[..longueur];
        let bruitages = &mut self.tampons.bruitages[..longueur];
        let pour_moi = &mut self.tampons.pour_moi[..longueur];
        let phrase_casque = &mut self.tampons.phrase_casque[..longueur];
        let phrase_jeu = &mut self.tampons.phrase_jeu[..longueur];

        let entree = self.nettoyage.traiter(micro, nue, &self.partage);
        self.temoin
            .traiter(nue, phrase_casque, phrase_jeu, &mut self.reception);
        transformee.copy_from_slice(nue);
        self.transformation
            .traiter(transformee, &mut self.reception);
        self.table.traiter(bruitages, pour_moi, &mut self.reception);
        self.prise
            .traiter(micro, transformee, &self.partage, &mut self.reception);
        let sources = Sources {
            nue,
            transformee,
            bruitages,
            pour_moi,
            phrase_casque,
            phrase_jeu,
        };
        let sortie = self.mixage.traiter(&sources, &self.partage, jeu, casque);

        self.partage.noter_niveaux(entree, sortie, longueur);
        self.temoin.publier(&self.partage, &mut self.reception);
        self.table.publier(&self.partage);
    }

    fn suivre_ordres(&mut self) {
        while let Some(ordre) = self.reception.suivant() {
            self.suivre(ordre);
        }
    }

    fn suivre(&mut self, ordre: Ordre) {
        let retour = &mut self.reception;
        match ordre {
            Ordre::Voix(chaine) => self.transformation.changer(chaine, retour),
            Ordre::Regler(recette) => {
                self.transformation.regler(&recette);
                self.temoin.regler(&recette);
                retour.rendre(Rebut::Recette(recette));
            }
            Ordre::Jouer(depart) => self.table.jouer(depart, retour),
            Ordre::Volume { id, volume } => {
                self.table.regler_volume(&id, volume);
                retour.rendre(Rebut::Nom(id));
            }
            Ordre::Arreter(id) => {
                self.table.arreter(&id);
                retour.rendre(Rebut::Nom(id));
            }
            Ordre::ToutArreter => self.table.tout_arreter(),
            Ordre::EnregistrerBruitage(source, reserve) => {
                self.prise.commencer(source, reserve, retour);
            }
            Ordre::FinBruitage => self.prise.finir(),
            Ordre::Enregistrer(reserve) => self.temoin.enregistrer(reserve, retour),
            Ordre::FinEnregistrer => self.temoin.finir_enregistrement(),
            Ordre::JouerPhrase(lecture) => self.temoin.jouer(lecture, retour),
            Ordre::CouperPhrase => self.temoin.couper(retour),
        }
    }
}
