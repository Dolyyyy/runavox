//! Range dans le programme les sons, les voix livrées et la liste des icônes du dépôt.
use std::{env, error::Error, fmt::Write, fs, path::PathBuf};

fn main() -> Result<(), Box<dyn Error>> {
    let sortie = PathBuf::from(env::var("OUT_DIR")?);

    let mut sons = String::from("const SONS: &[(&str, &[u8])] = &[\n");
    for (nom, chemin) in fichiers("../../sons", "ogg")? {
        writeln!(sons, "({nom:?}, include_bytes!({chemin:?})),")?;
    }
    fs::write(sortie.join("sons.rs"), sons + "];\n")?;

    let mut fiches = String::from("pub const TOUTES: &[(&str, &str)] = &[\n");
    for (nom, chemin) in fichiers("../../voix", "json")? {
        writeln!(fiches, "({nom:?}, include_str!({chemin:?})),")?;
    }
    fs::write(sortie.join("voix.rs"), fiches + "];\n")?;

    let mut icones = String::from("const ICONES: &[&str] = &[\n");
    for (nom, _) in fichiers("../../assets/icones", "svg")? {
        writeln!(icones, "{nom:?},")?;
    }
    fs::write(sortie.join("icones.rs"), icones + "];\n")?;
    Ok(())
}

/// Les fichiers d'un dossier avec cette extension, par ordre de nom : leur nom sans extension et
/// leur chemin complet.
fn fichiers(dossier: &str, extension: &str) -> Result<Vec<(String, String)>, Box<dyn Error>> {
    println!("cargo:rerun-if-changed={dossier}");
    let mut trouves = Vec::new();
    for entree in fs::read_dir(dossier)? {
        let chemin = fs::canonicalize(entree?.path())?;
        if chemin.extension().is_none_or(|e| e != extension) {
            continue;
        }
        let (Some(nom), Some(complet)) = (
            chemin.file_stem().and_then(|nom| nom.to_str()),
            chemin.to_str(),
        ) else {
            return Err(format!("nom de fichier illisible : {}", chemin.display()).into());
        };
        trouves.push((nom.to_owned(), complet.to_owned()));
    }
    trouves.sort();
    Ok(trouves)
}
