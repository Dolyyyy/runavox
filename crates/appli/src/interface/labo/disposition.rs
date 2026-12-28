//! Où poser les pastilles : la chaîne passe à la ligne quand elle est longue, et rapetisse un
//! peu s'il le faut.
use eframe::egui::{Vec2, vec2};

/// Place d'une pastille à l'échelle 1, avec ses boutons dessous.
const LARGEUR: f32 = 122.0;
const HAUTEUR: f32 = 172.0;
/// Écart le plus large, et échelle la plus grande, quand il y a de la place pour tout voir en
/// grand sur une seule ligne.
const LARGEUR_MAX: f32 = 178.0;
const ECHELLE_MAX: f32 = 1.35;
/// Du haut d'une ligne au centre de ses pastilles.
const CENTRE: f32 = 76.0;
/// Bords de la toile, et place de la barre de familles en bas.
const BORDS: f32 = 40.0;
/// Place des boutons sous la voix finale, qui ne rapetissent pas avec le reste.
const BOUTONS: f32 = 72.0;
const PIED: f32 = 78.0;
const ECHELLES: [f32; 4] = [1.0, 0.92, 0.84, 0.76];

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Disposition {
    pub echelle: f32,
    pub par_ligne: usize,
    pub lignes: usize,
    /// D'un centre au suivant, en largeur et en hauteur.
    pub pas: Vec2,
    toile: Vec2,
}

impl Disposition {
    /// `places` compte les pastilles et les deux bouts, micro et voix finale.
    pub fn calculer(toile: Vec2, places: usize) -> Self {
        let largeur = toile.x - BORDS;
        let contient = |echelle: f32| ((largeur / (LARGEUR * echelle)) as usize).max(3);
        let lignes = |echelle: f32| places.div_ceil(contient(echelle));
        let tient = |echelle: &f32| {
            lignes(*echelle) as f32 * HAUTEUR * echelle <= Self::hauteur_libre(toile) + 10.0
        };
        // Une voix finale seule sur sa ligne est moche : on préfère alors l'échelle suivante.
        let orpheline = |echelle: &f32| places % contient(*echelle) == 1;
        let echelle = ECHELLES
            .into_iter()
            .filter(tient)
            .min_by_key(orpheline)
            .unwrap_or(ECHELLES[ECHELLES.len() - 1]);
        let par_ligne = contient(echelle).min(places);
        let lignes = lignes(echelle);
        let (pas, echelle) = if lignes == 1 {
            let pas = (largeur / places as f32).min(LARGEUR_MAX);
            let permise = (pas / LARGEUR).min(Self::hauteur_libre(toile) / HAUTEUR / 2.0);
            (pas, permise.clamp(echelle, ECHELLE_MAX))
        } else {
            (largeur / par_ligne as f32, echelle)
        };
        Self {
            echelle,
            par_ligne,
            lignes,
            pas: vec2(pas, HAUTEUR * echelle),
            toile,
        }
    }

    fn hauteur_libre(toile: Vec2) -> f32 {
        toile.y - PIED
    }

    /// Ce qui dépasse et demande de faire défiler.
    pub fn depassement(&self) -> f32 {
        let derniere = self.pas.y * (self.lignes - 1) as f32;
        let bas = derniere + (CENTRE + 41.0) * self.echelle + BOUTONS;
        (bas - Self::hauteur_libre(self.toile)).max(0.0)
    }

    pub fn ligne(&self, place: usize) -> usize {
        place / self.par_ligne
    }

    /// Vrai si la place est la dernière de sa ligne.
    pub fn en_bout(&self, place: usize) -> bool {
        (place + 1).is_multiple_of(self.par_ligne)
    }

    /// Centre de la première ligne, depuis le haut de la toile.
    pub fn premiere_ligne(&self) -> f32 {
        let reste = Self::hauteur_libre(self.toile) - self.pas.y * self.lignes as f32;
        reste.max(0.0) / 2.0 + CENTRE * self.echelle
    }

