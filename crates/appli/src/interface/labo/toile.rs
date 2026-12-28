//! La toile : le fond, les deux bouts, les « + » et ce qu'on y dépose.
use super::{Glisse, Labo, cable, disposition::Disposition, palette, teinte};
use crate::{
    interface::{
        Contexte,
        cadrans::arc,
        composants::{carre, part_du_niveau},
        icones,
        theme::{
            CARTE, CARTE_CLAIRE, GRIS, NUIT, OR, POINTILLE, TOILE, TRAIT, couleur_categorie, gras,
            texte, voile,
        },
    },
    noeuds::Recette,
    voix::Voix,
};
use eframe::egui::{
    Align2, Color32, CursorIcon, Id, LayerId, Order, Painter, Pos2, Rect, Response, Sense, Stroke,
    Ui, pos2, vec2,
};

/// Ce que tout le monde partage pour dessiner une image de la toile.
pub struct Scene {
    pub zone: Rect,
    pub peintre: Painter,
    pub instant: f32,
    pub souris: Option<Pos2>,
    pub disposition: Disposition,
    /// Centres du micro, des pastilles, puis de la voix finale.
    pub centres: Vec<Pos2>,
    /// Endroits où ajouter un effet : le n-ième est juste avant la pastille n.
    pub ajouts: Vec<Pos2>,
    /// Vrai pendant qu'on déplace quelque chose.
    pub glisse: bool,
}

impl Scene {
    /// Endroit d'ajout le plus proche de la souris.
    fn vise(&self) -> Option<usize> {
        let souris = self.souris.filter(|souris| self.zone.contains(*souris))?;
        let distance = |i: &usize| self.ajouts[*i].distance_sq(souris);
        (0..self.ajouts.len()).min_by(|a, b| distance(a).total_cmp(&distance(b)))
    }
}

impl Labo {
    pub(super) fn toile(
        &mut self,
        ui: &mut Ui,
        contexte: &Contexte,
        zone: Rect,
        voix: &Voix,
        recette: &mut Recette,
    ) {
        let fond = ui.interact(zone, Id::unique("toile"), Sense::click_and_drag());
        let peintre = ui.painter_at(zone);
        peindre_fond(&peintre, zone);
        let scene = self.scene(ui, &fond, peintre, zone, recette.noeuds.len());
        cable::peindre(&scene, contexte.niveaux);
        self.ajouts(ui, &scene);
        bouts(contexte, &scene, voix);
        if recette.noeuds.is_empty() {
            let invite = "Ajoute un premier effet avec le « + », ou tire une voix au sort.";
            let place = pos2(zone.center().x, scene.centres[0].y - 84.0);
            let centre = Align2::CENTER_CENTER;
            scene.peintre.text(place, centre, invite, texte(16.0), GRIS);
        }
        let mut enlevee = None;
        for i in 0..recette.noeuds.len() {
            if self.pastille(ui, contexte, &scene, i, &mut recette.noeuds[i]) {
                enlevee = Some(i);
            }
        }
        if let Some(i) = enlevee {
            recette.noeuds.remove(i);
            self.selection = None;
        }
        self.palette(ui, contexte, zone, recette);
        self.deposer(ui, contexte, &scene, recette);
    }

    fn scene(
        &mut self,
        ui: &Ui,
        fond: &Response,
        peintre: Painter,
        zone: Rect,
        effets: usize,
    ) -> Scene {
        let disposition = Disposition::calculer(zone.size(), effets + 2);
        self.defiler(ui, fond, &disposition);
        if fond.clicked() {
            self.selection = None;
            self.famille = None;
            self.insertion = None;
        }
        let montee = self.montee(ui, zone, &disposition, effets);
        let origine = zone.min + vec2(0.0, montee + self.defilement);
        Scene {
            zone,
            peintre,
            instant: ui.input(|entrees| entrees.time) as f32,
            souris: ui.input(|entrees| entrees.pointer.hover_pos()),
            centres: (0..effets + 2)
                .map(|i| origine + disposition.centre(i))
                .collect(),
            ajouts: (0..=effets)
                .map(|i| origine + disposition.apres(i))
                .collect(),
            disposition,
            glisse: self.glisse.is_some(),
        }
    }

