//! Mises à jour. Au démarrage, l'appli se remplace toute seule si une version plus récente
//! existe ; ensuite elle regarde de temps en temps et la propose, sans jamais couper le son.
//!
//! Chaque version publiée sur GitHub porte `Runavox.exe` et `version.json` (numéro, taille,
//! empreinte SHA-256). Rien n'est lancé si l'empreinte ne correspond pas.
mod remplacement;

pub use remplacement::{APRES_MAJ, nettoyer, preparer};

use crate::reseau::{Limites, Source};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{fmt, str::FromStr, time::Duration};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const DEPOT: &str = "https://github.com/Dolyyyy/runavox";

const TAILLE_MAX: u64 = 200 * 1024 * 1024;
const LIMITES_ANNONCE: Limites = Limites {
    octets: 16 * 1024,
    duree: Duration::from_secs(6),
};
const DUREE_TELECHARGEMENT: Duration = Duration::from_secs(900);

/// Le contenu de `version.json`. Il vient d'Internet : ne s'en servir qu'une fois vérifié.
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

/// Trois nombres, comparés un par un : 0.10.0 vient après 0.9.9.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Numero {
    majeur: u32,
    mineur: u32,
    correctif: u32,
}

impl FromStr for Numero {
    type Err = String;

    fn from_str(texte: &str) -> Result<Self, String> {
        let anormal = || "Le numéro de la nouvelle version est anormal.".to_string();
        let texte = texte.trim();
        let mut nombres = texte.strip_prefix('v').unwrap_or(texte).split('.');
        let mut suivant = || {
            let nombre = nombres.next().ok_or_else(anormal)?;
            if !nombre.bytes().all(|octet| octet.is_ascii_digit()) {
                return Err(anormal());
            }
            nombre.parse().map_err(|_| anormal())
        };
        let numero = Self {
            majeur: suivant()?,
            mineur: suivant()?,
            correctif: suivant()?,
        };
        match nombres.next() {
            None => Ok(numero),
            Some(_) => Err(anormal()),
        }
    }
}

impl fmt::Display for Numero {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.majeur, self.mineur, self.correctif)
    }
}

impl Annonce {
    /// Refuse d'avance ce qui ne peut pas être une vraie version. L'adresse est refaite à partir
    /// du numéro lu, pour qu'une annonce piégée ne puisse pas mener ailleurs.
    fn adresse(&self) -> Result<String, String> {
        let numero: Numero = self.version.parse()?;
        let empreinte = self.sha256.trim();
        let hexadecimale =
            empreinte.len() == 64 && empreinte.bytes().all(|octet| octet.is_ascii_hexdigit());
        if self.taille == 0 || self.taille > TAILLE_MAX || !hexadecimale {
            return Err("L'annonce de la nouvelle version est anormale.".into());
        }
        Ok(format!("{DEPOT}/releases/download/v{numero}/Runavox.exe"))
    }

    fn verifier(&self, programme: &[u8]) -> Result<(), String> {
        if programme.len() as u64 != self.taille {
            return Err("Le téléchargement est incomplet.".into());
        }
        if !empreinte(programme).eq_ignore_ascii_case(self.sha256.trim()) {
            return Err("Le fichier reçu n'est pas celui annoncé.".into());
        }
        if !programme.starts_with(b"MZ") {
            return Err("Le fichier reçu n'est pas un programme.".into());
        }
        Ok(())
    }
}

/// SHA-256, en hexadécimal.
pub fn empreinte(contenu: &[u8]) -> String {
    Sha256::digest(contenu)
        .iter()
        .map(|octet| format!("{octet:02x}"))
        .collect()
}

/// Une version compilée chez soi porte le numéro 0.0.0 : elle ne se remplace jamais.
pub fn active() -> bool {
    VERSION != "0.0.0" && cfg!(windows)
}

/// La version publiée, si elle est plus récente que celle-ci.
pub fn chercher(source: &impl Source) -> Result<Option<Annonce>, String> {
    chercher_apres(source, VERSION)
}

