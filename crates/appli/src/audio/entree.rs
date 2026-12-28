//! Reçoit le micro, à n'importe quelle fréquence, et nourrit les deux sorties.
use super::horloge::Relecteur;
use crate::coeur::{Coeur, TAILLE_BLOC};
use ringbuf::{HeapProd, traits::*};
use runavox_moteur::unites::{FREQUENCE, Hertz};
use std::{sync::atomic::Ordering::Relaxed, time::Instant};

pub struct Entree {
    coeur: Coeur,
    relecteur: Relecteur,
    /// Échantillons du micro pour chaque échantillon du moteur.
    pas: f64,
    /// Son du micro converti, en attente de traitement. Ne dépasse jamais `TAILLE_BLOC`.
    attente: Vec<f32>,
    jeu: Vec<f32>,
    casque: Vec<f32>,
    vers_jeu: HeapProd<f32>,
    vers_casque: HeapProd<f32>,
}

impl Entree {
    pub(super) fn new(
        coeur: Coeur,
        frequence: Hertz,
        vers_jeu: HeapProd<f32>,
        vers_casque: HeapProd<f32>,
    ) -> Self {
        Self {
            coeur,
            relecteur: Relecteur::new(),
            pas: f64::from(frequence.pas()),
            attente: Vec::with_capacity(TAILLE_BLOC),
            jeu: vec![0.0; TAILLE_BLOC],
            casque: vec![0.0; TAILLE_BLOC],
            vers_jeu,
            vers_casque,
        }
    }

    pub fn recevoir(&mut self, micro: impl Iterator<Item = f32>) {
        let debut = Instant::now();
        let mut total = 0;
        for x in micro {
            // Un micro très lent peut donner plusieurs échantillons d'un coup : on garde de la place.
            if self.attente.len() + self.surplus() > TAILLE_BLOC {
                total += self.traiter();
            }
            let attente = &mut self.attente;
            self.relecteur.verser(self.pas, x, |x| attente.push(x));
        }
        total += self.traiter();
        if total > 0 {
            let duree = total as f32 / FREQUENCE;
            let charge = debut.elapsed().as_secs_f32() / duree;
            self.coeur
                .partage
                .charge
                .store((charge * 1000.0) as u32, Relaxed);
        }
    }

    /// Le plus d'échantillons qu'un seul du micro puisse donner.
    fn surplus(&self) -> usize {
        (1.0 / self.pas).ceil() as usize + 1
    }

    fn traiter(&mut self) -> usize {
        let longueur = self.attente.len();
        let (jeu, casque) = (&mut self.jeu[..longueur], &mut self.casque[..longueur]);
        self.coeur.traiter(&self.attente, jeu, casque);
        self.vers_jeu.push_slice(jeu);
        self.vers_casque.push_slice(casque);
        self.attente.clear();
        longueur
    }
}
