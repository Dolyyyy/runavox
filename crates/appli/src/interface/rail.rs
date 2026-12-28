//! Le rail de gauche : le nom de l'appli, les pages, et l'état du son.
use super::{
    Contexte, Page,
    composants::carre,
    icones,
    theme::{CARTE, GRIS, OR, PARCHEMIN, ROUGE, VERT, gras, texte, titre, voile},
};
use crate::etat::EtatAudio;
use eframe::egui::{
    Align, Align2, Color32, CursorIcon, Frame, Layout, Margin, Panel, RichText, Sense, Ui, Vec2,
    pos2, vec2,
};

impl Page {
    const TOUTES: [Self; 4] = [Self::Voix, Self::Bruitages, Self::Labo, Self::Reglages];

    fn nom(self) -> &'static str {
        match self {
            Self::Voix => "Voix",
            Self::Bruitages => "Bruitages",
            Self::Labo => "Labo",
            Self::Reglages => "Réglages",
        }
    }

    fn icone(self) -> &'static str {
        match self {
            Self::Voix => icones::VOIX,
            Self::Bruitages => icones::NOTES,
            Self::Labo => icones::CHAUDRON,
            Self::Reglages => icones::ENGRENAGES,
        }
    }
}

pub fn afficher(ui: &mut Ui, contexte: &mut Contexte) {
    enseigne(ui, contexte);
    for page in Page::TOUTES {
        onglet(ui, contexte, page);
    }
    Panel::bottom("statut")
        .resizable(false)
        .show_separator_line(false)
        .frame(Frame::new())
        .show(ui, |ui| {
            statut(ui, &contexte.etat.lire(&contexte.etat.audio));
        });
}

fn enseigne(ui: &mut Ui, contexte: &Contexte) {
    ui.add_space(6.0);
    let (cadre, _) = ui.allocate_exact_size(vec2(ui.available_width(), 46.0), Sense::hover());
    let (gauche, milieu) = (cadre.left(), cadre.center().y);
    let icone = carre(pos2(gauche + 20.0, milieu), 32.0);
    contexte
        .icones
        .peindre(ui.painter(), icones::FANTOME, icone, OR);
    ui.painter().text(
        pos2(gauche + 45.0, milieu),
        Align2::LEFT_CENTER,
        "Runavox",
        titre(24.0),
        PARCHEMIN,
    );
    ui.add_space(16.0);
}

fn onglet(ui: &mut Ui, contexte: &mut Contexte, page: Page) {
    let (cadre, reponse) = ui.allocate_exact_size(vec2(ui.available_width(), 44.0), Sense::click());
    let reponse = reponse.on_hover_cursor(CursorIcon::PointingHand);
    let ici = contexte.page == page;
    let peintre = ui.painter();
    if ici {
        peintre.rect_filled(cadre, 10.0, voile(OR, 0.16));
    } else if reponse.hovered() {
        peintre.rect_filled(cadre, 10.0, CARTE);
    }
    let (gauche, milieu) = (cadre.left(), cadre.center().y);
    let icone = carre(pos2(gauche + 24.0, milieu), 22.0);
    let encre = if ici { OR } else { GRIS };
    contexte.icones.peindre(peintre, page.icone(), icone, encre);
    peintre.text(
        pos2(gauche + 46.0, milieu),
        Align2::LEFT_CENTER,
        page.nom(),
        gras(17.0),
        if ici { OR } else { PARCHEMIN },
    );
    if reponse.clicked() {
        contexte.page = page;
    }
}

fn resumer(audio: &EtatAudio) -> (Color32, &str, &str) {
    if !audio.marche {
        let raison = audio.erreur.as_deref().unwrap_or("Ouverture du micro…");
        (ROUGE, "Son arrêté", raison)
    } else if audio.cable_occupe() {
        let suite = "Un autre programme tient le câble. Runavox réessaie tout seul.";
        (ROUGE, "Micro virtuel occupé", suite)
    } else if !audio.cable {
        let suite = "Le jeu ne t'entend pas encore transformé.";
        (OR, "Micro virtuel absent", suite)
    } else {
        let suite = "Dans le jeu, choisis le micro «\u{a0}CABLE Output\u{a0}».";
        (VERT, "Prêt", suite)
    }
}

fn statut(ui: &mut Ui, audio: &EtatAudio) {
    let (couleur, etat, suite) = resumer(audio);
    Frame::new()
        .fill(CARTE)
        .corner_radius(10)
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.with_layout(Layout::top_down(Align::Min), |ui| {
                ui.horizontal(|ui| {
                    let (point, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
                    ui.painter().circle_filled(point.center(), 5.0, couleur);
                    ui.label(RichText::new(etat).font(gras(15.0)))
                });
                ui.label(RichText::new(suite).font(texte(14.0)).color(GRIS))
            })
        });
}