fn chercher_apres(source: &impl Source, actuelle: &str) -> Result<Option<Annonce>, String> {
    let adresse = format!("{DEPOT}/releases/latest/download/version.json");
    let brut = source.lire(&adresse, LIMITES_ANNONCE, &|_| {})?;
    let annonce: Annonce = serde_json::from_slice(&brut)
        .map_err(|_| "L'annonce de la nouvelle version est illisible.".to_string())?;
    let actuelle: Numero = actuelle.parse()?;
    let publiee: Numero = annonce.version.parse()?;
    Ok((publiee > actuelle).then_some(annonce))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::essais::FausseSource;

    fn annonce(programme: &[u8]) -> Annonce {
        Annonce {
            version: "1.0.0".into(),
            sha256: empreinte(programme),
            taille: programme.len() as u64,
        }
    }

    #[test]
    fn les_versions_se_comparent_par_nombre() {
        let numero = |texte: &str| texte.parse::<Numero>().unwrap();
        assert!(numero("0.10.0") > numero("0.9.9"));
        assert!(numero("v1.0.0") > numero("0.99.0"));
        assert!(numero("0.3.0") == numero("0.3.0"));
        assert!(numero("0.2.9") < numero("0.3.0"));
        for faux in [
            "",
            "1.2",
            "1.2.3.4",
            "a.b.c",
            "1.2.3-beta",
            "1.+2.3",
            "vv1.2.3",
            "1..3",
        ] {
            assert!(faux.parse::<Numero>().is_err(), "{faux}");
        }
    }

    #[test]
    fn seule_une_version_plus_recente_est_retenue() {
        let source = |version: &str| {
            let json = format!(r#"{{"version":"{version}","sha256":"","taille":1}}"#);
            FausseSource::avec("version.json", json.as_bytes())
        };
        let trouvee = |version| chercher_apres(&source(version), "0.3.0").unwrap().is_some();
        assert!(trouvee("0.3.1"));
        assert!(!trouvee("0.3.0"), "la même");
        assert!(!trouvee("0.2.9"), "plus ancienne");
        assert!(chercher_apres(&source("demain"), "0.3.0").is_err());
    }

    #[test]
    fn sans_reseau_ou_avec_une_page_d_erreur_on_le_dit() {
        assert!(chercher_apres(&FausseSource::coupee(), "0.3.0").is_err());
        let page = FausseSource::avec("version.json", b"<html>Oups</html>");
        assert!(chercher_apres(&page, "0.3.0").is_err());
    }

    #[test]
    fn un_programme_different_de_celui_annonce_est_refuse() {
        let programme = b"MZ un programme";
        let juste = annonce(programme);
        assert!(juste.verifier(programme).is_ok());
        assert!(juste.verifier(b"MZ un prOgramme").is_err(), "empreinte");
        assert!(juste.verifier(&programme[..5]).is_err(), "taille");
        let texte = b"pas un exe";
        assert!(annonce(texte).verifier(texte).is_err(), "pas un programme");
    }

    #[test]
    fn une_annonce_piegee_ne_mene_nulle_part() {
        let saine = annonce(b"MZ");
        assert_eq!(
            Annonce {
                version: " v1.2.3 ".into(),
                ..saine.clone()
            }
            .adresse()
            .unwrap(),
            format!("{DEPOT}/releases/download/v1.2.3/Runavox.exe")
        );
        for version in ["1.2.3/../../../autre/depot", "1.2.3?x=", "../1.2.3"] {
            let piege = Annonce {
                version: version.into(),
                ..saine.clone()
            };
            assert!(piege.adresse().is_err(), "{version}");
        }
        for taille in [0, TAILLE_MAX + 1, u64::MAX] {
            let piege = Annonce {
                taille,
                ..saine.clone()
            };
            assert!(piege.adresse().is_err(), "{taille} octets");
        }
        let piege = Annonce {
            sha256: "abc".into(),
            ..saine
        };
        assert!(piege.adresse().is_err(), "empreinte tronquée");
    }
}
