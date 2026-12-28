//! Ce qu'on fait de la phrase témoin, depuis n'importe quel écran.
use crate::{
    coeur::Ordre,
    etat::Etat,
    interface::{Contexte, composants::Bouton, icones},
    phrase::{DUREE_MAX, Etape},
    psola::FE,
};
use eframe::egui::Ui;
use std::sync::atomic::Ordering::Relaxed;

/// Où en est la phrase témoin à cet instant.
#[derive(Clone, Copy)]
pub struct Suivi {
    pub etape: Etape,
    /// Échantillons déjà lus ou enregistrés.
    position: usize,
    /// Longueur de la phrase gardée, zéro s'il n'y en a pas.
    longueur: usize,
}

impl Suivi {
    pub fn lire(etat: &Etat) -> Self {
        Self {
            etape: etat.etape_phrase(),
            position: etat.partage.phrase_position.load(Relaxed) as usize,
            longueur: etat.lire(&etat.phrase).map_or(0, |phrase| phrase.len()),
        }
    }

    pub fn prete(self) -> bool {
        self.longueur > 0
    }

    pub fn joue(self) -> bool {
        self.etape == Etape::Joue
    }

    pub fn duree(self) -> f32 {
        self.longueur as f32 / FE
    }

    /// Part déjà entendue, de 0 à 1.
    pub fn avancement(self) -> f32 {
        if self.joue() && self.prete() {
            (self.position as f32 / self.longueur as f32).min(1.0)
        } else {
            0.0
        }
    }

    /// Part du temps d'enregistrement encore libre, de 1 à 0.
    pub fn reste(self) -> f32 {
        1.0 - (self.position as f32 / DUREE_MAX as f32).min(1.0)
    }

    pub fn secondes_restantes(self) -> usize {
        DUREE_MAX
            .saturating_sub(self.position)
            .div_ceil(FE as usize)
    }

    /// La parole est finie, il ne reste que l'écho ou rien du tout.
    fn silencieux(self) -> bool {
        match self.etape {
            Etape::Repos => true,
            Etape::Joue => self.position >= self.longueur,
            Etape::Enregistre => false,
        }
    }
}

/// L'action évidente du moment : enregistrer, finir, écouter ou arrêter.
pub fn basculer(etat: &Etat) {
    let suivi = Suivi::lire(etat);
    match suivi.etape {
        Etape::Enregistre => etat.ordre(Ordre::FinEnregistrer),
        Etape::Joue => etat.ordre(Ordre::CouperPhrase),
        Etape::Repos if suivi.prete() => etat.jouer_phrase(),
        Etape::Repos => enregistrer(etat),
    }
}

pub fn enregistrer(etat: &Etat) {
    if etat.lire(&etat.audio).marche {
        etat.enregistrer_phrase();
    } else {
        etat.dire("Ton micro n'est pas ouvert : regarde dans les réglages");
    }
}

/// À appeler quand la voix change : la phrase la fait entendre, sans repartir de zéro si elle
/// est déjà en train de parler.
pub fn faire_entendre(etat: &Etat) {
    let voulu = etat.r().phrase_auto;
    if voulu && Suivi::lire(etat).silencieux() {
        etat.jouer_phrase();
    }
}

/// Le bouton d'écoute des fiches.
pub fn bouton(ui: &mut Ui, contexte: &Contexte) {
    let suivi = Suivi::lire(&contexte.etat);
    let (texte, icone, aide) = match suivi.etape {
        Etape::Enregistre => (
            format!("C'est bon ({} s)", suivi.secondes_restantes()),
            icones::MICRO,
            "Clique quand tu as fini de parler",
        ),
        Etape::Joue => ("Arrêter".into(), icones::ONDES, "Coupe ta phrase"),
        Etape::Repos if suivi.prete() => (
            "Écouter ma phrase".into(),
            icones::ONDES,
            "Ta phrase, dite par cette voix",
        ),
        Etape::Repos => (
            "Enregistrer une phrase".into(),
            icones::MICRO,
            "Dis-la une fois, puis écoute-la dans toutes les voix",
        ),
    };
    let bouton = Bouton::new(&texte).icone(icone).important();
    let reponse = bouton.afficher(ui, &contexte.icones);
    if reponse.on_hover_text(aide).clicked() {
        basculer(&contexte.etat);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn suivi(etape: Etape, position: usize) -> Suivi {
        Suivi {
            etape,
            position,
            longueur: 48_000,
        }
    }

    #[test]
    fn l_avancement_suit_la_lecture_et_s_arrete_avec_la_phrase() {
        assert_eq!(suivi(Etape::Joue, 24_000).avancement(), 0.5);
        assert_eq!(suivi(Etape::Joue, 90_000).avancement(), 1.0);
        assert_eq!(suivi(Etape::Repos, 24_000).avancement(), 0.0);
        assert_eq!(suivi(Etape::Repos, 0).duree(), 1.0);
    }

    #[test]
    fn le_compte_a_rebours_part_de_trente_secondes() {
        assert_eq!(suivi(Etape::Enregistre, 0).secondes_restantes(), 30);
        assert_eq!(
            suivi(Etape::Enregistre, 48_000 * 29).secondes_restantes(),
            1
        );
        assert_eq!(suivi(Etape::Enregistre, DUREE_MAX).secondes_restantes(), 0);
    }

    #[test]
    fn un_reglage_ne_relance_la_phrase_que_si_elle_se_tait() {
        assert!(suivi(Etape::Repos, 0).silencieux());
        assert!(!suivi(Etape::Joue, 1_000).silencieux());
        assert!(suivi(Etape::Joue, 48_000).silencieux());
        assert!(!suivi(Etape::Enregistre, 48_000).silencieux());
    }
}
