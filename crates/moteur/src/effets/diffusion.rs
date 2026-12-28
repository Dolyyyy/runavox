//! Étale un son en nuage : des milliers de copies serrées, au hasard, et aucune boucle.
//!
//! Les filtres passe-tout classiques étalent en se réinjectant eux-mêmes, et finissent par sonner
//! comme un tuyau. Ici le son ne repasse jamais au même endroit : il ne peut pas résonner.
use super::{hasard::Hasard, retard::LigneRetard};
use crate::unites::Millisecondes;
use std::f32::consts::FRAC_1_SQRT_2;

pub(super) const VOIES: usize = 8;

/// Un étage : chaque voie prend son retard, puis toutes se mélangent. Le nombre de copies est
/// multiplié par [`VOIES`].
struct Etage {
    lignes: [LigneRetard; VOIES],
    retards: [f32; VOIES],
    signes: [f32; VOIES],
}

impl Etage {
    fn new(duree: f32, etirement_max: f32, hasard: &mut Hasard) -> Self {
        // Un retard au hasard dans chaque huitième de la durée : ni trou, ni paquet.
        let retards =
            std::array::from_fn(|voie| 1.0 + (voie as f32 + hasard.part()) / VOIES as f32 * duree);
        Self {
            lignes: retards.map(|r| LigneRetard::new((r * etirement_max) as usize + 2)),
            retards,
            signes: std::array::from_fn(|_| if hasard.part() < 0.5 { -1.0 } else { 1.0 }),
        }
    }

    fn tic(&mut self, voies: &mut [f32; VOIES], etirement: f32) {
        for (voie, x) in voies.iter_mut().enumerate() {
            self.lignes[voie].ecrire(*x);
            let retard = (self.retards[voie] * etirement).round();
            *x = self.lignes[voie].lire(retard) * self.signes[voie];
        }
        melanger(voies);
    }
}

/// Mélange de Hadamard : chaque voie reçoit autant de toutes les autres, sans gagner ni perdre
/// d'énergie.
fn melanger(voies: &mut [f32; VOIES]) {
    let mut ecart = 1;
    while ecart < VOIES {
        for i in (0..VOIES).filter(|i| i & ecart == 0) {
            let (a, b) = (voies[i], voies[i + ecart]);
            voies[i] = (a + b) * FRAC_1_SQRT_2;
            voies[i + ecart] = (a - b) * FRAC_1_SQRT_2;
        }
        ecart *= 2;
    }
}

pub(super) struct Diffusion<const ETAGES: usize> {
    etages: [Etage; ETAGES],
}

impl<const ETAGES: usize> Diffusion<ETAGES> {
    /// `duree` : du début à la fin du nuage. Chaque étage dure deux fois plus que le précédent.
    pub fn new(duree: Millisecondes, etirement_max: f32, graine: u32) -> Self {
        let mut hasard = Hasard::new(graine);
        let total = ((1u32 << ETAGES) - 1) as f32;
        Self {
            etages: std::array::from_fn(|etage| {
                let part = (1u32 << etage) as f32 / total;
                Etage::new(duree.echantillons() * part, etirement_max, &mut hasard)
            }),
        }
    }

    /// Rend plusieurs nuages du même son, tous différents et chacun aussi fort que l'entrée.
    pub fn tic(&mut self, x: f32, etirement: f32) -> [f32; VOIES] {
        let mut voies = [x; VOIES];
        for etage in &mut self.etages {
            etage.tic(&mut voies, etirement);
        }
        voies
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::effets::tests::{echantillons, volume_a};

    fn nuage(duree: f32) -> Vec<f32> {
        let mut diffusion = Diffusion::<4>::new(Millisecondes(duree), 1.0, 3);
        (0..echantillons(0.5))
            .map(|i| diffusion.tic(if i == 0 { 1.0 } else { 0.0 }, 1.0)[0])
            .collect()
    }

    #[test]
    fn garde_l_energie_et_tient_dans_sa_duree() {
        let nuage = nuage(100.0);
        let energie = |son: &[f32]| son.iter().map(|x| x * x).sum::<f32>();
        assert!((0.8..1.2).contains(&energie(&nuage)), "{}", energie(&nuage));
        assert!(energie(&nuage[echantillons(0.101)..]) < 1e-9);
    }

    #[test]
    fn fait_des_centaines_de_copies() {
        let copies = nuage(100.0).iter().filter(|x| x.abs() > 1e-6).count();
        assert!(copies > 1500, "{copies}");
    }

    #[test]
    fn aucune_note_ne_domine() {
        // Une boucle ferait ressortir les notes accordées à sa longueur ; ici, chaque octave garde
        // le même volume moyen.
        let nuage = nuage(60.0);
        let octave = |depart: f32| {
            let notes = (0..60).map(|i| depart * 2f32.powf(i as f32 / 60.0));
            notes.map(|f| volume_a(&nuage, f)).sum::<f32>() / 60.0
        };
        let octaves = [250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0].map(octave);
        let (bas, haut) = octaves
            .iter()
            .fold((f32::MAX, f32::MIN), |(b, h), v| (b.min(*v), h.max(*v)));
        assert!(haut - bas < 4.0, "{octaves:?}");
    }
}
