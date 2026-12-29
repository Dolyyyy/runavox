//! Le mélange final : voix, bruitages et phrase témoin, vers le jeu et vers le casque.
use super::{Glissant, partage::Partage};
use crate::effets::Limiteur;
use std::sync::atomic::Ordering::Relaxed;

/// Ce qu'on mélange. Toutes les tranches ont la même longueur.
pub struct Sources<'a> {
    pub nue: &'a [f32],
    pub transformee: &'a [f32],
    pub bruitages: &'a [f32],
    /// Bruitages qu'on est seul à entendre.
    pub pour_moi: &'a [f32],
    pub phrase_casque: &'a [f32],
    pub phrase_jeu: &'a [f32],
}

pub struct Mixage {
    /// 0 : voix nue, 1 : voix transformée. La voix nue reste prête, on y revient sans trou.
    dosage: Glissant,
    micro: Glissant,
    retour: Glissant,
    bruitages_en_jeu: Glissant,
    volume_bruitages: Glissant,
    volume_casque: Glissant,
    limiteur_jeu: Limiteur,
    limiteur_casque: Limiteur,
}

fn cran(allume: bool) -> f32 {
    if allume { 1.0 } else { 0.0 }
}

impl Mixage {
    pub fn new(partage: &Partage) -> Self {
        let volumes = partage.volumes();
        let allume = |b: &std::sync::atomic::AtomicBool| Glissant::new(cran(b.load(Relaxed)));
        Self {
            dosage: allume(&partage.actif),
            micro: Glissant::new(cran(!partage.muet.load(Relaxed))),
            retour: allume(&partage.ecoute),
            bruitages_en_jeu: allume(&partage.sons_micro),
            volume_bruitages: Glissant::new(volumes.bruitages.0),
            volume_casque: Glissant::new(volumes.casque.0),
            limiteur_jeu: Limiteur::new(),
            limiteur_casque: Limiteur::new(),
        }
    }

    /// Rend le niveau le plus fort envoyé au jeu.
    pub fn traiter(
        &mut self,
        sources: &Sources,
        partage: &Partage,
        jeu: &mut [f32],
        casque: &mut [f32],
    ) -> f32 {
        let volumes = partage.volumes();
        let actif = cran(partage.actif.load(Relaxed));
        let micro = cran(!partage.muet.load(Relaxed));
        let retour = cran(partage.ecoute.load(Relaxed));
        let bruitages_en_jeu = cran(partage.sons_micro.load(Relaxed));
        let mut niveau = 0f32;
        for (i, (jeu, casque)) in jeu.iter_mut().zip(casque).enumerate() {
            let nue = sources.nue[i];
            // Un filtre qui déraille rend la voix muette, pas toute l'appli.
            let transformee = super::fini(sources.transformee[i]);
            let voix =
                (nue + (transformee - nue) * self.dosage.vers(actif)) * self.micro.vers(micro);
            let volume = self.volume_bruitages.vers(volumes.bruitages.0);
            let bruitages = sources.bruitages[i] * volume;
            let pour_moi = sources.pour_moi[i] * volume;
            let phrase_jeu = super::fini(sources.phrase_jeu[i]);
            let phrase = super::fini(sources.phrase_casque[i]) + phrase_jeu;
            *jeu = self
                .limiteur_jeu
                .tic(voix + phrase_jeu + bruitages * self.bruitages_en_jeu.vers(bruitages_en_jeu));
            *casque = self.limiteur_casque.tic(
                (voix * self.retour.vers(retour) + bruitages + pour_moi + phrase)
                    * self.volume_casque.vers(volumes.casque.0),
            );
            niveau = niveau.max(jeu.abs());
        }
        niveau
    }
}
