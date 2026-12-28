//! La phrase témoin côté fil audio : l'enregistrer, puis la faire entendre.
use super::{
    TAILLE_BLOC,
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
    enregistrement: Option<Vec<f32>>,
    /// Phrase finie que l'appli n'a pas encore pu prendre.
    a_rendre: Option<Vec<f32>>,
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
            enregistrement: None,
            a_rendre: None,
            lecture: None,
            sortantes: Vec::with_capacity(SORTANTES_MAX),
            brouillon: Vec::with_capacity(TAILLE_BLOC),
        }
    }

    pub fn enregistrer(&mut self, reserve: Vec<f32>, reception: &mut Reception) {
        self.couper(reception);
        if let Some(abandonnee) = self.enregistrement.replace(reserve) {
            reception.rendre(Rebut::Enregistrement(abandonnee));
        }
    }

    pub fn finir_enregistrement(&mut self) {
        if let Some(phrase) = self.enregistrement.take() {
            self.a_rendre = Some(phrase);
        }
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
        self.ecouter(nue);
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

    fn ecouter(&mut self, nue: &[f32]) {
        let Some(phrase) = &mut self.enregistrement else {
            return;
        };
        // La réserve ne doit jamais grandir ici.
        let limite = DUREE_MAX.min(phrase.capacity());
        let reste = limite - phrase.len();
        phrase.extend_from_slice(&nue[..nue.len().min(reste)]);
        if phrase.len() >= limite {
            self.finir_enregistrement();
        }
    }

    /// Donne la phrase finie à l'appli et dit à l'écran où on en est.
    pub fn publier(&mut self, partage: &Partage, reception: &mut Reception) {
        if self.a_rendre.is_some()
            && let Ok(mut place) = partage.phrase_dite.try_lock()
            && let Some(oubliee) = std::mem::replace(&mut *place, self.a_rendre.take())
        {
            reception.rendre(Rebut::Enregistrement(oubliee));
        }
        let (etape, position) = match (&self.enregistrement, &self.lecture) {
            (Some(phrase), _) => (Etape::Enregistre, phrase.len()),
            (None, Some(lecture)) => (Etape::Joue, lecture.position()),
            (None, None) => (Etape::Repos, 0),
        };
        partage.phrase_etape.store(etape as u32, Relaxed);
        partage.phrase_position.store(position as u32, Relaxed);
    }
}
