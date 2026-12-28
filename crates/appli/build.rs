//! Embarque les icônes et, pour Windows, les ressources de l'exe (icône, nom, version).
use std::{
    env,
    error::Error,
    fmt::Write,
    fs,
    path::{Path, PathBuf},
};

const ICONES: &str = "../../assets/icones";
const RESSOURCES: &str = "../../assets/app.res";

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed=../../assets");
    let sortie = PathBuf::from(env::var("OUT_DIR")?);
    fs::write(sortie.join("icones.rs"), table_des_icones()?)?;
    if env::var_os("CARGO_CFG_WINDOWS").is_some() && Path::new(RESSOURCES).exists() {
        // `canonicalize` rendrait un chemin en `\\\\?\\` que l'éditeur de liens de Microsoft refuse.
        let ressources = std::path::absolute(RESSOURCES)?;
        println!("cargo:rustc-link-arg-bins={}", ressources.display());
    }
    Ok(())
}

/// Écrit `svg(nom)`, qui rend le contenu d'une icône embarquée.
fn table_des_icones() -> Result<String, Box<dyn Error>> {
    let mut icones = fs::read_dir(ICONES)?
        .map(|icone| icone.map(|icone| icone.path()))
        .collect::<Result<Vec<_>, _>>()?;
    icones.sort();
    let mut table =
        String::from("pub fn svg(nom: &str) -> Option<&'static [u8]> {\n    Some(match nom {\n");
    for icone in icones {
        let nom = icone
            .file_stem()
            .ok_or("icône sans nom")?
            .to_string_lossy()
            .into_owned();
        let chemin = fs::canonicalize(&icone)?;
        writeln!(
            table,
            "        {nom:?} => include_bytes!({:?}),",
            chemin.to_string_lossy()
        )?;
    }
    table += "        _ => return None,\n    })\n}\n";
    Ok(table)
}
