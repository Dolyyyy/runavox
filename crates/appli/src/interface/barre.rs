//! La barre du bas : transformer, s'écouter, se couper, la phrase témoin et les niveaux.
use super::{
    Contexte, Niveaux,
    composants::{Interrupteur, part_du_niveau},
    icones,
    lecteur::Lecteur,
    theme::{GRIS, OR, ROUGE, TRAIT, VERT, texte},
};
use crate::etat::Action;
use eframe::egui::{Align, Align2, Color32, Layout, Rect, Sense, Ui, pos2, vec2};
use std::sync::atomic::Ordering::Relaxed;

/// Ce que la largeur de la fenêtre permet de montrer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Place {
    Serree,
    Normale,
    Large,
}

impl Place {
    fn pour(largeur: f32) -> Self {
        match largeur {
            ..1100.0 => Self::Serree,
            ..1450.0 => Self::Normale,
            _ => Self::Large,
        }
    }
}

pub fn afficher(ui: &mut Ui, contexte: &Contexte, lecteur: &mut Lecteur) {
    let place = Place::pour(ui.available_width());
    ui.horizontal_centered(|ui| {
        interrupteurs(ui, contexte, place);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            match place {
                Place::Serree => jauges_debout(ui, contexte.niveaux),
                Place::Normale => jauges(ui, contexte.niveaux, 150.0),
                Place::Large => jauges(ui, contexte.niveaux, 200.0),
            }
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                lecteur.afficher(ui, contexte);
            });
        });
    });
}

fn interrupteurs(ui: &mut Ui, contexte: &Contexte, place: Place) {
    let etat = &contexte.etat;
    let (actif, ecoute) = {
        let reglages = etat.r();
        (reglages.actif, reglages.ecoute)
    };
    let muet = etat.partage.muet.load(Relaxed);
    let selon = |entier, court| if place == Place::Large { entier } else { court };
    let transformer = Interrupteur {
        icone: icones::MAGIE,
        nom: selon("Transformer ma voix", "Transformer"),
        couleur: OR,
        aide: "Coupé, le jeu entend ta vraie voix",
    };
    let ecouter = Interrupteur {
        icone: icones::OREILLE,
        nom: "M'écouter",
        couleur: VERT,
        aide: "Entends ta voix transformée dans ton casque. Avec des haut-parleurs, ça siffle !",
    };
    let couper = Interrupteur {
        icone: icones::MICRO,
        nom: selon("Micro coupé", "Muet"),
        couleur: ROUGE,
        aide: "Plus personne ne t'entend. Les bruitages passent toujours.",
    };
    for (allume, action, interrupteur) in [
        (actif, Action::Transformer, transformer),
        (ecoute, Action::Ecouter, ecouter),
        (muet, Action::Muet, couper),
    ] {
        if interrupteur.afficher(ui, &contexte.icones, allume) {
            etat.faire(&action, true);
        }
    }
}

/// Couleur d'une jauge : rouge juste avant que le son sature.
fn encre(amplitude: f32, couleur: Color32) -> Color32 {
    if amplitude > 0.93 { ROUGE } else { couleur }
}

fn jauges(ui: &mut Ui, niveaux: Niveaux, largeur: f32) {
    let (cadre, _) = ui.allocate_exact_size(vec2(largeur, 40.0), Sense::hover());
    let ligne = cadre.with_max_y(cadre.top() + 22.0);
    jauge(ui, ligne, "Micro", niveaux.micro, GRIS);
    let dessous = ligne.translate(vec2(0.0, 18.0));
    jauge(ui, dessous, "Sortie", niveaux.sortie, OR);
}

fn jauge(ui: &Ui, cadre: Rect, nom: &str, amplitude: f32, couleur: Color32) {
    let peintre = ui.painter();
    let milieu = cadre.center().y;
    let place = pos2(cadre.left(), milieu);
    peintre.text(place, Align2::LEFT_CENTER, nom, texte(13.0), GRIS);
    let rail = Rect::from_min_max(
        pos2(cadre.left() + 44.0, milieu - 3.0),
        pos2(cadre.right(), milieu + 3.0),
    );
    peintre.rect_filled(rail, 3.0, TRAIT);
    let rempli = rail.with_max_x(rail.left() + rail.width() * part_du_niveau(amplitude));
    peintre.rect_filled(rempli, 3.0, encre(amplitude, couleur));
}

/// Les deux mêmes jauges, debout et sans nom, quand la fenêtre est petite.
fn jauges_debout(ui: &mut Ui, niveaux: Niveaux) {
    let (cadre, reponse) = ui.allocate_exact_size(vec2(20.0, 40.0), Sense::hover());
    let colonne = cadre.with_max_x(cadre.left() + 6.0);
    for (decalage, amplitude, couleur) in [(2.0, niveaux.micro, GRIS), (12.0, niveaux.sortie, OR)] {
        let rail = colonne.translate(vec2(decalage, 0.0));
        ui.painter().rect_filled(rail, 3.0, TRAIT);
        let rempli = rail.with_min_y(rail.bottom() - rail.height() * part_du_niveau(amplitude));
        ui.painter()
            .rect_filled(rempli, 3.0, encre(amplitude, couleur));
    }
    reponse.on_hover_text("À gauche ton micro, à droite ce qui sort");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_barre_s_adapte_a_la_fenetre() {
        assert_eq!(Place::pour(952.0), Place::Serree);
        assert_eq!(Place::pour(1192.0), Place::Normale);
        assert_eq!(Place::pour(1892.0), Place::Large);
    }
}
