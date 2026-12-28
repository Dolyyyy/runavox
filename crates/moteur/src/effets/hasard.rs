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
