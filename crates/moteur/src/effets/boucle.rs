//! Lecture en boucle d'un enregistrement, plus ou moins vite.
use crate::{sons::Echantillon, unites::Part};

pub(super) struct Boucle {
    son: Echantillon,
    position: f64,
}

impl Boucle {
    pub fn new(son: Echantillon) -> Self {
        Self { son, position: 0.0 }
    }

    /// Trop court pour être joué : l'enregistrement manque.
    pub fn est_vide(&self) -> bool {
        self.son.len() < 4
    }

    /// Va à une place de l'enregistrement, de 0 (début) à 1 (fin).
    pub fn aller_a(&mut self, part: Part) {
        self.position = part.0 as f64 * (self.son.len() as f64 - 4.0);
    }

    /// Échantillon suivant ; `vitesse` à 2 monte le son d'une octave.
    pub fn tic(&mut self, vitesse: f64) -> f32 {
        let longueur = self.son.len();
        let entier = self.position as usize;
        let reste = (self.position - entier as f64) as f32;
        let (a, b) = (
            self.son[entier % longueur],
            self.son[(entier + 1) % longueur],
        );
        self.position += vitesse;
        if self.position >= longueur as f64 {
            self.position -= longueur as f64;
        }
        a + reste * (b - a)
    }
}
