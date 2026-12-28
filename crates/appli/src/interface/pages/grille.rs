//! Taille des cartes de la page Voix : elles grandissent avec l'écran, sans laisser de vide.
use eframe::egui::{Vec2, vec2};

pub const ECART: f32 = 12.0;
/// Largeur d'une carte à l'échelle 1.
const CARTE: f32 = 154.0;
/// Largeur visée dans la petite fenêtre et en plein écran.
const VISEES: (f32, f32) = (150.0, 200.0);
/// Largeurs de page qui leur correspondent.
const PAGES: (f32, f32) = (480.0, 1300.0);
/// À partir de cette échelle, la description a sa place sous le nom.
const AVEC_DESCRIPTION: f32 = 1.2;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Grille {
    pub colonnes: usize,
    pub carte: Vec2,
    pub echelle: f32,
}

impl Grille {
    pub fn calculer(largeur: f32) -> Self {
        let part = ((largeur - PAGES.0) / (PAGES.1 - PAGES.0)).clamp(0.0, 1.0);
        let visee = VISEES.0 + (VISEES.1 - VISEES.0) * part;
        let colonnes = ((largeur + ECART) / (visee + ECART)).round().max(1.0);
        let cote = ((largeur - ECART * (colonnes - 1.0)) / colonnes).max(1.0);
        let echelle = (cote / CARTE).clamp(1.0, 1.45);
        let texte = if echelle >= AVEC_DESCRIPTION {
            34.0
        } else {
            0.0
        };
        Self {
            colonnes: colonnes as usize,
            carte: vec2(cote, 128.0 * echelle + 14.0 + texte),
            echelle,
        }
    }

    pub fn decrit(&self) -> bool {
        self.echelle >= AVEC_DESCRIPTION
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_cartes_remplissent_toute_la_largeur() {
        for largeur in (300..2600).step_by(7).map(|l| l as f32) {
            let grille = Grille::calculer(largeur);
            let colonnes = grille.colonnes as f32;
            let prise = colonnes * grille.carte.x + (colonnes - 1.0) * ECART;
            assert!((prise - largeur).abs() < 0.5, "{largeur} : {prise} occupés");
            assert!(grille.carte.x >= 120.0, "{largeur} : {grille:?}");
        }
    }

    #[test]
    fn un_grand_ecran_donne_de_plus_grandes_cartes() {
        let (petite, grande) = (Grille::calculer(480.0), Grille::calculer(1330.0));
        assert_eq!((petite.colonnes, grande.colonnes), (3, 6));
        assert!(grande.carte.x > petite.carte.x * 1.25);
        assert!(grande.decrit() && !petite.decrit());
    }

    #[test]
    fn une_page_minuscule_garde_une_colonne() {
        assert_eq!(Grille::calculer(20.0).colonnes, 1);
    }
}
