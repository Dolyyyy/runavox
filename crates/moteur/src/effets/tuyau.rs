//! Enfermé dans un objet creux : un écho si court qu'il devient une note.
//!
//! La paroi renvoie les aigus plus vite que les graves : les harmoniques ne sont plus alignés, et on
//! entend du métal ou du bois plutôt qu'un tube en plastique.
use super::{Effet, retard::LigneRetard};
use crate::{genres::reglages, unites::Hertz};

/// Assez pour le plus long tuyau, à 40 Hz.
const LONGUEUR_MAX: usize = 1300;
/// Filtres passe-tout de la paroi, et leur retard dans les graves, en échantillons.
const RAIDEURS: usize = 4;
const RAIDEUR: f32 = 0.8;
const RETARD_PAROI: f32 = RAIDEURS as f32 * (1.0 + RAIDEUR) / (1.0 - RAIDEUR);

pub(super) struct Tuyau {
    reglages: reglages::Tuyau,
    ligne: LigneRetard,
    /// Longueur en cours, qui rejoint doucement le réglage.
    longueur: f32,
    paroi: f32,
    /// Dernière entrée et dernière sortie de chaque passe-tout.
    raideurs: [(f32, f32); RAIDEURS],
}

impl Effet for Tuyau {
    type Reglages = reglages::Tuyau;

    fn new(reglages: &reglages::Tuyau) -> Self {
        Self {
            reglages: *reglages,
            ligne: LigneRetard::new(LONGUEUR_MAX),
            longueur: longueur(reglages.note),
            paroi: 0.0,
            raideurs: Default::default(),
        }
    }

    fn regler(&mut self, reglages: &reglages::Tuyau) {
        self.reglages = *reglages;
    }

    fn traiter(&mut self, bloc: &mut [f32]) {
        let force = self.reglages.resonance.0;
        let visee = longueur(self.reglages.note);
        let retour = 0.35 + 0.6 * force;
        // Plus le tuyau résonne, moins on le nourrit : le volume reste le même.
        let entree = (1.0 - retour * retour).sqrt();
        for x in bloc {
            self.longueur += 0.0005 * (visee - self.longueur);
            let renvoye = self.ligne.lire(self.longueur);
            self.paroi += 0.5 * (renvoye - self.paroi);
            let paroi = self.raidir(self.paroi);
            self.ligne.ecrire(*x * entree - paroi * retour);
            *x = *x * (1.0 - 0.55 * force) + renvoye * 1.5 * force;
        }
    }
}

impl Tuyau {
    /// Retarde les graves plus que les aigus, sans changer leur volume.
    fn raidir(&mut self, x: f32) -> f32 {
        self.raideurs.iter_mut().fold(x, |x, (entree, sortie)| {
            *sortie = *entree + RAIDEUR * (*sortie - x);
            *entree = x;
            *sortie
        })
    }
}

/// Longueur de l'écho pour que le tuyau sonne à cette note, paroi comprise.
fn longueur(note: Hertz) -> f32 {
    note.periode() - RETARD_PAROI
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        effets::tests::{echantillons, volume_a},
        unites::Part,
    };

    #[test]
    fn le_tuyau_sonne_a_sa_note_mais_pas_comme_une_flute() {
        let mut tuyau = Tuyau::new(&reglages::Tuyau {
            resonance: Part(0.95),
            note: Hertz(200.0),
        });
        let mut son = vec![0.0; echantillons(1.0)];
        son[0] = 1.0;
        tuyau.traiter(&mut son);
        // Le plus fort autour d'une fréquence : l'écho change de signe à chaque tour, ses notes sont
        // donc la moitié impaire de 200 Hz.
        let fort = |centre: f32| {
            let pas = |k: i32| centre + k as f32;
            (-40..=40)
                .map(|k| (volume_a(&son, pas(k)), pas(k)))
                .fold((f32::MIN, 0.0), |a, b| if b.0 > a.0 { b } else { a })
                .1
        };
        assert!((fort(100.0) - 100.0).abs() < 4.0, "{}", fort(100.0));
        // La dixième note serait à 1900 Hz dans un tube parfait.
        assert!(fort(1900.0) > 1905.0, "{}", fort(1900.0));
    }
}
