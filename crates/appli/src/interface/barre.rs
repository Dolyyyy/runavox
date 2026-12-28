//! La barre du bas : transformer, s'écouter, se couper, et les niveaux.
use super::{
    Contexte, Niveaux,
    composants::{Interrupteur, part_du_niveau},
    icones, lecteur,
    theme::{GRIS, OR, ROUGE, TRAIT, VERT, texte},
};
use crate::etat::Action;
use eframe::egui::{Align, Align2, Color32, Layout, Rect, Sense, Ui, pos2, vec2};
use std::sync::atomic::Ordering::Relaxed;

pub fn afficher(ui: &mut Ui, contexte: &mut Contexte) {
    ui.horizontal_centered(|ui| {
        interrupteurs(ui, contexte);
        lecteur::afficher(ui, contexte);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            jauges(ui, contexte.niveaux)
        });
    });
}

fn interrupteurs(ui: &mut Ui, contexte: &Contexte) {
    let etat = &contexte.etat;
    let (actif, ecoute) = {
        let reglages = etat.r();
        (reglages.actif, reglages.ecoute)
    };
    let muet = etat.partage.muet.load(Relaxed);
    let tous = [
        (
            actif,
            Action::Transformer,
            Interrupteur {
                icone: icones::MAGIE,
                nom: "Transformer ma voix",
                couleur: OR,
                aide: "Coupé, le jeu entend ta vraie voix",
            },
        ),
        (
            ecoute,
            Action::Ecouter,
            Interrupteur {
                icone: icones::OREILLE,
                nom: "M'écouter",
                couleur: VERT,
                aide: "Entends ta voix transformée dans ton casque. \
                       Avec des haut-parleurs, ça siffle !",
            },
        ),
        (
            muet,
            Action::Muet,
            Interrupteur {
                icone: icones::MICRO,
                nom: "Micro coupé",
                couleur: ROUGE,
                aide: "Plus personne ne t'entend. Les bruitages passent toujours.",
            },
        ),
    ];
    for (allume, action, interrupteur) in tous {
        if interrupteur.afficher(ui, &contexte.icones, allume) {
            etat.faire(&action, true);
        }
    }
}

fn jauges(ui: &mut Ui, niveaux: Niveaux) {
    let largeur = ui.available_width().clamp(60.0, 190.0);
    let (cadre, _) = ui.allocate_exact_size(vec2(largeur, 40.0), Sense::hover());
    let haut = cadre.top();
    let gauche = cadre.with_max_y(haut + 22.0).with_min_y(haut);
    jauge(ui, gauche, "Micro", niveaux.micro, GRIS);
    let dessous = gauche.translate(vec2(0.0, 18.0));
    jauge(ui, dessous, "Sortie", niveaux.sortie, OR);
}

fn jauge(ui: &Ui, cadre: Rect, nom: &str, amplitude: f32, couleur: Color32) {
    /// Au-dessus, le son va saturer.
    const FORT: f32 = 0.93;
    let peintre = ui.painter();
    let milieu = cadre.center().y;
    peintre.text(
        pos2(cadre.left(), milieu),
        Align2::LEFT_CENTER,
        nom,
        texte(13.0),
        GRIS,
    );
    let rail = Rect::from_min_max(
        pos2(cadre.left() + 44.0, milieu - 3.0),
        pos2(cadre.right(), milieu + 3.0),
    );
    peintre.rect_filled(rail, 3.0, TRAIT);
    let rempli = rail.with_max_x(rail.left() + rail.width() * part_du_niveau(amplitude));
    peintre.rect_filled(rempli, 3.0, if amplitude > FORT { ROUGE } else { couleur });
}
