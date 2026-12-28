//! Une voix tirée au sort, mais qui se tient : un personnage, une matière, un lieu.
use super::{Famille, MODELES, Modele, Noeud, Recette, modele};
use crate::genres::{Genre, Unite};

/// Écart maximal d'un réglage tiré au sort, en proportion de ses bornes.
const ECART: f32 = 0.12;
/// Au-delà, un réglage très large (des hertz) bougerait beaucoup trop.
const ETENDUE_MAX: f32 = 20.0;

impl Recette {
    /// `tirage` donne un nombre de 0 à 1 à chaque appel.
    pub fn au_hasard(tirage: &mut impl FnMut() -> f32) -> Self {
        let mut noeuds = vec![pastille(Famille::Personnages, |_| true, tirage)];
        if tirage() < 0.6 {
            noeuds.push(pastille(Famille::Gorge, se_melange, tirage));
        }
        if tirage() < 0.45 {
            noeuds.push(pastille(
                Famille::Creatures,
                |m| m.genre == Genre::Bete,
                tirage,
            ));
        }
        if tirage() < 0.45 {
            noeuds.push(pastille(Famille::Matiere, |m| m.id != "abime", tirage));
        }
        noeuds.extend(modele("cinema").map(Noeud::de));
        if tirage() < 0.75 {
            noeuds.push(pastille(Famille::Lieux, |_| true, tirage));
        }
        if tirage() < 0.25 {
            noeuds.push(pastille(
                Famille::Creatures,
                |m| m.genre == Genre::Repos,
                tirage,
            ));
        }
        if tirage() < 0.25 {
            noeuds.push(pastille(Famille::Ambiances, |_| true, tirage));
        }
        Self { noeuds, gain: 0.0 }
    }
}

/// Les effets de gorge qui s'ajoutent à un personnage sans l'effacer.
fn se_melange(modele: &Modele) -> bool {
    !matches!(modele.genre, Genre::Hauteur | Genre::Note | Genre::Chant) && modele.id != "murmure"
}

/// Une pastille de la famille, avec ses réglages un peu décalés.
fn pastille(
    famille: Famille,
    convient: impl Fn(&Modele) -> bool,
    tirage: &mut impl FnMut() -> f32,
) -> Noeud {
    let choix: Vec<&'static Modele> = MODELES
        .iter()
        .filter(|modele| modele.famille == famille && convient(modele))
        .collect();
    let place = (tirage() * choix.len() as f32) as usize;
    let mut noeud = Noeud::de(choix[place % choix.len()]);
    for (valeur, reglage) in noeud
        .valeurs
        .iter_mut()
        .zip(noeud.modele.genre.reglages())
        .filter(|(_, reglage)| !matches!(reglage.unite, Unite::Choix(_)))
    {
        // L'adaptation à la voix de chacun fait le personnage : on n'y touche pas.
        if reglage.cle == "a" {
            continue;
        }
        let etendue = (reglage.max - reglage.min).min(ETENDUE_MAX);
        *valeur = (*valeur + (tirage() - 0.5) * ECART * etendue).clamp(reglage.min, reglage.max);
    }
    noeud
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::noeuds::{MAX_NOEUDS, ecrite_stricte};

    #[test]
    fn mille_tirages_donnent_mille_chaines_valides() {
        let mut graine = 1u32;
        let mut tirage = || {
            graine = graine.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            graine as f32 / u32::MAX as f32
        };
        for _ in 0..1000 {
            let recette = Recette::au_hasard(&mut tirage);
            assert!((2..=MAX_NOEUDS).contains(&recette.noeuds.len()));
            assert_eq!(recette.noeuds[0].modele.famille, Famille::Personnages);
            ecrite_stricte(&recette.lignes().join("|")).unwrap();
        }
    }

    #[test]
    fn un_tirage_au_bout_ne_sort_pas_de_la_liste() {
        for bout in [0.0, 1.0] {
            assert!(!Recette::au_hasard(&mut || bout).noeuds.is_empty());
        }
    }
}
