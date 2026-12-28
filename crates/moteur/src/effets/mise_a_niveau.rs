//! Remonte un micro trop faible, pour que tout le monde parte du même volume.
use crate::unites::{Decibels, FREQUENCE, Part};

/// On mesure par tranches de 10 ms.
const TRANCHE: u32 = (FREQUENCE / 100.0) as u32;
/// Volume habituel des syllabes dans un micro bien réglé.
const VOLUME_NORMAL: Decibels = Decibels(-23.0);
/// Au-delà, on remonterait surtout le souffle du micro.
const REMONTEE_MAX: Decibels = Decibels(20.0);
/// Plus bas que ça, ce n'est pas quelqu'un qui parle dans son micro.
const PLANCHER: Decibels = Decibels(-58.0);
/// Une syllabe seule ne dit rien du volume d'une personne.
const TRANCHES_MIN: u32 = 15;
/// La moyenne porte sur les trois dernières secondes de parole : on garde ainsi les nuances.
const TRANCHES_MAX: u32 = 300;
/// Monter doucement ne s'entend pas ; un cri, lui, doit être rattrapé tout de suite.
const VITESSE_MONTEE: f32 = 0.000_05;
const VITESSE_DESCENTE: f32 = 0.000_4;

#[derive(Clone, Copy, Debug)]
pub struct MiseANiveau {
    somme: f32,
    compte: u32,
    /// Volume habituel de la parole, et sur combien de tranches. La moyenne se fait en décibels :
    /// un seul cri ne fait pas oublier comment la personne parle d'ordinaire.
    parole: Decibels,
    tranches: u32,
    gain: f32,
}

impl Default for MiseANiveau {
    fn default() -> Self {
        Self::new()
    }
}

impl MiseANiveau {
    #[must_use]
    pub fn new() -> Self {
        Self {
            somme: 0.0,
            compte: 0,
            parole: Decibels(0.0),
            tranches: 0,
            gain: 1.0,
        }
    }

    /// `parle` : quelqu'un parle en ce moment. Un ventilateur ne doit pas compter.
    /// `volume` : ce que la personne a demandé ; à la moitié, on vise la moitié.
    pub fn tic(&mut self, x: f32, parle: bool, volume: Part) -> f32 {
        let borne = x.clamp(-1.0, 1.0);
        self.somme += borne * borne;
        self.compte += 1;
        if self.compte >= TRANCHE {
            self.mesurer(parle);
        }
        let visee = self.remontee(volume);
        self.rejoindre(visee);
        x * self.gain
    }

    /// Revient doucement au volume d'origine.
    pub fn repos(&mut self, x: f32) -> f32 {
        self.somme = 0.0;
        self.compte = 0;
        self.rejoindre(1.0);
        x * self.gain
    }

    fn mesurer(&mut self, parle: bool) {
        let volume = Decibels::depuis_gain((self.somme / self.compte as f32).sqrt());
        self.somme = 0.0;
        self.compte = 0;
        if parle && volume > PLANCHER {
            self.tranches = (self.tranches + 1).min(TRANCHES_MAX);
            self.parole.0 += (volume.0 - self.parole.0) / self.tranches as f32;
        }
    }

    /// Seulement vers le haut : qui parle fort le fait exprès.
    fn remontee(&self, volume: Part) -> f32 {
        if self.tranches < TRANCHES_MIN {
            return 1.0;
        }
        let visee = VOLUME_NORMAL.gain() * volume.0;
        (visee / self.parole.gain()).clamp(1.0, REMONTEE_MAX.gain())
    }

    fn rejoindre(&mut self, visee: f32) {
        let vitesse = if visee > self.gain {
            VITESSE_MONTEE
        } else {
            VITESSE_DESCENTE
        };
        self.gain += vitesse * (visee - self.gain);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECONDE: usize = FREQUENCE as usize;

    /// Une note au volume moyen donné ; rend le volume moyen de sortie, à la fin.
    fn passer(
        mise: &mut MiseANiveau,
        volume: Decibels,
        parle: bool,
        reglage: Part,
        secondes: usize,
    ) -> Decibels {
        let crete = volume.gain() * std::f32::consts::SQRT_2;
        let sortie: Vec<f32> = (0..SECONDE * secondes)
            .map(|i| {
                let phase = std::f32::consts::TAU * 200.0 * (i % SECONDE) as f32 / FREQUENCE;
                mise.tic(crete * phase.sin(), parle, reglage)
            })
            .collect();
        let fin = &sortie[sortie.len() - SECONDE / 10..];
        let puissance = fin.iter().map(|x| x * x).sum::<f32>() / fin.len() as f32;
        Decibels::depuis_gain(puissance.sqrt())
    }

    fn proche(obtenu: Decibels, voulu: f32) {
        assert!((obtenu.0 - voulu).abs() < 1.0, "{obtenu:?} pour {voulu}");
    }

    #[test]
    fn un_micro_faible_est_remonte_au_volume_normal() {
        for volume in [-28.0, -34.0, -40.0] {
            let mut mise = MiseANiveau::new();
            let sortie = passer(&mut mise, Decibels(volume), true, Part(1.0), 4);
            proche(sortie, VOLUME_NORMAL.0);
        }
    }

    #[test]
    fn un_micro_bien_regle_n_est_pas_touche() {
        for volume in [-18.0, -10.0] {
            let mut mise = MiseANiveau::new();
            let sortie = passer(&mut mise, Decibels(volume), true, Part(1.0), 2);
            proche(sortie, volume);
        }
    }

    #[test]
    fn le_bruit_sans_parole_n_est_pas_remonte() {
        let mut mise = MiseANiveau::new();
        let sortie = passer(&mut mise, Decibels(-40.0), false, Part(1.0), 4);
        proche(sortie, -40.0);
    }

    #[test]
    fn la_remontee_a_une_limite() {
        let mut mise = MiseANiveau::new();
        let sortie = passer(&mut mise, Decibels(-50.0), true, Part(1.0), 5);
        proche(sortie, -50.0 + REMONTEE_MAX.0);
    }

    #[test]
    fn le_volume_demande_est_respecte() {
        let mut mise = MiseANiveau::new();
        let sortie = passer(&mut mise, Decibels(-36.0), true, Part(0.5), 4);
        proche(sortie, VOLUME_NORMAL.0 - 6.0);
    }

    #[test]
    fn eteinte_elle_rend_la_voix_telle_quelle() {
        let mut mise = MiseANiveau::new();
        passer(&mut mise, Decibels(-36.0), true, Part(1.0), 4);
        let rendu = (0..SECONDE).map(|_| mise.repos(0.1)).last();
        assert!((rendu.unwrap() - 0.1).abs() < 1e-3, "{rendu:?}");
    }

    #[test]
    fn apres_un_cri_la_voix_revient_vite() {
        let mut mise = MiseANiveau::new();
        for _ in 0..SECONDE {
            mise.tic(f32::MAX, true, Part(1.0));
        }
        let sortie = passer(&mut mise, Decibels(-32.0), true, Part(1.0), 10);
        proche(sortie, VOLUME_NORMAL.0);
    }
}
