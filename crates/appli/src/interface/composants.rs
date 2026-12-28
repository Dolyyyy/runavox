//! Petits éléments réutilisés partout : boutons, puces, interrupteurs, blocs.
use super::{
    icones::Icones,
    theme::{
        CARTE, CARTE_CLAIRE, GRIS, NUIT, OR, OR_CLAIR, PARCHEMIN, SURVOL, TRAIT, gras, texte,
        titre, voile,
    },
};
use eframe::egui::{
    self, Align, Color32, CursorIcon, Frame, Galley, Id, Layout, Margin, Painter, Pos2, Rect,
    Response, RichText, Sense, Shape, Stroke, TextEdit, Ui, Vec2, pos2, vec2,
};
use runavox_moteur::unites::Decibels;
use std::{f32::consts::PI, sync::Arc};

/// Bouton plein, avec une icône si on en donne une.
#[must_use]
#[derive(Clone, Copy)]
pub struct Bouton<'a> {
    texte: &'a str,
    icone: Option<&'a str>,
    important: bool,
}

impl<'a> Bouton<'a> {
    pub fn new(texte: &'a str) -> Self {
        Self {
            texte,
            icone: None,
            important: false,
        }
    }

    pub fn icone(mut self, nom: &'a str) -> Self {
        self.icone = Some(nom);
        self
    }

    /// L'action attendue sur cet écran, en or. Une seule par groupe.
    pub fn important(mut self) -> Self {
        self.important = true;
        self
    }

    fn ecrit(&self, ui: &Ui) -> Arc<Galley> {
        ui.painter()
            .layout_no_wrap(self.texte.into(), gras(15.0), PARCHEMIN)
    }

    /// Place prise à l'écran, pour s'organiser avant de l'afficher.
    pub fn largeur(&self, ui: &Ui) -> f32 {
        let marge = if self.icone.is_some() { 50.0 } else { 26.0 };
        self.ecrit(ui).size().x + marge
    }

    pub fn afficher(&self, ui: &mut Ui, icones: &Icones) -> Response {
        let texte = self.ecrit(ui);
        let taille = vec2(self.largeur(ui), 34.0);
        let (cadre, reponse) = ui.allocate_exact_size(taille, Sense::click());
        let reponse = reponse.on_hover_cursor(CursorIcon::PointingHand);
        let (fond, encre) = match (self.important, reponse.hovered()) {
            (true, true) => (OR_CLAIR, NUIT),
            (true, false) => (OR, NUIT),
            (false, true) => (SURVOL, PARCHEMIN),
            (false, false) => (CARTE_CLAIRE, PARCHEMIN),
        };
        let peintre = ui.painter();
        peintre.rect_filled(cadre, 9.0, fond);
        let mut x = cadre.left() + 13.0;
        if let Some(nom) = self.icone {
            let centre = pos2(x + 9.0, cadre.center().y);
            icones.peindre(peintre, nom, carre(centre, 18.0), encre);
            x += 25.0;
        }
        let coin = pos2(x, cadre.center().y - texte.size().y / 2.0);
        peintre.galley_with_override_text_color(coin, texte, encre);
        reponse
    }
}

/// Petit bouton carré, avec une icône pour seul texte.
pub fn outil(ui: &mut Ui, icones: &Icones, icone: &str, aide: &str) -> Response {
    let (cadre, reponse) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::click());
    let reponse = reponse
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(aide);
    let utilisable = ui.is_enabled();
    let fond = if utilisable && reponse.hovered() {
        SURVOL
    } else {
        CARTE_CLAIRE
    };
    ui.painter().rect_filled(cadre, 9.0, fond);
    let place = carre(cadre.center(), 18.0);
    icones.peindre(ui.painter(), icone, place, PARCHEMIN);
    reponse
}

