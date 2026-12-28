//! Une pastille de la chaîne : son bouton rond, son nom et ses petits outils.
use super::{Glisse, Labo, teinte, toile::Scene};
use crate::{
    interface::{
        Contexte,
        cadrans::{arc, origine, point, symbole_marche},
        composants::carre,
        icones,
        theme::{
            CARTE_CLAIRE, GRIS, PARCHEMIN, PRESSE, ROUGE, TOILE, TRAIT, VERT, gras, texte, voile,
        },
    },
    noeuds::Noeud,
};
use eframe::egui::{
    Align2, CursorIcon, Id, Pos2, Rect, Response, Sense, Stroke, Ui, Vec2, pos2, vec2,
};
use runavox_moteur::genres::Reglage;

/// Pixels à parcourir pour faire tout le tour d'un bouton.
const COURSE: f32 = 190.0;

/// Comment dessiner une pastille à cet instant.
struct Aspect {
    choisie: bool,
    /// 0 au repos, 1 sous la souris ou pendant qu'on la tourne.
    vif: f32,
    opacite: f32,
}

impl Labo {
    /// Affiche une pastille et la règle. Vrai s'il faut l'enlever.
    pub(super) fn pastille(
        &mut self,
        ui: &Ui,
        contexte: &Contexte,
        scene: &Scene,
        i: usize,
        noeud: &mut Noeud,
    ) -> bool {
        let echelle = scene.disposition.echelle;
        let centre = scene.centres[i + 1];
        let deplacee = matches!(self.glisse, Some(Glisse::Deplace(d)) if d == i);
        let reponse = ui
            .interact(
                carre(centre, 84.0 * echelle),
                Id::unique(("pastille", i)),
                Sense::click_and_drag(),
            )
            .on_hover_cursor(CursorIcon::ResizeVertical);
        self.tourner(ui, &reponse, i, noeud);
        let vive = reponse.hovered() || reponse.dragged();
        let aspect = Aspect {
            choisie: self.selection == Some(i),
            vif: ui.ctx().animate_bool(reponse.id, vive),
            opacite: match (deplacee, noeud.actif) {
                (true, _) => 0.25,
                (false, true) => 1.0,
                (false, false) => 0.4,
            },
        };
        peindre(contexte, scene, centre, noeud, &aspect);
        let zone = Rect::from_center_size(
            centre + vec2(0.0, 24.0 * echelle),
            vec2(scene.disposition.pas.x - 24.0, 150.0 * echelle),
        );
        let dessus = scene
            .souris
            .is_some_and(|souris| zone.contains(souris) && scene.zone.contains(souris));
        let montre = aspect.choisie || deplacee || (dessus && !scene.glisse);
        montre && self.outils(ui, contexte, scene, i, noeud)
    }

    fn tourner(&mut self, ui: &Ui, reponse: &Response, i: usize, noeud: &mut Noeud) {
        let reglage = &noeud.modele.genre.reglages()[0];
        if reponse.dragged() {
            let fin = ui.input(|entrees| entrees.modifiers.shift);
            noeud.valeurs[0] = glisser(reglage, noeud.valeurs[0], reponse.drag_delta(), fin);
        }
        if reponse.dragged() || reponse.clicked() {
            self.selection = Some(i);
        }
        if reponse.double_clicked() {
            noeud.valeurs[0] = noeud.modele.valeurs[0];
        }
    }

    /// Poignée, marche et corbeille, sous le nom. Vrai s'il faut enlever la pastille.
    fn outils(
        &mut self,
        ui: &Ui,
        contexte: &Contexte,
        scene: &Scene,
        i: usize,
        noeud: &mut Noeud,
    ) -> bool {
        let centre = scene.centres[i + 1] + vec2(0.0, 55.0 * scene.disposition.echelle + 22.0);
        let peintre = &scene.peintre;
        let bouton = |decalage: f32, nom: &str, sens: Sense, curseur: CursorIcon, aide: &str| {
            let place = centre + vec2(decalage, 0.0);
            let id = Id::unique((nom, i));
            let reponse = ui
                .interact(carre(place, 25.0), id, sens)
                .on_hover_cursor(curseur)
                .on_hover_text(aide);
            let fond = if reponse.hovered() {
                PRESSE
            } else {
                CARTE_CLAIRE
            };
            peintre.circle_filled(place, 12.5, fond);
            reponse
        };
        let aide = "Glisse pour changer l'ordre";
        let poignee = bouton(-27.0, "poignee", Sense::drag(), CursorIcon::Grab, aide);
        let aide = if noeud.actif {
            "Couper cet effet"
        } else {
            "Rallumer cet effet"
        };
        let marche = bouton(
            0.0,
            "marche",
            Sense::click(),
            CursorIcon::PointingHand,
            aide,
        );
        let main = CursorIcon::PointingHand;
        let corbeille = bouton(27.0, "corbeille", Sense::click(), main, "Enlever");
        for grain in 0..6 {
            let case = vec2(
                (grain % 2) as f32 * 5.0 - 2.5,
                (grain / 2) as f32 * 4.5 - 4.5,
            );
            peintre.circle_filled(poignee.rect.center() + case, 1.4, PARCHEMIN);
        }
        let couleur = if noeud.actif { VERT } else { ROUGE };
        symbole_marche(peintre, marche.rect.center(), 5.5, couleur);
        let cadre = carre(corbeille.rect.center(), 15.0);
        contexte
            .icones
            .peindre(peintre, icones::CORBEILLE, cadre, PARCHEMIN);
        if poignee.drag_started() {
            self.glisse = Some(Glisse::Deplace(i));
            self.selection = Some(i);
        }
        if marche.clicked() {
            noeud.actif = !noeud.actif;
        }
        corbeille.clicked()
    }
}

