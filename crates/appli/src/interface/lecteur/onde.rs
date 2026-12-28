//! La forme d'onde de la phrase, réduite à quelques barres.
use crate::interface::theme::{OR, TRAIT, voile};
use eframe::egui::{Color32, Painter, Rect, pos2, vec2};

/// Largeur d'une barre et de l'espace qui la suit.
const BARRE: f32 = 3.0;
const PAS: f32 = 5.0;

/// Combien de barres tiennent dans cette largeur.
pub fn barres(largeur: f32) -> usize {
    ((largeur + PAS - BARRE) / PAS).max(0.0) as usize
}

/// Crête de chaque tranche du son, ramenée entre 0 et 1 par rapport à la plus haute.
pub fn reduire(son: &[f32], tranches: usize) -> Vec<f32> {
    let bord = |i: usize| i * son.len() / tranches;
    let mut cretes: Vec<f32> = (0..tranches)
        .map(|i| &son[bord(i)..bord(i + 1).max(bord(i) + 1).min(son.len())])
        .map(|tranche| tranche.iter().fold(0.0, |crete, x| x.abs().max(crete)))
        .collect();
    let plus_haute = cretes.iter().copied().fold(0.0, f32::max);
    if plus_haute > 0.0 {
        cretes.iter_mut().for_each(|crete| *crete /= plus_haute);
    }
    cretes
}

/// Peint les barres ; celles déjà lues sont dorées.
pub fn peindre(peintre: &Painter, cadre: Rect, cretes: &[f32], avancement: f32) {
    let lues = avancement * cretes.len() as f32;
    for (i, crete) in cretes.iter().enumerate() {
        let part = (lues - i as f32).clamp(0.0, 1.0);
        let couleur = TRAIT
            .lerp_to_gamma(voile(OR, 0.45), 0.6)
            .lerp_to_gamma(OR, part);
        barre(peintre, cadre, i, *crete, couleur);
    }
}

/// Peint les derniers niveaux entendus, le plus récent à droite.
pub fn peindre_direct(peintre: &Painter, cadre: Rect, niveaux: &[f32], couleur: Color32) {
    let places = barres(cadre.width());
    let recents = &niveaux[niveaux.len().saturating_sub(places)..];
    let decalage = places - recents.len();
    for i in 0..decalage {
        barre(peintre, cadre, i, 0.0, TRAIT);
    }
    for (i, niveau) in recents.iter().enumerate() {
        barre(peintre, cadre, decalage + i, *niveau, couleur);
    }
}

fn barre(peintre: &Painter, cadre: Rect, place: usize, crete: f32, couleur: Color32) {
    let hauteur = (cadre.height() * crete).max(BARRE);
    let centre = pos2(
        cadre.left() + PAS * place as f32 + BARRE / 2.0,
        cadre.center().y,
    );
    let barre = Rect::from_center_size(centre, vec2(BARRE, hauteur));
    peintre.rect_filled(barre, BARRE / 2.0, couleur);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chaque_barre_montre_la_crete_de_sa_tranche() {
        let son = [0.1, -0.2, 0.0, 0.4, 0.0, 0.0, -0.1, 0.05];
        assert_eq!(reduire(&son, 4), [0.5, 1.0, 0.0, 0.25]);
    }

    #[test]
    fn un_son_muet_ou_trop_court_ne_casse_rien() {
        assert_eq!(reduire(&[0.0; 100], 3), [0.0; 3]);
        assert_eq!(reduire(&[], 3), [0.0; 3]);
        assert_eq!(reduire(&[0.5], 3).len(), 3);
        assert!(reduire(&[0.5; 10], 0).is_empty());
    }

    #[test]
    fn toutes_les_tranches_couvrent_tout_le_son() {
        for longueur in [97, 480, 1001] {
            for i in 0..longueur {
                let mut son = vec![0.0; longueur];
                son[i] = 0.3;
                let cretes = reduire(&son, 40);
                assert_eq!(cretes.iter().filter(|c| **c == 1.0).count(), 1, "{i}");
            }
        }
    }

    #[test]
    fn les_barres_tiennent_dans_la_largeur() {
        assert_eq!(barres(0.0), 0);
        assert_eq!(barres(3.0), 1);
        assert_eq!(barres(8.0), 2);
        assert!(barres(200.0) as f32 * PAS - (PAS - BARRE) <= 200.0);
    }
}
