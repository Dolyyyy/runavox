//! Garder ce que le micro entend, sans que le fil audio réserve de la mémoire.
use super::liaison::{Rebut, Reception};
use std::sync::Mutex;

#[derive(Default)]
pub struct Dictaphone {
    en_cours: Option<Vec<f32>>,
    /// Enregistrement fini que l'appli n'a pas encore pu prendre.
    a_rendre: Option<Vec<f32>>,
}

impl Dictaphone {
    /// `reserve` a déjà toute la place voulue.
    pub fn commencer(&mut self, reserve: Vec<f32>, reception: &mut Reception) {
        if let Some(abandonne) = self.en_cours.replace(reserve) {
            reception.rendre(Rebut::Enregistrement(abandonne));
        }
    }

    pub fn finir(&mut self) {
        if let Some(fini) = self.en_cours.take() {
            self.a_rendre = Some(fini);
        }
    }

    /// Échantillons gardés jusqu'ici, tant que l'enregistrement tourne.
    pub fn position(&self) -> Option<usize> {
        self.en_cours.as_ref().map(Vec::len)
    }

    /// S'arrête tout seul à `duree_max` échantillons.
    pub fn ecouter(&mut self, son: &[f32], duree_max: usize) {
        let Some(garde) = &mut self.en_cours else {
            return;
        };
        // La réserve ne doit jamais grandir ici.
        let limite = duree_max.min(garde.capacity());
        let reste = limite - garde.len();
        garde.extend_from_slice(&son[..son.len().min(reste)]);
        if garde.len() >= limite {
            self.finir();
        }
    }

    /// Dépose l'enregistrement fini là où l'appli viendra le prendre.
    pub fn publier(&mut self, place: &Mutex<Option<Vec<f32>>>, reception: &mut Reception) {
        if self.a_rendre.is_some()
            && let Ok(mut place) = place.try_lock()
            && let Some(oublie) = std::mem::replace(&mut *place, self.a_rendre.take())
        {
            reception.rendre(Rebut::Enregistrement(oublie));
        }
    }
}
