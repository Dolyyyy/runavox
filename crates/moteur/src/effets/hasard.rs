//! Hasard bon marché et reproductible : deux rendus de la même voix se comparent.

/// Générateur xorshift, assez bon pour du bruit et sans allocation.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Hasard(u32);

impl Hasard {
    /// `graine` ne doit pas être nulle.
    pub fn new(graine: u32) -> Self {
        debug_assert!(graine != 0);
        Self(graine)
    }

    /// Nombre au hasard entre 0 et 1.
    pub fn part(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32
    }

    /// Nombre au hasard entre -1 et 1 : du bruit blanc.
    pub fn bruit(&mut self) -> f32 {
        self.part() * 2.0 - 1.0
    }

    /// Vrai `par_seconde` fois par seconde en moyenne, si on demande à chaque échantillon.
    pub fn arrive(&mut self, par_seconde: f32) -> bool {
        self.part() < par_seconde / crate::unites::FREQUENCE
    }
}

/// Va-et-vient imprévisible et sans à-coup, entre -1 et 1. Une oscillation régulière s'entend comme
/// une machine ; une gorge, elle, hésite.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Derive {
    hasard: Hasard,
    depart: f32,
    arrivee: f32,
    /// Chemin fait entre les deux, de 0 à 1.
    avancee: f32,
}

impl Derive {
    pub fn new(graine: u32) -> Self {
        let mut hasard = Hasard::new(graine);
        Self {
            depart: hasard.bruit(),
            arrivee: hasard.bruit(),
            avancee: hasard.part(),
            hasard,
        }
    }

    /// Avance de `pas`, compté en changements de direction, et donne la valeur en cours.
    pub fn avancer(&mut self, pas: f32) -> f32 {
        self.avancee += pas;
        if self.avancee >= 1.0 {
            self.avancee = self.avancee.fract();
            self.depart = self.arrivee;
            self.arrivee = self.hasard.bruit();
        }
        self.valeur()
    }

    pub fn valeur(&self) -> f32 {
        let a = self.avancee;
        // Pente nulle aux deux bouts : aucun angle quand la direction change.
        self.depart + (self.arrivee - self.depart) * a * a * (3.0 - 2.0 * a)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_hasard_couvre_son_intervalle() {
        let mut hasard = Hasard::new(7);
        let tirages: Vec<f32> = (0..10_000).map(|_| hasard.part()).collect();
        assert!(tirages.iter().all(|t| (0.0..=1.0).contains(t)));
        let moyenne = tirages.iter().sum::<f32>() / 10_000.0;
        assert!((moyenne - 0.5).abs() < 0.02, "{moyenne}");
    }

    #[test]
    fn la_derive_bouge_sans_saut() {
        let mut derive = Derive::new(5);
        let suite: Vec<f32> = (0..5000).map(|_| derive.avancer(0.01)).collect();
        assert!(suite.iter().all(|v| v.abs() <= 1.0));
        assert!(suite.windows(2).all(|w| (w[1] - w[0]).abs() < 0.035));
        let etendue = suite.iter().fold(0f32, |m, v| m.max(v.abs()));
        assert!(etendue > 0.6, "{etendue}");
    }
}
