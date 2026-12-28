//! Annuler et refaire, dans le Labo.
use crate::noeuds::Recette;

#[derive(Default)]
pub struct Historique {
    passe: Vec<Recette>,
    futur: Vec<Recette>,
    /// Heure du dernier changement, en secondes.
    dernier: f64,
}

impl Historique {
    const PROFONDEUR: usize = 60;
    /// Des changements plus rapprochés que ça sont un seul geste, donc un seul pas.
    const PAUSE: f64 = 0.7;

    pub fn noter(&mut self, avant: &Recette, apres: &Recette, heure: f64) {
        if !avant.meme_forme(apres) || heure - self.dernier > Self::PAUSE {
            self.passe.push(avant.clone());
            if self.passe.len() > Self::PROFONDEUR {
                self.passe.remove(0);
            }
            self.futur.clear();
        }
        self.dernier = heure;
    }

    pub fn peut_annuler(&self) -> bool {
        !self.passe.is_empty()
    }

    pub fn peut_refaire(&self) -> bool {
        !self.futur.is_empty()
    }

    /// Rend la recette d'avant et garde `actuelle` pour la refaire.
    pub fn annuler(&mut self, actuelle: Recette) -> Option<Recette> {
        let avant = self.passe.pop()?;
        self.futur.push(actuelle);
        self.dernier = 0.0;
        Some(avant)
    }

    pub fn refaire(&mut self, actuelle: Recette) -> Option<Recette> {
        let apres = self.futur.pop()?;
        self.passe.push(actuelle);
        self.dernier = 0.0;
        Some(apres)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn recette(gain: f32) -> Recette {
        Recette {
            gain,
            ..Recette::default()
        }
    }

    #[test]
    fn annuler_puis_refaire_revient_au_meme_point() {
        let mut historique = Historique::default();
        historique.noter(&recette(0.0), &recette(1.0), 10.0);
        historique.noter(&recette(1.0), &recette(2.0), 20.0);
        assert_eq!(historique.annuler(recette(2.0)), Some(recette(1.0)));
        assert_eq!(historique.annuler(recette(1.0)), Some(recette(0.0)));
        assert_eq!(historique.annuler(recette(0.0)), None);
        assert_eq!(historique.refaire(recette(0.0)), Some(recette(1.0)));
        assert_eq!(historique.refaire(recette(1.0)), Some(recette(2.0)));
    }

    #[test]
    fn un_geste_continu_ne_compte_que_pour_un_pas() {
        let mut historique = Historique::default();
        for i in 0..50 {
            let (avant, apres) = (recette(i as f32), recette(i as f32 + 1.0));
            historique.noter(&avant, &apres, 10.0 + f64::from(i) * 0.03);
        }
        assert_eq!(historique.annuler(recette(50.0)), Some(recette(0.0)));
        assert!(!historique.peut_annuler());
    }

    #[test]
    fn un_nouveau_changement_oublie_ce_qu_on_pouvait_refaire() {
        let mut historique = Historique::default();
        historique.noter(&recette(0.0), &recette(1.0), 10.0);
        historique.annuler(recette(1.0));
        historique.noter(&recette(0.0), &recette(5.0), 20.0);
        assert_eq!(historique.refaire(recette(5.0)), None);
    }

    #[test]
    fn la_memoire_est_bornee() {
        let mut historique = Historique::default();
        for i in 0..200 {
            historique.noter(&recette(i as f32), &recette(0.0), f64::from(i) * 5.0);
        }
        assert_eq!(historique.passe.len(), Historique::PROFONDEUR);
    }
}