/// Disque cliquable posé à un endroit précis, avec ses couleurs au repos et au survol. À
/// l'appelant de peindre son symbole.
pub fn disque(
    ui: &Ui,
    peintre: &Painter,
    id: Id,
    centre: Pos2,
    rayon: f32,
    (repos, survol): (Color32, Color32),
) -> Response {
    let reponse = ui
        .interact(carre(centre, rayon * 2.0), id, Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    let vif = ui.ctx().animate_bool(id, reponse.hovered());
    peintre.circle_filled(centre, rayon + vif, repos.lerp_to_gamma(survol, vif));
    reponse
}

pub fn symbole_lecture(peintre: &Painter, centre: Pos2, rayon: f32, couleur: Color32) {
    let sommets = [vec2(-0.6, -0.95), vec2(1.0, 0.0), vec2(-0.6, 0.95)];
    let points = sommets.map(|sommet| centre + sommet * rayon).to_vec();
    peintre.add(Shape::convex_polygon(points, couleur, Stroke::NONE));
}

/// Petite flèche ouverte, vers la gauche (`cote` -1) ou la droite (1).
pub fn chevron(peintre: &Painter, centre: Pos2, rayon: f32, cote: f32, couleur: Color32) {
    let pointe = centre + vec2(rayon * 0.55 * cote, 0.0);
    let aile = |y: f32| centre + vec2(-rayon * 0.55 * cote, rayon * y);
    let ligne = vec![aile(-1.0), pointe, aile(1.0)];
    peintre.add(Shape::line(ligne, Stroke::new(1.8, couleur)));
}

pub fn symbole_arret(peintre: &Painter, centre: Pos2, rayon: f32, couleur: Color32) {
    peintre.rect_filled(carre(centre, rayon * 2.0), 2.0, couleur);
}

/// Interrupteur de la barre du bas : icône, nom et bascule.
pub struct Interrupteur<'a> {
    pub icone: &'a str,
    pub nom: &'a str,
    pub couleur: Color32,
    pub aide: &'a str,
}

impl Interrupteur<'_> {
    /// Vrai si on vient de cliquer dessus.
    pub fn afficher(&self, ui: &mut Ui, icones: &Icones, allume: bool) -> bool {
        let nom = ui
            .painter()
            .layout_no_wrap(self.nom.into(), gras(15.5), PARCHEMIN);
        let taille = vec2(nom.size().x + 98.0, 42.0);
        let (cadre, reponse) = ui.allocate_exact_size(taille, Sense::click());
        let reponse = reponse
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text(self.aide);
        let fond = if allume {
            voile(self.couleur, 0.18)
        } else if reponse.hovered() {
            CARTE_CLAIRE
        } else {
            CARTE
        };
        let peintre = ui.painter();
        peintre.rect_filled(cadre, 12.0, fond);
        let milieu = cadre.center().y;
        let encre = if allume { self.couleur } else { GRIS };
        let icone = carre(pos2(cadre.left() + 22.0, milieu), 22.0);
        icones.peindre(peintre, self.icone, icone, encre);
        let coin = pos2(cadre.left() + 41.0, milieu - nom.size().y / 2.0);
        peintre.galley(coin, nom, PARCHEMIN);
        let part = ui.ctx().animate_bool(reponse.id, allume);
        bascule(
            ui.painter(),
            pos2(cadre.right() - 28.0, milieu),
            part,
            allume.then_some(self.couleur),
        );
        reponse.clicked()
    }
}

/// La petite bascule, seule. `part` va de 0 (éteinte) à 1 (allumée).
pub fn bascule(peintre: &Painter, centre: Pos2, part: f32, allumee: Option<Color32>) {
    let cadre = Rect::from_center_size(centre, vec2(34.0, 18.0));
    peintre.rect_filled(cadre, 9.0, allumee.unwrap_or(TRAIT));
    let bouton = pos2(cadre.left() + 9.0 + 16.0 * part, cadre.center().y);
    peintre.circle_filled(bouton, 6.5, if allumee.is_some() { NUIT } else { GRIS });
}

