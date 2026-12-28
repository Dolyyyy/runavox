//! Une carte de la page Voix : un clic la choisit, l'étoile la met en favori.
use super::grille::Grille;
use crate::{
    etat::Action,
    interface::{
        Contexte,
        cadrans::anneau,
        composants::{carre, etoile},
        lecteur::ecoute::Suivi,
        theme::{CARTE, CARTE_CLAIRE, GRIS, OR, PARCHEMIN, couleur_categorie, gras, texte, voile},
    },
    voix::{Categorie, Voix},
};
use eframe::egui::{
    Align, Align2, Color32, CursorIcon, FontId, Galley, Pos2, Rect, Response, Sense, Stroke,
    StrokeKind, Ui, pos2, text::LayoutJob, vec2,
};
use std::sync::Arc;

pub fn afficher(ui: &mut Ui, contexte: &Contexte, voix: &Voix, grille: &Grille, favorite: bool) {
    let (cadre, reponse) = ui.allocate_exact_size(grille.carte, Sense::click());
    if !ui.is_rect_visible(cadre) {
        return;
    }
    let mut reponse = reponse.on_hover_cursor(CursorIcon::PointingHand);
    if !grille.decrit() {
        reponse = reponse.on_hover_text(&voix.description);
    }
    peindre(ui, contexte, voix, cadre, grille, &reponse);
    if favorite || reponse.contains_pointer() {
        let coin = pos2(cadre.right() - 17.0, cadre.top() + 17.0);
        if bouton_favori(ui, &reponse, carre(coin, 26.0), favorite) {
            basculer_favori(contexte, &voix.id);
            return;
        }
    }
    if reponse.clicked() {
        contexte.etat.essayer(&voix.id);
    }
}

fn peindre(
    ui: &Ui,
    contexte: &Contexte,
    voix: &Voix,
    cadre: Rect,
    grille: &Grille,
    reponse: &Response,
) {
    let (choisie, actif) = {
        let reglages = contexte.etat.r();
        (reglages.voix == voix.id, reglages.actif)
    };
    let couleur = couleur_categorie(voix.categorie);
    let vif = ui
        .ctx()
        .animate_bool(reponse.id, reponse.hovered() || choisie);
    let peintre = ui.painter();
    peintre.rect_filled(cadre, 14.0, CARTE.lerp_to_gamma(CARTE_CLAIRE, vif));
    if choisie {
        let bord = Stroke::new(2.0, if actif { couleur } else { GRIS });
        peintre.rect_stroke(cadre, 14.0, bord, StrokeKind::Inside);
    }
    let echelle = grille.echelle;
    let centre = pos2(cadre.center().x, cadre.top() + 58.0 * echelle);
    halo(ui, centre, 36.0 * echelle, vif, couleur);
    let suivi = Suivi::lire(&contexte.etat);
    if choisie && suivi.joue() {
        anneau(peintre, centre, 41.0 * echelle, suivi.avancement(), couleur);
    }
    let icone = carre(centre, (46.0 + 4.0 * vif) * echelle);
    contexte
        .icones
        .peindre(peintre, &voix.icone, icone, couleur);
    let haut = centre.y + 48.0 * echelle;
    ecrire(ui, voix, cadre.with_min_y(haut), grille, couleur);
    if let Some(touche) = contexte.etat.raccourci(&Action::Voix(voix.id.clone())) {
        let coin = cadre.min + vec2(10.0, 8.0);
        peintre.text(coin, Align2::LEFT_TOP, touche.nom(), gras(12.5), OR);
    }
}

/// Le nom, l'auteur d'une voix de la communauté, et la description s'il y a la place.
fn ecrire(ui: &Ui, voix: &Voix, place: Rect, grille: &Grille, couleur: Color32) {
    let signee = voix.categorie == Categorie::Communaute && !voix.auteur.is_empty();
    let auteur = signee.then(|| format!("par {}", voix.auteur));
    let police = gras(15.5 * grille.echelle.sqrt());
    let nom = centrer(ui, &voix.nom, police, PARCHEMIN, place.width() - 14.0, 1);
    let serre = signee && !grille.decrit();
    let mut coin = pos2(
        place.center().x,
        place.top() - if serre { 5.0 } else { 0.0 },
    );
    let mut poser = |galley: Arc<Galley>, encre| {
        let hauteur = galley.size().y;
        ui.painter().galley(coin, galley, encre);
        coin.y += hauteur + 1.0;
    };
    poser(nom, PARCHEMIN);
    let largeur = place.width() - 18.0;
    if let Some(auteur) = auteur {
        poser(
            centrer(ui, &auteur, texte(14.0), couleur, largeur, 1),
            couleur,
        );
    }
    if grille.decrit() {
        let lignes = if signee { 1 } else { 2 };
        poser(
            centrer(ui, &voix.description, texte(14.0), GRIS, largeur, lignes),
            GRIS,
        );
    }
}

/// Texte centré, fini par des points de suspension s'il est trop long.
fn centrer(
    ui: &Ui,
    mots: &str,
    police: FontId,
    encre: Color32,
    largeur: f32,
    lignes: usize,
) -> Arc<Galley> {
    let mut travail = LayoutJob::simple(mots.into(), police, encre, largeur);
    travail.wrap.max_rows = lignes;
    travail.halign = Align::Center;
    ui.painter().layout_job(travail)
}

fn halo(ui: &Ui, centre: Pos2, base: f32, vif: f32, couleur: Color32) {
    let peintre = ui.painter();
    for i in (0..6).rev() {
        let rayon = base + 4.0 * i as f32 * vif;
        peintre.circle_filled(centre, rayon, voile(couleur, 0.035 + 0.02 * vif));
    }
    peintre.circle_filled(centre, base, voile(couleur, 0.14 + 0.10 * vif));
}

/// L'étoile d'une carte. Vrai si on vient de cliquer dessus.
fn bouton_favori(ui: &Ui, carte: &Response, cadre: Rect, favorite: bool) -> bool {
    let aide = if favorite {
        "Retirer des favoris"
    } else {
        "Ajouter aux favoris"
    };
    let reponse = ui
        .interact(cadre, carte.id.with("favori"), Sense::click())
        .on_hover_text(aide);
    let couleur = match (favorite, reponse.hovered()) {
        (true, _) => OR,
        (false, true) => PARCHEMIN,
        (false, false) => GRIS,
    };
    etoile(ui.painter(), cadre.center(), 8.0, couleur, favorite);
    reponse.clicked()
}

fn basculer_favori(contexte: &Contexte, id: &str) {
    {
        let mut reglages = contexte.etat.r();
        if reglages.favoris.iter().any(|favori| favori == id) {
            reglages.favoris.retain(|favori| favori != id);
        } else {
            reglages.favoris.push(id.into());
        }
    }
    contexte.etat.sauver();
}
