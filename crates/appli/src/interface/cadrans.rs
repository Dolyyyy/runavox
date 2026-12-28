//! Tout ce qui se tourne ou se glisse : arcs, boutons ronds et curseurs.
use super::theme::{GRIS, OR, PARCHEMIN, TRAIT, gras, texte};
use eframe::egui::{
    self, Align, Color32, CursorIcon, Layout, Painter, Pos2, Rect, Response, RichText, Sense,
    Shape, Stroke, Ui, Vec2, pos2, vec2,
};
use runavox_moteur::genres::{Reglage, Unite};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Un cadran part d'en bas à gauche et fait trois quarts de tour.
const DEBUT: f32 = PI * 0.75;
const TOUR: f32 = PI * 1.5;

/// Angle, en radians, d'une position de 0 à 1 sur un cadran.
pub fn angle(position: f32) -> f32 {
    DEBUT + TOUR * position
}

/// Point du cadran à cette position.
pub fn point(centre: Pos2, rayon: f32, position: f32) -> Pos2 {
    centre + rayon * Vec2::angled(angle(position))
}

/// Trait le long du cadran, d'une position à une autre.
pub fn arc(peintre: &Painter, centre: Pos2, rayon: f32, de: f32, vers: f32, trait_: Stroke) {
    arc_angles(peintre, centre, rayon, angle(de), angle(vers), trait_);
}

fn arc_angles(peintre: &Painter, centre: Pos2, rayon: f32, de: f32, vers: f32, trait_: Stroke) {
    let morceaux = ((vers - de).abs() * 14.0).ceil().max(2.0) as usize;
    let points = (0..=morceaux)
        .map(|i| de + (vers - de) * i as f32 / morceaux as f32)
        .map(|angle| centre + rayon * Vec2::angled(angle))
        .collect();
    peintre.add(Shape::line(points, trait_));
}

/// Cercle qui se remplit depuis le haut, dans le sens des aiguilles d'une montre.
pub fn anneau(peintre: &Painter, centre: Pos2, rayon: f32, part: f32, couleur: Color32) {
    let plume = Stroke::new(2.0, couleur);
    arc_angles(
        peintre,
        centre,
        rayon,
        -FRAC_PI_2,
        TAU * part - FRAC_PI_2,
        plume,
    );
}

/// Symbole marche/arrêt.
pub fn symbole_marche(peintre: &Painter, centre: Pos2, rayon: f32, couleur: Color32) {
    let plume = Stroke::new(1.8, couleur);
    arc_angles(
        peintre,
        centre,
        rayon,
        0.6 - FRAC_PI_2,
        PI * 1.5 - 0.6,
        plume,
    );
    let barre = [
        centre - vec2(0.0, rayon + 1.5),
        centre - vec2(0.0, rayon * 0.1),
    ];
    peintre.line_segment(barre, plume);
}

/// Un réglage sur toute la largeur : son nom, sa valeur, et de quoi le changer. Un double clic
/// remet `depart`. Vrai si la valeur a changé.
pub fn curseur(ui: &mut Ui, reglage: &Reglage, valeur: &mut f32, depart: f32) -> bool {
    if let Unite::Choix(noms) = reglage.unite {
        return liste(ui, reglage, noms, valeur);
    }
    let reponse = ui
        .push_id(reglage.nom, |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.horizontal(|ui| {
                ui.label(RichText::new(reglage.nom).font(texte(15.5)));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let ecrit = RichText::new(reglage.ecrire(*valeur));
                    ui.label(ecrit.font(gras(14.5)).color(GRIS))
                })
            });
            let mut position = reglage.position(*valeur);
            let reponse = Glissiere::pour(reglage, depart).afficher(ui, &mut position);
            if reponse.changed() {
                *valeur = reglage.valeur(position);
            }
            reponse
        })
        .inner;
    let change = reponse.changed();
    if !reglage.aide.is_empty() {
        reponse.on_hover_text(reglage.aide);
    }
    change
}

