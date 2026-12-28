//! Les trois interrupteurs de la phrase témoin.
use crate::{
    etat::Reglages,
    interface::{
        Contexte,
        composants::bascule,
        theme::{CARTE_CLAIRE, GRIS, OR, PARCHEMIN, SURVOL, gras, texte, voile},
    },
};
use eframe::egui::{Button, CursorIcon, Response, RichText, Sense, Ui, pos2, vec2};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OptionPhrase {
    AuClic,
    EnBoucle,
    EnJeu,
}

impl OptionPhrase {
    pub const TOUTES: [Self; 3] = [Self::AuClic, Self::EnBoucle, Self::EnJeu];

    fn nom(self) -> &'static str {
        match self {
            Self::AuClic => "Jouer quand je clique sur une voix",
            Self::EnBoucle => "En boucle",
            Self::EnJeu => "Envoyer aussi en jeu",
        }
    }

    fn nom_court(self) -> &'static str {
        match self {
            Self::AuClic => "Au clic",
            Self::EnBoucle => "En boucle",
            Self::EnJeu => "En jeu",
        }
    }

    fn aide(self) -> &'static str {
        match self {
            Self::AuClic => {
                "Chaque voix choisie dit ta phrase, et tes réglages s'entendent aussitôt"
            }
            Self::EnBoucle => "Ta phrase recommence jusqu'à ce que tu l'arrêtes",
            Self::EnJeu => {
                "Éteint, toi seul l'entends. Allumé, les autres l'entendent comme si tu parlais."
            }
        }
    }

    fn valeur(self, reglages: &mut Reglages) -> &mut bool {
        match self {
            Self::AuClic => &mut reglages.phrase_auto,
            Self::EnBoucle => &mut reglages.phrase_boucle,
            Self::EnJeu => &mut reglages.phrase_en_jeu,
        }
    }

    pub fn allumee(self, contexte: &Contexte) -> bool {
        *self.valeur(&mut contexte.etat.r())
    }

    fn basculer(self, contexte: &Contexte, joue: bool) {
        {
            let mut reglages = contexte.etat.r();
            let valeur = self.valeur(&mut reglages);
            *valeur = !*valeur;
        }
        contexte.etat.sauver();
        // Une lecture garde les choix de son départ : on la relance avec les nouveaux.
        if joue && self != Self::AuClic {
            contexte.etat.jouer_phrase();
        }
    }

    /// Version courte, posée dans la barre.
    pub fn puce(self, ui: &mut Ui, contexte: &Contexte, joue: bool) {
        let allumee = self.allumee(contexte);
        let (encre, fond) = if allumee {
            (OR, voile(OR, 0.18))
        } else {
            (GRIS, CARTE_CLAIRE)
        };
        let nom = RichText::new(self.nom_court())
            .font(gras(14.0))
            .color(encre);
        let reponse = ui.add(Button::new(nom).fill(fond).corner_radius(14));
        let bulle = |ui: &mut Ui| {
            ui.label(RichText::new(self.nom()).font(gras(15.0)));
            ui.label(RichText::new(self.aide()).color(GRIS));
        };
        if reponse.on_hover_ui(bulle).clicked() {
            self.basculer(contexte, joue);
        }
    }

    /// Version longue, avec son explication, dans la petite fenêtre des options.
    pub fn ligne(self, ui: &mut Ui, contexte: &Contexte, joue: bool) {
        let largeur = ui.available_width();
        let explication =
            ui.painter()
                .layout(self.aide().into(), texte(14.0), GRIS, largeur - 70.0);
        let hauteur = explication.size().y + 34.0;
        let (cadre, reponse) = ui.allocate_exact_size(vec2(largeur, hauteur), Sense::click());
        let reponse: Response = reponse.on_hover_cursor(CursorIcon::PointingHand);
        let peintre = ui.painter();
        if reponse.hovered() {
            peintre.rect_filled(cadre, 8.0, voile(SURVOL, 0.5));
        }
        let nom = peintre.layout_no_wrap(self.nom().into(), gras(15.5), PARCHEMIN);
        peintre.galley(cadre.min + vec2(10.0, 6.0), nom, PARCHEMIN);
        peintre.galley(cadre.min + vec2(10.0, 27.0), explication, GRIS);
        let allumee = self.allumee(contexte);
        let part = ui.ctx().animate_bool(reponse.id, allumee);
        let place = pos2(cadre.right() - 28.0, cadre.center().y);
        bascule(ui.painter(), place, part, allumee.then_some(OR));
        if reponse.clicked() {
            self.basculer(contexte, joue);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chaque_option_change_son_propre_reglage() {
        for option in OptionPhrase::TOUTES {
            let mut reglages = Reglages::default();
            let depart: Vec<bool> = OptionPhrase::TOUTES
                .iter()
                .map(|o| *o.valeur(&mut reglages))
                .collect();
            let valeur = option.valeur(&mut reglages);
            *valeur = !*valeur;
            for (autre, avant) in OptionPhrase::TOUTES.into_iter().zip(depart) {
                let change = *autre.valeur(&mut reglages) != avant;
                assert_eq!(change, autre == option, "{option:?} et {autre:?}");
            }
        }
    }

    #[test]
    fn la_phrase_ne_part_pas_en_jeu_sans_le_demander() {
        assert!(!*OptionPhrase::EnJeu.valeur(&mut Reglages::default()));
    }
}
