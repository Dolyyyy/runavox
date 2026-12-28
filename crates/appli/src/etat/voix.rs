//! Choisir, régler, ajouter et supprimer des voix.
use super::{
    Etat, nouvel_id,
    reglages::{Action, Reglages, VOIX_DE_DEPART},
};
use crate::{
    coeur::{Ordre, verrou},
    effets::Chaine,
    noeuds::Recette,
    phrase,
    voix::{self, Voix},
};

impl Etat {
    /// Toutes les voix, telles que livrées ou partagées.
    pub fn toutes(&self, reglages: &Reglages) -> Vec<Voix> {
        reglages
            .mes_voix
            .iter()
            .chain(&self.livrees)
            .cloned()
            .chain(self.lire(&self.communaute))
            .collect()
    }

    /// Une voix avec les retouches de la personne.
    fn trouver(&self, reglages: &Reglages, id: &str) -> Option<Voix> {
        let communaute = verrou(&self.communaute);
        let mut voix = reglages
            .mes_voix
            .iter()
            .chain(&self.livrees)
            .chain(communaute.iter())
            .find(|voix| voix.id == id)
            .cloned()?;
        if let Some(recette) = reglages.reglees.get(id) {
            voix.recette = recette.clone();
        }
        Some(voix)
    }

    pub fn courante(&self) -> Voix {
        let reglages = self.r();
        self.trouver(&reglages, &reglages.voix)
            .or_else(|| self.trouver(&reglages, VOIX_DE_DEPART))
            .or_else(|| self.livrees.first().cloned())
            .unwrap_or_default()
    }

    pub fn choisir(&self, id: &str) {
        {
            let mut reglages = self.r();
            if self.trouver(&reglages, id).is_none() {
                return;
            }
            reglages.voix = id.into();
            reglages.actif = true;
        }
        self.appliquer();
        self.brancher_voix();
        self.repeindre();
    }

    /// Choisir une voix depuis l'écran : elle se fait entendre sur la phrase témoin.
    pub fn essayer(&self, id: &str) {
        self.choisir(id);
        if self.r().phrase_auto {
            self.jouer_phrase();
        }
    }

    /// Une autre voix que celle en cours, tirée au sort.
    pub(super) fn choisir_au_hasard(&self) {
        let choix: Vec<String> = {
            let reglages = self.r();
            self.toutes(&reglages)
                .into_iter()
                .map(|voix| voix.id)
                .filter(|id| *id != reglages.voix)
                .collect()
        };
        let hasard = std::time::UNIX_EPOCH
            .elapsed()
            .map_or(0, |duree| duree.subsec_nanos() as usize / 101);
        if let Some(id) = choix.get(hasard % choix.len().max(1)) {
            self.choisir(id);
        }
    }

    /// Prépare la chaîne ici, pour que le fil audio n'ait qu'à la brancher.
    fn brancher_voix(&self) {
        let chaine = Chaine::new(&self.courante().recette);
        self.ordre(Ordre::Voix(Box::new(chaine)));
    }

    /// Modifie la voix en cours, en direct.
    pub fn retoucher(&self, recette: Recette) {
        let avant = self.courante().recette;
        {
            let mut reglages = self.r();
            let id = reglages.voix.clone();
            let livree = self.livrees.iter().find(|voix| voix.id == id);
            if let Some(voix) = reglages.mes_voix.iter_mut().find(|voix| voix.id == id) {
                voix.recette = recette.clone();
            } else if livree.is_some_and(|voix| voix.recette == recette) {
                reglages.reglees.remove(&id);
                reglages.d_origine.remove(&id);
            } else {
                if let Some(voix) = livree {
                    reglages.d_origine.insert(id.clone(), voix.recette.clone());
                }
                reglages.reglees.insert(id, recette.clone());
            }
        }
        if avant.meme_forme(&recette) {
            self.ordre(Ordre::Regler(recette));
        } else {
            self.rebrancher();
        }
        self.sauver();
    }

    /// Oublie les retouches de la voix en cours.
    pub fn retablir(&self) {
        {
            let mut reglages = self.r();
            let id = reglages.voix.clone();
            reglages.reglees.remove(&id);
            reglages.d_origine.remove(&id);
        }
        self.rebrancher();
        self.sauver();
    }

    /// La chaîne a changé de forme : la phrase témoin en cours la suit aussi.
    fn rebrancher(&self) {
        self.brancher_voix();
        if self.etape_phrase() == phrase::Etape::Joue {
            self.jouer_phrase();
        }
    }

    pub fn ajouter_voix(&self, voix: Voix) {
        let id = nouvel_id("v");
        self.r().mes_voix.push(Voix {
            id: id.clone(),
            ..voix::nettoyer(voix)
        });
        self.choisir(&id);
    }

    pub fn supprimer_voix(&self, id: &str) {
        let en_cours = {
            let mut reglages = self.r();
            reglages.mes_voix.retain(|voix| voix.id != id);
            reglages.favoris.retain(|favori| favori != id);
            reglages.reglees.remove(id);
            reglages
                .touches
                .retain(|(action, _)| *action != Action::Voix(id.into()));
            reglages.voix == id
        };
        self.sauver();
        if en_cours {
            self.choisir(VOIX_DE_DEPART);
        }
    }
}
