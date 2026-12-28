//! Surveille les cartes son : ouverture, débranchement, micro virtuel installé entre-temps.
use super::{Etat, EtatAudio};
use crate::{
    audio::{self, Appareil, Choix, Flux, Liste},
    cable::{self, Pose},
    coeur::{liaison, verrou},
};
use std::{
    sync::{Arc, atomic::Ordering::Relaxed},
    time::{Duration, Instant},
};

const ATTENTE_APRES_ECHEC: Duration = Duration::from_secs(2);
const ATTENTE_DU_CABLE: Duration = Duration::from_secs(5);

/// Garde les cartes ouvertes. Vit dans le fil de fond de l'appli.
#[derive(Default)]
pub(super) struct Gardien {
    flux: Option<Flux>,
    dernier_essai: Option<Instant>,
}

impl Gardien {
    pub fn passer(&mut self, etat: &Etat) {
        if self.doit_rouvrir(etat) {
            self.rouvrir(etat);
        }
    }

    fn attendu(&self, delai: Duration) -> bool {
        self.dernier_essai
            .is_none_or(|essai| essai.elapsed() > delai)
    }

    fn doit_rouvrir(&mut self, etat: &Etat) -> bool {
        if etat.relancer.swap(false, Relaxed) {
            return true;
        }
        let debranche = self
            .flux
            .as_ref()
            .is_none_or(|flux| flux.panne.load(Relaxed));
        if debranche {
            return self.attendu(ATTENTE_APRES_ECHEC);
        }
        // Tout marche, mais sans micro virtuel : on guette son installation, ou qu'il se libère.
        if verrou(&etat.audio).cable || !self.attendu(ATTENTE_DU_CABLE) {
            return false;
        }
        self.dernier_essai = Some(Instant::now());
        audio::lister().cable().is_some()
    }

    fn rouvrir(&mut self, etat: &Etat) {
        self.dernier_essai = Some(Instant::now());
        // Fermer d'abord : une carte prise ne se rouvre pas.
        self.flux = None;
        *verrou(&etat.commande) = None;
        etat.partage.remettre_a_zero();

        let mut liste = audio::lister();
        if etat.garder_defauts(&liste) {
            liste = audio::lister();
        }
        if liste.cable().is_some() {
            *verrou(&etat.pose) = Pose::Rien;
        }
        let voulu = {
            let reglages = etat.r();
            Choix {
                micro: reglages.micro.clone(),
                jeu: reglages.jeu.clone(),
                casque: reglages.casque.clone(),
            }
        };
        let choix = Choix::parmi(&liste, &voulu);
        let mut ouverture = Self::ouvrir(etat, &choix);
        let bloque = matches!(&ouverture, Ok(flux) if !flux.jeu_ouvert);
        if let Some(jumelle) = liste.jumelle(&choix.jeu).filter(|_| bloque) {
            // Une carte prise ne se rouvre pas : on lâche tout avant d'essayer l'autre entrée.
            drop(ouverture);
            let jeu = jumelle.id.clone();
            ouverture = Self::ouvrir(etat, &Choix { jeu, ..choix });
        }
        let (marche, cable, erreur) = match ouverture {
            Ok(flux) => {
                let (cable, avis) = (flux.jeu_ouvert, flux.avis.clone());
                self.flux = Some(flux);
                (true, cable, avis)
            }
            Err(erreur) => {
                *verrou(&etat.commande) = None;
                (false, false, Some(erreur))
            }
        };
        *verrou(&etat.audio) = EtatAudio {
            liste,
            erreur,
            marche,
            cable,
        };
        etat.repeindre();
    }

    fn ouvrir(etat: &Etat, choix: &Choix) -> Result<Flux, String> {
        // La commande est posée avant de lire la voix : un choix fait pendant l'ouverture
        // arrive ainsi au nouveau fil audio au lieu de se perdre.
        let (commande, reception) = liaison();
        *verrou(&etat.commande) = Some(commande);
        let recette = etat.courante().recette;
        audio::ouvrir(choix, reception, etat.partage.clone(), &recette)
    }
}

fn est_virtuel(appareils: &[Appareil], id: &str) -> bool {
    appareils
        .iter()
        .any(|appareil| appareil.id == id && audio::virtuel(&appareil.nom))
}

