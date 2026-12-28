//! Une pastille de la chaîne : son bouton rond, ses flèches, son nom et ses petits outils.
use super::{
    Glisse, Labo, teinte,
    toile::Scene,
    voisins::{Sens, remplacer, voisin},
};
use crate::{
    interface::{
        Contexte,
        cadrans::{self, arc, origine, point, symbole_marche},
        composants::{carre, chevron, disque},
        icones,
        theme::{
            CARTE_CLAIRE, GRIS, PARCHEMIN, PRESSE, ROUGE, TOILE, TRAIT, VERT, gras, texte, voile,
        },
    },
    noeuds::Noeud,
};
use eframe::egui::{
    Align2, Color32, CursorIcon, Id, Pos2, Rect, Response, Sense, Stroke, Ui, Vec2, pos2, vec2,
};
use runavox_moteur::genres::Reglage;

/// Pixels à parcourir pour faire tout le tour d'un bouton.
const COURSE: f32 = 190.0;
/// Rayon du cadran, à l'échelle 1.
const CADRAN: f32 = 40.0;

/// Comment dessiner une pastille à cet instant.
struct Aspect {
    choisie: bool,
    /// 0 au repos, 1 sous la souris ou pendant qu'on la tourne.
    vif: f32,
    opacite: f32,
    echelle: f32,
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
        let centre = scene.centres[i + 1];
        let deplacee = matches!(self.glisse, Some(Glisse::Deplace(d)) if d == i);
        let reponse = ui.interact(
            carre(centre, 84.0 * scene.echelle),
            Id::unique(("pastille", i)),
            Sense::click_and_drag(),
        );
        self.tourner(ui, scene, &reponse, i, noeud);
        let vive = reponse.hovered() || reponse.dragged();
        let aspect = Aspect {
            choisie: self.selection == Some(i),
            vif: ui.ctx().animate_bool(reponse.id, vive),
            opacite: match (deplacee, noeud.actif) {
                (true, _) => 0.25,
                (false, true) => 1.0,
                (false, false) => 0.35,
            },
            echelle: scene.echelle * scene.tailles[i + 1],
        };
        peindre(contexte, scene, centre, noeud, &aspect);
        let dessus = scene.survole(centre) && !scene.glisse;
        let montre = aspect.choisie || deplacee || dessus;
        let bas = nommer(scene, centre, noeud, montre);
        self.fleches(ui, scene, i, noeud, montre);
        montre && self.outils(ui, contexte, scene, i, noeud, bas)
    }

    /// Le bouton suit la souris qui monte ou descend. Pris par son point, il la suit en rond.
    fn tourner(&mut self, ui: &Ui, scene: &Scene, reponse: &Response, i: usize, noeud: &mut Noeud) {
        let reglage = &noeud.modele.genre.reglages()[0];
        let centre = scene.centres[i + 1];
        let rayon = CADRAN * scene.echelle;
        let poignee = point(centre, rayon, reglage.position(noeud.valeurs[0]));
        let sur_le_point = |souris: Pos2| souris.distance(poignee) < 11.0;
        if reponse.drag_started() {
            let depart = ui.input(|entrees| entrees.pointer.press_origin());
            self.en_rond = depart.is_some_and(sur_le_point);
        }
        if reponse.dragged() {
            let fin = ui.input(|entrees| entrees.modifiers.shift);
            noeud.valeurs[0] = match (self.en_rond, scene.souris) {
                (true, Some(souris)) => suivre(reglage, noeud.valeurs[0], souris - centre),
                (true, None) | (false, _) => {
                    glisser(reglage, noeud.valeurs[0], reponse.drag_delta(), fin)
                }
            };
        } else if reponse.hovered() {
            let pris = scene.souris.is_some_and(sur_le_point);
            ui.ctx().set_cursor_icon(if pris {
                CursorIcon::Grab
            } else {
                CursorIcon::ResizeVertical
            });
        }
        if reponse.dragged() || reponse.clicked() {
            self.selection = Some(i);
        }
        if reponse.double_clicked() {
            noeud.valeurs[0] = noeud.modele.valeurs[0];
        }
    }

    /// Les flèches logées dans l'ouverture du cadran : l'effet d'à côté, sans la palette.
    fn fleches(&mut self, ui: &Ui, scene: &Scene, i: usize, noeud: &mut Noeud, montre: bool) {
        let fond = if montre { CARTE_CLAIRE } else { TOILE };
        for sens in Sens::TOUS {
            let decalage = vec2(11.0 * sens.cote(), 41.0 * scene.echelle);
            let place = scene.centres[i + 1] + decalage;
            let id = Id::unique(("fleche", i, sens));
            let reponse = disque(ui, &scene.peintre, id, place, 9.0, (fond, PRESSE));
            let encre = if reponse.hovered() || montre {
                PARCHEMIN
            } else {
                voile(GRIS, 0.7)
            };
            chevron(&scene.peintre, place, 3.6, sens.cote(), encre);
            let modele = voisin(noeud.modele, sens);
            let aide = match sens {
                Sens::Precedent => format!("Effet précédent : {}", modele.nom),
                Sens::Suivant => format!("Effet suivant : {}", modele.nom),
            };
            if reponse.on_hover_text(aide).clicked() {
                remplacer(noeud, modele);
                self.selection = Some(i);
            }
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
        bas: f32,
    ) -> bool {
        let centre = pos2(scene.centres[i + 1].x, bas + 16.0);
        let peintre = &scene.peintre;
        let fonds = (CARTE_CLAIRE, PRESSE);
        let place = |colonne: f32| centre + vec2(27.0 * colonne, 0.0);

        let poignee = ui
            .interact(
                carre(place(-1.0), 25.0),
                Id::unique(("poignee", i)),
                Sense::drag(),
            )
            .on_hover_cursor(CursorIcon::Grab)
            .on_hover_text("Glisse pour changer l'ordre");
        peindre_poignee(scene, place(-1.0), poignee.hovered());
        if poignee.drag_started() {
            self.glisse = Some(Glisse::Deplace(i));
            self.selection = Some(i);
        }

        let id = Id::unique(("marche", i));
        let marche = disque(ui, peintre, id, place(0.0), 12.5, fonds);
        let (couleur, aide) = if noeud.actif {
            (VERT, "Couper cet effet")
        } else {
            (ROUGE, "Rallumer cet effet")
        };
        symbole_marche(peintre, place(0.0), 5.5, couleur);
        if marche.on_hover_text(aide).clicked() {
            noeud.actif = !noeud.actif;
        }

        let id = Id::unique(("corbeille", i));
        let corbeille = disque(ui, peintre, id, place(1.0), 12.5, fonds);
        let cadre = carre(place(1.0), 15.0);
        contexte
            .icones
            .peindre(peintre, icones::CORBEILLE, cadre, PARCHEMIN);
        corbeille.on_hover_text("Enlever cet effet").clicked()
    }
}

