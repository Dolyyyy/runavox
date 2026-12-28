//! Ligne à retard : la mémoire des échos, des salles et des dédoublements.
use crate::unites::Millisecondes;

/// Se souvient du son récent, et le relit à n'importe quelle distance.
pub(super) struct LigneRetard {
    memoire: Box<[f32]>,
    ecriture: usize,
}

impl LigneRetard {
    /// `longueur` en échantillons : le plus grand retard qu'on lui demandera.
    pub fn new(longueur: usize) -> Self {
        Self {
            memoire: vec![0.0; longueur + 3].into_boxed_slice(),
            ecriture: 0,
        }
    }

    pub fn pour(duree: Millisecondes) -> Self {
        Self::new(duree.echantillons() as usize)
    }

    pub fn ecrire(&mut self, x: f32) {
        self.memoire[self.ecriture] = x;
        self.ecriture += 1;
        if self.ecriture == self.memoire.len() {
            self.ecriture = 0;
        }
    }

    /// Son d'il y a `retard` échantillons, entre deux échantillons s'il le faut.
    pub fn lire(&self, retard: f32) -> f32 {
        let retard = retard.clamp(1.0, self.memoire.len() as f32 - 2.0);
        let entier = retard as usize;
        let reste = retard - entier as f32;
        let (a, b) = (self.a(entier), self.a(entier + 1));
        a + reste * (b - a)
    }

    fn a(&self, retard: usize) -> f32 {
        let place = if self.ecriture >= retard {
            self.ecriture - retard
        } else {
            self.ecriture + self.memoire.len() - retard
        };
        self.memoire[place]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relit_ce_qui_a_ete_ecrit() {
        let mut ligne = LigneRetard::new(50);
        for i in 0..500 {
            ligne.ecrire(i as f32);
        }
        assert_eq!(ligne.lire(1.0), 499.0);
        assert_eq!(ligne.lire(50.0), 450.0);
        assert_eq!(ligne.lire(10.5), 489.5);
    }

    #[test]
    fn un_retard_impossible_est_ramene_dans_la_memoire() {
        let mut ligne = LigneRetard::new(10);
        ligne.ecrire(1.0);
        assert!(ligne.lire(-5.0).is_finite());
        assert!(ligne.lire(1e9).is_finite());
    }
}
