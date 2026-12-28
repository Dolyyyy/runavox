//! La voix transformée, et le passage sans clic d'une voix à la suivante.
use super::{
    TAILLE_BLOC,
    liaison::{Rebut, Reception},
};
use crate::{effets::Chaine, noeuds::Recette};

/// La nouvelle voix a besoin de se remplir (50 ms) avant qu'on commence à l'entendre.
const ATTENTE: usize = 2400;
const FONDU: usize = 2400;

struct Passage {
    ancienne: Box<Chaine>,
    avance: usize,
}

pub struct Transformation {
    voix: Box<Chaine>,
    passage: Option<Passage>,
    /// Voix demandée pendant un passage : elle attend son tour, sinon l'ancienne se couperait net.
    suivante: Option<Box<Chaine>>,
    son_ancienne: Vec<f32>,
}

impl Transformation {
    pub fn new(recette: &Recette) -> Self {
        Self {
            voix: Box::new(Chaine::new(recette)),
            passage: None,
            suivante: None,
            son_ancienne: vec![0.0; TAILLE_BLOC],
        }
    }

    pub fn changer(&mut self, chaine: Box<Chaine>, reception: &mut Reception) {
        if self.passage.is_none() {
            self.commencer(chaine);
        } else if let Some(depassee) = self.suivante.replace(chaine) {
            reception.rendre(Rebut::Chaine(depassee));
        }
    }

    fn commencer(&mut self, chaine: Box<Chaine>) {
        self.passage = Some(Passage {
            ancienne: std::mem::replace(&mut self.voix, chaine),
            avance: 0,
        });
    }

    /// Les réglages visent toujours la dernière voix demandée.
    pub fn regler(&mut self, recette: &Recette) {
        self.suivante
            .as_mut()
            .unwrap_or(&mut self.voix)
            .regler(recette);
    }

    pub fn traiter(&mut self, son: &mut [f32], reception: &mut Reception) {
        let Some(passage) = &mut self.passage else {
            self.voix.traiter(son);
            return;
        };
        let ancien = &mut self.son_ancienne[..son.len()];
        ancien.copy_from_slice(son);
        passage.ancienne.traiter(ancien);
        self.voix.traiter(son);
        for (neuf, vieux) in son.iter_mut().zip(ancien) {
            let part = passage.avance.saturating_sub(ATTENTE) as f32 / FONDU as f32;
            *neuf = *vieux + (*neuf - *vieux) * part.min(1.0);
            passage.avance += 1;
        }
        if passage.avance >= ATTENTE + FONDU
            && let Some(fini) = self.passage.take()
        {
            reception.rendre(Rebut::Chaine(fini.ancienne));
            if let Some(chaine) = self.suivante.take() {
                self.commencer(chaine);
            }
        }
    }
}