/// Nouvelle valeur après un glissé : vers le haut ou la droite, on monte. En réglage `fin`,
/// cinq fois plus doucement.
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

/// Nouvelle valeur quand on tient le point du cadran et que la souris est à `souris` du centre.
fn suivre(reglage: &Reglage, valeur: f32, souris: Vec2) -> f32 {
    let position = cadrans::position(souris);
    let saut = (position - reglage.position(valeur)).abs();
    // Passer par l'ouverture du bas ferait sauter d'un bout à l'autre.
    if saut > 0.5 {
        return valeur;
    }
    reglage.valeur(position)
}

fn peindre(contexte: &Contexte, scene: &Scene, centre: Pos2, noeud: &Noeud, aspect: &Aspect) {
    let peintre = &scene.peintre;
    let couleur = teinte(noeud.modele.famille);
    let Aspect {
        vif,
        opacite,
        echelle,
        choisie,
    } = *aspect;
    peintre.circle_filled(centre, 46.0 * echelle, TOILE);
    if choisie {
        peintre.circle_filled(centre, 50.0 * echelle, voile(couleur, 0.14));
        let bord = Stroke::new(1.5, voile(couleur, 0.8));
        peintre.circle_stroke(centre, 50.0 * echelle, bord);
    }
    let disque = (33.0 + vif) * echelle;
    peintre.circle_filled(centre, disque, CARTE_CLAIRE);
    let fond = voile(couleur, opacite * (0.15 + 0.10 * vif));
    peintre.circle_filled(centre, disque, fond);
    peindre_cadran(scene, centre, noeud, aspect);
    let icone = voile(couleur, opacite * (1.0 - 0.8 * vif));
    let cadre = carre(centre, CADRAN * echelle);
    contexte
        .icones
        .peindre(peintre, noeud.modele.icone, cadre, icone);
    if vif > 0.05 {
        let reglage = &noeud.modele.genre.reglages()[0];
        let valeur = reglage.ecrire(noeud.valeurs[0]);
        let valeur = valeur.replace(" demi-tons", "");
        let encre = voile(PARCHEMIN, vif);
        let milieu = Align2::CENTER_CENTER;
        peintre.text(centre, milieu, valeur, gras(19.0), encre);
        let dessus = centre - vec2(0.0, 58.0 * echelle);
        peintre.text(dessus, milieu, reglage.nom, texte(13.5), encre);
    }
    if !noeud.actif {
        let coin = centre + 29.0 * echelle * vec2(1.0, -1.0);
        peintre.circle_filled(coin, 10.0, TOILE);
        peintre.circle_filled(coin, 9.0, voile(ROUGE, 0.25));
        symbole_marche(peintre, coin, 4.0, ROUGE);
    }
}

