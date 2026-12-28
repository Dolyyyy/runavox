//! `--verifier` : contrôle les voix du dépôt avant de les publier, dans l'intégration continue.
use crate::{Resultat, documentation, dossier};
use runavox_moteur::voix;
use std::path::Path;

/// Le seul fichier d'un dossier de voix qui n'est pas une voix.
const EXPLICATIONS: &str = "README.md";

pub fn lancer(racine: &Path) -> Resultat {
    let defauts = defauts(racine)?;
    if defauts.is_empty() {
        println!("Tout est bon.");
        return Ok(());
    }
    let pluriel = if defauts.len() > 1 { "s" } else { "" };
    Err(format!(
        "{}\n\n{} chose{pluriel} à corriger.",
        defauts.join("\n"),
        defauts.len()
    ))
}

fn defauts(racine: &Path) -> Resultat<Vec<String>> {
    let mut defauts = defauts_du_dossier(&racine.join("voix"))?;
    defauts.extend(defauts_du_dossier(&racine.join("communaute"))?);
    if !documentation::a_jour(racine)? {
        defauts.push(format!(
            "{} : la liste des effets n'est plus à jour, lance runavox-outils --documentation",
            documentation::FICHIER
        ));
    }
    Ok(defauts)
}

/// Une phrase par chose à corriger, avec le nom du fichier devant.
pub fn defauts_du_dossier(dossier: &Path) -> Resultat<Vec<String>> {
    let mut defauts = Vec::new();
    for chemin in dossier::contenu(dossier)? {
        if chemin.file_name().is_some_and(|nom| nom == EXPLICATIONS) {
            continue;
        }
        let phrase = |defaut: String| format!("{} : {defaut}", chemin.display());
        if !dossier::est_une_fiche(&chemin) {
            defauts.push(phrase("ce n'est pas un fichier de voix (.json)".into()));
            continue;
        }
        let nom = dossier::nom(&chemin);
        let slug = voix::slug(nom);
        if slug.is_empty() {
            defauts.push(phrase(
                "le nom du fichier doit être en lettres sans accent".into(),
            ));
        } else if slug != nom {
            defauts.push(phrase(format!("le fichier doit s'appeler {slug}.json")));
        }
        match dossier::lire_fiche(&chemin) {
            Err(erreur) => defauts.push(erreur),
            Ok(fiche) => defauts.extend(fiche.defauts().into_iter().map(phrase)),
        }
    }
    Ok(defauts)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dossier::{DossierDEssai, FICHE_D_ESSAI};

    #[test]
    fn le_depot_est_bon_a_publier() {
        let racine = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert_eq!(defauts(&racine).unwrap(), [""; 0]);
    }

    #[test]
    fn chaque_faute_est_dite_avec_son_fichier() {
        let essai = DossierDEssai::new("verifier");
        essai.poser("README.md", "");
        essai.poser("bonne.json", FICHE_D_ESSAI);
        for (nom, contenu, phrase) in [
            ("Ogre Bleu.json", FICHE_D_ESSAI.into(), "ogre-bleu.json"),
            ("con.json", FICHE_D_ESSAI.into(), "con-voix.json"),
            ("notes.txt", String::new(), "pas un fichier de voix"),
            ("vide.json", String::new(), "fiche illisible"),
            (
                "categorie.json",
                FICHE_D_ESSAI.replace("Créatures", "Mes voix"),
                "catégorie inconnue",
            ),
            (
                "icone.json",
                FICHE_D_ESSAI.replace("\"ogre\"", "\"licorne\""),
                "icône inconnue",
            ),
            (
                "bornes.json",
                FICHE_D_ESSAI.replace("h=-6", "h=-60"),
                "hors des bornes",
            ),
            (
                "volume.json",
                FICHE_D_ESSAI.replace("-2.5", "-60"),
                "le volume doit être entre",
            ),
        ] {
            let chemin = essai.poser(nom, &contenu);
            let defauts = defauts_du_dossier(&essai.0).unwrap();
            assert_eq!(defauts.len(), 1, "{nom} : {defauts:?}");
            assert!(
                defauts[0].contains(nom) && defauts[0].contains(phrase),
                "{defauts:?}"
            );
            std::fs::remove_file(chemin).unwrap();
        }
        assert!(defauts_du_dossier(&essai.0).unwrap().is_empty());
        assert!(defauts(&essai.0).is_err(), "les dossiers manquent");
    }
}
