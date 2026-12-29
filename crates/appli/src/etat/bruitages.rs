//! Lancer et arrêter les bruitages, livrés ou ajoutés.
use super::{Etat, reglages::Action};
use crate::{
    coeur::{Depart, EnCours, Ordre, verrou},
    sons::{self, Echantillon},
};
use runavox_moteur::unites::Secondes;
use std::{ops::Range, sync::Arc};

/// Un son plus court est déjà fini quand on veut l'arrêter : un second clic le relance.
const BREF: Secondes = Secondes(2.0);

/// Qui entend le bruitage.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Public {
    ToutLeMonde,
    /// Essayer un son sans que le jeu l'entende.
    MoiSeul,
}

/// Les ambiances (`l-`) tournent en boucle d'office ; les réglages notent les exceptions.
fn en_boucle(id: &str, inverses: &[String]) -> bool {
    sons::est_ambiance(id) != inverses.iter().any(|inverse| inverse == id)
}

/// Vrai si un nouveau clic doit arrêter ce son plutôt que le relancer.
pub fn s_arrete_au_clic(en_cours: &EnCours) -> bool {
    en_cours.boucle || en_cours.longueur as f32 >= BREF.echantillons()
}

impl Etat {
    /// Prépare au démarrage les sons qu'on lancera sûrement : ceux de la personne, ses favoris et
    /// ceux qui ont un raccourci. Les autres se préparent au premier clic, en quelques centièmes.
    pub(super) fn charger_sons(&self) {
        let ajoutes = self.r().sons.clone();
        for ajoute in ajoutes {
            if let Ok(son) = sons::charger(&self.dossier.son(&ajoute.fichier)) {
                verrou(&self.banque).insert(ajoute.id, Arc::new(son));
            }
        }
        for id in self.preferes() {
            self.son(&id);
        }
        self.repeindre();
    }

    fn preferes(&self) -> Vec<String> {
        let reglages = self.r();
        let raccourcis = reglages.touches.iter().filter_map(|(action, _)| {
            if let Action::Son(id) = action {
                Some(id.clone())
            } else {
                None
            }
        });
        reglages
            .favoris_sons
            .iter()
            .cloned()
            .chain(raccourcis)
            .collect()
    }

    /// Un son prêt à jouer. Rien s'il n'existe pas ou n'est pas encore chargé.
    pub fn son(&self, id: &str) -> Option<Echantillon> {
        let pret = verrou(&self.banque).get(id).cloned();
        if pret.is_some() || !sons::LIVRES.iter().any(|livre| livre.id == id) {
            return pret;
        }
        let son = Arc::new(sons::fabriquer(id));
        verrou(&self.banque).insert(id.into(), son.clone());
        Some(son)
    }

    fn en_cours(&self, id: &str) -> Option<EnCours> {
        let jouent = verrou(&self.partage.jouent);
        jouent.iter().find(|en_cours| en_cours.id == id).cloned()
    }

    /// Un clic : lance le son, ou l'arrête s'il joue déjà.
    pub fn jouer(&self, id: &str, public: Public) {
        match self.en_cours(id) {
            Some(en_cours) if s_arrete_au_clic(&en_cours) => self.arreter_son(id),
            Some(_) | None => self.lancer(id, public),
        }
    }

    pub fn arreter_son(&self, id: &str) {
        self.ordre(Ordre::Arreter(id.into()));
    }

    /// Lance un son depuis le début, même s'il joue déjà.
    pub fn lancer(&self, id: &str, public: Public) {
        if !verrou(&self.audio).marche {
            self.dire("Le son est arrêté : regarde dans les réglages");
            return;
        }
        let Some(son) = self.son(id) else {
            self.dire("Ce son n'est pas encore chargé");
            return;
        };
        let depart = {
            let reglages = self.r();
            let coupe = reglages.sons.iter().find(|ajoute| ajoute.id == id);
            Depart {
                plage: plage(coupe.and_then(|ajoute| ajoute.coupe), son.len()),
                volume: reglages.vol_son.get(id).copied().unwrap_or(1.0),
                boucle: en_boucle(id, &reglages.boucles),
                pour_moi: public == Public::MoiSeul,
                ..Depart::new(id, son)
            }
        };
        self.prevenir_si_inaudible(&depart);
        self.faire_place(&depart);
        self.ordre(Ordre::Jouer(depart));
    }

