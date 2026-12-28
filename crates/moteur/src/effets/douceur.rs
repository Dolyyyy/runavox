//! Retient les « s », « t » et « k » avant de les envoyer dans un lieu ou à un esprit. Dans la voix
//! ils portent les mots ; répétés des centaines de fois, ils font un bruit de tôle.
use super::{filtre::Biquad, suiveur::Suiveur};
use crate::unites::{FREQUENCE, Hertz, Part};

const AIGUS: Hertz = Hertz(3000.0);
/// En dessous, il n'y a que le souffle du micro : inutile de le retenir.
const PLANCHER: f32 = 2e-4;

pub(super) struct Douceur {
    aigus: Biquad,
    /// Volume de la voix. Il retombe lentement : un « s » arrive souvent juste après une voyelle.
    voix: Suiveur,
    sifflement: Suiveur,
    /// Aigus permis, par rapport au volume de la voix. Une voyelle claire en a 0,15 environ.
    permis: Part,
}

impl Douceur {
    pub fn new(permis: Part) -> Self {
        let mut aigus = Biquad::default();
        aigus.passe_haut(AIGUS);
        let par_seconde = |secondes: f32| 1.0 / (secondes * FREQUENCE);
        Self {
            aigus,
            voix: Suiveur::new(par_seconde(0.015), par_seconde(0.4)),
            sifflement: Suiveur::new(par_seconde(0.0008), par_seconde(0.03)),
            permis,
        }
    }

    pub fn tic(&mut self, x: f32) -> f32 {
        let aigus = self.aigus.tic(x);
        let voix = self.voix.suivre(x - aigus);
        let sifflement = self.sifflement.suivre(aigus);
        let permis = self.permis.0 * voix + PLANCHER;
        if sifflement <= permis {
            return x;
        }
        x - aigus * (1.0 - permis / sifflement)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::effets::{
        hasard::Hasard,
        tests::{echantillons, note, volume},
    };

    #[test]
    fn retient_un_s_mais_pas_une_voyelle() {
        let mut douceur = Douceur::new(Part(0.16));
        let voyelle = note(300.0, 0.5);
        let mut hasard = Hasard::new(4);
        let mut bruit = Biquad::default();
        bruit.passe_haut(5000.0);
        let sifflante: Vec<f32> = (0..echantillons(0.15))
            .map(|_| bruit.tic(hasard.bruit() * 0.5))
            .collect();
        let apres = |son: &[f32], douceur: &mut Douceur| {
            let sortie: Vec<f32> = son.iter().map(|x| douceur.tic(*x)).collect();
            volume(&sortie[480..]) - volume(&son[480..])
        };
        let perte_voyelle = apres(&voyelle, &mut douceur);
        assert!(perte_voyelle.abs() < 0.5, "{perte_voyelle}");
        let perte_sifflante = apres(&sifflante, &mut douceur);
        assert!(perte_sifflante < -8.0, "{perte_sifflante}");
    }
}
