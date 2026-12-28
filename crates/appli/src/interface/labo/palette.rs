//! La palette du bas : les effets rangés par famille, à cliquer ou à glisser sur la toile.
use super::{Glisse, Labo, teinte};
use crate::{
    interface::{
        Contexte,
        composants::{carre, champ_recherche},
        icones,
        recherche::correspond,
        theme::{CARTE_CLAIRE, GRIS, PANNEAU, PARCHEMIN, TOILE, TRAIT, texte, titre, voile},
    },
    noeuds::{FAMILLES, Famille, MODELES, Modele, Recette},
};
use eframe::egui::{
    Align, Color32, CursorIcon, Id, Layout, Rect, RichText, ScrollArea, Sense, Stroke, StrokeKind,
    Ui, UiBuilder, pos2, vec2,
};

/// Ce que la barre des familles cache de la toile, marges comprises.
const HAUTEUR_BARRE: f32 = 66.0;
/// Largeur d'une famille dans la barre, quand il y a la place.
const CASE: f32 = 58.0;
/// Les familles, et le dé au bout.
const CASES: f32 = FAMILLES.len() as f32 + 1.0;

/// Hauteur du panneau ouvert : il laisse toujours voir une ligne de pastilles.
fn hauteur_panneau(toile: f32) -> f32 {
    (toile - 190.0).clamp(150.0, 262.0)
}

/// Ce que la palette cache en bas de la toile.
pub fn hauteur_occupee(toile: f32, ouverte: bool) -> f32 {
    if ouverte {
        HAUTEUR_BARRE + 18.0 + hauteur_panneau(toile)
    } else {
        HAUTEUR_BARRE
    }
}

impl Labo {
    pub(super) fn palette(
        &mut self,
        ui: &mut Ui,
        contexte: &Contexte,
        zone: Rect,
        recette: &mut Recette,
    ) {
        let case = ((zone.width() - 36.0) / CASES).min(CASE);
        let barre = Rect::from_center_size(
            pos2(zone.center().x, zone.bottom() - 38.0),
            vec2(case * CASES + 20.0, 54.0),
        );
        if let Some(famille) = self.famille {
            let hauteur = hauteur_panneau(zone.height());
            let largeur = (zone.width() - 28.0).min(850.0);
            let coin = pos2(
                zone.center().x - largeur / 2.0,
                barre.top() - 10.0 - hauteur,
            );
            let cadre = Rect::from_min_size(coin, vec2(largeur, hauteur));
            // Rien ne dépasse entre le panneau et la barre.
            let dessous = Rect::from_min_max(pos2(cadre.left(), cadre.center().y), barre.max);
            ui.painter().rect_filled(dessous, 0.0, TOILE);
            self.effets(ui, contexte, cadre, famille, recette);
        }
        self.familles(ui, contexte, barre, recette);
    }

