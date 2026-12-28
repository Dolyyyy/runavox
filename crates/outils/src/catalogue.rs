//! `--catalogue` : rassemble `communaute/*.json` dans le fichier que l'appli télécharge.
use crate::{Resultat, dossier};
use std::path::Path;

pub fn lancer(dossier: &Path, sortie: &Path) -> Resultat {
    let mut fiches = Vec::new();
    for (chemin, mut fiche) in dossier::fiches(dossier)? {
        if let Some(defaut) = fiche.defauts().first() {
            return Err(format!("{} : {defaut}", chemin.display()));
        }
        fiche.id = dossier::nom(&chemin).to_owned();
        fiches.push(fiche);
    }
    let json = serde_json::to_vec(&fiches).map_err(|e| format!("catalogue impossible : {e}"))?;
    dossier::ecrire(sortie, json)?;
    println!("{} voix", fiches.len());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dossier::{DossierDEssai, FICHE_D_ESSAI};
    use runavox_moteur::voix;

    #[test]
    fn l_appli_relit_le_catalogue() {
        let essai = DossierDEssai::new("catalogue");
        essai.poser("communaute/README.md", "bonjour");
        essai.poser("communaute/ogre.json", FICHE_D_ESSAI);
        essai.poser("communaute/ogre-2.json", FICHE_D_ESSAI);
        let sortie = essai.0.join("catalogue.json");
        lancer(&essai.0.join("communaute"), &sortie).unwrap();
        let recues = voix::catalogue(&dossier::lire(&sortie).unwrap());
        let ids: Vec<&str> = recues.iter().map(|v| v.id.as_str()).collect();
        assert_eq!(ids, ["c-ogre-2", "c-ogre"]);
    }

    #[test]
    fn une_fiche_fausse_arrete_tout() {
        let essai = DossierDEssai::new("catalogue-faux");
        essai.poser(
            "communaute/faux.json",
            &FICHE_D_ESSAI.replace("geant", "licorne"),
        );
        let sortie = essai.0.join("catalogue.json");
        let erreur = lancer(&essai.0.join("communaute"), &sortie).unwrap_err();
        assert!(erreur.contains("effet inconnu : licorne"), "{erreur}");
        assert!(!sortie.exists());
    }
}
