//! Mises à jour. Au démarrage, l'appli se remplace toute seule si une version plus récente
//! existe ; ensuite elle regarde de temps en temps et la propose, sans jamais couper le son.
//!
//! Chaque version publiée sur GitHub porte `Runavox.exe` et `version.json` (numéro, taille,
//! empreinte SHA-256). Rien n'est lancé si l'empreinte ne correspond pas.
use crate::reseau::{GitHub, Limites, Source};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    path::{Path, PathBuf},
    time::Duration,
};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const DEPOT: &str = "https://github.com/Dolyyyy/runavox";
const TAILLE_MAX: u64 = 200 * 1024 * 1024;

#[derive(Clone, PartialEq, Debug, Deserialize)]
pub struct Annonce {
    pub version: String,
    pub sha256: String,
    pub taille: u64,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub enum Etape {
    #[default]
    Rien,
    /// Une version plus récente existe, la personne choisit quand l'installer.
    Disponible(Annonce),
    /// Téléchargement, de 0 à 100.
    Telecharge(String, u8),
    Echec(String),
}

/// Une version compilée chez soi porte le numéro 0.0.0 : elle ne se remplace jamais.
pub fn active() -> bool {
    VERSION != "0.0.0" && cfg!(windows)
}

fn numero(v: &str) -> Option<(u32, u32, u32)> {
    let mut m = v
        .trim()
        .trim_start_matches('v')
        .split('.')
        .map(|x| x.parse::<u32>().ok());
    let n = (m.next()??, m.next()??, m.next()??);
    m.next().is_none().then_some(n)
}

pub fn plus_recente(candidate: &str, actuelle: &str) -> bool {
    matches!((numero(candidate), numero(actuelle)), (Some(a), Some(b)) if a > b)
}

pub fn chercher() -> Result<Option<Annonce>, String> {
    let limites = Limites {
        octets: 16 * 1024,
        duree: Duration::from_secs(6),
    };
    let brut = GitHub.lire(
        &format!("{DEPOT}/releases/latest/download/version.json"),
        limites,
        &|_| {},
    )?;
    let a: Annonce =
        serde_json::from_slice(&brut).map_err(|_| "annonce de version illisible".to_string())?;
    Ok(plus_recente(&a.version, VERSION).then_some(a))
}

pub fn verifier(a: &Annonce, exe: &[u8]) -> Result<(), String> {
    if exe.len() as u64 != a.taille {
        return Err("téléchargement incomplet".into());
    }
    let empreinte: String = Sha256::digest(exe)
        .iter()
        .map(|o| format!("{o:02x}"))
        .collect();
    if !empreinte.eq_ignore_ascii_case(a.sha256.trim()) {
        return Err("le fichier reçu n'est pas celui annoncé".into());
    }
    if !exe.starts_with(b"MZ") {
        return Err("le fichier reçu n'est pas un programme".into());
    }
    Ok(())
}

/// Télécharge, vérifie, puis prend la place du programme en cours. Ne relance rien.
pub fn installer(a: &Annonce, suivi: impl Fn(u8)) -> Result<(), String> {
    if a.taille > TAILLE_MAX || numero(&a.version).is_none() {
        return Err("annonce de version anormale".into());
    }
    let limites = Limites {
        octets: a.taille + 1,
        duree: Duration::from_secs(300),
    };
    let exe = GitHub.lire(
        &format!("{DEPOT}/releases/download/v{}/Runavox.exe", a.version),
        limites,
        &|n| suivi((n * 100 / a.taille.max(1)).min(100) as u8),
    )?;
    verifier(a, &exe)?;
    remplacer(&std::env::current_exe().map_err(|e| e.to_string())?, &exe)
}

fn voisin(exe: &Path, fin: &str) -> PathBuf {
    let mut n = exe.file_name().unwrap_or_default().to_os_string();
    n.push(fin);
    exe.with_file_name(n)
}

/// Windows refuse d'écraser un programme ouvert, mais accepte de le renommer.
pub fn remplacer(exe: &Path, nouveau: &[u8]) -> Result<(), String> {
    let (neuf, ancien) = (voisin(exe, ".neuf"), voisin(exe, ".ancien"));
    let err = |e: std::io::Error| format!("impossible d'écrire dans le dossier de Runavox ({e})");
    std::fs::write(&neuf, nouveau).map_err(err)?;
    let _ = std::fs::remove_file(&ancien);
    std::fs::rename(exe, &ancien).map_err(|e| {
        let _ = std::fs::remove_file(&neuf);
        err(e)
    })?;
    std::fs::rename(&neuf, exe).map_err(|e| {
        let _ = std::fs::rename(&ancien, exe);
        err(e)
    })
}

/// Relance le programme qui vient d'être mis en place.
pub fn relancer() -> ! {
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::process::Command::new(exe).arg("--apres-maj").spawn();
    }
    std::process::exit(0)
}

/// Efface l'ancien programme, qui peut mettre quelques secondes à se fermer.
pub fn nettoyer() {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let ancien = voisin(&exe, ".ancien");
    for _ in 0..20 {
        if !ancien.exists() || std::fs::remove_file(&ancien).is_ok() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(500));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compare_les_versions_par_nombre() {
        assert!(plus_recente("0.10.0", "0.9.9"));
        assert!(plus_recente("v1.0.0", "0.99.0"));
        assert!(!plus_recente("0.3.0", "0.3.0"));
        assert!(!plus_recente("0.2.9", "0.3.0"));
        for x in ["", "1.2", "1.2.3.4", "a.b.c", "1.2.3-beta"] {
            assert!(!plus_recente(x, "0.0.1"), "{x}");
        }
    }

    #[test]
    fn refuse_un_programme_different_de_celui_annonce() {
        let exe = b"MZ un programme".to_vec();
        let sha256: String = Sha256::digest(&exe)
            .iter()
            .map(|o| format!("{o:02x}"))
            .collect();
        let a = Annonce {
            version: "1.0.0".into(),
            sha256,
            taille: exe.len() as u64,
        };
        assert!(verifier(&a, &exe).is_ok());
        assert!(verifier(&a, b"MZ un prOgramme").is_err());
        assert!(verifier(&a, &exe[..5]).is_err());
        let faux = b"pas un exe";
        let sha256: String = Sha256::digest(faux)
            .iter()
            .map(|o| format!("{o:02x}"))
            .collect();
        assert!(
            verifier(
                &Annonce {
                    version: "1.0.0".into(),
                    sha256,
                    taille: faux.len() as u64
                },
                faux
            )
            .is_err()
        );
    }

    #[test]
    fn remplace_le_programme_et_garde_l_ancien() {
        let d = std::env::temp_dir().join(format!("runavox-essai-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let exe = d.join("Runavox.exe");
        std::fs::write(&exe, "vieux").unwrap();
        remplacer(&exe, b"neuf").unwrap();
        remplacer(&exe, b"plus neuf").unwrap();
        assert_eq!(std::fs::read(&exe).unwrap(), b"plus neuf");
        assert_eq!(
            std::fs::read(d.join("Runavox.exe.ancien")).unwrap(),
            b"neuf"
        );
        assert!(!d.join("Runavox.exe.neuf").exists());
        std::fs::remove_dir_all(d).unwrap();
    }
}
