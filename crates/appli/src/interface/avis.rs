//! Petit message qui passe en bas de l'écran.
use super::theme::{NUIT, OR, gras};
use crate::etat::Etat;
use eframe::egui::{self, Align2, Area, Frame, Id, Margin, RichText, vec2};
use std::time::Duration;

const DUREE: Duration = Duration::from_secs(4);

/// `des_sons` : la barre des bruitages est là, on se met au-dessus.
pub fn afficher(ctx: &egui::Context, etat: &Etat, des_sons: bool) {
    let Some((message, depuis)) = etat.lire(&etat.message) else {
        return;
    };
    if depuis.elapsed() >= DUREE {
        return;
    }
    Area::new(Id::unique("avis"))
        .anchor(
            Align2::CENTER_BOTTOM,
            vec2(0.0, if des_sons { -136.0 } else { -84.0 }),
        )
        .interactable(false)
        .show(ctx, |ui| {
            Frame::new()
                .fill(OR)
                .corner_radius(10)
                .inner_margin(Margin::symmetric(18, 10))
                .show(ui, |ui| {
                    ui.label(RichText::new(message).font(gras(16.0)).color(NUIT))
                })
        });
}