fn peindre_cadran(scene: &Scene, centre: Pos2, noeud: &Noeud, aspect: &Aspect) {
    let peintre = &scene.peintre;
    let rayon = CADRAN * aspect.echelle;
    let couleur = voile(teinte(noeud.modele.famille), aspect.opacite);
    let reglage = &noeud.modele.genre.reglages()[0];
    let position = reglage.position(noeud.valeurs[0]);
    arc(peintre, centre, rayon, 0.0, 1.0, Stroke::new(4.0, TRAIT));
    let depart = origine(reglage);
    let (de, vers) = (depart.min(position), depart.max(position));
    if vers - de > 0.004 {
        arc(peintre, centre, rayon, de, vers, Stroke::new(4.0, couleur));
    }
    let encre = couleur.lerp_to_gamma(PARCHEMIN, aspect.vif);
    peintre.circle_filled(point(centre, rayon, position), 5.5 + aspect.vif, encre);
}

/// Écrit le nom sous la pastille et rend le bas du texte.
fn nommer(scene: &Scene, centre: Pos2, noeud: &Noeud, montre: bool) -> f32 {
    let encre = match (noeud.actif, montre) {
        (false, _) => GRIS,
        (true, true) => Color32::WHITE,
        (true, false) => PARCHEMIN,
    };
    let peintre = &scene.peintre;
    let place = scene.disposition.pas.x - 6.0;
    let ecrire = |taille| {
        let nom = noeud.modele.nom.into();
        peintre.layout_no_wrap(nom, gras(taille), encre)
    };
    let mut nom = ecrire(14.5);
    if nom.size().x > place {
        nom = ecrire(12.0);
    }
    let coin = centre + vec2(-nom.size().x / 2.0, 41.0 * scene.echelle + 11.0);
    let bas = coin.y + nom.size().y;
    peintre.galley(coin, nom, encre);
    bas
}

fn peindre_poignee(scene: &Scene, centre: Pos2, survolee: bool) {
    let fond = if survolee { PRESSE } else { CARTE_CLAIRE };
    scene.peintre.circle_filled(centre, 12.5, fond);
    for grain in 0..6 {
        let (colonne, ligne) = ((grain % 2) as f32, (grain / 2) as f32);
        let place = centre + vec2(colonne * 5.0 - 2.5, ligne * 4.5 - 4.5);
        scene.peintre.circle_filled(place, 1.4, PARCHEMIN);
    }
}

impl Scene {
    /// Vrai si la souris est sur cette pastille ou sur ses outils.
    fn survole(&self, centre: Pos2) -> bool {
        let zone = Rect::from_center_size(
            centre + vec2(0.0, 28.0 * self.echelle),
            vec2(self.disposition.pas.x - 20.0, 156.0 * self.echelle),
        );
        self.souris
            .is_some_and(|souris| zone.contains(souris) && self.zone.contains(souris))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use runavox_moteur::genres::Genre;

    #[test]
    fn monter_la_souris_monte_la_valeur_sans_sortir_des_bornes() {
        let reglage = &Genre::Hauteur.reglages()[0];
        let bouge = |y| glisser(reglage, 3.0, vec2(0.0, y), false);
        assert!(bouge(-20.0) > 3.0 && bouge(20.0) < 3.0);
        assert_eq!(bouge(-9000.0), reglage.max);
        assert_eq!(bouge(9000.0), reglage.min);
        assert_eq!(bouge(0.0), 3.0);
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

    #[test]
    fn le_point_du_cadran_suit_la_souris_sans_sauter_d_un_bout_a_l_autre() {
        let reglage = &Genre::Hauteur.reglages()[0];
        assert!((suivre(reglage, 2.0, vec2(0.0, -40.0)) - 0.0).abs() < 1e-3);
        assert_eq!(suivre(reglage, reglage.max, vec2(-30.0, 30.0)), reglage.max);
        assert_eq!(suivre(reglage, reglage.min, vec2(30.0, 30.0)), reglage.min);
    }
}