    fn defiler(&mut self, ui: &Ui, fond: &Response, disposition: &Disposition) {
        if fond.dragged() {
            self.defilement += fond.drag_delta().y;
        }
        if fond.contains_pointer() && self.famille.is_none() {
            self.defilement += ui.input(|entrees| entrees.smooth_scroll_delta().y);
        }
        self.defilement = self.defilement.clamp(-disposition.depassement(), 0.0);
    }

    /// La palette ouverte cache le bas : on remonte jusqu'à la ligne sur laquelle on travaille.
    fn montee(&self, ui: &Ui, zone: Rect, disposition: &Disposition, effets: usize) -> f32 {
        let visee = if self.famille.is_some() {
            let place = self.insertion.or(self.selection).map_or(effets, |i| i + 1);
            let ligne = disposition.ligne(place.min(effets + 1));
            let libre = zone.height() - palette::HAUTEUR;
            let milieu = (libre / 2.0 - 8.0).max(58.0 * disposition.echelle);
            milieu - disposition.premiere_ligne() - disposition.pas.y * ligne as f32
        } else {
            0.0
        };
        ui.ctx()
            .animate_value_with_time(Id::unique("montee"), visee, 0.18)
    }

    /// Les « + » entre les pastilles.
    fn ajouts(&mut self, ui: &Ui, scene: &Scene) {
        let vise = scene.vise().filter(|_| scene.glisse);
        for (i, centre) in scene.ajouts.iter().enumerate() {
            let choisi = vise == Some(i) || self.insertion == Some(i);
            let reponse = ui
                .interact(
                    carre(*centre, 26.0),
                    Id::unique(("ajout", i)),
                    Sense::click(),
                )
                .on_hover_cursor(CursorIcon::PointingHand);
            let vif = ui
                .ctx()
                .animate_bool(reponse.id, choisi || reponse.hovered());
            peindre_ajout(&scene.peintre, *centre, vif, choisi);
            if reponse.on_hover_text("Ajouter un effet ici").clicked() {
                self.insertion = Some(i);
                self.famille = self.famille.or(Some(0));
            }
        }
    }

    /// Montre ce qu'on glisse, et le pose là où le « + » s'est allumé quand on lâche.
    fn deposer(&mut self, ui: &Ui, contexte: &Contexte, scene: &Scene, recette: &mut Recette) {
        let modele = match self.glisse {
            None => return,
            Some(Glisse::Nouveau(modele)) => modele,
            Some(Glisse::Deplace(i)) => match recette.noeuds.get(i) {
                Some(noeud) => noeud.modele,
                None => {
                    self.glisse = None;
                    return;
                }
            },
        };
        if let Some(souris) = scene.souris {
            let couche = LayerId::new(Order::Tooltip, Id::unique("glisse"));
            let peintre = ui.ctx().layer_painter(couche);
            peintre.circle_filled(souris, 30.0, voile(CARTE_CLAIRE, 0.95));
            peintre.circle_stroke(souris, 33.0, Stroke::new(2.0, teinte(modele)));
            let cadre = carre(souris, 36.0);
            contexte
                .icones
                .peindre(&peintre, modele.icone, cadre, teinte(modele));
        }
        ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        if ui.input(|entrees| entrees.pointer.any_down()) {
            return;
        }
        let glisse = self.glisse.take();
        let sur_la_palette = scene.souris.is_some_and(|souris| {
            let hauteur = palette::hauteur_occupee(self.famille.is_some());
            souris.y > scene.zone.bottom() - hauteur
        });
        let Some(endroit) = scene.vise().filter(|_| !sur_la_palette) else {
            return;
        };
        match glisse {
            Some(Glisse::Nouveau(modele)) => self.poser(contexte, recette, modele, endroit),
            Some(Glisse::Deplace(i)) => {
                self.selection = Some(deplacer(&mut recette.noeuds, i, endroit));
            }
            None => {}
        }
    }
}