fn liste(ui: &mut Ui, reglage: &Reglage, noms: &[&str], valeur: &mut f32) -> bool {
    let avant = *valeur;
    ui.label(RichText::new(reglage.nom).font(texte(15.5)));
    egui::ComboBox::from_id_salt(reglage.nom)
        .width(ui.available_width() - 4.0)
        .selected_text(reglage.ecrire(*valeur))
        .show_ui(ui, |ui| {
            for (i, nom) in noms.iter().enumerate() {
                ui.selectable_value(valeur, i as f32, *nom);
            }
        });
    avant != *valeur
}

/// Position du zéro sur un réglage qui va de moins à plus, sinon son début.
pub fn origine(reglage: &Reglage) -> f32 {
    if reglage.min < 0.0 && reglage.max > 0.0 {
        reglage.position(0.0)
    } else {
        0.0
    }
}

/// Barre horizontale à glisser, de 0 à 1.
pub struct Glissiere {
    /// D'où part la partie dorée.
    origine: f32,
    depart: f32,
}

impl Glissiere {
    /// En dessous de cet écart, la poignée se cale sur la valeur de départ.
    const AIMANT: f32 = 0.012;

    pub fn pour(reglage: &Reglage, depart: f32) -> Self {
        Self {
            origine: origine(reglage),
            depart: reglage.position(depart),
        }
    }

    pub fn afficher(&self, ui: &mut Ui, position: &mut f32) -> Response {
        let taille = vec2(ui.available_width(), 20.0);
        let (cadre, mut reponse) = ui.allocate_exact_size(taille, Sense::click_and_drag());
        let rail = cadre.shrink2(vec2(8.0, 0.0));
        let avant = *position;
        if reponse.double_clicked() {
            *position = self.depart;
        } else if (reponse.dragged() || reponse.is_pointer_button_down_on())
            && let Some(souris) = reponse.interact_pointer_pos()
        {
            *position = ((souris.x - rail.left()) / rail.width()).clamp(0.0, 1.0);
            if (*position - self.depart).abs() < Self::AIMANT {
                *position = self.depart;
            }
        }
        if *position != avant {
            reponse.mark_changed();
        }
        let vive = reponse.hovered() || reponse.dragged();
        self.peindre(ui.painter(), rail, *position, vive);
        reponse.on_hover_cursor(CursorIcon::PointingHand)
    }

    fn peindre(&self, peintre: &Painter, rail: Rect, position: f32, vive: bool) {
        let place = |p: f32| rail.left() + rail.width() * p;
        let y = rail.center().y;
        let barre = |de: f32, vers: f32| {
            Rect::from_min_max(pos2(de.min(vers), y - 2.5), pos2(de.max(vers), y + 2.5))
        };
        peintre.rect_filled(barre(rail.left(), rail.right()), 2.5, TRAIT);
        peintre.rect_filled(barre(place(self.origine), place(position)), 2.5, OR);
        let (rayon, couleur) = if vive { (8.0, PARCHEMIN) } else { (7.0, OR) };
        peintre.circle_filled(pos2(place(position), y), rayon, couleur);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use runavox_moteur::genres::Genre;

    #[test]
    fn le_cadran_va_d_en_bas_a_gauche_a_en_bas_a_droite() {
        let bout = |position| point(Pos2::ZERO, 1.0, position);
        assert!(bout(0.0).x < -0.7 && bout(0.0).y > 0.7);
        assert!(bout(0.5).x.abs() < 1e-5 && bout(0.5).y < -0.99);
        assert!(bout(1.0).x > 0.7 && bout(1.0).y > 0.7);
    }

    #[test]
    fn un_reglage_signe_part_du_milieu() {
        assert_eq!(origine(&Genre::Hauteur.reglages()[0]), 0.5);
        assert_eq!(origine(&Genre::Salle.reglages()[0]), 0.0);
    }
}
