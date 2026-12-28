//! `--niveaux` : mesure le volume de chaque voix et l'écrit dans `voix/*.json`.
use crate::{Resultat, dossier, mesures};
use runavox_moteur::{
    genres::Genre,
    noeuds::Recette,
    unites::{Decibels, Hertz},
};
use std::path::Path;

/// Une correction plus forte cacherait un défaut de la voix.
const CORRECTION_MIN: Decibels = Decibels(-18.0);
const CORRECTION_MAX: Decibels = Decibels(18.0);

pub fn lancer(racine: &Path, extraits: &[&str]) -> Resultat {
    let extraits = extraits
        .iter()
        .map(|chemin| {
            let extrait = mesures::lire(Path::new(chemin))?;
            let hauteur = mesures::hauteur(&extrait);
            Ok((extrait, hauteur))
        })
        .collect::<Resultat<Vec<_>>>()?;
    for (chemin, mut fiche) in dossier::fiches(&racine.join("voix"))? {
        let id = dossier::nom(&chemin).to_owned();
        let phrase = |erreur: String| format!("{id} : {erreur}");
        let voix = fiche.vers_voix(&id).map_err(|e| phrase(e.to_string()))?;
        let correction = correction(voix.recette, &extraits).map_err(phrase)?;
        fiche.volume = correction.arrondi();
        dossier::ecrire(&chemin, fiche.ecrire()?)?;
        println!("{id} {:.1}", correction.0);
    }
    Ok(())
}

/// De combien monter la voix pour qu'elle soit aussi forte que les extraits, en moyenne.
fn correction(mut recette: Recette, extraits: &[(Vec<f32>, Hertz)]) -> Resultat<Decibels> {
    recette.gain = 0.0;
    // Ce qui sonne pendant les silences ne dit rien du volume de la parole.
    recette
        .noeuds
        .retain(|noeud| !matches!(noeud.modele.genre, Genre::Fond | Genre::Repos));
    let mut somme = 0.0;
    for (extrait, hauteur) in extraits {
        let (son, _) = mesures::passer(extrait, *hauteur, &recette)?;
        let ecart = Decibels(mesures::volume(extrait).0 - mesures::volume(&son).0);
        somme += ecart.borner(CORRECTION_MIN, CORRECTION_MAX).0;
    }
    Ok(Decibels(somme / extraits.len() as f32))
}

#[cfg(test)]
mod tests {
    use super::*;
    use runavox_moteur::noeuds::ecrite;

    #[test]
    fn la_correction_annule_le_volume_de_la_voix() {
        let extrait: Vec<f32> = (0..48_000).map(|i| (i as f32 * 0.03).sin() * 0.1).collect();
        let extrait = (extrait, Hertz(229.0));
        for (chaine, attendue) in [("volume f=-6", 6.0), ("volume f=4 | f-vent f=1", -4.0)] {
            let mesuree =
                correction(ecrite(chaine).unwrap(), std::slice::from_ref(&extrait)).unwrap();
            assert!((mesuree.0 - attendue).abs() < 0.2, "{chaine} : {mesuree:?}");
        }
    }
}
