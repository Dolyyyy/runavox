//! Monte un son d'une octave en le relisant deux fois plus vite, par morceaux fondus.
use super::{hasard::Hasard, retard::LigneRetard};
use std::f32::consts::TAU;

/// Morceaux longs : courts, on entendrait leur rythme, et le son deviendrait métallique.
const LONGUEUR: usize = 5760;
const LECTURES: usize = 4;
/// Chaque morceau part d'un endroit un peu différent, pour qu'aucun rythme ne s'installe.
const ERRANCE: f32 = 1900.0;

pub(super) struct Octave {
    ligne: LigneRetard,
    /// Âge et décalage de chaque morceau, en échantillons.
    morceaux: [(usize, f32); LECTURES],
    hasard: Hasard,
}

impl Octave {
    pub fn new() -> Self {
        Self {
            ligne: LigneRetard::new(LONGUEUR + ERRANCE as usize + 2),
            morceaux: std::array::from_fn(|i| (i * LONGUEUR / LECTURES, 0.0)),
            hasard: Hasard::new(0x0C7A_BE11),
        }
    }

    pub fn tic(&mut self, x: f32) -> f32 {
        self.ligne.ecrire(x);
        let mut sortie = 0.0;
        for (age, decalage) in &mut self.morceaux {
            let fenetre = 0.5 - 0.5 * (*age as f32 / LONGUEUR as f32 * TAU).cos();
            // Lire deux fois plus vite, c'est rattraper le présent d'un échantillon à chaque fois.
            let retard = (LONGUEUR - *age) as f32 + *decalage + 1.0;
            sortie += self.ligne.lire(retard) * fenetre;
            *age += 1;
            if *age == LONGUEUR {
                *age = 0;
                *decalage = self.hasard.part() * ERRANCE;
            }
        }
        // Quatre morceaux sans rapport entre eux : leurs énergies s'ajoutent, pas leurs volumes.
        sortie * (8.0f32 / (3.0 * LECTURES as f32)).sqrt()
    }
}