    /// Sans ce message, on croit que le son est parti alors que personne ne l'entend.
    fn prevenir_si_inaudible(&self, depart: &Depart) {
        let envoyes = self.r().sons_micro;
        if depart.volume <= 0.0 {
            self.dire("Le volume de ce son est à zéro : remonte-le sur sa tuile");
        } else if !envoyes && !depart.pour_moi {
            self.dire("Toi seul entends ce son : l'envoi dans le jeu est coupé");
        }
    }

    /// Le jeu entend de nouveau les bruitages.
    pub fn envoyer_les_bruitages(&self) {
        self.r().sons_micro = true;
        self.appliquer();
    }

    /// « Un son à la fois » : le précédent s'arrête. Les ambiances restent derrière.
    fn faire_place(&self, depart: &Depart) {
        if !self.r().un_son_a_la_fois || depart.boucle {
            return;
        }
        let jouent = self.lire(&self.partage.jouent);
        for en_cours in jouent.into_iter().filter(|en_cours| !en_cours.boucle) {
            self.ordre(Ordre::Arreter(en_cours.id));
        }
    }

    pub fn basculer_son_favori(&self, id: &str) {
        {
            let favoris = &mut self.r().favoris_sons;
            if favoris.iter().any(|favori| favori == id) {
                favoris.retain(|favori| favori != id);
            } else {
                favoris.push(id.into());
            }
        }
        self.sauver();
    }

    /// Fait tourner un son en boucle, ou plus.
    pub fn basculer_boucle(&self, id: &str) {
        let tournait = {
            let boucles = &mut self.r().boucles;
            let tournait = en_boucle(id, boucles);
            if boucles.iter().any(|inverse| inverse == id) {
                boucles.retain(|inverse| inverse != id);
            } else {
                boucles.push(id.into());
            }
            tournait
        };
        if tournait {
            self.arreter_son(id);
        }
        self.sauver();
    }

    pub fn tourne_en_boucle(&self, id: &str) -> bool {
        en_boucle(id, &self.r().boucles)
    }
}

/// La partie à jouer, en échantillons, d'une coupe donnée en secondes.
fn plage(coupe: Option<(f32, f32)>, longueur: usize) -> Range<usize> {
    let Some((debut, fin)) = coupe else {
        return 0..longueur;
    };
    let place = |secondes: f32| (Secondes(secondes.max(0.0)).echantillons() as usize).min(longueur);
    if place(debut) < place(fin) {
        place(debut)..place(fin)
    } else {
        0..longueur
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_ambiances_tournent_en_boucle_sauf_si_on_l_a_enleve() {
        assert!(en_boucle("l-pluie", &[]));
        assert!(!en_boucle("s-gong", &[]));
        assert!(!en_boucle("l-pluie", &["l-pluie".into()]));
        assert!(en_boucle("s-gong", &["s-gong".into()]));
    }

    #[test]
    fn une_coupe_impossible_laisse_le_son_entier() {
        assert_eq!(plage(None, 100), 0..100);
        assert_eq!(plage(Some((0.0, 0.001)), 100), 0..48);
        assert_eq!(plage(Some((0.001, 9.0)), 100), 48..100);
        for coupe in [(5.0, 6.0), (1.0, 0.5), (f32::NAN, f32::NAN)] {
            assert_eq!(plage(Some(coupe), 100), 0..100, "{coupe:?}");
        }
    }

    #[test]
    fn un_son_tres_court_se_relance_au_lieu_de_s_arreter() {
        let en_cours = |longueur, boucle| EnCours {
            longueur,
            boucle,
            ..EnCours::default()
        };
        assert!(!s_arrete_au_clic(&en_cours(48_000, false)));
        assert!(s_arrete_au_clic(&en_cours(48_000, true)));
        assert!(s_arrete_au_clic(&en_cours(48_000 * 3, false)));
    }
}
