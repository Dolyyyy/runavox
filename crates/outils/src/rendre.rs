//! `--rendre` : écouter un extrait dans toutes les voix, et tous les bruitages.
use crate::{Resultat, dossier, mesures};
use runavox_moteur::{
    genres::Genre,
    noeuds::Recette,
    sons::{self, Bruit},
    unites::{DemiTons, Hertz},
    voix::{self, Voix},
};
use std::{fs, path::Path};

/// `demande` est le nom d'une voix livrée ou d'un bruitage, ou le chemin d'un fichier de voix.
pub fn lancer(extrait: &Path, sortie: &Path, demande: Option<&str>) -> Resultat {
    let (voix, bruits) = choisir(demande)?;
    fs::create_dir_all(sortie).map_err(|e| dossier::erreur(sortie, &e))?;
    if !voix.is_empty() {
        rendre_voix(&mesures::lire(extrait)?, &voix, sortie)?;
    }
    bruits
        .into_iter()
        .try_for_each(|bruit| rendre_bruit(bruit, sortie))
}

fn choisir(demande: Option<&str>) -> Resultat<(Vec<Voix>, Vec<&'static Bruit>)> {
    if let Some(chemin) = demande.map(Path::new).filter(|c| dossier::est_une_fiche(c)) {
        let voix = dossier::lire_fiche(chemin)?
            .vers_voix(dossier::nom(chemin))
            .map_err(|e| format!("{} : {e}", chemin.display()))?;
        return Ok((vec![voix], Vec::new()));
    }
    let voulu = |id: &str| demande.is_none_or(|nom| nom == id);
    let mut voix = voix::livrees();
    voix.retain(|v| voulu(&v.id));
    let bruits: Vec<_> = sons::LIVRES.iter().filter(|b| voulu(b.id)).collect();
    if voix.is_empty() && bruits.is_empty() {
        return Err(format!(
            "ni voix ni bruitage « {} » : c'est le nom du fichier dans voix/, sans .json",
            demande.unwrap_or_default()
        ));
    }
    Ok((voix, bruits))
}

fn rendre_voix(extrait: &[f32], voix: &[Voix], sortie: &Path) -> Resultat {
    let hauteur = mesures::hauteur(extrait);
    println!(
        "{:<18}{:>8}{:>8}{:>8}{:>8}{:>8}",
        "voix", "f0", "attendu", "volume", "crete", "cpu%"
    );
    println!(
        "{:<18}{:>8.0}{:>8}{:>8.1}",
        "(origine)",
        hauteur.0,
        "",
        mesures::volume(extrait).0
    );
    for v in voix {
        let (mut son, charge) =
            mesures::passer(extrait, hauteur, &v.recette).map_err(|e| format!("{} : {e}", v.id))?;
        mesures::limiter(&mut son);
        println!(
            "{:<18}{:>8.0}{:>8.0}{:>8.1}{:>8.2}{:>8.2}",
            v.id,
            mesures::hauteur(&son).0,
            hauteur_attendue(hauteur, &v.recette).0,
            mesures::volume(&son).0,
            mesures::crete(&son),
            charge
        );
        mesures::ecrire(&sortie.join(format!("{}.wav", v.id)), &son)?;
    }
    Ok(())
}

/// Ce que la voix demande, sans compter l'adaptation à celui qui parle.
fn hauteur_attendue(origine: Hertz, recette: &Recette) -> Hertz {
    let decalage = recette
        .noeuds
        .iter()
        .filter(|noeud| noeud.modele.genre == Genre::Hauteur)
        .map(|noeud| noeud.valeurs[0])
        .sum();
    Hertz(origine.0 * DemiTons(decalage).ratio())
}

fn rendre_bruit(bruit: &Bruit, sortie: &Path) -> Resultat {
    let son = sons::fabriquer(bruit.id);
    println!(
        "{:<18} {:.1}s vol {:.1} crete {:.2}",
        bruit.id,
        mesures::duree(&son).0,
        mesures::volume(&son).0,
        mesures::crete(&son)
    );
    mesures::ecrire(&sortie.join(format!("{}.wav", bruit.id)), &son)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dossier::{DossierDEssai, FICHE_D_ESSAI};

    const EXTRAIT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../moteur/essais/homme.ogg");

    #[test]
    fn une_seule_voix_ou_un_seul_bruitage() {
        let essai = DossierDEssai::new("rendre");
        for nom in ["troll", "s-cloche"] {
            let sortie = essai.0.join(nom);
            lancer(Path::new(EXTRAIT), &sortie, Some(nom)).unwrap();
            let ecrits = dossier::contenu(&sortie).unwrap();
            assert_eq!(ecrits, [sortie.join(format!("{nom}.wav"))]);
        }
        let fiche = essai.poser("ogre.json", FICHE_D_ESSAI);
        lancer(Path::new(EXTRAIT), &essai.0, fiche.to_str()).unwrap();
        assert!(essai.0.join("ogre.wav").exists());
        let erreur = lancer(Path::new(EXTRAIT), &essai.0, Some("licorne")).unwrap_err();
        assert!(erreur.contains("licorne"), "{erreur}");
    }
}
