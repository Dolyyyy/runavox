//! Valeur qui va en ligne droite d'un calcul au suivant, quand on ne calcule pas à chaque
//! échantillon : un retard qui saute s'entend comme un clic.

#[derive(Clone, Copy, Debug)]
pub(super) struct Rampe {
    valeur: f32,
    pas: f32,
}

impl Rampe {
    pub fn new(valeur: f32) -> Self {
        Self { valeur, pas: 0.0 }
    }

    /// Vise une valeur, à atteindre dans `longueur` échantillons.
    pub fn viser(&mut self, cible: f32, longueur: usize) {
        self.pas = (cible - self.valeur) / longueur as f32;
    }

    pub fn tic(&mut self) -> f32 {
        self.valeur += self.pas;
        self.valeur
    }
}
