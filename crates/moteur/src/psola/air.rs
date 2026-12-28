//! L'air de la voix : souffle et sifflantes. Il n'a pas de hauteur, alors on ne le découpe pas en
//! périodes. Le répéter d'une période à l'autre le rendait métallique, et le déplacer avec la
//! taille du personnage faisait siffler les petites voix et zozoter les grandes.
use super::anneau::Anneau;
use crate::{effets::Biquad, unites::Hertz};

/// Au-dessus, la voix n'est presque plus que du souffle.
const LIMITE: f32 = 5500.0;

pub(super) struct Air {
    bas: [Biquad; 2],
    haut: [Biquad; 2],
    /// Limite de l'air rendu, en hertz : elle suit le timbre, pour ne laisser ni trou ni bosse.
    limite: f32,
    ligne: Anneau,
}

impl Air {
    pub fn new() -> Self {
        let mut bas = Biquad::default();
        bas.passe_bas(LIMITE);
        let mut haut = Biquad::default();
        haut.passe_haut(LIMITE);
        Self {
            bas: [bas; 2],
            haut: [haut; 2],
            limite: LIMITE,
            ligne: Anneau::new(),
        }
    }

    /// Garde l'air de la voix de côté, et rend le reste.
    pub fn retenir(&mut self, place: usize, x: f32) -> f32 {
        self.ligne.ecrire(place, x);
        self.bas.iter_mut().fold(x, |x, filtre| filtre.tic(x))
    }

    /// `etirement` : facteur appliqué au timbre. À rappeler régulièrement.
    pub fn regler(&mut self, etirement: f32) {
        let visee = (LIMITE * etirement).clamp(3500.0, 9000.0);
        if (visee / self.limite - 1.0).abs() > 0.002 {
            self.limite += 0.05 * (visee - self.limite);
            for filtre in &mut self.haut {
                filtre.passe_haut(Hertz(self.limite));
            }
        }
    }

    /// L'air entré à cette place.
    pub fn rendre(&mut self, place: usize) -> f32 {
        let x = self.ligne.a(place);
        self.haut.iter_mut().fold(x, |x, filtre| filtre.tic(x))
    }

    /// La voix telle qu'elle est entrée.
    pub fn intacte(&self, place: usize) -> f32 {
        self.ligne.a(place)
    }
}