    /// Le panneau ouvert : les effets d'une famille, ou ceux qui répondent à la recherche.
    fn effets(
        &mut self,
        ui: &mut Ui,
        contexte: &Contexte,
        cadre: Rect,
        famille: Famille,
        recette: &mut Recette,
    ) {
        // Ce qui est dessous ne doit pas recevoir les clics.
        ui.interact(cadre, Id::unique("palette"), Sense::click_and_drag());
        encadrer(ui, cadre, 16.0);
        let mut enfant = ui.new_child(
            UiBuilder::new()
                .id_salt("effets")
                .max_rect(cadre.shrink2(vec2(18.0, 14.0)))
                .layout(Layout::top_down(Align::Min)),
        );
        let ui = &mut enfant;
        let cherche = !self.recherche.trim().is_empty();
        let (nom, couleur) = if cherche {
            ("Résultats", PARCHEMIN)
        } else {
            (famille.nom(), teinte(famille))
        };
        ui.horizontal(|ui| {
            ui.label(RichText::new(nom).font(titre(18.0)).color(couleur));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                champ_recherche(ui, &mut self.recherche, "Rechercher un effet", 210.0);
            })
        });
        ui.add_space(4.0);
        let trouves: Vec<&'static Modele> = MODELES
            .iter()
            .filter(|modele| match cherche {
                true => correspond(&self.recherche, &[modele.nom, modele.description]),
                false => modele.famille == famille,
            })
            .collect();
        if trouves.is_empty() {
            ui.label(RichText::new("Aucun effet ne correspond.").color(GRIS));
        }
        self.grille(ui, contexte, &trouves, recette);
    }

    fn grille(
        &mut self,
        ui: &mut Ui,
        contexte: &Contexte,
        modeles: &[&'static Modele],
        recette: &mut Recette,
    ) {
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            let largeur = ui.available_width() - 6.0;
            let colonnes = (largeur / 98.0).floor().max(1.0);
            for rangee in modeles.chunks(colonnes as usize) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    for modele in rangee {
                        self.effet(ui, contexte, modele, largeur / colonnes, recette);
                    }
                });
            }
        });
    }

    fn effet(
        &mut self,
        ui: &mut Ui,
        contexte: &Contexte,
        modele: &'static Modele,
        largeur: f32,
        recette: &mut Recette,
    ) {
        let (cadre, reponse) = ui.allocate_exact_size(vec2(largeur, 92.0), Sense::click_and_drag());
        if !ui.is_rect_visible(cadre) {
            return;
        }
        let reponse = reponse.on_hover_cursor(CursorIcon::PointingHand);
        let vif = ui.ctx().animate_bool(reponse.id, reponse.hovered());
        peindre_effet(ui, contexte, modele, cadre, vif);
        if reponse.drag_started() {
            self.glisse = Some(Glisse::Nouveau(modele));
        }
        if reponse.on_hover_text(modele.description).clicked() {
            let endroit = self.insertion.unwrap_or(recette.noeuds.len());
            self.poser(contexte, recette, modele, endroit);
        }
    }

    /// La barre des familles, avec le dé au bout.
    fn familles(&mut self, ui: &Ui, contexte: &Contexte, barre: Rect, recette: &mut Recette) {
        ui.interact(barre, Id::unique("familles"), Sense::click());
        encadrer(ui, barre, 27.0);
        for (i, famille) in FAMILLES.into_iter().enumerate() {
            let ouverte = self.famille == Some(famille);
            let dessin = (famille.nom(), famille.icone(), teinte(famille));
            if case(ui, contexte, barre, i, dessin, ouverte) {
                self.famille = if ouverte { None } else { Some(famille) };
                self.recherche.clear();
            }
        }
        let de = ("Voix au hasard", icones::DE, PARCHEMIN);
        if case(ui, contexte, barre, FAMILLES.len(), de, false) {
            *recette = Recette {
                gain: 0.0,
                ..self.tirer()
            };
            self.selection = None;
        }
    }
}

fn encadrer(ui: &Ui, cadre: Rect, arrondi: f32) {
    let peintre = ui.painter();
    peintre.rect_filled(cadre, arrondi, PANNEAU);
    peintre.rect_stroke(cadre, arrondi, Stroke::new(1.0, TRAIT), StrokeKind::Inside);
}

fn peindre_effet(ui: &Ui, contexte: &Contexte, modele: &Modele, cadre: Rect, vif: f32) {
    let peintre = ui.painter();
    let couleur = teinte(modele.famille);
    let centre = pos2(cadre.center().x, cadre.top() + 35.0);
    let rayon = 29.0 + 2.0 * vif;
    peintre.circle_filled(centre, rayon, CARTE_CLAIRE);
    peintre.circle_filled(centre, rayon, voile(couleur, 0.12 + 0.12 * vif));
    let icone = carre(centre, 36.0 + 3.0 * vif);
    contexte
        .icones
        .peindre(peintre, modele.icone, icone, couleur);
    let ecrire =
        |taille, largeur| peintre.layout(modele.nom.into(), texte(taille), PARCHEMIN, largeur);
    let mut nom = ecrire(13.5, cadre.width() - 6.0);
    if nom.rows.len() > 1 {
        nom = ecrire(12.0, cadre.width());
    }
    let coin = pos2(cadre.center().x - nom.size().x / 2.0, cadre.top() + 68.0);
    peintre.galley(coin, nom, PARCHEMIN);
}

/// Une case de la barre. Vrai si on vient de cliquer dessus.
fn case(
    ui: &Ui,
    contexte: &Contexte,
    barre: Rect,
    place: usize,
    (nom, icone, couleur): (&str, &str, Color32),
    ouverte: bool,
) -> bool {
    let largeur = (barre.width() - 20.0) / CASES;
    let centre = pos2(
        barre.left() + 10.0 + largeur * (place as f32 + 0.5),
        barre.center().y,
    );
    let cadre = Rect::from_center_size(centre, vec2(largeur - 4.0, 46.0));
    let reponse = ui
        .interact(cadre, Id::unique(("famille", place)), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    let vive = ouverte || reponse.hovered();
    if vive {
        let fond = voile(couleur, if ouverte { 0.24 } else { 0.12 });
        ui.painter().circle_filled(centre, 22.0, fond);
    }
    let encre = if vive { couleur } else { voile(couleur, 0.75) };
    contexte
        .icones
        .peindre(ui.painter(), icone, carre(centre, 27.0), encre);
    reponse.on_hover_text(nom).clicked()
}