/// Réglage à deux positions, sur toute la largeur. Vrai s'il vient de changer.
pub fn option(ui: &mut Ui, nom: &str, allumee: &mut bool) -> bool {
    let largeur = ui.available_width();
    let nom = ui
        .painter()
        .layout(nom.into(), texte(15.5), PARCHEMIN, largeur - 52.0);
    let taille = vec2(largeur, nom.size().y.max(20.0) + 8.0);
    let (cadre, reponse) = ui.allocate_exact_size(taille, Sense::click());
    let reponse = reponse.on_hover_cursor(CursorIcon::PointingHand);
    let coin = pos2(cadre.left(), cadre.center().y - nom.size().y / 2.0);
    ui.painter().galley(coin, nom, PARCHEMIN);
    if reponse.clicked() {
        *allumee = !*allumee;
    }
    let part = ui.ctx().animate_bool(reponse.id, *allumee);
    let place = pos2(cadre.right() - 18.0, cadre.center().y);
    bascule(ui.painter(), place, part, allumee.then_some(OR));
    reponse.clicked()
}

/// Puce de filtre. Vrai si on vient de la choisir.
pub fn puce(ui: &mut Ui, nom: &str, choisie: bool, couleur: Color32) -> bool {
    let encre = if choisie { NUIT } else { PARCHEMIN };
    let bouton = egui::Button::new(RichText::new(nom).font(gras(15.0)).color(encre))
        .fill(if choisie { couleur } else { CARTE })
        .corner_radius(16);
    ui.add(bouton).clicked()
}

/// Champ de recherche.
pub fn champ_recherche(ui: &mut Ui, saisie: &mut String, invite: &str, largeur: f32) {
    ui.add(
        TextEdit::singleline(saisie)
            .background_color(CARTE)
            .hint_text(invite)
            .desired_width(largeur)
            .margin(Margin::symmetric(12, 8)),
    );
}

/// Encadré avec un titre doré.
pub fn bloc(ui: &mut Ui, nom: &str, contenu: impl FnOnce(&mut Ui)) {
    Frame::new()
        .fill(CARTE)
        .corner_radius(14)
        .inner_margin(Margin::same(16))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.with_layout(Layout::top_down(Align::Min), |ui| {
                ui.label(RichText::new(nom).font(titre(17.0)).color(OR));
                ui.add_space(2.0);
                ui.push_id(nom, contenu);
            });
        });
    ui.add_space(6.0);
}

pub fn carre(centre: Pos2, cote: f32) -> Rect {
    Rect::from_center_size(centre, Vec2::splat(cote))
}

pub fn etoile(peintre: &Painter, centre: Pos2, rayon: f32, couleur: Color32, pleine: bool) {
    let sommets: Vec<Pos2> = (0..10)
        .map(|i| {
            let angle = PI * (i as f32 / 5.0 - 0.5);
            let distance = if i % 2 == 0 { rayon } else { rayon * 0.45 };
            centre + distance * Vec2::angled(angle)
        })
        .collect();
    if !pleine {
        peintre.add(Shape::closed_line(sommets, Stroke::new(1.3, couleur)));
        return;
    }
    // Une étoile n'est pas convexe : on peint ses cinq branches une par une.
    for i in (0..10).step_by(2) {
        let branche = vec![centre, sommets[(i + 9) % 10], sommets[i], sommets[i + 1]];
        peintre.add(Shape::convex_polygon(branche, couleur, Stroke::NONE));
    }
}

/// Place d'une amplitude sur une jauge, de 0 (silence) à 1 (saturation).
pub fn part_du_niveau(amplitude: f32) -> f32 {
    const PLANCHER: f32 = -54.0;
    (1.0 - Decibels::depuis_gain(amplitude).0 / PLANCHER).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_jauge_va_du_silence_a_la_saturation() {
        assert_eq!(part_du_niveau(0.0), 0.0);
        assert_eq!(part_du_niveau(1.0), 1.0);
        assert_eq!(part_du_niveau(4.0), 1.0);
        assert!((part_du_niveau(Decibels(-27.0).gain()) - 0.5).abs() < 1e-3);
    }
}
