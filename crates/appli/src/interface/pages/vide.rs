//! Ce qu'on montre quand un filtre ou une recherche ne donne aucune voix.
use crate::{
    interface::{
        composants::{Bouton, carre},
        icones::{self, Icones},
        recherche::Filtre,
        theme::{GRIS, OR, couleur_categorie, titre, voile},
    },
    voix::Categorie,
};
use eframe::egui::{Align, Color32, Layout, RichText, Sense, Ui, vec2};

/// Où mène un des boutons.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Suite {
    Labo,
    Coller,
    ToutVoir,
}

impl Suite {
    fn nom(self) -> &'static str {
        match self {
            Self::Labo => "Ouvrir le Labo",
            Self::Coller => "Coller un code",
            Self::ToutVoir => "Voir toutes les voix",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Vide {
    icone: &'static str,
    couleur: Color32,
    titre: &'static str,
    texte: &'static str,
    /// Le premier est mis en avant.
    suites: &'static [Suite],
}

impl Vide {
    pub const RECHERCHE: Self = Self {
        icone: icones::LOUPE,
        couleur: OR,
        titre: "Aucune voix trouvée",
        texte: "Essaie un autre mot, ou fabrique-la dans le Labo.",
        suites: &[Suite::ToutVoir, Suite::Labo],
    };

    pub fn du_filtre(filtre: Filtre) -> Self {
        match filtre {
            Filtre::Favoris => Self {
                icone: icones::ETOILE,
                couleur: OR,
                titre: "Pas encore de favori",
                texte: "Clique sur l'étoile d'une voix pour la retrouver ici.",
                suites: &[Suite::ToutVoir],
            },
            Filtre::Categorie(Categorie::Communaute) => Self {
                icone: icones::GROUPE,
                couleur: couleur_categorie(Categorie::Communaute),
                titre: "Les voix des joueurs arrivent ici",
                texte: "Sois parmi les premiers : fabrique une voix dans le Labo, enregistre-la, \
                        puis clique sur «\u{a0}Proposer à tous\u{a0}».",
                suites: &[Suite::Labo],
            },
            Filtre::Toutes | Filtre::Categorie(_) => Self {
                icone: icones::CHAUDRON,
                couleur: couleur_categorie(Categorie::MesVoix),
                titre: "Ta première voix t'attend",
                texte: "Fabrique-la dans le Labo, ou colle le code qu'on t'a envoyé.",
                suites: &[Suite::Labo, Suite::Coller],
            },
        }
    }

    /// Rend le bouton cliqué.
    pub fn afficher(&self, ui: &mut Ui, icones: &Icones) -> Option<Suite> {
        let hauteur = 250.0;
        ui.add_space(((ui.available_height() - hauteur) * 0.4).max(8.0));
        ui.vertical_centered(|ui| {
            let (cadre, _) = ui.allocate_exact_size(vec2(108.0, 108.0), Sense::hover());
            let peintre = ui.painter();
            for (rayon, force) in [(54.0, 0.06), (46.0, 0.14)] {
                peintre.circle_filled(cadre.center(), rayon, voile(self.couleur, force));
            }
            icones.peindre(
                peintre,
                self.icone,
                carre(cadre.center(), 56.0),
                self.couleur,
            );
            ui.add_space(4.0);
            ui.label(RichText::new(self.titre).font(titre(21.0)));
            ui.scope(|ui| {
                ui.set_max_width(400.0);
                ui.label(RichText::new(self.texte).color(GRIS));
            });
            ui.add_space(8.0);
            self.boutons(ui, icones)
        })
        .inner
    }

    fn boutons(&self, ui: &mut Ui, icones: &Icones) -> Option<Suite> {
        let boutons = self.suites.iter().enumerate().map(|(i, suite)| {
            let bouton = Bouton::new(suite.nom());
            (*suite, if i == 0 { bouton.important() } else { bouton })
        });
        let boutons: Vec<_> = boutons.collect();
        let ecart = ui.spacing().item_spacing.x;
        let largeur: f32 = boutons.iter().map(|(_, b)| b.largeur(ui) + ecart).sum();
        let mut choix = None;
        let taille = vec2(largeur - ecart, 34.0);
        ui.allocate_ui_with_layout(taille, Layout::left_to_right(Align::Center), |ui| {
            for (suite, bouton) in boutons {
                if bouton.afficher(ui, icones).clicked() {
                    choix = Some(suite);
                }
            }
        });
        choix
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chaque_ecran_vide_propose_quoi_faire() {
        let categories = [Categorie::Communaute, Categorie::MesVoix].map(Filtre::Categorie);
        let vides = [Filtre::Toutes, Filtre::Favoris]
            .into_iter()
            .chain(categories)
            .map(Vide::du_filtre)
            .chain([Vide::RECHERCHE]);
        for vide in vides {
            assert!(!vide.suites.is_empty(), "{}", vide.titre);
        }
    }
}