/// Sort l'élément `de` et le remet juste avant celui qui était en `avant`. Rend sa nouvelle place.
fn deplacer<T>(liste: &mut Vec<T>, de: usize, avant: usize) -> usize {
    let element = liste.remove(de);
    let place = if avant > de { avant - 1 } else { avant };
    let place = place.min(liste.len());
    liste.insert(place, element);
    place
}

fn peindre_fond(peintre: &Painter, zone: Rect) {
    const PAS: f32 = 28.0;
    peintre.rect_filled(zone, 16.0, TOILE);
    let colonnes = (zone.width() / PAS) as usize;
    let lignes = (zone.height() / PAS) as usize;
    for i in 0..=colonnes * lignes + colonnes + lignes {
        let case = vec2(
            (i % (colonnes + 1)) as f32 * PAS,
            (i / (colonnes + 1)) as f32 * PAS,
        );
        let point = zone.min + vec2(14.0, 14.0) + case;
        peintre.circle_filled(point, 1.0, POINTILLE);
    }
}

fn peindre_ajout(peintre: &Painter, centre: Pos2, vif: f32, choisi: bool) {
    let rayon = 8.0 + 5.0 * vif;
    peintre.circle_filled(centre, rayon, if choisi { OR } else { CARTE_CLAIRE });
    let bord = Stroke::new(1.0, voile(OR, 0.35 + 0.65 * vif));
    peintre.circle_stroke(centre, rayon, bord);
    let plume = Stroke::new(1.6, if choisi { NUIT } else { OR });
    let bras = 3.5 + 2.0 * vif;
    for sens in [vec2(bras, 0.0), vec2(0.0, bras)] {
        peintre.line_segment([centre - sens, centre + sens], plume);
    }
}

/// Le micro au début, la voix finale au bout, chacun avec son niveau.
fn bouts(contexte: &Contexte, scene: &Scene, voix: &Voix) {
    let (Some(debut), Some(fin)) = (scene.centres.first(), scene.centres.last()) else {
        return;
    };
    let couleur = couleur_categorie(&voix.categorie);
    let niveaux = contexte.niveaux;
    for (centre, icone, nom, niveau, couleur) in [
        (*debut, icones::MICRO, "Ton micro", niveaux.micro, GRIS),
        (
            *fin,
            voix.icone.as_str(),
            "Voix finale",
            niveaux.sortie,
            couleur,
        ),
    ] {
        bout(contexte, scene, centre, icone, niveau, couleur);
        let place = centre + vec2(0.0, 55.0 * scene.disposition.echelle);
        scene
            .peintre
            .text(place, Align2::CENTER_CENTER, nom, gras(14.0), GRIS);
    }
}

fn bout(
    contexte: &Contexte,
    scene: &Scene,
    centre: Pos2,
    icone: &str,
    niveau: f32,
    couleur: Color32,
) {
    let echelle = scene.disposition.echelle;
    let peintre = &scene.peintre;
    peintre.circle_filled(centre, 38.0 * echelle, TOILE);
    peintre.circle_filled(centre, 32.0 * echelle, CARTE);
    peintre.circle_filled(centre, 32.0 * echelle, voile(couleur, 0.16));
    let rayon = 37.0 * echelle;
    arc(peintre, centre, rayon, 0.0, 1.0, Stroke::new(3.0, TRAIT));
    let part = part_du_niveau(niveau).max(0.001);
    arc(peintre, centre, rayon, 0.0, part, Stroke::new(3.0, couleur));
    let cadre = carre(centre, 38.0 * echelle);
    contexte.icones.peindre(peintre, icone, cadre, couleur);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deplacer_pose_devant_l_endroit_vise() {
        for (de, avant, attendu, place) in [
            (0, 3, "bcad", 2),
            (3, 0, "dabc", 0),
            (1, 1, "abcd", 1),
            (1, 2, "abcd", 1),
            (0, 4, "bcda", 3),
        ] {
            let mut liste: Vec<char> = "abcd".chars().collect();
            assert_eq!(deplacer(&mut liste, de, avant), place);
            assert_eq!(liste.into_iter().collect::<String>(), attendu);
        }
    }
}