/// Nouvelle valeur après un glissé : vers le haut ou la droite, on monte. `fin` va plus doucement.
fn glisser(reglage: &Reglage, valeur: f32, deplacement: Vec2, fin: bool) -> f32 {
    let distance = deplacement.x * 0.5 - deplacement.y;
    if distance == 0.0 {
        return valeur;
    }
    let vitesse = if fin { 0.2 } else { 1.0 };
    let position = reglage.position(valeur) + distance * vitesse / COURSE;
    let zero = origine(reglage);
    // Le zéro d'un réglage signé retient un peu le bouton, sauf en réglage fin.
    if !fin && zero > 0.0 && (position - zero).abs() < 0.004 {
        return 0.0;
    }
    reglage.valeur(position)
}

fn peindre(contexte: &Contexte, scene: &Scene, centre: Pos2, noeud: &Noeud, aspect: &Aspect) {
    let echelle = scene.disposition.echelle;
    let peintre = &scene.peintre;
    let couleur = teinte(noeud.modele);
    let Aspect { vif, opacite, .. } = *aspect;
    peintre.circle_filled(centre, 46.0 * echelle, TOILE);
    if aspect.choisie {
        peintre.circle_filled(centre, 48.0 * echelle, voile(couleur, 0.16));
    }
    peintre.circle_filled(centre, 33.0 * echelle, CARTE_CLAIRE);
    let fond = voile(couleur, opacite * (0.15 + 0.08 * vif));
    peintre.circle_filled(centre, 33.0 * echelle, fond);
    let icone = voile(couleur, opacite * (1.0 - 0.78 * vif));
    peindre_cadran(scene, centre, noeud, aspect);
    contexte.icones.peindre(
        peintre,
        noeud.modele.icone,
        carre(centre, 41.0 * echelle),
        icone,
    );
    let reglage = &noeud.modele.genre.reglages()[0];
    let milieu = Align2::CENTER_CENTER;
    if vif > 0.05 {
        let valeur = reglage.ecrire(noeud.valeurs[0]).replace(" demi-tons", "");
        peintre.text(centre, milieu, valeur, gras(19.0), voile(PARCHEMIN, vif));
        let place = centre - vec2(0.0, 58.0 * echelle);
        peintre.text(
            place,
            milieu,
            reglage.nom,
            texte(13.5),
            voile(PARCHEMIN, vif),
        );
    }
    let encre = if noeud.actif { PARCHEMIN } else { GRIS };
    let place = pos2(centre.x, centre.y + 55.0 * echelle);
    peintre.text(place, milieu, noeud.modele.nom, gras(14.5), encre);
}

fn peindre_cadran(scene: &Scene, centre: Pos2, noeud: &Noeud, aspect: &Aspect) {
    let peintre = &scene.peintre;
    let rayon = 40.0 * scene.disposition.echelle;
    let couleur = voile(teinte(noeud.modele), aspect.opacite);
    let reglage = &noeud.modele.genre.reglages()[0];
    let position = reglage.position(noeud.valeurs[0]);
    arc(peintre, centre, rayon, 0.0, 1.0, Stroke::new(4.0, TRAIT));
    let depart = origine(reglage);
    let (de, vers) = (depart.min(position), depart.max(position));
    if vers - de > 0.004 {
        arc(peintre, centre, rayon, de, vers, Stroke::new(4.0, couleur));
    }
    let encre = if aspect.vif > 0.5 { PARCHEMIN } else { couleur };
    peintre.circle_filled(point(centre, rayon, position), 5.5 + aspect.vif, encre);
}

#[cfg(test)]
mod tests {
    use super::*;
    use runavox_moteur::genres::Genre;

    #[test]
    fn monter_la_souris_monte_la_valeur_sans_sortir_des_bornes() {
        let reglage = &Genre::Hauteur.reglages()[0];
        let haut = glisser(reglage, 3.0, vec2(0.0, -20.0), false);
        assert!(haut > 3.0);
        assert!(glisser(reglage, 3.0, vec2(0.0, 20.0), false) < 3.0);
        assert_eq!(
            glisser(reglage, 3.0, vec2(0.0, -9000.0), false),
            reglage.max
        );
        assert_eq!(glisser(reglage, 3.0, vec2(0.0, 9000.0), false), reglage.min);
        assert_eq!(glisser(reglage, 3.0, Vec2::ZERO, false), 3.0);
    }

    #[test]
    fn le_reglage_fin_va_cinq_fois_moins_vite() {
        let reglage = &Genre::Hauteur.reglages()[0];
        let bouge = |fin| glisser(reglage, 6.0, vec2(0.0, -10.0), fin) - 6.0;
        assert!((bouge(false) / bouge(true) - 5.0).abs() < 0.01);
    }

    #[test]
    fn le_zero_retient_le_bouton() {
        let reglage = &Genre::Hauteur.reglages()[0];
        assert_eq!(glisser(reglage, 0.3, vec2(0.0, 1.0), false), 0.0);
        assert_ne!(glisser(reglage, 0.3, vec2(0.0, 1.0), true), 0.0);
    }
}
