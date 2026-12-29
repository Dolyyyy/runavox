//! La phrase témoin côté fil audio : l'enregistrer, puis la faire entendre.
use super::{
    TAILLE_BLOC,
    dictaphone::Dictaphone,
    liaison::{Rebut, Reception},
    partage::Partage,
};
use crate::{
    noeuds::Recette,
    phrase::{DUREE_MAX, Etape, Lecture},
};
use std::sync::atomic::Ordering::Relaxed;

/// Lectures coupées qui finissent leur fondu de 20 ms.
const SORTANTES_MAX: usize = 4;

pub struct Temoin {
    dictaphone: Dictaphone,
    lecture: Option<Box<Lecture>>,
    #[expect(
        clippy::vec_box,
        reason = "sortir une lecture de sa boîte libérerait de la mémoire dans le fil audio"
    )]
    sortantes: Vec<Box<Lecture>>,
    brouillon: Vec<f32>,
}

impl Temoin {
    pub fn new() -> Self {
        Self {
            dictaphone: Dictaphone::default(),
            lecture: None,
            sortantes: Vec::with_capacity(SORTANTES_MAX),
            brouillon: Vec::with_capacity(TAILLE_BLOC),
        }
    }

    pub fn enregistrer(&mut self, reserve: Vec<f32>, reception: &mut Reception) {
        self.couper(reception);
        self.dictaphone.commencer(reserve, reception);
    }

    pub fn finir_enregistrement(&mut self) {
        self.dictaphone.finir();
    }

    pub fn jouer(&mut self, lecture: Box<Lecture>, reception: &mut Reception) {
        self.couper(reception);
        self.lecture = Some(lecture);
    }

    pub fn couper(&mut self, reception: &mut Reception) {
        let Some(mut lecture) = self.lecture.take() else {
            return;
        };
        lecture.couper();
        if self.sortantes.len() == SORTANTES_MAX {
            reception.rendre(Rebut::Phrase(self.sortantes.remove(0)));
        }
        self.sortantes.push(lecture);
    }

    pub fn regler(&mut self, recette: &Recette) {
        if let Some(lecture) = &mut self.lecture {
            lecture.regler(recette);
        }
    }

    /// Enregistre la voix nue si besoin, et écrit ce que la phrase fait entendre dans le casque
    /// ou en jeu.
    pub fn traiter(
        &mut self,
        nue: &[f32],
        casque: &mut [f32],
        jeu: &mut [f32],
        reception: &mut Reception,
    ) {
        self.dictaphone.ecouter(nue, DUREE_MAX);
        casque.fill(0.0);
        jeu.fill(0.0);
        let mut faire_jouer = |lecture: &mut Lecture| {
            let sortie = if lecture.en_jeu {
                &mut *jeu
            } else {
                &mut *casque
            };
            lecture.jouer(sortie, &mut self.brouillon)
        };
        if let Some(lecture) = &mut self.lecture
            && !faire_jouer(lecture)
            && let Some(finie) = self.lecture.take()
        {
            reception.rendre(Rebut::Phrase(finie));
        }
        let mut rang = 0;
        while rang < self.sortantes.len() {
            if faire_jouer(&mut self.sortantes[rang]) {
                rang += 1;
            } else {
                reception.rendre(Rebut::Phrase(self.sortantes.remove(rang)));
            }
        }
    }

    /// Donne la phrase finie à l'appli et dit à l'écran où on en est.
    pub fn publier(&mut self, partage: &Partage, reception: &mut Reception) {
        self.dictaphone.publier(&partage.phrase_dite, reception);
        let (etape, position) = match (self.dictaphone.position(), &self.lecture) {
            (Some(position), _) => (Etape::Enregistre, position),
            (None, Some(lecture)) => (Etape::Joue, lecture.position()),
            (None, None) => (Etape::Repos, 0),
        };
        partage.phrase_etape.store(etape as u32, Relaxed);
        partage.phrase_position.store(position as u32, Relaxed);
    }
}
