//! Les pages du milieu.
mod bruitages;
mod carte;
mod grille;
mod reglages;
mod vide;
mod voix;

#[cfg(not(windows))]
pub use bruitages::Filtre as FiltreBruitages;
pub use bruitages::PageBruitages;
pub use reglages::afficher as reglages;
pub use voix::PageVoix;

use super::{
    Contexte,
    theme::{CARTE_CLAIRE, GRIS, NUIT, OR, texte, titre},
};
use crate::etat::Action;
use eframe::egui::{Align, Button, Color32, Layout, RichText, Ui};

/// Titre de la page, et ses boutons à droite.
fn entete(ui: &mut Ui, nom: &str, outils: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(nom).font(titre(28.0)));
        ui.with_layout(Layout::right_to_left(Align::Center), outils)
    });
}

/// Ce qu'affiche un bouton de raccourci : son texte, son encre et son fond.
struct EtatRaccourci {
    attend: bool,
    texte: String,
    encre: Color32,
    fond: Color32,
}

impl EtatRaccourci {
    fn de(contexte: &Contexte, action: &Action, attente: &str, vide: &str) -> Self {
        let capture = contexte.etat.lire(&contexte.etat.capture);
        let attend = capture.as_ref() == Some(action);
        let touche = contexte.etat.raccourci(action);
        let (texte, encre) = match touche {
            _ if attend => (attente.into(), NUIT),
            Some(touche) => (touche.nom(), OR),
            None => (vide.into(), GRIS),
        };
        Self {
            attend,
            texte,
            encre,
            fond: if attend { OR } else { CARTE_CLAIRE },
        }
    }
}

/// Bouton de raccourci : un clic, puis la touche voulue.
fn bouton_raccourci(
    ui: &mut Ui,
    contexte: &Contexte,
    action: &Action,
    etat: EtatRaccourci,
    taille: f32,
) {
    let texte = RichText::new(etat.texte)
        .font(texte(taille))
        .color(etat.encre);
    let aide = "Clique, puis appuie sur la touche ou le bouton de souris. \
                Échap ou Suppr pour l'enlever.";
    let reponse = ui
        .add(Button::new(texte).fill(etat.fond))
        .on_hover_text(aide);
    if reponse.clicked()
        && let Ok(mut capture) = contexte.etat.capture.lock()
    {
        *capture = (!etat.attend).then(|| action.clone());
    }
}

pub fn raccourci(ui: &mut Ui, contexte: &Contexte, action: &Action) {
    let etat = EtatRaccourci::de(
        contexte,
        action,
        "Appuie sur une touche…",
        "Ajouter un raccourci",
    );
    bouton_raccourci(ui, contexte, action, etat, 14.5);
}

/// La même chose, là où la place manque.
fn raccourci_court(ui: &mut Ui, contexte: &Contexte, action: &Action) {
    let etat = EtatRaccourci::de(contexte, action, "Touche ?", "Raccourci");
    bouton_raccourci(ui, contexte, action, etat, 14.0);
}
