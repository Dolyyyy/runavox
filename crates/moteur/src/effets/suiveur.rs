//! Suivi du volume d'un son.

/// Volume lissé : monte à une vitesse, redescend à une autre. Les vitesses sont la part du chemin
/// faite à chaque échantillon.
#[derive(Clone, Copy, Debug)]
pub(super) struct Suiveur {
    pub niveau: f32,
    montee: f32,
    descente: f32,
}

impl Suiveur {
    pub fn new(montee: f32, descente: f32) -> Self {
        Self {
            niveau: 0.0,
            montee,
            descente,
        }
    }

    /// Même vitesse dans les deux sens : une moyenne.
    pub fn moyenne(vitesse: f32) -> Self {
        Self::new(vitesse, vitesse)
    }

    pub fn depuis(self, niveau: f32) -> Self {
        Self { niveau, ..self }
    }

    pub fn suivre(&mut self, x: f32) -> f32 {
        let volume = x.abs();
        let vitesse = if volume > self.niveau {
            self.montee
        } else {
            self.descente
        };
        self.niveau += (volume - self.niveau) * vitesse;
        self.niveau
    }
}
