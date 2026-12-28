//! Ce qu'on va chercher sur GitHub : les nouvelles versions et les voix de la communauté.
use super::Etat;
use crate::{
    coeur::verrou,
    communaute,
    maj::{self, Etape},
    reseau::{GitHub, Source},
};
use std::{sync::Arc, time::Duration};

impl Etat {
    /// Au démarrage, installe tout de suite une nouvelle version. Ensuite, regarde toutes les
    /// heures et se contente de la proposer.
    pub(super) fn suivre_github(self: Arc<Self>, apres_maj: bool) {
        maj::nettoyer();
        let mut debut = true;
        loop {
            if maj::active()
                && !(debut && apres_maj)
                && let Ok(Some(annonce)) = maj::chercher()
            {
                if debut && self.r().maj_auto {
                    self.mettre_a_jour(annonce);
                } else {
                    *verrou(&self.maj) = Etape::Disponible(annonce);
                }
                self.repeindre();
            }
            debut = false;
            self.actualiser_communaute(&GitHub);
            std::thread::sleep(Duration::from_secs(3600));
        }
    }

    /// Garde les voix déjà reçues si le catalogue est inaccessible ou illisible.
    pub(super) fn actualiser_communaute(&self, source: &impl Source) -> bool {
        let Ok(voix) = communaute::telecharger(source, &self.dossier) else {
            return false;
        };
        *verrou(&self.communaute) = voix;
        self.repeindre();
        true
    }

    fn mettre_a_jour(&self, annonce: maj::Annonce) {
        let version = annonce.version.clone();
        let suivi = |pourcent: u8| {
            *verrou(&self.maj) = Etape::Telecharge(version.clone(), pourcent);
            self.repeindre();
        };
        suivi(0);
        match maj::installer(&annonce, suivi) {
            Ok(()) => {
                self.sauver();
                self.ecrire();
                maj::relancer()
            }
            Err(erreur) => {
                *verrou(&self.maj) = Etape::Echec(erreur);
                self.repeindre();
            }
        }
    }

    pub fn lancer_maj(self: &Arc<Self>, annonce: maj::Annonce) {
        let etat = self.clone();
        std::thread::spawn(move || etat.mettre_a_jour(annonce));
    }
}
