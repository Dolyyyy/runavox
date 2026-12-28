//! La phrase témoin : l'enregistrer, la garder, la faire dire à chaque voix.
use super::Etat;
use crate::{
    coeur::{Ordre, verrou},
    effets::Chaine,
    phrase::{self, Etape},
};
use std::sync::{Arc, atomic::Ordering::Relaxed};

impl Etat {
    pub fn etape_phrase(&self) -> Etape {
        Etape::depuis(self.partage.phrase_etape.load(Relaxed))
    }

    pub fn enregistrer_phrase(&self) {
        if !verrou(&self.audio).marche {
            self.dire("Aucun micro ouvert : regarde dans les réglages");
            return;
        }
        self.ordre(Ordre::Enregistrer(Vec::with_capacity(phrase::DUREE_MAX)));
    }

    /// Fait dire la phrase témoin à la voix en cours. Sans phrase enregistrée, ne fait rien.
    pub fn jouer_phrase(&self) {
        let Some(son) = self.lire(&self.phrase) else {
            return;
        };
        let chaine = Box::new(Chaine::new(&self.courante().recette));
        let (boucle, en_jeu) = {
            let reglages = self.r();
            (reglages.phrase_boucle, reglages.phrase_en_jeu)
        };
        let lecture = phrase::Lecture::new(son, chaine, boucle, en_jeu);
        self.ordre(Ordre::JouerPhrase(Box::new(lecture)));
    }

    #[allow(dead_code, reason = "attend son bouton dans l'interface")]
    pub fn effacer_phrase(&self) {
        self.ordre(Ordre::CouperPhrase);
        *verrou(&self.phrase) = None;
        let _ = std::fs::remove_file(self.dossier.phrase());
        self.repeindre();
    }

    /// Range la phrase que le fil audio vient de finir d'enregistrer, et la fait entendre.
    pub(super) fn ranger_phrase(&self) {
        let Some(dite) = verrou(&self.partage.phrase_dite).take() else {
            return;
        };
        let Some(son) = phrase::rogner(&dite) else {
            self.dire("Je n'ai rien entendu : vérifie ton micro et recommence");
            return;
        };
        if phrase::ecrire(&self.dossier.phrase(), &son).is_err() {
            self.dire("Impossible de garder ta phrase pour la prochaine fois");
        }
        *verrou(&self.phrase) = Some(Arc::new(son));
        self.jouer_phrase();
        self.repeindre();
    }
}
