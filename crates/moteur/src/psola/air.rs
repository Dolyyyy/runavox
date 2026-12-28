//! L'air de la voix : souffle et sifflantes. Il n'a pas de hauteur, alors on ne le découpe pas en
//! périodes. Le répéter d'une période à l'autre le rendait métallique, et le déplacer avec la
//! taille du personnage faisait siffler les petites voix et zozoter les grandes.
//!
//! Une voix chantée ou claire a pourtant de vraies harmoniques jusque-là. Laissées à l'ancienne note
//! au-dessus d'une voix qui en a changé, elles sonnent faux, comme du métal : celles-là suivent la
//! gorge. On les reconnaît à ce qu'elles se répètent d'une période à l'autre.
use super::anneau::Anneau;
use crate::{effets::Biquad, unites::Hertz};

/// Au-dessus, la voix n'est presque plus que du souffle.
const LIMITE: f32 = 5500.0;
/// Chemin fait à chaque échantillon vers la part d'air voulue : 5 ms environ.
const FONDU: f32 = 0.004;

pub(super) struct Air {
    bas: [Biquad; 2],
    haut: [Biquad; 2],
    /// Garde les aigus de la voix pour la gorge, au-dessus de la limite de départ.
    tri: [Biquad; 2],
    aigus: Anneau,
    /// Part de l'air rendu telle quelle ; le reste passe par la gorge.
    part: f32,
    part_visee: f32,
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
            tri: [haut; 2],
            aigus: Anneau::new(),
            part: 1.0,
            part_visee: 1.0,
            limite: LIMITE,
            ligne: Anneau::new(),
        }
    }

    /// Garde l'air de la voix de côté, et rend le reste.
    pub fn retenir(&mut self, place: usize, x: f32) -> f32 {
        self.ligne.ecrire(place, x);
        let aigu = self.tri.iter_mut().fold(x, |x, filtre| filtre.tic(x));
        self.aigus.ecrire(place, aigu);
        self.bas.iter_mut().fold(x, |x, filtre| filtre.tic(x))
    }

    /// Les aigus mis de côté, que la gorge reprend quand ils ont une note.
    pub fn aigus(&self) -> &Anneau {
        &self.aigus
    }

    /// `etirement` : facteur appliqué au timbre. `chantant` : part des aigus reprise par la gorge. À
    /// rappeler régulièrement.
    pub fn regler(&mut self, etirement: f32, chantant: f32) {
        // Deux moitiés qui n'ont rien en commun s'ajoutent en énergie, pas en hauteur d'onde.
        self.part_visee = (1.0 - chantant * chantant).max(0.0).sqrt();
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
        self.part += FONDU * (self.part_visee - self.part);
        let x = self.ligne.a(place);
        self.part * self.haut.iter_mut().fold(x, |x, filtre| filtre.tic(x))
    }

    /// La voix telle qu'elle est entrée.
    pub fn intacte(&self, place: usize) -> f32 {
        self.ligne.a(place)
    }
}
