//! Le fil tendu entre l'appli et le fil audio : les ordres partent dans un sens, ce qui ne sert
//! plus revient dans l'autre. Le fil audio n'a ainsi jamais de mémoire à libérer lui-même.
use super::{
    bruitages::{Depart, Lecture as Bruitage},
    prise::Source,
};
use crate::{effets::Chaine, noeuds::Recette, phrase};
use ringbuf::{HeapCons, HeapProd, HeapRb, traits::*};

/// Bien plus que ce qu'on peut cliquer entre deux passages du fil audio.
const PLACES: usize = 256;

pub enum Ordre {
    /// Nouvelle chaîne, prête à jouer : on fond l'ancienne dedans.
    Voix(Box<Chaine>),
    /// Même chaîne, réglages changés en direct.
    Regler(Recette),
    Jouer(Depart),
    Volume {
        id: String,
        volume: f32,
    },
    Arreter(String),
    ToutArreter,
    /// Commence à enregistrer un bruitage dans cette réserve, prête d'avance.
    EnregistrerBruitage(Source, Vec<f32>),
    /// Arrête l'enregistrement et rend le bruitage dans `Partage::prise_faite`.
    FinBruitage,
    /// Commence à enregistrer la phrase témoin dans cette réserve, prête d'avance.
    Enregistrer(Vec<f32>),
    /// Arrête l'enregistrement et rend la phrase dans `Partage::phrase_dite`.
    FinEnregistrer,
    JouerPhrase(Box<phrase::Lecture>),
    CouperPhrase,
}

/// Ce que le fil audio a fini d'utiliser.
#[expect(
    dead_code,
    reason = "gardé seulement pour être libéré hors du fil audio"
)]
pub enum Rebut {
    Chaine(Box<Chaine>),
    Recette(Recette),
    Bruitage(Bruitage),
    Nom(String),
    Phrase(Box<phrase::Lecture>),
    Enregistrement(Vec<f32>),
}

/// Côté appli.
pub struct Commande {
    ordres: HeapProd<Ordre>,
    rebuts: HeapCons<Rebut>,
}

impl Commande {
    /// Si le fil audio est arrêté et que la file est pleine, l'ordre est abandonné.
    pub fn envoyer(&mut self, ordre: Ordre) {
        self.vider_rebuts();
        let _ = self.ordres.try_push(ordre);
    }

    /// Libère ce que le fil audio a rendu. À appeler de temps en temps.
    pub fn vider_rebuts(&mut self) {
        self.rebuts.clear();
    }
}

/// Côté fil audio.
pub struct Reception {
    ordres: HeapCons<Ordre>,
    rebuts: HeapProd<Rebut>,
}

impl Reception {
    pub(super) fn suivant(&mut self) -> Option<Ordre> {
        self.ordres.try_pop()
    }

    /// Rend un objet à l'appli. File pleine, il est libéré ici : mieux vaut un petit retard
    /// qu'une mémoire qui grossit sans fin.
    pub(super) fn rendre(&mut self, rebut: Rebut) {
        drop(self.rebuts.try_push(rebut));
    }
}

pub fn liaison() -> (Commande, Reception) {
    let (envoi, ordres) = HeapRb::new(PLACES).split();
    let (rebuts, retour) = HeapRb::new(PLACES).split();
    (
        Commande {
            ordres: envoi,
            rebuts: retour,
        },
        Reception { ordres, rebuts },
    )
}
