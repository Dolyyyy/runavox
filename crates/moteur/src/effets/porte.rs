//! Coupe le souffle du micro quand on ne parle pas.
use crate::unites::Decibels;

/// La porte reste ouverte 200 ms après le dernier son, pour ne pas manger les fins de mots.
const TENUE: u32 = 9600;
/// Vitesse à laquelle la porte apprend le décalage continu du micro. Il n'est pas un son : compté
/// comme tel, il la garderait toujours ouverte.
const APPRENTISSAGE: f32 = 0.0005;

#[derive(Clone, Copy, Debug, Default)]
pub struct Porte {
    decalage: f32,
    volume: f32,
    ouverture: f32,
    tenue: u32,
}

impl Porte {
    /// Fermée.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn tic(&mut self, x: f32, seuil: impl Into<Decibels>) -> f32 {
        self.decalage += APPRENTISSAGE * (x - self.decalage);
        self.volume = (x - self.decalage).abs().max(self.volume * 0.9995);
        self.tenue = if self.volume > seuil.into().gain() {
            TENUE
        } else {
            self.tenue.saturating_sub(1)
        };
        let (visee, vitesse) = if self.tenue > 0 {
            (1.0, 0.01)
        } else {
            (0.0, 0.0006)
        };
        self.ouverture += (visee - self.ouverture) * vitesse;
        x * self.ouverture
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Passe un signal d'une seconde et rend le volume de sortie à la fin, en part de l'entrée.
    fn reste(porte: &mut Porte, amplitude: f32) -> f32 {
        let mut sortie = 0.0;
        for i in 0..48_000 {
            let signe = if i % 100 < 50 { 1.0 } else { -1.0 };
            sortie = porte.tic(amplitude * signe, -50.0);
        }
        sortie.abs() / amplitude
    }

    #[test]
    fn la_porte_s_ouvre_pour_la_voix_et_se_ferme_sur_le_souffle() {
        let mut porte = Porte::new();
        assert!(reste(&mut porte, 0.001) < 0.01);
        assert!(reste(&mut porte, 0.1) > 0.99);
        assert!(reste(&mut porte, 0.001) < 0.01);
    }

    #[test]
    fn un_micro_decale_ne_garde_pas_la_porte_ouverte() {
        let mut porte = Porte::new();
        let sortie = (0..96_000).map(|_| porte.tic(0.1, -50.0)).last();
        assert!(sortie.unwrap().abs() < 1e-3, "{sortie:?}");
    }

    #[test]
    fn la_porte_garde_les_fins_de_mots() {
        let mut porte = Porte::new();
        reste(&mut porte, 0.1);
        let apres_150_ms = (0..7200).map(|_| porte.tic(0.001, -50.0)).last();
        assert!(apres_150_ms.unwrap() > 0.00099);
    }
}
