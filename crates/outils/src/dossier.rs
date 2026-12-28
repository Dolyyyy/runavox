//! Lecture d'un dossier de voix.
use crate::Resultat;
use runavox_moteur::voix::Fiche;
use std::{
    fs, io,
    path::{Path, PathBuf},
};

/// Une fiche pèse moins d'un kilo-octet. Un fichier énorme n'en est pas une.
const FICHE_MAX: u64 = 16 * 1024;

/// Phrase pour une erreur de fichier.
pub fn erreur(chemin: &Path, cause: &io::Error) -> String {
    let raison = match cause.kind() {
        io::ErrorKind::NotFound => "introuvable".to_owned(),
        io::ErrorKind::PermissionDenied => "accès refusé".to_owned(),
        _ => cause.to_string(),
    };
    format!("{} : {raison}", chemin.display())
}

pub fn lire(chemin: &Path) -> Resultat<Vec<u8>> {
    fs::read(chemin).map_err(|e| erreur(chemin, &e))
}

pub fn ecrire(chemin: &Path, contenu: impl AsRef<[u8]>) -> Resultat {
    fs::write(chemin, contenu).map_err(|e| erreur(chemin, &e))
}

/// Tout ce que contient un dossier, par ordre de nom.
pub fn contenu(dossier: &Path) -> Resultat<Vec<PathBuf>> {
    let mut chemins = fs::read_dir(dossier)
        .and_then(|entrees| {
            entrees
                .map(|entree| entree.map(|e| e.path()))
                .collect::<io::Result<Vec<_>>>()
        })
        .map_err(|e| erreur(dossier, &e))?;
    chemins.sort();
    Ok(chemins)
}

pub fn est_une_fiche(chemin: &Path) -> bool {
    chemin.extension().is_some_and(|e| e == "json")
}

/// Nom du fichier sans son extension. Vide s'il n'est pas lisible.
pub fn nom(chemin: &Path) -> &str {
    chemin
        .file_stem()
        .and_then(|nom| nom.to_str())
        .unwrap_or_default()
}

pub fn lire_fiche(chemin: &Path) -> Resultat<Fiche> {
    let taille = fs::metadata(chemin).map_err(|e| erreur(chemin, &e))?.len();
    if taille > FICHE_MAX {
        return Err(format!(
            "{} : trop gros pour une voix ({taille} octets)",
            chemin.display()
        ));
    }
    Fiche::lire(&lire(chemin)?).map_err(|e| format!("{} : {e}", chemin.display()))
}

/// Toutes les fiches d'un dossier. S'arrête à la première illisible.
pub fn fiches(dossier: &Path) -> Resultat<Vec<(PathBuf, Fiche)>> {
    contenu(dossier)?
        .into_iter()
        .filter(|chemin| est_une_fiche(chemin))
        .map(|chemin| lire_fiche(&chemin).map(|fiche| (chemin, fiche)))
        .collect()
}

/// Un dossier vide pour un test, effacé à la fin.
#[cfg(test)]
pub struct DossierDEssai(pub PathBuf);

#[cfg(test)]
impl DossierDEssai {
    pub fn new(nom: &str) -> Self {
        let chemin =
            std::env::temp_dir().join(format!("runavox-outils-{nom}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&chemin);
        fs::create_dir_all(&chemin).unwrap();
        Self(chemin)
    }

    pub fn poser(&self, nom: &str, contenu: &str) -> PathBuf {
        let chemin = self.0.join(nom);
        fs::create_dir_all(chemin.parent().unwrap()).unwrap();
        fs::write(&chemin, contenu).unwrap();
        chemin
    }
}

#[cfg(test)]
impl Drop for DossierDEssai {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[cfg(test)]
pub const FICHE_D_ESSAI: &str = r#"{
  "nom": "Ogre",
  "categorie": "Créatures",
  "description": "Il a faim",
  "icone": "ogre",
  "auteur": "quelquun",
  "volume": -2.5,
  "effets": [
    "geant h=-6"
  ]
}
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_fiches_se_lisent_par_ordre_de_nom() {
        let essai = DossierDEssai::new("fiches");
        for nom in ["b.json", "a.json", "README.md"] {
            essai.poser(nom, FICHE_D_ESSAI);
        }
        let fiches = fiches(&essai.0).unwrap();
        let noms: Vec<&str> = fiches.iter().map(|(chemin, _)| nom(chemin)).collect();
        assert_eq!(noms, ["a", "b"]);
    }

    #[test]
    fn un_fichier_absent_enorme_ou_casse_donne_une_phrase() {
        let essai = DossierDEssai::new("casse");
        let enorme = essai.poser("enorme.json", &" ".repeat(20_000));
        let casse = essai.poser("casse.json", "{");
        assert!(lire_fiche(&enorme).unwrap_err().contains("trop gros"));
        assert!(lire_fiche(&casse).unwrap_err().contains("fiche illisible"));
        let absent = lire_fiche(&essai.0.join("absent.json")).unwrap_err();
        assert!(absent.ends_with("absent.json : introuvable"), "{absent}");
    }
}
