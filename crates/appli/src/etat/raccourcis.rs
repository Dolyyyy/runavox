//! Les raccourcis clavier et souris, et ce qu'ils déclenchent.
use super::{Etat, Public, reglages::Action};
use crate::{
    coeur::{Ordre, verrou},
    touches::{ECHAP, SUPPR, Touche},
};
use std::sync::atomic::Ordering::Relaxed;

/// Le raccourci qui répond à cet appui. Maj ou Ctrl peuvent être enfoncés pour courir : on
/// accepte les touches en plus, en préférant le raccourci le plus précis.
fn repondre(raccourcis: &[(Action, Touche)], appui: Touche) -> Option<&Action> {
    raccourcis
        .iter()
        .filter(|(_, touche)| touche.comprise_dans(appui))
        .max_by_key(|(_, touche)| touche.precision())
        .map(|(action, _)| action)
}

impl Etat {
    pub fn raccourci(&self, action: &Action) -> Option<Touche> {
        self.r()
            .touches
            .iter()
            .find(|(autre, _)| autre == action)
            .map(|(_, touche)| *touche)
    }

    /// Appelé à chaque touche enfoncée ou relâchée, même fenêtre réduite.
    pub(super) fn touche(&self, touche: Touche, enfoncee: bool) {
        if enfoncee {
            self.enfoncer(touche);
        } else {
            self.relacher(touche);
        }
    }

    fn enfoncer(&self, touche: Touche) {
        let attendue = verrou(&self.capture).take();
        if let Some(action) = attendue {
            self.attribuer(action, touche);
            return;
        }
        if self.saisie.load(Relaxed) {
            return;
        }
        let action = repondre(&self.r().touches, touche).cloned();
        if let Some(action) = action {
            if action == Action::Maintenir {
                *verrou(&self.maintenue) = Some(touche.vk);
            }
            self.faire(&action, true);
        }
    }

    /// Seule la touche qui a commencé un maintien le termine, quoi qu'il se passe entre-temps.
    fn relacher(&self, touche: Touche) {
        let finit = verrou(&self.maintenue).take_if(|vk| *vk == touche.vk);
        if finit.is_some() {
            self.faire(&Action::Maintenir, false);
        }
    }

    /// Échap et Suppr enlèvent le raccourci. Une touche ne sert qu'à une action.
    fn attribuer(&self, action: Action, touche: Touche) {
        {
            let raccourcis = &mut self.r().touches;
            raccourcis.retain(|(autre, prise)| *autre != action && *prise != touche);
            if !matches!(touche.vk, ECHAP | SUPPR) {
                raccourcis.push((action, touche));
            }
        }
        self.sauver();
        self.repeindre();
    }

    /// `enfoncee` ne compte que pour `Maintenir`, qui s'arrête quand on relâche.
    pub fn faire(&self, action: &Action, enfoncee: bool) {
        match action {
            Action::Transformer => {
                let mut reglages = self.r();
                reglages.actif = !reglages.actif;
            }
            Action::Maintenir => self.r().actif = enfoncee,
            Action::Ecouter => {
                let mut reglages = self.r();
                reglages.ecoute = !reglages.ecoute;
            }
            Action::Muet => {
                self.partage.muet.fetch_xor(true, Relaxed);
            }
            Action::StopSons => self.ordre(Ordre::ToutArreter),
            Action::Hasard => return self.choisir_au_hasard(),
            Action::Son(id) => return self.jouer(id, Public::ToutLeMonde),
            Action::Voix(id) => {
                let mut reglages = self.r();
                if reglages.voix != *id || !reglages.actif {
                    drop(reglages);
                    return self.choisir(id);
                }
                // La même touche une seconde fois rend la voix normale.
                reglages.actif = false;
            }
        }
        self.appliquer();
        self.repeindre();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const F5: u16 = 0x74;

    fn touche(ctrl: bool, alt: bool, maj: bool) -> Touche {
        Touche {
            vk: F5,
            ctrl,
            alt,
            maj,
        }
    }

    #[test]
    fn le_raccourci_le_plus_precis_gagne() {
        let raccourcis = [
            (Action::Ecouter, touche(true, true, false)),
            (Action::Muet, touche(false, false, false)),
            (Action::Hasard, touche(true, false, false)),
        ];
        let reponse = |ctrl, alt, maj| repondre(&raccourcis, touche(ctrl, alt, maj)).cloned();
        assert_eq!(reponse(false, false, false), Some(Action::Muet));
        assert_eq!(reponse(true, false, false), Some(Action::Hasard));
        assert_eq!(reponse(true, true, false), Some(Action::Ecouter));
        // Courir avec Maj n'empêche rien.
        assert_eq!(reponse(false, false, true), Some(Action::Muet));
        assert_eq!(reponse(true, false, true), Some(Action::Hasard));
    }

    #[test]
    fn un_raccourci_a_deux_touches_demande_les_deux() {
        let raccourcis = [(Action::Muet, touche(true, false, false))];
        assert_eq!(repondre(&raccourcis, touche(false, false, true)), None);
    }
}
