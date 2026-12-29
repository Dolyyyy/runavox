//! Les bruitages en cours, visibles de toutes les pages : un clic arrête l'un d'eux, ou tous.
use super::{
    Contexte,
    composants::{carre, symbole_arret},
    icones,
    theme::{
        CARTE, CARTE_CLAIRE, GRIS, NUIT, OR, PANNEAU, PARCHEMIN, ROUGE, ROUGE_CLAIR, TRAIT, VERT,
        gras, texte, voile,
    },
};
use crate::{
    coeur::EnCours,
    etat::{Action, Etat},
    sons,
};
use eframe::egui::{
    self, Align2, Area, Color32, CursorIcon, Frame, Id, Margin, Rect, Sense, Stroke, Ui, pos2,
    text::LayoutJob, vec2,
};
use runavox_moteur::unites::FREQUENCE;

const HAUTEUR: f32 = 34.0;
/// Largeur d'un son dans la barre, et ce qu'il faut garder pour « Tout arrêter ».
const LARGEUR: f32 = 168.0;
const RESTE: f32 = 260.0;

/// Le temps qui reste, comme « 0:07 ». Rien pour une boucle, qui ne finit pas.
pub fn temps_restant(joue: &EnCours) -> Option<String> {
    let reste = joue.longueur.saturating_sub(joue.position);
    let secondes = reste.div_ceil(FREQUENCE as usize);
    (!joue.boucle).then(|| format!("{}:{:02}", secondes / 60, secondes % 60))
}

fn nom_et_icone(etat: &Etat, id: &str) -> (String, &'static str) {
    if let Some(livre) = sons::LIVRES.iter().find(|livre| livre.id == id) {
        return (livre.nom.into(), livre.icone);
    }
    let reglages = etat.r();
    let ajoute = reglages.sons.iter().find(|son| son.id == id);
    (
        ajoute.map(|son| son.nom.clone()).unwrap_or_default(),
        icones::NOTES,
    )
}

/// Vrai si la barre est à l'écran.
pub fn afficher(ctx: &egui::Context, contexte: &Contexte) -> bool {
    let jouent = contexte.etat.lire(&contexte.etat.partage.jouent);
    if jouent.is_empty() {
        return false;
    }
    let place = ctx.content_rect().width() - RESTE;
    let montres = ((place / LARGEUR) as usize).clamp(1, jouent.len());
    Area::new(Id::unique("en cours"))
        .anchor(Align2::CENTER_BOTTOM, vec2(0.0, -76.0))
        .show(ctx, |ui| {
            Frame::new()
                .fill(PANNEAU)
                .stroke(Stroke::new(1.0, TRAIT))
                .corner_radius(14)
                .inner_margin(Margin::same(7))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        for joue in &jouent[..montres] {
                            son(ui, contexte, joue);
                        }
                        let caches = jouent.len() - montres;
                        tout_arreter(ui, contexte, caches);
                    });
                });
        });
    true
}

fn son(ui: &mut Ui, contexte: &Contexte, joue: &EnCours) {
    let (nom, icone) = nom_et_icone(&contexte.etat, &joue.id);
    let (cadre, reponse) = ui.allocate_exact_size(vec2(LARGEUR, HAUTEUR), Sense::click());
    let reponse = reponse
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(if joue.pour_moi {
            "Toi seul l'entends. Clique pour l'arrêter."
        } else {
            "Clique pour l'arrêter"
        });
    let couleur = if joue.pour_moi { VERT } else { OR };
    let peintre = ui.painter();
    let fond = if reponse.hovered() {
        CARTE_CLAIRE
    } else {
        CARTE
    };
    peintre.rect_filled(cadre, 9.0, fond);
    let part = if joue.boucle { 1.0 } else { joue.avancement() };
    let lu = cadre.with_max_x(cadre.left() + cadre.width() * part);
    peintre.rect_filled(lu, 9.0, voile(couleur, 0.16));
    let centre = pos2(cadre.left() + 19.0, cadre.center().y);
    if reponse.hovered() {
        symbole_arret(peintre, centre, 5.0, couleur);
    } else {
        let icones = &contexte.icones;
        icones.peindre(peintre, icone, carre(centre, 20.0), couleur);
    }
    let reste = temps_restant(joue);
    let droite = if reste.is_some() { 44.0 } else { 10.0 };
    if let Some(reste) = reste {
        let place = pos2(cadre.right() - 9.0, cadre.center().y);
        peintre.text(place, Align2::RIGHT_CENTER, reste, gras(13.5), couleur);
    }
    ecrire(ui, cadre, &nom, droite);
    if reponse.clicked() {
        contexte.etat.arreter_son(&joue.id);
    }
}

fn ecrire(ui: &Ui, cadre: Rect, nom: &str, droite: f32) {
    let largeur = cadre.width() - 35.0 - droite;
    let mut travail = LayoutJob::simple(nom.into(), gras(14.5), PARCHEMIN, largeur);
    travail.wrap.max_rows = 1;
    travail.wrap.break_anywhere = true;
    let nom = ui.painter().layout_job(travail);
    let coin = pos2(cadre.left() + 35.0, cadre.center().y - nom.size().y / 2.0);
    ui.painter().galley(coin, nom, PARCHEMIN);
}

fn tout_arreter(ui: &mut Ui, contexte: &Contexte, caches: usize) {
    let mut contenu = LayoutJob::default();
    let mut ajouter = |mots: &str, police, couleur: Color32| {
        let format = egui::TextFormat::simple(police, couleur);
        contenu.append(mots, 0.0, format);
    };
    ajouter("Tout arrêter", gras(14.5), NUIT);
    if caches > 0 {
        ajouter(&format!("  (+{caches})"), texte(14.0), NUIT);
    }
    if let Some(touche) = contexte.etat.raccourci(&Action::StopSons) {
        ajouter(
            &format!("  {}", touche.nom()),
            texte(13.5),
            voile(NUIT, 0.8),
        );
    }
    let ecrit = ui.painter().layout_job(contenu);
    let taille = vec2(ecrit.size().x + 24.0, HAUTEUR);
    let (cadre, reponse) = ui.allocate_exact_size(taille, Sense::click());
    let reponse = reponse.on_hover_cursor(CursorIcon::PointingHand);
    let fond = if reponse.hovered() {
        ROUGE_CLAIR
    } else {
        ROUGE
    };
    ui.painter().rect_filled(cadre, 9.0, fond);
    let coin = cadre.center() - ecrit.size() / 2.0;
    ui.painter().galley(coin, ecrit, GRIS);
    if reponse.clicked() {
        contexte.etat.faire(&Action::StopSons, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_temps_restant_descend_jusqu_a_zero() {
        let joue = |position, boucle| EnCours {
            position,
            longueur: 48_000 * 65,
            boucle,
            ..EnCours::default()
        };
        assert_eq!(temps_restant(&joue(0, false)).unwrap(), "1:05");
        assert_eq!(
            temps_restant(&joue(48_000 * 60 + 1, false)).unwrap(),
            "0:05"
        );
        assert_eq!(temps_restant(&joue(48_000 * 65, false)).unwrap(), "0:00");
        assert_eq!(temps_restant(&joue(0, true)), None);
    }
}
