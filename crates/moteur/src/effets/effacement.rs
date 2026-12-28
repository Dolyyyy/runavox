//! Ce qui sonne derrière la voix baisse pendant qu'on parle et remonte dans les pauses : on entend
//! le lieu ou l'esprit sans perdre un mot.
use super::suiveur::Suiveur;
use crate::unites::{Decibels, FREQUENCE, Part};

/// Volume de voix auquel l'effacement est à moitié fait.
const PAROLE: f32 = 0.025;
/// En secondes. Une pause entre deux phrases est courte : il faut remonter vite.
const MONTEE: f32 = 0.01;
const DESCENTE: f32 = 0.15;

pub(super) struct Effacement {
    parole: Suiveur,
    /// Baisse quand on parle fort et que le réglage est au bout.
    maximum: Decibels,
}

impl Effacement {
    pub fn new(maximum: Decibels) -> Self {
        Self {
            parole: Suiveur::new(1.0 / (MONTEE * FREQUENCE), 1.0 / (DESCENTE * FREQUENCE)),
            maximum,
        }
    }

    /// Écoute la voix, et donne le facteur à appliquer à ce qui sonne derrière.
    pub fn tic(&mut self, voix: f32, force: Part) -> f32 {
        self.parole.suivre(voix);
        self.baisse(force).gain()
    }

    pub fn baisse(&self, force: Part) -> Decibels {
        let parole = self.parole.niveau;
        Decibels(self.maximum.0 * force.0 * parole / (parole + PAROLE))
    }
}