impl Etat {
    /// Retient les appareils par défaut tant que le câble n'est pas là, et les remet une seule
    /// fois s'il a pris leur place. Vrai si quelque chose a changé.
    fn garder_defauts(&self, liste: &Liste) -> bool {
        let micro_pris = est_virtuel(&liste.micros, &liste.micro_defaut);
        let sortie_prise = est_virtuel(&liste.sorties, &liste.sortie_defaut);
        if liste.cable().is_none() {
            if !micro_pris && !sortie_prise && !liste.sortie_defaut.is_empty() {
                self.retenir_defauts(liste);
            }
            return false;
        }
        let Some((micro, sortie)) = self.r().avant_cable.take() else {
            return false;
        };
        self.sauver();
        let present =
            |appareils: &[Appareil], id: &str| appareils.iter().any(|appareil| appareil.id == id);
        let mut remis = false;
        if sortie_prise && present(&liste.sorties, &sortie) {
            remis |= cable::mettre_par_defaut(&sortie);
        }
        if micro_pris && present(&liste.micros, &micro) {
            remis |= cable::mettre_par_defaut(&micro);
        }
        if remis {
            self.dire("Ton casque et ton micro sont restés ceux de Windows");
        } else if sortie_prise {
            self.dire(
                "Windows utilise le câble comme sortie : remets ton casque dans les paramètres de son",
            );
        }
        remis
    }

    fn retenir_defauts(&self, liste: &Liste) {
        let actuels = Some((liste.micro_defaut.clone(), liste.sortie_defaut.clone()));
        let mut reglages = self.r();
        if reglages.avant_cable != actuels {
            reglages.avant_cable = actuels;
            self.sauver();
        }
    }

    /// `visible` : montre l'installeur de VB-Audio, quand le mode discret n'a pas suffi.
    pub fn installer_cable(self: &Arc<Self>, visible: bool) {
        let avant = std::mem::replace(&mut *verrou(&self.pose), Pose::EnCours);
        if avant == Pose::EnCours {
            return;
        }
        let etat = self.clone();
        std::thread::spawn(move || {
            let mut pose = cable::installer(visible);
            // Souvent le câble est utilisable tout de suite, sinon il faut redémarrer.
            if pose == Pose::Redemarrer && attendre_cable() {
                pose = Pose::Rien;
                etat.relancer.store(true, Relaxed);
                etat.dire("Micro virtuel installé");
            }
            *verrou(&etat.pose) = pose;
            etat.repeindre();
        });
    }
}

fn attendre_cable() -> bool {
    (0..12).any(|_| {
        let present = audio::lister().cable().is_some();
        if !present {
            std::thread::sleep(Duration::from_secs(1));
        }
        present
    })
}

#[cfg(all(test, not(windows)))]
mod tests {
    use super::*;
    use crate::{audio::PRISES, essais::DossierProvisoire};

    #[test]
    fn un_cable_occupe_passe_par_son_autre_entree() {
        let provisoire = DossierProvisoire::new("cable-pris");
        let etat = Etat::nouveau(provisoire.donnees());
        PRISES.set(&["CABLE Input"]);
        Gardien::default().passer(&etat);
        let audio = etat.lire(&etat.audio);
        assert!(audio.marche && audio.cable && !audio.cable_occupe());
        assert_eq!(audio.erreur, None);
    }

    #[test]
    fn un_cable_occupe_se_voit_et_revient_tout_seul() {
        let provisoire = DossierProvisoire::new("cable-occupe");
        let etat = Etat::nouveau(provisoire.donnees());
        let mut gardien = Gardien::default();
        PRISES.set(&["CABLE Input", "CABLE In 16ch"]);
        gardien.passer(&etat);
        let audio = etat.lire(&etat.audio);
        assert!(audio.marche && audio.cable_occupe());
        assert!(audio.erreur.is_some());
        // L'autre programme se ferme, et le délai d'attente est passé.
        PRISES.set(&[]);
        gardien.dernier_essai = None;
        gardien.passer(&etat);
        let audio = etat.lire(&etat.audio);
        assert!(audio.cable && !audio.cable_occupe());
        assert_eq!(audio.erreur, None);
    }
}
