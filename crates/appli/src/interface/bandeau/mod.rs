//! Les bandeaux du haut : ce qui demande une action avant de jouer.
mod micro;
mod mise_a_jour;

use super::{
    Contexte,
    composants::carre,
    icones::Icones,
    theme::{GRIS, OR, PARCHEMIN, TRAIT, gras, texte, voile},
};
use eframe::egui::{
    Align, Color32, Frame, Layout, Margin, Rect, Sense, Stroke, Ui, UiBuilder, pos2, vec2,
};

/// En dessous de cette largeur, l'icône laisse sa place au texte et les boutons se font courts.
const ETROIT: f32 = 600.0;
const MARGE: f32 = 14.0;

pub fn afficher(ui: &mut Ui, contexte: &mut Contexte) {
    mise_a_jour::afficher(ui, contexte);
    micro::afficher(ui, contexte);
}

fn etroit(ui: &Ui) -> bool {
    ui.available_width() < ETROIT
}

/// Un message sur toute la largeur, ses boutons à droite.
struct Bandeau<'a> {
    couleur: Color32,
    icone: &'a str,
    titre: &'a str,
    texte: &'a str,
    /// Avancement, de 0 à 1, sous le texte.
    avancement: Option<f32>,
    /// Place gardée à droite pour les boutons.
    boutons: f32,
}

impl Bandeau<'_> {
    /// `boutons` les pose de droite à gauche, `pied` ajoute une ligne tout en bas.
    fn afficher(
        &self,
        ui: &mut Ui,
        icones: &Icones,
        boutons: impl FnOnce(&mut Ui),
        pied: impl FnOnce(&mut Ui),
    ) {
        let etroit = etroit(ui);
        Frame::new()
            .fill(voile(self.couleur, 0.12))
            .stroke(Stroke::new(1.0, voile(self.couleur, 0.45)))
            .corner_radius(12)
            .inner_margin(Margin::symmetric(MARGE as i8, 12))
            .show(ui, |ui| {
                let cadre = self.message(ui, icones, etroit);
                let droite = cadre.with_min_x(cadre.right() - self.boutons);
                let mut enfant = ui.new_child(
                    UiBuilder::new()
                        .id_salt(self.titre)
                        .max_rect(droite)
                        .layout(Layout::right_to_left(Align::Center)),
                );
                boutons(&mut enfant);
                pied(ui);
            });
        ui.add_space(8.0);
    }

    /// Peint l'icône et les textes. Rend la place prise, boutons compris.
    fn message(&self, ui: &mut Ui, icones: &Icones, etroit: bool) -> Rect {
        let largeur = ui.available_width();
        let gauche = if etroit { 0.0 } else { 54.0 };
        let libre = largeur - gauche - self.boutons - MARGE;
        let titre = ui
            .painter()
            .layout(self.titre.into(), gras(16.5), PARCHEMIN, libre);
        let detail = ui
            .painter()
            .layout(self.texte.into(), texte(15.0), GRIS, libre);
        let barre = if self.avancement.is_some() { 14.0 } else { 0.0 };
        let hauteur = titre.size().y + 3.0 + detail.size().y + barre;
        let (cadre, _) = ui.allocate_exact_size(vec2(largeur, hauteur.max(40.0)), Sense::hover());
        let peintre = ui.painter();
        if !etroit {
            let centre = pos2(cadre.left() + 20.0, cadre.center().y);
            peintre.circle_filled(centre, 20.0, voile(self.couleur, 0.2));
            icones.peindre(peintre, self.icone, carre(centre, 25.0), self.couleur);
        }
        let coin = pos2(cadre.left() + gauche, cadre.center().y - hauteur / 2.0);
        let suite = coin + vec2(0.0, titre.size().y + 3.0);
        if let Some(part) = self.avancement {
            let place = suite + vec2(0.0, detail.size().y + 7.0);
            let rail = Rect::from_min_size(place, vec2(libre, 6.0));
            peintre.rect_filled(rail, 3.0, TRAIT);
            let faite = Rect::from_min_size(place, vec2(libre * part.clamp(0.0, 1.0), 6.0));
            peintre.rect_filled(faite, 3.0, OR);
        }
        peintre.galley(coin, titre, PARCHEMIN);
        peintre.galley(suite, detail, GRIS);
        cadre
    }
}