    /// Centre d'une place, depuis le coin haut gauche de la toile.
    pub fn centre(&self, place: usize) -> Vec2 {
        let colonne = (place % self.par_ligne) as f32 + 0.5;
        let gauche = self.toile.x / 2.0 - self.pas.x * self.par_ligne as f32 / 2.0;
        vec2(
            gauche + self.pas.x * colonne,
            self.premiere_ligne() + self.pas.y * self.ligne(place) as f32,
        )
    }

    /// Milieu du câble qui part de cette place : c'est là qu'on ajoute un effet.
    pub fn apres(&self, place: usize) -> Vec2 {
        let demi = self.pas.x / 2.0;
        let decalage = if self.en_bout(place) {
            demi.min(56.0 * self.echelle)
        } else {
            demi
        };
        self.centre(place) + vec2(decalage, 0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::noeuds::MAX_NOEUDS;

    const GRANDE: Vec2 = vec2(1360.0, 860.0);
    const NORMALE: Vec2 = vec2(680.0, 620.0);
    const PETITE: Vec2 = vec2(440.0, 440.0);

    #[test]
    fn une_chaine_courte_tient_sur_une_ligne_centree() {
        let d = Disposition::calculer(NORMALE, 4);
        assert_eq!(d.lignes, 1);
        let milieu = (d.centre(0).x + d.centre(3).x) / 2.0;
        assert!((milieu - NORMALE.x / 2.0).abs() < 0.01);
    }

    #[test]
    fn un_grand_ecran_agrandit_les_pastilles_un_petit_les_reduit() {
        let echelle = |toile, places| Disposition::calculer(toile, places).echelle;
        assert!(echelle(GRANDE, 6) > 1.2);
        assert!(echelle(PETITE, 18) < 0.8);
        assert!(echelle(GRANDE, 2) <= ECHELLE_MAX);
    }

    #[test]
    fn chaque_place_reste_dans_la_toile_et_a_sa_place_a_elle() {
        for toile in [PETITE, NORMALE, GRANDE] {
            for places in 2..=MAX_NOEUDS + 2 {
                let d = Disposition::calculer(toile, places);
                let centres: Vec<Vec2> = (0..places).map(|i| d.centre(i)).collect();
                for (i, a) in centres.iter().enumerate() {
                    let demi = 40.0 * d.echelle;
                    assert!(
                        a.x >= demi && a.x <= toile.x - demi,
                        "{places} places, {i} : {a:?}"
                    );
                    for b in &centres[..i] {
                        assert!(
                            (*a - *b).length() >= 80.0 * d.echelle,
                            "{places} : {a:?} {b:?}"
                        );
                    }
                }
                assert!(d.lignes * d.par_ligne >= places);
            }
        }
    }

    #[test]
    fn la_ligne_change_au_bon_endroit() {
        let d = Disposition::calculer(NORMALE, 12);
        assert!(d.lignes > 1);
        let bout = d.par_ligne - 1;
        assert!(d.en_bout(bout) && !d.en_bout(bout - 1));
        assert_eq!((d.ligne(bout), d.ligne(bout + 1)), (0, 1));
        assert!(d.centre(bout + 1).y > d.centre(bout).y);
        assert!(d.centre(bout + 1).x < d.centre(bout).x);
    }

    #[test]
    fn on_ne_defile_que_si_ca_depasse() {
        assert_eq!(Disposition::calculer(GRANDE, 18).depassement(), 0.0);
        assert!(Disposition::calculer(PETITE, 18).depassement() > 0.0);
    }

    #[test]
    fn on_ajoute_entre_deux_pastilles() {
        let d = Disposition::calculer(NORMALE, 4);
        let milieu = (d.centre(1) + d.centre(2)) / 2.0;
        assert!((d.apres(1) - milieu).length() < 0.01);
    }
}
